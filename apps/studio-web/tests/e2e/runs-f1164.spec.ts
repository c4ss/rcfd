// F-1164 (ADR 1289, G2): the step the Runs table shows for a running run follows the runner's status.json within the
// Studio's own reading period, on a machine of any speed. The Studio reads an active run's step every RUN_POLL_MS, looked at
// every FEED_POLL_MS (src/main/project/session.ts), so the promise is a time; a number of steps is another time on every
// machine. The packaged Studio, the real project server and runner, G7's run (runs.spec.ts): the test notes status.json
// every 20 ms and gives the step shown an age, the time since status.json first held a later step.
//
// Needs rcfd-runner beside rcfd-mcp; without them the test is skipped.
import { expect, test } from '@playwright/test';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import { FEED_POLL_MS, RUN_POLL_MS } from '../../src/shared/project.js';
import { launchStudio, type Studio } from '../support/studio.js';
import { killPid } from '../support/rcfd.js';
import { copyExample, findMcp, mcpPids, NO_MCP, scratch, stubDialog } from '../support/project.js';
import { findRunner, NO_RUNNER, Runner } from '../support/runner.js';

const mcp = findMcp();
const runnerExe = findRunner();
test.skip(!mcp, NO_MCP);
test.skip(!runnerExe, NO_RUNNER);

/** How long the step shown is watched, ms. */
const WATCH_MS = 20_000;

let dir = '';
let quick = '';
let runner: Runner | null = null;
let run: string | null = null;
let studio: Studio | null = null;

test.beforeAll(async () => {
  dir = await scratch('runs-f1164');
  quick = await copyExample('quick-start', dir);
  runner = new Runner(runnerExe!, quick);
  runner.ensure();
});

test.afterAll(async () => {
  await studio?.app.close().catch(() => undefined);
  await runner?.cleanUp(run);
  for (const p of mcpPids(quick)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

test('G2: the step shown of a running run is no older than the period the Studio reads it at', async () => {
  test.setTimeout(120_000);
  const r = runner!;
  studio = await launchStudio({ RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  const { page, app } = studio;
  await stubDialog(app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 20_000 });
  await page.getByRole('tab', { name: 'Runs' }).click();
  const id = r.submit('cases/cavity-re100.toml', ['solver.max_iterations=1000000', 'solver.tolerance_u=1e-14', 'solver.tolerance_p=1e-14']);
  run = id;
  const head = page.getByRole('row').filter({ has: page.locator(`[data-run="${id}"]`) }).locator('.rv-head');
  const shownStep = async () => Number(await head.getAttribute('data-step'));
  await expect.poll(shownStep, { timeout: 30_000 }).toBeGreaterThan(0);

  const noted: { at: number; step: number }[] = [];
  const note = () => {
    try {
      const { step } = r.status(id);
      if (step > (noted.at(-1)?.step ?? -1)) noted.push({ at: Date.now(), step });
    } catch {
      // status.json between two writes: the next reading has it
    }
  };
  note();
  const noting = setInterval(note, 20);
  /** The age of a step at `at`: since when the runner had a later one (0 when it had none). */
  const age = (step: number, at: number) => Math.max(0, at - (noted.find((h) => h.step > step)?.at ?? at));
  const looks: { at: number; step: number; age: number }[] = [];
  let ahead = 0;
  try {
    const look = async () => {
      const step = await shownStep();
      const at = Date.now();
      note();
      if (step > noted.at(-1)!.step) ahead++;
      looks.push({ at, step, age: age(step, at) });
      return looks.at(-1)!.age;
    };
    for (const end = Date.now() + WATCH_MS; Date.now() < end; await new Promise((d) => setTimeout(d, 20))) await look();
    // as G7 looks: Playwright's own intervals, 10 s; after the watch, since the first step shown is a fresh one at any period
    await expect.poll(look, { timeout: 10_000 }).toBeLessThanOrEqual(RUN_POLL_MS + FEED_POLL_MS);
  } finally {
    clearInterval(noting);
  }
  const rates = noted.slice(1).map((h, i) => ((h.step - noted[i]!.step) / Math.max(1, h.at - noted[i]!.at)) * 1000).sort((x, y) => x - y);
  const ages = looks.map((l) => l.age).sort((x, y) => x - y);
  const q = (v: number[], f: number) => Math.round(v[Math.min(v.length - 1, Math.floor(f * v.length))]!);
  const span = noted.at(-1)!.at - noted[0]!.at;
  const within = ages.filter((a) => a <= RUN_POLL_MS + FEED_POLL_MS).length;
  console.log(
    `G1: ${Math.round(((noted.at(-1)!.step - noted[0]!.step) / span) * 1000)} steps a second over ${span} ms (median between two writes ${q(rates, 0.5)}); ` +
      `G2: the step shown is ${q(ages, 0.5)} ms old (median), ${q(ages, 0.95)} (95 %), ${q(ages, 1)} (most); ${within} of ${ages.length} looks within ${RUN_POLL_MS + FEED_POLL_MS} ms; ahead of the runner ${ahead}`,
  );
  // the same from any moment of the watch, not only from its end: no 10 s without a step that recent
  let since = 0;
  let stale = 0;
  looks.forEach((l, i) => {
    if (l.age <= RUN_POLL_MS + FEED_POLL_MS) since = i;
    stale = Math.max(stale, l.at - looks[since]!.at);
  });
  console.log(`G2: the longest time without a step shown that recent: ${stale} ms (limit 10000)`);
  expect(stale).toBeLessThan(10_000);
  expect(ahead).toBe(0);
  expect(looks.every((l, i) => i === 0 || l.step >= looks[i - 1]!.step), 'the step shown never falls').toBe(true);
});
