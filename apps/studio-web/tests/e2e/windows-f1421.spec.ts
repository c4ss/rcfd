// F-1421 (ADR 1533): named windows, each with one scene, driven from the packaged rcfd-mcp in the packaged Studio, as
// Claude Code would drive them. Tasks 1 (without the probe) and 3 of docs/studio-scenes-plan.md, on one wing with a flow
// run and a stress run (tests/support/wing-f1421.ts).
//
// - Task 1 (A11, A13, A15, A16): the wing coloured by pressure in a window of its own.
// - Task 3 (A12): that window from flow to stress, and back after the person has moved the camera: the camera stays.
// - A14: pan and wheel move the camera as the field view's own class says.
// - A5: a patch, a cut, an iso-surface and streamlines in one picture, with the engine's counts.
// - A4, A3: the person's pin holds a window against the tool; a closed one comes back; a close by the person is told.
// - A17, A15: after a restart the open window is there again and the closed one is not; the main window's close quits.
//
// The packaged engine is used, as in packaged-solid-run-f1003.spec.ts. Skipped only when out/packaged has none.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { launchStudio, packagedBin, type Studio } from '../support/studio.js';
import { emptyProject, mcpPids, scratch, stubDialog } from '../support/project.js';
import { killIfRcfd, killPid } from '../support/rcfd.js';
import { endProjectRunner } from '../support/runner.js';
import { until } from '../support/fake-service.js';
import { FLOW_CASE, SOLID_CASE, writeWing } from '../support/wing-f1421.js';
import { FEED_POLL_MS } from '../../src/shared/project.js';
import type { SceneWindow } from '../../src/shared/windows.js';
import { SceneCamera } from '../../src/renderer/scene/camera.js';
import { cameraAttributes } from '../../src/renderer/field/camera.js';
import { engineFile } from '../../scripts/installer-config.mjs';

const bin = packagedBin();
const mcp = path.join(bin, engineFile('rcfd-mcp'));
test.skip(!existsSync(mcp), `out/packaged has no engine (${bin}): packaged with --no-engine`);
test.describe.configure({ mode: 'serial', timeout: 240_000 });

/** ADR 1533 A11, A12: 4 periods of the feed poll. */
const LIMIT_MS = 4 * FEED_POLL_MS;
/** ADR 1533 A11: from the answer to a page that holds the scene. */
const PAGE_MS = 5000;
/** ADR 1533 A13: of the eye's distance. */
const CAMERA_REL = 1e-6;
/** The bound of a wait that no limit speaks of (a run, the first picture on a machine without a graphics card). */
const WAIT_MS = 120_000;

let dir = '';
let project = '';
let userData = '';
let studio: Studio;
let client: McpClient;
let flow = '';
let solid = '';
let wing: Page;

/** A minimal MCP client over stdio (as in packaged-solid-run-f1003.spec.ts). */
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
  /** A tool's structured answer; `isError` as the tool said it. */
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
  close(): void {
    this.child.stdin.end();
    if (this.child.pid) killPid(this.child.pid);
  }
}

const ENGINE_VARS = ['RCFD_BIN', 'RCFD_MCP_BIN', 'RCFD_RUNNER_BIN'] as const;
const savedEngineVars: Partial<Record<(typeof ENGINE_VARS)[number], string>> = {};

async function openProject(): Promise<void> {
  studio = await launchStudio({}, [`--user-data-dir=${userData}`]);
  await stubDialog(studio.app, project);
  await studio.page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(studio.page.getByRole('heading', { level: 1, name: /Wing/ })).toBeVisible({ timeout: 30_000 });
}

/** Ends the `rcfd serve` this Studio started with the project (its record is in this test's own user data folder). */
function endService(): void {
  const record = path.join(userData, 'service', 'service.json');
  if (!existsSync(record)) return;
  const pid = (JSON.parse(readFileSync(record, 'utf8')) as { pid?: number }).pid;
  if (typeof pid === 'number') killIfRcfd(pid);
}

test.beforeAll(async () => {
  for (const k of ENGINE_VARS) {
    const v = process.env[k];
    if (v !== undefined) savedEngineVars[k] = v;
    delete process.env[k];
  }
  dir = await scratch('windows-f1421');
  project = await emptyProject(dir, 'Wing');
  userData = path.join(dir, 'user-data');
  writeWing(project);
  await openProject();
  client = await McpClient.start(mcp, project);
});

test.afterAll(async () => {
  try {
    client?.close();
    await studio?.app.close().catch(() => undefined);
    for (const p of mcpPids(project)) killPid(p);
    endService();
  } finally {
    await endProjectRunner(project);
    await rm(dir, { recursive: true, force: true }).catch(() => undefined);
    Object.assign(process.env, savedEngineVars);
  }
});

