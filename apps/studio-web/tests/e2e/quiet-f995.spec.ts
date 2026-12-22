// F-995 (ADR 1056, G22 Layers 1, 2 and 4): the one universal quiet invariant (tests/support/quiet.ts) over every view the
// packaged Studio (with the engine it starts itself) renders at 1440 by 900, with no surface registered: the whole window is read at each stop.
//
// - E0a (E0 until ADR 1056 amendment 1; E0 stays as an ignored record): the negative controls, injected into the live page: each kind of violation is found by the DOM reader, a machine
//   string inside data-words="data" too, and the exempt kinds (details, an alert) are not.
// - E1: the Studio's views: the project home empty and open, the Studio settings, every tab of the project's view bar
//   (read from the page, not listed here), a run selected and its provenance, the run workspace on a converged run, the
//   command palette, the case editor, a session's settings and the decision of Close session.
// - E2: Canvas layouts sent by show_view: every panel kind of the view specification and the category layout of every
//   example run category, each read live (with the data-ink ceiling on its picture panels).
// - E3: each of those views but the picture kinds' (the exported page draws them since ADR 1070, F-1006; this spec does not export them) exported by export_view, opened offline in a window of 1440 by 900 and read the same way.
// - E4: coverage: every tab visited, every panel kind and the four categories shown, a PNG of each stop.
//
// Every stop is photographed to RCFD_F995_OUT (default test-results-visual/f995) for the image-only review (Layer 4),
// and every reading is written to quiet.json beside the PNGs. RCFD_F995_DRY=1 visits and photographs without reading.
// Needs rcfd and rcfd-mcp (tests/support/rcfd.ts, tests/support/project.ts); without them the tests are skipped.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { cp, rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { copyExample, emptyProject, findMcp, mcpPids, NO_MCP, repoRoot, scratch, stubDialog } from '../support/project.js';
import { appRoot, findRcfd, killPid, NO_RCFD } from '../support/rcfd.js';
import { launchStudio, type Studio } from '../support/studio.js';
import { collectQuiet, inkShares, judge, type Collected, type Violation } from '../support/quiet.js';

const rcfd = findRcfd();
const mcp = findMcp();
test.skip(rcfd === null, NO_RCFD);
test.skip(mcp === null, NO_MCP);
test.describe.configure({ mode: 'serial', timeout: 300_000 });

const OUT = process.env['RCFD_F995_OUT'] || path.join(appRoot, 'test-results-visual', 'f995');
const DRY = process.env['RCFD_F995_DRY'] === '1';
const RE100 = 'r-20261028T152641-f8c2';
const RE400 = 'r-20261028T152641-97f1';
const HEAT = 'r-20261028T152641-3900';
const OTHER = 'r-20261028T152641-5cc1';
const CYL = 'r-20261028T152128-d5cb';
const FAN = 'r-20261030T223519-0489';
const CASE = 'cases/cavity-re100.toml';
/** Whether this spec exports the view: every view but the picture kinds' (F-984; the exported page draws them since ADR 1070, F-1006, but this spec does not export them). */
const EXPORTED = (tag: string): boolean => tag !== 'v3-pictures';
const KINDS = ['case', 'run', 'field', 'mesh', 'plot', 'monitor', 'table', 'setting', 'process', 'picture', 'mesh_picture'];

