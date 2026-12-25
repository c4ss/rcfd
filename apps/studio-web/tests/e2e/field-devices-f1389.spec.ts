// F-1389 (ADR 1495): the devices of the views do not add up when a workspace is left and opened again. After ten changes
// between the workspace and another page, garbage collected: at most one device of a field view is left (the render loop
// of @react-three/fiber keeps the root it drew last until another draws), and none of a plot; the page's heap does not
// grow with the changes. A device counts as gone when its queue has been collected.
// Needs `f447_bench` (tests/support/f447.ts), rcfd-mcp (tests/support/project.ts) and a WebGPU adapter.
import { expect, test, type CDPSession, type Page } from '@playwright/test';
import { mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { findBench, generate, NO_BENCH, startBenchServer } from '../support/f447.js';
import { benchProject, benchRunId } from '../support/longtasks.js';
import { findMcp, mcpPids, NO_MCP, stubDialog } from '../support/project.js';
import { killPid } from '../support/rcfd.js';
import { launchStudio, type Studio } from '../support/studio.js';

const CHANGES = 10;
/** The heap may grow by this much for each change after the second, MB. */
const HEAP_MB = 1;

/** A window with a WebGPU adapter; on a machine without a graphics card Chromium's software adapter. Not skipped without one. */
async function launchWithAdapter(env: Record<string, string>): Promise<Studio> {
  const studio = await launchStudio(env);
  if (await studio.page.evaluate(async () => (await (navigator as unknown as { gpu?: { requestAdapter(): Promise<unknown> } }).gpu?.requestAdapter()) != null)) return studio;
  await studio.app.close();
  return launchStudio(env, ['--enable-unsafe-webgpu', '--ignore-gpu-blocklist']);
}

type W = Window & { __made: { kind: string; gone: boolean }[] };

const record = (page: Page) =>
  page.evaluate(() => {
    const made: { kind: string; gone: boolean }[] = ((window as unknown as W).__made = []);
    const of = new WeakMap<object, { kind: string; gone: boolean }>();
    const reg = new FinalizationRegistry<{ kind: string; gone: boolean }>((e) => void (e.gone = true));
    type Any = Record<string, (...a: unknown[]) => unknown>;
    const w = window as unknown as Record<string, { prototype: Any }>;
    const request = w['GPUAdapter']!.prototype['requestDevice']!;
    w['GPUAdapter']!.prototype['requestDevice'] = async function (this: object, ...a: unknown[]) {
      const d = (await request.apply(this, a)) as { queue: object };
      const e = { kind: '?', gone: false };
      made.push(e);
      of.set(d, e);
      reg.register(d.queue, e);
      return d;
    };
    const configure = w['GPUCanvasContext']!.prototype['configure']!;
    w['GPUCanvasContext']!.prototype['configure'] = function (this: { canvas: HTMLCanvasElement }, ...a: unknown[]) {
      const e = of.get((a[0] as { device: object }).device);
      if (e) e.kind = this.canvas.hasAttribute('data-segments') || this.canvas.closest('.plot-frame') ? 'plot' : 'field';
      return configure.apply(this, a);
    } as never;
  });

interface Left {
  readonly field: number;
  readonly plot: number;
  readonly other: number;
  /** Devices of field views made so far. */
  readonly made: number;
  readonly heapMB: number;
}
async function left(page: Page, cdp: CDPSession): Promise<Left> {
  for (let i = 0; i < 6; i++) {
    await cdp.send('HeapProfiler.collectGarbage');
    await page.waitForTimeout(300);
  }
  const made = await page.evaluate(() => (window as unknown as W).__made);
  const { usedSize } = await cdp.send('Runtime.getHeapUsage');
  const n = (k: string) => made.filter((m) => !m.gone && m.kind === k).length;
  return { field: n('field'), plot: n('plot'), other: n('?'), made: made.filter((m) => m.kind === 'field').length, heapMB: usedSize / 1e6 };
}

test('ten changes between the workspace and another page leave at most one device of a field view', async () => {
  const bench = findBench();
  const mcp = findMcp();
  test.skip(bench === null, NO_BENCH);
  test.skip(mcp === null, NO_MCP);
  test.setTimeout(400_000);
  const root = mkdtempSync(path.join(os.tmpdir(), 'rcfd-f1389-e2e-'));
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
  try {
    await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
    await record(page);
    const cdp = await page.context().newCDPSession(page);
    await cdp.send('HeapProfiler.enable');
    await stubDialog(app, path.join(root, 'project'));
    await page.getByRole('button', { name: 'Open project folder…' }).click();
    await page.getByRole('tab', { name: 'Workspace' }).click({ timeout: 30_000 });
    let back = '';
    const seen: Left[] = [];
    for (let i = 1; i <= CHANGES; i++) {
      if (i > 1) {
        await page.evaluate((h) => void (location.hash = h), back);
        const tab = page.getByRole('tab', { name: 'Workspace' });
        await expect(tab.or(page.locator('.ws')).first()).toBeVisible({ timeout: 30_000 });
        if ((await page.locator('.ws').count()) === 0) await tab.click();
      }
      await expect(page.locator('.ws')).toHaveAttribute('data-run', benchRunId('tiny'), { timeout: 30_000 });
      await expect(page.locator('.fv-frame[data-ready]').first()).toBeVisible({ timeout: 60_000 });
      await expect(page.locator('canvas[data-segments]:not([data-segments="0"])').first()).toBeVisible({ timeout: 60_000 });
      back = await page.evaluate(() => location.hash);
      await page.evaluate(() => void (location.hash = '#/dev/primitives'));
      await expect(page.locator('.ws')).toHaveCount(0);
      const l = await left(page, cdp);
      seen.push(l);
      console.log(`F-1389 change ${i}: ${JSON.stringify(l)}`);
    }
    const end = seen.at(-1)!;
    expect(end.made, 'each change made a field view with a device of its own').toBeGreaterThanOrEqual(CHANGES);
    for (const [i, l] of seen.entries()) {
      expect(l.field, `field views left after change ${i + 1}`).toBeLessThanOrEqual(1);
      expect(l.plot + l.other, `plots left after change ${i + 1}`).toBe(0);
    }
    expect((end.heapMB - seen[1]!.heapMB) / (CHANGES - 2), 'MB of heap for each change').toBeLessThanOrEqual(HEAP_MB);
  } finally {
    await app.close().catch(() => undefined);
    await server.stop().catch(() => undefined);
    for (const p of mcpPids(path.join(root, 'project'))) killPid(p);
    rmSync(root, { recursive: true, force: true, maxRetries: 5 });
  }
});
