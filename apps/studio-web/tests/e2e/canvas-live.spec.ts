// Following panels of a live run on Claude's canvas, driven from the rcfd-mcp binary. The packaged Studio has a copy of
// the quick-start project open (its reading server is the project's canvas); the test is the MCP client Claude Code
// would be: it spawns `rcfd-mcp --project <folder>`, starts a live run L of cases/cavity-re100.toml and shows views of
// panels that follow it. One Studio for all of them (F-1151, in canvas-f1151.spec.ts, times out after them and keeps its own), the groups in order;
// F-1149 first, as its case panel follows the case's newest run, the fixed example run until a live run is started.
import { expect, test, type Page } from '@playwright/test';
import { type Studio } from '../support/studio.js';
import { copyExample, findMcp, NO_MCP, scratch, storeCount } from '../support/project.js';
import { FEED_POLL_MS } from '../../src/shared/project.js';
import { closeWithClient, McpClient, openWithClient } from '../support/mcp-client.js';

const mcp = findMcp();
test.skip(!mcp, NO_MCP);
test.describe.configure({ mode: 'serial' });

/** 4 periods of the Studio's feed poll. */
const LIMIT_MS = 4 * FEED_POLL_MS;
const RE100 = 'cases/cavity-re100.toml';
const FIXED = 'r-20261028T152641-f8c2';

let dir = '';
let quick = '';
let studio: Studio;
let page: Page;
let client: McpClient | null = null;

const runSnapshots = (run: string): number => storeCount(quick, run);

/** The engine's snapshot of a run's p at a step (default the last): its index, step and `min max`. */
async function summary(run: string, step?: number): Promise<{ index: number; step: number; range: string }> {
  const r = await client!.ok('field_summary', step === undefined ? { run, field: 'p' } : { run, field: 'p', step });
  const s = r['snapshot'] as { index: number; step: number };
  return { index: s.index, step: s.step, range: `${String(r['min'])} ${String(r['max'])}` };
}

test.beforeAll(async () => {
  dir = await scratch('canvas-live');
  quick = await copyExample('quick-start', dir);
  ({ studio, page, client } = await openWithClient(mcp!, dir, quick));
});

test.afterAll(async () => {
  await closeWithClient(client, studio, quick, dir);
});

  // A field panel naming a case follows its newest run's snapshots with the two field views of ADR
  // 1049, finishing each picture before it moves, on Claude's canvas, driven from the rcfd-mcp binary. The packaged Studio
  // has a copy of the quick-start project open (its reading server is the project's canvas); the test is the MCP client
  // Claude Code would be: it spawns `rcfd-mcp --project <folder>`, shows a view of three field panels of p: 0 the case
  // cases/cavity-re100.toml (its newest run, the fixed example run), 1 the fixed run with no snapshot, 2 the fixed run at
  // snapshot 0; then it starts a run L of the case on 64 x 64 cells that writes a snapshot every 5 steps (the case's own
  // store interval), far faster than a picture is made. The panels are read every 50 ms, all three in one read of the page.
