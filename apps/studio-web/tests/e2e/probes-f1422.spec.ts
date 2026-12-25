// F-1422 (ADR 1543): probes in the scene of a window and the window of their curves, driven from the packaged rcfd-mcp in
// the packaged Studio, as Claude Code would drive them, and then with no client at all. Tasks 1 (the probe) and 2 of
// docs/studio-scenes-plan.md, on the wing of F-1421 with a flow in time that goes on until the test ends it.
//
// - Task 1 (P9, P10): a probe at the leading edge: its mark, its name and its value; a place outside the mesh is refused
//   with the nearest one inside.
// - P13: 16 probes at one place: no label lies on another.
// - Task 2 (P11, P10): a second probe behind the wing and a window beside with both over time, while the run computes.
// - P12: the client is gone, the run goes on: picture, values and curves follow the store by themselves.
//
// The times of P12 are taken from the store itself (tests/support/rts-decode.ts, a decoder of its own), and so are the
// values. Skipped only when out/packaged has no engine.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { existsSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { launchStudio, packagedBin, type Studio } from '../support/studio.js';
import { emptyProject, mcpPids, scratch, stubDialog } from '../support/project.js';
import { killIfRcfd, killPid } from '../support/rcfd.js';
import { endProjectRunner } from '../support/runner.js';
import { until } from '../support/fake-service.js';
import { decodeField64, snapshotDirs } from '../support/rts-decode.js';
import { digitsHold, overlaps, type Rect } from '../support/probes-f1422.js';
import { FLOW_CASE, writeWing } from '../support/wing-f1421.js';
import { FEED_POLL_MS } from '../../src/shared/project.js';
import { engineFile } from '../../scripts/installer-config.mjs';

const bin = packagedBin();
const mcp = path.join(bin, engineFile('rcfd-mcp'));
test.skip(!existsSync(mcp), `out/packaged has no engine (${bin}): packaged with --no-engine`);
test.describe.configure({ mode: 'serial', timeout: 240_000 });

/** ADR 1543 P9: 4 periods of the feed poll. */
const MARK_MS = 4 * FEED_POLL_MS;
/** ADR 1543 P12: from the snapshot in the store to the page. */
const LIVE_MS = 3000;
/** ADR 1543 P12: further snapshots without a client; more are taken, so that a slow one is seen. */
const SNAPSHOTS = 6;
const LIVE_CASE = 'cases/wing-live.toml';

interface Probe {
  readonly value: number;
  readonly cell: number;
  readonly field: string;
  readonly snapshot: number;
  readonly snapshots: number;
  readonly point: readonly number[];
}

let dir = '';
let project = '';
let userData = '';
let studio: Studio;
let client: McpClient;
let short = '';
let live = '';
let interval = 0;
let wing: Page;
let history: Page;

/** A minimal MCP client over stdio (as in windows-f1421.spec.ts). */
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
    const ended = new Promise<void>((done) => this.child.once('exit', () => done()));
    this.child.stdin.end();
    if (this.child.pid) killPid(this.child.pid);
    await ended;
  }
}

const ENGINE_VARS = ['RCFD_BIN', 'RCFD_MCP_BIN', 'RCFD_RUNNER_BIN'] as const;
const savedEngineVars: Partial<Record<(typeof ENGINE_VARS)[number], string>> = {};

/** The flow case of the wing as a flow in time: `steps` of 0.01 s, stored every `every` steps. */
function writeLive(steps: number, every: number): void {
  let text = readFileSync(path.join(project, FLOW_CASE), 'utf8');
  for (const [a, b] of [
    ['algorithm = "simplec"', 'algorithm = "piso"'],
    ['max_iterations = 40', `dt = 0.01\nend_time = ${steps / 100}`],
    ['store_interval = 20', `store_interval = ${every}`],
  ] as const) {
    if (!text.includes(a)) throw new Error(`the wing's flow case has no '${a}'`);
    text = text.replace(a, b);
  }
  writeFileSync(path.join(project, LIVE_CASE), text);
}

