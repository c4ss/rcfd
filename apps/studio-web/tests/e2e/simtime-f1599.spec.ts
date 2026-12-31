// F-1599 (ADR 1684): the simulated time in the windows, driven from the packaged rcfd-mcp in the packaged Studio, on the
// wing of F-1421: a steady run and the same flow in time.
//
// - T9, T10: the time of every snapshot against the store, in one unit in both windows; a time typed.
// - T11, T12: a steady run in a scene and in its progress; the size of the main number.
//
// Skipped only when out/packaged has no engine.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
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
import { nearestTo } from '../../src/renderer/scene/simtime.js';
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
  dir = await scratch('simtime-f1599');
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
const main = (page: Page) => page.locator('.sc-now-main');
const shows = (page: Page, snapshot: number) => expect(page.locator('.sc-clock')).toHaveAttribute('data-snapshot', String(snapshot), { timeout: 15_000 });

async function computed(kase: string): Promise<string> {
  const run = (await client.ok('start_run', { case: kase, reason: 'F-1599 e2e' }))['run'] as string;
  let w: Record<string, unknown> = {};
  for (let i = 0; i < 10 && w['terminal'] !== true; i++) w = await client.ok('wait_run', { run, timeout_s: 60 });
  expect(w['terminal']).toBe(true);
  return run;
}

test('T11, T12: a steady run says that no time passes in it, in a scene and in its progress', async () => {
  const run = await computed(FLOW_CASE);
  await client.ok('open_window', { window: 'steady', scene: scene(run) });
  await client.ok('open_window', { window: 'progress', scene: { version: 1, chart: { of: 'progress', run } } });
  for (const name of ['steady', 'progress']) {
    const page = await pageOf(name);
    const now = page.locator('.sc-now');
    await expect(now).toHaveAttribute('data-kind', 'steady', { timeout: 30_000 });
    await expect(main(page)).toHaveText(/^steady, iteration \d+$/);
    await expect(now.locator('.sc-now-of')).toHaveText('of 40');
    await expect(now.locator('.sc-now-beside')).toHaveText('no time passes in it');
    await expect(page.locator('.sc-goto')).toHaveCount(0);
    const px = (part: string) => page.locator(part).evaluate((e) => Number.parseFloat(getComputedStyle(e).fontSize));
    const [large, small] = [await px('.sc-now-main'), await px('.sc-now-beside')];
    console.log(`T12: ${name}: ${large} px beside ${small} px`);
    expect(large / small).toBeGreaterThanOrEqual(1.8);
    await page.screenshot({ path: test.info().outputPath(`${name}.png`) });
  }
  for (const window of ['steady', 'progress']) await client.ok('close_window', { window });
});

test('T9, T10: a run in time shows its time in one unit in every window, and takes one', async () => {
  writeCase(5 * STORED, 5);
  const run = await computed(CASE);
  const times = snapshotDirs(path.join(project, 'runs', run, 'fields')).map((s) => s.time);
  expect(times.length).toBeGreaterThanOrEqual(STORED);
  await client.ok('open_window', { window: 'wing', scene: scene(run) });
  await client.ok('place_probe', { window: 'wing', probe: 'leading-edge', patch: 'wing', side: 'upstream', field: 'p', curve: 'history' });
  const [wing, history] = [await pageOf('wing'), await pageOf('history')];
  await expect(history.locator('.plot-xcaption')).toHaveText('time, ms', { timeout: 30_000 });
  for (const [i, time] of times.entries()) {
    await client.ok('seek', { to: { time } });
    for (const page of [wing, history]) {
      await shows(page, i);
      await expect(main(page)).toHaveText(`${fmtGlance(time * 1000)} ms`);
      await expect(page.locator('.sc-now-of')).toHaveText('of 600 ms');
      await expect(page.locator('.sc-now')).toHaveAttribute('data-unit', 'ms');
    }
  }
  // the ticks are in ms, and stand where they stood in seconds
  const ticks = await history.locator('.plot-xticks .gl-tick').evaluateAll((all) => all.map((e) => [Number(e.textContent), Number((e as HTMLElement).dataset['value'])]));
  expect(ticks.length).toBeGreaterThan(1);
  for (const [shown, seconds] of ticks) expect(shown).toBeCloseTo(seconds! * 1000, 6);

  const field = wing.locator('.sc-goto input');
  await field.fill(fmtGlance(times[3]! * 1000));
  await field.press('Enter');
  for (const page of [wing, history]) await shows(page, 3);
  await expect(wing.locator('.sc-goto [role="status"]')).toHaveCount(0);
  const between = 0.7 * times[6]! + 0.3 * times[7]!;
  await field.fill(`${between} s`);
  await field.press('Enter');
  expect(nearestTo(times, between)).toBe(6);
  for (const page of [wing, history]) await shows(page, 6);
  await expect(wing.locator('.sc-goto [role="status"]')).toHaveText(`${fmtGlance(between * 1000)} ms is not stored, ${fmtGlance(times[6]! * 1000)} ms is the nearest`);
  await field.fill('soon');
  await field.press('Enter');
  await expect(wing.locator('.sc-goto')).toContainText('Give a time');
  await shows(wing, 6);
  await wing.screenshot({ path: test.info().outputPath('wing.png') });
  await history.screenshot({ path: test.info().outputPath('history.png') });
});
