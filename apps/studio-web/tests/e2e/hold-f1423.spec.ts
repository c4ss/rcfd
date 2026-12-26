// F-1423 (ADR 1566): a hold on the camera that begins and is given back between two looks of the page, in the packaged Studio
// with the packaged engine. The order of the events is the test's: it holds back the main process's reads of the windows
// (`list_windows`, on the pipe to its engine) while the person's touch and Claude's calls go through.
//
// - H1: without a press the picture comes to Claude's camera.
// - H1, a second touch: made before the request, while the first is on its way, it is no new hold.
// - H1, the frame: moved, and given back by Follow Claude, before the main process has a state with the hold.
// - H2: the person touches the camera again after the request and before the page has seen it: no camera but theirs is drawn.
//
// The move of the frame is the test's own event on every system; on Linux the system itself sends none.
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
import { engineFile } from '../../scripts/installer-config.mjs';

const mcp = path.join(packagedBin(), engineFile('rcfd-mcp'));
test.skip(!existsSync(mcp), `out/packaged has no engine (${packagedBin()}): packaged with --no-engine`);
test.describe.configure({ mode: 'serial', timeout: 240_000 });

const CASE = 'cases/lid.toml';
const LID = `title = "A lid that drags a flow"
[mesh]
generator = "box_2d"
nx = 16
ny = 16
lx = 1.0
ly = 1.0
[physics]
nu = 0.01
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[solver]
algorithm = "piso"
dt = 0.01
end_time = 0.2
[output]
store_interval = 10
`;

let dir = '';
let project = '';
let userData = '';
let studio: Studio;
let client: McpClient;
let run = '';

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

test.beforeAll(async () => {
  dir = await scratch('hold-f1423');
  project = await emptyProject(dir, 'Lid');
  userData = path.join(dir, 'user-data');
  writeFileSync(path.join(project, CASE), LID);
  studio = await launchStudio({}, [`--user-data-dir=${userData}`]);
  await stubDialog(studio.app, project);
  await studio.page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(studio.page.getByRole('heading', { level: 1, name: /Lid/ })).toBeVisible({ timeout: 30_000 });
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
  }
});

const pageOf = (name: string) => until(() => studio.app.windows().find((p) => p.url().endsWith(`#/window/${name}`)) ?? null, 15_000, `the page of ${name}`);
type View = { readonly eye: readonly number[]; readonly target: readonly number[] };
const view = async (page: Page) => JSON.parse((await page.locator('.sc-frame').getAttribute('data-view'))!) as View;
const held = async () => !!((await client.ok('list_windows', {}))['stage'] as { held: { camera?: Record<string, unknown> } }).held.camera?.['box'];

/** Stops the main process's reads of the windows, or lets those that waited go on. */
const looks = (open: boolean) =>
  studio.app.evaluate((_electron, open) => {
    type Write = (this: unknown, ...a: unknown[]) => boolean;
    const g = globalThis as unknown as { gate?: { open: boolean; waiting: (() => void)[] } };
    if (!g.gate) {
      const gate = (g.gate = { open: true, waiting: [] as (() => void)[] });
      const { Socket } = process.getBuiltinModule('node:net');
      const own = Socket.prototype.write as unknown as Write;
      (Socket.prototype as unknown as { write: Write }).write = function (...a) {
        if (gate.open || !String(a[0]).includes('"list_windows"')) return own.apply(this, a);
        gate.waiting.push(() => own.apply(this, a));
        return true;
      };
    }
    g.gate.open = open;
    if (open) for (const go of g.gate.waiting.splice(0)) go();
    return g.gate.waiting.length;
  }, open);
const waits = () => studio.app.evaluate(() => (globalThis as unknown as { gate: { waiting: unknown[] } }).gate.waiting.length);

let box: Page;
const turn = async () => {
  await box.locator('.sc-frame').focus();
  await box.keyboard.press('ArrowRight');
};

/** The person turns the camera, a request takes it back, and Claude moves it: all of it before the Studio looks again. */
async function short(request: string, from: string, touches = 1): Promise<View> {
  await looks(false);
  await turn();
  await until(async () => ((await held()) ? true : null), 30_000, 'the hold in the engine');
  // the main process has asked for the state after the touch, and gets no answer yet
  await until(async () => ((await waits()) > 0 ? true : null), 30_000, 'a look that waits');
  // so these are made while the answer to the first is on its way
  for (let i = 1; i < touches; i++) await turn();
  await client.ok('take_control', { control: 'camera', window: 'box', request });
  const r = (await client.ok('change_scene', { window: 'box', camera: { from } })) as unknown as { view: View };
  expect(await held()).toBe(false);
  // the page has seen nothing of it
  expect(await box.getByRole('button', { name: 'Follow Claude' }).count()).toBe(0);
  return r.view;
}

