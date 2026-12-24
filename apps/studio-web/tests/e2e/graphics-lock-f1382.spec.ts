// F-1382 (ADR 1475): the page does not stop for ever in Chromium's graphics lock, and a page that has stopped does not
// hold the application.
//
// R5c: a field view asks whether its picture is done while the graphics process is held; the view is thrown away and
// garbage is collected before the answer. If the view's queue is collected then, Chromium may delete it inside its own
// lock when the answer comes, and the page's main thread waits for itself (ADR 1475, D3). The stop itself needs more
// than a test can arrange without freezing the machine's screen (amendment 2), so the lost queues are counted.
//
// R8 holds the page by an endless loop, which stands for any page that never answers again.
//
// Needs `f447_bench` (tests/support/f447.ts) for R5c, and a WebGPU adapter.
import { expect, test, type ElectronApplication, type Page } from '@playwright/test';
import { mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { findBench, generate, NO_BENCH, storeDir } from '../support/f447.js';
import { armGpuHold, gpuHold } from '../support/gpu-hold.js';
import { launchStudio } from '../support/studio.js';

const ROUNDS = 5;
const HOLD_MS = 1500;
/** The hold has ended within this time. */
const ANSWER_MS = 20_000;
/** R8: from asking the application to end until its process is gone. */
const END_MS = 10_000;

const answers = (page: Page, ms: number): Promise<boolean> =>
  Promise.race([page.evaluate(() => true).catch(() => false), new Promise<boolean>((done) => setTimeout(() => done(false), ms))]);

/** Resolves with the time until the process of the application is gone; ends it and gives null after `ms`. */
function ended(app: ElectronApplication, ms: number): Promise<number | null> {
  const p = app.process();
  const t0 = Date.now();
  if (p.exitCode !== null) return Promise.resolve(0);
  return new Promise((done) => {
    const late = setTimeout(() => {
      p.kill('SIGKILL');
      done(null);
    }, ms);
    p.once('exit', () => {
      clearTimeout(late);
      done(Date.now() - t0);
    });
  });
}

test('R5c: a field view thrown away before its picture is done keeps its queue until the answer has come', async () => {
  const bench = findBench();
  test.skip(bench === null, NO_BENCH);
  test.setTimeout(400_000);
  const root = mkdtempSync(path.join(os.tmpdir(), 'rcfd-f1382-e2e-'));
  await generate(bench!, root, ['tiny'], 240_000);
  const { app, page } = await launchStudio({ RCFD_STUDIO_DATA_ROOTS: root });
  let lost = 0;
  try {
    const store = storeDir(root, 'tiny', 'raw');
    const open = (snapshot: number) =>
      page.evaluate(([p, s]) => (location.hash = `#/dev/field?route=local&path=${encodeURIComponent(p!)}&field=p&snapshot=${s}`), [store, String(snapshot)] as const);
    const drawn = () => page.waitForFunction(() => document.querySelector('.fv-frame[data-ready]') !== null, undefined, { timeout: 60_000 });
    await armGpuHold(page, 'no-such-element', HOLD_MS);
    // counts the questions the page asks, to know that one is open when the view goes
    await page.evaluate(() => {
      const w = window as unknown as { __asked: number; __answered: number; __open: Set<number>; __lost: number; GPUQueue: { prototype: { onSubmittedWorkDone(): Promise<void> } } };
      w.__asked = w.__answered = w.__lost = 0;
      w.__open = new Set();
      // queues collected while their answer was still to come
      const registry = new FinalizationRegistry<number>((n) => void (w.__open.has(n) && w.__lost++));
      const p = w.GPUQueue.prototype;
      const ask = p.onSubmittedWorkDone;
      p.onSubmittedWorkDone = function () {
        const n = ++w.__asked;
        w.__open.add(n);
        registry.register(this, n);
        const a = ask.call(this);
        const done = () => {
          w.__answered++;
          w.__open.delete(n);
        };
        void a.then(done, done);
        return a;
      };
    });
    const cdp = await page.context().newCDPSession(page);
    for (let i = 0; i < ROUNDS; i++) {
      await open(i);
      await drawn();
      // the hold, then another snapshot: its picture is asked for while the graphics process is held
      const before = await page.evaluate(() => {
        const w = window as unknown as { __asked: number; __gpuHold: { start(): void; heldMs: number | null } };
        w.__gpuHold.heldMs = null;
        w.__gpuHold.start();
        return w.__asked;
      });
      await open(i + 10);
      await page.waitForFunction((n) => (window as unknown as { __asked: number }).__asked > n, before + 1, { timeout: 10_000, polling: 20 });
      await page.evaluate(() => (location.hash = '#/dev/field'));
      await expect(page.locator('.fd-empty')).toBeVisible();
      for (let k = 0; k < 4; k++) {
        await cdp.send('HeapProfiler.collectGarbage');
        await page.waitForTimeout(50);
      }
      const s = await page.evaluate(() => {
        const w = window as unknown as { __asked: number; __answered: number; __lost: number };
        return { open: w.__asked - w.__answered, lost: w.__lost };
      });
      expect((await gpuHold(page)).heldMs, 'forced: the graphics process is still held when the view has gone').toBeNull();
      expect(s.open, 'forced: the answer to the picture is still to come').toBeGreaterThan(1);
      // the held answers come, and the page goes on
      await page.waitForFunction(() => (window as unknown as { __gpuHold: { heldMs: number | null } }).__gpuHold.heldMs !== null, undefined, { timeout: ANSWER_MS });
      lost = s.lost;
      console.log(`R5c: round ${i + 1} of ${ROUNDS}: ${s.open} questions open when the view had gone; queues lost so far with their answer to come: ${lost}`);
    }
    expect(lost, 'queues collected while their answer was still to come').toBe(0);
  } finally {
    await app.close();
    rmSync(root, { recursive: true, force: true });
  }
});

for (const how of ['window', 'quit'] as const) {
  test(`R8: a page that never answers again does not hold the application (${how === 'window' ? 'its window is closed' : 'it is quit'})`, async () => {
    const { app, page } = await launchStudio({});
    void page.evaluate(() => {
      setTimeout(() => {
        for (;;);
      }, 0);
    });
    await new Promise((next) => setTimeout(next, 300));
    expect(await answers(page, 1500), 'forced: the page has stopped').toBe(false);
    const gone = ended(app, 3 * END_MS);
    void app
      .evaluate(({ app: a, BrowserWindow }, h) => {
        setTimeout(() => (h === 'window' ? BrowserWindow.getAllWindows()[0]!.close() : a.quit()), 0);
      }, how)
      .catch(() => undefined);
    const ms = await gone;
    console.log(`R8: ${how}: ended after ${ms} ms`);
    expect(ms, 'the application ended by itself').not.toBeNull();
    expect(ms!).toBeLessThanOrEqual(END_MS);
  });
}
