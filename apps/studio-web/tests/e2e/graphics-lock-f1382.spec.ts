// F-1382 (ADR 1475): the page does not stop for ever in Chromium's graphics lock, and a page that has stopped does not
// hold the application.
//
// R5d forces the stop itself: a device goes while the graphics process is held and its last submit is unanswered,
// garbage is collected, and messages go on. Chromium then deletes the queue inside its own lock when the answer comes,
// and the page's main thread waits for itself (ADR 1475, amendment 4). It is done by each of the ways in which Chromium
// gets such a submit, with the source of the Studio's own `keepQueue` run in the page.
//
// R5e watches the devices of the Studio's own views, the field and the plots of a run workspace, when they are left.
//
// R8 holds the page by an endless loop, which stands for any page that never answers again.
//
// Needs `f447_bench` (tests/support/f447.ts) and rcfd-mcp (tests/support/project.ts) for R5e, and a WebGPU adapter.
import { expect, test, type ElectronApplication, type Page } from '@playwright/test';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { findBench, generate, NO_BENCH, startBenchServer } from '../support/f447.js';
import { armGpuHold, gpuHold } from '../support/gpu-hold.js';
import { benchProject, benchRunId } from '../support/longtasks.js';
import { findMcp, mcpPids, NO_MCP, stubDialog } from '../support/project.js';
import { killPid } from '../support/rcfd.js';
import { launchStudio, type Studio } from '../support/studio.js';

const ROUNDS = 3;
const HOLD_MS = 1500;
/** The hold has ended within this time. */
const ANSWER_MS = 20_000;
/** R8: from asking the application to end until its process is gone. */
const END_MS = 10_000;

const answers = (page: Page, ms: number): Promise<boolean> =>
  Promise.race([page.evaluate(() => true).catch(() => false), new Promise<boolean>((done) => setTimeout(() => done(false), ms))]);

/**
 * Resolves with the time until the process of the application is gone; ends it and gives null after `ms`. Playwright
 * learns of the end a little later: a test that is over before that fails in Playwright's own trace, which still asks
 * the application's window (CI run 51570549130).
 */
function ended(app: ElectronApplication, ms: number): Promise<number | null> {
  const p = app.process();
  const t0 = Date.now();
  const closed = new Promise<void>((known) => app.once('close', () => known()));
  if (p.exitCode !== null) return Promise.resolve(0);
  return new Promise((done) => {
    const late = setTimeout(() => {
      p.kill('SIGKILL');
      done(null);
    }, ms);
    p.once('exit', () => {
      clearTimeout(late);
      const took = Date.now() - t0;
      void Promise.race([closed, new Promise((next) => setTimeout(next, 5000))]).then(() => done(took));
    });
  });
}

/**
 * A Studio whose window has a WebGPU adapter. A machine without a graphics card gives one only with these switches of
 * Chromium, and then it is its software adapter (hosted Windows; hosted Linux has them from ci.yml). With none even so
 * the test fails: it is not skipped.
 */
async function launchWithAdapter(env: Record<string, string>): Promise<Studio> {
  const studio = await launchStudio(env);
  const adapter = await studio.page.evaluate(async () => (await (navigator as unknown as { gpu?: { requestAdapter(): Promise<unknown> } }).gpu?.requestAdapter()) != null);
  if (adapter) return studio;
  console.log('no WebGPU adapter: started again with Chromium’s software adapter');
  await studio.app.close();
  return launchStudio(env, ['--enable-unsafe-webgpu', '--ignore-gpu-blocklist']);
}

interface Device {
  readonly queue: { submit(c: unknown[]): void; onSubmittedWorkDone(): Promise<void>; copyExternalImageToTexture(from: unknown, to: unknown, size: number[]): void };
  createCommandEncoder(): { beginRenderPass(d: unknown): { end(): void }; finish(): unknown };
  createTexture(d: unknown): unknown;
  destroy(): void;
}
interface Gpu {
  requestAdapter(): Promise<{ requestDevice(): Promise<Device> }>;
  getPreferredCanvasFormat(): string;
}
type HoldWindow = Window & { __gpuHold: { start(): void; heldMs: number | null }; __keepQueue(renderer: unknown): void; __queues: FinalizationRegistry<number> };