test('H1: a hold that the page never saw does not keep the camera', async () => {
  run = (await client.ok('start_run', { case: CASE, reason: 'F-1423 e2e' }))['run'] as string;
  let w: Record<string, unknown> = {};
  for (let i = 0; i < 4 && w['terminal'] !== true; i++) w = await client.ok('wait_run', { run, timeout_s: 45 });
  expect(['finished', 'converged']).toContain(w['state']);
  await client.ok('open_window', { window: 'box', scene: { version: 1, run, objects: { box: { show: 'surface', field: 'p' } } } });
  box = await pageOf('box');
  await expect(box.locator('.sc-frame')).toHaveAttribute('data-drawn', /^box:p:/, { timeout: 30_000 });
  const claudes = await short('from the front', '-y');
  const theirs = await view(box);
  await looks(true);
  // the page has the state after the request: it says that Claude moves the camera again
  await expect(box.locator('[data-taken]')).toHaveCount(1, { timeout: 30_000 });
  try {
    await expect.poll(() => view(box), { timeout: 15_000 }).toEqual({ eye: claudes.eye, target: claudes.target });
  } catch (e) {
    console.log(`H1: the picture has ${JSON.stringify(await view(box))}, the person's was ${JSON.stringify(theirs)}; held in the engine: ${await held()}; Follow Claude: ${await box.getByRole('button', { name: 'Follow Claude' }).count()}`);
    throw e;
  }
  console.log('H1: the picture has the camera of Claude, without a press');
});

test('H2: a touch after the request, before the page has seen it, keeps the camera', async () => {
  const claudes = await short('from the side', 'x');
  await turn();
  const theirs = await view(box);
  await box.evaluate(() => {
    const el = document.querySelector<HTMLElement>('.sc-frame')!;
    const seen: string[] = [];
    (window as unknown as { seenViews: string[] }).seenViews = seen;
    new MutationObserver(() => seen.push(el.dataset['view']!)).observe(el, { attributes: true, attributeFilter: ['data-view'] });
  });
  await looks(true);
  await expect(box.locator('[data-taken]')).toHaveCount(2, { timeout: 30_000 });
  await until(async () => ((await held()) ? true : null), 30_000, 'the second hold in the engine');
  await expect(box.getByRole('button', { name: 'Follow Claude' })).toBeVisible({ timeout: 30_000 });
  // and no call of Claude's moves it
  expect((await client.call('change_scene', { window: 'box', camera: { from: 'y' } })).isError).toBe(true);
  const seen = await box.evaluate(() => (window as unknown as { seenViews: string[] }).seenViews);
  const other = seen.filter((v) => v !== JSON.stringify(theirs));
  console.log(`H2: ${other.length} cameras drawn but the person's, after the touch`);
  expect(other).toEqual([]);
  expect(await view(box)).toEqual(theirs);
  // given back by the button: Claude's
  await box.getByRole('button', { name: 'Follow Claude' }).click();
  await expect.poll(() => view(box), { timeout: 15_000 }).toEqual({ eye: claudes.eye, target: claudes.target });
});

test('H1: a second touch made before the request, and not sent yet, does not take the camera again', async () => {
  const claudes = await short('from behind', 'y', 2);
  await looks(true);
  await expect.poll(() => view(box), { timeout: 15_000 }).toEqual({ eye: claudes.eye, target: claudes.target });
  expect(await held()).toBe(false);
  // Claude's next call goes through, and the picture follows it
  const next = (await client.ok('change_scene', { window: 'box', camera: { from: '-y' } })) as unknown as { view: View };
  await expect.poll(() => view(box), { timeout: 15_000 }).toEqual({ eye: next.view.eye, target: next.view.target });
  expect(await held()).toBe(false);
  console.log('H1: two touches before the request make no new hold');
});

test('H1: the frame moved by hand, and Follow Claude before the main process has seen the hold', async () => {
  const holds = async () => Object.keys(((await client.ok('list_windows', {}))['stage'] as { held: object }).held);
  await turn();
  const follow = box.getByRole('button', { name: 'Follow Claude' });
  await expect(follow).toBeVisible({ timeout: 30_000 });
  await looks(false);
  await studio.app.evaluate(({ BrowserWindow }) => {
    const w = BrowserWindow.getAllWindows().find((w) => w.webContents.getURL().endsWith('/window/box'))!;
    for (let i = 0; i < 3; i++) w.emit('will-move', {}, {});
  });
  await until(async () => ((await holds()).includes('window') ? true : null), 30_000, 'the frame in the hand');
  await follow.click();
  await looks(true);
  await expect(follow).toHaveCount(0, { timeout: 30_000 });
  await until(async () => ((await holds()).length === 0 ? true : null), 30_000, 'all given back');
  for (let i = 0; i < 10; i++) {
    await box.waitForTimeout(100);
    expect(await holds()).toEqual([]);
  }
  await client.ok('change_scene', { window: 'box', place: 'bottom-left' });
  console.log('H1: the frame is given back, and not taken again');
});
