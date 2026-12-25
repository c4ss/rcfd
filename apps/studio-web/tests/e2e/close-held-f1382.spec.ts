// F-1382 (ADR 1475, amendment 3): the window of a page that does not go is destroyed only when nothing can be lost by it.
//
// R9a: a page that is only slow, with a change not saved: its window is not destroyed while it is busy.
// R9b: a question left open is not cut short, and Save and close then saves.
// R9c: a page that stalls right after it has agreed: the window goes, and what was saved is on the disk.
//
// Against the real engine, as close-guard.spec.ts.
import { expect, test, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import { copyExample, findMcp, mcpPids, NO_MCP, scratch, stubDialog } from '../support/project.js';
import { findRcfd, killIfRcfd, killPid, NO_RCFD, startRcfd, type RunningRcfd } from '../support/rcfd.js';
import { launchStudio, type Studio } from '../support/studio.js';

const rcfd = findRcfd();
const mcp = findMcp();
test.skip(rcfd === null, NO_RCFD);
test.skip(mcp === null, NO_MCP);
test.describe.configure({ mode: 'serial', timeout: 120_000 });

const CASE = 'cases/cavity-re100.toml';

let dir = '';
let quick = '';
let service: RunningRcfd;
let studio: Studio | null = null;

const file = () => readFileSync(path.join(quick, ...CASE.split('/')), 'utf8');

/** A Studio with the project open, the case in the editor and `nu` changed, not saved. */
async function edited(nu: string): Promise<Page> {
  studio = await launchStudio({ RCFD_STUDIO_SERVICE: `127.0.0.1:${service.port}`, RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  const { app, page } = studio;
  await stubDialog(app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await page.getByRole('button', { name: `Edit ${CASE}`, exact: true }).click({ timeout: 30_000 });
  await expect(page.getByRole('heading', { level: 2, name: CASE, exact: true })).toBeVisible({ timeout: 30_000 });
  await page.getByRole('textbox', { name: 'Find a setting' }).fill('physics.nu');
  const field = page.locator('.st-key[data-path="physics.nu"]').getByRole('textbox');
  await field.fill(nu);
  await field.press('Enter');
  await expect(page.getByRole('list', { name: 'Settings a save writes' })).toContainText('physics.nu');
  return page;
}

const closeWindow = () => studio!.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.close());
const windows = () => studio!.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows().length);

test.beforeAll(async () => {
  dir = await scratch('f1382-close');
  quick = await copyExample('quick-start', dir);
  service = await startRcfd(rcfd!);
});

test.afterEach(async () => {
  await studio?.app.close().catch(() => undefined);
  studio = null;
});

test.afterAll(async () => {
  await service?.stop();
  if (service) killIfRcfd(service.pid);
  for (const p of mcpPids(quick)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

test('R9a: a page that is busy for 9 s with a change not saved keeps its window for that time', async () => {
  const page = await edited('0.021');
  const before = file();
  const t0 = Date.now();
  await page.evaluate(() => {
    setTimeout(() => {
      const end = performance.now() + 9000;
      while (performance.now() < end);
    }, 100);
  });
  await page.waitForTimeout(300);
  await closeWindow();
  // well after the 3 s for the answer and the 3 s for the close, and before the page is free again
  await new Promise((next) => setTimeout(next, 8000 - (Date.now() - t0)));
  const n = await windows();
  expect(Date.now() - t0, 'forced: the page is still busy').toBeLessThan(9000);
  expect(n, 'the window is still there').toBe(1);
  expect(file()).toBe(before);
});

test('R9b: a question left open for 8 s is still there, and Save and close then writes the change', async () => {
  const page = await edited('0.022');
  await closeWindow();
  const ask = page.getByRole('alertdialog');
  await expect(ask).toBeVisible();
  await page.waitForTimeout(8000);
  expect(await windows()).toBe(1);
  await expect(ask).toBeVisible();
  const closed = studio!.app.waitForEvent('close', { timeout: 30_000 });
  await ask.getByRole('button', { name: 'Save and close' }).click();
  await closed;
  expect(file()).toMatch(/nu = 0\.022/);
});

test('R9c: a page that stalls right after it has agreed goes, and the change it saved is on the disk', async () => {
  const page = await edited('0.023');
  await closeWindow();
  const ask = page.getByRole('alertdialog');
  await expect(ask).toBeVisible();
  // the page is busy for 20 s from the task after the question has gone, which is when it has answered, or from the
  // moment its window is asked to close, if that comes first
  await page.evaluate(() => {
    const busy = () => {
      const end = performance.now() + 20_000;
      while (performance.now() < end);
    };
    window.addEventListener('beforeunload', busy);
    new MutationObserver((_, o) => {
      if (document.querySelector('[role="alertdialog"]')) return;
      o.disconnect();
      setTimeout(busy, 0);
    }).observe(document.body, { childList: true, subtree: true });
  });
  const p = studio!.app.process();
  const ended = new Promise<number>((done) => p.once('exit', () => done(Date.now())));
  // Playwright learns of the end a little later; the test must not be over before that (graphics-lock-f1382.spec.ts)
  const closed = studio!.app.waitForEvent('close');
  const t0 = Date.now();
  await ask.getByRole('button', { name: 'Save and close' }).click({ noWaitAfter: true });
  const ms = (await ended) - t0;
  await closed;
  console.log(`R9c: ended ${ms} ms after Save and close`);
  expect(ms, 'forced: the page did not go by itself').toBeGreaterThanOrEqual(3000);
  expect(ms).toBeLessThanOrEqual(10_000);
  expect(file()).toMatch(/nu = 0\.023/);
});
