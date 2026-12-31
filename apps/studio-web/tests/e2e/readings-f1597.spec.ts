// F-1597 (ADR 1682): what Claude reads at a place, seen in the windows, driven from the packaged rcfd-mcp in the packaged
// Studio, on the wing of F-1421.
//
// - G17: marks, value, unit and reason, and the view goes there; not in a window the person has touched, nor switched off.
// - G18: a reading behind the wing is seen free; the camera in the person's hand; "Resume following".
// - G19: back to an older reading, and a probe made of it.
// - G20: a section and a patch, with the clock at another time.
//
// Skipped only when out/packaged has no engine.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { launchStudio, packagedBin, type Studio } from '../support/studio.js';
import { emptyProject, mcpPids, scratch, stubDialog } from '../support/project.js';
import { killIfRcfd, killPid } from '../support/rcfd.js';
import { endProjectRunner } from '../support/runner.js';
import { until } from '../support/fake-service.js';
import { snapshotDirs } from '../support/rts-decode.js';
import { FLOW_CASE, writeWing } from '../support/wing-f1421.js';
import { fmtGlance } from '../../src/shared/glance.js';
import { engineFile } from '../../scripts/installer-config.mjs';

const bin = packagedBin();
const mcp = path.join(bin, engineFile('rcfd-mcp'));
test.skip(!existsSync(mcp), `out/packaged has no engine (${bin}): packaged with --no-engine`);
test.describe.configure({ mode: 'serial', timeout: 240_000 });

/** Snapshots of the run in time. */
const STORED = 12;
const CASE = 'cases/wing-time.toml';

let dir = '';
let project = '';
let userData = '';
let studio: Studio;
let client: McpClient;

/** A minimal MCP client over stdio (as in clock-f1423.spec.ts). */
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
  static async start(): Promise<McpClient> {
    const c = new McpClient(spawn(mcp, ['--project', project], { cwd: project, windowsHide: true }));
    await c.request('initialize', { protocolVersion: '2025-03-26', capabilities: {}, clientInfo: { name: 'claude-code-stand-in', version: '0' } });
    c.child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' })}\n`);
    return c;
  }
  request(method: string, params: unknown): Promise<Record<string, unknown>> {
    const id = ++this.n;
    return new Promise((resolve, reject) => {
      const t = setTimeout(() => reject(new Error(`${method}: no answer in 90 s`)), 90_000);
      this.waiting.set(id, (m) => {
        clearTimeout(t);
        resolve(m);
      });
      this.child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id, method, params })}\n`);
    });
  }
  async call(name: string, args: Record<string, unknown>): Promise<{ isError: boolean; answer: Record<string, unknown> }> {
    const m = await this.request('tools/call', { name, arguments: args });
    const r = m['result'] as { isError?: boolean; structuredContent?: Record<string, unknown> } | undefined;
    if (!r) throw new Error(`${name}: ${JSON.stringify(m).slice(0, 800)}`);
    return { isError: r.isError === true, answer: r.structuredContent ?? {} };
  }
  async ok(name: string, args: Record<string, unknown>): Promise<Record<string, unknown>> {
    const r = await this.call(name, args);
    if (r.isError) throw new Error(`${name}: ${JSON.stringify(r.answer).slice(0, 800)}`);
    return r.answer;
  }
  async close(): Promise<void> {
    if (this.child.exitCode !== null || this.child.signalCode !== null) return;
    const ended = new Promise<void>((done) => this.child.once('exit', () => done()));
    this.child.stdin.end();
    if (this.child.pid) killPid(this.child.pid);
    await ended;
  }
}

const ENGINE_VARS = ['RCFD_BIN', 'RCFD_MCP_BIN', 'RCFD_RUNNER_BIN'] as const;
const savedEngineVars: Partial<Record<(typeof ENGINE_VARS)[number], string>> = {};

/** The flow case of the wing as a flow in time: `steps` of 0.01 s, stored every `every` steps. */
function writeCase(steps: number, every: number): void {
  let text = readFileSync(path.join(project, FLOW_CASE), 'utf8');
  for (const [a, b] of [
    ['algorithm = "simplec"', 'algorithm = "piso"'],
    ['max_iterations = 40', `dt = 0.01\nend_time = ${steps / 100}`],
    ['store_interval = 20', `store_interval = ${every}`],
  ] as const) {
    if (!text.includes(a)) throw new Error(`the wing's flow case has no '${a}'`);
    text = text.replace(a, b);
  }
  writeFileSync(path.join(project, CASE), text);
}

