// F-1402 (ADR 1514): a window whose page has crashed says so, also while Linux writes the core dump of its renderer.
//
// Against the real engine and a real crash (forcefullyCrashRenderer). On hosted Ubuntu the renderer is not gone for more
// than 40 s then, and Electron says nothing. The system's dialog is the test's own, as in close-question-f1385.spec.ts.
// The tests that need a core dump run on Linux; elsewhere, and on a Linux that hands no dump to a program, they are
// skipped, but never on a Linux CI machine.
import { expect, test, type ElectronApplication, type Page } from '@playwright/test';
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

const LINUX = process.platform === 'linux';
const DUMPS = LINUX && (!!process.env.CI || readFileSync('/proc/sys/kernel/core_pattern', 'utf8').startsWith('|'));
const NO_DUMP = 'ADR 1514: this system writes no core dump that holds a crashed process';
const CASE = 'cases/cavity-re100.toml';
const LISTED = `${CASE}: 1 change (physics.nu)`;

interface Box {
  readonly at: number;
  readonly message: string;
  readonly detail: string;
  readonly buttons: readonly string[];
  /** The time it was answered or taken away; null while it is open. */
  closedAt: number | null;
  takenAway: boolean;
}
type MainGlobals = typeof globalThis & { __boxes: Box[]; __answer: ((label: string) => void) | null };

let dir = '';
let quick = '';
let service: RunningRcfd;
let studio: Studio | null = null;

const wait = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
const file = () => readFileSync(path.join(quick, ...CASE.split('/')), 'utf8');

/** The test's own dialog in place of the system's. */
async function ownBoxes(app: ElectronApplication): Promise<void> {
  await app.evaluate(({ dialog }) => {
    const g = globalThis as MainGlobals;
    g.__boxes = [];
    g.__answer = null;
    type Options = { message: string; detail: string; buttons: string[]; signal: AbortSignal };
    (dialog as unknown as { showMessageBox: unknown }).showMessageBox = (_: unknown, o: Options) => {
      const box: Box = { at: Date.now(), message: o.message, detail: o.detail, buttons: o.buttons, closedAt: null, takenAway: false };
      g.__boxes.push(box);
      return new Promise((done) => {
        const close = (response: number, takenAway: boolean) => {
          if (box.closedAt !== null) return;
          box.closedAt = Date.now();
          box.takenAway = takenAway;
          done({ response, checkboxChecked: false });
        };
        o.signal.addEventListener('abort', () => close(0, true));
        if (o.signal.aborted) close(0, true);
        g.__answer = (label) => close(o.buttons.indexOf(label), false);
      });
    };
  });
}

const boxes = () => studio!.app.evaluate(() => (globalThis as MainGlobals).__boxes);
const choose = (label: string) => studio!.app.evaluate((_, l) => (globalThis as MainGlobals).__answer!(l), label);
const windows = () => studio!.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows().length);
/** Closes the window as its close button does; the main process's time of it. */
const closeWindow = () =>
  studio!.app.evaluate(({ BrowserWindow }) => {
    const t = Date.now();
    BrowserWindow.getAllWindows()[0]!.close();
    return t;
  });
/** Waits for the `n`th question and returns it. */
async function box(n: number, timeout = 10_000): Promise<Box> {
  await expect.poll(async () => (await boxes()).length, { timeout, intervals: [50] }).toBeGreaterThanOrEqual(n);
  return (await boxes())[n - 1]!;
}

