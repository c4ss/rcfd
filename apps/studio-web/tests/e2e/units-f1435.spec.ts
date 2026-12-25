// F-1435 (ADR 1561) U8: the unit that the engine knows of a field it stored stands in the window: at the legend of the scene, at
// a probe and at a curve, and in the answer of sample_field. The packaged Studio and the packaged rcfd-mcp, on a turbulent
// flow in time that a run of the packaged engine computes. A store without what the engine said beside it says "unknown".
//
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

const UNITS = { p: 'm^2/s^2', k: 'm^2/s^2', epsilon: 'm^2/s^3', ux: 'm/s', dye: 'unknown' } as const;
const CASE = 'cases/lid.toml';
const LID = `title = "A lid that drags a turbulent flow"
[mesh]
generator = "box_2d"
nx = 16
ny = 16
lx = 1.0
ly = 1.0
[physics]
nu = 1e-4
[turbulence]
model = "k_epsilon"
k_initial = 0.01
epsilon_initial = 0.01
[scalars.dye]
diffusivity = 0.01
initial = 0.5
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
turbulence_length = 0.07
velocity_value = [1.0, 0.0, 0.0]
[solver]
algorithm = "pimple"
dt = 0.01
end_time = 0.2
[output]
store_interval = 10
store_fields = ["ux", "uy", "uz", "p", "k", "epsilon", "dye"]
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
  dir = await scratch('units-f1435');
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
const legend = (page: Page) => page.locator('.sc-legends .gl-unit');
const at = [0.52, 0.52, 0.01];
const sampled = async (field: string) => (await client.ok('sample_field', { run, field, points: [at] }))['unit'];

/** A window coloured by the field, a probe in it and its curve in a second window; what each says. */
async function say(field: keyof typeof UNITS, name: string, unit: string): Promise<void> {
  await client.ok('open_window', { window: name, scene: { version: 1, run, objects: { box: { show: 'surface', field } } } });
  const page = await pageOf(name);
  await expect(legend(page)).toHaveText([unit], { timeout: 30_000 });
  const a = await client.ok('place_probe', { window: name, probe: 'middle', at, field, curve: `${name}-time` });
  expect(a['unit']).toBe(unit);
  await expect(page.locator('[data-probe="middle"] .gl-unit')).toHaveText([unit], { timeout: 30_000 });
  const curve = await pageOf(`${name}-time`);
  await expect(curve.locator('.plot-legend [data-probe] .gl-unit')).toHaveText([unit], { timeout: 30_000 });
  await page.screenshot({ path: test.info().outputPath(`${name}.png`) });
  await curve.screenshot({ path: test.info().outputPath(`${name}-time.png`) });
  console.log(`U8: ${name}: legend, probe, curve and tool say ${unit}`);
}

test('U8: a new run says the units its engine knows', async () => {
  run = (await client.ok('start_run', { case: CASE, reason: 'F-1435 e2e' }))['run'] as string;
  let w: Record<string, unknown> = {};
  for (let i = 0; i < 4 && w['terminal'] !== true; i++) w = await client.ok('wait_run', { run, timeout_s: 45 });
  expect(['finished', 'converged']).toContain(w['state']);
  for (const [f, unit] of Object.entries(UNITS)) expect(await sampled(f), f).toBe(unit);
  await say('p', 'pressure', UNITS.p);
  await say('k', 'turbulence', UNITS.k);
});

test('U8: without what the engine said, the store has the word it always had', async () => {
  await rm(path.join(project, 'runs', run, 'output', 'field-units.json'));
  expect(await sampled('p')).toBe('unknown');
  expect(await sampled('ux')).toBe('m/s');
  // the same windows, opened again (there is room for four)
  await say('p', 'pressure', 'unknown');
});
