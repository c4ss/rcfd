// F-1367 (ADR 1451): a real diverged run in the packaged Studio. A cavity in PISO steps whose lid gets faster and faster
// until the Courant guard trips. P1 as a session of a real `rcfd serve`: the state line and the sentence of a plot without
// lines say that it diverged, with the engine's message. P2 as a run of a project, under the project's runner: the home
// table, the runs table, the selected run and the workspace. Screenshots go to test-results-visual/f1367/.
import { expect, test, type Locator, type Page } from '@playwright/test';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { launchStudio, untilState, type Studio } from '../support/studio.js';
import { appRoot, findRcfd, killIfRcfd, killPid, NO_RCFD, startRcfd, type RunningRcfd } from '../support/rcfd.js';
import { copyExample, findMcp, mcpPids, NO_MCP, stubDialog } from '../support/project.js';
import { findRunner, NO_RUNNER, Runner } from '../support/runner.js';
import { until } from '../support/fake-service.js';

const rcfd = findRcfd();
const mcp = findMcp();
const runnerExe = findRunner();
test.skip(rcfd === null, NO_RCFD);
test.skip(!mcp, NO_MCP);
test.skip(!runnerExe, NO_RUNNER);
test.describe.configure({ mode: 'serial' });

const SHOTS = path.join(appRoot, 'test-results-visual', 'f1367');
/** The cavity of crates/rcfd-api/tests/service_diverged_f1357.rs; `limit` 50 trips at step 10, 1e-3 at step 1. */
const cavity = (limit: string) => `[mesh]
generator = "cavity_2d"
nx = 12
ny = 12
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
velocity_expression_x = "1 [m/s] * (1 + 1e4 * max(t / 1 [s] - 0.16, 0))"
[boundaries.walls]
velocity = "fixed"
[solver]
convection = "upwind"
algorithm = "piso"
divergence_courant_limit = ${limit}
dt = 0.05
end_time = 2.0
`;
/** The steady case of the same file (V3), whose guard trips: it records residuals and no monitor. */
const STEADY = cavity('50.0')
  .replace(/velocity_expression_x = .*/, 'velocity_value = [1.0, 0.0, 0.0]')
  .replace('nu = 0.01', 'nu = 1e-5')
  .replace(/algorithm = [\s\S]*$/, 'algorithm = "simple"\nmax_iterations = 400\ntolerance_u = 1e-14\ntolerance_p = 1e-14\nalpha_u = 1.0\nalpha_p = 1.0\n');

let dir = '';
let service: RunningRcfd | null = null;
let runner: Runner | null = null;
let studio: Studio | null = null;

const shot = (page: Page, name: string) => page.screenshot({ path: path.join(SHOTS, `${name}.png`), scale: 'css' });

async function launch(env: Record<string, string>): Promise<Page> {
  studio = await launchStudio(env);
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  await expect.poll(() => studio!.page.evaluate(() => [innerWidth, innerHeight])).toEqual([1440, 900]);
  return studio.page;
}

async function call<T>(page: Page, method: string, params: Record<string, unknown>): Promise<T> {
  const r = await page.evaluate(([m, p]) => window.studioService.call(m as never, p as Record<string, unknown>, { timeoutMs: 60_000 }), [method, params] as const);
  if (!r.ok) throw new Error(`${method}: ${r.error.message}`);
  return r.result as T;
}

/** ADR 1451 P2: the text of `at` is not wider than its box, nor cut by one around it. */
async function fits(at: Locator): Promise<void> {
  const over = await at.evaluate((e) => {
    const out: string[] = [];
    if (e.scrollWidth > e.clientWidth + 1 && e.clientWidth > 0) out.push(`own ${e.scrollWidth} > ${e.clientWidth}`);
    const r = e.getBoundingClientRect();
    for (let p = e.parentElement; p; p = p.parentElement) {
      const b = p.getBoundingClientRect();
      if (getComputedStyle(p).overflowX !== 'visible' && (r.right > b.right + 1 || r.left < b.left - 1)) out.push(`cut by ${p.className}`);
    }
    return out;
  });
  expect(over).toEqual([]);
}

test.beforeAll(() => {
  mkdirSync(SHOTS, { recursive: true });
  dir = mkdtempSync(path.join(os.tmpdir(), 'rcfd-f1367-'));
});

test.afterEach(async () => {
  await studio?.app.close();
  studio = null;
});

test.afterAll(async () => {
  await service?.stop();
  if (service) killIfRcfd(service.pid);
  if (runner) {
    await runner.cleanUp(null);
    for (const p of mcpPids(runner.project)) killPid(p);
  }
  if (dir) rmSync(dir, { recursive: true, force: true });
});

