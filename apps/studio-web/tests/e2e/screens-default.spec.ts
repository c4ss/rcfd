// ADR 1625, addenda 2 and 3 (F-1546): the packaged Studio started by hand shows the project's windows only.
//
// - S6: without a folder, one small window that says what this is; its close ends the program.
// - S3: with no open window, the same small window with the project's name, until Claude opens one.
// - S2: with one, that one and nothing else, and it ends after its close.
// - S4: with --pages, the home of the project as before.
//
// Skipped only when out/packaged has no engine.
import { _electron as electron, expect, test, type ElectronApplication } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { engineFile } from '../../scripts/installer-config.mjs';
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

const { executable } = JSON.parse(readFileSync(path.join(appRoot, 'out', 'packaged.json'), 'utf8')) as { executable: string };
let dir = '';
let project = '';
let userData = '';
let env: Record<string, string> = {};
let client: McpClient;
const apps: ElectronApplication[] = [];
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

async function launch(...args: string[]) {
  noteLaunch({ dir: userData });
  const app = await electron.launch({ executablePath: executable, ...launchArgs([`--user-data-dir=${userData}`, ...args]), env });
  apps.push(app);
  const seen = new Set(app.windows());
  app.on('window', (p) => seen.add(p));
  const p = app.process();
  // Playwright ends its own part of the program a moment after the process; a test that is over before fails in its clean-up
  const gone = new Promise<void>((done) => app.once('close', () => done()));
  const exit = new Promise<number | null>((done) => (p.exitCode !== null ? done(p.exitCode) : p.once('exit', (code) => done(code))));
  const ended = Promise.all([exit, gone]).then(([code]) => code);
  const end = (ms: number) => Promise.race([ended, new Promise<never>((_, no) => setTimeout(() => no(new Error(`no end in ${ms} ms`)), ms).unref())]);
  return { app, seen, end };
}

test.beforeAll(async () => {
  dir = await scratch('screens-default');
  project = await emptyProject(dir, 'Wing');
  userData = path.join(dir, 'user-data');
  // the engine of the package, and nothing of the user's own Studio
  env = Object.fromEntries(Object.entries(process.env).filter((e): e is [string, string] => e[1] !== undefined && !/^RCFD_(STUDIO_|BIN$|MCP_BIN$|RUNNER_BIN$)/.test(e[0])));
  env['RCFD_STUDIO_RECENT'] = path.join(dir, 'recent.json');
  env['RCFD_STUDIO_STATE_DIR'] = path.join(dir, 'state');
  env['RCFD_STUDIO_CLAUDE'] = path.join(dir, 'no-claude', 'claude.exe');
  env['RCFD_SITES_FILE'] = path.join(dir, 'no-sites.toml');
  writeWing(project);
});

test.afterAll(async () => {
  try {
    for (const c of clients) await c.close();
    for (const a of apps) await a.close().catch(() => undefined);
    for (const p of mcpPids(project)) killPid(p);
  } finally {
    await endProjectRunner(project);
    await rm(dir, { recursive: true, force: true }).catch(() => undefined);
  }
});

/** The one page of a Studio that shows the small window. */
async function small(s: Awaited<ReturnType<typeof launch>>, title: string) {
  const page = await s.app.firstWindow();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(title, { timeout: 30_000 });
  await expect(page.getByText('This program shows them, in windows that Claude opens while it works.')).toBeVisible();
  await expect(page.getByRole('link')).toHaveCount(0);
  await expect(page.getByRole('button')).toHaveCount(0);
  // everything is in view without scrolling
  expect(await page.locator('main').evaluate((e) => e.scrollHeight <= e.clientHeight)).toBe(true);
  expect(s.seen.size).toBe(1);
  return page;
}

test('S6: without a folder, the small window and no page; its close ends the program', async () => {
  const s = await launch();
  await small(s, 'rcfd Studio');
  await s.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.close());
  expect(await s.end(ALONE_MS)).toBe(0);
  expect(s.seen.size).toBe(1);
});

test('S3: with no open window, the small window until Claude opens one', async () => {
  const s = await launch(project);
  await small(s, 'Wing');
  const c = await McpClient.start();
  const w = await c.ok('open_window', { window: 'mesh', scene: { version: 1, mesh: 'meshes/wing-block.msh', follow: false, objects: { body: { show: 'surface' } } } });
  expect(w['studios']).toBe(1);
  await expect.poll(() => s.app.windows().map((p) => p.url().split('#')[1]), { timeout: 30_000 }).toEqual(['/window/mesh']);
  expect(s.seen.size).toBe(2);
  await c.ok('close_window', { window: 'mesh' });
  expect(await s.end(ALONE_MS)).toBe(0);
});

test('S2: with an open window, that one and nothing else, until it is closed', async () => {
  // the window is made while a stand-in counts as the Studio, so that no Studio is started for it
  const standIn = await McpClient.start('--canvas');
  client = await McpClient.start();
  const run = (await client.ok('start_run', { case: FLOW_CASE, reason: 'e2e of the usual start' }))['run'] as string;
  let w: Record<string, unknown> = {};
  for (let i = 0; i < 10 && w['terminal'] !== true; i++) w = await client.ok('wait_run', { run, timeout_s: 60 });
  await client.ok('open_window', { window: 'wing', scene: { version: 1, run, objects: { wing: { show: 'surface', patch: 'wing', field: 'p' } } } });
  await standIn.close();
  const s = await launch(project);
  await expect.poll(() => [...s.seen].map((p) => p.url().split('#')[1]), { timeout: 30_000 }).toEqual(['/window/wing']);
  await expect([...s.seen][0]!.locator('.sc-frame')).toHaveAttribute('data-drawn', /^wing:/, { timeout: 60_000 });
  expect(await s.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows().length)).toBe(1);
  await client.ok('close_window', { window: 'wing' });
  expect(await s.end(ALONE_MS)).toBe(0);
  expect(s.seen.size).toBe(1);
});

test('S4: with --pages, the home of the project', async () => {
  const s = await launch('--pages', project);
  const home = await s.app.firstWindow();
  await expect(home.getByRole('heading', { level: 1, name: /Wing/ })).toBeVisible({ timeout: 30_000 });
});