/** Waits until the held answers have come; false when the page has stopped. */
const goesOn = (page: Page): Promise<boolean> =>
  Promise.race([
    page.waitForFunction(() => (window as unknown as HoldWindow).__gpuHold.heldMs !== null, undefined, { timeout: ANSWER_MS }).then(
      () => true,
      () => false,
    ),
    new Promise<boolean>((done) => setTimeout(() => done(false), ANSWER_MS)),
  ]);

const collect = async (page: Page): Promise<void> => {
  const cdp = await page.context().newCDPSession(page);
  for (let k = 0; k < 3; k++) await cdp.send('HeapProfiler.collectGarbage');
  await cdp.detach();
};

/** Collects garbage while the graphics process is held, with messages to it going on; whether the page then goes on. */
async function collectedUnderHold(page: Page): Promise<boolean> {
  await collect(page);
  expect((await gpuHold(page)).heldMs, 'forced: the graphics process is still held after the collection').toBeNull();
  const sent = page.evaluate(async () => {
    const hold = (window as unknown as HoldWindow).__gpuHold;
    // for a while longer than the hold: the view's own answer comes after the one that ends it
    for (let end = Infinity; performance.now() < end; ) {
      if (hold.heldMs !== null && end === Infinity) end = performance.now() + 500;
      void (navigator as unknown as { gpu: Gpu }).gpu.requestAdapter();
      await new Promise((next) => setTimeout(next, 1));
    }
    return true;
  });
  return Promise.race([sent.catch(() => false), new Promise<boolean>((done) => setTimeout(() => done(false), ANSWER_MS))]);
}

test('R5d: a view that goes before its last submit is answered does not stop the page', async () => {
  test.setTimeout(400_000);
  const { app, page } = await launchWithAdapter({});
  try {
    await armGpuHold(page, 'no-such-element', HOLD_MS);
    // the module as the Studio has it, without its types
    const source = stripTypeScriptTypes(readFileSync(path.join(import.meta.dirname, '../../src/renderer/ui/keepQueue.ts'), 'utf8')).replace('export function', 'function');
    await page.evaluate(`(() => { ${source}\nwindow.__keepQueue = keepQueue; window.__queues = new FinalizationRegistry(() => undefined); })()`);
    for (const way of ['a submit of the page', 'an uploaded image', 'a picture not presented'] as const)
      for (let i = 0; i < ROUNDS; i++) {
        await page.evaluate(async (w) => {
          const gpu = (navigator as unknown as { gpu: Gpu }).gpu;
          const win = window as unknown as HoldWindow;
          const device = await (await gpu.requestAdapter()).requestDevice();
          const canvas = document.createElement('canvas');
          canvas.width = canvas.height = 64;
          const context = canvas.getContext('webgpu') as unknown as { configure(d: unknown): void; getCurrentTexture(): { createView(): unknown } };
          // a configured canvas holds the device, which would hide the first two ways
          if (w === 'a picture not presented') context.configure({ device, format: gpu.getPreferredCanvasFormat(), alphaMode: 'opaque' });
          win.__keepQueue({ backend: { isWebGPUBackend: true, device }, domElement: canvas });
          win.__queues.register(device.queue, 0); // without it the browser may take the collected queue apart too late to stop
          win.__gpuHold.heldMs = null;
          if (w === 'a submit of the page') {
            win.__gpuHold.start();
            device.queue.submit([]);
          } else if (w === 'an uploaded image') {
            // submits only where the image cannot be shared with the graphics card, as without a card
            const image = new OffscreenCanvas(16, 16);
            image.getContext('2d', { willReadFrequently: true })!.fillRect(0, 0, 8, 8); // kept off the card
            const texture = device.createTexture({ size: [16, 16], format: 'rgba8unorm', usage: 0x10 | 0x2 });
            win.__gpuHold.start();
            device.queue.copyExternalImageToTexture({ source: image }, { texture }, [16, 16]);
          } else {
            const encoder = device.createCommandEncoder();
            encoder.beginRenderPass({ colorAttachments: [{ view: context.getCurrentTexture().createView(), loadOp: 'clear', storeOp: 'store' }] }).end();
            device.queue.submit([encoder.finish()]);
            await device.queue.onSubmittedWorkDone(); // the page's own submit is answered
            win.__gpuHold.start();
          }
          device.destroy(); // as three's dispose() does; the canvas stays configured
        }, way);
        const on = await collectedUnderHold(page);
        console.log(`R5d: ${way}, round ${i + 1} of ${ROUNDS}: the page ${on ? 'goes on' : 'has stopped'}`);
        expect(on, `${way}: the page goes on when the held answers have come`).toBe(true);
      }
  } finally {
    const gone = ended(app, END_MS);
    void app.close().catch(() => undefined);
    await gone;
  }
});

