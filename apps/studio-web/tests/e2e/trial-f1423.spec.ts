// F-1423 (ADR 1556): the trial of the windows as docs/windows-trial.md tells it. The command makes the project and computes
// its runs; the packaged Studio is started on it as the command starts it; the ten steps are gone through by the calls that
// Claude would make and by the hands of the page. T1 and T2: the project. T4: the steps. T6 to T9: the words that took a
// control back, in every open window, until the person answers.
//
// Skipped only when out/packaged has no engine. The project lies in test-results, which Playwright empties before a run.
import { _electron as electron, expect, test, type Page } from '@playwright/test';
import { execFile, spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import readline from 'node:readline';
import path from 'node:path';
import { promisify } from 'node:util';
import { FLOW_CASE, SOLID_CASE, runOf } from '../../scripts/windows-trial.mjs';
import { engineFile } from '../../scripts/installer-config.mjs';
import { until } from '../support/fake-service.js';
import { mcpPids } from '../support/project.js';
import { appRoot, killIfRcfd, killPid } from '../support/rcfd.js';
import { decodeField64, snapshotDirs } from '../support/rts-decode.js';
import { endProjectRunner } from '../support/runner.js';
import { launchArgs } from '../support/launch.js';
import { packagedBin, type Studio } from '../support/studio.js';

const bin = packagedBin();
const mcp = path.join(bin, engineFile('rcfd-mcp'));
test.skip(!existsSync(mcp), `out/packaged has no engine (${bin}): packaged with --no-engine`);
test.describe.configure({ mode: 'serial', timeout: 700_000 });

/** ADR 1556 T1: computing both runs. */
const COMPUTE_S = 600;
/** ADR 1556 T2. */
const STORED = 20;
/** ADR 1556 T6: from the answer to the sentence in every open window. */
const SAID_MS = 1600;

const at = path.join(appRoot, 'test-results', 'trial-f1423');
const project = path.join(at, 'wing');
const userData = path.join(at, 'user-data');
const command = (...flags: string[]) => promisify(execFile)(process.execPath, [path.join(appRoot, 'scripts', 'windows-trial.mjs'), `--folder=${project}`, ...flags], { timeout: 650_000 });
const fields = (id: string) => path.join(project, 'runs', id, 'fields');

let studio: Studio;
let client: McpClient;
let flow = '';
let wing: Page;
let history: Page;

/** A minimal MCP client over stdio (as in clock-f1423.spec.ts). */
class McpClient {
  private n = 0;
  private readonly waiting = new Map<number, (m: Record<string, unknown>) => void>();
  private constructor(readonly child: ChildProcessWithoutNullStreams) {
    readline.createInterface({ input: child.stdout }).on('line', (l) => {
      const m = JSON.parse(l) as Record<string, unknown>;
      this.waiting.get(m['id'] as number)?.(m);
      this.waiting.delete(m['id'] as number);
    });
  }
  /** As the project's .mcp.json tells Claude Code to start it. */
  static async start(): Promise<McpClient> {
    const { mcpServers } = JSON.parse(readFileSync(path.join(project, '.mcp.json'), 'utf8')) as { mcpServers: Record<string, { command: string; args: string[] }> };
    const s = mcpServers['rcfd-project']!;
    const c = new McpClient(spawn(s.command, s.args, { cwd: project, windowsHide: true }));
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
    const r = (await this.request('tools/call', { name, arguments: args }))['result'] as { isError?: boolean; structuredContent?: Record<string, unknown> };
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

test.afterAll(async () => {
  await client?.close();
  await studio?.app.close().catch(() => undefined);
  for (const p of mcpPids(project)) killPid(p);
  const record = path.join(userData, 'service', 'service.json');
  if (existsSync(record)) {
    const { pid } = JSON.parse(readFileSync(record, 'utf8')) as { pid?: number };
    if (typeof pid === 'number') killIfRcfd(pid);
  }
  await endProjectRunner(project);
});

const pageOf = (name: string) => until(() => studio.app.windows().find((p) => p.url().endsWith(`#/window/${name}`)) ?? null, 15_000, `the page of ${name}`);
const bar = (page: Page) => page.locator('.sc-clock');
const shows = (page: Page, snapshot: number) => expect(bar(page)).toHaveAttribute('data-snapshot', String(snapshot), { timeout: 30_000 });
const mode = (page: Page, m: string) => expect(bar(page)).toHaveAttribute('data-mode', m, { timeout: 15_000 });
const view = async (page: Page) => JSON.parse((await page.locator('.sc-frame').getAttribute('data-view'))!) as { eye: number[]; target: number[] };
const follow = (page: Page) => page.getByRole('button', { name: 'Follow Claude' });
const held = async () => Object.keys(((await client.ok('list_windows', {}))['stage'] as { held: Record<string, unknown> }).held).sort();

/** The person turns the picture with the arrow keys. */
async function turn(page: Page): Promise<void> {
  await page.locator('.sc-frame').focus();
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('ArrowUp');
}

/** The words that took a control back stand in both windows, soon after the answer; gives the largest delay. */
async function said(words: string, what: string): Promise<void> {
  const t0 = Date.now();
  const text = `Claude moves ${what} again, because it says you asked: "${words}"`;
  const ms = await Promise.all(
    [wing, history].map(async (p) => {
      await p.waitForFunction((t) => [...document.querySelectorAll('[data-taken] > span')].some((e) => e.textContent === t), text, { polling: 10, timeout: 30_000 });
      return Date.now() - t0;
    }),
  );
  console.log(`T6: "${text}" in both windows ${ms.join(' and ')} ms after the answer (limit ${SAID_MS})`);
  expect(Math.max(...ms)).toBeLessThanOrEqual(SAID_MS);
}

test('T1, T2: one command makes the project and computes both runs, and a second call computes nothing', async () => {
  const { stdout } = await command('--no-build', '--no-open');
  console.log(stdout);
  const s = Number(/computed in ([\d.]+) s/.exec(stdout)![1]);
  console.log(`T1: computed in ${s} s (limit ${COMPUTE_S})`);
  expect(s).toBeLessThanOrEqual(COMPUTE_S);
  flow = runOf(project, FLOW_CASE)!;
  expect(flow).not.toBeNull();
  expect(runOf(project, SOLID_CASE)).not.toBeNull();
  const again = (await command('--no-build', '--no-open')).stdout;
  expect(again).not.toContain('computing');

  const stored = snapshotDirs(fields(flow));
  const lift = readFileSync(path.join(project, 'runs', flow, 'residuals.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l) as { step: number; monitors?: { lift?: number } }).filter((l) => l.monitors?.lift !== undefined);
  const best = lift.reduce((x, y) => (y.monitors!.lift! > x.monitors!.lift! ? y : x));
  console.log(`T2: ${stored.length} snapshots; the largest lift ${best.monitors!.lift} at step ${best.step} of ${lift.at(-1)!.step}`);
  expect(stored.length).toBeGreaterThanOrEqual(STORED);
  expect(best.step).toBeGreaterThan(stored[0]!.step);
  expect(best.step).toBeLessThan(stored.at(-1)!.step);
});

test('T4, steps 1 to 4: the wing, its stress and back, two probes and their curves', async () => {
  // as the command starts it: the program and the folder
  // (launchStudio waits for the page without a project, which this start does not have, or only for a moment)
  const { executable } = JSON.parse(readFileSync(path.join(appRoot, 'out', 'packaged.json'), 'utf8')) as { executable: string };
  const env = Object.fromEntries(Object.entries(process.env).filter((e): e is [string, string] => e[1] !== undefined && !e[0].startsWith('RCFD_STUDIO_')));
  const app = await electron.launch({ executablePath: executable, ...launchArgs([`--user-data-dir=${userData}`, '--pages', project]), env: { ...env, RCFD_STUDIO_CLAUDE: path.join(at, 'no-claude', 'claude.exe') } });
  studio = { app, page: await app.firstWindow() };
  await expect(studio.page.getByRole('heading', { level: 1, name: /Wing trial/ })).toBeVisible({ timeout: 30_000 });
  client = await McpClient.start();
  await client.ok('open_window', { window: 'wing', scene: { version: 1, run: flow, objects: { wing: { show: 'surface', patch: 'wing', field: 'p' } } } });
  wing = await pageOf('wing');
  await wing.emulateMedia({ reducedMotion: 'no-preference' });
  await expect(wing.locator('.sc-frame')).toHaveAttribute('data-drawn', /^wing:p:/, { timeout: 30_000 });
  await wing.screenshot({ path: test.info().outputPath('step-1.png') });

  await client.ok('change_scene', { window: 'wing', object: 'wing', set: { run: runOf(project, SOLID_CASE), patch: null, field: 'von_mises' } });
  await expect(wing.locator('.sc-frame')).toHaveAttribute('data-drawn', /^wing:von_mises:/, { timeout: 30_000 });
  await turn(wing);
  const mine = await view(wing);
  await wing.screenshot({ path: test.info().outputPath('step-2.png') });
  await client.ok('change_scene', { window: 'wing', object: 'wing', set: { run: null, patch: 'wing', field: 'p' } });
  await expect(wing.locator('.sc-frame')).toHaveAttribute('data-drawn', /^wing:p:/, { timeout: 30_000 });
  expect(await view(wing)).toEqual(mine);

  const a = (await client.ok('place_probe', { window: 'wing', probe: 'leading-edge', patch: 'wing', side: 'upstream', field: 'p' })) as unknown as { cell: number };
  await client.ok('place_probe', { window: 'wing', probe: 'behind', at: [0.5, 0.7, 0.05], field: 'p', curve: 'history' });
  history = await pageOf('history');
  await expect(history.locator('.plot-legend [data-probe]')).toHaveCount(2, { timeout: 30_000 });
  const mark = wing.locator('[data-probe="leading-edge"]');
  const snapshot = Number(await mark.getAttribute('data-snapshot'));
  await expect(mark.locator('[data-value]')).toHaveAttribute('data-value', String(decodeField64(fields(flow), snapshot, 'p')[a.cell]));
  await follow(wing).click();
  await expect(follow(wing)).toHaveCount(0);
});

test('T4, step 5: a run watched as it grows, and stopped by hand', async () => {
  const run = (await client.ok('start_run', { case: FLOW_CASE, set: ['solver.end_time=600'], reason: 'the trial: a run to watch' }))['run'] as string;
  await until(() => (existsSync(path.join(fields(run), 'store.rts')) && snapshotDirs(fields(run)).length > 0 ? true : null), 120_000, 'the first snapshot');
  await client.ok('open_window', { window: 'wing', scene: { version: 1, run, objects: { wing: { show: 'surface', patch: 'wing', field: 'p' } } } });
  await expect(bar(wing)).toHaveAttribute('data-run', run, { timeout: 15_000 });
  const from = Number(await bar(wing).getAttribute('data-snapshot'));
  await until(async () => (Number(await bar(wing).getAttribute('data-snapshot')) >= from + 2 ? true : null), 120_000, 'two more snapshots');
  await wing.getByRole('button', { name: 'Stop…' }).click();
  await wing.getByRole('button', { name: 'Stop the run' }).click();
  await until(() => ((JSON.parse(readFileSync(path.join(project, 'runs', run, 'status.json'), 'utf8')) as { state: string }).state === 'cancelled' ? true : null), 60_000, 'the end of the run');
});

test('T4, steps 6 to 8: a replay, the camera in the hand, the clock in the hand, and the words that take them back', async () => {
  await client.ok('open_window', { window: 'wing', scene: { version: 1, run: flow, objects: { wing: { show: 'surface', patch: 'wing', field: 'p' }, cut: { show: 'cut', axis: 'x', at: 0.6, field: 'speed' } } } });
  await expect(bar(wing)).toHaveAttribute('data-run', flow, { timeout: 15_000 });
  await client.ok('play', { from: { event: 'first' }, to: { event: 'last' }, speed: 5, loop: true });
  await mode(wing, 'playing');
  await turn(wing);
  await expect(follow(wing)).toBeVisible();
  const mine = await view(wing);
  const was = await bar(wing).getAttribute('data-snapshot');
  await expect.poll(() => bar(wing).getAttribute('data-snapshot'), { timeout: 15_000 }).not.toBe(was);
  expect(await view(wing)).toEqual(mine);
  expect(await held()).toEqual(['camera']);

  // T8: the camera goes to Claude by words, and comes back by one press as the person had it
  await client.ok('take_control', { control: 'camera', window: 'wing', request: 'from the front' });
  await said('from the front', "the camera of window 'wing'");
  await client.ok('change_scene', { window: 'wing', camera: { from: '-y' } });
  await expect.poll(() => view(wing), { timeout: 15_000 }).not.toEqual(mine);
  await expect(wing.locator('.sc-frame')).toHaveAttribute('data-gliding', 'false');
  await wing.screenshot({ path: test.info().outputPath('taken.png') });
  await history.screenshot({ path: test.info().outputPath('taken-history.png') });
  await wing.getByRole('button', { name: 'Take it back' }).click();
  await expect.poll(() => view(wing), { timeout: 15_000 }).toEqual(mine);
  for (const p of [wing, history]) await expect(p.locator('[data-taken]')).toHaveCount(0, { timeout: 15_000 });
  const no = await client.call('change_scene', { window: 'wing', camera: { from: 'x' } });
  expect(no.answer['error']).toMatchObject({ code: 1004, data: { held_by: 'person', control: 'camera' } });
  expect(await view(wing)).toEqual(mine);

  // step 7: the slider, then a request for the clock
  await wing.locator('.sc-slider input').focus();
  await wing.keyboard.press('Home');
  await wing.keyboard.press('ArrowRight');
  await shows(history, 1);
  // step 8: a question moves nothing
  await client.ok('list_windows', {});
  expect((await client.call('play', { do: 'live' })).isError).toBe(true);
  await shows(wing, 1);
  await client.ok('play', { from: { event: 'first' }, speed: 5, request: 'play it from the start' });
  await said('play it from the start', 'the clock');
  // T7: it stays over a reload and over what Claude does next
  await wing.reload();
  await expect(wing.locator('[data-taken]')).toHaveCount(1, { timeout: 30_000 });
  for (const snapshot of [3, 4, 5]) await client.ok('seek', { to: { snapshot } });
  await shows(history, 5);
  await expect(history.locator('[data-taken]')).toHaveCount(1);
  // T8: from the other window, and the clock is where the person had it
  await history.getByRole('button', { name: 'Take it back' }).click();
  await shows(wing, 1);
  await shows(history, 1);
  await mode(wing, 'held');
  expect((await client.call('seek', { to: { event: 'last' } })).isError).toBe(true);
  expect(await held()).toEqual(['camera', 'clock']);

  // read, and nothing else
  await client.ok('seek', { to: { snapshot: 2 }, request: 'the third moment' });
  await said('the third moment', 'the clock');
  await wing.getByRole('button', { name: 'Seen' }).click();
  for (const p of [wing, history]) await expect(p.locator('[data-taken]')).toHaveCount(0, { timeout: 15_000 });
  await shows(wing, 2);
});

test('T4, steps 9 and 10: to the largest lift, then everything by hand without Claude', async () => {
  await follow(wing).click();
  await expect(follow(wing)).toHaveCount(0);
  const r = (await client.ok('seek', { to: { monitor: 'lift', extreme: 'max' } })) as { snapshot?: number };
  await shows(wing, r.snapshot!);
  await shows(history, r.snapshot!);
  await wing.screenshot({ path: test.info().outputPath('step-9.png') });

  await client.close();
  await wing.getByRole('button', { name: 'Live' }).click();
  await shows(history, snapshotDirs(fields(flow)).length - 1);
  await wing.getByRole('button', { name: 'Play' }).click();
  await mode(history, 'playing');
  await history.getByRole('button', { name: 'Pause' }).click();
  await mode(wing, 'held');
  const b = (await wing.locator('.sc-frame').boundingBox())!;
  await wing.mouse.click(b.x + b.width / 2, b.y + b.height / 2);
  await expect(wing.locator('[data-place] [data-value]')).toHaveCount(1, { timeout: 15_000 });
});

test('T9: the journal lists the three requests, and which of them the person took back', async () => {
  const { stdout } = await command('--requests');
  console.log(stdout);
  const lines = stdout.trim().split('\n');
  expect(lines).toHaveLength(4);
  for (const [i, [words, back]] of ([['from the front', true], ['play it from the start', true], ['the third moment', false]] as const).entries()) {
    expect(lines[i]).toContain(`because it says you asked: "${words}"`);
    expect(lines[i]!.endsWith('(you took it back)')).toBe(back);
  }
  expect(lines[3]).toContain('3 request(s)');
});
