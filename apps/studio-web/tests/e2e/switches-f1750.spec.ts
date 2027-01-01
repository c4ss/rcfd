// F-1750 (ADR 1806), check S2: two clicks on a switch of a window, the second long before the engine has answered the first:
// it is on and off again at once, and stays so. The pin, and "Follow readings". Skipped only when out/packaged has no engine.
import { expect, test, type Locator } from '@playwright/test';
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
test.skip(!existsSync(mcp), `ADR 1806: out/packaged has no engine (${bin}): packaged with --no-engine`);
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
  dir = await scratch('switches-f1750');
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

/** Two clicks 10 ms apart: what the switch says right after each. */
const twice = (b: Locator) =>
  b.evaluate(async (e: HTMLElement) => {
    const said: (string | null)[] = [];
    for (let i = 0; i < 2; i++) {
      e.click();
      await new Promise((d) => setTimeout(d, 10));
      said.push(e.getAttribute('aria-pressed'));
    }
    return said;
  });

test('S2: two clicks within one answer of the engine are on and off', async () => {
  const run = (await client.ok('start_run', { case: CASE, reason: 'F-1750 e2e' }))['run'] as string;
  let w: Record<string, unknown> = {};
  for (let i = 0; i < 10 && w['terminal'] !== true; i++) w = await client.ok('wait_run', { run, timeout_s: 60 });
  expect(['finished', 'converged']).toContain(w['state']);
  await client.ok('open_window', { window: 'one', scene: { version: 1, run, objects: { body: { show: 'surface', field: 'p' } } } });
  await client.ok('sample_field', { run, field: 'p', points: [[0.5, 0.1, 0]], reason: 'F-1750 e2e' });
  const page = await until(() => studio.app.windows().find((p) => p.url().endsWith('#/window/one')) ?? null, 15_000, 'the page');
  await expect(page.locator('.sc-frame')).toHaveAttribute('data-at', /^body:\d+$/, { timeout: 30_000 });

  const pin = page.getByRole('button', { name: 'Keep this window open' });
  const pinned = async () => ((await client.ok('list_windows', {}))['windows'] as { name: string; pinned?: boolean }[]).find((x) => x.name === 'one')?.pinned === true;
  await expect(pin).toHaveAttribute('aria-pressed', 'false');
  expect(await twice(pin)).toEqual(['true', 'false']);
  await page.waitForTimeout(3000);
  await expect(pin).toHaveAttribute('aria-pressed', 'false');
  expect(await pinned()).toBe(false);
  // one click is one click
  await pin.click();
  await until(async () => ((await pinned()) ? true : null), 15_000, 'the pin');
  await expect(pin).toHaveAttribute('aria-pressed', 'true');

  const follow = page.getByRole('button', { name: 'Follow readings' });
  const reads = page.locator('.sc-reads');
  await expect(follow).toHaveAttribute('aria-pressed', 'true', { timeout: 15_000 });
  expect(await twice(follow)).toEqual(['false', 'true']);
  await page.waitForTimeout(3000);
  await expect(follow).toHaveAttribute('aria-pressed', 'true');
  await expect(reads).toHaveAttribute('data-follow', 'true');
  await follow.click();
  await expect(reads).toHaveAttribute('data-follow', 'false', { timeout: 15_000 });
});
