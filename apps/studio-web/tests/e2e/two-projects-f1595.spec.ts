// F-1595 (ADR 1680 D7): two projects have windows at once, in the packaged Studio.
//
// - P8: two sessions, two projects, each open_window with no Studio open: two Studios, one for each project. Then the
//   same two as this test starts them, so that it can look into them: both windows drawn, not at one place, and both
//   titles name their project; the first window's title follows the start of the second Studio.
// - P9: one of the two ends: the other keeps its window, its picture and its run, and its title is the name alone again.
//
// Skipped only when out/packaged has no engine.
import { _electron as electron, expect, test, type ElectronApplication } from '@playwright/test';
import { execFileSync, spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { engineFile } from '../../scripts/installer-config.mjs';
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

const { executable } = JSON.parse(readFileSync(path.join(appRoot, 'out', 'packaged.json'), 'utf8')) as { executable: string };

/** ADR 1625 K5: from the last close to the end of a Studio in screens mode. */
const END_MS = 25_000;
const NAMES = ['Boat', 'Fan'] as const;
const WINDOWS = ['hull', 'blade'] as const;

/** A minimal MCP client over stdio (as in screens-f1521.spec.ts). */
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
  static async start(project: string, ...more: string[]): Promise<McpClient> {
    const c = new McpClient(spawn(mcp, ['--project', project, ...more], { cwd: project, windowsHide: true, env }));
    clients.push(c);
    await c.request('initialize', { protocolVersion: '2025-03-26', capabilities: {}, clientInfo: { name: 'claude-code-stand-in', version: '0' } });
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

let dir = '';
let env: Record<string, string> = {};
const projects: string[] = [];
const sessions: McpClient[] = [];
const clients: McpClient[] = [];
const apps: ElectronApplication[] = [];

/** A folder of this test as every command line has it: the temporary folder before it may be written in two ways (8.3 names). */
const own = (folder: string): string => folder.slice(path.dirname(dir).length);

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

async function launch(project: string): Promise<ElectronApplication> {
  // one user folder for both, as two Studios of one person have it
  const userData = path.join(dir, 'user-data');
  noteLaunch({ dir: userData });
  const app = await electron.launch({ executablePath: executable, ...launchArgs([`--user-data-dir=${userData}`, '--screens', project]), env });
  apps.push(app);
  return app;
}

const natives = (app: ElectronApplication) => app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows().map((w) => ({ title: w.getTitle(), bounds: w.getBounds() })));
const pageOf = (app: ElectronApplication, name: string) => until(() => app.windows().find((p) => p.url().endsWith(`#/window/${name}`)) ?? null, 30_000, `the page of ${name}`);
const picture = async (app: ElectronApplication, name: string) => (await pageOf(app, name)).locator('.sc-frame');

test.beforeAll(async () => {
  dir = await scratch('two-projects-f1595');
  env = Object.fromEntries(Object.entries(process.env).filter((e): e is [string, string] => e[1] !== undefined && !/^RCFD_(STUDIO_|BIN$|MCP_BIN$|RUNNER_BIN$)/.test(e[0])));
  env['RCFD_STUDIO_RECENT'] = path.join(dir, 'recent.json');
  env['RCFD_STUDIO_STATE_DIR'] = path.join(dir, 'state');
  env['RCFD_STUDIO_CLAUDE'] = path.join(dir, 'no-claude', 'claude.exe');
  env['RCFD_SITES_FILE'] = path.join(dir, 'no-sites.toml');
  for (const name of NAMES) {
    const project = await emptyProject(path.join(dir, name.toLowerCase()), name);
    writeWing(project);
    projects.push(project);
  }
});

test.afterAll(async () => {
  try {
    for (const c of clients) await c.close();
    for (const a of apps) await a.close().catch(() => undefined);
    for (const p of [...studios(dir), ...mcpPids(own(dir))]) killPid(p);
  } finally {
    for (const p of projects) await endProjectRunner(p);
    await rm(dir, { recursive: true, force: true }).catch(() => undefined);
  }
});

test('P8: two sessions open a window each with no Studio open: two Studios, one for each project', async () => {
  for (const p of projects) sessions.push(await McpClient.start(p));
  for (const s of sessions) {
    const run = (await s.ok('start_run', { case: FLOW_CASE, reason: 'F-1595 e2e' }))['run'] as string;
    let w: Record<string, unknown> = {};
    for (let i = 0; i < 10 && w['terminal'] !== true; i++) w = await s.ok('wait_run', { run, timeout_s: 60 });
    expect(['finished', 'converged']).toContain(w['state']);
    runs.push(run);
  }
  const answers = await Promise.all(sessions.map((s, i) => s.ok('open_window', { window: WINDOWS[i], scene: scene(i) })));
  expect(answers.map((a) => a['studios'])).toEqual([1, 1]);
  const pids = projects.map((p) => studios(p));
  expect(pids.map((p) => p.length)).toEqual([1, 1]);
  expect(pids[0]![0]).not.toBe(pids[1]![0]);
  for (const [i, s] of sessions.entries()) await s.ok('close_window', { window: WINDOWS[i] });
  await until(() => (studios(dir).length === 0 ? true : null), END_MS, 'the end of both');
});

const runs: string[] = [];
const scene = (i: number) => ({ version: 1, run: runs[i], objects: { wing: { show: 'surface', patch: 'wing', field: 'p' } } });

test('P8: both windows are drawn, at two places, and name their projects', async () => {
  for (const [i, s] of sessions.entries()) {
    // a stand-in counts as the Studio while the window is made, so that none is started for it
    const standIn = await McpClient.start(projects[i]!, '--canvas');
    await s.ok('open_window', { window: WINDOWS[i] });
    await standIn.close();
  }
  const first = await launch(projects[0]!);
  await expect(await picture(first, 'hull')).toHaveAttribute('data-drawn', /^wing:/, { timeout: 60_000 });
  await expect.poll(async () => (await natives(first)).map((w) => w.title), { timeout: 15_000 }).toEqual(['hull']);
  const second = await launch(projects[1]!);
  await expect(await picture(second, 'blade')).toHaveAttribute('data-drawn', /^wing:/, { timeout: 60_000 });
  await expect.poll(async () => (await natives(second)).map((w) => w.title), { timeout: 15_000 }).toEqual(['blade · Fan']);
  await expect.poll(async () => (await natives(first)).map((w) => w.title), { timeout: 15_000 }).toEqual(['hull · Boat']);
  const [a, b] = [(await natives(first))[0]!.bounds, (await natives(second))[0]!.bounds];
  console.log(`P8: ${JSON.stringify(a)} and ${JSON.stringify(b)}`);
  expect([b.x, b.y]).not.toEqual([a.x, a.y]);
});

test('P9: one ends, the other keeps its window, its picture and its run', async () => {
  const [first, second] = [apps[0]!, apps[1]!];
  const drawn = await (await picture(first, 'hull')).getAttribute('data-drawn');
  const run = (await sessions[0]!.ok('start_run', { case: FLOW_CASE, reason: 'F-1595 P9' }))['run'] as string;
  const ended = new Promise<void>((done) => second.process().once('exit', () => done()));
  await sessions[1]!.ok('close_window', { window: 'blade' });
  await ended;
  await expect.poll(async () => (await natives(first)).map((w) => w.title), { timeout: 15_000 }).toEqual(['hull']);
  expect(await (await picture(first, 'hull')).getAttribute('data-drawn')).toBe(drawn);
  let w: Record<string, unknown> = {};
  for (let i = 0; i < 10 && w['terminal'] !== true; i++) w = await sessions[0]!.ok('wait_run', { run, timeout_s: 60 });
  expect(['finished', 'converged']).toContain(w['state']);
  expect(studios(projects[0]!)).toHaveLength(1);
  expect(studios(projects[1]!)).toEqual([]);
});