test.describe('F-1149', () => {
  /** Snapshots written per snapshot drawn while L ran, at least. */
  const FASTER = 2;
  /** The live run L of the registration: 4096 cells, a snapshot every 5 steps, 2000 steps, not cut short by convergence. */
  const LIVE_SET = ['mesh.nx=64', 'mesh.ny=64', 'output.store_interval=5', 'solver.tolerance_u=1e-12', 'solver.tolerance_p=1e-12'];
  const LIVE_STEPS = 2000;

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

  test('E1 to E6, S1: a field panel naming a case follows its newest live run with a complete picture in every sample', async () => {
    test.setTimeout(300_000);
    const fixed = await summary(FIXED);
    const fixedN = runSnapshots(FIXED);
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
          const k = runSnapshots(live);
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
      n = runSnapshots(live);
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
      // what E5's wait saw is a sample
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
});

  // A field panel naming a run and no snapshot follows that run's latest snapshot while it is live. It starts a run L of cases/cavity-re100.toml that writes a snapshot every 40 steps, and once the test
  // sees L's first snapshot in the store it shows a view of three field panels: 0 L with no snapshot, 1 L at snapshot 0,
  // 2 the fixed example run with no snapshot.
test.describe('F-1008', () => {
  /** The live run L of the registration: 4096 cells, a snapshot every 40 steps, 600 steps, not cut short by convergence. */
  const LIVE_SET = ['mesh.nx=64', 'mesh.ny=64', 'output.store_interval=40', 'solver.tolerance_u=1e-12', 'solver.tolerance_p=1e-12'];
  const LIVE_STEPS = 600;

  type Shown = { ready: boolean; snapshot: string | null; step: string | null; range: string | null; bare: boolean };

  /** What field panel i shows now (run in the page); `bare`: the panel holds the field view alone, with no wrapper. */
  function fieldOf(i: number): Shown {
    const p = document.querySelector(`[data-canvas-panel="${i}"]`);
    const f = p?.querySelector('.fv-frame');
    return {
      ready: !!f?.hasAttribute('data-ready'),
      snapshot: f?.getAttribute('data-snapshot') ?? null,
      step: f?.getAttribute('data-step') ?? null,
      range: f?.getAttribute('data-range') ?? null,
      bare: !!p && !p.querySelector('.cv-follow') && !!p.querySelector(':scope > section.fv'),
    };
  }

  const field = (i: number) => page.evaluate(fieldOf, i);

  test('E1 to E6: a field panel of a live run with no snapshot follows its snapshots within 1.6 s; one with a snapshot keeps it', async () => {
    test.setTimeout(240_000);
    const fixed = await summary(FIXED);
    const fixedN = runSnapshots(FIXED);
    const started = await client!.ok('start_run', { case: RE100, max_steps: LIVE_STEPS, set: LIVE_SET, reason: 'F-1008 e2e: a live run of the cavity' });
    const live = started['run'] as string;
    // the store, as the test reads it every 50 ms from here to the end
    const seenAt: number[] = []; // seenAt[k]: when the test first saw snapshot k in the store
    let sampling = true;
    const storeLoop = (async () => {
      while (sampling) {
        const n = runSnapshots(live);
        const now = Date.now();
        while (seenAt.length < n) seenAt.push(now);
        await new Promise((r) => setTimeout(r, 50));
      }
    })();
    const samples: { at: number; f: Shown[] }[] = [];
    let panelLoop: Promise<void> = Promise.resolve();
    let shownMs = 0;
    let tShown = 0;
    let tEnd = 0;
    let endMs = 0;
    let state = '';
    let last = { index: -1, step: 0, range: '' };
    let n = 0;
    try {
      // L's first snapshot in the store: the engine refuses a field panel of a run whose store holds none
      const t = Date.now();
      while (seenAt.length === 0) {
        if (Date.now() - t > 120_000) throw new Error(`${live}: no snapshot in its store in 120 s`);
        await new Promise((r) => setTimeout(r, 50));
      }
      const view = {
        version: 1,
        title: 'Following a run',
        layout: { columns: 3 },
        panels: [
          { kind: 'field', run: live, field: 'p' },
          { kind: 'field', run: live, field: 'p', snapshot: 0 },
          { kind: 'field', run: FIXED, field: 'p' },
        ],
      };
      const r = await client!.ok('show_view', { view, reason: 'F-1008 e2e' });
      tShown = Date.now();
      const id = String(r['id']);
      expect(r['studios']).toBe(1);
      await page.waitForFunction((v) => document.querySelector('[data-canvas-view]')?.getAttribute('data-canvas-view') === v && document.querySelector('[data-canvas-view]')?.getAttribute('data-panels') === '3', id, { polling: 10, timeout: 30_000 });
      shownMs = Date.now() - tShown;
      // E2, E3, E5, E6: the three panels every 50 ms until E4 has its answer
      panelLoop = (async () => {
        while (sampling) {
          const f = await Promise.all([field(0), field(1), field(2)]).catch(() => null);
          if (f) samples.push({ at: Date.now(), f });
          await new Promise((r) => setTimeout(r, 50));
        }
      })();
      for (let i = 0; i < 20; i++) {
        const w = await client!.ok('wait_run', { run: live, timeout_s: 60 });
        state = w['state'] as string;
        if (w['terminal'] === true) break;
      }
      tEnd = Date.now();
      n = runSnapshots(live);
      last = await summary(live);
      // E4: the end, from the client's reading of it
      await page.waitForFunction(
        (a) => {
          const f = document.querySelector('[data-canvas-panel="0"] .fv-frame');
          return !!f?.hasAttribute('data-ready') && f.getAttribute('data-snapshot') === String(a.index) && f.getAttribute('data-step') === String(a.step) && f.getAttribute('data-range') === a.range;
        },
        { index: last.index, step: last.step, range: last.range },
        { polling: 10, timeout: 30_000 },
      );
      endMs = Date.now() - tEnd;
      // what E4's wait saw, panel 0 at L's last snapshot, is a sample of E2
      const atEnd = await Promise.all([field(0), field(1), field(2)]);
      samples.push({ at: Date.now(), f: [{ ...atEnd[0], ready: true, snapshot: String(last.index), step: String(last.step), range: last.range }, atEnd[1], atEnd[2]] });
      // E5: panel 1 1.6 s after E4
      await page.waitForTimeout(LIMIT_MS);
      samples.push({ at: Date.now(), f: await Promise.all([field(0), field(1), field(2)]) });
    } finally {
      sampling = false;
      await storeLoop;
      await panelLoop;
    }
    // E2: from panel 0's first drawing, every snapshot k the test then first saw, drawn (k or a later one) within the limit
    const drawn0 = samples.filter((s) => s.f[0]!.ready && s.f[0]!.snapshot !== null).map((s) => ({ at: s.at, snapshot: Number(s.f[0]!.snapshot), step: s.f[0]!.step!, range: s.f[0]!.range! }));
    const first = drawn0[0];
    const late: string[] = [];
    let worst = 0;
    let followed = 0;
    for (let k = 0; k < n; k++) {
      if (!first || seenAt[k] === undefined || seenAt[k]! < first.at) continue;
      followed++;
      const p = drawn0.find((d) => d.snapshot >= k && d.at >= seenAt[k]!);
      const ms = p ? p.at - seenAt[k]! : Infinity;
      worst = Math.max(worst, ms);
      if (!(ms <= LIMIT_MS)) late.push(`${k}: ${ms} ms`);
    }
    // E3: snapshots past the first drawn and before the last, drawn while L ran; each drawn one equal to field_summary
    const distinct = [...new Map(drawn0.map((d) => [d.snapshot, d])).values()];
    const between = [...new Set(drawn0.filter((d) => first && d.at < tEnd && d.snapshot > first.snapshot && d.snapshot < n - 1).map((d) => d.snapshot))];
    const wrong: string[] = [];
    for (const d of distinct) {
      const s = await summary(live, Number(d.step));
      if (s.index !== d.snapshot || s.range !== d.range) wrong.push(`snapshot ${d.snapshot} step ${d.step}: drawn ${d.range}, engine index ${s.index} ${s.range}`);
    }
    // E5: panel 1 at snapshot 0 in every sample from its first drawing, as the engine gives snapshot 0
    const drawn1 = samples.filter((s) => s.f[1]!.ready);
    const step0 = drawn1[0]?.f[1]!.step ?? null;
    const zero = step0 === null ? null : await summary(live, Number(step0));
    const moved1 = drawn1.filter((s) => s.f[1]!.snapshot !== '0' || s.f[1]!.step !== step0 || s.f[1]!.range !== zero?.range).length;
    const pastZero = drawn1.filter((s) => s.f[0]!.ready && Number(s.f[0]!.snapshot) > 0).length;
    // E6: panel 2 at the fixed run's last snapshot, the same in every sample; panels 0 to 2 bare
    const drawn2 = samples.filter((s) => s.f[2]!.ready);
    const moved2 = drawn2.filter((s) => s.f[2]!.snapshot !== String(fixedN - 1) || s.f[2]!.step !== String(fixed.step) || s.f[2]!.range !== fixed.range).length;
    const wrapped = samples.filter((s) => s.f.some((x) => x.ready && !x.bare)).length;
    console.log(
      `E1: ${live}; the view shown ${shownMs} ms after show_view's result (limit ${LIMIT_MS} ms); panel 0 first drew snapshot ${first?.snapshot} ${first ? first.at - tShown : NaN} ms after it (recorded); ` +
        `E2: ${n} snapshots, ${followed} first seen after that drawing; the largest time to the panel drawing it or a later one ${worst} ms (limit ${LIMIT_MS} ms); late: [${late.join(', ')}]; ` +
        `E3: ${between.length} snapshots past the first and before the last drawn while it ran [${between.join(', ')}], ${distinct.length} distinct drawn, ${wrong.length} not equal to field_summary [${wrong.join('; ')}]; ` +
        `E4: ${state}, snapshot ${last.index} (step ${last.step}, range ${last.range}) shown ${endMs} ms after the client read the end (limit ${LIMIT_MS} ms); ` +
        `E5: panel 1 ${drawn1.length} samples drawn, snapshot 0 step ${step0} (engine index ${zero?.index}, ${zero?.range}), ${moved1} not at it, ${pastZero} while panel 0 was past snapshot 0; ` +
        `E6: panel 2 ${drawn2.length} samples drawn, ${moved2} not at ${FIXED} snapshot ${fixedN - 1} (step ${fixed.step}, range ${fixed.range}); ${wrapped} samples with a panel not bare; ${samples.length} samples`,
    );
    // E1
    expect(shownMs).toBeLessThanOrEqual(LIMIT_MS);
    // E2
    expect(late).toEqual([]);
    // E3
    expect(between.length).toBeGreaterThanOrEqual(2);
    expect(wrong).toEqual([]);
    // E4
    expect(endMs).toBeLessThanOrEqual(LIMIT_MS);
    // E5
    expect(zero?.index).toBe(0);
    expect(moved1).toBe(0);
    expect(pastZero).toBeGreaterThanOrEqual(1);
    // E6
    expect(fixed.index).toBe(fixedN - 1);
    expect(drawn2.length).toBeGreaterThanOrEqual(1);
    expect(moved2).toBe(0);
    expect(wrapped).toBe(0);
  });
});

  // A picture panel naming a run and no snapshot follows that run's latest snapshot while it is live,
  // the engine deriving the picture again for each new snapshot, on Claude's canvas, driven from the rcfd-mcp binary. The
  // packaged Studio has a copy of the quick-start project open (its reading server is the project's canvas); the test is
  // the MCP client Claude Code would be: it spawns `rcfd-mcp --project <folder>`, starts a run L of
  // cases/cavity-re100.toml that writes a snapshot every 200 steps, and once the test sees L's first snapshot in the store
  // it shows a view of three picture panels, each the slice of p at y = 0.5 m: 0 L with no snapshot,
  // 1 L at snapshot 0, 2 the fixed example run with no snapshot.
test.describe('F-1146', () => {
  /** The live run L of the registration: 4096 cells, a snapshot every 200 steps, 2400 steps, not cut short by convergence. */
  const LIVE_SET = ['mesh.nx=64', 'mesh.ny=64', 'output.store_interval=200', 'solver.tolerance_u=1e-12', 'solver.tolerance_p=1e-12'];
  const LIVE_STEPS = 2400;
  /** The picture of every panel: its keys in the view, the arguments of derive_picture and the frame's attribute. */
  type Pic = { readonly panel: Record<string, unknown>; readonly derive: Record<string, unknown>; readonly attr: 'data-iso' | 'data-slice' };
  /** The slice of p at y = 0.5 m, inside the cavity of both runs. */
  const SLICE: Pic = { panel: { field: 'p', picture: 'slice', axis: 'y', at: 0.5 }, derive: { kind: 'slice', field: 'p', axis: 'y', at: 0.5 }, attr: 'data-slice' };
  let pic: Pic = SLICE;

  /** The engine's picture of a run's snapshot (default the last): its snapshot index, step and triangles. */
  async function derived(run: string, snapshot?: number): Promise<{ index: number; step: number; triangles: number }> {
    const args: Record<string, unknown> = { run, ...pic.derive };
    if (snapshot !== undefined) args['snapshot'] = snapshot;
    const r = await client!.ok('derive_picture', args);
    const s = r['snapshot'] as { index: number; step: number };
    return { index: s.index, step: s.step, triangles: r['triangles'] as number };
  }

  type Shown = { ready: boolean; snapshot: string | null; step: string | null; iso: string | null; bare: boolean };

  /**
   * What picture panel i shows now (run in the page): the field view's snapshot and step, and the picture's attribute
   * (`data-iso` or `data-slice`, set only while the engine's picture of the shown snapshot is drawn), kept as `iso`;
   * `bare`: the panel holds the field view alone.
   */
  function pictureOf({ i, attr }: { i: number; attr: string }): Shown {
    const p = document.querySelector(`[data-canvas-panel="${i}"]`);
    const f = p?.querySelector('.fv-frame');
    return {
      ready: !!f?.hasAttribute('data-ready'),
      snapshot: f?.getAttribute('data-snapshot') ?? null,
      step: f?.getAttribute('data-step') ?? null,
      iso: f?.getAttribute(attr) ?? null,
      bare: !!p && !p.querySelector('.cv-follow') && !!p.querySelector(':scope > section.fv'),
    };
  }

  const picture = (i: number) => page.evaluate(pictureOf, { i, attr: pic.attr });
  const all = () => Promise.all([picture(0), picture(1), picture(2)]);
  /** A sample's panel shows a picture: the field drawn and the engine's picture of its snapshot drawn. */
  const drawn = (x: Shown) => x.ready && x.snapshot !== null && x.iso !== null;

  test('E1 to E6 (amendment 2, the slice): a picture panel of a live run with no snapshot follows its snapshots within 1.6 s; one with a snapshot keeps it', async () => {
    test.setTimeout(300_000);
    await follows(SLICE);
  });

  async function follows(p: Pic): Promise<void> {
    pic = p;
    const fixed = await derived(FIXED);
    const fixedN = runSnapshots(FIXED);
    const started = await client!.ok('start_run', { case: RE100, max_steps: LIVE_STEPS, set: LIVE_SET, reason: 'F-1146 e2e: a live run of the cavity' });
    const live = started['run'] as string;
    // the store, as the test reads it every 50 ms from here to the end
    const seenAt: number[] = []; // seenAt[k]: when the test first saw snapshot k in the store
    let sampling = true;
    const storeLoop = (async () => {
      while (sampling) {
        const n = runSnapshots(live);
        const now = Date.now();
        while (seenAt.length < n) seenAt.push(now);
        await new Promise((r) => setTimeout(r, 50));
      }
    })();
    const samples: { at: number; f: Shown[] }[] = [];
    let panelLoop: Promise<void> = Promise.resolve();
    let shownMs = 0;
    let tShown = 0;
    let tEnd = 0;
    let endMs = 0;
    let state = '';
    let n = 0;
    try {
      // L's first snapshot in the store: the engine refuses a picture panel of a run whose store holds none
      const t = Date.now();
      while (seenAt.length === 0) {
        if (Date.now() - t > 120_000) throw new Error(`${live}: no snapshot in its store in 120 s`);
        await new Promise((r) => setTimeout(r, 50));
      }
      const view = {
        version: 1,
        title: 'Following a run’s picture',
        layout: { columns: 3 },
        panels: [
          { kind: 'picture', run: live, ...pic.panel },
          { kind: 'picture', run: live, snapshot: 0, ...pic.panel },
          { kind: 'picture', run: FIXED, ...pic.panel },
        ],
      };
      const r = await client!.ok('show_view', { view, reason: 'F-1146 e2e' });
      tShown = Date.now();
      const id = String(r['id']);
      expect(r['studios']).toBe(1);
      await page.waitForFunction((v) => document.querySelector('[data-canvas-view]')?.getAttribute('data-canvas-view') === v && document.querySelector('[data-canvas-view]')?.getAttribute('data-panels') === '3', id, { polling: 10, timeout: 30_000 });
      shownMs = Date.now() - tShown;
      // E2, E3, E5, E6: the three panels every 50 ms until E4 has its answer
      panelLoop = (async () => {
        while (sampling) {
          const f = await all().catch(() => null);
          if (f) samples.push({ at: Date.now(), f });
          await new Promise((r) => setTimeout(r, 50));
        }
      })();
      for (let i = 0; i < 20; i++) {
        const w = await client!.ok('wait_run', { run: live, timeout_s: 60 });
        state = w['state'] as string;
        if (w['terminal'] === true) break;
      }
      tEnd = Date.now();
      n = runSnapshots(live);
      // E4: the end, from the client's reading of it: panel 0 at L's last snapshot with its picture drawn
      await page.waitForFunction(
        ({ k, attr }) => {
          const f = document.querySelector('[data-canvas-panel="0"] .fv-frame');
          return !!f?.hasAttribute('data-ready') && f.getAttribute('data-snapshot') === String(k) && f.hasAttribute(attr);
        },
        { k: n - 1, attr: pic.attr },
        { polling: 10, timeout: 30_000 },
      );
      endMs = Date.now() - tEnd;
      // what E4's wait saw is a sample of E2
      const atEnd = await all();
      samples.push({ at: Date.now(), f: atEnd });
      // E5: panel 1 1.6 s after E4
      await page.waitForTimeout(LIMIT_MS);
      samples.push({ at: Date.now(), f: await all() });
    } finally {
      sampling = false;
      await storeLoop;
      await panelLoop;
    }
    // E2: from panel 0's first picture, every snapshot k the test then first saw, its picture (or a later one's) drawn
    // within the limit
    const drawn0 = samples.filter((s) => drawn(s.f[0]!)).map((s) => ({ at: s.at, snapshot: Number(s.f[0]!.snapshot), step: s.f[0]!.step, iso: s.f[0]!.iso! }));
    const first = drawn0[0];
    const late: string[] = [];
    let worst = 0;
    let followed = 0;
    for (let k = 0; k < n; k++) {
      if (!first || seenAt[k] === undefined || seenAt[k]! < first.at) continue;
      followed++;
      const p = drawn0.find((d) => d.snapshot >= k && d.at >= seenAt[k]!);
      const ms = p ? p.at - seenAt[k]! : Infinity;
      worst = Math.max(worst, ms);
      if (!(ms <= LIMIT_MS)) late.push(`${k}: ${ms} ms`);
    }
    // E3: pictures past the first drawn and before the last, drawn while L ran; each one drawn equal to derive_picture's
    const distinct = [...new Map(drawn0.map((d) => [`${d.snapshot}/${d.step}/${d.iso}`, d])).values()];
    const between = [...new Set(drawn0.filter((d) => first && d.at < tEnd && d.snapshot > first.snapshot && d.snapshot < n - 1).map((d) => d.snapshot))];
    const wrong: string[] = [];
    for (const d of distinct) {
      const e = await derived(live, d.snapshot);
      if (e.index !== d.snapshot || String(e.step) !== d.step || String(e.triangles) !== d.iso) wrong.push(`snapshot ${d.snapshot} step ${d.step}: drawn ${d.iso} triangles, engine index ${e.index} step ${e.step} ${e.triangles}`);
    }
    // E4: the last snapshot's picture as derive_picture gives it, and that snapshot the store's last
    const lastEngine = await derived(live);
    const lastDrawn = samples[samples.length - 2]!.f[0]!;
    const endWrong = lastEngine.index !== n - 1 || lastDrawn.snapshot !== String(n - 1) || lastDrawn.step !== String(lastEngine.step) || lastDrawn.iso !== String(lastEngine.triangles);
    // E5: panel 1 at snapshot 0 in every sample from its first drawing, its picture as the engine gives snapshot 0
    const zero = await derived(live, 0);
    const ready1 = samples.filter((s) => s.f[1]!.ready);
    const moved1 = ready1.filter((s) => s.f[1]!.snapshot !== '0' || s.f[1]!.step !== String(zero.step) || (s.f[1]!.iso !== null && s.f[1]!.iso !== String(zero.triangles))).length;
    const pastZero = samples.filter((s) => drawn(s.f[1]!) && drawn(s.f[0]!) && Number(s.f[0]!.snapshot) > 0).length;
    // E6: panel 2 at the fixed run's last snapshot and its picture in every sample; panels 0 to 2 bare
    const ready2 = samples.filter((s) => s.f[2]!.ready);
    const drawn2 = samples.filter((s) => drawn(s.f[2]!)).length;
    const moved2 = ready2.filter((s) => s.f[2]!.snapshot !== String(fixedN - 1) || s.f[2]!.step !== String(fixed.step) || (s.f[2]!.iso !== null && s.f[2]!.iso !== String(fixed.triangles))).length;
    const wrapped = samples.filter((s) => s.f.some((x) => x.ready && !x.bare)).length;
    console.log(
      `E1: ${live}; the view shown ${shownMs} ms after show_view's result (limit ${LIMIT_MS} ms); panel 0 first drew the picture of snapshot ${first?.snapshot} ${first ? first.at - tShown : NaN} ms after it (recorded); ` +
        `E2: ${n} snapshots, ${followed} first seen after that picture; the largest time to the panel drawing its picture or a later one's ${worst} ms (limit ${LIMIT_MS} ms); late: [${late.join(', ')}]; ` +
        `E3: ${between.length} snapshots past the first and before the last drawn while it ran [${between.join(', ')}], ${distinct.length} distinct pictures drawn [${distinct.map((d) => `${d.snapshot}:${d.iso}`).join(', ')}], ${wrong.length} not equal to derive_picture [${wrong.join('; ')}]; ` +
        `E4: ${state}, snapshot ${n - 1} (engine's last ${lastEngine.index}, step ${lastEngine.step}, ${lastEngine.triangles} triangles; drawn ${lastDrawn.snapshot} step ${lastDrawn.step} ${lastDrawn.iso}) shown ${endMs} ms after the client read the end (limit ${LIMIT_MS} ms); ` +
        `E5: panel 1 ${ready1.length} samples drawn, snapshot 0 step ${zero.step} (engine index ${zero.index}, ${zero.triangles} triangles), ${moved1} not at it, ${pastZero} with its picture while panel 0's was past snapshot 0; ` +
        `E6: panel 2 ${ready2.length} samples drawn, ${drawn2} with its picture, ${moved2} not at ${FIXED} snapshot ${fixedN - 1} (engine index ${fixed.index}, step ${fixed.step}, ${fixed.triangles} triangles); ${wrapped} samples with a panel not bare; ${samples.length} samples`,
    );
    // E1
    expect(shownMs).toBeLessThanOrEqual(LIMIT_MS);
    // E2
    expect(late).toEqual([]);
    // E3
    expect(between.length).toBeGreaterThanOrEqual(2);
    expect(wrong).toEqual([]);
    // E4
    expect(endMs).toBeLessThanOrEqual(LIMIT_MS);
    expect(endWrong).toBe(false);
    // E5
    expect(zero.index).toBe(0);
    expect(moved1).toBe(0);
    expect(pastZero).toBeGreaterThanOrEqual(1);
    // E6
    expect(fixed.index).toBe(fixedN - 1);
    expect(drawn2).toBeGreaterThanOrEqual(1);
    expect(moved2).toBe(0);
    expect(wrapped).toBe(0);
  }
});

  // A following field or picture panel finishes the picture it is drawing before it moves to a newer
  // snapshot, on Claude's canvas, driven from the rcfd-mcp binary. The packaged Studio has a copy of the quick-start project
  // open (its reading server is the project's canvas); the test is the MCP client Claude Code would be: it spawns
  // `rcfd-mcp --project <folder>`, starts a run L of cases/cavity-re100.toml on 64 x 64 cells that writes a snapshot every
  // 5 steps (the case's own store interval), far faster than a picture is made, and once the test sees L's first snapshot
  // in the store it shows a view of five panels: 0 the slice of p at y = 0.5 m of L with no snapshot, 1 the field p of L
  // with no snapshot, 2 the slice of L at snapshot 0, 3 the slice of the fixed example run with no snapshot, 4 its field p.
  // The panels are read every 50 ms, all five in one read of the page.
test.describe('F-1148', () => {
  /** Snapshots written per picture drawn while L ran, at least. */
  const FASTER = 2;
  /** The live run L of the registration: 4096 cells, a snapshot every 5 steps, 2000 steps, not cut short by convergence. */
  const LIVE_SET = ['mesh.nx=64', 'mesh.ny=64', 'output.store_interval=5', 'solver.tolerance_u=1e-12', 'solver.tolerance_p=1e-12'];
  const LIVE_STEPS = 2000;
  /** The picture of panels 0, 2 and 3: the slice of p at y = 0.5 m, in the view and in derive_picture. */
  const SLICE = { field: 'p', picture: 'slice', axis: 'y', at: 0.5 };
  const DERIVE = { kind: 'slice', field: 'p', axis: 'y', at: 0.5 };

  /** The engine's slice of a run's snapshot (default the last): its snapshot index, step and triangles. */
  async function derived(run: string, snapshot?: number): Promise<{ index: number; step: number; triangles: number }> {
    const args: Record<string, unknown> = { run, ...DERIVE };
    if (snapshot !== undefined) args['snapshot'] = snapshot;
    const r = await client!.ok('derive_picture', args);
    const s = r['snapshot'] as { index: number; step: number };
    return { index: s.index, step: s.step, triangles: r['triangles'] as number };
  }

  /** One panel in a sample: its (first) field view's frame, the number of field views and whether it is wrapped. */
  type Shown = { ready: boolean; snapshot: string | null; step: string | null; slice: string | null; range: string | null; views: number; direct: number; wrapped: boolean };

  /** The five panels now, in one read of the page (run in the page). */
  function panelsNow(): Shown[] {
    const out: Shown[] = [];
    for (let i = 0; i < 5; i++) {
      const p = document.querySelector(`[data-canvas-panel="${i}"]`);
      const f = p?.querySelector('.fv-frame');
      out.push({
        ready: !!f?.hasAttribute('data-ready'),
        snapshot: f?.getAttribute('data-snapshot') ?? null,
        step: f?.getAttribute('data-step') ?? null,
        slice: f?.getAttribute('data-slice') ?? null,
        range: f?.getAttribute('data-range') ?? null,
        views: p ? p.querySelectorAll('section.fv').length : 0,
        direct: p ? p.querySelectorAll(':scope > section.fv').length : 0,
        wrapped: !!p?.querySelector('.cv-follow'),
      });
    }
    return out;
  }

  /** Panel 0, 2 or 3 shows a picture: its field drawn and the engine's slice of its snapshot drawn. */
  const pictured = (x: Shown) => x.ready && x.snapshot !== null && x.slice !== null;
  /** Panel 1 or 4 shows a picture: its field drawn. */
  const fielded = (x: Shown) => x.ready && x.snapshot !== null;

  test('S1, E1 to E6: following panels of a run faster than its pictures show a complete picture in every sample, the last snapshot at the end', async () => {
    test.setTimeout(300_000);
    const fixed = await derived(FIXED);
    const fixedField = await summary(FIXED);
    const fixedN = runSnapshots(FIXED);
    const started = await client!.ok('start_run', { case: RE100, max_steps: LIVE_STEPS, set: LIVE_SET, reason: 'F-1148 e2e: a live run faster than its pictures' });
    const live = started['run'] as string;
    // the store, as the test reads it every 50 ms from here to the end
    const seenAt: number[] = []; // seenAt[k]: when the test first saw snapshot k in the store
    let sampling = true;
    const storeLoop = (async () => {
      while (sampling) {
        const n = runSnapshots(live);
        const now = Date.now();
        while (seenAt.length < n) seenAt.push(now);
        await new Promise((r) => setTimeout(r, 50));
      }
    })();
    const samples: { at: number; f: Shown[] }[] = [];
    let panelLoop: Promise<void> = Promise.resolve();
    let shownMs = 0;
    let tShown = 0;
    let tEnd = 0;
    let endMs = 0;
    let state = '';
    let n = 0;
    let lastField = { index: -1, step: 0, range: '' };
    try {
      // L's first snapshot in the store: the engine refuses a picture panel of a run whose store holds none
      const t = Date.now();
      while (seenAt.length === 0) {
        if (Date.now() - t > 120_000) throw new Error(`${live}: no snapshot in its store in 120 s`);
        await new Promise((r) => setTimeout(r, 50));
      }
      const view = {
        version: 1,
        title: 'Following a fast run',
        layout: { columns: 3 },
        panels: [
          { kind: 'picture', run: live, ...SLICE },
          { kind: 'field', run: live, field: 'p' },
          { kind: 'picture', run: live, snapshot: 0, ...SLICE },
          { kind: 'picture', run: FIXED, ...SLICE },
          { kind: 'field', run: FIXED, field: 'p' },
        ],
      };
      const r = await client!.ok('show_view', { view, reason: 'F-1148 e2e' });
      tShown = Date.now();
      const id = String(r['id']);
      expect(r['studios']).toBe(1);
      await page.waitForFunction((v) => document.querySelector('[data-canvas-view]')?.getAttribute('data-canvas-view') === v && document.querySelector('[data-canvas-view]')?.getAttribute('data-panels') === '5', id, { polling: 10, timeout: 30_000 });
      shownMs = Date.now() - tShown;
      // S1, E2, E3, E5, E6: the five panels every 50 ms until 1.6 s after E4
      panelLoop = (async () => {
        while (sampling) {
          const f = await page.evaluate(panelsNow).catch(() => null);
          if (f) samples.push({ at: Date.now(), f });
          await new Promise((r) => setTimeout(r, 50));
        }
      })();
      for (let i = 0; i < 20; i++) {
        const w = await client!.ok('wait_run', { run: live, timeout_s: 60 });
        state = w['state'] as string;
        if (w['terminal'] === true) break;
      }
      tEnd = Date.now();
      n = runSnapshots(live);
      lastField = await summary(live);
      // E4: the end, from the client's reading of it: panels 0 and 1 at L's last snapshot, panel 0 with its picture
      await page.waitForFunction(
        (a) => {
          const f0 = document.querySelector('[data-canvas-panel="0"] .fv-frame');
          const f1 = document.querySelector('[data-canvas-panel="1"] .fv-frame');
          return (
            !!f0?.hasAttribute('data-ready') &&
            f0.getAttribute('data-snapshot') === String(a.k) &&
            f0.hasAttribute('data-slice') &&
            !!f1?.hasAttribute('data-ready') &&
            f1.getAttribute('data-snapshot') === String(a.k) &&
            f1.getAttribute('data-step') === String(a.step) &&
            f1.getAttribute('data-range') === a.range
          );
        },
        { k: n - 1, step: lastField.step, range: lastField.range },
        { polling: 10, timeout: 30_000 },
      );
      endMs = Date.now() - tEnd;
      // what E4's wait saw is a sample
      samples.push({ at: Date.now(), f: await page.evaluate(panelsNow) });
      // E2, E5, E6: 1.6 s after E4
      await page.waitForTimeout(LIMIT_MS);
      samples.push({ at: Date.now(), f: await page.evaluate(panelsNow) });
    } finally {
      sampling = false;
      await storeLoop;
      await panelLoop;
    }
    const atEnd = samples[samples.length - 2]!.f;
    // E2: panels 0 and 1, every sample from the panel's first complete one
    const gaps = (i: number, ok: (x: Shown) => boolean) => {
      const first = samples.findIndex((s) => ok(s.f[i]!));
      const after = first < 0 ? [] : samples.slice(first);
      return { first: first < 0 ? null : samples[first]!, total: after.length, missed: after.filter((s) => !ok(s.f[i]!)).length, two: after.filter((s) => s.f[i]!.views === 2).length };
    };
    const g0 = gaps(0, pictured);
    const g1 = gaps(1, fielded);
    // S1: snapshots L wrote, and distinct pictures panel 0 drew, from panel 0's first picture to the client reading the end
    const from = g0.first?.at ?? Infinity;
    const written = seenAt.filter((at) => at >= from && at <= tEnd).length;
    const drawn0 = samples.filter((s) => pictured(s.f[0]!)).map((s) => ({ at: s.at, snapshot: Number(s.f[0]!.snapshot), step: s.f[0]!.step, slice: s.f[0]!.slice! }));
    const pictures = new Set(drawn0.filter((d) => d.at >= from && d.at <= tEnd).map((d) => d.snapshot)).size;
    const faster = pictures > 0 ? written / pictures : 0;
    // E3: every distinct picture of panel 0 equal to derive_picture's, every snapshot of panel 1 equal to field_summary's
    const distinct0 = [...new Map(drawn0.map((d) => [`${d.snapshot}/${d.step}/${d.slice}`, d])).values()];
    const wrong: string[] = [];
    for (const d of distinct0) {
      const e = await derived(live, d.snapshot);
      if (e.index !== d.snapshot || String(e.step) !== d.step || String(e.triangles) !== d.slice) wrong.push(`panel 0 snapshot ${d.snapshot} step ${d.step}: drawn ${d.slice} triangles, engine index ${e.index} step ${e.step} ${e.triangles}`);
    }
    const drawn1 = samples.filter((s) => fielded(s.f[1]!)).map((s) => ({ at: s.at, snapshot: Number(s.f[1]!.snapshot), step: s.f[1]!.step!, range: s.f[1]!.range }));
    const distinct1 = [...new Map(drawn1.map((d) => [`${d.snapshot}/${d.step}/${d.range}`, d])).values()];
    for (const d of distinct1) {
      const e = await summary(live, Number(d.step));
      if (e.index !== d.snapshot || e.range !== d.range) wrong.push(`panel 1 snapshot ${d.snapshot} step ${d.step}: drawn ${d.range}, engine index ${e.index} ${e.range}`);
    }
    const between = (drawn: { at: number; snapshot: number }[]) => {
      const first = drawn[0];
      return [...new Set(drawn.filter((d) => first && d.at < tEnd && d.snapshot > first.snapshot && d.snapshot < n - 1).map((d) => d.snapshot))];
    };
    const between0 = between(drawn0);
    const between1 = between(drawn1);
    // E4: the last snapshot's picture as derive_picture gives it, and that snapshot the store's last
    const lastEngine = await derived(live);
    const endWrong =
      lastEngine.index !== n - 1 ||
      lastField.index !== n - 1 ||
      atEnd[0]!.snapshot !== String(n - 1) ||
      atEnd[0]!.step !== String(lastEngine.step) ||
      atEnd[0]!.slice !== String(lastEngine.triangles) ||
      atEnd[1]!.snapshot !== String(n - 1) ||
      atEnd[1]!.range !== lastField.range;
    // E5: panel 2 at snapshot 0 in every drawn sample, its picture as the engine gives snapshot 0, one field view
    const zero = await derived(live, 0);
    const ready2 = samples.filter((s) => s.f[2]!.ready);
    const moved2 = ready2.filter((s) => s.f[2]!.snapshot !== '0' || s.f[2]!.step !== String(zero.step) || (s.f[2]!.slice !== null && s.f[2]!.slice !== String(zero.triangles))).length;
    const pastZero = samples.filter((s) => pictured(s.f[2]!) && pictured(s.f[0]!) && Number(s.f[0]!.snapshot) > 0).length;
    // E6: panels 3 and 4 at the fixed run's last snapshot as the engine gives it; panels 2 to 4 one field view each;
    // no panel wrapped, each field view a direct child of its panel
    const ready3 = samples.filter((s) => s.f[3]!.ready);
    const pictured3 = samples.filter((s) => pictured(s.f[3]!)).length;
    const moved3 = ready3.filter((s) => s.f[3]!.snapshot !== String(fixedN - 1) || s.f[3]!.step !== String(fixed.step) || (s.f[3]!.slice !== null && s.f[3]!.slice !== String(fixed.triangles))).length;
    const ready4 = samples.filter((s) => s.f[4]!.ready);
    const moved4 = ready4.filter((s) => s.f[4]!.snapshot !== String(fixedN - 1) || s.f[4]!.step !== String(fixedField.step) || s.f[4]!.range !== fixedField.range).length;
    const notOne = samples.filter((s) => [2, 3, 4].some((i) => s.f[i]!.ready && (s.f[i]!.views !== 1 || s.f[i]!.direct !== 1))).length;
    const wrapped = samples.filter((s) => s.f.some((x) => x.ready && (x.wrapped || x.direct !== x.views || x.views > 2))).length;
    console.log(
      `S1: ${live}; ${written} snapshots written and ${pictures} distinct pictures drawn by panel 0 from its first picture to the end, ${faster.toFixed(2)} snapshots per picture (limit at least ${FASTER}); ` +
        `E1: the view shown ${shownMs} ms after show_view's result (limit ${LIMIT_MS} ms); panel 0's first picture (snapshot ${g0.first?.f[0]!.snapshot}) ${g0.first ? g0.first.at - tShown : NaN} ms, panel 1's (snapshot ${g1.first?.f[1]!.snapshot}) ${g1.first ? g1.first.at - tShown : NaN} ms after it (recorded); ` +
        `E2: panel 0 ${g0.missed} of ${g0.total} samples from its first picture without a complete picture, panel 1 ${g1.missed} of ${g1.total} (limit 0 each); samples with two field views: panel 0 ${g0.two}, panel 1 ${g1.two}; ` +
        `E3: panel 0 ${distinct0.length} distinct pictures [${distinct0.map((d) => d.snapshot).join(', ')}], ${between0.length} past the first and before the last while L ran; panel 1 ${distinct1.length} distinct [${distinct1.map((d) => d.snapshot).join(', ')}], ${between1.length} between; ${wrong.length} not equal to the engine [${wrong.join('; ')}]; ` +
        `E4: ${state}, ${n} snapshots, the last (engine's ${lastEngine.index}, step ${lastEngine.step}, ${lastEngine.triangles} triangles; field_summary index ${lastField.index}, range ${lastField.range}) shown ${endMs} ms after the client read the end (limit ${LIMIT_MS} ms); drawn ${atEnd[0]!.snapshot} step ${atEnd[0]!.step} ${atEnd[0]!.slice} and ${atEnd[1]!.snapshot} ${atEnd[1]!.range}; ` +
        `E5: panel 2 ${ready2.length} samples drawn, snapshot 0 step ${zero.step} (engine index ${zero.index}, ${zero.triangles} triangles), ${moved2} not at it, ${pastZero} with its picture while panel 0's was past snapshot 0; ` +
        `E6: panel 3 ${ready3.length} drawn, ${pictured3} with its picture, ${moved3} not at ${FIXED} snapshot ${fixedN - 1} (engine index ${fixed.index}, step ${fixed.step}, ${fixed.triangles} triangles); panel 4 ${ready4.length} drawn, ${moved4} not at it (field_summary index ${fixedField.index}, step ${fixedField.step}, range ${fixedField.range}); ` +
        `${notOne} samples with panel 2, 3 or 4 not holding one field view; ${wrapped} samples with a panel wrapped; ${samples.length} samples`,
    );
    // S1
    expect(faster).toBeGreaterThanOrEqual(FASTER);
    // E1
    expect(shownMs).toBeLessThanOrEqual(LIMIT_MS);
    // E2
    expect(g0.first).not.toBeNull();
    expect(g1.first).not.toBeNull();
    expect(g0.missed).toBe(0);
    expect(g1.missed).toBe(0);
    // E3
    expect(wrong).toEqual([]);
    expect(between0.length).toBeGreaterThanOrEqual(2);
    expect(between1.length).toBeGreaterThanOrEqual(2);
    // E4
    expect(endMs).toBeLessThanOrEqual(LIMIT_MS);
    expect(endWrong).toBe(false);
    // E5
    expect(zero.index).toBe(0);
    expect(ready2.length).toBeGreaterThanOrEqual(1);
    expect(moved2).toBe(0);
    expect(pastZero).toBeGreaterThanOrEqual(1);
    // E6
    expect(fixed.index).toBe(fixedN - 1);
    expect(fixedField.index).toBe(fixedN - 1);
    expect(pictured3).toBeGreaterThanOrEqual(1);
    expect(moved3).toBe(0);
    expect(ready4.length).toBeGreaterThanOrEqual(1);
    expect(moved4).toBe(0);
    expect(notOne).toBe(0);
    expect(wrapped).toBe(0);
  });
});

  // The two field views of a following panel share one camera, on Claude's canvas, driven
  // from the rcfd-mcp binary. The packaged Studio has a copy of the quick-start project open (its reading server is the
  // project's canvas); the test is the MCP client Claude Code would be: it spawns `rcfd-mcp --project <folder>`, starts a
  // run L of cases/cavity-re100.toml on 64 x 64 cells that writes a snapshot every 5 steps for 4000 steps, and once the
  // test sees L's first snapshot in the store it shows a view of five panels: 0 the slice of p at y = 0.5 m of L with no
  // snapshot, 1 the field p of L with no snapshot, 2 the slice of the fixed example run with no snapshot, 3 its field p
  // with no snapshot, 4 the field p of L at snapshot 0. Once panels 0 and 1 show a picture and hold their second view,
  // the test moves panel 0's camera with the pointer (the wheel zooms, the middle button pans: the cavity is 2D, so its
  // view pans and zooms only) and panel 1's from the keyboard (+ zooms, the arrows pan). The panels
  // are read every 50 ms, all five in one read of the page, the camera from the shown view's canvas (data-camera-*).
test.describe('F-1150', () => {
  /** Swaps of each moved panel's two views seen after its move, at least. */
  const SWAPS = 5;
  /** The live run L of the registration: 4096 cells, a snapshot every 5 steps, 4000 steps, not cut short by convergence. */
  const LIVE_SET = ['mesh.nx=64', 'mesh.ny=64', 'output.store_interval=5', 'solver.max_iterations=4000', 'solver.tolerance_u=1e-12', 'solver.tolerance_p=1e-12'];
  const LIVE_STEPS = 4000;
  /** The picture of panels 0 and 2: the slice of p at y = 0.5 m. */
  const SLICE = { field: 'p', picture: 'slice', axis: 'y', at: 0.5 };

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

  /** A move of one panel's camera: when it was read, the camera before and after it, and what the panel showed then. */
  type Move = { at: number; before: Shown; after: Shown; storeAt: number; live: boolean };

  test('S1, E1 to E3: a camera moved in a following panel of a live run is kept across every swap of its two views', async () => {
    test.setTimeout(300_000);
    const fixedN = runSnapshots(FIXED);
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
      while (runSnapshots(live) === 0) {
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
      const now = async () => (await page.evaluate(panelsNow));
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
        moves.push({ at: Date.now(), before, after, storeAt: runSnapshots(live), live: !ended });
      }
      // panel 1: the keyboard, in its shown view: + twice (zoom), the right and up arrows (pan)
      {
        const before = (await now())[1]!;
        await page.locator('[data-canvas-panel="1"] .fv-frame').first().focus();
        for (const k of ['+', '+', 'ArrowRight', 'ArrowUp']) await page.keyboard.press(k);
        const after = (await now())[1]!;
        moves.push({ at: Date.now(), before, after, storeAt: runSnapshots(live), live: !ended });
      }
      await waited;
      n = runSnapshots(live);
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
});