test.beforeAll(async () => {
  for (const k of ENGINE_VARS) {
    const v = process.env[k];
    if (v !== undefined) savedEngineVars[k] = v;
    delete process.env[k];
  }
  dir = await scratch('readings-f1597');
  project = await emptyProject(dir, 'Wing');
  userData = path.join(dir, 'user-data');
  writeWing(project);
  studio = await launchStudio({}, [`--user-data-dir=${userData}`]);
  await stubDialog(studio.app, project);
  await studio.page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(studio.page.getByRole('heading', { level: 1, name: /Wing/ })).toBeVisible({ timeout: 30_000 });
  client = await McpClient.start();
});

test.afterAll(async () => {
  try {
    await client?.close();
    await studio?.app.close().catch(() => undefined);
    for (const p of mcpPids(project)) killPid(p);
    const record = path.join(userData, 'service', 'service.json');
    if (existsSync(record)) {
      const pid = (JSON.parse(readFileSync(record, 'utf8')) as { pid?: number }).pid;
      if (typeof pid === 'number') killIfRcfd(pid);
    }
  } finally {
    await endProjectRunner(project);
    await rm(dir, { recursive: true, force: true }).catch(() => undefined);
    Object.assign(process.env, savedEngineVars);
  }
});

const pageOf = (name: string) => until(() => studio.app.windows().find((p) => p.url().endsWith(`#/window/${name}`)) ?? null, 15_000, `the page of ${name}`);
const scene = (run: string) => ({ version: 1, run, objects: { wing: { show: 'surface', patch: 'wing', field: 'p' } } });
const shows = (page: Page, snapshot: number) => expect(page.locator('.sc-clock')).toHaveAttribute('data-snapshot', String(snapshot), { timeout: 15_000 });

async function computed(kase: string): Promise<string> {
  const run = (await client.ok('start_run', { case: kase, reason: 'F-1597 e2e' }))['run'] as string;
  let w: Record<string, unknown> = {};
  for (let i = 0; i < 10 && w['terminal'] !== true; i++) w = await client.ok('wait_run', { run, timeout_s: 60 });
  expect(w['terminal']).toBe(true);
  return run;
}

const frameOf = (page: Page) => page.locator('.sc-frame');
const viewIn = (page: Page) => frameOf(page).getAttribute('data-view');
const still = (page: Page) => expect(frameOf(page)).toHaveAttribute('data-gliding', 'false');
/** The mark of place `i` of reading `n`. */
const markOf = (page: Page, n: number, i = 0) => page.locator(`[data-read="${n}:${i}"]`);
/** Where the dot of a mark is, from -1 to 1 each way. */
async function placeIn(page: Page, n: number): Promise<readonly [number, number]> {
  const [f, d] = [(await frameOf(page).boundingBox())!, (await markOf(page, n).locator('.sc-dot').boundingBox())!];
  return [(2 * (d.x + d.width / 2 - f.x)) / f.width - 1, (2 * (d.y + d.height / 2 - f.y)) / f.height - 1];
}
/** It is in the middle six tenths, to a pixel. */
async function inMiddle(page: Page, n: number): Promise<void> {
  await expect(async () => {
    await expect(frameOf(page)).toHaveAttribute('data-gliding', 'false');
    for (const x of await placeIn(page, n)) expect(Math.abs(x)).toBeLessThanOrEqual(0.61);
  }).toPass({ timeout: 15_000 });
}
/** The number of the newest reading, from the engine's files. */
function newest(): number {
  const all = readdirSync(path.join(project, '.rcfd', 'readings')).flatMap((f) => (/^\d+\.json$/.test(f) ? [Number.parseInt(f, 10)] : []));
  return Math.max(...all);
}
async function sample(args: Record<string, unknown>): Promise<{ n: number; answer: Record<string, unknown> }> {
  const answer = await client.ok('sample_field', args);
  return { n: newest(), answer };
}
const first = (a: Record<string, unknown>) => (a['samples'] as Record<string, unknown>[])[0]!;
const open = async (window: string, run: string): Promise<Page> => {
  await client.ok('open_window', { window, scene: scene(run) });
  const page = await pageOf(window);
  await expect(frameOf(page)).toHaveAttribute('data-drawn', /wing/, { timeout: 30_000 });
  await still(page);
  return page;
};

/** The window is closed once the engine knows that the person has given the camera back. */
const closed = (window: string) => expect.poll(async () => (await client.call('close_window', { window })).isError, { timeout: 15_000 }).toBe(false);

