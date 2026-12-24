// F-1364 (ADR 1447; G21): the first draw of a line plot does not hold the window while its shader is made.
//
// The task that failed responsiveness.spec.ts on some hosted machines was a plot's first `render()`: three made the
// line's shader in one piece and asked for its link state at once, which makes the page wait until the graphics process
// has compiled it. How long that is depends on the machine, so this test does not measure time. It records what the page
// asks of WebGL: the link state of a line's program (LINK_STATUS, the question that waits) may be asked only after the
// page was told that the program is complete (COMPLETION_STATUS_KHR, the question that does not wait).
//
// The second test makes the compilation fail: the plots are then drawn all the same, and the same picture. The third
// closes the workspace while a line is being compiled: no program is deleted before it is complete (three would ask for
// its state every frame for ever), and nothing asks once it is.
//
// The window has its `navigator.gpu` taken away before the workspace opens, so three draws with WebGL 2 on every machine.
// Needs f447_bench (tests/support/f447.ts) and rcfd-mcp (tests/support/project.ts); skipped, with the reason, without.
import { expect, test, type Page } from '@playwright/test';
import { mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { findBench, generate, NO_BENCH, startBenchServer, type BenchServer } from '../support/f447.js';
import { benchProject, benchRunId } from '../support/longtasks.js';
import { findMcp, mcpPids, NO_MCP, stubDialog } from '../support/project.js';
import { killPid } from '../support/rcfd.js';
import { launchStudio } from '../support/studio.js';

const bench = findBench();
const mcp = findMcp();
test.skip(bench === null, NO_BENCH);
test.skip(mcp === null, NO_MCP);

const RUN = benchRunId('tiny');
let root = '';
let server: BenchServer | null = null;

test.beforeAll(async () => {
  test.setTimeout(300_000);
  root = mkdtempSync(path.join(os.tmpdir(), 'rcfd-f1364-'));
  await generate(bench!, root, ['tiny'], 240_000);
  benchProject(root, ['tiny']);
  server = await startBenchServer(bench!, root);
});

test.afterAll(async () => {
  await server?.stop().catch(() => undefined);
  for (const p of mcpPids(path.join(root, 'project'))) killPid(p);
  if (root) rmSync(root, { recursive: true, force: true, maxRetries: 5 });
});

interface Programs {
  /** Line programs linked, those told complete, and those whose link state was asked for before that. */
  readonly lines: number;
  readonly complete: number;
  readonly waited: number;
  /** Compilations this test made fail. */
  readonly failed: number;
}

/** What `record` does to the question whether a line's program is complete: nothing, throw, or answer no until released. */
type Mode = 'plain' | 'fail' | 'hold';

type Window1364 = Window & { __programs: { line: boolean; complete: boolean; waited: boolean; early: boolean }[]; __failed: number; __hold: boolean; __asked: number };

/** Opens the workspace in a fresh Studio with the record in place, and runs `use` on it. */
async function withWorkspace<T>(name: string, mode: Mode, use: (page: Page) => Promise<T>): Promise<T> {
  const { app, page } = await launchStudio({
    RCFD_STUDIO_MCP: mcp!,
    RCFD_STUDIO_SERVICE: `127.0.0.1:${server!.rpc}`,
    RCFD_STUDIO_DATA_ROOTS: root,
    RCFD_STUDIO_RECENT: path.join(root, `recent-${name}.json`),
    RCFD_STUDIO_STATE_DIR: path.join(root, `state-${name}`),
  });
  try {
    await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
    await expect.poll(() => page.evaluate(() => [innerWidth, innerHeight])).toEqual([1440, 900]);
    await record(page, mode);
    await stubDialog(app, path.join(root, 'project'));
    await page.getByRole('button', { name: 'Open project folder…' }).click();
    await page.getByRole('tab', { name: 'Workspace' }).click({ timeout: 30_000 });
    await expect(page.locator('.ws')).toHaveAttribute('data-run', RUN, { timeout: 30_000 });
    return await use(page);
  } finally {
    await app.close().catch(() => undefined);
    for (const p of mcpPids(path.join(root, 'project'))) killPid(p);
  }
}

/** Waits until both plots are drawn, and returns what was asked and the pictures. */
function openPlots(name: string, mode: Mode): Promise<{ programs: Programs; pictures: Buffer[]; segments: number[] }> {
  return withWorkspace(name, mode, async (page) => {
    const canvases = page.locator('canvas.plot-canvas');
    await expect(canvases).toHaveCount(2, { timeout: 30_000 });
    for (const i of [0, 1]) await expect(canvases.nth(i), 'the plot is drawn').toHaveAttribute('data-segments', /^[1-9]/, { timeout: 30_000 });
    for (const f of await page.locator('.plot-frame').all()) await expect(f).toHaveAttribute('data-backend', 'WebGL2');
    await expect(page.locator('.fv-frame[data-ready]')).toBeVisible({ timeout: 30_000 });
    await page.evaluate(() => new Promise((r) => setTimeout(r, 300)));
    const programs = await page.evaluate(() => {
      const w = window as unknown as Window1364;
      const l = w.__programs.filter((p) => p.line);
      return { lines: l.length, complete: l.filter((p) => p.complete).length, waited: l.filter((p) => p.waited).length, failed: w.__failed };
    });
    const pictures: Buffer[] = [];
    const segments: number[] = [];
    for (const i of [0, 1]) {
      pictures.push(await canvases.nth(i).screenshot());
      segments.push(Number(await canvases.nth(i).getAttribute('data-segments')));
    }
    return { programs, pictures, segments };
  });
}

/** In the page: no WebGPU, and a record of the programs, with `mode` for the lines'. */
function record(page: Page, how: Mode): Promise<void> {
  return page.evaluate((mode) => {
    Object.defineProperty(navigator, 'gpu', { configurable: true, value: undefined });
    const w = window as unknown as Window1364;
    w.__programs = [];
    w.__failed = 0;
    w.__asked = 0;
    w.__hold = mode === 'hold';
    const seen = new WeakMap<WebGLProgram, Window1364['__programs'][number]>();
    const COMPLETION_STATUS_KHR = 0x91b1;
    const proto = WebGL2RenderingContext.prototype;
    const { linkProgram, getProgramParameter, deleteProgram } = proto;
    proto.linkProgram = function (program) {
      linkProgram.call(this, program);
      // the attribute of three's fat lines (LineSegmentsGeometry), which no other program of the page has
      const line = (this.getAttachedShaders(program) ?? []).some((s) => (this.getShaderSource(s) ?? '').includes('instanceStart'));
      const s = { line, complete: false, waited: false, early: false };
      seen.set(program, s);
      w.__programs.push(s);
    };
    proto.getProgramParameter = function (program, name) {
      const s = seen.get(program);
      if (name === COMPLETION_STATUS_KHR && s?.line) {
        w.__asked++;
        if (mode === 'fail') {
          w.__failed++;
          throw new Error('the compilation fails (F-1364)');
        }
        if (w.__hold) return false;
      }
      const value = getProgramParameter.call(this, program, name) as unknown;
      if (s && name === COMPLETION_STATUS_KHR && value === true) s.complete = true;
      if (s && name === this.LINK_STATUS && !s.complete) s.waited = true;
      return value;
    };
    proto.deleteProgram = function (program) {
      const s = program && seen.get(program);
      if (s && s.line && !s.complete) s.early = true;
      deleteProgram.call(this, program);
    };
  }, how);
}

let drawn: Buffer[] = [];

test('the window never waits for the shader of a line, and the plots are drawn', async () => {
  test.setTimeout(120_000);
  const { programs, pictures, segments } = await openPlots('a', 'plain');
  console.log(`F-1364: ${JSON.stringify(programs)}, segments ${segments.join(' and ')}`);
  expect(programs.lines, 'the record saw the programs of the lines').toBeGreaterThan(0);
  expect(programs.waited, 'line programs whose link state was asked for before they were complete').toBe(0);
  expect(programs.complete).toBe(programs.lines);
  drawn = pictures;
});

test('a compilation that fails leaves no plot empty: the same picture is drawn', async () => {
  test.setTimeout(120_000);
  expect(drawn, 'the test before has drawn').toHaveLength(2);
  const { programs, pictures } = await openPlots('b', 'fail');
  expect(programs.failed, 'the compilation was made to fail').toBeGreaterThan(0);
  for (const i of [0, 1]) expect(pictures[i]!.equals(drawn[i]!), `plot ${i} is the same picture`).toBe(true);
});

test('a plot closed while its shader is compiled deletes nothing early, and asks no more once it is done', async () => {
  test.setTimeout(120_000);
  const r = await withWorkspace('c', 'hold', async (page) => {
    const asked = () => page.evaluate(() => (window as unknown as Window1364).__asked);
    await expect.poll(asked, { message: 'a line is being compiled', timeout: 30_000 }).toBeGreaterThan(0);
    await page.getByRole('tab', { name: 'Workspace' }).press('Home'); // another tab of the project
    await expect(page.locator('canvas.plot-canvas')).toHaveCount(0);
    await page.evaluate(() => {
      (window as unknown as Window1364).__hold = false;
      return new Promise((next) => setTimeout(next, 500));
    });
    const before = await asked();
    await page.evaluate(() => new Promise((next) => setTimeout(next, 500)));
    const early = await page.evaluate(() => (window as unknown as Window1364).__programs.filter((p) => p.early).length);
    return { early, more: (await asked()) - before };
  });
  expect(r.early, 'line programs deleted before they were complete').toBe(0);
  expect(r.more, 'questions in the half second after').toBe(0);
});
