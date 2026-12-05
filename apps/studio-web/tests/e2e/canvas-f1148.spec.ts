// F-1148 (ADR 1049): a following field or picture panel finishes the picture it is drawing before it moves to a newer
// snapshot, on Claude's canvas, driven from the rcfd-mcp binary. The packaged Studio has a copy of the quick-start project
// open (its reading server is the project's canvas); the test is the MCP client Claude Code would be: it spawns
// `rcfd-mcp --project <folder>`, starts a run L of cases/cavity-re100.toml on 64 x 64 cells that writes a snapshot every
// 5 steps (the case's own store interval), far faster than a picture is made, and once the test sees L's first snapshot
// in the store it shows a view of five panels: 0 the slice of p at y = 0.5 m of L with no snapshot, 1 the field p of L
// with no snapshot, 2 the slice of L at snapshot 0, 3 the slice of the fixed example run with no snapshot, 4 its field p.
// The panels are read every 50 ms, all five in one read of the page.
//
// - S1 (set-up): L wrote at least two snapshots for each picture panel 0 drew while L ran (snapshots come faster than
//   a picture is made); otherwise the run does not decide E2.
// - E1: the view is shown within 1.6 s of show_view's result (the time of each panel's first picture recorded).
// - E2: from its first complete sample on, panels 0 and 1 show a complete picture in every sample: panel 0 its field
//   drawn and the engine's slice of the shown snapshot drawn (data-ready, data-snapshot, data-slice), panel 1 its field
//   drawn (data-ready, data-snapshot).
// - E3: each distinct picture panel 0 drew is derive_picture's of its snapshot, each snapshot panel 1 drew field_summary's;
//   each panel drew at least two snapshots past its first and before L's last while L ran.
// - E4: within 1.6 s of the client reading L's end, panels 0 and 1 show L's last snapshot as the engine gives it.
// - E5: panel 2 keeps snapshot 0 and its picture in every sample, holding one field view.
// - E6: panels 3 and 4 show the fixed run's last snapshot as the engine gives it in every sample, each holding one field
//   view; no panel has a wrapper (the field views are the panels' direct children, as F-984 and F-1008 drew them).
//
// Every time limit is 4 periods of the Studio's feed poll (FEED_POLL_MS 400 ms): ADR 0188 C3-St, as ADR 1031 D2 and ADR
// 1043 D2 take it. The runner start_run starts is ended in afterAll (ADR 0828). Needs rcfd-mcp, with rcfd-runner and
// rcfd beside it (tests/support/project.ts); without rcfd-mcp the tests are skipped.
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

/** ADR 1049: 4 periods of the Studio's feed poll. */
const LIMIT_MS = 4 * FEED_POLL_MS;
/** ADR 1049 S1: snapshots written per picture drawn while L ran, at least. */
const FASTER = 2;
const RE100 = 'cases/cavity-re100.toml';
const FIXED = 'r-20261028T152641-f8c2';
/** The live run L of the registration: 4096 cells, a snapshot every 5 steps, 2000 steps, not cut short by convergence. */
const LIVE_SET = ['mesh.nx=64', 'mesh.ny=64', 'output.store_interval=5', 'solver.tolerance_u=1e-12', 'solver.tolerance_p=1e-12'];
const LIVE_STEPS = 2000;
/** The picture of panels 0, 2 and 3: the slice of p at y = 0.5 m (ADR 1043 amendment 2), in the view and in derive_picture. */
const SLICE = { field: 'p', picture: 'slice', axis: 'y', at: 0.5 };
const DERIVE = { kind: 'slice', field: 'p', axis: 'y', at: 0.5 };

let dir = '';
let quick = '';
let studio: Studio;
let page: Page;
let client: McpClient | null = null;

/** A minimal MCP client over stdio (as in canvas-f1146.spec.ts): the part of Claude Code this test stands in for. */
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

/** The engine's slice of a run's snapshot (default the last): its snapshot index, step and triangles. */
async function derived(run: string, snapshot?: number): Promise<{ index: number; step: number; triangles: number }> {
  const args: Record<string, unknown> = { run, ...DERIVE };
  if (snapshot !== undefined) args['snapshot'] = snapshot;
  const r = await client!.ok('derive_picture', args);
  const s = r['snapshot'] as { index: number; step: number };
  return { index: s.index, step: s.step, triangles: r['triangles'] as number };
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

test.beforeAll(async () => {
  dir = await scratch('canvas-f1148');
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

test('S1, E1 to E6: following panels of a run faster than its pictures show a complete picture in every sample, the last snapshot at the end', async () => {
  test.setTimeout(300_000);
  const fixed = await derived(FIXED);
  const fixedField = await summary(FIXED);
  const fixedN = storeCount(FIXED);
  const started = await client!.ok('start_run', { case: RE100, max_steps: LIVE_STEPS, set: LIVE_SET, reason: 'F-1148 e2e: a live run faster than its pictures' });
  const live = started['run'] as string;
  // the store, as the test reads it every 50 ms from here to the end
  const seenAt: number[] = []; // seenAt[k]: when the test first saw snapshot k in the store
  let sampling = true;
  const storeLoop = (async () => {
    while (sampling) {
      const n = storeCount(live);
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
    n = storeCount(live);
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
    // what E4's wait saw is a sample (no earlier than the drawing; ADR 0859 amendment 2)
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
