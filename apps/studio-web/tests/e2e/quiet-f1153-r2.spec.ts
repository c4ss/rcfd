// F-1153 (ADR 1063): what canvas/ and field/ draw on the Canvas views of ADR 1058 (ADR 1056's E2 set) and on one more,
// v4-changed, which holds a journaled change (edit_case of physics.nu with a reason before show_view), so that a change
// line is drawn; each read with ADR 1058 amendment 1's mask (maskForeign, through the CSSOM) by judgeWide, as ADR 1058's
// E2o_a1, in the packaged Studio at 1440 by 900 starting its own engine.
//
// - E2o_r2: 0 findings over the eight views; guard: the mask took effect in v1-seven-kinds, and v4-changed's setting
//   panel holds edit_case's change line.
// - E7: the exact text of a step or a canvas title holding a run id is in its provenance (data-text, data-title), and
//   the step's pick button keeps its text.
//
// Readings and PNGs go to RCFD_F1153_OUT (default test-results-visual/f1153-r2), the readings as quiet.json; they are
// asserted in the last test, a soft assertion each. Needs rcfd and rcfd-mcp; without them the tests are skipped.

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
import { judgeWide, maskForeign, unmaskForeign } from '../support/quiet-f1153.js';

const rcfd = findRcfd();
const mcp = findMcp();
test.skip(rcfd === null, NO_RCFD);
test.skip(mcp === null, NO_MCP);
test.describe.configure({ mode: 'serial', timeout: 600_000 });

const OUT = process.env['RCFD_F1153_OUT'] || path.join(appRoot, 'test-results-visual', 'f1153-r2');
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
  readonly masked: Violation[];
  readonly maskSet: number;
  readonly maskDiffers: boolean;
}
const readings: Reading[] = [];
/** E7: each comparison, its exact text and what the page holds. */
const e7: { what: string; want: string; got: string | null }[] = [];
/** E2o_r2's guard: whether v4-changed's setting panel held edit_case's change line. */
const guard = { changeLine: false };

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
  dir = await scratch('f1153-r2');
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
  writeFileSync(path.join(OUT, 'quiet.json'), JSON.stringify({ readings, e7, guard }, null, 2) + '\n');
  client?.close();
  await studio?.app.close();
  for (const p of mcpPids(quick)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});


/** Shows `view`, waits until it is ready and settled, photographs it and reads it masked. */
async function readView(tag: string, view: Record<string, unknown>): Promise<string> {
  const shown = await client!.ok('show_view', { view, reason: `F-1153 r2 ${tag}` });
  const id = shown['id'] as string;
  await page.waitForFunction(canvasReady, id, { polling: 200, timeout: 120_000 });
  if (tag === 'v4-changed') {
    guard.changeLine = await page
      .waitForFunction((i) => !!document.querySelector(`[data-canvas-view="${i}"] [data-canvas-kind="setting"] .cv-change[data-who="edit_case"]`), id, { polling: 200, timeout: 30_000 })
      .then(() => true)
      .catch(() => false);
  }
  await settled(page, `[data-canvas-view="${id}"]`);
  await page.mouse.move(1439, 899);
  const png = path.join(OUT, `${tag}.png`);
  await page.screenshot({ path: png, scale: 'css' });
  const whole = (await page.evaluate(collectQuiet, 'body')) as Collected;
  const maskSet = await page.evaluate(maskForeign);
  const masked = (await page.evaluate(collectQuiet, 'body')) as Collected;
  await page.evaluate(unmaskForeign);
  const r: Reading = { stop: tag, png, masked: judgeWide(masked), maskSet, maskDiffers: JSON.stringify(masked) !== JSON.stringify(whole) };
  readings.push(r);
  console.log(`${tag}: mask set ${maskSet}, differs ${r.maskDiffers}; masked ${r.masked.length}${r.masked.length ? `: ${r.masked.map((v) => `${v.rule}/${v.what}: ${v.text.slice(0, 80)}`).join(' | ')}` : ''}`);
  // E7: the exact text of a canvas title holding a run id, and of each step holding one
  const root = `[data-canvas-view="${id}"]`;
  const title = await page.evaluate((s) => document.querySelector(`${s} .cv-title`)?.textContent ?? null, root);
  if (title !== null && /r-\d{8}T\d{6}-[0-9a-f]{4}/.test(title)) {
    e7.push({ what: `${tag} title`, want: title, got: await page.evaluate((s) => document.querySelector(`${s} details.gl-audit[data-title]`)?.getAttribute('data-title') ?? null, root) });
  }
  if (tag === 'v2-live-forms') {
    const read = await client!.ok('read_view', {});
    const steps = ((read['process'] as { steps: { i: number; phase: string; text: string }[] }[] | undefined)?.[0]?.steps ?? []);
    for (const s of steps) {
      const li = `${root} [data-canvas-kind="process"] li[data-step="${s.i}"]`;
      const pick = await page.evaluate((q) => document.querySelector(`${q} > button`)?.textContent ?? null, li);
      e7.push({ what: `step ${s.i} pick text`, want: `${s.phase} ${s.text}`, got: pick });
      if (/r-\d{8}T\d{6}-[0-9a-f]{4}/.test(s.text)) {
        e7.push({ what: `step ${s.i} provenance`, want: s.text, got: await page.evaluate((q) => document.querySelector(`${q} > details.gl-audit[data-text]`)?.getAttribute('data-text') ?? null, li) });
      }
    }
  }
  return id;
}

test('E2o_r2, E7 (visits): the seven views of ADR 1058 and v4-changed, read masked', async () => {
  await stubDialog(studio.app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 60_000 });
  client = await McpClient.start(mcp!, quick);
  for (const [tag, view] of VIEWS) await readView(tag, view);
  // v4-changed: a journaled change of the case's setting, then a view of it (canvas-f978.spec.ts's edit, canvas-f979's panel)
  const hash = (await client.ok('read_project_file', { path: CASE }))['hash'];
  await client.ok('edit_case', { path: CASE, base_hash: hash, set: { 'physics.nu': 0.005 }, reason: 'F-1153 r2: a journaled change' });
  await readView('v4-changed', { version: 1, title: 'Changed', layout: { columns: 2 }, panels: [{ kind: 'setting', case: CASE, setting: 'physics.nu' }, { kind: 'mesh', case: CASE }] });
});

test('E2o_r2, E7 (ADR 1063): the readings against their registered limits', () => {
  expect.soft(readings.length, 'E2o_r2: the eight views read').toBe(VIEWS.length + 1);
  const v1 = readings.find((r) => r.stop === 'v1-seven-kinds');
  expect.soft(v1?.maskSet ?? 0, 'E2o_r2 guard: the mask set elements in v1-seven-kinds').toBeGreaterThan(0);
  expect.soft(v1?.maskDiffers ?? false, 'E2o_r2 guard: the masked reading of v1-seven-kinds differs from the whole one').toBe(true);
  expect.soft(guard.changeLine, "E2o_r2 guard: v4-changed's setting panel holds edit_case's change line").toBe(true);
  expect.soft(readings.flatMap((r) => r.masked.map((v) => `${r.stop}: ${v.rule}/${v.what}: ${v.text}`)), 'E2o_r2: what canvas/ and field/ draw holds the widened invariant').toEqual([]);
  expect.soft(e7.length, 'E7: comparisons made').toBeGreaterThan(0);
  expect.soft(e7.filter((c) => c.got !== c.want), 'E7: the exact texts').toEqual([]);
});
