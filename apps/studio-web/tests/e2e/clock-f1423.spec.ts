// F-1423 (ADR 1552): one clock for the windows, moved by Claude or by the person, who can take it and give it back; driven
// from the packaged rcfd-mcp in the packaged Studio, as Claude Code would drive it. Tasks 7 and 8 of
// docs/studio-scenes-plan.md, on the wing of F-1421 with a flow in time and its lift.
//
// - Task 8 (C8, C14): "replay the whole thing": two windows, the same snapshots, together; "go to where the lift is largest".
// - C9: the person stops a replay by the slider. C10: during a replay they turn the camera. C11: a glide ends in their hand.
// - Task 7 (C12): a run watched as it grows, and stopped by hand. C13: everything by hand, with no client.
//
// Values are checked against the store's own bytes (tests/support/rts-decode.ts). Skipped only when out/packaged has no
// engine.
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
import { decodeField64, snapshotDirs } from '../support/rts-decode.js';
import { FLOW_CASE, writeWing } from '../support/wing-f1421.js';
import { SceneCamera } from '../../src/renderer/scene/camera.js';
import type { SceneView } from '../../src/shared/windows.js';
import { engineFile } from '../../scripts/installer-config.mjs';

const bin = packagedBin();
const mcp = path.join(bin, engineFile('rcfd-mcp'));
test.skip(!existsSync(mcp), `out/packaged has no engine (${bin}): packaged with --no-engine`);
test.describe.configure({ mode: 'serial', timeout: 240_000 });

/** ADR 1552 C8, C9: from one window to the other. */
const SKEW_MS = 100;
/** ADR 1552 C8. */
const CHANGES = 20;
/** ADR 1552 C12. */
const STOP_MS = 10_000;
/** Snapshots of the run that is replayed. */
const STORED = 24;
const CASE = 'cases/wing-lift.toml';

let dir = '';
let project = '';
let userData = '';
let studio: Studio;
let client: McpClient;
let run = '';
let wing: Page;
let history: Page;
/** Calls against a control the person held, and how many of them moved it. */
const against = { calls: 0, moved: 0 };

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

/** The flow case of the wing as a flow in time with its lift: `steps` of 0.01 s, stored every `every` steps. */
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
  writeFileSync(path.join(project, CASE), `${text}\n[reports.lift]\ntype = "force"\npatch = "wing"\ndirection = [0.0, 0.0, 1.0]\ncomponent = "total"\n`);
}

