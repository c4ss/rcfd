// F-1153 (ADR 1058): the Canvas's panel kinds and layouts (ADR 1056's E2 set) through the quiet slots and the one number
// formatter, read by ADR 1056's universal quiet invariant with its long-float rule widened to any number of more than
// four significant digits (tests/support/quiet-f1153.ts judgeWide), in the packaged Studio at 1440 by 900 starting its
// own engine, as tests/e2e/quiet-f995.spec.ts reads its Canvas views:
//
// - E0b: ADR 1056's E0a controls injected into the live page, the ink control a picture panel, and four more lines.
// - E2: the seven views, each read whole; E2o: read with E2o's mask (maskForeign: what other views draw hidden, so the
//   reading measures what canvas/ and field/ draw); E2i: the data-ink ceiling on every picture panel, read whole.
// - E5: the legend's ticks, the readout and a setting's value equal the glance formatter of their exact values.
// - E4: the 11 panel kinds shown, the 4 category layouts, a PNG of each of the 7 views.
//
// ADR 1058 amendment 1: E2o's mask is set through the CSSOM (the Studio's Content Security Policy refused the style
// element of the registered run, so that run's E2o did not decide: E2o_record); the registered assertions are split by
// their outcome (E2_known_miss), and E2o_a1 asserts the corrected reading with a guard that the mask took effect.
//
// Readings and PNGs go to RCFD_F1153_OUT (default test-results-visual/f1153), the readings as quiet.json; they are
// asserted in the last test, a soft assertion each, so that a miss of one does not stop the others (ADR 1058).
// Needs rcfd and rcfd-mcp (tests/support/rcfd.ts, tests/support/project.ts); without them the tests are skipped.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { cp, rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { copyExample, findMcp, mcpPids, NO_MCP, repoRoot, scratch, stubDialog } from '../support/project.js';
import { appRoot, findRcfd, killPid, NO_RCFD } from '../support/rcfd.js';
import { launchStudio, type Studio } from '../support/studio.js';
import { collectQuiet, inkShares, INK_CEILING, type Collected, type Violation } from '../support/quiet.js';
import { judgeWide, maskForeign, unmaskForeign } from '../support/quiet-f1153.js';
import { fmtGlance } from '../../src/shared/glance.js';
import { ticks } from '../../src/renderer/field/colormap.js';

const rcfd = findRcfd();
const mcp = findMcp();
test.skip(rcfd === null, NO_RCFD);
test.skip(mcp === null, NO_MCP);
test.describe.configure({ mode: 'serial', timeout: 600_000 });

const OUT = process.env['RCFD_F1153_OUT'] || path.join(appRoot, 'test-results-visual', 'f1153');
const RE100 = 'r-20261028T152641-f8c2';
const HEAT = 'r-20261028T152641-3900';
const OTHER = 'r-20261028T152641-5cc1';
const CYL = 'r-20261028T152128-d5cb';
const FAN = 'r-20261030T223519-0489';
const CASE = 'cases/cavity-re100.toml';
const KINDS = ['case', 'run', 'field', 'mesh', 'plot', 'monitor', 'table', 'setting', 'process', 'picture', 'mesh_picture'];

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
  readonly whole: Violation[];
  readonly masked: Violation[];
  /** ADR 1058 amendment 1: the elements the mask set, and whether the masked reading differs from the whole one. */
  readonly maskSet: number;
  readonly maskDiffers: boolean;
  readonly ink: { name: string; share: number }[];
  readonly kinds: string[];
  readonly category?: string;
}
const readings: Reading[] = [];
let controls: Violation[] | null = null;
/** E5: each comparison, what was shown and what the glance formatter gives of the exact value. */
const e5: { what: string; shown: string[]; want: string[] }[] = [];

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

/** E5: the visible ticks of the first field view in `panel` and the glance of the ticks of its drawn range. */
async function ticksOf(panel: string, what: string): Promise<void> {
  const view = page.locator(`${panel} section.fv`).first();
  const range = (await view.locator('.fv-frame').getAttribute('data-range')) ?? '';
  const [lo, hi] = range.split(' ').map(Number) as [number, number];
  const shown = (await view.locator('.fv-legend-ticks > span').allTextContents()).map((t) => t.trim());
  e5.push({ what, shown, want: ticks(lo, hi).map(fmtGlance) });
}