let steady = '';
/** In the air, far from the wing that the camera shows. */
const AWAY = [1.8, 1.8, 0.5] as const;

test('G17: a reading appears and the view goes to it, unless the person has the window', async () => {
  steady = await computed(FLOW_CASE);
  const [free, touched] = [await open('free', steady), await open('touched', steady)];
  await frameOf(touched).focus();
  await touched.keyboard.press('ArrowRight');
  await expect(frameOf(touched)).toHaveAttribute('data-gliding', 'false');
  const [was, own] = [await viewIn(free), await viewIn(touched)];

  const { n, answer } = await sample({ run: steady, field: 'p', points: [AWAY], reason: 'the far wake' });
  expect(answer).toMatchObject({ windows: ['free', 'touched'], followed: true });
  const s = first(answer);
  for (const page of [free, touched]) {
    const mark = markOf(page, n);
    await expect(mark).toHaveAttribute('data-step', '0', { timeout: 15_000 });
    await expect(mark).toHaveAttribute('data-value', String(s['value']));
    await expect(page.locator(`[data-reading="${n}"]`)).toContainText('the far wake');
    await expect(page.locator(`[data-reading="${n}"]`)).toContainText(`${fmtGlance(s['value'] as number)} ${String(answer['unit'])}`);
  }
  await inMiddle(free, n);
  expect(await viewIn(free)).not.toBe(was);
  await expect(markOf(free, n)).toContainText('the far wake');
  await expect(markOf(free, n)).toContainText(String(answer['unit']));
  expect(await viewIn(touched)).toBe(own);
  await expect(touched.locator('.sc-reads')).toHaveAttribute('data-paused', 'true');
  await free.screenshot({ path: test.info().outputPath('free.png') });

  // switched off by the person: it is so for the project
  await free.getByRole('button', { name: 'Follow readings' }).click();
  await expect(free.locator('.sc-reads')).toHaveAttribute('data-follow', 'false', { timeout: 15_000 });
  const off = await viewIn(free);
  const next = await sample({ run: steady, field: 'p', points: [[0.1, -0.9, -0.4]] });
  expect(next.answer).toMatchObject({ windows: ['free', 'touched'], followed: false });
  await expect(markOf(free, next.n)).toHaveAttribute('data-step', '0', { timeout: 15_000 });
  await expect(free.locator(`[data-reading="${next.n}"]`)).toContainText('no reason given');
  await still(free);
  expect(await viewIn(free)).toBe(off);
  await free.getByRole('button', { name: 'Follow readings' }).click();
  await expect(free.locator('.sc-reads')).toHaveAttribute('data-follow', 'true', { timeout: 15_000 });
  await client.ok('close_window', { window: 'free' });
  // the person holds the camera of the other, so no tool closes it (ADR 1556 D7) until they give it back
  expect(await client.call('close_window', { window: 'touched' })).toMatchObject({ isError: true, answer: { error: { code: 1004, data: { held_by: 'person', control: 'camera', window: 'touched' } } } });
  await touched.getByRole('button', { name: 'Follow Claude' }).click();
  await closed('touched');
});

test('G18: a reading behind the wing is seen free, and the camera stays in the person’s hand', async () => {
  const page = await open('behind', steady);
  const { eye } = JSON.parse((await viewIn(page))!) as { eye: [number, number, number] };
  // on the line from the eye through the middle of the wing, beyond it
  const middle = [0.5, 0.2, 0.05];
  const way = middle.map((x, k) => x - eye[k]!);
  const far = Math.hypot(...way);
  const out = Math.min(...way.map((w, k) => (w === 0 ? Infinity : ([0.5, 0.2, 0.05][k]! * far) / Math.abs(w))));
  const at = middle.map((x, k) => x + (way[k]! / far) * (out + 0.1));
  const { n } = await sample({ run: steady, field: 'p', points: [at], reason: 'behind the wing' });
  await expect(markOf(page, n)).toHaveAttribute('data-step', '0', { timeout: 15_000 });
  await inMiddle(page, n);
  await expect(frameOf(page)).toHaveAttribute('data-faded', 'wing');
  await page.screenshot({ path: test.info().outputPath('behind.png') });

  await frameOf(page).focus();
  await page.keyboard.press('ArrowRight');
  await still(page);
  const own = await viewIn(page);
  const two = [await sample({ run: steady, field: 'p', points: [[1.8, -0.9, 0.5]] }), await sample({ run: steady, field: 'p', points: [AWAY] })];
  for (const r of two) await expect(page.locator(`[data-reading="${r.n}"]`)).toBeVisible({ timeout: 15_000 });
  await page.waitForTimeout(2000);
  expect(await viewIn(page)).toBe(own);
  await page.getByRole('button', { name: 'Resume following' }).click();
  await inMiddle(page, two[1]!.n);
  expect(await viewIn(page)).not.toBe(own);
  await expect(page.getByRole('button', { name: 'Resume following' })).toHaveCount(0);
  await closed('behind');
});

