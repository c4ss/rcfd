// ADR 1603 (F-1239): a press on Save takes the focus from a value that is typed and not yet committed, which commits it,
// so the list of what a save writes grows while the button is held. The button must stay under the pointer: it stood
// below the list, moved away from under the press, and the save was never started, without a word. The packaged Studio
// against the real engine, on a copy of the quick-start project.
//
// Needs rcfd and rcfd-mcp (tests/support/rcfd.ts, tests/support/project.ts); without them the test is skipped.
import { expect, test } from '@playwright/test';
import { readFile, rm } from 'node:fs/promises';
import path from 'node:path';
import { copyExample, findMcp, NO_MCP, scratch, stubDialog } from '../support/project.js';
import { findRcfd, killIfRcfd, NO_RCFD, startRcfd, type RunningRcfd } from '../support/rcfd.js';
import { launchStudio, type Studio } from '../support/studio.js';

const rcfd = findRcfd();
const mcp = findMcp();
test.skip(rcfd === null, NO_RCFD);
test.skip(mcp === null, NO_MCP);

const CASE = 'cases/cavity-re100.toml';
let dir = '';
let quick = '';
let service: RunningRcfd | undefined;
let studio: Studio | undefined;

test.beforeAll(async () => {
  dir = await scratch('adr1603');
  quick = await copyExample('quick-start', dir);
  service = await startRcfd(rcfd!);
  studio = await launchStudio({ RCFD_STUDIO_SERVICE: `127.0.0.1:${service.port}`, RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  await stubDialog(studio.app, quick);
});

test.afterAll(async () => {
  await studio?.app.close();
  await service?.stop();
  if (service) killIfRcfd(service.pid);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

test('C4', async () => {
  test.setTimeout(400_000);
  const { page } = studio!;
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await page.getByRole('button', { name: `Edit ${CASE}`, exact: true }).click({ timeout: 20_000 });
  await expect(page.getByRole('heading', { level: 2, name: CASE, exact: true })).toBeVisible({ timeout: 30_000 });
  const field = async (key: string) => {
    await page.getByRole('textbox', { name: 'Find a setting' }).fill(key);
    return page.locator(`.st-key[data-path="${key}"]`).getByRole('textbox');
  };
  const items = page.getByRole('list', { name: 'Settings a save writes' }).getByRole('listitem');
  const saved = async (v: string, ms: number) => {
    const end = Date.now() + ms;
    while (Date.now() < end) {
      if ((await readFile(path.join(quick, CASE), 'utf8')).includes(`max_iterations = ${v}`)) return true;
      await new Promise((r) => setTimeout(r, 50));
    }
    return false;
  };
  let ok = 0;
  let said = 0;
  for (let k = 0; k < 20; k++) {
    const nu = await field('physics.nu');
    await nu.fill(`0.0${k + 11}`);
    await nu.press('Enter');
    await expect(items).toHaveCount(1);
    const v = String(3000 + k);
    await (await field('solver.max_iterations')).fill(v);
    const b = (await page.getByRole('button', { name: 'Save', exact: true }).boundingBox())!;
    await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2);
    await page.mouse.down();
    await page.waitForTimeout(100);
    await page.mouse.up();
    if (await saved(v, 3000)) ok++;
    else {
      if ((await page.locator('.ce-notice--failed').count()) > 0) said++;
      await page.keyboard.press('Control+S');
      expect(await saved(v, 10_000)).toBe(true);
    }
    await expect(items).toHaveCount(0);
  }
  console.log(`C4 saved ${ok} of 20; lost with a notice ${said}`);
});