test.beforeAll(async () => {
  for (const k of ENGINE_VARS) {
    const v = process.env[k];
    if (v !== undefined) savedEngineVars[k] = v;
    delete process.env[k];
  }
  dir = await scratch('probes-f1422');
  project = await emptyProject(dir, 'Wing');
  userData = path.join(dir, 'user-data');
  writeWing(project);
  studio = await launchStudio({}, [`--user-data-dir=${userData}`]);
  await stubDialog(studio.app, project);
  await studio.page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(studio.page.getByRole('heading', { level: 1, name: /Wing/ })).toBeVisible({ timeout: 30_000 });
  client = await McpClient.start(mcp, project);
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
const fields = (run: string) => path.join(project, 'runs', run, 'fields');

/** What the page says of each probe: a mark in a scene, or a line of the legend of a window of curves. */
const said = (page: Page) =>
  page.evaluate(() =>
    Object.fromEntries(
      [...document.querySelectorAll<HTMLElement>('[data-probe]')].map((e) => {
        const v = e.querySelector<HTMLElement>('[data-value]');
        return [e.dataset['probe']!, { value: v?.dataset['value'] ?? '', text: v?.firstChild?.textContent ?? '', unit: v?.querySelector('.gl-unit')?.textContent ?? '', name: e.querySelector('b, .plot-legend-name')?.textContent ?? '', snapshot: Number(e.dataset['snapshot']), points: Number(e.dataset['points'] ?? -1), shown: e.getClientRects().length > 0 && !e.hidden }];
      }),
    ),
  );

/** P10: the page's number is the tool's, in full and in each digit shown. */
function holds(at: { value: string; text: string }, value: number, what: string): void {
  expect(at.value, what).toBe(String(value));
  expect(digitsHold(at.text, value), `${what}: '${at.text}' of ${value}`).toBe(true);
}

test('a flow in time around the wing', async () => {
  writeLive(200, 100);
  const t0 = Date.now();
  short = (await client.ok('start_run', { case: LIVE_CASE, reason: 'F-1422 e2e' }))['run'] as string;
  let w: Record<string, unknown> = {};
  for (let i = 0; i < 10 && w['terminal'] !== true; i++) w = await client.ok('wait_run', { run: short, timeout_s: 60 });
  expect(['finished', 'converged']).toContain(w['state']);
  // a snapshot of the live run about every 1.5 s at most, on any machine
  interval = Math.max(2, Math.ceil(1500 / ((Date.now() - t0) / 200)));
  console.log(`200 steps in ${Date.now() - t0} ms: the live run stores every ${interval} steps`);
});

test('task 1: a probe at the leading edge lands with its name and value', async () => {
  await client.ok('open_window', { window: 'wing', scene: { version: 1, run: short, objects: { wing: { show: 'surface', patch: 'wing', field: 'p' } } } });
  wing = await pageOf('wing');
  await wing.waitForFunction(() => document.querySelector<HTMLElement>('.sc-frame')?.dataset['shown']);
  const a = (await client.ok('place_probe', { window: 'wing', probe: 'leading-edge', patch: 'wing', side: 'upstream', field: 'p', reason: 'F-1422 e2e: pressure at the leading edge' })) as unknown as Probe & { did: string; unit: string };
  const t0 = Date.now();
  expect(a.did).toBe('placed');
  await wing.waitForFunction(() => document.querySelector('[data-probe="leading-edge"] [data-value]'), undefined, { polling: 10, timeout: 30_000 });
  const ms = Date.now() - t0;
  const m = (await said(wing))['leading-edge']!;
  console.log(`P9: the mark ${ms} ms after the answer (limit ${MARK_MS}): ${m.name} ${m.text} ${m.unit}, the engine's ${a.value}`);
  expect(ms).toBeLessThanOrEqual(MARK_MS);
  expect(m).toMatchObject({ name: 'leading-edge', unit: a.unit, snapshot: a.snapshot, shown: true });
  holds(m, a.value, 'the mark');
  // the wing's leading edge is y = 0; the store's own bytes say the same
  expect(a.point[1]).toBe(0);
  expect(decodeField64(fields(short), a.snapshot, 'p')[a.cell]).toBe(a.value);

  const no = await client.call('place_probe', { window: 'wing', probe: 'inside', at: [0.5, 0.19, 0.05], field: 'p' });
  expect(no.isError).toBe(true);
  const text = JSON.stringify(no.answer);
  const near = /"nearest":(\[[^\]]+\])/.exec(text);
  expect(near, text).not.toBeNull();
  expect(Object.keys(await said(wing))).toEqual(['leading-edge']);
});

test('P13: 16 probes at one place, and no label lies on another', async () => {
  const names = Array.from({ length: 15 }, (_, i) => `p${i}`);
  for (const probe of names) await client.ok('place_probe', { window: 'wing', probe, patch: 'wing', side: 'upstream', field: 'p' });
  await expect.poll(async () => Object.keys(await said(wing)).length, { timeout: 15_000 }).toBe(16);
  const boxes = await wing.evaluate(() => [...document.querySelectorAll('.sc-label')].map((e) => ((r) => ({ x: r.x, y: r.y, w: r.width, h: r.height }))(e.getBoundingClientRect())));
  expect(boxes.every((b: Rect) => b.w > 0 && b.h > 0)).toBe(true);
  expect(overlaps(boxes)).toEqual([]);
  await wing.screenshot({ path: test.info().outputPath('sixteen.png') });
  for (const probe of names) await client.ok('place_probe', { window: 'wing', probe, remove: true });
  await expect.poll(async () => Object.keys(await said(wing)), { timeout: 15_000 }).toEqual(['leading-edge']);
});

test('task 2: a second probe behind it, and a window beside it with both over time', async () => {
  writeLive(100_000_000, interval);
  live = (await client.ok('start_run', { case: LIVE_CASE, reason: 'F-1422 e2e: a run to watch' }))['run'] as string;
  await until(() => (existsSync(path.join(fields(live), 'store.rts')) && snapshotDirs(fields(live)).length > 0 ? true : null), 60_000, 'the first snapshot');
  await client.ok('open_window', { window: 'wing', scene: { version: 1, run: live, objects: { wing: { show: 'surface', patch: 'wing', field: 'p' } } } });
  const r = await client.ok('place_probe', { window: 'wing', probe: 'wake', at: [0.4, 0.8, 0.04], field: 'p', curve: 'history' });
  const t0 = Date.now();
  expect((r['curve'] as { did: string }).did).toBe('opened');
  history = await pageOf('history');
  await history.waitForFunction(() => document.querySelectorAll('.plot-legend [data-probe]').length === 2, undefined, { polling: 10, timeout: 30_000 });
  console.log(`P11: the second window has both lines ${Date.now() - t0} ms after the answer`);
  await expect(history.locator('.plot')).toHaveCount(1);
  await expect(history.locator('.plot')).toHaveAttribute('data-x', 'time');
  await expect(history.locator('.plot-xcaption')).toHaveText('time, s');

  // each number of both windows, at the snapshot the page names, against the tool and against the store's bytes
  const listed = ((await client.ok('list_windows', {}))['windows'] as { name: string; probes: Record<string, Probe> }[]).find((w) => w.name === 'wing')!.probes;
  for (const page of [wing, history]) {
    for (const [name, m] of Object.entries(await said(page))) {
      const p = listed[name]!;
      const tool = (await client.ok('sample_field', { run: live, field: p.field, points: [p.point], snapshot: m.snapshot }))['samples'] as Probe[];
      expect(tool[0]!.cell).toBe(p.cell);
      holds(m, tool[0]!.value, `${name} at snapshot ${m.snapshot}`);
      expect(decodeField64(fields(live), m.snapshot, p.field)[p.cell]).toBe(tool[0]!.value);
      if (page === history) expect(m.points).toBe(m.snapshot + 1);
    }
  }
  expect(Object.keys(await said(history)).sort()).toEqual(['leading-edge', 'wake']);
});

/** Notes from now on, in the page, what it shows of each snapshot and when. */
const record = (page: Page) =>
  page.evaluate(() => {
    const seen: { t: number; what: string; snapshot: number; value: string; points: number }[] = [];
    const last = new Map<string, number>();
    const note = () => {
      const add = (what: string, snapshot: number, value: string, points: number) => {
        if (last.get(what) === snapshot) return;
        last.set(what, snapshot);
        seen.push({ t: Date.now(), what, snapshot, value, points });
      };
      for (const e of document.querySelectorAll<HTMLElement>('[data-probe]')) add(e.dataset['probe']!, Number(e.dataset['snapshot']), e.querySelector<HTMLElement>('[data-value]')?.dataset['value'] ?? '', Number(e.dataset['points'] ?? -1));
      const at = document.querySelector<HTMLElement>('.sc-frame')?.dataset['at'];
      if (at) add('picture', Number(at.split(':')[1]), '', -1);
    };
    note();
    new MutationObserver(note).observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true });
    (window as unknown as { seen: typeof seen }).seen = seen;
  });