/** What the page did with one device, in order. */
interface Seen {
  /** The canvases configured with it and not unconfigured since. */
  configured: number;
  canvases: number;
  readonly events: ('submit' | 'destroy' | 'unconfigure' | 'ask' | 'answer' | 'collected')[];
}
type SeenWindow = Window & { __devices: Seen[] };

/** Records every device made in the page from now on. */
const recordDevices = (page: Page): Promise<void> =>
  page.evaluate(() => {
    type Any = Record<string, (...a: unknown[]) => unknown>;
    const proto = (name: string) => (window as unknown as Record<string, { prototype: Any }>)[name]!.prototype;
    const devices: Seen[] = ((window as unknown as SeenWindow).__devices = []);
    const of = new WeakMap<object, Seen>();
    const collected = new FinalizationRegistry<Seen>((s) => void s.events.push('collected'));
    /** Replaces a method by one that calls `then` with the object, the arguments and the result. */
    const after = (name: string, method: string, then: (self: object, args: unknown[], result: unknown) => unknown) => {
      const p = proto(name);
      const old = p[method]!;
      p[method] = function (this: object, ...args: unknown[]) {
        const result = old.apply(this, args);
        return then(this, args, result) ?? result;
      };
    };
    after('GPUAdapter', 'requestDevice', (_s, _a, r) =>
      (r as Promise<Device>).then((device) => {
        const seen: Seen = { configured: 0, canvases: 0, events: [] };
        devices.push(seen);
        of.set(device, seen);
        of.set(device.queue, seen);
        collected.register(device.queue, seen);
        return device;
      }),
    );
    const contexts = new WeakMap<object, Seen>();
    after('GPUCanvasContext', 'configure', (s, a) => {
      const seen = of.get((a[0] as { device: object }).device);
      if (seen && contexts.get(s) !== seen) {
        contexts.set(s, seen);
        seen.configured++;
        seen.canvases++;
      }
    });
    after('GPUCanvasContext', 'unconfigure', (s) => {
      const seen = contexts.get(s);
      contexts.delete(s);
      if (seen) seen.configured--;
      seen?.events.push('unconfigure');
    });
    after('GPUDevice', 'destroy', (s) => void of.get(s)?.events.push('destroy'));
    after('GPUQueue', 'submit', (s) => void of.get(s)?.events.push('submit'));
    after('GPUQueue', 'onSubmittedWorkDone', (s, _a, r) => {
      const events = of.get(s)?.events;
      events?.push('ask');
      void (r as Promise<void>).then(() => events?.push('answer'));
    });
  });

