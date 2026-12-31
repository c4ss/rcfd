// F-1596 (ADR 1681), checks M8 and M9: one window of the packaged Studio, opened before its mesh is there. It says each stage
// that a script reports within LIMIT_MS, then shows the mesh, then a run on it; the camera that the person has turned on the
// mesh stays, bit for bit. Skipped only when out/packaged has no engine.
import { expect, test, type Page } from '@playwright/test';
import { execFileSync, spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import readline from 'node:readline';
import { engineFile } from '../../scripts/installer-config.mjs';
import type { SceneWindow } from '../../src/shared/windows.js';
import { until } from '../support/fake-service.js';
import { emptyProject, mcpPids, scratch, stubDialog } from '../support/project.js';
import { killIfRcfd, killPid } from '../support/rcfd.js';
import { endProjectRunner } from '../support/runner.js';
import { launchStudio, packagedBin, type Studio } from '../support/studio.js';

const bin = packagedBin();
const mcp = path.join(bin, engineFile('rcfd-mcp'));
test.skip(!existsSync(mcp), `ADR 1681: out/packaged has no engine (${bin}): packaged with --no-engine`);
test.describe.configure({ mode: 'serial', timeout: 240_000 });

const MESH = 'meshes/box.rcfdmesh';
const CASE = 'cases/box.toml';
/** ADR 1681 M9: from the engine's word to the window. */
const LIMIT_MS = 15_000;
const wall = (n: string, more = ''): string => `[boundaries.${n}]\nvelocity = "fixed"\n${more}`;
const caseOf = (file: string): string => `
[mesh]
source = "file"
file = "${file}"
[physics]
nu = 0.1
rho = 1.0
${['xmin', 'xmax', 'ymin', 'zmin', 'zmax'].map((n) => wall(n)).join('')}${wall('ymax', 'velocity_value = [1.0, 0.0, 0.0]\n')}[solver]
algorithm = "piso"
convection = "central"
dt = 0.005
end_time = 0.02
[output]
store_interval = 1
`;

/** A minimal MCP client over stdio. */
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
  static async start(project: string): Promise<McpClient> {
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
  async ok(name: string, args: Record<string, unknown>): Promise<Record<string, unknown>> {
    const m = await this.request('tools/call', { name, arguments: args });
    const r = m['result'] as { isError?: boolean; structuredContent?: Record<string, unknown> } | undefined;
    if (!r || r.isError === true) throw new Error(`${name}: ${JSON.stringify(m).slice(0, 800)}`);
    return r.structuredContent ?? {};
  }
  async close(): Promise<void> {
    if (this.child.exitCode !== null || this.child.signalCode !== null) return;
    const ended = new Promise<void>((done) => this.child.once('exit', () => done()));
    this.child.stdin.end();
    if (this.child.pid) killPid(this.child.pid);
    await ended;
  }
}

let dir = '';
let project = '';
let userData = '';
let studio: Studio;
let client: McpClient;
let page: Page;
const ENGINE_VARS = ['RCFD_BIN', 'RCFD_MCP_BIN', 'RCFD_RUNNER_BIN'] as const;
const savedEngineVars: Partial<Record<(typeof ENGINE_VARS)[number], string>> = {};

test.beforeAll(async () => {
  for (const k of ENGINE_VARS) {
    const v = process.env[k];
    if (v !== undefined) savedEngineVars[k] = v;
    delete process.env[k];
  }
  dir = await scratch('mesh-f1596');
  project = await emptyProject(dir, 'Duct');
  userData = path.join(dir, 'user-data');
  studio = await launchStudio({}, [`--user-data-dir=${userData}`]);
  await stubDialog(studio.app, project);
  await studio.page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(studio.page.getByRole('heading', { level: 1, name: /Duct/ })).toBeVisible({ timeout: 30_000 });
  client = await McpClient.start(project);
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

const listed = async (): Promise<SceneWindow> => ((await client.ok('list_windows', {}))['windows'] as SceneWindow[]).find((w) => w.name === 'flow')!;
const report = (...args: string[]): unknown => execFileSync(path.join(bin, engineFile('rcfd')), ['project', 'mesh-making', project, 'box.rcfdmesh', ...args], { windowsHide: true });
const frame = () => page.locator('.sc-frame');
const strip = () => page.locator('.sc-making');

/** Wait until the page says `showing` and has drawn what it shows. */
async function shows(showing: string, text: RegExp): Promise<void> {
  await expect(strip()).toHaveAttribute('data-showing', showing, { timeout: LIMIT_MS });
  await expect(frame()).toHaveAttribute('data-shown', text, { timeout: LIMIT_MS });
  await expect.poll(() => frame().evaluate((e) => e.dataset['drawn'] === e.dataset['shown']), { timeout: 30_000 }).toBe(true);
  await expect(page.locator('[role="alert"]')).toHaveCount(0);
}

test('M8, M9: a window opened before the mesh says so, and says each stage as it comes', async () => {
  const objects = { body: { show: 'surface' }, cells: { show: 'cut', axis: 'x', at: 0.05 } };
  await client.ok('open_window', { window: 'flow', scene: { version: 1, mesh: MESH, objects } });
  page = await until(() => studio.app.windows().find((p) => p.url().endsWith('#/window/flow')) ?? null, 15_000, 'the page of the window');
  await expect(strip()).toHaveAttribute('data-showing', 'waiting', { timeout: LIMIT_MS });
  await expect(strip()).toContainText(`waits for ${MESH}`);

  let slowest = 0;
  for (const [stage, state] of [['surface', 'now'], ['surface', 'done'], ['inside', 'now']] as const) {
    const t0 = Date.now();
    report('--stage', stage, '--state', state, '--tool', 'gmsh <b>5</b>');
    await expect(strip().locator(`[data-stage="${stage}"]`)).toHaveAttribute('data-state', state, { timeout: LIMIT_MS });
    slowest = Math.max(slowest, Date.now() - t0);
  }
  console.log(`M9: a stage is in the window at most ${slowest} ms after its command began (limit ${LIMIT_MS})`);
  expect(slowest).toBeLessThanOrEqual(LIMIT_MS);
  await expect(strip()).toContainText('no picture of this stage');
  await expect(strip().locator('b')).toHaveCount(0);
  await expect(frame()).toHaveAttribute('data-shown', '');
  report('--end', 'done');
});

test('M8: the mesh, and then a run on it, in the same window with the camera as the person turned it', async () => {
  const built = await client.ok('build_mesh', { name: 'box', family: 'box_3d', params: { nx: 4, ny: 3, nz: 2, lx: 0.4, ly: 0.3, lz: 0.2 } });
  // 52 outer faces of two triangles
  await shows('mesh', /body:patch:104/);
  const patches = page.locator('.sc-patches[data-object="body"] li');
  expect(await patches.evaluateAll((l) => l.map((e) => (e as HTMLElement).dataset['patch']))).toEqual((await listed()).draw!['body']!.patches);
  await page.screenshot({ path: test.info().outputPath('mesh.png') });

  const box = (await frame().boundingBox())!;
  await page.mouse.move(box.x + 200, box.y + 100);
  await page.mouse.down({ button: 'middle' });
  await page.mouse.move(box.x + 240, box.y + 125);
  await page.mouse.up({ button: 'middle' });
  await expect(frame()).toHaveAttribute('data-camera-moved', 'true');
  const view = await frame().getAttribute('data-view');

  writeFileSync(path.join(project, CASE), caseOf(built['mesh_file'] as string));
  const run = (await client.ok('start_run', { case: CASE }))['run'] as string;
  await shows('run', /^(?!.*body:patch:)body:\w+:104/);
  const w = await listed();
  expect(w.mesh?.run).toBe(run);
  expect(w.draw!['body']).toMatchObject({ run, edges: 104 });
  // the time comes with the run
  await expect(page.locator('.sc-clock')).toHaveAttribute('data-run', run);
  await page.screenshot({ path: test.info().outputPath('run.png') });
  expect(await frame().getAttribute('data-view')).toBe(view);
  expect(studio.app.windows().filter((p) => p.url().includes('#/window/'))).toHaveLength(1);

  let end: Record<string, unknown> = {};
  for (let i = 0; i < 10 && end['terminal'] !== true; i++) end = await client.ok('wait_run', { run, timeout_s: 60 });
  expect(['finished', 'converged']).toContain(end['state']);

  // a window that keeps the mesh has no time, though the one beside it has
  await client.ok('open_window', { window: 'still', scene: { version: 1, mesh: MESH, follow: false, objects: { body: { show: 'surface' } } } });
  const still = await until(() => studio.app.windows().find((p) => p.url().endsWith('#/window/still')) ?? null, 15_000, 'the page of the second window');
  await expect(still.locator('.sc-frame')).toHaveAttribute('data-shown', 'body:patch:104', { timeout: LIMIT_MS });
  await expect(page.locator('.sc-clock')).toBeVisible();
  await expect(still.locator('.sc-clock')).toHaveCount(0);
});