const recorded = (page: Page) => page.evaluate(() => (window as unknown as { seen: { t: number; what: string; snapshot: number; value: string; points: number }[] }).seen);

test('P12: with no client, the picture, the values and the curves go on by themselves', async () => {
  const cells = Object.fromEntries(Object.entries(((await client.ok('list_windows', {}))['windows'] as { name: string; probes: Record<string, Probe> }[]).find((w) => w.name === 'wing')!.probes).map(([n, p]) => [n, p.cell]));
  await client.close();
  await record(wing);
  await record(history);
  // the store itself: when each further snapshot was in it
  const file = path.join(fields(live), 'store.rts');
  const first = snapshotDirs(fields(live)).length;
  const stored: number[] = [];
  let size = statSync(file).size;
  const end = Date.now() + 120_000;
  while (stored.length < SNAPSHOTS && Date.now() < end) {
    const now = statSync(file).size;
    if (now !== size) {
      size = now;
      const t = Date.now();
      const n = snapshotDirs(fields(live)).length;
      while (first + stored.length < n) stored.push(t);
    }
    await new Promise((d) => setTimeout(d, 20));
  }
  expect(stored.length).toBeGreaterThanOrEqual(3);
  await new Promise((d) => setTimeout(d, LIVE_MS + 500));
  const marks = await recorded(wing);
  const lines = await recorded(history);
  const late = (seen: typeof marks, what: string) =>
    stored.map((t, i) => {
      const at = seen.find((s) => s.what === what && s.snapshot >= first + i);
      return at ? Math.max(0, at.t - t) : Number.POSITIVE_INFINITY;
    });
  const all = { picture: late(marks, 'picture'), 'mark leading-edge': late(marks, 'leading-edge'), 'mark wake': late(marks, 'wake'), 'curve leading-edge': late(lines, 'leading-edge'), 'curve wake': late(lines, 'wake') };
  console.log(`P12: ${stored.length} snapshots without a client; ms from the store to the page (limit ${LIVE_MS}): ${JSON.stringify(all)}`);
  for (const [what, ms] of Object.entries(all)) expect(Math.max(...ms), what).toBeLessThanOrEqual(LIVE_MS);
  // the end of a curve is the mark of the same snapshot, and both are the store's
  for (const s of [...marks, ...lines].filter((s) => s.what !== 'picture')) expect(s.value, `${s.what} at ${s.snapshot}`).toBe(String(decodeField64(fields(live), s.snapshot, 'p')[cells[s.what]!]));
  for (const s of lines) expect(s.points).toBe(s.snapshot + 1);
  await wing.screenshot({ path: test.info().outputPath('wing.png') });
  await history.screenshot({ path: test.info().outputPath('history.png') });

  // another client ends the run: the marks say so, and their value stays
  client = await McpClient.start(mcp, project);
  await client.ok('cancel_run', { run: live });
  await expect(wing.locator('[data-probe="wake"] .ui-state--cancelled')).toHaveCount(1, { timeout: 30_000 });
  await expect(wing.locator('[role="alert"]')).toHaveCount(0);
});