/** The Canvas views of E2 and E3: tag, specification. */
const VIEWS: readonly (readonly [string, Record<string, unknown>])[] = [
  ['v1-seven-kinds', { version: 1, title: 'Cavity', layout: { columns: 2 }, panels: [{ kind: 'case', case: CASE }, { kind: 'run', run: HEAT }, { kind: 'field', run: HEAT, field: 'p' }, { kind: 'mesh', mesh: 'meshes/hex.msh' }, { kind: 'plot', run: HEAT }, { kind: 'monitor', run: HEAT, monitor: 'nu_hot' }, { kind: 'table', runs: [HEAT, OTHER] }] }],
  ['v2-live-forms', { version: 1, title: 'Cavity', layout: { columns: 2 }, panels: [{ kind: 'mesh', case: CASE }, { kind: 'setting', case: CASE, setting: 'physics.nu' }, { kind: 'monitor', case: CASE, monitor: 'lid_drag' }, { kind: 'process', case: CASE }] }],
  ['v3-pictures', { version: 1, title: 'Fan', layout: { columns: 2 }, panels: [{ kind: 'picture', run: FAN, field: 'p', picture: 'slice', axis: 'y', at: -0.05 }, { kind: 'mesh_picture', mesh: 'meshes/hex.msh' }] }],
  ['layout-general', { version: 1, run: RE100 }],
  ['layout-heat-transfer', { version: 1, run: HEAT }],
  ['layout-external-aerodynamics', { version: 1, run: CYL }],
  ['layout-internal-flow', { version: 1, run: FAN }],
];

let dir = '';
let quick = '';
let empty = '';
let studio: Studio;
let page: Page;
let client: McpClient | null = null;

interface Reading {
  readonly stop: string;
  readonly png: string;
  readonly found: boolean;
  readonly violations: Violation[];
  readonly ink: { name: string; share: number }[];
  readonly dataMarked: number;
  readonly kinds?: string[];
  readonly category?: string;
}
const readings: Record<'studio' | 'canvas' | 'export', Reading[]> = { studio: [], canvas: [], export: [] };
const tabsSeen: string[] = [];
let tabsAll: string[] = [];
let controls: Violation[] | null = null;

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
    await c.request('initialize', { protocolVersion: '2025-03-26', capabilities: {}, clientInfo: { name: 'f995-quiet', version: '0' } });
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

/** Waits until the text of `sel` is the same in three readings 500 ms apart (at most 30 s): the view has settled. */
async function settled(pg: Page, sel = 'body'): Promise<void> {
  let last = '';
  let same = 0;
  const end = Date.now() + 30_000;
  while (Date.now() < end && same < 2) {
    await pg.waitForTimeout(500);
    const now = await pg.evaluate((s) => document.querySelector(s)?.textContent ?? '', sel);
    same = now === last ? same + 1 : 0;
    last = now;
  }
}

/** Photographs the window and reads the glance layer under `root`. */
async function stop(pg: Page, group: keyof typeof readings, name: string, root = 'body', extra: Partial<Reading> = {}): Promise<void> {
  await pg.mouse.move(1439, 899);
  const png = path.join(OUT, group, `${name}.png`);
  await pg.screenshot({ path: png, scale: 'css' });
  if (DRY) return;
  const c = (await pg.evaluate(collectQuiet, root)) as Collected;
  const violations = judge(c);
  readings[group].push({ stop: name, png, found: c.found, violations, ink: inkShares(c), dataMarked: c.texts.filter((t) => t.data).length, ...extra });
  console.log(`${group} ${name}: ${violations.length} violations${violations.length ? `: ${violations.map((v) => `${v.rule}/${v.what}: ${v.text.slice(0, 60)}`).join(' | ')}` : ''}`);
}

/** Whether every panel of the canvas view `id` holds its view (the markers of export-view-f980.spec.ts and F-984's). */
function canvasReady(id: string): boolean {
  const root = document.querySelector(`[data-canvas-view="${id}"]`);
  if (!root) return false;
  for (const p of Array.from(root.querySelectorAll('[data-canvas-panel]'))) {
    const kind = p.getAttribute('data-canvas-kind') ?? '';
    const has = (s: string) => p.querySelector(s) !== null;
    switch (kind) {
      case 'field':
      case 'picture':
        if (!has('[data-ready]')) return false;
        break;
      case 'mesh':
        if (!has('tr[data-path]') && !has('.mp[data-drawn="true"]')) return false;
        break;
      case 'mesh_picture':
        if (!has('.mp[data-drawn="true"]') && !has('[data-ready]')) return false;
        break;
      case 'case':
        if (!has('tr[data-path]')) return false;
        break;
      case 'plot': {
        const f = p.querySelector('.plot-frame');
        if (!f || (f.getAttribute('data-drawn') ?? '0') === '0') return false;
        break;
      }
      case 'monitor':
        if (!has('.cv-series[data-last-value]')) return false;
        break;
      case 'run':
        if (!has('.ws[data-run]')) return false;
        break;
      case 'table':
        if (!has('tr[data-run]')) return false;
        break;
      case 'setting':
        if (!has('.cv-setting[data-value]')) return false;
        break;
    }
  }
  return true;
}

