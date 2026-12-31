// F-1521 (ADR 1625): the packaged Studio as screens only: no main window, no home, only the windows of the project that
// Claude has opened; and the packaged engine, which starts it so when none has the project open.
//
// - K2: with no open window none is ever made, and it ends by itself.
// - K1: two open windows and a closed one: exactly the two, and nothing else was ever there.
// - K14: what the person can do in a window (ADR 1552), here as with a main window.
// - K3, K4, K5: one closed, the other stays; the last closed and another opened soon after, the same process; the last
//   closed, the end.
// - K13: two clients open a window each at the same time with no Studio open: one Studio, which ends after the last. On
//   Linux, where a script may be named as the Studio, also that both pages have drawn.
//
// Skipped only when out/packaged has no engine.
import { _electron as electron, expect, test, type ElectronApplication, type Page } from '@playwright/test';
import { execFileSync, spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { createServer, type AddressInfo } from 'node:net';
import readline from 'node:readline';
import path from 'node:path';
import { engineFile } from '../../scripts/installer-config.mjs';
import type { SceneWindow } from '../../src/shared/windows.js';
import { until } from '../support/fake-service.js';
import { launchArgs } from '../support/launch.js';
import { noteLaunch } from '../support/leftovers.js';
import { emptyProject, mcpPids, scratch } from '../support/project.js';
import { appRoot, killPid } from '../support/rcfd.js';
import { endProjectRunner } from '../support/runner.js';
import { packagedBin } from '../support/studio.js';
import { FLOW_CASE, writeWing } from '../support/wing-f1421.js';

const bin = packagedBin();
const mcp = path.join(bin, engineFile('rcfd-mcp'));
test.skip(!existsSync(mcp), `out/packaged has no engine (${bin}): packaged with --no-engine`);
test.describe.configure({ mode: 'serial', timeout: 240_000 });

/** ADR 1625 K2: from the start to the end by itself. */
const ALONE_MS = 40_000;
/** ADR 1625 K5: from the last close to the end. */
const END_MS = 25_000;
/** ADR 1625 K13, D4. */
const ANSWER_MS = 30_000;

const { executable } = JSON.parse(readFileSync(path.join(appRoot, 'out', 'packaged.json'), 'utf8')) as { executable: string };
let dir = '';
let project = '';
let empty = '';
let userData = '';
let env: Record<string, string> = {};
let run = '';
let app: ElectronApplication;
const pages: Page[] = [];
let client: McpClient;
const clients: McpClient[] = [];

/** A minimal MCP client over stdio (as in windows-f1421.spec.ts). */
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
  static async start(...more: string[]): Promise<McpClient> {
    const c = new McpClient(spawn(mcp, ['--project', project, ...more], { cwd: project, windowsHide: true, env }));
    clients.push(c);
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
  async ok(name: string, args: Record<string, unknown>): Promise<Record<string, unknown>> {
    const m = await this.request('tools/call', { name, arguments: args });
    const r = m['result'] as { isError?: boolean; structuredContent?: Record<string, unknown> } | undefined;
    if (!r || r.isError) throw new Error(`${name}: ${JSON.stringify(m).slice(0, 800)}`);
    return r.structuredContent ?? {};
  }
  async close(): Promise<void> {
    if (this.child.exitCode !== null || this.child.signalCode !== null) return;
    const ended = new Promise<void>((done) => this.child.once('exit', () => done()));
    this.child.stdin.end();
    await ended;
  }
}

/** A folder of this test as every command line has it: the temporary folder before it may be written in two ways (8.3 names). */
const own = (folder: string): string => folder.slice(path.dirname(dir).length);
/** The project servers of `folder` that no client of this file has started. */
const servers = (folder: string): number[] => mcpPids(own(folder)).filter((p) => !clients.some((c) => c.child.pid === p));

/** The main processes of the packaged Studio whose command line names `folder`. */
function studios(folder: string): number[] {
  const name = path.basename(executable);
  const lines =
    process.platform === 'win32'
      ? execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `Get-CimInstance Win32_Process -Filter "Name='${name}'" | ForEach-Object { "$($_.ProcessId) $($_.CommandLine)" }`], { encoding: 'utf8' })
      : execFileSync('ps', ['-eo', 'pid=,args='], { encoding: 'utf8' });
  return lines
    .split(/\r?\n/)
    .filter((l) => l.includes(name) && l.includes('--screens') && !l.includes('--type=') && l.toLowerCase().includes(own(folder).toLowerCase()))
    .map((l) => Number(l.trim().split(/\s+/)[0]));
}

async function launch(folder: string, seen: Page[]): Promise<ElectronApplication> {
  noteLaunch({ dir: userData });
  const a = await electron.launch({ executablePath: executable, ...launchArgs([`--user-data-dir=${userData}`, '--screens', folder]), env });
  seen.push(...a.windows());
  a.on('window', (p) => {
    if (!seen.includes(p)) seen.push(p);
  });
  return a;
}

