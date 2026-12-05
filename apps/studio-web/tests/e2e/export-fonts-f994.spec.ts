// F-994 (ADR 1037): the page of export_view carries the Studio's Archivo faces (400, 500, 700) as data, and is drawn in
// them, in the e2e set-up of ADR 0823. The packaged Studio has the f994 project open (a copy of quick-start with
// meshes/box.msh); the test is the MCP client (`rcfd-mcp --project`): show_view of X1 (ADR 0823), export_view {}, the
// page opened in a new window of the Studio's Electron in a session of its own where every request other than the page's
// own file: URL is cancelled and counted (ADR 0823's openOffline). F1: for each weight the page's text is drawn in a
// font of the page (CDP CSS.getPlatformFontsForNode: isCustomFont) named Archivo, the Studio's for that weight. F2: no
// other request; nine Archivo faces, none in error, one loaded per weight. F3: the page's nine payloads are the woff2
// files of the Studio's build (dist/renderer/assets), with the weight and unicode-range of the built rules. F4 (negative
// control): the page without its faces is not drawn in Archivo, so no Archivo is installed.
//
// Needs rcfd-mcp, with rcfd-runner and rcfd beside it (tests/support/project.ts); without rcfd-mcp the tests are skipped.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { launchStudio, type Studio } from '../support/studio.js';
import { copyExample, findMcp, mcpPids, NO_MCP, scratch, stubDialog } from '../support/project.js';
import { appRoot, killPid } from '../support/rcfd.js';

const mcp = findMcp();
test.skip(!mcp, NO_MCP);
test.describe.configure({ mode: 'serial' });

const RUN = 'r-20261028T152641-3900';
const OTHER = 'r-20261028T152641-5cc1';
const RE100 = 'cases/cavity-re100.toml';
const WEIGHTS = ['400', '500', '700'] as const;

/** X1 of ADR 0823: ADR 0805 V2's view. */
const X1 = {
  version: 1,
  title: 'Cavity',
  layout: { columns: 2 },
  panels: [
    { kind: 'case', case: RE100 },
    { kind: 'run', run: RUN },
    { kind: 'field', run: RUN, field: 'p' },
    { kind: 'mesh', mesh: 'meshes/box.msh' },
    { kind: 'plot', run: RUN },
    { kind: 'monitor', run: RUN, monitor: 'nu_hot' },
    { kind: 'table', runs: [RUN, OTHER] },
  ],
};