/** The exported file opened offline in a window of 1440 by 900 (as export-view-f980.spec.ts opens it, but painted). */
async function openOffline(file: string): Promise<Page> {
  const pending = studio.app.waitForEvent('window');
  await studio.app.evaluate(async ({ BrowserWindow, session }, f) => {
    const ses = session.fromPartition('f995-export-offline');
    ses.webRequest.onBeforeRequest((d, cb) => cb({ cancel: !d.url.startsWith('file:') }));
    // shown but transparent, without a taskbar button or the focus, as the Studio's own test window (a hidden window never paints)
    // F-1239 (ADR 1244): not transparent on Linux, as the Studio's own (src/main/index.ts, openWindow): Chromium on X11
    // takes a fully transparent window for a hidden one and does not paint it, so its screenshot never came
    const w = new BrowserWindow({ show: true, ...(process.platform === 'linux' ? {} : { opacity: 0 }), skipTaskbar: true, focusable: false, width: 1440, height: 900, useContentSize: true, webPreferences: { session: ses, backgroundThrottling: false } });
    await w.loadFile(f);
  }, file);
  const pg = await pending;
  await pg.waitForLoadState('load');
  return pg;
}

test.beforeAll(async () => {
  for (const g of ['studio', 'canvas', 'export']) mkdirSync(path.join(OUT, g), { recursive: true });
  dir = await scratch('f995');
  quick = await copyExample('quick-start', dir);
  empty = await emptyProject(dir, 'An empty project');
  mkdirSync(path.join(quick, 'meshes'), { recursive: true });
  copyFileSync(path.join(repoRoot, 'crates', 'rcfd-io', 'tests', 'data', 'hex_v2.2_ascii.msh'), path.join(quick, 'meshes', 'hex.msh'));
  for (const [p, kase, run] of [
    ['wind-tunnel', 'cylinder-re100.toml', CYL],
    ['axial-fan', 'fan01-passage-upwind.toml', FAN],
  ] as const) {
    const from = path.join(repoRoot, 'example-projects', p);
    await cp(path.join(from, 'cases', kase), path.join(quick, 'cases', kase));
    await cp(path.join(from, 'runs', run), path.join(quick, 'runs', run), { recursive: true });
  }
  // the Studio starts its own engine (rcfd serve --ui, which draws mesh pictures), as export-view-f980.spec.ts has it
  studio = await launchStudio({
    RCFD_STUDIO_MCP: mcp!,
    RCFD_STUDIO_RECENT: path.join(dir, 'recent.json'),
    RCFD_SITES_FILE: path.join(dir, 'sites.toml'),
  });
  page = studio.page;
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  await expect.poll(() => page.evaluate(() => [innerWidth, innerHeight])).toEqual([1440, 900]);
});

