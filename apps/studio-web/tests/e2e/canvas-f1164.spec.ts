// F-1164 (ADR 1289, K5): a press and the keyboard focus in a following panel of a live run belong to the view shown, across
// the swaps of the panel's two field views (ADR 1049). Set-up as canvas-f1150.spec.ts: the packaged Studio on a copy of the
// quick-start project, the test as the MCP client; a run of cases/cavity-re100.toml on 64 x 64 cells that writes a snapshot
// every 5 steps and does not end, shown in one field panel with no snapshot named.
//
// - P1: 200 presses, each held 40 ms: no swap during one, and swaps between them. Every second one is made at a moment
//   unrelated to the swaps, the others 0 to 7 ms after the view behind is drawn, when a swap is decided but not made. The
//   press is an event made in the page on the view's caption, which is no control, so that only the panel answers it; many,
//   because that time is short (1 to 6 ms in 130 ms).
// - P2: a real press of "Mesh grid", and a press of it by Space, each held until a swap is due: the view does not change
//   under it, the release is a click, and the views swap afterwards with the choice kept.
// - P3: the shown view's frame focused, then a swap, 20 times: the focus is in the frame of the view shown; then + moves
//   its camera. The frame is focused in one call in the page (Playwright's locator.focus finds it in one and focuses it in
//   another, and a swap between the two is not the Studio's).
//
// Needs rcfd-mcp with rcfd-runner and rcfd beside it; without it the test is skipped. No wait here is a limit.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { launchStudio, type Studio } from '../support/studio.js';
import { copyExample, findMcp, mcpPids, NO_MCP, scratch, stubDialog } from '../support/project.js';
import { killPid } from '../support/rcfd.js';
import { endProjectRunner } from '../support/runner.js';
import { Store } from '../../src/main/data/tsstore.js';

const mcp = findMcp();
test.skip(!mcp, NO_MCP);

const LIVE_SET = ['mesh.nx=64', 'mesh.ny=64', 'output.store_interval=5', 'solver.max_iterations=1000000', 'solver.tolerance_u=1e-14', 'solver.tolerance_p=1e-14'];

let dir = '';
let quick = '';
let studio: Studio;
let page: Page;
let client: McpClient | null = null;
let live = '';

