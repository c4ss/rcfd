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

test('a press on Save that itself commits a typed value saves both changes', async () => {
  const { page } = studio!;
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await page.getByRole('button', { name: `Edit ${CASE}`, exact: true }).click({ timeout: 20_000 });
  await expect(page.getByRole('heading', { level: 2, name: CASE, exact: true })).toBeVisible({ timeout: 30_000 });
  const list = page.getByRole('list', { name: 'Settings a save writes' });
  const field = async (key: string) => {
    await page.getByRole('textbox', { name: 'Find a setting' }).fill(key);
    return page.locator(`.st-key[data-path="${key}"]`).getByRole('textbox');
  };
  // one change pending, so Save can be pressed
  const nu = await field('physics.nu');
  await nu.fill('0.02');
  await nu.press('Enter');
  await expect(list.getByRole('listitem')).toHaveText(['physics.nu']);
  // the second value is typed and not committed
  await (await field('solver.max_iterations')).fill('1234');
  await expect(list.getByRole('listitem')).toHaveText(['physics.nu']);

  const save = page.getByRole('button', { name: 'Save', exact: true });
  await expect(save).toBeEnabled();
  const before = (await save.boundingBox())!;
  await page.mouse.move(before.x + before.width / 2, before.y + before.height / 2);
  await page.mouse.down();
  // the press took the focus from the field, which committed its value: the list grows while the button is held
  await expect(list).toContainText('solver.max_iterations');
  const held = await save.boundingBox();
  await page.mouse.up();

  await expect(page.getByText(`Saved 2 settings to ${CASE}`)).toBeVisible({ timeout: 20_000 });
  expect(held).toEqual(before);
  const text = await readFile(path.join(quick, CASE), 'utf8');
  expect(text).toMatch(/max_iterations = 1234/);
  expect(text).toMatch(/nu = 0\.02/);
});