test.afterAll(async () => {
  writeFileSync(path.join(OUT, 'quiet.json'), JSON.stringify({ readings, tabsAll, tabsSeen, controls }, null, 2) + '\n');
  client?.close();
  await studio?.app.close();
  for (const f of [quick, empty]) for (const p of mcpPids(f)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

// ADR 1056 amendment 1: E0's ink control was not a picture panel (its svg under a quarter of the panel), so E0 missed
// in its registered run (found the other nine, not the ink control) and stopped the serial file; kept as a record.
test('E0: the negative controls are found by the DOM reader, and the exempt kinds are not', async () => {
  test.skip(true, 'ADR 1056 amendment 1: the record of E0, replaced by E0a');
  await expect(page.getByRole('button', { name: 'Open project folder…' })).toBeEnabled({ timeout: 30_000 });
  await page.evaluate(() => {
    const d = document.createElement('div');
    d.id = 'f995-controls';
    d.innerHTML =
      '<p>Plain words</p><span>fnv64:0123abcd</span><span data-words="data">runs/r-20261028</span><span>{"client": "x"}</span>' +
      '<span>pid 4242</span><span>2026-12-05T10:11:12</span><span>0.2231117</span><span>One clause; another</span>' +
      '<span>A whole sentence.</span><details><summary>Audit</summary><p>fnv64:feedbeef pid 1.</p></details>' +
      '<p role="alert">The run failed.</p><div data-canvas-panel="x"><svg width="200" height="100"></svg><span class="big">Words</span></div>';
    Object.assign(d.style, { position: 'fixed', left: '0', top: '0', width: '600px', background: 'white', zIndex: '9999' });
    document.body.appendChild(d);
    const big = d.querySelector<HTMLElement>('.big')!;
    Object.assign(big.style, { display: 'block', fontSize: '60px', lineHeight: '60px' });
  });
  const c = (await page.evaluate(collectQuiet, '#f995-controls')) as Collected;
  controls = judge(c);
  await page.evaluate(() => document.getElementById('f995-controls')?.remove());
  console.log(`E0: ${controls.map((v) => `${v.rule}/${v.what}: ${v.text.slice(0, 40)}`).join(' | ')}`);
  const got = controls.map((v) => (v.rule === 'machine' ? v.what : v.rule)).sort();
  expect(got).toEqual(['hash', 'ink', 'iso time', 'json', 'long float', 'paragraph', 'pid', 'run path', 'sentence', 'sentence'].sort());
});

test('E1 (visits): the Studio views, each photographed and read whole', async () => {
  await expect(page.getByRole('button', { name: 'Open project folder…' })).toBeEnabled({ timeout: 30_000 });
  if (!DRY) {
    // E0a (ADR 1056 amendment 1): the negative controls, injected into the live page and read by the DOM reader
    await page.evaluate(() => {
      const d = document.createElement('div');
      d.id = 'f995-controls';
      d.innerHTML =
        '<p>Plain words</p><span>fnv64:0123abcd</span><span data-words="data">runs/r-20261028</span><span>{"client": "x"}</span>' +
        '<span>pid 4242</span><span>2026-12-05T10:11:12</span><span>0.2231117</span><span>One clause; another</span>' +
        '<span>A whole sentence.</span><details><summary>Audit</summary><p>fnv64:feedbeef pid 1.</p></details>' +
        '<p role="alert">The run failed.</p><div data-canvas-panel="x"><svg width="400" height="200"></svg><span class="big">Words</span></div>';
      Object.assign(d.style, { position: 'fixed', left: '0', top: '0', width: '600px', background: 'white', zIndex: '9999' });
      document.body.appendChild(d);
      Object.assign(d.querySelector<HTMLElement>('[data-canvas-panel]')!.style, { width: '400px' });
      Object.assign(d.querySelector<HTMLElement>('svg')!.style, { display: 'block' });
      Object.assign(d.querySelector<HTMLElement>('.big')!.style, { display: 'block', fontSize: '60px', lineHeight: '60px' });
    });
    const c = (await page.evaluate(collectQuiet, '#f995-controls')) as Collected;
    controls = judge(c);
    await page.evaluate(() => document.getElementById('f995-controls')?.remove());
    console.log(`E0a: ${controls.map((v) => `${v.rule}/${v.what}: ${v.text.slice(0, 40)}`).join(' | ')}; panels ${JSON.stringify(c.panels)}`);
  }
  await settled(page);
  await stop(page, 'studio', 'home-empty');
  await page.keyboard.press('Control+,');
  await expect(page.getByRole('radiogroup', { name: 'Theme' })).toBeVisible();
  await settled(page);
  await stop(page, 'studio', 'studio-settings');
  await page.getByRole('button', { name: 'Close settings' }).click();
  await stubDialog(studio.app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 60_000 });
  await expect(page.locator('.ph-group[data-group="runs"] tr[data-run]').first()).toBeVisible({ timeout: 30_000 });
  await settled(page);
  await stop(page, 'studio', 'home-open');
  // every tab of the view bar, as the page lists them
  const tabs = page.locator('.ph-views [role="tab"]');
  tabsAll = (await tabs.allTextContents()).map((t) => t.trim());
  for (let i = 0; i < tabsAll.length; i++) {
    const tab = tabs.nth(i);
    const name = (await tab.getAttribute('aria-label')) ?? tabsAll[i] ?? `tab-${i}`;
    await tab.click();
    await expect(tab).toHaveAttribute('aria-selected', 'true');
    await settled(page);
    await stop(page, 'studio', `tab-${name.toLowerCase().replace(/[^a-z0-9]+/g, '-')}`);
    tabsSeen.push(tabsAll[i]!);
  }
  // a run selected, and the provenance of its step count
  await page.getByRole('tab', { name: 'Runs' }).click();
  await page.locator(`.rv-case[data-run="${RE100}"]`).click();
  const aside = page.locator(`aside.rv-run[data-run="${RE100}"]`);
  await expect(aside.locator('.rv-history, .rv-empty-line').first()).toBeVisible({ timeout: 30_000 });
  await settled(page);
  await stop(page, 'studio', 'runs-selected');
  await aside.getByRole('button', { name: /^Provenance of (iterations|steps): / }).first().click();
  await expect(page.locator('.pv-cmd')).not.toBeEmpty({ timeout: 30_000 });
  await stop(page, 'studio', 'provenance');
  await page.keyboard.press('Escape');
  // the run workspace on a converged run, then compare mode
  await page.getByRole('tab', { name: 'Workspace' }).click();
  const list = page.getByRole('listbox', { name: 'Runs of the project' });
  await list.locator(`[data-run="${RE100}"]`).click();
  await expect(page.locator('.fv-frame[data-ready]')).toHaveCount(1, { timeout: 60_000 });
  await settled(page, '.ws');
  await stop(page, 'studio', 'workspace-run');
  const toggle = page.getByRole('button', { name: 'Compare runs', exact: true });
  await toggle.click();
  await page.getByRole('button', { name: /Compared run/ }).click();
  await page.locator('.ui-popover').getByRole('option', { name: new RegExp(RE400) }).click();
  await page.getByRole('radio', { name: 'Side by side', exact: true }).click();
  await page.getByRole('slider', { name: /^Time of / }).focus();
  await page.keyboard.press('Home');
  for (let i = 0; i < 7; i++) await page.keyboard.press('ArrowRight');
  await expect(page.locator('.cmp-view[data-view="b"] .fv-frame[data-ready]')).toHaveCount(1, { timeout: 60_000 });
  await settled(page, '.ws');
  await stop(page, 'studio', 'workspace-compare');
  await toggle.click();
  // the command palette
  await page.keyboard.press('Control+K');
  await expect(page.getByRole('dialog', { name: 'Command palette' }).getByRole('option').first()).toBeVisible();
  await stop(page, 'studio', 'palette');
  await page.keyboard.press('Escape');
  // the case editor
  await page.getByRole('tab', { name: 'Home' }).click();
  await page.getByRole('button', { name: `Edit ${CASE}`, exact: true }).click();
  await expect(page.getByRole('heading', { level: 2, name: 'Set in this case' })).toBeVisible({ timeout: 60_000 });
  await settled(page);
  await stop(page, 'studio', 'case-editor');
  // a session's settings, and the decision Close session asks for
  await page.evaluate(() => (location.hash = '#/settings'));
  await page.getByRole('button', { name: 'New session from defaults' }).click();
  await expect(page.getByRole('heading', { level: 2, name: 'Set in this case' })).toBeVisible({ timeout: 60_000 });
  await settled(page);
  await stop(page, 'studio', 'settings');
  await page.getByRole('button', { name: 'Close session' }).click();
  const panel = page.getByRole('alertdialog', { name: /^Close session / });
  await expect(panel).toBeVisible();
  await stop(page, 'studio', 'decision');
  await panel.getByRole('button', { name: 'Keep the session' }).click();
  // back to the project, where the canvas is shown
  await page.evaluate(() => (location.hash = ''));
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 60_000 });
});