test('P1 a session that diverged: the state line, a plot without lines, the settings facts', async () => {
  mkdirSync(path.join(dir, 'root'));
  service = await startRcfd(rcfd!, 0, ['--root', path.join(dir, 'root')]);
  const page = await launch({ RCFD_STUDIO_SERVICE: `127.0.0.1:${service.port}`, RCFD_STUDIO_STATE_DIR: path.join(dir, 'state') });
  await untilState(page, (s) => s.status === 'connected');
  const cases = [
    [cavity('50.0'), 'session-step-10', true],
    [cavity('1e-3'), 'session-step-1', true],
    [STEADY, 'session-steady', false],
  ] as const;
  for (const [toml, name, monitors] of cases) {
    const { session } = await call<{ session: string }>(page, 'session.create', { toml });
    await call(page, 'run.start', { session });
    type Status = { state: string; error?: string; diverged?: boolean };
    let status: Status = { state: '' };
    await expect.poll(async () => (status = await call<Status>(page, 'run.status', { session })).state, { timeout: 60_000 }).toBe('failed');
    expect(status.diverged).toBe(true);
    expect(status.error).toContain('divergence guard');
    await page.evaluate((s) => {
      location.hash = `#/dev/plots?session=${s}`;
    }, session);
    const line = page.locator('.plots-dev-state');
    await expect(line.locator('.ui-state-word')).toHaveText('Failed · diverged');
    await expect(line.locator('svg[data-state="failed"]')).toHaveCount(1);
    await expect(line.locator('.plots-dev-fail')).toHaveText(status.error!);
    await fits(line.locator('.plots-dev-fail'));
    await expect(page.locator('.plot--residuals .plot-frame')).toHaveCount(1);
    const monitor = page.getByRole('region', { name: `Monitor · Session ${session}` });
    if (monitors) await expect(monitor.locator('.plot-frame')).toHaveCount(1);
    else {
      const none = monitor.getByRole('status');
      await expect(none).toHaveText(`No monitor values: session ${session} recorded only residuals before it diverged: ${status.error!.replace(/\.$/, '')}.`);
      await expect(none.locator('svg[data-state="failed"]')).toHaveCount(1);
      await fits(none);
    }
    await shot(page, name);
    await page.evaluate((s) => {
      location.hash = `#/settings/${s}`;
    }, session);
    await expect(page.locator('dl.st-facts dd').first()).toHaveText(`failed, diverged: ${status.error}`);
    await page.evaluate(() => {
      location.hash = '';
    });
    await expect(page.getByRole('heading', { name: 'No project open' })).toBeVisible();
  }
});

test('P2 a project run that diverged: home, runs table, selected run, workspace', async () => {
  const project = await copyExample('quick-start', dir);
  writeFileSync(path.join(project, 'cases', 'diverging.toml'), cavity('50.0'));
  runner = new Runner(runnerExe!, project);
  runner.ensure();
  const id = runner.submit('cases/diverging.toml');
  await until(() => (runner!.status(id).state === 'failed' ? true : null), 120_000, 'the diverged run');
  const events = readFileSync(path.join(project, 'runs', id, 'events.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l) as { solver?: { event: string; state: string; reason: string } });
  const finish = events.map((e) => e.solver).find((s) => s?.event === 'finish')!;
  expect(finish.state).toBe('diverged');
  expect(finish.reason).toContain('divergence guard');
  const why = `Diverged: ${finish.reason}`;

  const page = await launch({ RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  await stubDialog(studio!.app, project);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 20_000 });

  const home = page.locator(`.ph-table--runs tr[data-run="${id}"] td`).first();
  await expect(home).toHaveText('Failed, diverged');
  await expect(home).toHaveAttribute('title', why);
  await expect(home.locator('svg[data-state="failed"]')).toHaveCount(1);
  await fits(home.locator('.ui-state-word'));
  await home.scrollIntoViewIfNeeded();
  await shot(page, 'home');

  await page.getByRole('tab', { name: 'Runs' }).click();
  const row = page.getByRole('row').filter({ has: page.locator(`[data-run="${id}"]`) });
  await expect(row.getByText('Failed', { exact: true })).toBeVisible();
  await expect(row.locator('.rv-note')).toHaveText(why);
  await row.click();
  const chosen = page.locator('aside.rv-run .rv-why--failed');
  await expect(chosen).toHaveText(why);
  await fits(chosen);
  // the runner's own reason, with the path of the log, stays one step away
  await expect(page.locator('.rv-history-why').last()).toContainText("the solver ended in state 'diverged'");
  await shot(page, 'runs');

  await page.getByRole('button', { name: 'Open in workspace' }).click();
  const item = page.locator('.ws-item').filter({ has: page.locator(`[data-run="${id}"]`) }).locator('.ws-item-state');
  await expect(item).toHaveText('Failed, diverged');
  await expect(item).toHaveAttribute('title', why);
  await fits(item);
  const end = page.locator(`.tp-band-row[data-run="${id}"] .tp-end`);
  await expect(end).toHaveText(/^failed, diverged · \S+ s$/);
  await expect(end).toHaveAttribute('title', why);
  await expect(end).toHaveAccessibleDescription(why);
  await fits(end);
  await shot(page, 'workspace');
});
