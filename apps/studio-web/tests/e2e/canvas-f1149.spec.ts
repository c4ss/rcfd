// F-1149 (ADR 1051): a field panel naming a case follows its newest run's snapshots with the two field views of ADR
// 1049, finishing each picture before it moves, on Claude's canvas, driven from the rcfd-mcp binary. The packaged Studio
// has a copy of the quick-start project open (its reading server is the project's canvas); the test is the MCP client
// Claude Code would be: it spawns `rcfd-mcp --project <folder>`, shows a view of three field panels of p: 0 the case
// cases/cavity-re100.toml (its newest run, the fixed example run), 1 the fixed run with no snapshot, 2 the fixed run at
// snapshot 0; then it starts a run L of the case on 64 x 64 cells that writes a snapshot every 5 steps (the case's own
// store interval), far faster than a picture is made. The panels are read every 50 ms, all three in one read of the page.
//
// - E1: the view is shown within 1.6 s of show_view's result; panel 0 shows the fixed run's last snapshot as
//   field_summary gives it, with one field view in its wrapper.
// - E2: within 1.6 s of start_run's result, panel 0's wrapper names L.
// - S1 (set-up): L wrote at least two snapshots for each snapshot panel 0 drew while L ran; otherwise E3 does not decide.
// - E3: from panel 0's first complete sample of L on, it shows a complete picture of L in every sample (data-ready,
//   data-snapshot); in some sample while L ran it held two field views; in every sample its field views are direct
//   children of its wrapper, at most two, the first shown and the second hidden.
// - E4: every snapshot of L the test first sees in the store after panel 0's first picture of L is drawn (it or a later
//   one) within 1.6 s of the test seeing it; each snapshot drawn is field_summary's; at least two past the first and
//   before the last drawn while L ran.
// - E5: within 1.6 s of the client reading L's end, panel 0 shows L's last snapshot as field_summary gives it; 1.6 s
//   later it holds one field view.
// - E6: panel 1 shows the fixed run's last snapshot and panel 2 its snapshot 0, as field_summary gives them, in every
//   sample, each holding one field view as a direct child, with no wrapper.
//
// Every time limit is 4 periods of the Studio's feed poll (FEED_POLL_MS 400 ms): ADR 0188 C3-St, as ADR 0859 D3, ADR
// 1031 D2 and ADR 1049 take it. The runner start_run starts is ended in afterAll (ADR 0828). Needs rcfd-mcp, with
// rcfd-runner and rcfd beside it (tests/support/project.ts); without rcfd-mcp the tests are skipped.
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
import { FEED_POLL_MS } from '../../src/shared/project.js';

const mcp = findMcp();
test.skip(!mcp, NO_MCP);
test.describe.configure({ mode: 'serial' });

/** ADR 1051: 4 periods of the Studio's feed poll. */
const LIMIT_MS = 4 * FEED_POLL_MS;
/** ADR 1051 S1: snapshots written per snapshot drawn while L ran, at least. */
const FASTER = 2;
const RE100 = 'cases/cavity-re100.toml';
const FIXED = 'r-20261028T152641-f8c2';
/** The live run L of the registration: 4096 cells, a snapshot every 5 steps, 2000 steps, not cut short by convergence. */
const LIVE_SET = ['mesh.nx=64', 'mesh.ny=64', 'output.store_interval=5', 'solver.tolerance_u=1e-12', 'solver.tolerance_p=1e-12'];
const LIVE_STEPS = 2000;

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

