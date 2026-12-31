// F-1581 (ADR 1667, amendment 1), check W7: a piston runs in a project, and a window of the packaged Studio shows its moving
// wall where the case prescribes it: at the first, the middle and the last saved time, measured in the picture, and after a
// replay of all of them. The wall `xmin` of a box of 1 x 0.2 m moves by 20 t^2 (m). The place on the screen is worked out
// here from the camera's eye and angle, without the Studio's camera. Skipped only when out/packaged has no engine.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import readline from 'node:readline';
import { engineFile } from '../../scripts/installer-config.mjs';
import type { SceneView } from '../../src/shared/windows.js';
import { until } from '../support/fake-service.js';
import { decodePng, pixel } from '../support/png.js';
import { emptyProject, mcpPids, scratch, stubDialog } from '../support/project.js';
import { killIfRcfd, killPid } from '../support/rcfd.js';
import { endProjectRunner } from '../support/runner.js';
import { launchStudio, packagedBin, type Studio } from '../support/studio.js';

const bin = packagedBin();
const mcp = path.join(bin, engineFile('rcfd-mcp'));
test.skip(!existsSync(mcp), `ADR 1667: out/packaged has no engine (${bin}): packaged with --no-engine`);
test.describe.configure({ mode: 'serial', timeout: 240_000 });

const CASE = 'cases/piston.toml';
/** Where the case puts the wall at time `t` (m). */
const wallAt = (t: number): number => 20 * t * t;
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
let page: Page;
let count = 0;
const ENGINE_VARS = ['RCFD_BIN', 'RCFD_MCP_BIN', 'RCFD_RUNNER_BIN'] as const;
const savedEngineVars: Partial<Record<(typeof ENGINE_VARS)[number], string>> = {};

test.beforeAll(async () => {
  for (const k of ENGINE_VARS) {
    const v = process.env[k];
    if (v !== undefined) savedEngineVars[k] = v;
    delete process.env[k];
  }
  dir = await scratch('moving-f1581');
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

interface Listed {
  readonly name: string;
  readonly view: SceneView;
  readonly draw: Record<string, { readonly snapshot: number; readonly box: { readonly min: readonly number[]; readonly max: readonly number[] } }>;
  readonly probes: Record<string, { readonly snapshot: number; readonly snapshots: number; readonly time: number; readonly point: readonly number[]; readonly value: number | null }>;
}
const listed = async (): Promise<Listed> => ((await client.ok('list_windows', {}))['windows'] as Listed[]).find((w) => w.name === 'piston')!;

/** Wait until the page has drawn snapshot `i`, then compare the wall in the engine's words and in the picture. */
async function wallStands(i: number): Promise<void> {
  const frame = page.locator('.sc-frame');
  await expect(frame).toHaveAttribute('data-at', `body:${i} cut:${i}`, { timeout: 30_000 });
  await expect.poll(() => frame.evaluate((e) => e.dataset['drawn'] === e.dataset['shown']), { timeout: 30_000 }).toBe(true);
  await expect(page.locator('[role="alert"]')).toHaveCount(0);
  const w = await listed();
  const { time, point, snapshot } = w.probes['wall']!;
  const { min, max } = w.draw['body']!.box;
  const want = wallAt(time);
  expect(snapshot).toBe(i);
  expect(Math.abs(min[0]! - want)).toBeLessThanOrEqual(1e-12);
  expect(Math.abs(point[0]! - want)).toBeLessThanOrEqual(1e-12);

  // the left edge of the face towards the eye, which looks along -z with y up
  const img = decodePng(await frame.screenshot({ scale: 'css', style: '.sc-probes { visibility: hidden !important }' }));
  const { eye, fov } = w.view;
  const perMetre = img.height / 2 / (Math.tan((fov * Math.PI) / 360) * (eye[2] - max[2]!));
  const x = img.width / 2 + (want - eye[0]) * perMetre;
  const y = img.height / 2 - (0.17 - eye[1]) * perMetre;
  const [out, inside] = [pixel(img, x - 25, y), pixel(img, x + 6, y)];
  const far = (a: readonly number[], b: readonly number[]): number => Math.hypot(...a.map((v, k) => v - b[k]!));
  expect(far(out, inside), 'the body stands out from the ground').toBeGreaterThan(20);
  let edge = Math.round(x) - 25;
  while (edge < x + 6 && far(pixel(img, edge, y), out) < far(out, inside) / 2) edge++;
  console.log(`W7: snapshot ${i}, t ${time} s: the wall at ${want} m, in the picture at ${edge} px, expected ${x.toFixed(2)} px`);
  expect(Math.abs(edge - x)).toBeLessThanOrEqual(1);
}

test('W7: the piston runs in the project and its window opens', async () => {
  const run = (await client.ok('start_run', { case: CASE, reason: 'F-1581 e2e' }))['run'] as string;
  let w: Record<string, unknown> = {};
  for (let i = 0; i < 10 && w['terminal'] !== true; i++) w = await client.ok('wait_run', { run, timeout_s: 60 });
  expect(['finished', 'converged']).toContain(w['state']);
  await client.ok('open_window', {
    window: 'piston',
    scene: {
      version: 1,
      run,
      camera: { eye: [0.5, 0.1, 2.2], target: [0.5, 0.1, 0] },
      objects: { body: { show: 'surface', field: 'p' }, cut: { show: 'cut', axis: 'y', at: 0.07, field: 'p' } },
    },
  });
  await client.ok('place_probe', { window: 'piston', probe: 'wall', patch: 'xmin', near: [0, 0.05, 0], field: 'p' });
  page = await until(() => studio.app.windows().find((p) => p.url().endsWith('#/window/piston')) ?? null, 15_000, 'the page of the window');
  count = (await listed()).probes['wall']!.snapshots;
  expect(count).toBeGreaterThanOrEqual(5);
});

test('W7: at three saved times the wall in the picture is where the case puts it', async () => {
  for (const i of [0, Math.floor(count / 2), count - 1, 0]) {
    await client.ok('seek', { to: { snapshot: i } });
    await wallStands(i);
  }
});

test('W7: a replay draws every saved time in order and ends with the wall at its last place', async () => {
  await page.evaluate(() => {
    const w = window as unknown as { seen: string[] };
    const frame = document.querySelector<HTMLElement>('.sc-frame')!;
    w.seen = [frame.dataset['at']!];
    new MutationObserver(() => {
      const at = frame.dataset['at']!;
      if (w.seen.at(-1) !== at) w.seen.push(at);
    }).observe(frame, { attributes: true, attributeFilter: ['data-at'] });
  });
  await client.ok('play', { from: { snapshot: 0 }, to: { event: 'last' }, seconds: count });
  await wallStands(count - 1);
  const seen = await page.evaluate(() => (window as unknown as { seen: string[] }).seen);
  expect(seen).toEqual(Array.from({ length: count }, (_, i) => `body:${i} cut:${i}`));
  await page.screenshot({ path: test.info().outputPath('piston.png') });
});
