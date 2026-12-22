// F-1153 (ADR 1058 addendum 3): the seven Canvas views of ADR 1056's E2 set, each read whole (the body, no mask) by judgeWide
// of tests/support/quiet-f1153.ts, in the packaged Studio at 1440 by 900 starting its own engine.
//
// - E2w: 0 findings over the seven views.
// - E2g: the guard that nothing was emptied: seven views read, and the run panel's list and the tables of v1-seven-kinds
//   hold the exact run ids in their text (ui/RunId.tsx shows their last characters).
//
// Readings and PNGs go to RCFD_F1153_OUT (default test-results-visual/f1153-whole). Needs rcfd and rcfd-mcp; without them
// the tests are skipped.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { cp, rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { copyExample, findMcp, mcpPids, NO_MCP, repoRoot, scratch, stubDialog } from '../support/project.js';
import { appRoot, findRcfd, killPid, NO_RCFD } from '../support/rcfd.js';
import { launchStudio, type Studio } from '../support/studio.js';
import { collectQuiet, type Collected, type Violation } from '../support/quiet.js';
import { judgeWide } from '../support/quiet-f1153.js';

const rcfd = findRcfd();
const mcp = findMcp();
test.skip(rcfd === null, NO_RCFD);
test.skip(mcp === null, NO_MCP);
test.describe.configure({ mode: 'serial', timeout: 600_000 });

const OUT = process.env['RCFD_F1153_OUT'] || path.join(appRoot, 'test-results-visual', 'f1153-whole');
const RE100 = 'r-20261028T152641-f8c2';
const HEAT = 'r-20261028T152641-3900';
const OTHER = 'r-20261028T152641-5cc1';
const CYL = 'r-20261028T152128-d5cb';
const FAN = 'r-20261030T223519-0489';
const CASE = 'cases/cavity-re100.toml';

/** ADR 1056's E2 set, as tests/e2e/quiet-f995.spec.ts sends it: tag, specification. */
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
let studio: Studio;
let page: Page;
let client: McpClient | null = null;

interface Reading {
  readonly stop: string;
  readonly png: string;
  readonly found: boolean;
  readonly whole: Violation[];
}
const readings: Reading[] = [];
/** E2g: the run ids the lists and tables of v1-seven-kinds hold as text. */
let ids: { list: (string | null)[]; table: (string | null)[] } = { list: [], table: [] };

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
    await c.request('initialize', { protocolVersion: '2025-03-26', capabilities: {}, clientInfo: { name: 'f1153-quiet', version: '0' } });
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

/** Whether every panel of the canvas view `id` holds its view (as tests/e2e/quiet-f995.spec.ts has it). */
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


test.beforeAll(async () => {
  mkdirSync(OUT, { recursive: true });
  dir = await scratch('f1153-whole');
  quick = await copyExample('quick-start', dir);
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
  // the Studio starts its own engine (rcfd serve --ui, which draws mesh pictures), as quiet-f995.spec.ts has it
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
  writeFileSync(path.join(OUT, 'quiet.json'), JSON.stringify({ readings, ids }, null, 2) + '\n');
  client?.close();
  await studio?.app.close();
  for (const p of mcpPids(quick)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});


/** Shows `view`, waits until it is ready and settled, photographs it and reads it whole. */
async function readView(tag: string, view: Record<string, unknown>): Promise<void> {
  const shown = await client!.ok('show_view', { view, reason: `F-1153 whole ${tag}` });
  const id = shown['id'] as string;
  await page.waitForFunction(canvasReady, id, { polling: 200, timeout: 120_000 });
  await settled(page, `[data-canvas-view="${id}"]`);
  await page.mouse.move(1439, 899);
  const png = path.join(OUT, `${tag}.png`);
  await page.screenshot({ path: png, scale: 'css' });
  const whole = (await page.evaluate(collectQuiet, 'body')) as Collected;
  const r: Reading = { stop: tag, png, found: whole.found, whole: judgeWide(whole) };
  readings.push(r);
  console.log(`${tag}: ${r.whole.length} findings${r.whole.map((v) => ` | ${v.rule}/${v.what}: ${v.text.slice(0, 90)}`).join('')}`);
  if (tag === 'v1-seven-kinds') {
    ids = await page.evaluate((v) => {
      const texts = (sel: string) => Array.from(document.querySelectorAll(`[data-canvas-view="${v}"] ${sel}`)).map((e) => e.textContent);
      return { list: texts('.ws-item-id'), table: texts('.ph-run-id') };
    }, id);
  }
}

test('E2w, E2g (visits): the seven views, read whole', async () => {
  await stubDialog(studio.app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 60_000 });
  client = await McpClient.start(mcp!, quick);
  for (const [tag, view] of VIEWS) await readView(tag, view);
});

test('E2w, E2g (ADR 1058 addendum 3): the readings against their registered limits', () => {
  expect.soft(readings.length, 'E2g: the seven views read').toBe(VIEWS.length);
  expect.soft(readings.every((r) => r.found), 'E2g: every root found').toBe(true);
  expect.soft(ids.list, "E2g: the run panel's list holds the exact ids").toEqual(expect.arrayContaining([RE100, HEAT, OTHER, CYL, FAN]));
  expect.soft(ids.table, 'E2g: the table holds the exact ids').toEqual(expect.arrayContaining([HEAT, OTHER]));
  expect.soft(readings.flatMap((r) => r.whole.map((v) => `${r.stop}: ${v.rule}/${v.what}: ${v.text}`)), 'E2w: the whole page holds the widened invariant').toEqual([]);
});