/** The engine's snapshot of a run's p at a step (default the last): its index, step and `min max`. */
async function summary(run: string, step?: number): Promise<{ index: number; step: number; range: string }> {
  const r = await client!.ok('field_summary', step === undefined ? { run, field: 'p' } : { run, field: 'p', step });
  const s = r['snapshot'] as { index: number; step: number };
  return { index: s.index, step: s.step, range: `${String(r['min'])} ${String(r['max'])}` };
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
 * One panel in a sample: the run its wrapper follows (null without a wrapper), its first field view's frame, the number
 * of field views, of those that are direct children of the panel and of its wrapper, and whether the first is shown and
 * every other hidden (computed visibility).
 */
type Shown = { run: string | null; ready: boolean; snapshot: string | null; step: string | null; range: string | null; views: number; direct: number; inFollow: number; wrapped: boolean; shown: boolean; othersHidden: boolean };

/** The three panels now, in one read of the page (run in the page). */
function panelsNow(): Shown[] {
  const out: Shown[] = [];
  for (let i = 0; i < 3; i++) {
    const p = document.querySelector(`[data-canvas-panel="${i}"]`);
    const w = p?.querySelector('.cv-follow') ?? null;
    const f = p?.querySelector('.fv-frame');
    const fvs = p ? Array.from(p.querySelectorAll('section.fv')) : [];
    out.push({
      run: w?.getAttribute('data-follow-run') ?? null,
      ready: !!f?.hasAttribute('data-ready'),
      snapshot: f?.getAttribute('data-snapshot') ?? null,
      step: f?.getAttribute('data-step') ?? null,
      range: f?.getAttribute('data-range') ?? null,
      views: fvs.length,
      direct: p ? p.querySelectorAll(':scope > section.fv').length : 0,
      inFollow: w ? w.querySelectorAll(':scope > section.fv').length : 0,
      wrapped: w !== null,
      shown: fvs.length > 0 && getComputedStyle(fvs[0]!).visibility === 'visible',
      othersHidden: fvs.slice(1).every((e) => getComputedStyle(e).visibility === 'hidden'),
    });
  }
  return out;
}

test.beforeAll(async () => {
  dir = await scratch('canvas-f1149');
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

test('E1 to E6, S1: a field panel naming a case follows its newest live run with a complete picture in every sample', async () => {
  test.setTimeout(300_000);
  const fixed = await summary(FIXED);
  const fixedN = storeCount(FIXED);
  const view = {
    version: 1,
    title: 'Following a case',
    layout: { columns: 3 },
    panels: [
      { kind: 'field', case: RE100, field: 'p' },
      { kind: 'field', run: FIXED, field: 'p' },
      { kind: 'field', run: FIXED, field: 'p', snapshot: 0 },
    ],
  };
  // E1: the view, and panel 0 at the case's newest run (the fixed run) as field_summary gives its last snapshot
  const r = await client!.ok('show_view', { view, reason: 'F-1149 e2e' });
  const tShown = Date.now();
  const id = String(r['id']);
  expect(r['studios']).toBe(1);
  await page.waitForFunction((v) => document.querySelector('[data-canvas-view]')?.getAttribute('data-canvas-view') === v && document.querySelector('[data-canvas-view]')?.getAttribute('data-panels') === '3', id, { polling: 10, timeout: 30_000 });
  const shownMs = Date.now() - tShown;
  await page.waitForFunction(
    (a) => {
      const w = document.querySelector('[data-canvas-panel="0"] .cv-follow');
      const f = w?.querySelector('.fv-frame');
      return w?.getAttribute('data-follow-run') === a.run && !!f?.hasAttribute('data-ready') && f.getAttribute('data-snapshot') === String(a.k) && f.getAttribute('data-step') === String(a.step) && f.getAttribute('data-range') === a.range;
    },
    { run: FIXED, k: fixedN - 1, step: fixed.step, range: fixed.range },
    { polling: 10, timeout: 30_000 },
  );
  const fixedDrawnMs = Date.now() - tShown;
  const atFixed = (await page.evaluate(panelsNow))[0]!;
  // S1, E3 to E6: the three panels every 50 ms from here to 1.6 s after E5
  const samples: { at: number; f: Shown[] }[] = [];
  let sampling = true;
  const panelLoop = (async () => {
    while (sampling) {
      const f = await page.evaluate(panelsNow).catch(() => null);
      if (f) samples.push({ at: Date.now(), f });
      await new Promise((r) => setTimeout(r, 50));
    }
  })();
  const seenAt: number[] = []; // seenAt[k]: when the test first saw snapshot k of L in the store
  let storeLoop: Promise<void> = Promise.resolve();
  let live = '';
  let followMs = 0;
  let tEnd = 0;
  let endMs = 0;
  let state = '';
  let n = 0;
  let last = { index: -1, step: 0, range: '' };
  try {
    const started = await client!.ok('start_run', { case: RE100, max_steps: LIVE_STEPS, set: LIVE_SET, reason: 'F-1149 e2e: a live run of the case faster than its pictures' });
    const tStart = Date.now();
    live = started['run'] as string;
    storeLoop = (async () => {
      while (sampling) {
        const k = storeCount(live);
        const now = Date.now();
        while (seenAt.length < k) seenAt.push(now);
        await new Promise((r) => setTimeout(r, 50));
      }
    })();
    // E2: panel 0's wrapper names L
    await page.waitForFunction((run) => document.querySelector('[data-canvas-panel="0"] .cv-follow')?.getAttribute('data-follow-run') === run, live, { polling: 10, timeout: 30_000 });
    followMs = Date.now() - tStart;
    for (let i = 0; i < 20; i++) {
      const w = await client!.ok('wait_run', { run: live, timeout_s: 60 });
      state = w['state'] as string;
      if (w['terminal'] === true) break;
    }
    tEnd = Date.now();
    n = storeCount(live);
    last = await summary(live);
    // E5: the end, from the client's reading of it
    await page.waitForFunction(
      (a) => {
        const w = document.querySelector('[data-canvas-panel="0"] .cv-follow');
        const f = w?.querySelector('.fv-frame');
        return w?.getAttribute('data-follow-run') === a.run && !!f?.hasAttribute('data-ready') && f.getAttribute('data-snapshot') === String(a.k) && f.getAttribute('data-step') === String(a.step) && f.getAttribute('data-range') === a.range;
      },
      { run: live, k: last.index, step: last.step, range: last.range },
      { polling: 10, timeout: 30_000 },
    );
    endMs = Date.now() - tEnd;
    // what E5's wait saw is a sample (no earlier than the drawing; ADR 0859 amendment 2)
    samples.push({ at: Date.now(), f: await page.evaluate(panelsNow) });
    await page.waitForTimeout(LIMIT_MS);
    samples.push({ at: Date.now(), f: await page.evaluate(panelsNow) });
  } finally {
    sampling = false;
    await storeLoop;
    await panelLoop;
  }
  const after = samples[samples.length - 1]!.f;
  // E3: panel 0 from its first complete sample of L
  const ofL = (x: Shown) => x.run === live && x.ready && x.snapshot !== null;
  const first = samples.findIndex((s) => ofL(s.f[0]!));
  const fromFirst = first < 0 ? [] : samples.slice(first);
  const missed = fromFirst.filter((s) => !ofL(s.f[0]!)).length;
  const two = samples.filter((s) => s.at <= tEnd && s.f[0]!.run === live && s.f[0]!.views === 2).length;
  const badViews = samples.filter((s) => {
    const x = s.f[0]!;
    return x.views > 0 && (x.views > 2 || x.inFollow !== x.views || x.direct !== 0 || !x.shown || !x.othersHidden);
  }).length;
  // S1: snapshots L wrote and distinct snapshots panel 0 drew, from its first picture of L to the client reading the end
  const drawn0 = fromFirst.filter((s) => ofL(s.f[0]!)).map((s) => ({ at: s.at, snapshot: Number(s.f[0]!.snapshot), step: s.f[0]!.step!, range: s.f[0]!.range }));
  const from = drawn0[0]?.at ?? Infinity;
  const written = seenAt.filter((at) => at >= from && at <= tEnd).length;
  const pictures = new Set(drawn0.filter((d) => d.at <= tEnd).map((d) => d.snapshot)).size;
  const faster = pictures > 0 ? written / pictures : 0;
  // E4: every snapshot first seen after panel 0's first picture of L, drawn (it or a later one) within the limit
  const late: string[] = [];
  let worst = 0;
  let followed = 0;
  for (let k = 0; k < n; k++) {
    if (seenAt[k] === undefined || seenAt[k]! < from) continue;
    followed++;
    const p = drawn0.find((d) => d.snapshot >= k && d.at >= seenAt[k]!);
    const ms = p ? p.at - seenAt[k]! : Infinity;
    worst = Math.max(worst, ms);
    if (!(ms <= LIMIT_MS)) late.push(`${k}: ${ms} ms`);
  }
  const distinct = [...new Map(drawn0.map((d) => [`${d.snapshot}/${d.step}/${d.range}`, d])).values()];
  const wrong: string[] = [];
  for (const d of distinct) {
    const e = await summary(live, Number(d.step));
    if (e.index !== d.snapshot || e.range !== d.range) wrong.push(`snapshot ${d.snapshot} step ${d.step}: drawn ${d.range}, engine index ${e.index} ${e.range}`);
  }
  const firstSnap = drawn0[0]?.snapshot ?? Infinity;
  const between = [...new Set(drawn0.filter((d) => d.at < tEnd && d.snapshot > firstSnap && d.snapshot < n - 1).map((d) => d.snapshot))];
  // E6: panel 1 at the fixed run's last snapshot, panel 2 at its snapshot 0, each one field view, a direct child, no wrapper
  const ready1 = samples.filter((s) => s.f[1]!.ready);
  const moved1 = ready1.filter((s) => s.f[1]!.snapshot !== String(fixedN - 1) || s.f[1]!.step !== String(fixed.step) || s.f[1]!.range !== fixed.range).length;
  const ready2 = samples.filter((s) => s.f[2]!.ready);
  const step0 = ready2[0]?.f[2]!.step ?? null;
  const zero = step0 === null ? null : await summary(FIXED, Number(step0));
  const moved2 = ready2.filter((s) => s.f[2]!.snapshot !== '0' || s.f[2]!.step !== step0 || s.f[2]!.range !== zero?.range).length;
  const notOne = samples.filter((s) => [1, 2].some((i) => s.f[i]!.ready && (s.f[i]!.views !== 1 || s.f[i]!.direct !== 1 || s.f[i]!.wrapped))).length;
  console.log(
    `E1: the view shown ${shownMs} ms after show_view's result (limit ${LIMIT_MS} ms); panel 0 at ${FIXED} snapshot ${atFixed.snapshot} (field_summary index ${fixed.index}, step ${fixed.step}, range ${fixed.range}) ${fixedDrawnMs} ms after it (recorded), ${atFixed.views} field views, ${atFixed.inFollow} in its wrapper; ` +
      `E2: panel 0's wrapper named ${live} ${followMs} ms after start_run's result (limit ${LIMIT_MS} ms); ` +
      `S1: ${written} snapshots written and ${pictures} distinct snapshots drawn by panel 0 from its first picture of L to the end, ${faster.toFixed(2)} per picture (limit at least ${FASTER}); ` +
      `E3: panel 0 ${missed} of ${fromFirst.length} samples from its first picture of L (snapshot ${drawn0[0]?.snapshot}) without a complete picture (limit 0); ${two} samples with two field views while L ran (limit at least 1); ${badViews} samples with field views not as registered (limit 0); ` +
      `E4: ${n} snapshots, ${followed} first seen after panel 0's first picture of L; the largest time to the panel drawing it or a later one ${worst} ms (limit ${LIMIT_MS} ms); late: [${late.join(', ')}]; ${distinct.length} distinct drawn [${distinct.map((d) => d.snapshot).join(', ')}], ${between.length} past the first and before the last while L ran; ${wrong.length} not equal to field_summary [${wrong.join('; ')}]; ` +
      `E5: ${state}, snapshot ${last.index} (step ${last.step}, range ${last.range}) shown ${endMs} ms after the client read the end (limit ${LIMIT_MS} ms); 1.6 s later ${after[0]!.views} field views; ` +
      `E6: panel 1 ${ready1.length} samples drawn, ${moved1} not at ${FIXED} snapshot ${fixedN - 1}; panel 2 ${ready2.length} drawn, snapshot 0 step ${step0} (field_summary index ${zero?.index}, range ${zero?.range}), ${moved2} not at it; ${notOne} samples with panel 1 or 2 not one bare field view; ${samples.length} samples`,
  );
  // E1
  expect(shownMs).toBeLessThanOrEqual(LIMIT_MS);
  expect(fixed.index).toBe(fixedN - 1);
  expect(atFixed.views).toBe(1);
  expect(atFixed.inFollow).toBe(1);
  // E2
  expect(followMs).toBeLessThanOrEqual(LIMIT_MS);
  // S1
  expect(faster).toBeGreaterThanOrEqual(FASTER);
  // E3
  expect(first).toBeGreaterThanOrEqual(0);
  expect(missed).toBe(0);
  expect(two).toBeGreaterThanOrEqual(1);
  expect(badViews).toBe(0);
  // E4
  expect(late).toEqual([]);
  expect(wrong).toEqual([]);
  expect(between.length).toBeGreaterThanOrEqual(2);
  // E5
  expect(endMs).toBeLessThanOrEqual(LIMIT_MS);
  expect(last.index).toBe(n - 1);
  expect(after[0]!.views).toBe(1);
  // E6
  expect(ready1.length).toBeGreaterThanOrEqual(1);
  expect(moved1).toBe(0);
  expect(zero?.index).toBe(0);
  expect(ready2.length).toBeGreaterThanOrEqual(1);
  expect(moved2).toBe(0);
  expect(notOne).toBe(0);
});
