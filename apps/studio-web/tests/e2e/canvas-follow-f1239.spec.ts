// F-1239 (ADR 1545): two canvas panels that follow the same run read its store apart: one that goes over to another run
// does not cancel the other's read. The packaged Studio, with every data request DELAY_MS late (the tests' own delay,
// F-832), has a copy of the quick-start project open; the test is the MCP client Claude Code would be. It shows two field
// panels: 0 the case cases/cavity-re100.toml, whose newest run is the finished example run, 1 that run with no snapshot
// named. While the first reads of both wait, it starts the next run of the case, and panel 0 goes over to it.
//
// - S1 (set-up): panel 0 follows the new run while neither panel holds a field view; otherwise C1 does not decide.
// - C1: panel 1 shows the finished run's last snapshot, drawn. Before the repair its read was cancelled with panel 0's
//   and, the run being over, never made again: the panel stayed empty. The time waited for it is no limit.
//
// The runner start_run starts is ended in afterAll (ADR 0828). Needs rcfd-mcp, with rcfd-runner and rcfd beside it
// (tests/support/project.ts); without rcfd-mcp the test is skipped.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import readline from 'node:readline';
import { Store } from '../../src/main/data/tsstore.js';
import { copyExample, findMcp, mcpPids, NO_MCP, scratch, stubDialog } from '../support/project.js';
import { killPid } from '../support/rcfd.js';
import { endProjectRunner } from '../support/runner.js';
import { launchStudio, type Studio } from '../support/studio.js';

const mcp = findMcp();
test.skip(!mcp, NO_MCP);

const DELAY_MS = 5000;
const RE100 = 'cases/cavity-re100.toml';
const FIXED = 'r-20261028T152641-f8c2';

let dir = '';
let quick = '';
let studio: Studio;
let page: Page;
let client: ChildProcessWithoutNullStreams;
const answers = new Map<number, (m: Record<string, unknown>) => void>();
let asked = 0;

function request(method: string, params: unknown): Promise<Record<string, unknown>> {
  const id = ++asked;
  return new Promise((resolve) => {
    answers.set(id, resolve);
    client.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id, method, params })}\n`);
  });
}
/** The tool's result; an error result fails the test with the engine's words. */
async function tool(name: string, args: Record<string, unknown>): Promise<Record<string, unknown>> {
  const m = await request('tools/call', { name, arguments: args });
  const r = m['result'] as { isError?: boolean; structuredContent?: Record<string, unknown> } | undefined;
  if (!r || r.isError) throw new Error(`${name}: ${JSON.stringify(m).slice(0, 800)}`);
  return r.structuredContent ?? {};
}

test.beforeAll(async () => {
  dir = await scratch('canvas-follow-f1239');
  quick = await copyExample('quick-start', dir);
  studio = await launchStudio({ RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json'), RCFD_STUDIO_TEST_DELAY: JSON.stringify({ data: DELAY_MS }) });
  page = studio.page;
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  await stubDialog(studio.app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 30_000 });
  client = spawn(mcp!, ['--project', quick], { cwd: quick, windowsHide: true });
  readline.createInterface({ input: client.stdout }).on('line', (l) => {
    const m = JSON.parse(l) as Record<string, unknown>;
    answers.get(m['id'] as number)?.(m);
  });
  await request('initialize', { protocolVersion: '2025-03-26', capabilities: {}, clientInfo: { name: 'claude-code-stand-in', version: '0' } });
  client.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' })}\n`);
});

test.afterAll(async () => {
  try {
    client?.stdin.end();
    if (client?.pid) killPid(client.pid);
    await studio?.app.close();
    for (const p of mcpPids(quick)) killPid(p);
  } finally {
    await endProjectRunner(quick);
    await rm(dir, { recursive: true, force: true }).catch(() => undefined);
  }
});

test('S1, C1: a panel that goes over to another run does not cancel the read of a second panel of the same run', async () => {
  test.setTimeout(180_000);
  const s = new Store(path.join(quick, 'runs', FIXED, 'fields'));
  const last = String(s.snapshots.length - 1);
  s.close();
  const view = { version: 1, title: 'Two panels of one run', panels: [{ kind: 'field', case: RE100, field: 'p' }, { kind: 'field', run: FIXED, field: 'p' }] };
  await tool('show_view', { view, reason: 'F-1239 e2e' });
  const follows = page.locator('[data-canvas-panel="0"] .cv-follow');
  await expect(follows).toHaveAttribute('data-follow-run', FIXED);
  const next = (await tool('start_run', { case: RE100, reason: 'F-1239 e2e: the next run of the case' }))['run'] as string;
  // both facts in one reading of the page: panel 0 has gone over, and no read has been answered yet
  const at = await page.waitForFunction(
    (run) => (document.querySelector('[data-canvas-panel="0"] .cv-follow')?.getAttribute('data-follow-run') === run ? { views: document.querySelectorAll('.cv section.fv').length } : null),
    next,
    { polling: 10, timeout: 30_000 },
  );
  expect(((await at.jsonValue()) as { views: number }).views, 'S1: panel 0 went over while the first reads waited').toBe(0);
  const frame = page.locator('[data-canvas-panel="1"] section.fv .fv-frame').first();
  await expect(frame).toHaveAttribute('data-snapshot', last, { timeout: 60_000 });
  await expect(frame).toHaveAttribute('data-ready', /.*/, { timeout: 60_000 });
});
