// F-1369 (ADR 1456), row M1: the packaged Studio on a real steady run (the case of diverged-f1367.spec.ts) that diverges:
// it records residuals and has no monitor, and the monitor plot says so. The screenshot goes to test-results-visual/f1369/.
import { expect, test } from '@playwright/test';
import { mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { launchStudio, untilState, type Studio } from '../support/studio.js';
import { appRoot, findRcfd, killIfRcfd, NO_RCFD, startRcfd, type RunningRcfd } from '../support/rcfd.js';

const rcfd = findRcfd();
test.skip(rcfd === null, NO_RCFD);

const SHOTS = path.join(appRoot, 'test-results-visual', 'f1369');
const STEADY = `[mesh]
generator = "cavity_2d"
nx = 12
ny = 12
[physics]
nu = 1e-5
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
convection = "upwind"
algorithm = "simple"
max_iterations = 400
tolerance_u = 1e-14
tolerance_p = 1e-14
alpha_u = 1.0
alpha_p = 1.0
`;

let dir = '';
let service: RunningRcfd | null = null;
let studio: Studio | null = null;

test.afterAll(async () => {
  await studio?.app.close();
  await service?.stop();
  if (service) killIfRcfd(service.pid);
  if (dir) rmSync(dir, { recursive: true, force: true });
});

test('M1 a steady run without monitors that diverged recorded only residuals', async () => {
  mkdirSync(SHOTS, { recursive: true });
  dir = mkdtempSync(path.join(os.tmpdir(), 'rcfd-f1369-'));
  service = await startRcfd(rcfd!, 0, ['--root', dir]);
  studio = await launchStudio({ RCFD_STUDIO_SERVICE: `127.0.0.1:${service.port}`, RCFD_STUDIO_STATE_DIR: path.join(dir, 'state') });
  const { app, page } = studio;
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  await untilState(page, (s) => s.status === 'connected');
  const call = async (method: string, params: Record<string, unknown>) => {
    const r = await page.evaluate(([m, p]) => window.studioService.call(m as never, p as Record<string, unknown>, { timeoutMs: 60_000 }), [method, params] as const);
    if (!r.ok) throw new Error(`${method}: ${r.error.message}`);
    return r.result as Record<string, unknown>;
  };
  const { session } = await call('session.create', { toml: STEADY });
  await call('run.start', { session });
  let status: Record<string, unknown> = {};
  await expect.poll(async () => (status = await call('run.status', { session }))['state'], { timeout: 60_000 }).toBe('failed');
  expect(status['diverged']).toBe(true);
  await page.evaluate((s) => {
    location.hash = `#/dev/plots?session=${s}`;
  }, String(session));
  await expect(page.locator('.plot--residuals .plot-frame')).toHaveCount(1);
  const said = page.getByRole('region', { name: `Monitor · Session ${session}` }).getByRole('status');
  await expect(said).toHaveText(`No monitor values: session ${session} recorded only residuals before it diverged: ${String(status['error']).replace(/\.$/, '')}.`);
  await page.screenshot({ path: path.join(SHOTS, 'steady-monitor.png'), scale: 'css' });
});