async function open(): Promise<Page> {
  studio = await launchStudio({ RCFD_STUDIO_SERVICE: `127.0.0.1:${service.port}`, RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  const { app, page } = studio;
  await ownBoxes(app);
  await stubDialog(app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('button', { name: `Edit ${CASE}`, exact: true })).toBeVisible({ timeout: 30_000 });
  return page;
}

/** A Studio with the case in the editor and `nu` changed, not saved. */
async function edited(nu: string): Promise<Page> {
  const page = await open();
  await page.getByRole('button', { name: `Edit ${CASE}`, exact: true }).click();
  await expect(page.getByRole('heading', { level: 2, name: CASE, exact: true })).toBeVisible({ timeout: 30_000 });
  await page.getByRole('textbox', { name: 'Find a setting' }).fill('physics.nu');
  const field = page.locator('.st-key[data-path="physics.nu"]').getByRole('textbox');
  await field.fill(nu);
  await field.press('Enter');
  await expect(page.getByRole('list', { name: 'Settings a save writes' })).toContainText('physics.nu');
  return page;
}

/** Resolves with the time from now to the end of the application; null (and it is ended) after `ms`. */
function ended(ms: number): Promise<number | null> {
  const p = studio!.app.process();
  const t0 = Date.now();
  const closed = new Promise<void>((known) => studio!.app.once('close', () => known()));
  return new Promise((done) => {
    const late = setTimeout(() => {
      p.kill('SIGKILL');
      done(null);
    }, ms);
    p.once('exit', () => {
      clearTimeout(late);
      const took = Date.now() - t0;
      // Playwright learns of the end a little later; a test over before that fails in its trace
      void Promise.race([closed, wait(5000)]).then(() => done(took));
    });
  });
}

/** Crashes the page's renderer; its process number and the main process's time of it. */
const crash = () =>
  studio!.app.evaluate(({ BrowserWindow }) => {
    const c = BrowserWindow.getAllWindows()[0]!.webContents;
    const pid = c.getOSProcessId();
    const t = Date.now();
    c.forcefullyCrashRenderer();
    return { pid, t };
  });
const pidOf = () => studio!.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.webContents.getOSProcessId());
const dumping = (pid: number): boolean => {
  try {
    return /^CoreDumping:\s*1$/m.test(readFileSync(`/proc/${pid}/status`, 'utf8'));
  } catch {
    return false;
  }
};
/** Playwright's page ended with the crash: the main process looks into the new one, or '' while there is none. */
const listed = () =>
  studio!.app
    .evaluate(({ BrowserWindow }) =>
    BrowserWindow.getAllWindows()[0]!.webContents.executeJavaScript(`document.querySelector('[aria-label="Settings a save writes"]')?.textContent ?? ''`),
  )
    .catch(() => '');

test.beforeAll(async () => {
  dir = await scratch('f1402-crash');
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

test('D1, D2: a crash whose core dump is being written is said within 3 s; Load the window again brings the change back', async () => {
  test.skip(!DUMPS, NO_DUMP);
  await edited('0.051');
  const before = file();
  const { pid, t } = await crash();
  const b = await box(1, 20_000);
  console.log(`D1: said ${b.at - t} ms after the crash; still dumping: ${dumping(pid)}`);
  expect(b.at - t).toBeLessThanOrEqual(3000);
  expect(b.message).toBe('The window of rcfd Studio has failed.');
  expect(b.detail).toContain(LISTED);
  expect(b.detail).toContain('still writing a report');
  expect(b.buttons).toEqual(['Load the window again (ends the report)', 'Wait for the report', 'Save and close', 'Close and lose them']);
  const t1 = Date.now();
  await choose('Load the window again (ends the report)');
  await expect.poll(listed, { timeout: 30_000, intervals: [100] }).toContain('physics.nu');
  console.log(`D2: back ${Date.now() - t1} ms after the choice`);
  expect(Date.now() - t1).toBeLessThanOrEqual(10_000);
  expect(await windows()).toBe(1);
  expect(await boxes()).toHaveLength(1);
  expect(file()).toBe(before);
});

test('D3, D4b: Wait for the report ends nothing; a close then asks at once, and Save and close writes the change', async () => {
  test.skip(!DUMPS, NO_DUMP);
  await edited('0.052');
  const { pid } = await crash();
  await box(1, 20_000);
  await choose('Wait for the report');
  await wait(10_000);
  expect(dumping(pid), 'the report is still being written').toBe(true);
  expect(await boxes()).toHaveLength(1);
  const t = await closeWindow();
  const b = await box(2);
  console.log(`D4b: asked ${b.at - t} ms after the close`);
  expect(b.at - t).toBeLessThanOrEqual(2000);
  expect(b.message).toContain('Close rcfd Studio with a case open?');
  const end = ended(30_000);
  await choose('Save and close');
  const ms = await end;
  console.log(`D4b: ended ${ms} ms after the choice`);
  expect(ms).not.toBe(null);
  expect(ms!).toBeLessThanOrEqual(10_000);
  expect(file()).toMatch(/nu = 0\.052/);
});

test('D4a: a close while the notice is open asks no second time', async () => {
  test.skip(!DUMPS, NO_DUMP);
  await edited('0.053');
  await crash();
  await box(1, 20_000);
  await closeWindow();
  await wait(4000);
  expect(await boxes()).toHaveLength(1);
  expect((await boxes())[0]!.closedAt).toBe(null);
  expect(await windows()).toBe(1);
});

test('D5: a page that is only busy, for 30 s, is not taken for a crashed one and not ended', async () => {
  const page = await edited('0.054');
  const pid = await pidOf();
  await page.evaluate(() => {
    const until = Date.now() + 30_000;
    setTimeout(() => {
      while (Date.now() < until);
    }, 50);
  });
  await wait(29_000);
  expect(await boxes()).toHaveLength(0);
  await expect(page.getByRole('list', { name: 'Settings a save writes' })).toContainText('physics.nu', { timeout: 20_000 });
  expect(await pidOf()).toBe(pid);
  expect(await boxes()).toHaveLength(0);
});

test('D5: a page held as a debugger holds it, for 10 s, is not taken for a crashed one and not ended', async () => {
  test.skip(!LINUX, 'ADR 1514: a process is held by SIGSTOP, which this system has not');
  const page = await edited('0.055');
  const pid = await pidOf();
  process.kill(pid, 'SIGSTOP');
  try {
    await wait(10_000);
    expect(await boxes()).toHaveLength(0);
  } finally {
    process.kill(pid, 'SIGCONT');
  }
  await expect(page.getByRole('list', { name: 'Settings a save writes' })).toContainText('physics.nu', { timeout: 20_000 });
  expect(await pidOf()).toBe(pid);
  expect(await boxes()).toHaveLength(0);
});

test('D6: a page that is gone at once is said within 2 s; Not now leaves it, and Load the window again brings it back', async () => {
  await edited('0.056');
  const t = await studio!.app.evaluate(({ BrowserWindow }) => {
    const at = Date.now();
    process.kill(BrowserWindow.getAllWindows()[0]!.webContents.getOSProcessId(), 'SIGKILL');
    return at;
  });
  const b = await box(1);
  console.log(`D6: said ${b.at - t} ms after the end`);
  expect(b.at - t).toBeLessThanOrEqual(2000);
  expect(b.detail).toContain(LISTED);
  expect(b.detail).not.toContain('report');
  await choose('Not now');
  await wait(2000);
  expect(await boxes()).toHaveLength(1);
  expect(await windows()).toBe(1);
  await closeWindow();
  await box(2);
  const t1 = Date.now();
  await choose('Load the window again');
  await expect.poll(listed, { timeout: 30_000, intervals: [100] }).toContain('physics.nu');
  expect(Date.now() - t1).toBeLessThanOrEqual(10_000);
});