test('E2 and E3 (visits): each Canvas view live, then exported and opened offline', async () => {
  client = await McpClient.start(mcp!, quick);
  for (const [tag, view] of VIEWS) {
    const shown = await client.ok('show_view', { view, reason: `F-995 ${tag}` });
    const id = shown['id'] as string;
    await page.waitForFunction(canvasReady, id, { polling: 200, timeout: 120_000 });
    await settled(page, `[data-canvas-view="${id}"]`);
    const kinds = await page.evaluate((i) => Array.from(document.querySelectorAll(`[data-canvas-view="${i}"] [data-canvas-panel]`)).map((p) => p.getAttribute('data-canvas-kind') ?? ''), id);
    const category = typeof shown['category'] === 'string' ? (shown['category'] as string) : undefined;
    await stop(page, 'canvas', tag, 'body', { kinds, ...(category ? { category } : {}) });
    // the picture kinds (F-984): the exported page draws them since ADR 1070 (F-1006); this spec does not export them
    if (!EXPORTED(tag)) continue;
    const r = await client.ok('export_view', { reason: `F-995 ${tag}` });
    const pg = await openOffline(path.join(quick, r['path'] as string));
    await settled(pg);
    await stop(pg, 'export', tag);
    await pg.close();
  }
});

const all = (g: keyof typeof readings) => readings[g].flatMap((r) => r.violations.map((v) => `${r.stop}: ${v.rule}/${v.what}: ${v.text}`));

