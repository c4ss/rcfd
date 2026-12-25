// F-1403 (ADR 1515): a request to a run does not draw the whole run list again. A project with 150 ended runs and one that
// is running; Pause and Resume, ten times each. How often the page makes a row is read from the engine of the page (CDP,
// the call counts of its precise coverage): the function that draws a row, and the one that draws its result, which a step
// of the run makes again by itself. The times are printed; what
// they may be is measured on a gate branch (ADR 1515, S6).
//
// Needs rcfd-mcp and rcfd-runner (tests/support/project.ts, runner.ts).
import { expect, test, type CDPSession, type Page } from '@playwright/test';
import { cpSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import { until } from '../support/fake-service.js';
import { copyExample, findMcp, mcpPids, NO_MCP, projectState, scratch, stubDialog } from '../support/project.js';
import { killPid } from '../support/rcfd.js';
import { findRunner, NO_RUNNER, Runner } from '../support/runner.js';
import { launchStudio, type Studio } from '../support/studio.js';

const mcp = findMcp();
const runnerExe = findRunner();
test.skip(!mcp, NO_MCP);
test.skip(!runnerExe, NO_RUNNER);

const RUNS = 150;
const MODEL = 'r-20261028T152641-5cc1';
/** Never met: the run goes on until it is ended. */
const LONG = ['solver.max_iterations=1000000', 'solver.tolerance_u=1e-14', 'solver.tolerance_p=1e-14'];
/** Strings kept by the minifier: each finds the function that holds it. */
const MARKS = ['rv-cell-case', 'rv-head'];

let dir = '';
let quick = '';
let runner: Runner | null = null;
let studio: Studio | null = null;

test.beforeAll(async () => {
  dir = await scratch('f1403-list');
  quick = await copyExample('quick-start', dir);
  for (let i = 0; i < RUNS; i++) {
    const id = `r-20261029T${String(100000 + i)}-${(0x1000 + i).toString(16)}`;
    const to = path.join(quick, 'runs', id);
    cpSync(path.join(quick, 'runs', MODEL), to, { recursive: true, filter: (p) => !['fields', 'output'].includes(path.basename(p)) });
    for (const f of ['run.json', 'status.json', 'events.jsonl']) writeFileSync(path.join(to, f), readFileSync(path.join(to, f), 'utf8').replaceAll(MODEL, id));
  }
  mkdirSync(path.join(quick, '.rcfd'), { recursive: true });
  writeFileSync(path.join(quick, '.rcfd', 'runner-config.json'), JSON.stringify({ max_runs: 1 }) + '\n');
  runner = new Runner(runnerExe!, quick);
  runner.ensure();
});

test.afterAll(async () => {
  await studio?.app.close().catch(() => undefined);
  await runner?.endAll();
  for (const p of mcpPids(quick)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

/** How often a row of the list was made since the last call. */
async function rowCounter(cdp: CDPSession): Promise<() => Promise<number>> {
  const scripts: { scriptId: string; url: string }[] = [];
  cdp.on('Debugger.scriptParsed', (s) => scripts.push(s));
  await cdp.send('Debugger.enable');
  await cdp.send('Profiler.enable');
  await cdp.send('Profiler.startPreciseCoverage', { callCount: true, detailed: false });
  let script = '';
  let at: number[] = [];
  for (const s of scripts.filter((x) => x.url.startsWith('app://'))) {
    const { scriptSource } = await cdp.send('Debugger.getScriptSource', { scriptId: s.scriptId });
    if (!scriptSource.includes(MARKS[0]!)) continue;
    script = s.scriptId;
    at = MARKS.map((m) => scriptSource.indexOf(m));
  }
  if (at.length === 0 || at.includes(-1)) throw new Error(`no script of the page holds ${MARKS.join(' and ')}`);
  await cdp.send('Debugger.disable');
  return async () => {
    const { result } = await cdp.send('Profiler.takePreciseCoverage');
    const functions = result.filter((s) => s.scriptId === script).flatMap((s) => s.functions);
    const calls = at.map(
      (n) =>
        functions
          .filter((x) => x.ranges[0]!.startOffset <= n && n < x.ranges[0]!.endOffset)
          .sort((a, b) => a.ranges[0]!.endOffset - a.ranges[0]!.startOffset - (b.ranges[0]!.endOffset - b.ranges[0]!.startOffset))[0]?.ranges[0]!.count ?? 0,
    );
    return Math.max(...calls);
  };
}

/** From now on: when the note of the next request first stands in the list (ms since the epoch). */
async function watchNote(page: Page, seq: number): Promise<void> {
  await page.evaluate((n) => {
    const w = window as unknown as { __noted: number | null; __noteObs?: MutationObserver };
    w.__noted = null;
    w.__noteObs?.disconnect();
    w.__noteObs = new MutationObserver(() => {
      if (w.__noted === null && document.querySelector(`.rv-table .rc-pending[data-request-seq="${n}"]`)) w.__noted = performance.timeOrigin + performance.now();
    });
    w.__noteObs.observe(document.body, { subtree: true, childList: true, attributes: true });
  }, seq);
}

test('a request to one of 155 runs makes at most 3 rows of the list again', async () => {
  test.setTimeout(240_000);
  const id = runner!.submit(path.join('cases', 'cavity-re100.toml'), LONG);
  studio = await launchStudio({ RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  const { app, page } = studio;
  await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  await stubDialog(app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await page.getByRole('tab', { name: 'Runs' }).click({ timeout: 60_000 });
  await expect(page.locator('.rv-case')).toHaveCount(RUNS + 5, { timeout: 60_000 });
  const run = page.locator(`.rv-case[data-run="${id}"]`);
  await expect.poll(() => run.getAttribute('data-state'), { timeout: 60_000 }).toBe('running');
  await run.click();
  const controls = page.locator('aside.rv-run .rc-run');
  const made = await rowCounter(await page.context().newCDPSession(page));
  // S8: the details of the runs are read after the list; then the steps of the running run make its own row again only
  const each: number[] = [];
  let calm = 0;
  await until(async () => (await page.waitForTimeout(1000), each.push(await made()), (calm = each.at(-1)! <= 10 ? calm + 1 : 0) >= 3 ? true : null), 60_000, 'the list to come to rest').catch(() => undefined);
  console.log(`F-1403: rows made in each second while a run goes on: ${each.join(' ')}`);
  const rows: number[] = [];
  const ms: number[] = [];
  for (let i = 0; i < 20; i++) {
    const pause = i % 2 === 0;
    const button = controls.getByRole('button', { name: pause ? 'Pause' : 'Resume' });
    await expect(button).toBeVisible({ timeout: 15_000 });
    await expect(page.locator('.rv-table .rc-pending')).toHaveCount(0, { timeout: 15_000 });
    await page.waitForTimeout(400);
    const seq = ((await projectState(page)).project!.runRequests?.[0]?.seq ?? 0) + 1;
    await watchNote(page, seq);
    await made();
    await button.focus();
    await page.keyboard.press('Enter');
    const noted = await until(() => page.evaluate(() => (window as unknown as { __noted: number | null }).__noted), 10_000, 'the note of the request');
    rows.push(await made());
    const req = (await projectState(page)).project!.runRequests!.find((q) => q.seq === seq)!;
    ms.push(noted - req.answeredAt);
    await expect.poll(() => run.getAttribute('data-state'), { timeout: 15_000 }).toBe(pause ? 'paused' : 'running');
  }
  console.log(`F-1403: rows made for each request: ${rows.join(' ')}`);
  console.log(`F-1403: from the engine's answer to the note, ms: ${ms.map((x) => x.toFixed(1)).join(' ')}`);
  expect(calm, 'three seconds one after the other with at most 10 rows made').toBeGreaterThanOrEqual(3);
  expect(Math.max(...rows)).toBeLessThanOrEqual(3);
});