/** Runs a case by `start_run` and gives the run's id. */
async function runCase(kase: string, states: readonly string[]): Promise<string> {
  const run = (await client.ok('start_run', { case: kase, reason: 'F-1421 e2e' }))['run'] as string;
  let state = '';
  for (let i = 0; i < 10; i++) {
    const w = await client.ok('wait_run', { run, timeout_s: 60 });
    state = w['state'] as string;
    if (w['terminal'] === true) break;
  }
  expect(states, `${kase}: ${state}`).toContain(state);
  return run;
}

const windows = async (): Promise<SceneWindow[]> => (await client.ok('list_windows', {}))['windows'] as SceneWindow[];
const windowOf = async (name: string): Promise<SceneWindow> => (await windows()).find((w) => w.name === name)!;
const natives = () => studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows().length);
const pageOf = (name: string) => until(() => studio.app.windows().find((p) => p.url().endsWith(`#/window/${name}`)) ?? null, 15_000, `the page of ${name}`);

/** What the page should say of a window: each object, its field and the engine's count. */
const expected = (w: SceneWindow): string[] => Object.entries(w.draw!).map(([n, o]) => `${n}:${o.field ?? ''}:${o.show === 'streamlines' ? o.lines : o.triangles}`);

/** Waits until the frame's attribute `at` holds exactly `want`, in any order; the time since `t0`. */
async function untilHolds(page: Page, at: 'shown' | 'drawn', want: readonly string[], t0: number, timeout = WAIT_MS): Promise<number> {
  await page.waitForFunction(
    (a) => {
      const text = document.querySelector<HTMLElement>('.sc-frame')?.dataset[a.at] ?? '';
      return text.split(' ').sort().join(' ') === a.want;
    },
    { at, want: [...want].sort().join(' ') },
    { polling: 10, timeout },
  );
  return Date.now() - t0;
}

/** The page's camera: its data attributes as text. */
const camera = (page: Page): Promise<Record<string, string>> =>
  page.evaluate(() => Object.fromEntries(Object.entries({ ...document.querySelector<HTMLElement>('.sc-frame')!.dataset }).filter(([k]) => k.startsWith('camera')))) as Promise<Record<string, string>>;

test('the wing has a flow run and a stress run', async () => {
  // the flow is stopped after 40 iterations: finished, not converged
  flow = await runCase(FLOW_CASE, ['finished', 'converged']);
  solid = await runCase(SOLID_CASE, ['finished', 'converged']);
});

test('task 1: the wing coloured by pressure, in a window of its own', async () => {
  // the tests' windows never take the focus, so the focus says something only in a run with RCFD_TEST_HEADLESS=0
  if (process.env['RCFD_TEST_HEADLESS'] !== '1') {
    await until(() => studio.app.evaluate(({ BrowserWindow }) => (BrowserWindow.getAllWindows()[0]!.focus(), BrowserWindow.getFocusedWindow() !== null)), 10_000, 'the focus of the main window');
  }
  const before = await studio.app.evaluate(({ BrowserWindow }) => ({ ids: BrowserWindow.getAllWindows().map((w) => w.id), focused: BrowserWindow.getFocusedWindow()?.id ?? null }));
  expect(before.ids).toHaveLength(1);
  const r = await client.ok('open_window', {
    window: 'wing',
    scene: { version: 1, run: flow, objects: { wing: { show: 'surface', patch: 'wing', field: 'p' } } },
    reason: 'F-1421 e2e: show the wing coloured by pressure',
  });
  const t0 = Date.now();
  expect(r['did']).toBe('opened');
  await until(async () => ((await natives()) === 2 ? true : null), 15_000, 'the window');
  const ms = Date.now() - t0;
  wing = await pageOf('wing');
  const w = await windowOf('wing');
  const held = await untilHolds(wing, 'shown', expected(w), t0);
  console.log(`A11: the window ${ms} ms after the answer (limit ${LIMIT_MS}), its page holds ${expected(w).join(' ')} after ${held} ms (limit ${PAGE_MS})`);
  const drawn = await untilHolds(wing, 'drawn', expected(w), t0);
  console.log(`A11: drawn after ${drawn} ms (${await wing.locator('.sc-frame').getAttribute('data-backend')})`);
  expect(ms).toBeLessThanOrEqual(LIMIT_MS);
  expect(held).toBeLessThanOrEqual(PAGE_MS);
  await expect(wing.locator('.sc-legends [data-object="wing"]')).toHaveAttribute('data-field', 'p');

  // A13: the page's camera is the engine's
  const c = await camera(wing);
  const view = w.view!;
  const away = Math.hypot(...view.eye.map((x, k) => x - view.target[k]!));
  const worst = (a: readonly number[], b: readonly number[]) => Math.max(...a.map((x, k) => Math.abs(x - b[k]!)));
  // the numbers of the page, not the six digits of its camera attributes (ADR 1533, amendment 1)
  const at = JSON.parse((await wing.locator('.sc-frame').getAttribute('data-view'))!) as { eye: number[]; target: number[] };
  const off = Math.max(worst(at.eye, view.eye), worst(at.target, view.target)) / away;
  console.log(`A13: the page's camera is ${off.toExponential(2)} of the eye's distance off the engine's (limit ${CAMERA_REL})`);
  expect(off).toBeLessThanOrEqual(CAMERA_REL);
  expect(c['cameraMoved']).toBe('false');

  // A15 and A16: the focus, the main window, the security of the new window
  const after = await studio.app.evaluate(({ BrowserWindow }) => ({
    focused: BrowserWindow.getFocusedWindow()?.id ?? null,
    windows: BrowserWindow.getAllWindows().map((x) => ({
      id: x.id,
      url: x.webContents.getURL(),
      preferences: JSON.stringify((x.webContents as unknown as { getLastWebPreferences(): unknown }).getLastWebPreferences()),
    })),
  }));
  console.log(`A15: focused ${before.focused} before, ${after.focused} after; windows ${after.windows.map((x) => `${x.id} ${x.url}`).join(', ')}`);
  expect(after.focused).toBe(before.focused);
  expect(await studio.app.firstWindow()).toBe(studio.page);
  expect(Math.min(...after.windows.map((x) => x.id))).toBe(before.ids[0]);
  expect(after.windows[0]!.preferences).toContain('"sandbox":true');
  expect(after.windows[1]!.preferences).toBe(after.windows[0]!.preferences);
});

