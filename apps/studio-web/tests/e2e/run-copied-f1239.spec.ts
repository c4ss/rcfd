// F-1239 (ADR 1551): a run folder copied into the open project by hand, whose run.json is still empty when the Studio reads
// it. The home says so; when the file is whole, the run is in the table and the issue is gone, with no "Read again".
// Packaged Studio, real engine.
import { expect, test } from '@playwright/test';
import { cp, readFile, rm, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { copyExample, findMcp, NO_MCP, projectState, scratch, stubDialog } from '../support/project.js';
import { launchStudio, type Studio } from '../support/studio.js';

const mcp = findMcp();
test.skip(!mcp, NO_MCP);

const ID = 'r-20261225T120000-f123';
const LIMIT_MS = 2000;
let dir = '';
let quick = '';
let studio: Studio | null = null;

test.beforeAll(async () => {
  dir = await scratch('run-copied-f1239');
  quick = await copyExample('quick-start', dir);
});

test.afterAll(async () => {
  await studio?.app.close();
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

test('C3: a run read while it was being copied is in the table within 2 s of its last write', async () => {
  studio = await launchStudio({ RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  const { app, page } = studio;
  await stubDialog(app, quick);
  await page.getByRole('button', { name: /^Open project( folder)?…$/ }).first().click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 30_000 });
  const first = (await projectState(page)).project!.runs.items[0]!.id;
  const from = path.join(quick, 'runs', first);
  const to = path.join(quick, 'runs', ID);
  const whole = JSON.stringify({ ...(JSON.parse(await readFile(path.join(from, 'run.json'), 'utf8')) as object), id: ID }, null, 2) + '\n';
  const unread = async () => (await projectState(page)).project!.skippedRuns.map((s) => s.path);

  // the folder with an empty run.json: the feed tells of it once, by its events
  await cp(from, to, { recursive: true, filter: (p) => path.basename(p) !== 'run.json' });
  await writeFile(path.join(to, 'run.json'), '');
  await expect.poll(unread, { timeout: 10_000 }).toEqual([`runs/${ID}`]);
  await page.waitForTimeout(3000);
  await expect(page.locator(`tr[data-run="${ID}"]`)).toHaveCount(0);

  const t0 = Date.now();
  await writeFile(path.join(to, 'run.json'), whole);
  await expect(page.locator(`tr[data-run="${ID}"]`)).toBeVisible({ timeout: LIMIT_MS });
  const ms = Date.now() - t0;
  console.log(`C3: the run is in the table ${ms} ms after the write (limit ${LIMIT_MS} ms)`);
  expect(ms).toBeLessThanOrEqual(LIMIT_MS);
  expect(await unread()).toEqual([]);
});
