// F-986 (ADR 0859, amendments 1 and 2): the corrected e2e: canvas-f986.spec.ts with the plot count read series by
// series (read_residuals of all of a live run's series is over the engine's size budget), and the moment E9's wait
// answers taken as a sample of E7 (the drawing of the run's last snapshot, which the 50 ms samples can miss). Plot and field panels that follow a case's newest run and a live run's snapshot, on Claude's
// canvas, driven from the rcfd-mcp binary. The packaged Studio has a copy of the quick-start project open (its reading
// server is the project's canvas); the test is the MCP client Claude Code would be: it spawns `rcfd-mcp --project
// <folder>`, shows a view of a field and a plot panel of cases/cavity-re100.toml and the same two panels of its run,
// then starts a run of the case that writes snapshots, and reads each change in the open Studio.
//
// - E5: the view is shown within 1.6 s; the field panels show the fixed run's last snapshot (step and range equal to
//   the engine's field_summary), the plot panels its residuals (the count of drawn samples equal to read_residuals').
// - E6: start_run: within 1.6 s the field and the plot panel of the case follow the new run.
// - E7: while it runs, every snapshot of its store is drawn (that one or a later) within 1.6 s of the test first
//   seeing it in the store (its own read of store.rts every 50 ms).
// - E8: at least two snapshots before the last are drawn while it runs, each with the engine's step and range.
// - E9: within 1.6 s of the client reading the run's end, its last snapshot and its residuals as the engine gives them;
//   the panels of the fixed run unchanged.
// - E10: a field panel of a case with a snapshot is refused at panels[0].snapshot; the shown view stays.
//
// Every limit is 4 periods of the Studio's feed poll (FEED_POLL_MS 400 ms): ADR 0188 C3-St, as ADR 0807 D4 and ADR
// 0859 D3 register it. The runner start_run starts is ended in afterAll (ADR 0828). Needs rcfd-mcp, with rcfd-runner
// and rcfd beside it (tests/support/project.ts); without rcfd-mcp the tests are skipped.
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

/** ADR 0859 D3: 4 periods of the Studio's feed poll. */
const LIMIT_MS = 4 * FEED_POLL_MS;
const RE100 = 'cases/cavity-re100.toml';
const FIXED = 'r-20261028T152641-f8c2';
const VIEW = {
  version: 1,
  title: 'Following the cavity',
  layout: { columns: 2 },
  panels: [
    { kind: 'field', case: RE100, field: 'p' },
    { kind: 'plot', case: RE100 },
    { kind: 'field', run: FIXED, field: 'p' },
    { kind: 'plot', run: FIXED },
  ],
};
/** The live run L of the registration: 4096 cells, a snapshot every 40 steps, 400 steps, not cut short by convergence. */
const LIVE_SET = ['mesh.nx=64', 'mesh.ny=64', 'output.store_interval=40', 'solver.tolerance_u=1e-12', 'solver.tolerance_p=1e-12'];

let dir = '';
let quick = '';
let studio: Studio;
let page: Page;
let client: McpClient | null = null;
let viewId = '';
let live = '';
let fixedField = { snapshot: '', range: '' };
let fixedDrawn = '';

/** A minimal MCP client over stdio (as in canvas-f979-a1.spec.ts): the part of Claude Code this test stands in for. */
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
  /** The error of a refused call (null when it was not refused). */
  async refused(name: string, args: Record<string, unknown>): Promise<Record<string, unknown> | null> {
    const m = await this.request('tools/call', { name, arguments: args });
    const r = m['result'] as { isError?: boolean; structuredContent?: { error?: Record<string, unknown> } } | undefined;
    return r?.isError ? (r.structuredContent?.error ?? {}) : null;
  }
  close(): void {
    this.child.stdin.end();
    if (this.child.pid) killPid(this.child.pid);
  }
}

/**
 * ADR 0859 (amendment 1): the plot count of a run, the samples with a finite value above 0 of its residuals.* series,
 * each read on its own as the Studio's readRunSeries reads them (the names first, two samples each).
 */