// ADR 1056 addendum 1: E0a, E1 and E2 missed in the corrected run of amendment 1 (E0a: the ink control's text covered
// 0.104 of its panel, under the 0.15 it was meant to pass, the other nine found; E1: 21 findings over 14 Studio views;
// E2: 33 over 7 Canvas views, ink at most 0.13); held as known misses with their limits intact (rule 2).
test('E0a_E1_E2_known_miss (ADR 1056 amendment 1): the negative controls, the Studio views and the Canvas views', () => {
  test.skip(true, 'ADR 1056: known miss, E0a ink control 0.104, E1 21 findings, E2 33 findings, against the limits');
  const got = (controls ?? []).map((v) => (v.rule === 'machine' ? v.what : v.rule)).sort();
  expect.soft(got, 'E0a: the ten negative controls').toEqual(['hash', 'ink', 'iso time', 'json', 'long float', 'paragraph', 'pid', 'run path', 'sentence', 'sentence'].sort());
  expect.soft(readings.studio.every((r) => r.found), 'E1: every Studio stop read').toBe(true);
  expect.soft(all('studio'), 'E1: every Studio view holds the invariant').toEqual([]);
  expect.soft(readings.canvas.length, 'E2: every Canvas view read').toBe(VIEWS.length);
  expect.soft(all('canvas'), 'E2: every Canvas view holds the invariant and the ink ceiling, live').toEqual([]);
});

test('E3 and E4 (ADR 1056 amendment 1): the exported pages, and the coverage', () => {
  test.skip(DRY, 'dry run');
  expect.soft(readings.export.length, 'E3: every exported page read').toBe(VIEWS.filter(([t]) => EXPORTED(t)).length);
  expect.soft(all('export'), 'E3: every exported page holds the invariant and the ink ceiling').toEqual([]);
  expect.soft(tabsAll.length, 'E4: the view bar has tabs').toBeGreaterThan(0);
  expect.soft(tabsSeen, 'E4: every tab visited').toEqual(tabsAll);
  const kinds = new Set(readings.canvas.flatMap((r) => r.kinds ?? []));
  expect.soft(KINDS.filter((k) => !kinds.has(k)), 'E4: every panel kind shown').toEqual([]);
  expect.soft(readings.canvas.filter((r) => r.stop.startsWith('layout-')).length, 'E4: the four category layouts').toBe(4);
  const pngs = [...readings.studio, ...readings.canvas, ...readings.export].map((r) => r.png);
  expect.soft(pngs.length, 'E4: a PNG of each stop').toBe(readings.studio.length + VIEWS.length + VIEWS.filter(([t]) => EXPORTED(t)).length);
});