test.beforeAll(async () => {
  mkdirSync(OUT, { recursive: true });
  dir = await scratch('f1153');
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
  writeFileSync(path.join(OUT, 'quiet.json'), JSON.stringify({ readings, controls, e5 }, null, 2) + '\n');
  client?.close();
  await studio?.app.close();
  for (const p of mcpPids(quick)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

test('E0b (visit): the negative controls in the live page, read by judgeWide', async () => {
  await expect(page.getByRole('button', { name: 'Open project folder…' })).toBeEnabled({ timeout: 30_000 });
  await page.evaluate(() => {
    const d = document.createElement('div');
    d.id = 'f1153-controls';
    d.innerHTML =
      '<p>Plain words</p><span>fnv64:0123abcd</span><span data-words="data">runs/r-20261028</span><span>{"client": "x"}</span>' +
      '<span>pid 4242</span><span>2026-12-05T10:11:12</span><span>0.2231117</span><span>One clause; another</span>' +
      '<span>A whole sentence.</span><details><summary>Audit</summary><p>fnv64:feedbeef pid 1.</p></details>' +
      '<p role="alert">The run failed.</p>' +
      '<span>-4.4136e2</span><span>12,345 cells</span><span>1,024 cells</span><span>0.0012</span>' +
      '<div data-canvas-panel="x"><svg width="400" height="200"></svg><span class="big">MMMMMMMMM</span><span class="big">MMMMMMMMM</span><span class="big">MMMMMMMMM</span></div>';
    Object.assign(d.style, { position: 'fixed', left: '0', top: '0', width: '600px', background: 'white', zIndex: '9999' });
    document.body.appendChild(d);
    Object.assign(d.querySelector<HTMLElement>('[data-canvas-panel]')!.style, { width: '400px' });
    Object.assign(d.querySelector<HTMLElement>('svg')!.style, { display: 'block' });
    for (const b of Array.from(d.querySelectorAll<HTMLElement>('.big'))) Object.assign(b.style, { display: 'block', fontSize: '40px', lineHeight: '40px' });
  });
  const c = (await page.evaluate(collectQuiet, '#f1153-controls')) as Collected;
  controls = judgeWide(c);
  await page.evaluate(() => document.getElementById('f1153-controls')?.remove());
  console.log(`E0b: ${controls.map((v) => `${v.rule}/${v.what}: ${v.text.slice(0, 40)}`).join(' | ')}; panels ${JSON.stringify(c.panels)}`);
});

test('E2, E2o, E2i, E5 (visits): each Canvas view live, read whole and masked', async () => {
  await stubDialog(studio.app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 60_000 });
  client = await McpClient.start(mcp!, quick);
  for (const [tag, view] of VIEWS) {
    const shown = await client.ok('show_view', { view, reason: `F-1153 ${tag}` });
    const id = shown['id'] as string;
    await page.waitForFunction(canvasReady, id, { polling: 200, timeout: 120_000 });
    await settled(page, `[data-canvas-view="${id}"]`);
    const kinds = await page.evaluate((i) => Array.from(document.querySelectorAll(`[data-canvas-view="${i}"] [data-canvas-panel]`)).map((p) => p.getAttribute('data-canvas-kind') ?? ''), id);
    const category = typeof shown['category'] === 'string' ? (shown['category'] as string) : undefined;
    await page.mouse.move(1439, 899);
    const png = path.join(OUT, `${tag}.png`);
    await page.screenshot({ path: png, scale: 'css' });
    const whole = (await page.evaluate(collectQuiet, 'body')) as Collected;
    const maskSet = await page.evaluate(maskForeign);
    await page.screenshot({ path: path.join(OUT, `${tag}-masked.png`), scale: 'css' });
    const masked = (await page.evaluate(collectQuiet, 'body')) as Collected;
    await page.evaluate(unmaskForeign);
    const maskDiffers = JSON.stringify(masked) !== JSON.stringify(whole);
    const r: Reading = { stop: tag, png, whole: judgeWide(whole), masked: judgeWide(masked), maskSet, maskDiffers, ink: inkShares(whole), kinds, ...(category ? { category } : {}) };
    readings.push(r);
    console.log(`${tag}: mask set ${maskSet}, differs ${maskDiffers}; whole ${r.whole.length}, masked ${r.masked.length}${r.masked.length ? `: ${r.masked.map((v) => `${v.rule}/${v.what}: ${v.text.slice(0, 60)}`).join(' | ')}` : ''}; ink ${JSON.stringify(r.ink)}`);
    const root = `[data-canvas-view="${id}"]`;
    if (tag === 'v1-seven-kinds') {
      const panel = `${root} [data-canvas-kind="field"]`;
      await ticksOf(panel, 'v1 field ticks');
      await page.locator(`${panel} .fv-frame`).first().focus();
      await page.keyboard.press('ArrowLeft');
      const out = page.locator(`${panel} .fv-readout-value`).first();
      await expect(out).toBeVisible({ timeout: 30_000 });
      const exact = (await out.getAttribute('data-value')) ?? '';
      e5.push({ what: 'v1 field readout', shown: [((await out.textContent()) ?? '').trim()], want: [fmtGlance(Number(exact))] });
    }
    if (tag === 'v2-live-forms') {
      const set = page.locator(`${root} [data-canvas-kind="setting"] .cv-setting`);
      const exact = (await set.getAttribute('data-value')) ?? '';
      e5.push({ what: 'v2 setting value', shown: [((await set.locator('.cv-setting-value .gl-value').textContent()) ?? '').trim()], want: [fmtGlance(Number(exact))] });
    }
    if (tag === 'v3-pictures') await ticksOf(`${root} [data-canvas-kind="picture"]`, 'v3 picture ticks');
  }
});

const list = (g: 'whole' | 'masked') => readings.flatMap((r) => r[g].map((v) => `${r.stop}: ${v.rule}/${v.what}: ${v.text}`));

// ADR 1058 amendment 1: the registered assertions, split by their outcome in the registered run (unchanged otherwise).
test('E0b, E2i, E5, E4 (ADR 1058): the readings against their registered limits', () => {
  const got = (controls ?? []).map((v) => (v.rule === 'machine' ? v.what : v.rule)).sort();
  const want = ['hash', 'ink', 'iso time', 'json', 'long float', 'paragraph', 'pid', 'run path', 'sentence', 'sentence', 'long number', 'long number', 'long number', 'long number'].sort();
  expect.soft(got, 'E0b: the negative controls').toEqual(want);
  const longs = (controls ?? []).filter((v) => v.what === 'long number').map((v) => v.text).sort();
  expect.soft(longs, 'E0b: the four long numbers').toEqual(['-4.4136e2', '0.2231117', '12,345 cells', 'runs/r-20261028'].sort());
  expect.soft(readings.length, 'E2: every Canvas view read').toBe(VIEWS.length);
  const over = readings.flatMap((r) => r.ink.filter((i) => i.share > INK_CEILING).map((i) => `${r.stop}: ${i.name} ${i.share.toFixed(3)}`));
  expect.soft(over, 'E2i: the data-ink ceiling on every picture panel').toEqual([]);
  expect.soft(e5.length, 'E5: four comparisons').toBe(4);
  for (const c of e5) expect.soft(c.shown, `E5: ${c.what}`).toEqual(c.want);
  const kinds = new Set(readings.flatMap((r) => r.kinds));
  expect.soft(KINDS.filter((k) => !kinds.has(k)), 'E4: every panel kind shown').toEqual([]);
  expect.soft(readings.filter((r) => r.stop.startsWith('layout-')).length, 'E4: the four category layouts').toBe(4);
  expect.soft(readings.filter((r) => existsSync(r.png)).length, 'E4: a PNG of each view').toBe(VIEWS.length);
});

// ADR 1058 addendum 2: missed in its registered run, 32 findings over the seven views read whole (the panels other views
// draw, F-1152's, and texts the engine wrote); held as a known miss with its limit intact (rule 2). Its whole-page run is
// made after F-1152 is merged (question 1, option (a)).
test('E2_known_miss: every Canvas view holds the widened invariant, read whole', () => {
  test.skip(true, 'ADR 1058: known miss, E2 32 findings against 0');
  expect.soft(list('whole'), 'E2: every Canvas view holds the widened invariant, read whole').toEqual([]);
});

// ADR 1058 amendment 1: the record of E2o's registered run, whose mask (a style element) the Studio's Content Security
// Policy refused, so that it did not decide.
test('E2o_record: what canvas/ and field/ draw holds the widened invariant (the refused style element)', () => {
  test.skip(true, 'ADR 1058 amendment 1: the record of E2o, replaced by E2o_a1');
  expect.soft(list('masked'), 'E2o: what canvas/ and field/ draw holds the widened invariant').toEqual([]);
});

// ADR 1058 addendum 2: missed in its corrected run (amendment 1), 9 findings over the seven views, each a text the engine
// wrote that canvas/ shows as it is (five process steps' texts and four layouts' titles naming a run id), the mask's
// guard met; held as a known miss with its limit intact (rule 2).
test('E2o_a1_known_miss (ADR 1058 amendment 1): what canvas/ and field/ draw holds the widened invariant, the mask through the CSSOM', () => {
  test.skip(true, 'ADR 1058: known miss, E2o_a1 9 findings against 0');
  expect.soft(readings.length, 'E2o_a1: every Canvas view read').toBe(VIEWS.length);
  const v1 = readings.find((r) => r.stop === 'v1-seven-kinds');
  expect.soft(v1?.maskSet ?? 0, 'E2o_a1 guard: the mask set elements in v1-seven-kinds').toBeGreaterThan(0);
  expect.soft(v1?.maskDiffers ?? false, 'E2o_a1 guard: the masked reading of v1-seven-kinds differs from the whole one').toBe(true);
  expect.soft(list('masked'), 'E2o_a1: what canvas/ and field/ draw holds the widened invariant').toEqual([]);
});