test('task 3: from flow to stress, and back after a move by hand; the camera stays', async () => {
  const before = await camera(wing);
  await client.ok('change_scene', { window: 'wing', object: 'wing', set: { run: solid, patch: null, field: 'von_mises' }, reason: 'F-1421 e2e: show the stress' });
  let t0 = Date.now();
  let w = await windowOf('wing');
  let ms = await untilHolds(wing, 'shown', expected(w), t0);
  console.log(`A12: ${expected(w).join(' ')} ${ms} ms after the answer (limit ${LIMIT_MS})`);
  expect(ms).toBeLessThanOrEqual(LIMIT_MS);
  expect(await camera(wing)).toEqual(before);
  await untilHolds(wing, 'drawn', expected(w), t0);
  expect(await camera(wing)).toEqual(before);
  await expect(wing.locator('.sc-legends [data-object="wing"]')).toHaveAttribute('data-field', 'von_mises');

  // A14: the person pans with the middle button and turns the wheel; the field view's class says where that leads
  const box = (await wing.locator('.sc-frame').boundingBox())!;
  const own = new SceneCamera();
  own.domain(Object.values(w.draw!));
  own.follow(w.view!);
  own.camera.aspect = box.width / box.height;
  const [x, y] = [box.x + 200, box.y + 100];
  await wing.mouse.move(x, y);
  await wing.mouse.down({ button: 'middle' });
  await wing.mouse.move(x + 40, y + 25);
  await wing.mouse.up({ button: 'middle' });
  own.camera.pan(40, 25, box.height);
  own.byHand();
  await expect.poll(() => camera(wing)).toEqual(cameraAttributes(own.camera, true));
  // a corner of the frame, off the picture
  await wing.mouse.move(box.x + 8, box.y + 8);
  await wing.mouse.wheel(0, 120);
  own.camera.wheel(120, (8 / box.width) * 2 - 1, 1 - (8 / box.height) * 2, null);
  await expect.poll(() => camera(wing)).toEqual(cameraAttributes(own.camera, true));

  const moved = await camera(wing);
  await client.ok('change_scene', { window: 'wing', object: 'wing', set: { run: flow, patch: 'wing', field: 'p' } });
  t0 = Date.now();
  w = await windowOf('wing');
  ms = await untilHolds(wing, 'shown', expected(w), t0);
  console.log(`A12: after a move by hand: ${expected(w).join(' ')} ${ms} ms after the answer (limit ${LIMIT_MS})`);
  expect(ms).toBeLessThanOrEqual(LIMIT_MS);
  await untilHolds(wing, 'drawn', expected(w), t0);
  expect(await camera(wing)).toEqual(moved);

  // Reset view goes back to the engine's camera
  await wing.getByRole('button', { name: 'Reset view' }).click();
  await expect.poll(() => camera(wing)).toEqual(before);
});