test.beforeAll(async () => {
  for (const k of ENGINE_VARS) {
    const v = process.env[k];
    if (v !== undefined) savedEngineVars[k] = v;
    delete process.env[k];
  }
  dir = await scratch('clock-f1423');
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
const fields = (id: string) => path.join(project, 'runs', id, 'fields');
interface Listed {
  readonly windows: { readonly name: string; readonly view: SceneView; readonly probes?: Record<string, { cell: number }> }[];
  readonly stage: { readonly clock: { mode: string; snapshot: number; next_ms?: number }; readonly held: Record<string, unknown>; readonly selection?: { cell: number; value: number; snapshot: number } };
}
const listed = async () => (await client.ok('list_windows', {})) as unknown as Listed;

interface Seen {
  readonly t: number;
  readonly frame: number;
  readonly clock: number;
  /** Every snapshot the page names: of its picture, its probes and its clock. */
  readonly all: readonly number[];
  readonly values: Readonly<Record<string, string>>;
}
interface Log {
  seen: Seen[];
  /** `seen`: how many were noted before it. */
  touch: { t: number; frame: number; seen: number } | null;
}
type Recording = typeof window & { log: Log; frame: number };

/** Notes from now on, in the page, every change of the snapshot it shows, the frame it came in, and the person's key. */
const record = (page: Page) =>
  page.evaluate(() => {
    const w = window as unknown as Recording;
    const first = w.log === undefined;
    w.log = { seen: [], touch: null };
    const note = () => {
      const clock = Number(document.querySelector<HTMLElement>('.sc-clock')?.dataset['snapshot'] ?? -1);
      const probes = [...document.querySelectorAll<HTMLElement>('[data-probe]')];
      const at = document.querySelector<HTMLElement>('.sc-frame')?.dataset['at'];
      const all = [...(at ? at.split(' ').map((a) => Number(a.split(':').pop())) : []), ...probes.map((e) => Number(e.dataset['snapshot']))];
      const last = w.log.seen.at(-1);
      if (last && last.clock === clock && last.all.join() === all.join()) return;
      w.log.seen.push({ t: Date.now(), frame: w.frame, clock, all, values: Object.fromEntries(probes.map((e) => [e.dataset['probe']!, e.querySelector<HTMLElement>('[data-value]')?.dataset['value'] ?? ''])) });
    };
    note();
    if (!first) return;
    w.frame = 0;
    const tick = () => {
      w.frame++;
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
    new MutationObserver(note).observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true });
    window.addEventListener('keydown', () => (w.log.touch ??= { t: Date.now(), frame: w.frame, seen: w.log.seen.length }), { capture: true });
  });
const recorded = (page: Page) => page.evaluate(() => (window as unknown as Recording).log);

const bar = (page: Page) => page.locator('.sc-clock');
const shows = (page: Page, snapshot: number) => expect(bar(page)).toHaveAttribute('data-snapshot', String(snapshot), { timeout: 30_000 });
const mode = (page: Page, m: string) => expect(bar(page)).toHaveAttribute('data-mode', m, { timeout: 15_000 });
const camera = (page: Page): Promise<Record<string, string>> =>
  page.evaluate(() => Object.fromEntries(Object.entries({ ...document.querySelector<HTMLElement>('.sc-frame')!.dataset }).filter(([k]) => k.startsWith('camera')))) as Promise<Record<string, string>>;
const follow = (page: Page) => page.getByRole('button', { name: 'Follow Claude' });

/** A call that would move what the person holds: it is refused, says who holds it, and nothing is written. */
async function refused(tool: string, args: Record<string, unknown>, control: string): Promise<void> {
  const state = () => ['.rcfd/stage.json', '.rcfd/windows/wing.json'].map((f) => readFileSync(path.join(project, f), 'utf8')).join();
  const before = state();
  const r = await client.call(tool, args);
  against.calls++;
  if (state() !== before) against.moved++;
  expect(r.isError, JSON.stringify(r.answer)).toBe(true);
  expect(r.answer['error']).toMatchObject({ code: 1004, data: { held_by: 'person', control } });
}

test('a flow in time with its lift, a window with a probe and one with its curve', async () => {
  writeCase(10 * STORED, 10);
  run = (await client.ok('start_run', { case: CASE, reason: 'F-1423 e2e' }))['run'] as string;
  let w: Record<string, unknown> = {};
  for (let i = 0; i < 10 && w['terminal'] !== true; i++) w = await client.ok('wait_run', { run, timeout_s: 60 });
  expect(['finished', 'converged']).toContain(w['state']);
  expect(snapshotDirs(fields(run)).length).toBeGreaterThanOrEqual(STORED);
  await client.ok('open_window', { window: 'wing', scene: { version: 1, run, objects: { wing: { show: 'surface', patch: 'wing', field: 'p' }, cut: { show: 'cut', axis: 'x', at: 0.6, field: 'speed' } } } });
  await client.ok('place_probe', { window: 'wing', probe: 'leading-edge', patch: 'wing', side: 'upstream', field: 'p', curve: 'history' });
  wing = await pageOf('wing');
  history = await pageOf('history');
  for (const p of [wing, history]) {
    await p.emulateMedia({ reducedMotion: 'no-preference' });
    await expect(p.locator('[data-probe="leading-edge"] [data-value]')).toHaveCount(1, { timeout: 30_000 });
    await mode(p, 'live');
  }
});

test('task 8 (C8, C14): the whole run again, both windows at the same snapshot', async () => {
  const last = snapshotDirs(fields(run)).length - 1;
  await client.ok('seek', { to: { event: 'first' } });
  await shows(wing, 0);
  await shows(history, 0);
  await record(wing);
  await record(history);
  await client.ok('play', { seconds: (last + 1) / 2 });
  await shows(wing, last);
  await shows(history, last);
  const [a, b] = [(await recorded(wing)).seen, (await recorded(history)).seen];
  const order = a.map((s) => s.clock);
  expect(b.map((s) => s.clock)).toEqual(order);
  expect(order).toEqual([...order].sort((x, y) => x - y));
  expect(order.length - 1).toBeGreaterThanOrEqual(CHANGES);
  const skew = a.slice(1).map((s, i) => Math.abs(s.t - b[i + 1]!.t));
  console.log(`C8: ${order.length - 1} changes, the same in both windows; ${JSON.stringify(skew)} ms apart (limit ${SKEW_MS})`);
  expect(Math.max(...skew)).toBeLessThanOrEqual(SKEW_MS);
  const cell = (await listed()).windows.find((w) => w.name === 'wing')!.probes!['leading-edge']!.cell;
  for (const s of [...a, ...b]) {
    // picture, probe and clock of one window name one snapshot, and the value is the store's
    expect(new Set([s.clock, ...s.all]).size, JSON.stringify(s)).toBe(1);
    expect(s.values['leading-edge']).toBe(String(decodeField64(fields(run), s.clock, 'p')[cell]));
  }
});

test('task 8: then to where the lift is largest', async () => {
  const lines = readFileSync(path.join(project, 'runs', run, 'residuals.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l) as { step: number; monitors?: { lift?: number } });
  const best = lines.filter((l) => l.monitors?.lift !== undefined).reduce((x, y) => (y.monitors!.lift! > x.monitors!.lift! ? y : x));
  const r = (await client.ok('seek', { to: { monitor: 'lift', extreme: 'max' } })) as unknown as { snapshot: number; stored: boolean; event: { value: number; step: number } };
  console.log(`the largest lift ${r.event.value} at step ${r.event.step}: snapshot ${r.snapshot}, stored ${r.stored}`);
  expect(r.event).toMatchObject({ value: best.monitors!.lift, step: best.step });
  await shows(wing, r.snapshot);
  await shows(history, r.snapshot);
  await expect(history.locator('.plot-cursor')).toHaveCount(1);
  // a time between two snapshots, and the picture says so
  const s = snapshotDirs(fields(run));
  await client.ok('seek', { to: { time: 0.7 * s[4]!.time + 0.3 * s[5]!.time } });
  for (const p of [wing, history]) {
    await shows(p, 4);
    await expect(p.locator('.sc-between')).toHaveAttribute('data-between', '4,5');
    await expect(p.locator('.sc-between')).toContainText('is between');
  }
  // the place with the largest pressure on the wing
  const at = (await client.ok('seek', { window: 'wing', to: { object: 'wing', field: 'p', extreme: 'max' } })) as unknown as { moved: string; place: { cell: number; value: number } };
  expect(at.moved).toBe('selection and camera');
  const mark = wing.locator('[data-place]');
  await expect(mark).toHaveAttribute('data-cell', String(at.place.cell));
  await expect(mark.locator('[data-value]')).toHaveAttribute('data-value', String(at.place.value));
  await wing.screenshot({ path: test.info().outputPath('largest.png') });
});

test('C9: the person stops a replay by the slider, and no tool moves the clock until they give it back', async () => {
  await client.ok('play', { from: { snapshot: 5 }, to: { event: 'last' }, speed: 5, loop: true });
  await mode(wing, 'playing');
  await mode(history, 'playing');
  await until(async () => (Number(await bar(wing).getAttribute('data-snapshot')) > 6 ? true : null), 15_000, 'the replay');
  await wing.locator('.sc-slider input').focus();
  await record(wing);
  await record(history);
  await wing.keyboard.press('Home');
  await mode(history, 'held');
  await shows(wing, 0);
  await shows(history, 0);
  await wing.waitForTimeout(1500);
  const own = await recorded(wing);
  const other = await recorded(history);
  // of the frame of the touch only the last one is drawn after it; of a later frame every one counts
  const after = own.seen.slice(own.touch!.seen).filter((s, i, all) => s.frame !== own.touch!.frame || all[i + 1]?.frame !== s.frame);
  console.log(`C9: the hand at frame ${own.touch!.frame}; then ${JSON.stringify(after.map((s) => [s.frame, s.clock]))}; the other window ${JSON.stringify(other.seen.map((s) => [s.t - own.touch!.t, s.clock]))} ms`);
  expect(after[0]!.frame - own.touch!.frame).toBeLessThanOrEqual(1);
  for (const s of after) expect(s.clock).toBe(0);
  // the picture stays at what it was, or is the place chosen
  expect(new Set(after.map((s) => s.all.join())).size).toBeLessThanOrEqual(2);
  for (const s of other.seen.filter((s) => s.clock !== 0)) expect(s.t - own.touch!.t).toBeLessThanOrEqual(SKEW_MS);

  for (const [tool, args] of [
    ['play', { seconds: 5 }],
    ['play', { do: 'live' }],
    ['seek', { to: { event: 'last' } }],
    ['seek', { to: { monitor: 'lift', extreme: 'max' } }],
  ] as const)
    await refused(tool, args, 'clock');
  await expect(follow(history)).toBeVisible();
  await follow(wing).click();
  // the replay goes on, as Claude led it
  await mode(wing, 'playing');
  await expect(follow(wing)).toHaveCount(0);
  expect((await listed()).stage.held).toEqual({});
});

test('task 8 (C10): during the replay the person turns the camera; the replay runs on and the camera stays theirs', async () => {
  const view = (await listed()).windows.find((w) => w.name === 'wing')!.view;
  // the way of Claude's camera is over
  await expect(wing.locator('.sc-frame')).toHaveAttribute('data-gliding', 'false');
  const frame = wing.locator('.sc-frame');
  const box = (await frame.boundingBox())!;
  const own = new SceneCamera();
  own.camera.aspect = box.width / box.height;
  own.follow(view);
  await frame.focus();
  await record(wing);
  for (const k of ['ArrowRight', 'ArrowRight', 'ArrowUp']) {
    await wing.keyboard.press(k);
    own.key(k);
  }
  const theirs = async () => expect.poll(async () => JSON.parse((await frame.getAttribute('data-view'))!) as unknown).toEqual({ eye: own.camera.eye, target: own.camera.pivot });
  await theirs();
  await expect(follow(wing)).toBeVisible();
  const sides = ['x', '-x', 'y', '-y', 'z', 'above', 'three-quarter', 'upstream', 'downstream', 'below'];
  for (const from of sides) await refused('change_scene', { window: 'wing', camera: { from } }, 'camera');
  const before = (await recorded(wing)).seen.length;
  await until(async () => ((await recorded(wing)).seen.length >= before + 5 ? true : null), 30_000, 'the replay to go on');
  await theirs();
  expect(Object.keys((await listed()).stage.held)).toEqual(['camera']);
  // the window by its frame: only the system sends this, so the test does
  if (process.platform !== 'linux') {
    await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows().find((w) => w.webContents.getURL().endsWith('/window/wing'))!.emit('will-move', {}, {}));
    await until(async () => ((await listed()).stage.held['window'] ? true : null), 15_000, 'the window in the hand');
    await refused('change_scene', { window: 'wing', place: 'bottom-left' }, 'window');
    await refused('close_window', { window: 'wing' }, 'window');
  }
  await follow(wing).click();
  await expect.poll(async () => (await camera(wing))['cameraMoved']).toBe('false');
  const back = new SceneCamera();
  back.camera.aspect = box.width / box.height;
  back.follow(view);
  await expect.poll(async () => JSON.parse((await frame.getAttribute('data-view'))!) as unknown, { timeout: 15_000 }).toEqual({ eye: back.camera.eye, target: back.camera.pivot });
  console.log(`C5, C9, C10: ${against.calls} calls against a control in the person's hand, ${against.moved} moves`);
  expect(against.moved).toBe(0);
});

test('C11: a glide of Claude’s ends where the person touches the camera, and only the camera is theirs', async () => {
  await wing.evaluate(() => {
    const el = document.querySelector<HTMLElement>('.sc-frame')!;
    const w = window as unknown as { glide: { at: string; next: string | null }[] };
    w.glide = [];
    new MutationObserver((_m, me) => {
      if (el.dataset['gliding'] !== 'true') return;
      me.disconnect();
      // some way on its way
      setTimeout(() => {
        const was = el.dataset['gliding'];
        el.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
        const at = `${was} ${el.dataset['gliding']} ${el.dataset['view']}`;
        requestAnimationFrame(() => requestAnimationFrame(() => w.glide.push({ at, next: el.dataset['view']! })));
      }, 120);
    }).observe(el, { attributes: true });
  });
  const r = (await client.ok('change_scene', { window: 'wing', camera: { from: '-x' } })) as unknown as { view: SceneView };
  const seen = await until(() => wing.evaluate(() => (window as unknown as { glide: { at: string; next: string }[] }).glide[0] ?? null), 15_000, 'the glide');
  console.log(`C11: ${JSON.stringify(seen)}`);
  expect(seen.at).toBe(`true false ${seen.next}`);
  await wing.waitForTimeout(800);
  const at = (await wing.locator('.sc-frame').getAttribute('data-view'))!;
  expect(at).toBe(seen.next);
  expect((JSON.parse(at) as { eye: number[] }).eye).not.toEqual(r.view.eye);
  expect(Object.keys((await listed()).stage.held)).toEqual(['camera']);
  await follow(wing).click();
  await expect.poll(async () => (JSON.parse((await wing.locator('.sc-frame').getAttribute('data-view'))!) as { eye: number[] }).eye, { timeout: 15_000 }).toEqual(r.view.eye);
});

test('C13: everything by hand, with no client', async () => {
  await client.close();
  const stage = () => (JSON.parse(readFileSync(path.join(project, '.rcfd/stage.json'), 'utf8')) as { clock: Record<string, unknown> }).clock;
  await wing.getByRole('button', { name: 'Pause' }).click();
  await mode(wing, 'held');
  const at = Number(await bar(wing).getAttribute('data-snapshot'));
  await expect.poll(() => [stage()['mode'], stage()['snapshot']]).toEqual(['held', at]);
  // the slider
  await wing.locator('.sc-slider input').focus();
  await wing.keyboard.press('Home');
  await wing.keyboard.press('ArrowRight');
  await wing.keyboard.press('ArrowRight');
  await shows(history, 2);
  await shows(wing, 2);
  // a place
  const box = (await wing.locator('.sc-frame').boundingBox())!;
  await wing.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
  const mark = wing.locator('[data-place]');
  await expect(mark.locator('[data-value]')).toHaveCount(1, { timeout: 15_000 });
  await expect(mark).toHaveAttribute('data-snapshot', '2');
  const cell = Number(await mark.getAttribute('data-cell'));
  // the value is of what the object under the pointer shows
  const field = await mark.getAttribute('data-field');
  const at2 = (name: string) => decodeField64(fields(run), 2, name)[cell]!;
  const [ux, uy, uz] = [at2('ux'), at2('uy'), at2('uz')];
  const want = field === 'speed' ? Math.sqrt(ux * ux + uy * uy + uz * uz) : at2('p');
  expect(['p', 'speed']).toContain(field);
  console.log(`C13: the place in the middle shows ${field} of cell ${cell}`);
  await expect(mark.locator('[data-value]')).toHaveAttribute('data-value', String(want));
  // speed, loop and play, from the other window
  const loop = history.getByRole('button', { name: 'Loop' });
  if ((await loop.getAttribute('aria-pressed')) !== 'true') await loop.click();
  await history.getByRole('button', { name: /Snapshots a second/ }).click();
  await history.getByRole('option', { name: '20/s' }).click();
  await history.getByRole('button', { name: 'Play' }).click();
  await expect.poll(() => [stage()['mode'], stage()['rate'], stage()['loop']]).toEqual(['playing', 20, true]);
  await record(wing);
  await until(async () => ((await recorded(wing)).seen.some((s, i, all) => i > 0 && s.clock < all[i - 1]!.clock) ? true : null), 60_000, 'the loop to go round');
  await wing.getByRole('button', { name: 'Live' }).click();
  await shows(history, snapshotDirs(fields(run)).length - 1);
  await mode(wing, 'live');
  await expect(wing.locator('[role="alert"]')).toHaveCount(0);
  client = await McpClient.start();
});

test('task 7 (C12): a run watched as it grows, and stopped by hand', async () => {
  await client.ok('take_control', { control: 'clock', request: 'run it again and let me watch the pressure grow' });
  writeCase(100_000_000, 100);
  const live = (await client.ok('start_run', { case: CASE, reason: 'F-1423 e2e: a run to watch' }))['run'] as string;
  await until(() => (existsSync(path.join(fields(live), 'store.rts')) && snapshotDirs(fields(live)).length > 0 ? true : null), 60_000, 'the first snapshot');
  await client.ok('open_window', { window: 'wing', scene: { version: 1, run: live, objects: { wing: { show: 'surface', patch: 'wing', field: 'p' } } } });
  await client.ok('play', { do: 'live', window: 'wing' });
  await client.close();
  await expect(bar(wing)).toHaveAttribute('data-run', live, { timeout: 15_000 });
  const from = Number(await bar(wing).getAttribute('data-snapshot'));
  await until(async () => (Number(await bar(wing).getAttribute('data-snapshot')) >= from + 2 ? true : null), 60_000, 'two more snapshots');
  await wing.getByRole('button', { name: 'Stop…' }).click();
  await expect(wing.locator('.sc-frame')).toHaveAttribute('data-gliding', 'false');
  await wing.screenshot({ path: test.info().outputPath('stop.png') });
  await wing.getByRole('button', { name: 'Stop the run' }).click();
  const t0 = Date.now();
  const state = () => (JSON.parse(readFileSync(path.join(project, 'runs', live, 'status.json'), 'utf8')) as { state: string }).state;
  await until(() => (state() === 'cancelled' ? true : null), 60_000, 'the end of the run');
  const ms = Date.now() - t0;
  console.log(`C12: cancelled ${ms} ms after the hand (limit ${STOP_MS})`);
  expect(ms).toBeLessThanOrEqual(STOP_MS);
  await expect(wing.getByRole('button', { name: 'Stop…' })).toHaveCount(0, { timeout: 15_000 });
  client = await McpClient.start();
});