/** A minimal MCP client over stdio (as in canvas-f1148.spec.ts): the part of Claude Code this test stands in for. */
class McpClient {
  private n = 0;
  private readonly waiting = new Map<number, (m: Record<string, unknown>) => void>();
  private constructor(readonly child: ChildProcessWithoutNullStreams) {
    readline.createInterface({ input: child.stdout }).on('line', (l) => {
      const m = JSON.parse(l) as Record<string, unknown>;
      const w = this.waiting.get(m['id'] as number);
      if (w) {
        this.waiting.delete(m['id'] as number);
        w(m);
      }
    });
  }
  static async start(exe: string, folder: string): Promise<McpClient> {
    const c = new McpClient(spawn(exe, ['--project', folder], { cwd: folder, windowsHide: true }));
    await c.request('initialize', { protocolVersion: '2025-03-26', capabilities: {}, clientInfo: { name: 'claude-code-stand-in', version: '0' } });
    c.child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' })}\n`);
    return c;
  }
  request(method: string, params: unknown): Promise<Record<string, unknown>> {
    const id = ++this.n;
    return new Promise((resolve, reject) => {
      const t = setTimeout(() => reject(new Error(`${method}: no answer in 90 s`)), 90_000);
      this.waiting.set(id, (m) => {
        clearTimeout(t);
        resolve(m);
      });
      this.child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id, method, params })}\n`);
    });
  }
  /** The tool's result; an error result fails the test with the engine's words. */
  async ok(name: string, args: Record<string, unknown>): Promise<Record<string, unknown>> {
    const m = await this.request('tools/call', { name, arguments: args });
    const r = m['result'] as { isError?: boolean; structuredContent?: Record<string, unknown> } | undefined;
    if (!r || r.isError) throw new Error(`${name}: ${JSON.stringify(m).slice(0, 800)}`);
    return r.structuredContent ?? {};
  }
  close(): void {
    this.child.stdin.end();
    if (this.child.pid) killPid(this.child.pid);
  }
}

/** The number of snapshots of a run's store as the Studio's reader reads it now (0 while it cannot be read). */
function storeCount(run: string): number {
  try {
    const s = new Store(path.join(quick, 'runs', run, 'fields'));
    const n = s.snapshots.length;
    s.close();
    return n;
  } catch {
    return 0;
  }
}

test.beforeAll(async () => {
  dir = await scratch('canvas-f1164');
  quick = await copyExample('quick-start', dir);
  studio = await launchStudio({ RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  page = studio.page;
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  await stubDialog(studio.app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 30_000 });
  client = await McpClient.start(mcp!, quick);
});

test.afterAll(async () => {
  try {
    if (live) await client?.ok('cancel_run', { run: live, reason: 'F-1164 e2e: over' }).catch(() => undefined);
    client?.close();
    await studio?.app.close();
    for (const p of mcpPids(quick)) killPid(p);
  } finally {
    // ADR 0828: the runner start_run started (detached, no idle exit), ended before the folder is removed
    await endProjectRunner(quick);
    await rm(dir, { recursive: true, force: true }).catch(() => undefined);
  }
});

const SHOWN = '[data-canvas-panel="0"] > section.fv';
/** Waits until the panel's first (shown) view is another element than `was`: one swap. */
const swapped = (was: unknown) => page.waitForFunction(({ sel, e }) => document.querySelector(sel) !== e, { sel: SHOWN, e: was }, { polling: 5, timeout: 60_000 });
const shownNow = () => page.locator(SHOWN).first().elementHandle();
const isShown = (e: unknown) => page.evaluate(({ sel, was }) => document.querySelector(sel) === was, { sel: SHOWN, was: e });
const grid = () => page.evaluate((sel) => document.querySelector(`${sel} .fv-tools button`)?.getAttribute('aria-pressed'), SHOWN);

/** Waits until a swap is due (the view behind drawn at a later snapshot) or made, and then for two more snapshots. */
async function due(held: unknown): Promise<void> {
  await page.waitForFunction(
    ({ sel, e }) => {
      const [a, b] = [...document.querySelectorAll(sel)].map((v) => v.querySelector('.fv-frame'));
      return document.querySelector(sel) !== e || (!!b?.hasAttribute('data-ready') && Number(b.getAttribute('data-snapshot')) > Number(a?.getAttribute('data-snapshot')));
    },
    { sel: SHOWN, e: held },
    { polling: 5, timeout: 60_000 },
  );
  const n = storeCount(live);
  while (storeCount(live) < n + 2) await new Promise((r) => setTimeout(r, 20));
}

test('P1 to P3: a press is not cut by a swap of the two views, and the focus goes with the view shown', async () => {
  test.setTimeout(240_000);
  const started = await client!.ok('start_run', { case: 'cases/cavity-re100.toml', max_steps: 1_000_000, set: LIVE_SET, reason: 'F-1164 e2e: a live run whose panel is pressed' });
  live = started['run'] as string;
  const t = Date.now();
  while (storeCount(live) === 0) {
    if (Date.now() - t > 120_000) throw new Error(`${live}: no snapshot in its store in 120 s`);
    await new Promise((r) => setTimeout(r, 50));
  }
  const r = await client!.ok('show_view', { view: { version: 1, title: 'Pressing a following panel', layout: { columns: 1 }, panels: [{ kind: 'field', run: live, field: 'p' }] }, reason: 'F-1164 e2e' });
  expect(r['studios']).toBe(1);
  // the panel drawn, holding its second view, and swapping (the run is live)
  await page.waitForFunction((sel) => document.querySelectorAll(sel).length === 2 && !!document.querySelector(`${sel} .fv-frame`)?.hasAttribute('data-ready'), SHOWN, { polling: 10, timeout: 60_000 });
  await swapped(await shownNow());

  // P1
  const p1 = await page.evaluate(async (sel) => {
    const wait = (ms: number) => new Promise((d) => setTimeout(d, ms));
    const front = () => document.querySelector(sel)!;
    let cut = 0;
    let swaps = 0;
    let last = front();
    /** Resolves as the view behind is marked drawn, which is what a swap waits for. */
    const dueNow = () =>
      new Promise<void>((d) => {
        const o = new MutationObserver((ms) => {
          if (!ms.some((m) => m.target !== front().querySelector('.fv-frame') && (m.target as Element).hasAttribute('data-ready'))) return;
          o.disconnect();
          d();
        });
        o.observe(front().parentElement!, { subtree: true, attributes: true, attributeFilter: ['data-ready'] });
      });
    for (let i = 0; i < 200; i++) {
      if (i % 2) await wait(20 + ((i * 37) % 160)); // spread over more than one period of the swaps
      else await dueNow().then(() => wait(((i / 2) % 8))); // 0 to 7 ms after the view behind is drawn: the swap is on its way
      const v = front();
      if (v !== last) swaps++;
      const at = v.querySelector('.fv-info')!;
      at.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, pointerId: 1, pointerType: 'mouse' }));
      await wait(40);
      if (front() !== v) cut++;
      at.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, pointerId: 1, pointerType: 'mouse' }));
      last = v;
    }
    return { cut, swaps };
  }, SHOWN);
  console.log(`P1: ${p1.cut} of 200 presses cut by a swap (limit 0); the view shown changed between ${p1.swaps} of them`);
  expect(p1.swaps).toBeGreaterThanOrEqual(20);
  expect(p1.cut).toBe(0);

  // P2, the pointer
  expect(await grid()).toBe('false');
  const box = (await page.locator(SHOWN).first().getByRole('button', { name: 'Mesh grid' }).boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  let held = await shownNow();
  await due(held);
  expect(await isShown(held), 'the view shown while the pointer is down').toBe(true);
  await page.mouse.up();
  await expect.poll(grid).toBe('true');
  await swapped(held);
  expect(await grid()).toBe('true');
  // P2, the keyboard
  await page.evaluate((sel) => document.querySelector<HTMLElement>(`${sel} .fv-tools button`)!.focus(), SHOWN);
  await page.keyboard.down('Space');
  held = await shownNow();
  await due(held);
  expect(await isShown(held), 'the view shown while Space is down').toBe(true);
  await page.keyboard.up('Space');
  await expect.poll(grid).toBe('false');
  await swapped(held);
  expect(await grid()).toBe('false');

  // P3
  const kept: boolean[] = [];
  for (let i = 0; i < 20; i++) {
    const was = await page.evaluateHandle((sel) => {
      const v = document.querySelector(sel)!;
      v.querySelector<HTMLElement>('.fv-frame')!.focus();
      return v;
    }, SHOWN);
    await swapped(was);
    kept.push(await page.evaluate((sel) => document.activeElement === document.querySelector(`${sel} .fv-frame`), SHOWN));
  }
  console.log(`P3: the focus in the frame of the view shown after ${kept.filter(Boolean).length} of 20 swaps (limit 20)`);
  expect(kept.filter(Boolean)).toHaveLength(20);
  await page.keyboard.press('+');
  await expect.poll(() => page.evaluate((sel) => document.querySelector<HTMLCanvasElement>(`${sel} .fv-frame canvas`)?.dataset['cameraMoved'] ?? null, SHOWN)).toBe('true');
});