test('A5: a patch, a cut, an iso-surface and streamlines in one picture', async () => {
  const cut = { show: 'cut', field: 'p', axis: 'x', at: 0.6, opacity: 0.8 };
  await client.ok('open_window', { window: 'air', scene: { version: 1, run: flow, objects: { cut } } });
  const [lo, hi] = (await windowOf('air')).draw!['cut']!.range!;
  const scene = {
    version: 1,
    run: flow,
    objects: {
      wing: { show: 'surface', patch: 'wing' },
      cut,
      level: { show: 'iso', of: 'p', level: lo + 0.6 * (hi - lo), field: 'uy', range: [0, 1.5], opacity: 0.4 },
      lines: { show: 'streamlines', seeds: 12 },
    },
    camera: { frame: ['wing'], from: 'upstream-above' },
  };
  const r = await client.ok('open_window', { window: 'air', scene });
  expect(r['did']).toBe('reused');
  const w = await windowOf('air');
  const air = await pageOf('air');
  const ms = await untilHolds(air, 'drawn', expected(w), Date.now());
  console.log(`A5: drawn ${expected(w).join(' ')} (${ms} ms)`);
  expect(Object.keys(w.draw!).sort()).toEqual(['cut', 'level', 'lines', 'wing']);
  for (const n of ['cut', 'level', 'lines']) {
    const o = w.draw![n]!;
    const legend = air.locator(`.sc-legends [data-object="${n}"]`);
    await expect(legend).toHaveAttribute('data-field', o.field!);
    await expect(legend).toHaveAttribute('data-lo', String(o.range![0]));
    await expect(legend).toHaveAttribute('data-hi', String(o.range![1]));
  }
  await expect(air.locator('[role="alert"]')).toHaveCount(0);
  expect(await natives()).toBe(3);
});

test('A4, A3: the pin holds a window against the tool; a closed one comes back; a close by the person is told', async () => {
  const pin = wing.getByRole('button', { name: 'Keep this window open' });
  const pinned = async (want: boolean) => until(async () => ((await windowOf('wing')).pinned === want ? true : null), 15_000, `pinned ${want}`);
  await pin.click();
  await pinned(true);
  const no = await client.call('close_window', { window: 'wing' });
  expect(no.isError).toBe(true);
  expect((no.answer['error'] as { code: number }).code).toBe(1004);
  await expect(pin).toHaveAttribute('aria-pressed', 'true');
  await pin.click();
  await pinned(false);

  const before = await windowOf('wing');
  const count = await natives();
  await client.ok('close_window', { window: 'wing' });
  await until(async () => ((await natives()) === count - 1 ? true : null), 15_000, 'the window to close');
  const r = await client.ok('open_window', { window: 'wing' });
  expect(r['did']).toBe('reopened');
  wing = await pageOf('wing');
  const again = await windowOf('wing');
  expect(again.scene).toEqual(before.scene);
  expect(again.view).toEqual(before.view);
  await untilHolds(wing, 'shown', expected(before), Date.now());

  // the person closes a pinned window by its own button: the engine hears of it
  const air = await pageOf('air');
  await air.getByRole('button', { name: 'Keep this window open' }).click();
  await until(async () => ((await windowOf('air')).pinned === true ? true : null), 15_000, 'the pin of air');
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows().find((w) => w.webContents.getURL().endsWith('#/window/air'))!.close());
  await until(async () => ((await windowOf('air')).open ? null : true), 15_000, 'the engine to hear of the close');
  expect((await windowOf('air')).pinned).toBe(false);
  expect(await natives()).toBe(2);
});

test('A17, A15: a restart brings the open window back and not the closed one; the main window’s close quits', async () => {
  const before = await windowOf('wing');
  await studio.app.close();
  endService();
  expect(await windowOf('wing')).toEqual(before);
  await openProject();
  wing = await pageOf('wing');
  await untilHolds(wing, 'shown', expected(before), Date.now());
  expect(await natives()).toBe(2);

  const app = studio.app;
  const ended = new Promise<void>((done) => app.process().once('exit', () => done()));
  await app.evaluate(({ BrowserWindow }) => {
    // after the answer to this evaluate
    setTimeout(() => BrowserWindow.getAllWindows().find((w) => !w.webContents.getURL().includes('#/window/'))!.close(), 50);
  });
  await Promise.race([ended, new Promise((_, no) => setTimeout(() => no(new Error('the Studio did not quit in 30 s')), 30_000))]);
  expect((await windowOf('wing')).open).toBe(true);
});