async function plotCount(run: string): Promise<number> {
  const names = Object.keys((await client!.ok('read_residuals', { run, max_points: 2 }))['series'] as Record<string, unknown>);
  let n = 0;
  for (const k of names.filter((x) => x.startsWith('residuals.'))) {
    const r = await client!.ok('read_residuals', { run, names: [k], max_points: 800 });
    const s = (r['series'] as Record<string, { y: (number | null)[] }>)[k]!;
    for (const y of s.y) if (typeof y === 'number' && Number.isFinite(y) && y > 0) n++;
  }
  return n;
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

/** What a field panel shows now (run in the page). */
function fieldOf(i: number): { run: string | null; ready: boolean; snapshot: string | null; step: string | null; range: string | null } {
  const p = document.querySelector(`[data-canvas-panel="${i}"]`);
  const f = p?.querySelector('.fv-frame');
  return {
    run: p?.querySelector('.cv-follow')?.getAttribute('data-follow-run') ?? null,
    ready: !!f?.hasAttribute('data-ready'),
    snapshot: f?.getAttribute('data-snapshot') ?? null,
    step: f?.getAttribute('data-step') ?? null,
    range: f?.getAttribute('data-range') ?? null,
  };
}

const field = (i: number) => page.evaluate(fieldOf, i);

test.beforeAll(async () => {
  dir = await scratch('canvas-f986-a2');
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

test('E5: the view of a case is shown within 1.6 s, its field and plot those of its newest run as the engine gives them', async () => {
  const sum = await summary(FIXED);
  const count = await plotCount(FIXED);
  const n = storeCount(FIXED);
  const r = await client!.ok('show_view', { view: VIEW, reason: 'F-986 e2e' });
  const t0 = Date.now();
  viewId = String(r['id']);
  expect(r['studios']).toBe(1);
  await page.waitForFunction((id) => document.querySelector('[data-canvas-view]')?.getAttribute('data-canvas-view') === id && document.querySelector('[data-canvas-view]')?.getAttribute('data-panels') === '4', viewId, { polling: 10, timeout: 30_000 });
  const shownMs = Date.now() - t0;
  await page.waitForFunction(
    (a) => {
      const f = (i: number) => document.querySelector(`[data-canvas-panel="${i}"] .fv-frame`);
      const s = (i: number) => document.querySelector(`[data-canvas-panel="${i}"] .cv-series`);
      const fieldOk = (i: number) => {
        const e = f(i);
        return !!e && e.hasAttribute('data-ready') && e.getAttribute('data-snapshot') === String(a.n - 1) && e.getAttribute('data-step') === String(a.step) && e.getAttribute('data-range') === a.range;
      };
      const plotOk = (i: number) => s(i)?.getAttribute('data-run') === a.run && s(i)?.querySelector('.plot-frame')?.getAttribute('data-drawn') === String(a.count);
      return document.querySelector('[data-canvas-panel="0"] .cv-follow')?.getAttribute('data-follow-run') === a.run && fieldOk(0) && fieldOk(2) && plotOk(1) && plotOk(3);
    },
    { run: FIXED, n, step: sum.step, range: sum.range, count },
    { polling: 10, timeout: 30_000 },
  );
  const drawnMs = Date.now() - t0;
  console.log(`E5: view ${viewId} shown ${shownMs} ms after the tool's result (limit ${LIMIT_MS} ms); ${FIXED} snapshot ${n - 1} (step ${sum.step}, range ${sum.range}) and ${count} residual samples drawn ${drawnMs} ms after it (recorded)`);
  expect(sum.index).toBe(n - 1);
  const f2 = await field(2);
  fixedField = { snapshot: f2.snapshot ?? '', range: f2.range ?? '' };
  fixedDrawn = (await page.locator('[data-canvas-panel="3"] .plot-frame').getAttribute('data-drawn')) ?? '';
  expect(shownMs).toBeLessThanOrEqual(LIMIT_MS);
});

test('E6 to E9: a run started by an MCP client is followed within 1.6 s, each snapshot as it is written, its end as the engine gives it', async () => {
  const started = await client!.ok('start_run', { case: RE100, max_steps: 400, set: LIVE_SET, reason: 'F-986 e2e: a live run of the cavity' });
  const t0 = Date.now();
  live = started['run'] as string;
  // E6: the field and the plot panel of the case follow the new run
  await page.waitForFunction(
    (id) => document.querySelector('[data-canvas-panel="0"] .cv-follow')?.getAttribute('data-follow-run') === id && document.querySelector('[data-canvas-panel="1"] .cv-series')?.getAttribute('data-run') === id,
    live,
    { polling: 10, timeout: 30_000 },
  );
  const followMs = Date.now() - t0;
  console.log(`E6: the panels of the case follow ${live} ${followMs} ms after start_run's result (limit ${LIMIT_MS} ms)`);
  // E7, E8: the store as the test reads it, and the panel, each every 50 ms, until E9 has its answer
  const seenAt: number[] = []; // seenAt[k]: when the test first saw snapshot k in the store
  const drawn: { at: number; snapshot: number; step: string; range: string }[] = [];
  let sampling = true;
  const storeLoop = (async () => {
    while (sampling) {
      const n = storeCount(live);
      const now = Date.now();
      while (seenAt.length < n) seenAt.push(now);
      await new Promise((r) => setTimeout(r, 50));
    }
  })();
  const panelLoop = (async () => {
    while (sampling) {
      const f = await field(0).catch(() => null);
      if (f && f.run === live && f.ready && f.snapshot !== null && f.step !== null && f.range !== null) drawn.push({ at: Date.now(), snapshot: Number(f.snapshot), step: f.step, range: f.range });
      await new Promise((r) => setTimeout(r, 50));
    }
  })();
  let state = '';
  let tEnd = 0;
  let endMs = 0;
  let last = { index: -1, step: 0, range: '' };
  let count = 0;
  let n = 0;
  try {
    for (let i = 0; i < 20; i++) {
      const w = await client!.ok('wait_run', { run: live, timeout_s: 60 });
      state = w['state'] as string;
      if (w['terminal'] === true) break;
    }
    tEnd = Date.now();
    n = storeCount(live);
    last = await summary(live);
    count = await plotCount(live);
    // E9: the end, from the client's reading of it
    await page.waitForFunction(
      (a) => {
        const f = document.querySelector('[data-canvas-panel="0"] .fv-frame');
        const s = document.querySelector('[data-canvas-panel="1"] .cv-series');
        return (
          document.querySelector('[data-canvas-panel="0"] .cv-follow')?.getAttribute('data-follow-run') === a.run &&
          !!f?.hasAttribute('data-ready') &&
          f.getAttribute('data-snapshot') === String(a.index) &&
          f.getAttribute('data-step') === String(a.step) &&
          f.getAttribute('data-range') === a.range &&
          s?.getAttribute('data-run') === a.run &&
          s.getAttribute('data-state') === a.state &&
          s.querySelector('.plot-frame')?.getAttribute('data-drawn') === String(a.count)
        );
      },
      { run: live, index: last.index, step: last.step, range: last.range, state, count },
      { polling: 10, timeout: 30_000 },
    );
    endMs = Date.now() - tEnd;
    // ADR 0859 amendment 2: what E9's wait saw, the last snapshot drawn, is a sample of E7 (no earlier than the drawing)
    drawn.push({ at: Date.now(), snapshot: last.index, step: String(last.step), range: last.range });
  } finally {
    sampling = false;
    await storeLoop;
    await panelLoop;
  }
  // E7: every snapshot k of the store, drawn (k or a later one) within the limit of the test first seeing it
  const late: string[] = [];
  let worst = 0;
  for (let k = 0; k < n; k++) {
    const p = drawn.find((d) => d.snapshot >= k);
    const ms = p && seenAt[k] !== undefined ? Math.max(0, p.at - seenAt[k]!) : Infinity;
    worst = Math.max(worst, ms);
    if (!(ms <= LIMIT_MS)) late.push(`${k}: ${ms} ms`);
  }
  // E8: the snapshots drawn while it ran, each with the engine's step and range
  const distinct = [...new Map(drawn.map((d) => [d.snapshot, d])).values()];
  const before = [...new Set(drawn.filter((d) => d.at < tEnd && d.snapshot < n - 1).map((d) => d.snapshot))];
  const wrong: string[] = [];
  for (const d of distinct) {
    const s = await summary(live, Number(d.step));
    if (s.index !== d.snapshot || s.range !== d.range) wrong.push(`snapshot ${d.snapshot} step ${d.step}: drawn ${d.range}, engine index ${s.index} ${s.range}`);
  }
  // the controls: the panels of the fixed run
  const f2 = await field(2);
  const d3 = await page.locator('[data-canvas-panel="3"] .plot-frame').getAttribute('data-drawn');
  console.log(
    `E7: ${n} snapshots of ${live}; the largest time from the test seeing one in the store to the panel drawing it or a later one ${worst} ms (limit ${LIMIT_MS} ms); late: [${late.join(', ')}]; ` +
      `E8: ${before.length} snapshots before the last drawn while it ran [${before.join(', ')}], ${distinct.length} distinct drawn, ${wrong.length} not equal to field_summary [${wrong.join('; ')}]; ` +
      `E9: ${state}, snapshot ${last.index} (step ${last.step}, range ${last.range}) and ${count} residual samples shown ${endMs} ms after the client read the end (limit ${LIMIT_MS} ms); ` +
      `controls: panel 2 snapshot ${f2.snapshot} range ${f2.range} (was ${fixedField.snapshot} ${fixedField.range}), panel 3 ${d3} samples (was ${fixedDrawn})`,
  );
  expect(followMs).toBeLessThanOrEqual(LIMIT_MS);
  expect(late).toEqual([]);
  expect(before.length).toBeGreaterThanOrEqual(2);
  expect(wrong).toEqual([]);
  expect(endMs).toBeLessThanOrEqual(LIMIT_MS);
  expect({ snapshot: f2.snapshot, range: f2.range, run: f2.run }).toEqual({ snapshot: fixedField.snapshot, range: fixedField.range, run: null });
  expect(d3).toBe(fixedDrawn);
});

test('E10: a field panel of a case with a snapshot is refused at its key, and the shown view stays', async () => {
  const e = await client!.refused('show_view', { view: { version: 1, panels: [{ kind: 'field', case: RE100, field: 'p', snapshot: 0 }] } });
  console.log(`E10: ${JSON.stringify(e)}`);
  expect(e?.['code']).toBe(1003);
  expect((e?.['data'] as { errors: { key: string }[] }).errors[0]!.key).toBe('panels[0].snapshot');
  await page.waitForTimeout(LIMIT_MS);
  await expect(page.locator('[data-canvas-view]')).toHaveAttribute('data-canvas-view', viewId);
  await expect(page.locator('[data-canvas-view]')).toHaveAttribute('data-panels', '4');
});
