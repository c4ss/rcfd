// ADR 1604 (F-1239): the strip that asks before a run is stopped keeps the focus when it is opened again before the
// animation frame that follows its closing. The packaged Studio and the real runner; the page's frames are held, as on a
// machine that draws late, so the order of events is the same every time.
import { expect, test } from '@playwright/test';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import { copyExample, findMcp, mcpPids, NO_MCP, scratch, stubDialog } from '../support/project.js';
import { findRcfd, killPid, NO_RCFD, startRcfd, type RunningRcfd } from '../support/rcfd.js';
import { findRunner, NO_RUNNER, Runner } from '../support/runner.js';
import { launchStudio, type Studio } from '../support/studio.js';

const rcfd = findRcfd();
const mcp = findMcp();
const runnerExe = findRunner();
test.skip(rcfd === null, NO_RCFD);
test.skip(mcp === null, NO_MCP);
test.skip(runnerExe === null, NO_RUNNER);

const RE100 = 'cases/cavity-re100.toml';
const LONG = ['solver.max_iterations=1000000', 'solver.tolerance_u=1e-14', 'solver.tolerance_p=1e-14'];

let dir = '';
let quick = '';
let service: RunningRcfd;
let runner: Runner;
let studio: Studio;

test.beforeAll(async () => {
  dir = await scratch('adr1604');
  quick = await copyExample('quick-start', dir);
  service = await startRcfd(rcfd!);
  runner = new Runner(runnerExe!, quick);
  studio = await launchStudio({ RCFD_STUDIO_SERVICE: `127.0.0.1:${service.port}`, RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
});

test.afterAll(async () => {
  await studio?.app.close().catch(() => undefined);
  await runner?.endAll();
  await service?.stop();
  for (const p of mcpPids(quick)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

test('a strip opened again before the next frame keeps the focus, and Tab moves in it', async () => {
  const page = studio.page;
  await stubDialog(studio.app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.locator(`tr[data-path="${RE100}"]`)).toBeVisible({ timeout: 30_000 });
  runner.ensure();
  const id = runner.submit(path.join('cases', 'cavity-re100.toml'), LONG);
  await page.getByRole('tab', { name: 'Runs' }).click();
  await expect.poll(() => page.locator(`.rv-case[data-run="${id}"]`).getAttribute('data-state'), { timeout: 60_000 }).toBe('running');
  await page.getByRole('row').filter({ has: page.locator(`[data-run="${id}"]`) }).click();

  const strip = page.locator('.rc-confirm');
  const stop = page.locator('.rc-run').getByRole('button', { name: 'Stop…' });
  await stop.focus();
  await page.keyboard.press('Enter');
  await expect(strip.locator('button[data-keep]')).toBeFocused();

  // from here every frame the page asks for waits
  await page.evaluate(() => {
    const w = window as unknown as { __held: FrameRequestCallback[]; __raf: typeof requestAnimationFrame };
    w.__held = [];
    w.__raf = window.requestAnimationFrame;
    window.requestAnimationFrame = (f) => -w.__held.push(f);
  });
  await page.keyboard.press('Escape');
  await expect(strip).toHaveCount(0);
  await expect(stop, 'given back at once, without a frame').toBeFocused();
  await page.keyboard.press('Enter');
  await expect(strip.locator('button[data-keep]')).toBeFocused();
  const ran = await page.evaluate(() => {
    const w = window as unknown as { __held: FrameRequestCallback[]; __raf: typeof requestAnimationFrame };
    window.requestAnimationFrame = w.__raf;
    for (const f of w.__held) f(performance.now());
    return w.__held.length;
  });
  expect(ran, 'frames were held').toBeGreaterThan(0);

  await expect(strip.locator('button[data-keep]'), 'the late frame leaves the focus in the strip').toBeFocused({ timeout: 1000 });
  await page.keyboard.press('Tab');
  await expect(strip.locator('button[data-confirm]')).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(strip).toHaveCount(0);
  await expect(stop).toBeFocused();
  expect(runner.status(id).state).toBe('running');
});
