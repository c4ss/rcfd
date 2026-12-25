// F-1369 (ADR 1456), row S2: the lists of the packaged Studio say "failed, diverged" for a real diverged session (a real
// `rcfd serve`) and a real diverged run (the project's runner): the command palette's choices, the settings page's select
// and list, the select of the plots page. A session and a run that ended well beside them read as before. Screenshots go
// to test-results-visual/f1369/.
import { expect, test } from '@playwright/test';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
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

const SHOTS = path.join(appRoot, 'test-results-visual', 'f1369');
/** The cavity in PISO steps; the Courant guard trips at step 1 with `limit` 1e-3 and never with 50. */
const cavity = (limit: string) => `[mesh]
generator = "cavity_2d"
nx = 12
ny = 12
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
convection = "upwind"
algorithm = "piso"
divergence_courant_limit = ${limit}
dt = 0.05
end_time = 0.1
`;

let dir = '';
let service: RunningRcfd | null = null;
let runner: Runner | null = null;
let studio: Studio | null = null;

test.beforeAll(() => {
  mkdirSync(SHOTS, { recursive: true });
  dir = mkdtempSync(path.join(os.tmpdir(), 'rcfd-f1369-'));
});

test.afterAll(async () => {
  await studio?.app.close();
  await service?.stop();
  if (service) killIfRcfd(service.pid);
  if (runner) {
    await runner.cleanUp(null);
    for (const p of mcpPids(runner.project)) killPid(p);
  }
  if (dir) rmSync(dir, { recursive: true, force: true });
});

test('S2 palette, settings and plots lists say that a session or a run diverged', async () => {
  test.setTimeout(180_000);
  const project = await copyExample('quick-start', dir);
  writeFileSync(path.join(project, 'cases', 'diverging.toml'), cavity('1e-3'));
  runner = new Runner(runnerExe!, project);
  runner.ensure();
  const id = runner.submit('cases/diverging.toml');
  await until(() => (runner!.status(id).state === 'failed' ? true : null), 120_000, 'the diverged run');
  service = await startRcfd(rcfd!, 0, ['--root', project]);
  studio = await launchStudio({
    RCFD_STUDIO_SERVICE: `127.0.0.1:${service.port}`,
    RCFD_STUDIO_STATE_DIR: path.join(dir, 'state'),
    RCFD_STUDIO_MCP: mcp!,
    RCFD_STUDIO_RECENT: path.join(dir, 'recent.json'),
  });
  const { app, page } = studio;
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  await untilState(page, (s) => s.status === 'connected');
  const call = async <T>(method: string, params: Record<string, unknown>): Promise<T> => {
    const r = await page.evaluate(([m, p]) => window.studioService.call(m as never, p as Record<string, unknown>, { timeoutMs: 60_000 }), [method, params] as const);
    if (!r.ok) throw new Error(`${method}: ${r.error.message}`);
    return r.result as T;
  };
  const ran = async (limit: string, state: string): Promise<string> => {
    const { session } = await call<{ session: string }>('session.create', { toml: cavity(limit) });
    await call('run.start', { session });
    await expect.poll(async () => (await call<{ state: string }>('run.status', { session })).state, { timeout: 60_000 }).toBe(state);
    return session;
  };
  const bad = await ran('1e-3', 'failed');
  const good = await ran('50.0', 'finished');

  await stubDialog(app, project);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 20_000 });

  const dialog = page.getByRole('dialog', { name: 'Command palette' });
  const details = (list: string) =>
    dialog
      .getByRole('listbox', { name: list })
      .getByRole('option')
      .evaluateAll((els) => Object.fromEntries(els.map((e) => [e.getAttribute('data-key') ?? '', e.querySelector('.cp-item-id')?.textContent ?? ''])) as Record<string, string>);
  await page.keyboard.press('Control+K');
  await expect(dialog.getByLabel('Find a command by its name or its id')).toBeFocused();
  await page.keyboard.type('run.status');
  await expect(dialog.getByRole('option').first()).toHaveAttribute('data-key', 'run.status');
  await page.keyboard.press('Enter');
  await expect.poll(() => details('Choose a session')).toEqual({ [bad]: 'failed, diverged', [good]: 'finished' });
  await page.screenshot({ path: path.join(SHOTS, 'palette-session.png'), scale: 'css' });
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();

  await page.keyboard.press('Control+.');
  await expect.poll(async () => (await details('Choose a run'))[id]).toBe('cases/diverging.toml · failed, diverged · step 1');
  expect(Object.values(await details('Choose a run')).filter((d) => d.includes('diverged'))).toHaveLength(1);
  await page.screenshot({ path: path.join(SHOTS, 'palette-run.png'), scale: 'css' });
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();

  await page.evaluate(() => {
    location.hash = '#/settings';
  });
  const item = (s: string) => page.getByRole('list', { name: 'Sessions of the service' }).getByRole('listitem').filter({ hasText: `Open ${s}` });
  await expect(item(bad).locator('span').last()).toHaveText('failed, diverged');
  await expect(item(good).locator('span').last()).toHaveText('finished');
  await page.getByRole('button', { name: 'Session', exact: false }).filter({ hasText: 'Choose a session' }).click();
  await expect(page.getByRole('option', { name: `${bad} (failed, diverged)` })).toBeVisible();
  await expect(page.getByRole('option', { name: `${good} (finished)` })).toBeVisible();
  await page.screenshot({ path: path.join(SHOTS, 'settings.png'), scale: 'css' });
  await page.keyboard.press('Escape');

  await page.evaluate((s) => {
    location.hash = `#/dev/plots?session=${s}`;
  }, bad);
  await expect(page.locator('.plots-dev-session')).toContainText(`${bad} · failed, diverged`);
  await page.screenshot({ path: path.join(SHOTS, 'plots.png'), scale: 'css' });
});