/** The end of the Studio's process: its exit code, and when. */
const end = (a: ElectronApplication): Promise<{ code: number | null; at: number }> =>
  new Promise((done) => {
    const p = a.process();
    const say = () => done({ code: p.exitCode, at: Date.now() });
    if (p.exitCode !== null) say();
    else p.once('exit', say);
  });
const within = <T>(p: Promise<T>, ms: number, what: string): Promise<T> => {
  let t: ReturnType<typeof setTimeout>;
  return Promise.race([p, new Promise<never>((_, no) => (t = setTimeout(() => no(new Error(`${what}: not in ${ms} ms`)), ms)))]).finally(() => clearTimeout(t));
};

const windowOf = async (name: string): Promise<SceneWindow> => ((await client.ok('list_windows', {}))['windows'] as SceneWindow[]).find((w) => w.name === name)!;
const natives = () => app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows().map((w) => ({ id: w.id, url: w.webContents.getURL() })));
const pageOf = (name: string) => until(() => app.windows().find((p) => p.url().endsWith(`#/window/${name}`)) ?? null, 30_000, `the page of ${name}`);
const closeByHand = (name: string) =>
  app.evaluate(({ BrowserWindow }, n) => BrowserWindow.getAllWindows().find((w) => w.webContents.getURL().endsWith(`#/window/${n}`))!.close(), name);
const drawn = (page: Page, object: string) => expect(page.locator('.sc-frame')).toHaveAttribute('data-drawn', new RegExp(`^${object}:`), { timeout: 60_000 });
const camera = (page: Page): Promise<Record<string, string>> =>
  page.evaluate(() => Object.fromEntries(Object.entries({ ...document.querySelector<HTMLElement>('.sc-frame')!.dataset }).filter(([k]) => k.startsWith('camera')))) as Promise<Record<string, string>>;
const scene = (field: string) => ({ version: 1, run, objects: { wing: { show: 'surface', patch: 'wing', field } } });

test.beforeAll(async () => {
  dir = await scratch('screens-f1521');
  project = await emptyProject(dir, 'Wing');
  empty = await emptyProject(path.join(dir, 'nothing'), 'Nothing');
  userData = path.join(dir, 'user-data');
  // the engine of the package, and nothing of the user's own Studio
  env = Object.fromEntries(Object.entries(process.env).filter((e): e is [string, string] => e[1] !== undefined && !/^RCFD_(STUDIO_|BIN$|MCP_BIN$|RUNNER_BIN$)/.test(e[0])));
  env['RCFD_STUDIO_RECENT'] = path.join(dir, 'recent.json');
  env['RCFD_STUDIO_STATE_DIR'] = path.join(dir, 'state');
  env['RCFD_STUDIO_CLAUDE'] = path.join(dir, 'no-claude', 'claude.exe');
  env['RCFD_SITES_FILE'] = path.join(dir, 'no-sites.toml');
  writeWing(project);
  const file = path.join(project, FLOW_CASE);
  const text = readFileSync(file, 'utf8');
  expect(text).toContain('store_interval = 20');
  // eight snapshots, for the slider and the replay
  writeFileSync(file, text.replace('store_interval = 20', 'store_interval = 5'));
});

test.afterAll(async () => {
  try {
    for (const c of clients) await c.close();
    await app?.close().catch(() => undefined);
    for (const p of [...studios(dir), ...mcpPids(own(dir))]) killPid(p);
  } finally {
    await endProjectRunner(project);
    await rm(dir, { recursive: true, force: true }).catch(() => undefined);
  }
});

test('K2: with no open window none is ever made, and it ends by itself', async () => {
  const seen: Page[] = [];
  const t0 = Date.now();
  const a = await launch(empty, seen);
  const ended = end(a);
  let over = false;
  void ended.then(() => (over = true));
  let most = 0;
  let looks = 0;
  while (!over && Date.now() - t0 < ALONE_MS) {
    const n = await a.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows().length).catch(() => null);
    if (n !== null) {
      most = Math.max(most, n);
      looks++;
    }
    await new Promise((done) => setTimeout(done, 200));
  }
  const { code, at } = await within(ended, 1000, 'the end');
  console.log(`K2: ended ${at - t0} ms after the start (limit ${ALONE_MS}); ${looks} looks, at most ${most} windows`);
  expect(at - t0).toBeLessThanOrEqual(ALONE_MS);
  expect([code, most, seen.length]).toEqual([0, 0, 0]);
  expect(looks).toBeGreaterThan(5);
  await until(() => (servers(empty).length + studios(empty).length === 0 ? true : null), 5000, 'no process left');
});

