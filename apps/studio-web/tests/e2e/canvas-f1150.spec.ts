// F-1150 (ADR 1052): the two field views of a following panel (ADR 1049) share one camera, on Claude's canvas, driven
// from the rcfd-mcp binary. The packaged Studio has a copy of the quick-start project open (its reading server is the
// project's canvas); the test is the MCP client Claude Code would be: it spawns `rcfd-mcp --project <folder>`, starts a
// run L of cases/cavity-re100.toml on 64 x 64 cells that writes a snapshot every 5 steps for 4000 steps, and once the
// test sees L's first snapshot in the store it shows a view of five panels: 0 the slice of p at y = 0.5 m of L with no
// snapshot, 1 the field p of L with no snapshot, 2 the slice of the fixed example run with no snapshot, 3 its field p
// with no snapshot, 4 the field p of L at snapshot 0. Once panels 0 and 1 show a picture and hold their second view,
// the test moves panel 0's camera with the pointer (the wheel zooms, the middle button pans: the cavity is 2D, so its
// view pans and zooms only, ADR 0801 Addendum 22) and panel 1's from the keyboard (+ zooms, the arrows pan). The panels
// are read every 50 ms, all five in one read of the page, the camera from the shown view's canvas (data-camera-*).
//
// - S1 (set-up): each move is made while L runs and while its panel holds two field views, and it moves the camera
//   (moved, and not the camera read before it); otherwise the run does not decide E1 and E2.
// - E1: in every sample after its move in which the panel is drawn, panels 0 and 1 show the camera read just after the
//   move (eye, forward, up, pivot, zoom, moved), whichever view is shown.
// - E2: each of panels 0 and 1 shows at least 5 snapshots after the one shown at its move before the client reads L's
//   end (each a swap of its two views); at the end, at L's last snapshot, it shows that camera.
// - E3: panels 2 and 3 (a finished run, no snapshot) and 4 (a snapshot named) are not moved by the moves of panels 0 and
//   1: in every drawn sample their camera is not moved, each holds one field view, at its snapshot.
//
// The runner start_run starts is ended in afterAll (ADR 0828). Needs rcfd-mcp, with rcfd-runner and rcfd beside it
// (tests/support/project.ts); without rcfd-mcp the tests are skipped. No wait here is a limit: each waits for a state.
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
test.describe.configure({ mode: 'serial' });

/** ADR 1052 E2: swaps of each moved panel's two views seen after its move, at least. */
const SWAPS = 5;
const RE100 = 'cases/cavity-re100.toml';
const FIXED = 'r-20261028T152641-f8c2';
/** The live run L of the registration: 4096 cells, a snapshot every 5 steps, 4000 steps, not cut short by convergence. */
const LIVE_SET = ['mesh.nx=64', 'mesh.ny=64', 'output.store_interval=5', 'solver.max_iterations=4000', 'solver.tolerance_u=1e-12', 'solver.tolerance_p=1e-12'];
const LIVE_STEPS = 4000;
/** The picture of panels 0 and 2: the slice of p at y = 0.5 m (ADR 1043 amendment 2). */
const SLICE = { field: 'p', picture: 'slice', axis: 'y', at: 0.5 };

let dir = '';
let quick = '';
let studio: Studio;
let page: Page;
let client: McpClient | null = null;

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

/**
 * One panel in a sample: its shown (first) field view's frame and that view's camera as its canvas writes it (eye,
 * forward, up, pivot and zoom in one text), whether that camera is moved, and the number of field views.
 */
type Shown = { ready: boolean; snapshot: string | null; slice: string | null; camera: string | null; moved: string | null; views: number; direct: number };

/** The five panels now, in one read of the page (run in the page). */
function panelsNow(): Shown[] {
  const out: Shown[] = [];
  for (let i = 0; i < 5; i++) {
    const p = document.querySelector(`[data-canvas-panel="${i}"]`);
    const f = p?.querySelector('.fv-frame');
    const c = f?.querySelector('canvas');
    const d = c?.dataset;
    out.push({
      ready: !!f?.hasAttribute('data-ready'),
      snapshot: f?.getAttribute('data-snapshot') ?? null,
      slice: f?.getAttribute('data-slice') ?? null,
      camera: d && d['cameraEye'] !== undefined ? [d['camera'], d['cameraEye'], d['cameraForward'], d['cameraUp'], d['cameraPivot'], d['cameraZoom']].join(' | ') : null,
      moved: d?.['cameraMoved'] ?? null,
      views: p ? p.querySelectorAll('section.fv').length : 0,
      direct: p ? p.querySelectorAll(':scope > section.fv').length : 0,
    });
  }
  return out;
}

/** A panel's shown view is drawn: its field, and for panels 0 and 2 the engine's slice of its snapshot. */
const drawn = (i: number, x: Shown) => x.ready && x.snapshot !== null && x.camera !== null && (i === 0 || i === 2 ? x.slice !== null : true);

