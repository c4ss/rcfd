// F-1008 (ADR 1031): a field panel naming a run and no snapshot follows that run's latest snapshot while it is live, on
// Claude's canvas, driven from the rcfd-mcp binary. The packaged Studio has a copy of the quick-start project open (its
// reading server is the project's canvas); the test is the MCP client Claude Code would be: it spawns `rcfd-mcp
// --project <folder>`, starts a run L of cases/cavity-re100.toml that writes a snapshot every 40 steps, and once the test
// sees L's first snapshot in the store it shows a view of three field panels: 0 L with no snapshot, 1 L at snapshot 0,
// 2 the fixed example run with no snapshot.
//
// - E1: the view is shown within 1.6 s of show_view's result (the time of panel 0's first drawing recorded).
// - E2: every snapshot of L the test first sees in the store after panel 0's first drawing is drawn in panel 0 (it or a
//   later one) within 1.6 s of the test seeing it (its own read of store.rts every 50 ms).
// - E3: at least two snapshots past panel 0's first and before L's last are drawn while L runs, and every snapshot panel
//   0 drew has the engine's step and range (field_summary).
// - E4: within 1.6 s of the client reading L's end, panel 0 shows L's last snapshot as field_summary gives it.
// - E5: panel 1 keeps snapshot 0 (the engine's step and range of it) in every sample, while panel 0 moves past it and
//   1.6 s after E4.
// - E6: panel 2 shows the fixed run's last snapshot as field_summary gives it, the same at the start and the end, and
//   panels 0 to 2 hold the field view alone (no wrapper: the elements F-976 drew).
//
// Every limit is 4 periods of the Studio's feed poll (FEED_POLL_MS 400 ms): ADR 0188 C3-St, as ADR 0805 D5 and ADR 0859
// D3 take it. The runner start_run starts is ended in afterAll (ADR 0828). Needs rcfd-mcp, with rcfd-runner and rcfd
// beside it (tests/support/project.ts); without rcfd-mcp the tests are skipped.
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

/** ADR 1031 D2: 4 periods of the Studio's feed poll. */
const LIMIT_MS = 4 * FEED_POLL_MS;
const RE100 = 'cases/cavity-re100.toml';
const FIXED = 'r-20261028T152641-f8c2';
/** The live run L of the registration: 4096 cells, a snapshot every 40 steps, 600 steps, not cut short by convergence. */
const LIVE_SET = ['mesh.nx=64', 'mesh.ny=64', 'output.store_interval=40', 'solver.tolerance_u=1e-12', 'solver.tolerance_p=1e-12'];
const LIVE_STEPS = 600;

let dir = '';
let quick = '';
let studio: Studio;
let page: Page;
let client: McpClient | null = null;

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

test.beforeAll(async () => {
  dir = await scratch('canvas-f1008');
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

test('E1 to E6: a field panel of a live run with no snapshot follows its snapshots within 1.6 s; one with a snapshot keeps it', async () => {
  test.setTimeout(240_000);
  const fixed = await summary(FIXED);
  const fixedN = storeCount(FIXED);
  const started = await client!.ok('start_run', { case: RE100, max_steps: LIVE_STEPS, set: LIVE_SET, reason: 'F-1008 e2e: a live run of the cavity' });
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
    n = storeCount(live);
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
    // what E4's wait saw, panel 0 at L's last snapshot, is a sample of E2 (no earlier than the drawing; ADR 0859 amendment 2)
    const atEnd = await Promise.all([field(0), field(1), field(2)]);
    samples.push({ at: Date.now(), f: [{ ...atEnd[0]!, ready: true, snapshot: String(last.index), step: String(last.step), range: last.range }, atEnd[1]!, atEnd[2]!] });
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