test('K1: two open windows and a closed one: exactly the two, and nothing else was ever there', async () => {
  // the windows are made while a stand-in counts as the Studio, so that no Studio is started for them
  const standIn = await McpClient.start('--canvas');
  client = await McpClient.start();
  run = (await client.ok('start_run', { case: FLOW_CASE, reason: 'F-1521 e2e' }))['run'] as string;
  let w: Record<string, unknown> = {};
  for (let i = 0; i < 10 && w['terminal'] !== true; i++) w = await client.ok('wait_run', { run, timeout_s: 60 });
  expect(['finished', 'converged']).toContain(w['state']);
  await client.ok('open_window', { window: 'wing', scene: scene('p') });
  await client.ok('open_window', { window: 'speed', scene: scene('uy') });
  await client.ok('open_window', { window: 'gone', scene: scene('p') });
  await client.ok('close_window', { window: 'gone' });
  await standIn.close();
  expect(studios(project)).toEqual([]);

  app = await launch(project, pages);
  for (const name of ['wing', 'speed']) await drawn(await pageOf(name), 'wing');
  const all = await natives();
  expect(all.map((n) => n.url.split('#')[1]).sort()).toEqual(['/window/speed', '/window/wing']);
  // Electron numbers its windows from 1: none was there before these
  expect(all.map((n) => n.id).sort()).toEqual([1, 2]);
  expect(pages.map((p) => p.url().split('#')[1]).sort()).toEqual(['/window/speed', '/window/wing']);
});

test('K14: turn, zoom, pan, slider, play and pause, pin, and back to Claude', async () => {
  const wing = await pageOf('wing');
  const bar = wing.locator('.sc-clock');
  const follow = wing.getByRole('button', { name: 'Follow Claude' });
  const moved = async (what: string, by: () => Promise<void>) => {
    const before = await camera(wing);
    await by();
    await expect.poll(() => camera(wing), { message: what, timeout: 15_000 }).not.toEqual(before);
  };
  await moved('turn', async () => {
    await wing.locator('.sc-frame').focus();
    await wing.keyboard.press('ArrowRight');
  });
  await expect(follow).toBeVisible({ timeout: 15_000 });
  const box = (await wing.locator('.sc-frame').boundingBox())!;
  const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
  await wing.mouse.move(x, y);
  await moved('zoom', () => wing.mouse.wheel(0, 120));
  await moved('pan', async () => {
    await wing.mouse.down({ button: 'middle' });
    await wing.mouse.move(x + 40, y + 25);
    await wing.mouse.up({ button: 'middle' });
  });

  await wing.locator('.sc-slider input').focus();
  await wing.keyboard.press('Home');
  await expect(bar).toHaveAttribute('data-snapshot', '0', { timeout: 15_000 });
  await expect(bar).toHaveAttribute('data-mode', 'held');
  await wing.getByRole('button', { name: 'Loop' }).click();
  await wing.getByRole('button', { name: 'Play', exact: true }).click();
  await expect(bar).toHaveAttribute('data-mode', 'playing', { timeout: 15_000 });
  await expect(bar).not.toHaveAttribute('data-snapshot', '0', { timeout: 15_000 });
  await wing.getByRole('button', { name: 'Pause' }).click();
  await expect(bar).toHaveAttribute('data-mode', 'held', { timeout: 15_000 });

  const pin = wing.getByRole('button', { name: 'Keep this window open' });
  await pin.click();
  await until(async () => ((await windowOf('wing')).pinned === true ? true : null), 15_000, 'the pin');
  await pin.click();
  await until(async () => ((await windowOf('wing')).pinned === true ? null : true), 15_000, 'the pin taken off');

  await follow.click();
  await expect(follow).toHaveCount(0, { timeout: 15_000 });
  // the button goes as the camera sets out; it has arrived when it is the engine's, to the last digit
  const { eye, target } = (await windowOf('wing')).view!;
  await expect.poll(() => wing.locator('.sc-frame').evaluate((e) => JSON.parse((e as HTMLElement).dataset['view']!)), { message: 'the camera of Claude', timeout: 15_000 }).toEqual({ eye, target });
  await expect(wing.locator('.sc-frame')).toHaveAttribute('data-gliding', 'false');
});

test('K3: one closed by hand, the other stays as it is', async () => {
  const wing = await pageOf('wing');
  const before = await camera(wing);
  await closeByHand('speed');
  await until(async () => ((await windowOf('speed')).open ? null : true), 15_000, 'the engine to hear of the close');
  expect((await natives()).map((n) => n.url.split('#')[1])).toEqual(['/window/wing']);
  expect(wing.isClosed()).toBe(false);
  expect(await camera(wing)).toEqual(before);
  expect((await windowOf('wing')).open).toBe(true);
});