test('G19: back to an older reading, and a probe made of it', async () => {
  const page = await open('steps', steady);
  const at = [0.3, 0.7, 0.3];
  const old = await sample({ run: steady, field: 'p', points: [at], reason: 'behind the edge' });
  const later = await sample({ run: steady, field: 'p', points: [AWAY] });
  await expect(markOf(page, later.n)).toHaveAttribute('data-step', '0', { timeout: 15_000 });
  await page.getByRole('button', { name: 'Earlier reading' }).click();
  await expect(markOf(page, old.n)).toHaveAttribute('data-step', '0');
  await expect(markOf(page, later.n)).toHaveAttribute('data-step', '1');
  await expect(page.locator(`[data-reading="${old.n}"]`)).toHaveAttribute('data-looked', 'true');
  await inMiddle(page, old.n);
  await page.getByRole('button', { name: 'Make this place a probe' }).click();
  const name = `reading-${old.n}`;
  await expect(page.locator(`[data-probe="${name}"]`)).toHaveCount(1, { timeout: 15_000 });
  const { windows } = (await client.ok('list_windows', {})) as { windows: { name: string; probes?: Record<string, Record<string, unknown>> }[] };
  const probe = windows.find((w) => w.name === 'steps')!.probes![name]!;
  expect(probe).toMatchObject({ point: at, field: 'p', value: first(old.answer)['value'], cell: first(old.answer)['cell'] });
  const journal = readFileSync(path.join(project, '.rcfd', 'edits.jsonl'), 'utf8').trim().split('\n');
  expect(journal.filter((l) => l.includes(name)).join('\n')).toContain('pinned by the person in the window');
  await client.ok('close_window', { window: 'steps' });
});

test('G20: a section and a patch, with the clock at another time', async () => {
  writeCase(5 * STORED, 5);
  const run = await computed(CASE);
  const times = snapshotDirs(path.join(project, 'runs', run, 'fields')).map((s) => s.time);
  const page = await open('cuts', run);
  await client.ok('seek', { to: { snapshot: 4 } });
  await shows(page, 4);
  const said = `read at ${fmtGlance(times[4]! * 1000)} ms`;
  const cut = await sample({ run, field: 'p', snapshot: 4, line: { from: [1.2, 0.2, 0], to: [1.6, 0.2, 0], n: 2, mean: 'plane' }, reason: 'the pressure behind the tip' });
  await expect(markOf(page, cut.n)).toHaveAttribute('data-value', String(first(cut.answer)['mean']), { timeout: 15_000 });
  await expect(markOf(page, cut.n).locator('.sc-read-when')).toHaveText(`at ${fmtGlance(times[4]! * 1000)} ms`);
  await client.ok('seek', { to: { snapshot: 9 } });
  await shows(page, 9);
  await expect(markOf(page, cut.n).locator('.sc-read-when')).toHaveText(said);
  await expect(markOf(page, cut.n)).toHaveAttribute('data-value', String(first(cut.answer)['mean']));
  const shape = page.locator(`[data-shape="${cut.n}"]`);
  await expect(shape).toHaveAttribute('data-closed', 'true');
  await expect(shape).toHaveAttribute('d', /^M[^Z]+Z/);
  await inMiddle(page, cut.n);
  await page.screenshot({ path: test.info().outputPath('section.png') });

  const patch = await sample({ run, field: 'p', snapshot: 4, line: { patch: 'wing' }, reason: 'the whole wing' });
  await expect(page.locator(`[data-reading="${patch.n}"]`)).toContainText(said, { timeout: 15_000 });
  await expect(page.locator(`[data-reading="${patch.n}"]`)).toContainText('mean over patch wing');
  await expect(frameOf(page)).toHaveAttribute('data-lit', 'true', { timeout: 15_000 });
  await page.screenshot({ path: test.info().outputPath('patch.png') });
});
