// F-1734 (ADR 1790), check H1: a reading is judged by the whole picture of its window. The probe is on a wall that the body
// hides from the eye, well in the middle of the view: the body is drawn faint and the camera stays, in whatever order the
// objects are read. H4: at another time the body is solid again. Skipped only when out/packaged has no engine.
import { expect, test } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import readline from 'node:readline';
import { engineFile } from '../../scripts/installer-config.mjs';
import { until } from '../support/fake-service.js';
import { emptyProject, mcpPids, scratch, stubDialog } from '../support/project.js';
import { killIfRcfd, killPid } from '../support/rcfd.js';
import { endProjectRunner } from '../support/runner.js';
import { launchStudio, packagedBin, type Studio } from '../support/studio.js';

const bin = packagedBin();
const mcp = path.join(bin, engineFile('rcfd-mcp'));
test.skip(!existsSync(mcp), `ADR 1790: out/packaged has no engine (${bin}): packaged with --no-engine`);
test.describe.configure({ mode: 'serial', timeout: 240_000 });

const CASE = 'cases/piston.toml';
const PISTON = `
[mesh]
generator = "box_2d"
nx = 20
ny = 2
lx = 1.0
ly = 0.2
[physics]
nu = 0.01
rho = 1.0
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "zero_gradient"
[boundaries.ymax]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = 0.005
end_time = 0.1
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
deformation = "smoothing"
displacement_expression_x = "20 [m/s^2] * t^2"
fixed_patches = ["xmax"]
[output]
store_interval = 4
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
const ENGINE_VARS = ['RCFD_BIN', 'RCFD_MCP_BIN', 'RCFD_RUNNER_BIN'] as const;
const savedEngineVars: Partial<Record<(typeof ENGINE_VARS)[number], string>> = {};

test.beforeAll(async () => {
  for (const k of ENGINE_VARS) {
    const v = process.env[k];
    if (v !== undefined) savedEngineVars[k] = v;
    delete process.env[k];
  }
  dir = await scratch('hidden-f1734');
  project = await emptyProject(dir, 'Piston');
  userData = path.join(dir, 'user-data');
  writeFileSync(path.join(project, CASE), PISTON);
  studio = await launchStudio({}, [`--user-data-dir=${userData}`]);
  await stubDialog(studio.app, project);
  await studio.page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(studio.page.getByRole('heading', { level: 1, name: /Piston/ })).toBeVisible({ timeout: 30_000 });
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

test('H1: a hidden place makes the body faint and leaves the camera, in every window', async () => {
  const run = (await client.ok('start_run', { case: CASE, reason: 'F-1734 e2e' }))['run'] as string;
  let w: Record<string, unknown> = {};
  for (let i = 0; i < 10 && w['terminal'] !== true; i++) w = await client.ok('wait_run', { run, timeout_s: 60 });
  expect(['finished', 'converged']).toContain(w['state']);
  const camera = { eye: [0.5, 0.1, 2.2], target: [0.5, 0.1, 0] };
  for (const name of ['one', 'two', 'three']) {
    await client.ok('open_window', {
      window: name,
      scene: { version: 1, run, camera, objects: { body: { show: 'surface', field: 'p' }, cut: { show: 'cut', axis: 'y', at: 0.07, field: 'p' } } },
    });
    if (name === 'three') await client.ok('seek', { to: { snapshot: 0 } });
    await client.ok('place_probe', { window: name, probe: 'wall', patch: 'xmin', near: [0, 0.05, 0], field: 'p' });
    const page = await until(() => studio.app.windows().find((p) => p.url().endsWith(`#/window/${name}`)) ?? null, 15_000, `the page of ${name}`);
    const frame = page.locator('.sc-frame');
    await expect(frame).toHaveAttribute('data-at', /^body:\d+ cut:\d+$/, { timeout: 30_000 });
    await expect(frame, `the body in window ${name}`).toHaveAttribute('data-faded', 'body', { timeout: 15_000 });
    await expect(frame).toHaveAttribute('data-gliding', 'false');
    expect(JSON.parse((await frame.getAttribute('data-view'))!)).toEqual(camera);
    if (name === 'three') {
      // H4: the value belongs to the first time; at another the body is solid, and stays so
      for (const i of [2, 0]) {
        await client.ok('seek', { to: { snapshot: i } });
        await expect(frame).toHaveAttribute('data-at', `body:${i} cut:${i}`, { timeout: 30_000 });
        await expect(frame).toHaveAttribute('data-faded', '');
      }
      expect(JSON.parse((await frame.getAttribute('data-view'))!)).toEqual(camera);
    }
    await client.ok('close_window', { window: name });
  }
});
