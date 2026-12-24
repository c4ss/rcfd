// F-1385 (ADR 1485): no window closes over unsaved work without a question, also when its page cannot ask it.
//
// Against the real engine, as close-guard.spec.ts. The system's dialog is the test's own (`boxes`): it records what the
// main process asks and answers when the test says so, or as Electron does when it is taken away. The Studio reaches
// the engine through a pipe of the test's own, which can hold everything back: an engine that does not answer.
//
// The last test opens the dialog of the system itself. It would stand on the screen, so it runs only with
// RCFD_TEST_SYSTEM_DIALOG=1 (hosted runs).
import { expect, test, type ElectronApplication, type Page } from '@playwright/test';
import { readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import net from 'node:net';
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
type MainGlobals = typeof globalThis & { __boxes: Box[]; __answer: ((label: string) => void) | null; __holdUntil: number; __systemBox: (...a: unknown[]) => Promise<unknown> };

let dir = '';
let quick = '';
let service: RunningRcfd;
let studio: Studio | null = null;

const wait = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
const file = () => readFileSync(path.join(quick, ...CASE.split('/')), 'utf8');

/** A pipe to the engine; `held` keeps back everything in both directions. */
const pipe = {
  port: 0,
  held: false,
  sockets: new Set<net.Socket>(),
  server: null as net.Server | null,
  async start(to: number): Promise<void> {
    this.server = net.createServer((a) => {
      const b = net.connect(to, '127.0.0.1');
      for (const [from, dest] of [
        [a, b],
        [b, a],
      ] as const) {
        this.sockets.add(from);
        if (this.held) from.pause();
        from.on('data', (d) => dest.write(d));
        from.on('end', () => dest.end());
        from.on('error', () => dest.destroy());
        from.on('close', () => this.sockets.delete(from));
      }
      if (this.held) for (const s of [a, b]) s.pause();
    });
    await new Promise<void>((r) => this.server!.listen(0, '127.0.0.1', r));
    this.port = (this.server.address() as net.AddressInfo).port;
  },
  hold(on: boolean): void {
    this.held = on;
    for (const s of this.sockets) on ? s.pause() : s.resume();
  },
  stop(): void {
    for (const s of this.sockets) s.destroy();
    this.server?.close();
  },
};

/** The test's own dialog in place of the system's. `__holdUntil` keeps the main process inside the call until then. */
async function ownBoxes(app: ElectronApplication): Promise<void> {
  await app.evaluate(({ dialog }) => {
    const g = globalThis as MainGlobals;
    g.__boxes = [];
    g.__answer = null;
    g.__holdUntil = 0;
    g.__systemBox = dialog.showMessageBox as unknown as MainGlobals['__systemBox'];
    type Options = { message: string; detail: string; buttons: string[]; signal: AbortSignal };
    (dialog as unknown as { showMessageBox: unknown }).showMessageBox = (_: unknown, o: Options) => {
      const box: Box = { at: Date.now(), message: o.message, detail: o.detail, buttons: o.buttons, closedAt: null, takenAway: false };
      g.__boxes.push(box);
      while (Date.now() < g.__holdUntil);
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
  studio = await launchStudio({ RCFD_STUDIO_SERVICE: `127.0.0.1:${pipe.port}`, RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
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

/** The page is busy until the clock says `until` (for ever with Infinity); it notes when it was free again. */
async function busy(page: Page, until: number): Promise<void> {
  await page.evaluate((t) => {
    setTimeout(() => {
      while (Date.now() < t);
      (window as unknown as { __freeAt: number }).__freeAt = Date.now();
    }, 50);
  }, until);
  await wait(250);
}
const stopped = (page: Page) => busy(page, Number.POSITIVE_INFINITY);
const freeAt = (page: Page) => page.evaluate(() => (window as unknown as { __freeAt: number }).__freeAt);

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

const pageAsks = (page: Page) => page.getByRole('alertdialog');

test.beforeAll(async () => {
  dir = await scratch('f1385-close');
  quick = await copyExample('quick-start', dir);
  service = await startRcfd(rcfd!);
  await pipe.start(service.port);
});

test.afterEach(async () => {
  pipe.hold(false);
  await studio?.app.close().catch(() => undefined);
  studio = null;
});

test.afterAll(async () => {
  pipe.stop();
  await service?.stop();
  if (service) killIfRcfd(service.pid);
  for (const p of mcpPids(quick)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

test('Q1: a page busy for 9 s: the system asks, then the page asks by itself, and Save and close writes the change', async () => {
  const page = await edited('0.031');
  await busy(page, Date.now() + 9000);
  const t0 = await closeWindow();
  const b = await box(1);
  console.log(`Q1: asked ${b.at - t0} ms after the close`);
  expect(b.at - t0).toBeGreaterThanOrEqual(2950);
  expect(b.at - t0).toBeLessThanOrEqual(6000);
  expect(b.detail).toContain(LISTED);
  expect(b.buttons).toEqual(['Wait', 'Save and close', 'Close and lose them']);
  await expect(pageAsks(page)).toBeVisible({ timeout: 15_000 });
  const [after] = await boxes();
  const free = await freeAt(page);
  expect(b.at, 'forced: the page was still busy').toBeLessThan(free);
  expect(after!.takenAway).toBe(true);
  expect(after!.closedAt! - free).toBeLessThanOrEqual(1000);
  expect(await boxes()).toHaveLength(1);
  const end = ended(30_000);
  await pageAsks(page).getByRole('button', { name: 'Save and close' }).click();
  expect(await end).not.toBe(null);
  expect(file()).toMatch(/nu = 0\.031/);
});

for (const [choice, saved] of [
  ['Save and close', true],
  ['Close and lose them', false],
] as const) {
  test(`Q2: a page that never answers again: ${choice}`, async () => {
    const page = await edited(saved ? '0.032' : '0.033');
    const before = file();
    await stopped(page);
    await closeWindow();
    const b = await box(1);
    expect(b.detail).toContain(LISTED);
    expect(await windows()).toBe(1);
    const end = ended(30_000);
    await choose(choice);
    const ms = await end;
    console.log(`Q2: ended ${ms} ms after ${choice}`);
    expect(ms).not.toBe(null);
    expect(ms!).toBeLessThanOrEqual(10_000);
    if (saved) expect(file()).toMatch(/nu = 0\.032/);
    else expect(file()).toBe(before);
  });
}

test('Q2: a page that never answers again: Wait keeps the window, and the next close asks again within 1 s', async () => {
  const page = await edited('0.034');
  const before = file();
  await stopped(page);
  await closeWindow();
  await box(1);
  await choose('Wait');
  await wait(5000);
  expect(await windows()).toBe(1);
  expect(await boxes()).toHaveLength(1);
  const t = await closeWindow();
  const b = await box(2);
  expect(b.at - t).toBeLessThanOrEqual(1000);
  expect(b.detail).toContain(LISTED);
  expect(file()).toBe(before);
});

test('Q3: the page answers while the dialog is being opened, 10 times: one question is left, the page’s', async () => {
  const page = await edited('0.035');
  const before = file();
  for (let i = 0; i < 10; i++) {
    const n = (await boxes()).length;
    const t0 = Date.now();
    // the page is free 4.2 s from now; the main process is inside the call that opens the dialog from 3.3 s to 5 s
    await studio!.app.evaluate((_, t) => void ((globalThis as MainGlobals).__holdUntil = t), t0 + 5000);
    await busy(page, t0 + 4200);
    await closeWindow();
    await expect(pageAsks(page)).toBeVisible({ timeout: 15_000 });
    const all = await boxes();
    const free = await freeAt(page);
    expect(all, `round ${i}: asked once`).toHaveLength(n + 1);
    expect(all[n]!.at, `round ${i}: forced: opened before the page was free`).toBeLessThan(free);
    expect(free, `round ${i}: forced: free inside the call`).toBeLessThan(t0 + 5000);
    await expect.poll(async () => (await boxes())[n]!.takenAway, { timeout: 1000 }).toBe(true);
    expect(await windows()).toBe(1);
    await pageAsks(page).getByRole('button', { name: 'Keep editing' }).click();
    await expect(pageAsks(page)).toHaveCount(0);
  }
  expect(file()).toBe(before);
});

test('Q4: a page that asks and stops then: a further close asks by the system', async () => {
  const page = await edited('0.036');
  await closeWindow();
  await expect(pageAsks(page)).toBeVisible();
  await stopped(page);
  expect(await boxes()).toHaveLength(0);
  const t = await closeWindow();
  const b = await box(1);
  console.log(`Q4: asked ${b.at - t} ms after the second close`);
  expect(b.at - t).toBeLessThanOrEqual(5000);
  expect(b.detail).toContain(LISTED);
  const end = ended(30_000);
  await choose('Save and close');
  expect(await end).not.toBe(null);
  expect(file()).toMatch(/nu = 0\.036/);
});

test('Q5: a page that has crashed: the system asks, and Load the window again brings the change back', async () => {
  await edited('0.037');
  const before = file();
  await studio!.app.evaluate(async ({ BrowserWindow }) => {
    const c = BrowserWindow.getAllWindows()[0]!.webContents;
    const gone = new Promise((r) => c.once('render-process-gone', r));
    process.kill(c.getOSProcessId(), 'SIGKILL');
    await gone;
  });
  const t = await closeWindow();
  const b = await box(1);
  expect(b.at - t).toBeLessThanOrEqual(3000);
  expect(b.message).toContain('has failed');
  expect(b.detail).toContain(LISTED);
  await choose('Load the window again');
  // Playwright's page ended with the crash: the main process looks into the new one
  const listed = () =>
    studio!.app.evaluate(({ BrowserWindow }) =>
      BrowserWindow.getAllWindows()[0]!.webContents.executeJavaScript(`document.querySelector('[aria-label="Settings a save writes"]')?.textContent ?? ''`),
    );
  await expect.poll(listed, { timeout: 30_000 }).toContain('physics.nu');
  expect(await windows()).toBe(1);
  expect(file()).toBe(before);
});

test('Q5: a crash the main process may not have been told of: the system asks all the same, and the window can be closed', async () => {
  await edited('0.044');
  const before = file();
  // on hosted Ubuntu the event of this crash had not come after 2 min
  await studio!.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.webContents.forcefullyCrashRenderer());
  const t = await closeWindow();
  const b = await box(1);
  console.log(`Q5: asked ${b.at - t} ms after the close: ${b.message}`);
  expect(b.at - t).toBeLessThanOrEqual(6000);
  expect(b.detail).toContain(LISTED);
  const end = ended(30_000);
  await choose('Close and lose them');
  const ms = await end;
  expect(ms).not.toBe(null);
  expect(ms!).toBeLessThanOrEqual(10_000);
  expect(file()).toBe(before);
});

test('Q6a: neither the page nor the engine answers: the system asks and says that the changes could not be read', async () => {
  const page = await edited('0.038');
  await stopped(page);
  pipe.hold(true);
  const t = await closeWindow();
  const b = await box(1);
  console.log(`Q6a: asked ${b.at - t} ms after the close`);
  expect(b.at - t).toBeLessThanOrEqual(6000);
  expect(b.detail).toContain(`${CASE}: changes could not be read`);
  expect(b.buttons).toEqual(['Wait', 'Close and lose them']);
  expect(await windows()).toBe(1);
});

test('Q6b: the page is alive and the engine does not answer: the page’s panel says so, for the window and for Close project', async () => {
  const page = await edited('0.039');
  await page.evaluate(() => (location.hash = ''));
  const button = page.getByRole('button', { name: 'Close project' });
  await expect(button).toBeVisible();
  pipe.hold(true);
  for (const how of ['window', 'project'] as const) {
    const t = Date.now();
    if (how === 'window') await closeWindow();
    else await button.click();
    await expect(pageAsks(page)).toBeVisible({ timeout: 10_000 });
    console.log(`Q6b: ${how}: asked after ${Date.now() - t} ms`);
    expect(Date.now() - t).toBeLessThanOrEqual(7000);
    await expect(pageAsks(page)).toContainText(`${CASE}: changes could not be read`);
    expect(await windows()).toBe(1);
    await pageAsks(page).getByRole('button', { name: 'Keep editing' }).click();
    await expect(pageAsks(page)).toHaveCount(0);
  }
  await expect(button).toBeVisible();
  expect(await boxes()).toHaveLength(0);
});

test('Q6c: a page that says it cannot tell: the system asks, and Keep editing keeps the window', async () => {
  const page = await edited('0.041');
  await page.evaluate(() => window.studio.app.onCloseRequest((n) => void window.studio.app.closeAnswer(n, 'asking').then(() => window.studio.app.closeAnswer(n, 'unknown'))));
  const t = await closeWindow();
  const b = await box(1);
  expect(b.at - t).toBeLessThanOrEqual(3000);
  expect(b.detail).toContain(LISTED);
  await choose('Keep editing');
  await wait(4000);
  expect(await windows()).toBe(1);
});

test('Q7: a save that fails from the dialog closes nothing and is asked again with the reason', async () => {
  const page = await edited('0.042');
  await stopped(page);
  await closeWindow();
  await box(1);
  // the file changes outside the Studio while the question is open
  const original = file();
  const other = `${original}\n# changed outside\n`;
  writeFileSync(path.join(quick, ...CASE.split('/')), other);
  try {
    await choose('Save and close');
    const b = await box(2);
    expect(b.detail).toMatch(/^Nothing was closed\. Not saved: cases\/cavity-re100\.toml changed outside the Studio\./);
    expect(await windows()).toBe(1);
    expect(file()).toBe(other);
  } finally {
    writeFileSync(path.join(quick, ...CASE.split('/')), original);
  }
});

test('Q8: no case open and a page that never answers again: no question, and the application ends', async () => {
  const page = await open();
  await stopped(page);
  const asked: string[] = [];
  studio!.app.on('console', (m) => asked.push(m.text()));
  await studio!.app.evaluate(({ dialog }) => {
    (dialog as unknown as { showMessageBox: unknown }).showMessageBox = async () => {
      console.log('ASKED');
      return { response: 0, checkboxChecked: false };
    };
  });
  const end = ended(30_000);
  await closeWindow();
  const ms = await end;
  console.log(`Q8: ended after ${ms} ms`);
  expect(ms).not.toBe(null);
  expect(ms!).toBeLessThanOrEqual(10_000);
  expect(asked).not.toContain('ASKED');
});

test('Q9: the dialog of the system itself opens on the window and is taken away when the page asks, 5 times', async () => {
  test.skip(process.env['RCFD_TEST_SYSTEM_DIALOG'] !== '1', 'ADR 1485: it opens a dialog on the screen; run with RCFD_TEST_SYSTEM_DIALOG=1');
  const page = await edited('0.043');
  // the system's own, behind a function that notes its calls (the Studio opens none in test mode otherwise)
  await studio!.app.evaluate(({ dialog }) => {
    const g = globalThis as MainGlobals;
    g.__boxes = [];
    const real = g.__systemBox;
    (dialog as unknown as { showMessageBox: unknown }).showMessageBox = async (win: unknown, o: { message: string; detail: string; buttons: string[]; signal: AbortSignal }) => {
      const b: Box = { at: Date.now(), message: o.message, detail: o.detail, buttons: o.buttons, closedAt: null, takenAway: false };
      g.__boxes.push(b);
      const r = await real(win, o);
      b.closedAt = Date.now();
      b.takenAway = o.signal.aborted;
      return r;
    };
  });
  for (let i = 0; i < 5; i++) {
    await busy(page, Date.now() + 6000);
    await closeWindow();
    await expect(pageAsks(page)).toBeVisible({ timeout: 15_000 });
    const free = await freeAt(page);
    await expect.poll(async () => (await boxes())[i]?.closedAt ?? null, { timeout: 5000 }).not.toBe(null);
    const b = (await boxes())[i]!;
    console.log(`Q9: round ${i}: open for ${free - b.at} ms, gone ${b.closedAt! - free} ms after the page was free`);
    expect(b.takenAway).toBe(true);
    expect(free - b.at, 'forced: it was open').toBeGreaterThan(1000);
    expect(b.closedAt! - free).toBeLessThanOrEqual(2000);
    // the window can be used: a real click on the page's own question
    expect(await studio!.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.isEnabled())).toBe(true);
    await pageAsks(page).getByRole('button', { name: 'Keep editing' }).click();
    await expect(pageAsks(page)).toHaveCount(0);
  }
});