/** A minimal MCP client over stdio (as in export-view-f980.spec.ts). */
class McpClient {
  private n = 0;
  private readonly waiting = new Map<number, (m: Record<string, unknown>) => void>();
  private constructor(readonly child: ChildProcessWithoutNullStreams) {
    readline.createInterface({ input: child.stdout }).on('line', (l) => {
      const m = JSON.parse(l) as Record<string, unknown>;
      const w = this.waiting.get(m['id'] as number);
      if (w) {
        this.waiting.delete(m['id'] as number);
        w(m);
      }
    });
  }
  static async start(exe: string, folder: string): Promise<McpClient> {
    const c = new McpClient(spawn(exe, ['--project', folder], { cwd: folder, windowsHide: true }));
    await c.request('initialize', { protocolVersion: '2025-03-26', capabilities: {}, clientInfo: { name: 'claude-code-stand-in', version: '0' } });
    c.child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' })}\n`);
    return c;
  }
  request(method: string, params: unknown): Promise<Record<string, unknown>> {
    const id = ++this.n;
    return new Promise((resolve, reject) => {
      const t = setTimeout(() => reject(new Error(`${method}: no answer in 120 s`)), 120_000);
      this.waiting.set(id, (m) => {
        clearTimeout(t);
        resolve(m);
      });
      this.child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id, method, params })}\n`);
    });
  }
  async ok(name: string, args: Record<string, unknown>): Promise<Record<string, unknown>> {
    const m = await this.request('tools/call', { name, arguments: args });
    const r = m['result'] as { isError?: boolean; structuredContent?: Record<string, unknown> } | undefined;
    if (!r || r.isError === true) throw new Error(`${name}: ${JSON.stringify(m).slice(0, 800)}`);
    return r.structuredContent ?? {};
  }
  close(): void {
    this.child.stdin.end();
    if (this.child.pid) killPid(this.child.pid);
  }
}

type Font = { familyName: string; postScriptName?: string; isCustomFont: boolean; glyphCount: number };
type Fonts = Record<string, Font[]>;

/**
 * Marks, for each weight 400, 500 and 700, the first visible element (under `rootSel` first, then the whole body) that
 * has a text node of its own and that computed font-weight, with data-f994-w; returns the weights found.
 */
function markWeights(rootSel: string | null): string[] {
  const found: string[] = [];
  const pick = (scope: Element) => {
    for (const el of Array.from(scope.querySelectorAll('*'))) {
      const s = getComputedStyle(el);
      const w = s.fontWeight;
      if (!['400', '500', '700'].includes(w) || found.includes(w)) continue;
      const own = Array.from(el.childNodes).some((n) => n.nodeType === Node.TEXT_NODE && (n.textContent ?? '').trim() !== '');
      if (!own || el.getClientRects().length === 0 || s.visibility === 'hidden' || s.display === 'none') continue;
      el.setAttribute('data-f994-w', w);
      found.push(w);
    }
  };
  const root = rootSel ? document.querySelector(rootSel) : null;
  if (root) pick(root);
  pick(document.body);
  return found.sort();
}

/** The platform fonts (CDP) of each marked element, after the page's fonts are ready. */
async function platformFonts(studio: Studio, pg: Page, rootSel: string | null): Promise<{ marked: string[]; fonts: Fonts }> {
  await pg.evaluate(() => document.fonts.ready.then(() => undefined));
  const marked = await pg.evaluate(markWeights, rootSel);
  await pg.evaluate(() => document.fonts.ready.then(() => undefined));
  const cdp = await studio.app.context().newCDPSession(pg);
  await cdp.send('DOM.enable');
  await cdp.send('CSS.enable');
  const doc = await cdp.send('DOM.getDocument', { depth: -1 });
  const fonts: Fonts = {};
  for (const w of WEIGHTS) {
    const { nodeId } = await cdp.send('DOM.querySelector', { nodeId: doc.root.nodeId, selector: `[data-f994-w="${w}"]` });
    fonts[w] = nodeId ? ((await cdp.send('CSS.getPlatformFontsForNode', { nodeId })).fonts as Font[]) : [];
  }
  await cdp.detach();
  return { marked, fonts };
}

let dir = '';
let project = '';
let studio: Studio;
let page: Page;
let client: McpClient | null = null;
let file = '';
let bytes = 0;
let studioFonts: Fonts = {};
let pageFonts: Fonts = {};
let controlFonts: Fonts = {};
let requests: string[] = [];
let controlRequests: string[] = [];
let faces: { family: string; weight: string; status: string }[] = [];

/** The file opened offline: a new window in a session of its own, every request but a file: URL cancelled and counted. */
async function openOffline(f: string): Promise<{ page: Page; requests: string[] }> {
  const pending = studio.app.waitForEvent('window');
  await studio.app.evaluate(async ({ BrowserWindow, session }, f) => {
    const ses = session.fromPartition('f994-export-offline');
    const g = globalThis as unknown as { f994Requests: string[] };
    g.f994Requests = [];
    ses.webRequest.onBeforeRequest((d, cb) => {
      g.f994Requests.push(d.url);
      cb({ cancel: !d.url.startsWith('file:') });
    });
    const w = new BrowserWindow({ show: false, width: 1440, height: 900, webPreferences: { session: ses } });
    await w.loadFile(f);
  }, f);
  const pg = await pending;
  await pg.waitForLoadState('load');
  return { page: pg, requests: await studio.app.evaluate(() => (globalThis as unknown as { f994Requests: string[] }).f994Requests) };
}

/** Requests other than the page's own file: URL (the rule of ADR 0823 E1). */
const others = (r: string[]) => r.filter((u) => u !== r[0] || !u.startsWith('file:'));

/** The @font-face rules of a stylesheet's text: weight, style, unicode-range (whitespace out, upper case) and woff2 source. */
function rulesOf(css: string): { family: string; weight: string; style: string; range: string; src: string }[] {
  return Array.from(css.matchAll(/@font-face\s*\{([^}]*)\}/g)).map((m) => {
    const body = m[1]!;
    const get = (k: string) => (new RegExp(`(?:^|[;{\\s])${k}\\s*:\\s*([^;]*)`).exec(body)?.[1] ?? '').trim();
    const src = /url\(\s*['"]?([^'")]+\.woff2|data:font\/woff2;base64,[A-Za-z0-9+/=]+)['"]?\s*\)/.exec(body)?.[1] ?? '';
    return { family: get('font-family').replace(/['"]/g, ''), weight: get('font-weight'), style: get('font-style'), range: get('unicode-range').replace(/\s+/g, '').toUpperCase(), src };
  });
}

test.beforeAll(async () => {
  dir = await scratch('export-f994');
  project = await copyExample('quick-start', dir);
  writeFileSync(path.join(project, 'meshes', 'box.msh'), '$MeshFormat\n2.2 0 8\n$EndMeshFormat\n');
  studio = await launchStudio({ RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  page = studio.page;
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  await stubDialog(studio.app, project);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 30_000 });
  client = await McpClient.start(mcp!, project);
  const shown = await client.ok('show_view', { view: X1, reason: 'F-994 e2e' });
  const id = shown['id'] as string;
  const root = `[data-canvas-view="${id}"]`;
  await page.waitForFunction((sel) => (document.querySelector(sel)?.querySelectorAll('[data-canvas-panel]').length ?? 0) === 7, root, { polling: 100, timeout: 60_000 });
  const s = await platformFonts(studio, page, root);
  studioFonts = s.fonts;
  console.log(`Studio: weights marked ${JSON.stringify(s.marked)}; fonts ${JSON.stringify(studioFonts)}`);
  const r = await client.ok('export_view', { reason: 'F-994 e2e' });
  file = path.join(project, r['path'] as string);
  bytes = r['bytes'] as number;
  const off = await openOffline(file);
  requests = off.requests;
  const p = await platformFonts(studio, off.page, '.xv');
  pageFonts = p.fonts;
  faces = await off.page.evaluate(() => Array.from(document.fonts).map((f) => ({ family: f.family, weight: f.weight, status: f.status })));
  console.log(`page: weights marked ${JSON.stringify(p.marked)}; fonts ${JSON.stringify(pageFonts)}; faces ${JSON.stringify(faces)}; requests ${JSON.stringify(requests)}`);
  await off.page.close();
  // F4: the same page without its faces
  const bare = path.join(dir, 'no-faces.html');
  writeFileSync(bare, readFileSync(file, 'utf8').replace(/@font-face\s*\{[^}]*\}/g, ''));
  const ctl = await openOffline(bare);
  controlRequests = ctl.requests;
  const c = await platformFonts(studio, ctl.page, '.xv');
  controlFonts = c.fonts;
  console.log(`control: weights marked ${JSON.stringify(c.marked)}; fonts ${JSON.stringify(controlFonts)}; requests ${JSON.stringify(controlRequests)}`);
  await ctl.page.close();
});

test.afterAll(async () => {
  client?.close();
  await studio?.app.close();
  for (const p of mcpPids(project)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

test('F1: the page is drawn in the Studio’s Archivo faces, 400, 500 and 700', () => {
  let held = 0;
  for (const w of WEIGHTS) {
    const pf = pageFonts[w] ?? [];
    const sf = studioFonts[w] ?? [];
    const ok = pf.length > 0 && pf.every((f) => f.isCustomFont && f.familyName.startsWith('Archivo')) && sf.length > 0 && pf[0]!.postScriptName === sf[0]!.postScriptName;
    console.log(`F1 ${w}: page ${JSON.stringify(pf)}, Studio ${JSON.stringify(sf)}: ${ok ? 'held' : 'MISS'}`);
    if (ok) held += 1;
  }
  console.log(`F1: ${held} of 3`);
  expect(held).toBe(3);
});

test('F2: no request beyond the page’s own file; nine Archivo faces, none in error, one loaded per weight', () => {
  const archivo = faces.filter((f) => f.family.replace(/['"]/g, '') === 'Archivo');
  const errors = archivo.filter((f) => f.status === 'error').length;
  const loaded = WEIGHTS.filter((w) => archivo.some((f) => f.weight === w && f.status === 'loaded'));
  const weights = [...new Set(archivo.map((f) => f.weight))].sort();
  console.log(`F2: other requests ${others(requests).length}; Archivo faces ${archivo.length}, weights ${JSON.stringify(weights)}, in error ${errors}, weights loaded ${JSON.stringify(loaded)}`);
  expect(others(requests)).toEqual([]);
  expect(archivo.length).toBe(9);
  expect(weights).toEqual(['400', '500', '700']);
  expect(errors).toBe(0);
  expect(loaded).toEqual(['400', '500', '700']);
});

// ADR 1037 amendment 2: a known-miss record (the ranges compared as text; the build's minifier writes them shorter), skipped
test.skip('F3: the nine payloads are the woff2 files of the Studio’s build, with its weights and ranges', () => {
  const html = readFileSync(file, 'utf8');
  // ADR 1037 amendment 1: from the first <style> to the first </style> after it (base.css names <style> in a comment)
  const at = html.indexOf('<style>') + '<style>'.length;
  const style = html.slice(at, html.indexOf('</style>', at));
  const pageRules = rulesOf(style).map((r) => ({ ...r, bytes: Buffer.from(r.src.replace('data:font/woff2;base64,', ''), 'base64') }));
  const assets = path.join(appRoot, 'dist', 'renderer', 'assets');
  const names = readdirSync(assets);
  const woff2 = names.filter((n) => n.endsWith('.woff2')).map((n) => ({ name: n, bytes: readFileSync(path.join(assets, n)) }));
  const built = names
    .filter((n) => n.endsWith('.css'))
    .flatMap((n) => rulesOf(readFileSync(path.join(assets, n), 'utf8')))
    .filter((r) => r.family === 'Archivo' && r.style === 'normal' && ['400', '500', '700'].includes(r.weight));
  let pageHeld = 0;
  for (const r of pageRules) {
    const same = woff2.find((f) => f.bytes.equals(r.bytes));
    console.log(`F3 page rule ${r.weight} ${r.range.slice(0, 24)}: ${r.bytes.length} bytes, a file of the build ${same?.name ?? 'none'}`);
    if (r.src.startsWith('data:font/woff2;base64,') && same) pageHeld += 1;
  }
  let builtHeld = 0;
  for (const b of built) {
    const f = woff2.find((x) => x.name === path.basename(b.src));
    const p = f ? pageRules.find((r) => r.bytes.equals(f.bytes)) : undefined;
    const ok = !!p && p.weight === b.weight && p.range === b.range;
    console.log(`F3 built rule ${b.weight} ${path.basename(b.src)}: in the page ${!!p}, weight and range equal ${ok}`);
    if (ok) builtHeld += 1;
  }
  console.log(`F3: page rules ${pageRules.length}, of the build ${pageHeld}; built rules ${built.length}, in the page ${builtHeld}; page ${bytes} bytes`);
  expect(pageRules.length).toBe(9);
  expect(pageHeld).toBe(9);
  expect(built.length).toBe(9);
  expect(builtHeld).toBe(9);
});

/** ADR 1037 amendment 2: the code points a unicode-range names (U+X, U+X-Y, U+X? with ? any hex digit), as a sorted list. */
function codePoints(range: string): number[] {
  const out = new Set<number>();
  for (const part of range.split(',').filter((x) => x !== '')) {
    const m = /^U\+([0-9A-F?]+)(?:-([0-9A-F]+))?$/.exec(part);
    if (!m) throw new Error(`not a unicode-range part: ${part}`);
    const lo = parseInt(m[1]!.replace(/\?/g, '0'), 16);
    const hi = m[2] !== undefined ? parseInt(m[2], 16) : parseInt(m[1]!.replace(/\?/g, 'F'), 16);
    for (let c = lo; c <= hi; c++) out.add(c);
  }
  return [...out].sort((x, y) => x - y);
}

test('F3a: the nine payloads are the woff2 files of the Studio’s build, with its weights and code points', () => {
  const html = readFileSync(file, 'utf8');
  // ADR 1037 amendment 1: from the first <style> to the first </style> after it (base.css names <style> in a comment)
  const at = html.indexOf('<style>') + '<style>'.length;
  const style = html.slice(at, html.indexOf('</style>', at));
  const pageRules = rulesOf(style).map((r) => ({ ...r, bytes: Buffer.from(r.src.replace('data:font/woff2;base64,', ''), 'base64') }));
  const assets = path.join(appRoot, 'dist', 'renderer', 'assets');
  const names = readdirSync(assets);
  const woff2 = names.filter((n) => n.endsWith('.woff2')).map((n) => ({ name: n, bytes: readFileSync(path.join(assets, n)) }));
  const built = names
    .filter((n) => n.endsWith('.css'))
    .flatMap((n) => rulesOf(readFileSync(path.join(assets, n), 'utf8')))
    .filter((r) => r.family === 'Archivo' && r.style === 'normal' && ['400', '500', '700'].includes(r.weight));
  let pageHeld = 0;
  for (const r of pageRules) {
    const same = woff2.find((f) => f.bytes.equals(r.bytes));
    console.log(`F3a page rule ${r.weight} ${r.range.slice(0, 24)}: ${r.bytes.length} bytes, a file of the build ${same?.name ?? 'none'}`);
    if (r.src.startsWith('data:font/woff2;base64,') && same) pageHeld += 1;
  }
  let builtHeld = 0;
  for (const b of built) {
    const f = woff2.find((x) => x.name === path.basename(b.src));
    const p = f ? pageRules.find((r) => r.bytes.equals(f.bytes)) : undefined;
    const ok = !!p && p.weight === b.weight && codePoints(p.range).join(',') === codePoints(b.range).join(',');
    console.log(`F3a built rule ${b.weight} ${path.basename(b.src)}: in the page ${!!p}, weight and code points equal ${ok}`);
    if (ok) builtHeld += 1;
  }
  console.log(`F3a: page rules ${pageRules.length}, of the build ${pageHeld}; built rules ${built.length}, in the page ${builtHeld}; page ${bytes} bytes`);
  expect(pageRules.length).toBe(9);
  expect(pageHeld).toBe(9);
  expect(built.length).toBe(9);
  expect(builtHeld).toBe(9);
});

test('F4 (negative control): the page without its faces is not drawn in Archivo', () => {
  let held = 0;
  for (const w of WEIGHTS) {
    const f = controlFonts[w]?.[0];
    const ok = !!f && !f.isCustomFont && !f.familyName.startsWith('Archivo');
    console.log(`F4 ${w}: ${JSON.stringify(controlFonts[w])}: ${ok ? 'held' : 'MISS'}`);
    if (ok) held += 1;
  }
  console.log(`F4: ${held} of 3; other requests ${others(controlRequests).length}`);
  expect(held).toBe(3);
});