test('R5e: every view of the Studio keeps its queue until nothing can be submitted any more and all is answered', async () => {
  const bench = findBench();
  const mcp = findMcp();
  test.skip(bench === null, NO_BENCH);
  test.skip(mcp === null, NO_MCP);
  test.setTimeout(400_000);
  const root = mkdtempSync(path.join(os.tmpdir(), 'rcfd-f1382-e2e-'));
  await generate(bench!, root, ['tiny'], 240_000);
  benchProject(root, ['tiny']);
  const server = await startBenchServer(bench!, root);
  const { app, page } = await launchWithAdapter({
    RCFD_STUDIO_MCP: mcp!,
    RCFD_STUDIO_SERVICE: `127.0.0.1:${server.rpc}`,
    RCFD_STUDIO_DATA_ROOTS: root,
    RCFD_STUDIO_RECENT: path.join(root, 'recent.json'),
    RCFD_STUDIO_STATE_DIR: path.join(root, 'state'),
  });
  const devices = () => page.evaluate(() => (window as unknown as SeenWindow).__devices);
  try {
    await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
    await armGpuHold(page, 'no-such-element', HOLD_MS);
    await recordDevices(page);
    await stubDialog(app, path.join(root, 'project'));
    await page.getByRole('button', { name: 'Open project folder…' }).click();
    await page.getByRole('tab', { name: 'Workspace' }).click({ timeout: 30_000 });
    await expect(page.locator('.ws')).toHaveAttribute('data-run', benchRunId('tiny'), { timeout: 30_000 });
    await expect(page.locator('.fv-frame[data-ready]').first()).toBeVisible({ timeout: 60_000 });
    await expect(page.locator('canvas[data-segments]:not([data-segments="0"])').first()).toBeVisible({ timeout: 60_000 });
    const views = await page.locator('canvas[data-engine*="webgpu"]').count();
    const plots = await page.locator('canvas[data-segments][data-engine*="webgpu"]').count();
    console.log(`R5e: ${views} views on WebGPU, ${plots} of them plots`);
    expect(plots, 'a plot is drawn by WebGPU').toBeGreaterThan(0);
    expect(views, 'a field view is drawn by WebGPU').toBeGreaterThan(plots);
    // the workspace is left while the graphics process is held
    await page.evaluate(() => {
      (window as unknown as HoldWindow).__gpuHold.start();
      location.hash = '#/dev/primitives';
    });
    await expect(page.locator('.ws')).toHaveCount(0);
    await expect.poll(async () => (await devices()).every((d) => d.events.includes('destroy')), { timeout: ANSWER_MS }).toBe(true);
    expect(await goesOn(page)).toBe(true);
    await expect
      .poll(
        async () => {
          await collect(page);
          return (await devices()).filter((d) => d.events.includes('collected')).length;
        },
        // the field view's device outlives it, with and without the repair (ADR 1475, amendment 5)
        { timeout: ANSWER_MS, message: 'the queues of the plots are let go in the end' },
      )
      .toBeGreaterThanOrEqual(plots);
    const all = await devices();
    expect(all.length).toBeGreaterThanOrEqual(views);
    for (const [i, d] of all.entries()) {
      const order = d.events.slice(d.events.lastIndexOf('destroy'));
      console.log(`R5e: device ${i + 1}: ${d.events.filter((e) => e === 'submit').length} submits, ${d.canvases} canvases, then ${order.join(', ')}`);
      expect(d.configured, 'no canvas is left configured').toBe(0);
      const last = Math.max(d.events.lastIndexOf('submit'), d.events.lastIndexOf('unconfigure'), d.events.lastIndexOf('destroy'));
      const ask = d.events.indexOf('ask', last);
      expect(ask, 'a question after the last submit and the canvas').toBeGreaterThan(last);
      expect(d.events.filter((e) => e === 'answer')).toHaveLength(d.events.filter((e) => e === 'ask').length);
      if (d.events.includes('collected')) expect(d.events.at(-1), 'collected after the last answer').toBe('collected');
    }
  } finally {
    const gone = ended(app, END_MS);
    void app.close().catch(() => undefined);
    await gone;
    await server.stop().catch(() => undefined);
    for (const p of mcpPids(path.join(root, 'project'))) killPid(p);
    rmSync(root, { recursive: true, force: true, maxRetries: 5 });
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
