// F-1006 (ADR 1070, which carries ADR 1040): export_view writes the panel kinds picture and mesh_picture and a field
// panel that names a case into its page, read against the open Studio. The packaged Studio has the f1006 project open
// (a copy of quick-start with the axial fan's case and run, meshes/hex.msh and cases/norun.toml). The test is the MCP
// client (`rcfd-mcp --project`): it calls show_view of the view Y, waits until every panel is drawn, reads the Studio's
// hooks, calls export_view {}, opens the page in a window of the Studio's Electron in a session of its own where every
// request other than the page's own file: URL is cancelled and counted (as export-view-f980.spec.ts does), and reads the
// page's hooks.
//
// - E1: equal: the pictures' data-iso, data-slice, data-cut, data-arrows, data-streamlines; the mesh picture's
//   data-triangles and cell count; the case field panels' follow run, data-snapshot, data-step, and lo and hi within
//   1e-12 relative of the Studio's data-range.
// - E2: no request of the offline window other than the page's own file: URL.
// - E3: the canvas root holds Y's id and 8 panels within 30 s of show_view; each panel drawn within 300 s (recorded).
//
// Needs rcfd-mcp, with rcfd-runner and rcfd beside it (tests/support/project.ts); without rcfd-mcp the tests are skipped.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { copyFileSync } from 'node:fs';
import { cp, rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { launchStudio, type Studio } from '../support/studio.js';
import { copyExample, findMcp, mcpPids, NO_MCP, repoRoot, scratch, stubDialog } from '../support/project.js';
import { killPid } from '../support/rcfd.js';

const mcp = findMcp();
test.skip(!mcp, NO_MCP);
test.describe.configure({ mode: 'serial' });

const FAN = 'r-20261030T223519-0489';
const RUN = 'r-20261028T152641-3900';
const RE100 = 'cases/cavity-re100.toml';
const FAN_CASE = 'cases/fan01-passage-upwind.toml';
/** tolerances.md, "Same discrete problem by two routes", where only rounding separates the two. */
const REL = 1e-12;
/** E3: the canvas root within 30 s of show_view; each panel drawn within 300 s. */
const ROOT_MS = 30_000;
const DRAWN_MS = 300_000;

/** The view Y of ADR 1070. */
const Y = {
  version: 1,
  layout: { columns: 2 },
  panels: [
    { kind: 'picture', run: FAN, field: 'p', picture: 'iso', level: 0 },
    { kind: 'picture', run: FAN, field: 'p', picture: 'slice', axis: 'z', at: 0.2 },
    { kind: 'picture', run: FAN, field: 'p', picture: 'cut_surface', axis: 'z', at: 0.2, keep: 'below', vectors: true },
    { kind: 'picture', run: FAN, field: 'p', picture: 'streamlines', seeds: 10 },
    { kind: 'mesh_picture', mesh: 'meshes/hex.msh' },
    { kind: 'field', case: RE100, field: 'p' },
    { kind: 'field', case: FAN_CASE, field: 'p' },
    { kind: 'picture', run: RUN, field: 'p', picture: 'cut_surface', vectors: true },
  ],
};
/** The hooks each picture panel of Y carries (ADR 1070 D2). */
const PICTURE_HOOKS: Record<number, string[]> = {
  0: ['data-iso'],
  1: ['data-slice'],
  2: ['data-cut', 'data-arrows'],
  3: ['data-streamlines'],
  7: ['data-arrows'],
};

let dir = '';
let project = '';
let studio: Studio;
let page: Page;
let client: McpClient | null = null;
let inStudio: Record<string, string | null>[] = [];
let others: string[] | null = null;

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
      const t = setTimeout(() => reject(new Error(`${method}: no answer in 300 s`)), 300_000);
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

/** Panel `i`'s values in the open Studio, or null while it is not drawn (run in the page). */
function studioPanel(a: { i: number; hooks: string[] | null }): Record<string, string | null> | null {
  const p = document.querySelector(`[data-canvas-panel="${a.i}"]`);
  if (!p) return null;
  const kind = p.getAttribute('data-canvas-kind') ?? '';
  // the field view shown: the visible section.fv of the panel (ADR 1049: a following panel's two views take turns)
  const frame = (): Element | null => {
    const fvs = Array.from(p.querySelectorAll('section.fv'));
    const shown = fvs.find((e) => getComputedStyle(e).visibility === 'visible') ?? fvs[0];
    return shown?.querySelector('.fv-frame') ?? null;
  };
  if (kind === 'picture') {
    const f = frame();
    if (!f || !f.hasAttribute('data-ready') || !a.hooks!.every((h) => f.hasAttribute(h))) return null;
    const v: Record<string, string | null> = {};
    for (const h of ['data-iso', 'data-slice', 'data-cut', 'data-arrows', 'data-streamlines']) v[h] = f.getAttribute(h);
    return v;
  }
  if (kind === 'mesh_picture') {
    const m = p.querySelector('.mp[data-triangles][data-drawn="true"]');
    const facts = p.querySelector('.mp-facts')?.textContent ?? '';
    if (!m || !/^[\d,   ]+ cells/.test(facts)) return null;
    return { triangles: m.getAttribute('data-triangles'), cells: facts.slice(0, facts.indexOf(' cells')).replace(/[^\d]/g, '') };
  }
  const w = p.querySelector('.cv-follow');
  const f = frame();
  if (!w || !w.getAttribute('data-follow-run') || !f || !f.hasAttribute('data-ready') || !f.getAttribute('data-range')) return null;
  const [lo, hi] = (f.getAttribute('data-range') ?? '').split(' ');
  return { run: w.getAttribute('data-follow-run'), snapshot: f.getAttribute('data-snapshot'), step: f.getAttribute('data-step'), lo: lo ?? null, hi: hi ?? null };
}

/** The exported page's values of each panel, read from its hooks (run in the page). */
function pagePanels(): Record<string, string | null>[] {
  return Array.from(document.querySelectorAll('.cv-panel')).map((p) => {
    const kind = p.getAttribute('data-kind') ?? '';
    const a = (sel: string, name: string) => p.querySelector(sel)?.getAttribute(name) ?? null;
    if (kind === 'picture') {
      const v: Record<string, string | null> = {};
      for (const h of ['data-iso', 'data-slice', 'data-cut', 'data-arrows', 'data-streamlines']) v[h] = a('.xv-derived', h);
      return v;
    }
    if (kind === 'mesh_picture') {
      const text = p.querySelector('.xv-mesh .xv-num')?.textContent ?? '';
      return { triangles: a('.xv-mesh', 'data-triangles'), cells: text.slice(0, text.indexOf(' cells')).replace(/[^\d]/g, '') };
    }
    return { run: a('.xv-follow', 'data-follow-run'), snapshot: a('.xv-field', 'data-snapshot'), step: a('.xv-field', 'data-step'), lo: a('.xv-field', 'data-lo'), hi: a('.xv-field', 'data-hi') };
  });
}

/** Whether two values agree: lo and hi within REL relative, anything else exactly. */
function agree(key: string, a: string | null, b: string | null): boolean {
  if (['lo', 'hi'].includes(key) && a !== null && b !== null) {
    const x = Number(a);
    const y = Number(b);
    return x === y || Math.abs(x - y) <= REL * Math.max(Math.abs(x), Math.abs(y));
  }
  return a === b;
}

/** The exported file opened offline: a new window in a session of its own, every request but the file's cancelled. */
async function openOffline(file: string): Promise<{ page: Page; requests: string[]; close: () => Promise<void> }> {
  const pending = studio.app.waitForEvent('window');
  await studio.app.evaluate(async ({ BrowserWindow, session }, f) => {
    const ses = session.fromPartition('f1006-export-offline');
    const g = globalThis as unknown as { f1006Requests: string[] };
    g.f1006Requests = [];
    ses.webRequest.onBeforeRequest((d, cb) => {
      g.f1006Requests.push(d.url);
      cb({ cancel: !d.url.startsWith('file:') });
    });
    const w = new BrowserWindow({ show: false, width: 1440, height: 900, webPreferences: { session: ses } });
    await w.loadFile(f);
  }, file);
  const pg = await pending;
  await pg.waitForLoadState('load');
  const requests = await studio.app.evaluate(() => (globalThis as unknown as { f1006Requests: string[] }).f1006Requests);
  return { page: pg, requests, close: () => pg.close() };
}

test.beforeAll(async () => {
  dir = await scratch('export-f1006');
  project = await copyExample('quick-start', dir);
  const fan = path.join(repoRoot, 'example-projects', 'axial-fan');
  await cp(path.join(fan, FAN_CASE), path.join(project, FAN_CASE));
  await cp(path.join(fan, 'runs', FAN), path.join(project, 'runs', FAN), { recursive: true });
  copyFileSync(path.join(repoRoot, 'crates', 'rcfd-io', 'tests', 'data', 'hex_v2.2_ascii.msh'), path.join(project, 'meshes', 'hex.msh'));
  copyFileSync(path.join(project, RE100), path.join(project, 'cases', 'norun.toml'));
  studio = await launchStudio({ RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  page = studio.page;
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  await stubDialog(studio.app, project);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 30_000 });
  client = await McpClient.start(mcp!, project);
});

test.afterAll(async () => {
  client?.close();
  await studio?.app.close();
  for (const p of mcpPids(project)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

test("E1: the page's pictures are the Studio's (with E3's waits)", async () => {
  test.setTimeout(ROOT_MS + 8 * DRAWN_MS + 300_000);
  const shown = await client!.ok('show_view', { view: Y, reason: 'F-1006 e2e' });
  const t0 = Date.now();
  const id = String(shown['id']);
  await page.waitForFunction(
    (v) => !!document.querySelector(`[data-canvas-view="${v}"][data-panels="8"]`),
    id,
    { polling: 50, timeout: ROOT_MS },
  );
  console.log(`E3: the canvas root holds ${id} and 8 panels ${Date.now() - t0} ms after show_view (limit ${ROOT_MS} ms)`);
  inStudio = [];
  for (let i = 0; i < Y.panels.length; i++) {
    const handle = await page.waitForFunction(studioPanel, { i, hooks: PICTURE_HOOKS[i] ?? null }, { polling: 100, timeout: DRAWN_MS });
    const v = (await handle.jsonValue()) as Record<string, string | null>;
    console.log(`E3: panel ${i} (${Y.panels[i]!.kind}) drawn ${Date.now() - t0} ms after show_view (limit ${DRAWN_MS} ms): ${JSON.stringify(v)}`);
    inStudio.push(v);
  }
  const t1 = Date.now();
  const r = await client!.ok('export_view', { reason: 'F-1006 e2e' });
  console.log(`E1: exported ${String(r['path'])}, ${String(r['bytes'])} bytes, ${String(r['panels'])} panels, in ${Date.now() - t1} ms`);
  const off = await openOffline(path.join(project, r['path'] as string));
  const inPage = await off.page.evaluate(pagePanels);
  others = off.requests.filter((u) => u !== off.requests[0] || !u.startsWith('file:'));
  console.log(`E2: requests ${JSON.stringify(off.requests)}; other than the page's own: ${others.length}`);
  await off.close();
  const misses: string[] = [];
  expect(inPage.length).toBe(Y.panels.length);
  inStudio.forEach((s, i) => {
    for (const [k, sv] of Object.entries(s)) {
      const pv = inPage[i]![k] ?? null;
      const ok = agree(k, sv, pv);
      console.log(`E1 panel ${i} ${Y.panels[i]!.kind} ${k}: Studio ${String(sv)}, page ${String(pv)}${ok ? '' : ' MISS'}`);
      if (!ok) misses.push(`panel ${i} ${k}: Studio ${String(sv)}, page ${String(pv)}`);
    }
  });
  console.log(`E1: ${misses.length} values differ`);
  expect(misses).toEqual([]);
});

test('E2: the page asks for nothing', () => {
  expect(others).not.toBeNull();
  expect(others).toEqual([]);
});