test.beforeAll(async () => {
  dir = await scratch('canvas-f1150');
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
    client?.close();
    await studio?.app.close();
    for (const p of mcpPids(quick)) killPid(p);
  } finally {
    // ADR 0828: the runner start_run started (detached, no idle exit), ended before the folder is removed
    await endProjectRunner(quick);
    await rm(dir, { recursive: true, force: true }).catch(() => undefined);
  }
});

/** A move of one panel's camera: when it was read, the camera before and after it, and what the panel showed then. */
type Move = { at: number; before: Shown; after: Shown; storeAt: number; live: boolean };

test('S1, E1 to E3: a camera moved in a following panel of a live run is kept across every swap of its two views', async () => {
  test.setTimeout(300_000);
  const fixedN = storeCount(FIXED);
  const started = await client!.ok('start_run', { case: RE100, max_steps: LIVE_STEPS, set: LIVE_SET, reason: 'F-1150 e2e: a live run whose panels are moved' });
  const live = started['run'] as string;
  let ended = false;
  const samples: { at: number; f: Shown[] }[] = [];
  let sampling = true;
  let panelLoop: Promise<void> = Promise.resolve();
  const moves: Move[] = [];
  let tEnd = 0;
  let state = '';
  let n = 0;
  try {
    // L's first snapshot in the store: the engine refuses a picture panel of a run whose store holds none
    const t = Date.now();
    while (storeCount(live) === 0) {
      if (Date.now() - t > 120_000) throw new Error(`${live}: no snapshot in its store in 120 s`);
      await new Promise((r) => setTimeout(r, 50));
    }
    const view = {
      version: 1,
      title: 'Moving a following panel',
      layout: { columns: 3 },
      panels: [
        { kind: 'picture', run: live, ...SLICE },
        { kind: 'field', run: live, field: 'p' },
        { kind: 'picture', run: FIXED, ...SLICE },
        { kind: 'field', run: FIXED, field: 'p' },
        { kind: 'field', run: live, field: 'p', snapshot: 0 },
      ],
    };
    const r = await client!.ok('show_view', { view, reason: 'F-1150 e2e' });
    expect(r['studios']).toBe(1);
    const id = String(r['id']);
    await page.waitForFunction((v) => document.querySelector('[data-canvas-view]')?.getAttribute('data-canvas-view') === v && document.querySelector('[data-canvas-view]')?.getAttribute('data-panels') === '5', id, { polling: 10, timeout: 30_000 });
    panelLoop = (async () => {
      while (sampling) {
        const f = await page.evaluate(panelsNow).catch(() => null);
        if (f) samples.push({ at: Date.now(), f });
        await new Promise((r) => setTimeout(r, 50));
      }
    })();
    // the client waits for L's end meanwhile
    const waited = (async () => {
      for (let i = 0; i < 20; i++) {
        const w = await client!.ok('wait_run', { run: live, timeout_s: 60 });
        state = w['state'] as string;
        if (w['terminal'] === true) break;
      }
      ended = true;
      tEnd = Date.now();
    })();
    // panels 0 and 1 drawn, each holding its second view (the run is live)
    await page.waitForFunction(
      () =>
        [0, 1].every((i) => {
          const p = document.querySelector(`[data-canvas-panel="${i}"]`);
          const f = p?.querySelector('.fv-frame');
          return !!f?.hasAttribute('data-ready') && (i === 1 || f.hasAttribute('data-slice')) && !!f.querySelector('canvas')?.dataset['cameraEye'] && p!.querySelectorAll(':scope > section.fv').length === 2;
        }),
      undefined,
      { polling: 10, timeout: 60_000 },
    );
    const now = async () => (await page.evaluate(panelsNow))!;
    // panel 0: the pointer, at the centre of its shown view: the wheel (zoom), then a middle-button drag (pan)
    {
      const before = (await now())[0]!;
      const box = (await page.locator('[data-canvas-panel="0"] .fv-frame').first().boundingBox())!;
      const cx = Math.round(box.x + box.width / 2);
      const cy = Math.round(box.y + box.height / 2);
      await page.mouse.move(cx, cy);
      await page.mouse.wheel(0, -300);
      await page.mouse.down({ button: 'middle' });
      await page.mouse.move(cx + 40, cy + 25, { steps: 4 });
      await page.mouse.up({ button: 'middle' });
      await page.mouse.move(5, 5);
      const after = (await now())[0]!;
      moves.push({ at: Date.now(), before, after, storeAt: storeCount(live), live: !ended });
    }
    // panel 1: the keyboard, in its shown view: + twice (zoom), the right and up arrows (pan)
    {
      const before = (await now())[1]!;
      await page.evaluate(() => document.querySelector<HTMLElement>('[data-canvas-panel="1"] .fv-frame')!.focus());
      for (const k of ['+', '+', 'ArrowRight', 'ArrowUp']) await page.keyboard.press(k);
      const after = (await now())[1]!;
      moves.push({ at: Date.now(), before, after, storeAt: storeCount(live), live: !ended });
    }
    await waited;
    n = storeCount(live);
    // E2: the end, from the client's reading of it: panels 0 and 1 at L's last snapshot
    await page.waitForFunction(
      (k) =>
        [0, 1].every((i) => {
          const f = document.querySelector(`[data-canvas-panel="${i}"] .fv-frame`);
          return !!f?.hasAttribute('data-ready') && f.getAttribute('data-snapshot') === String(k) && (i === 1 || f.hasAttribute('data-slice'));
        }),
      n - 1,
      { polling: 10, timeout: 60_000 },
    );
    samples.push({ at: Date.now(), f: await page.evaluate(panelsNow) });
  } finally {
    sampling = false;
    await panelLoop;
  }
  const atEnd = samples[samples.length - 1]!.f;
  // S1: each move made while L ran and its panel held two views; it moved the camera
  const s1 = moves.map((m) => m.live && m.storeAt < n && m.before.views === 2 && m.after.views === 2 && m.after.moved === 'true' && m.after.camera !== null && m.after.camera !== m.before.camera);
  // E1, E2: per moved panel
  const per = [0, 1].map((i) => {
    const m = moves[i]!;
    const after = samples.filter((s) => s.at >= m.at && drawn(i, s.f[i]!));
    const differ = after.filter((s) => s.f[i]!.camera !== m.after.camera || s.f[i]!.moved !== 'true');
    const shownAt = m.after.snapshot;
    const swaps = new Set(after.filter((s) => s.at <= tEnd && s.f[i]!.snapshot !== shownAt).map((s) => s.f[i]!.snapshot)).size;
    const end = atEnd[i]!;
    const endOk = end.snapshot === String(n - 1) && end.camera === m.after.camera && end.moved === 'true';
    return { m, after: after.length, differ: differ.length, first: differ[0] ? `${differ[0].f[i]!.snapshot}: ${differ[0].f[i]!.camera} moved ${differ[0].f[i]!.moved}` : '', swaps, endOk, end };
  });
  // E3: panels 2 to 4 not moved, one field view each, at their snapshot
  const fixedAt = String(fixedN - 1);
  const e3 = [2, 3, 4].map((i) => {
    const at = i === 4 ? '0' : fixedAt;
    const ready = samples.filter((s) => s.f[i]!.ready);
    const wrong = ready.filter((s) => s.f[i]!.moved !== 'false' || s.f[i]!.views !== 1 || s.f[i]!.direct !== 1 || s.f[i]!.snapshot !== at).length;
    return { i, ready: ready.length, wrong };
  });
  console.log(
    `S1: ${live}; ${moves.map((m, i) => `panel ${i} moved ${m.at - (samples[0]?.at ?? m.at)} ms after the first sample at snapshot ${m.after.snapshot}, store ${m.storeAt} snapshots, live ${m.live}, views ${m.before.views}/${m.after.views}, camera ${m.before.camera} (moved ${m.before.moved}) -> ${m.after.camera} (moved ${m.after.moved})`).join('; ')}; held [${s1.join(', ')}]; ` +
      `E1: ${per.map((p, i) => `panel ${i} ${p.differ} of ${p.after} drawn samples after its move not at its camera${p.first ? ` (first: ${p.first})` : ''}`).join('; ')} (limit 0 each); ` +
      `E2: ${state}, ${n} snapshots; ${per.map((p, i) => `panel ${i} ${p.swaps} snapshots shown after its move's before the end, at the end snapshot ${p.end.snapshot} camera ${p.end.camera} moved ${p.end.moved}: ${p.endOk ? 'kept' : 'NOT kept'}`).join('; ')} (limit at least ${SWAPS} each, kept at the end); ` +
      `E3: ${e3.map((x) => `panel ${x.i} ${x.wrong} of ${x.ready} drawn samples moved, not one view or not at its snapshot`).join('; ')} (limit 0 each); ${samples.length} samples`,
  );
  // S1
  expect(s1).toEqual([true, true]);
  // E1
  expect(per[0]!.after).toBeGreaterThanOrEqual(1);
  expect(per[1]!.after).toBeGreaterThanOrEqual(1);
  expect(per[0]!.differ).toBe(0);
  expect(per[1]!.differ).toBe(0);
  // E2
  expect(per[0]!.swaps).toBeGreaterThanOrEqual(SWAPS);
  expect(per[1]!.swaps).toBeGreaterThanOrEqual(SWAPS);
  expect(per[0]!.endOk).toBe(true);
  expect(per[1]!.endOk).toBe(true);
  // E3
  for (const x of e3) {
    expect(x.ready).toBeGreaterThanOrEqual(1);
    expect(x.wrong).toBe(0);
  }
});