test('K4: the last closed and another opened within 5 s: the same process shows it', async () => {
  const pid = await app.evaluate(() => process.pid);
  await closeByHand('wing');
  await until(async () => ((await windowOf('wing')).open ? null : true), 15_000, 'the engine to hear of the close');
  await client.ok('open_window', { window: 'speed' });
  await drawn(await pageOf('speed'), 'wing');
  // longer than it stays without one
  await new Promise((done) => setTimeout(done, 12_000));
  expect(await app.evaluate(() => process.pid)).toBe(pid);
  expect(studios(project)).toEqual([pid]);
});

test('K5: the last closed, it ends and leaves no process', async () => {
  const ended = end(app);
  await client.ok('close_window', { window: 'speed' });
  const t0 = Date.now();
  const { code, at } = await within(ended, END_MS, 'the end');
  console.log(`K5: ended ${at - t0} ms after the last window's close (limit ${END_MS})`);
  expect(code).toBe(0);
  await until(() => (servers(project).length + studios(project).length === 0 ? true : null), 5000, 'no process left');
  expect(pages.every((p) => p.url().includes('#/window/'))).toBe(true);
});

/** Two clients open a window each at the same time with no Studio open; `shown` looks at them; then both are closed. */
async function fromNothing(more: readonly string[], shown: () => Promise<void>): Promise<void> {
  expect(studios(project)).toEqual([]);
  const two = [await McpClient.start(...more), await McpClient.start(...more)];
  const t0 = Date.now();
  const answers = await Promise.all(two.map((c, i) => c.ok('open_window', { window: ['wing', 'speed'][i] })));
  const ms = Date.now() - t0;
  console.log(`K13: both answers after ${ms} ms (limit ${ANSWER_MS})`);
  expect(ms).toBeLessThanOrEqual(ANSWER_MS);
  expect(answers.map((a) => a['studios'])).toEqual([1, 1]);
  expect(studios(project)).toHaveLength(1);
  await shown();
  for (const window of ['wing', 'speed']) await client.ok('close_window', { window });
  await until(() => (servers(project).length + studios(project).length === 0 ? true : null), END_MS, 'the end, with no process left');
}

test('K13: with no Studio open, two calls at once start the Studio around the engine, once', async () => {
  await fromNothing([], async () => {
    // longer than it stays without a window: it has them
    await new Promise((done) => setTimeout(done, 12_000));
    expect(studios(project)).toHaveLength(1);
  });
});

test('K13: the windows of a Studio that a tool has started are drawn', async () => {
  test.skip(process.platform !== 'linux', 'ADR 1625 K13: only on Linux may a script be named as the Studio, which this test needs to look into its pages');
  const port = await freePort();
  const script = path.join(dir, 'rcfd-studio-with-a-port');
  const flags = [`--user-data-dir=${path.join(dir, 'started')}`, `--remote-debugging-port=${port}`, '--remote-allow-origins=*', ...(process.env['RCFD_TEST_ELECTRON_ARGS'] ?? '').split(' ').filter(Boolean)];
  writeFileSync(script, `#!/bin/sh\nexec '${executable}' ${flags.map((f) => `'${f}'`).join(' ')} "$@"\n`, { mode: 0o755 });
  await fromNothing(['--studio', script], async () => {
    const targets = async () => ((await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()) as { type: string; url: string; webSocketDebuggerUrl: string }[]).filter((t) => t.type === 'page');
    const two = await until(async () => {
      const t = await targets().catch(() => []);
      return t.filter((p) => p.url.includes('#/window/')).length === 2 ? t : null;
    }, 30_000, 'both pages');
    expect(two.map((p) => p.url.split('#')[1]).sort()).toEqual(['/window/speed', '/window/wing']);
    for (const p of two) {
      await until(async () => ((await ask(p.webSocketDebuggerUrl, "document.querySelector('.sc-frame')?.dataset.drawn ?? ''")).startsWith('wing:') ? true : null), 60_000, `the picture of ${p.url}`);
    }
  });
});

const freePort = (): Promise<number> =>
  new Promise((done, no) => {
    const s = createServer().once('error', no);
    s.listen(0, '127.0.0.1', () => {
      const { port } = s.address() as AddressInfo;
      s.close(() => done(port));
    });
  });

/** The value of an expression in a page, over its debugger. */
function ask(url: string, expression: string): Promise<string> {
  return within(
    new Promise<string>((done, no) => {
      const ws = new WebSocket(url);
      ws.addEventListener('error', () => no(new Error(`no connection to ${url}`)));
      ws.addEventListener('open', () => ws.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression, returnByValue: true } })));
      ws.addEventListener('message', (e) => {
        const m = JSON.parse(String(e.data)) as { id?: number; result?: { result?: { value?: unknown } } };
        if (m.id !== 1) return;
        ws.close();
        done(String(m.result?.result?.value ?? ''));
      });
    }),
    15_000,
    'the page’s answer',
  );
}
