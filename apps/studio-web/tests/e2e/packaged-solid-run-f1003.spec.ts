// F-1003 (ADR 0868, P0 and P1): the packaged Studio carries rcfd-solid-run and runs a solid case with its own engine.
// P0: out/packaged's engine folder (<resources>/bin, scripts/package-dir.mjs) holds exactly the four programs of
// ENGINE_BINARIES (scripts/installer-config.mjs), each byte for byte the checkout's engine's file. P1: the packaged
// Studio, started with no engine variable (so it takes <resources>/bin, "bundled"), opens a copy of quick-start with
// cases/cantilever-hex8.toml (a byte copy of crates/rcfd-api/tests/solid_cases/cantilever_hex8.toml); the test, as the
// MCP client, runs the packaged rcfd-mcp, starts the cantilever (start_run, wait_run), checks that the run was launched
// with the packaged rcfd-solid-run (found beside the packaged runner, ADR 0840 D1), and calls show_view with that run and
// no layout. Within 1.6 s (ADR 0840 E1: 4 periods of the feed poll, ADR 0188 C3-St) the canvas shows the structural
// layout's six panels in order and its title; then each panel holds its view, each monitor the report's value.
//
// Skipped only when out/packaged has no engine (packaged with --no-engine); scripts/package-dir.mjs refuses to package
// an engine folder without rcfd-solid-run.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, readdirSync, readFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { launchStudio, packagedBin, type Studio } from '../support/studio.js';
import { copyExample, mcpPids, projectState, repoRoot, scratch, stubDialog } from '../support/project.js';
import { appRoot, killIfRcfd, killPid } from '../support/rcfd.js';
import { endProjectRunner } from '../support/runner.js';
import { FEED_POLL_MS } from '../../src/shared/project.js';
import { checkoutRelease } from '../../src/main/engine/locate.js';
import { ENGINE_BINARIES, engineFile } from '../../scripts/installer-config.mjs';

const bin = packagedBin();
test.skip(!existsSync(path.join(bin, engineFile('rcfd-mcp'))), `out/packaged has no engine (${bin}): packaged with --no-engine`);
test.describe.configure({ mode: 'serial' });

/** ADR 0868 P1: ADR 0840 E1's limit, 4 periods of the Studio's feed poll. */
const LIMIT_MS = 4 * FEED_POLL_MS;
/** ADR 0868 P1: ADR 0840 S1's limit for the run. */
const RUN_LIMIT_MS = 60_000;
const CASE = 'cases/cantilever-hex8.toml';

let dir = '';
let project = '';
let userData = '';
let studio: Studio | null = null;
let page: Page;
let client: McpClient | null = null;

/** A minimal MCP client over stdio (as in structural-run-f990.spec.ts). */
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
      const t = setTimeout(() => reject(new Error(`${method}: no answer in 60 s`)), 60_000);
      this.waiting.set(id, (m) => {
        clearTimeout(t);
        resolve(m);
      });
      this.child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id, method, params })}\n`);
    });
  }
  /** The tool's structured result; a tool error throws with its content. */
  async ok(name: string, args: Record<string, unknown>): Promise<Record<string, unknown>> {
    const m = await this.request('tools/call', { name, arguments: args });
    const r = m['result'] as { isError?: boolean; structuredContent?: Record<string, unknown> } | undefined;
    if (!r || r.isError === true) throw new Error(`${name}: ${JSON.stringify(m).slice(0, 800)}`);
    return r.structuredContent ?? {};
  }
  close(): void {
    this.child.stdin.end();
    if (this.child.pid) killPid(this.child.pid);
  }
}

type Want = { kind: string; field?: string; monitor?: string };

/** Whether the canvas shows view `id` with the panels `want` in order and a title starting `title`. */
function shownInPage(a: { id: string; want: Want[]; title: string }): boolean {
  const root = document.querySelector(`[data-canvas-view="${a.id}"]`);
  if (!root || root.getAttribute('data-panels') !== String(a.want.length)) return false;
  if (!(root.querySelector('.cv-title')?.textContent ?? '').startsWith(a.title)) return false;
  const panels = Array.from(root.querySelectorAll('[data-canvas-panel]'));
  return (
    panels.length === a.want.length &&
    panels.every((p, i) => {
      const w = a.want[i]!;
      return p.getAttribute('data-canvas-kind') === w.kind && (p.getAttribute('data-canvas-field') ?? undefined) === w.field && (p.getAttribute('data-canvas-monitor') ?? undefined) === w.monitor;
    })
  );
}

/** Whether every panel of view `id` holds its view, each monitor the report's value of `values`. */
function drawnInPage(a: { id: string; run: string; kase: string; values: Record<string, string> }): boolean {
  const root = document.querySelector(`[data-canvas-view="${a.id}"]`);
  if (!root) return false;
  return Array.from(root.querySelectorAll('[data-canvas-panel]')).every((p) => {
    switch (p.getAttribute('data-canvas-kind')) {
      case 'field':
        return !!p.querySelector('section.fv .fv-caption') && !p.querySelector('.fv-status');
      case 'monitor': {
        const name = p.getAttribute('data-canvas-monitor') ?? '';
        return !!p.querySelector('.plot-frame') && p.querySelector('.cv-series')?.getAttribute('data-last-value') === a.values[name];
      }
      case 'table':
        return !!p.querySelector(`tr[data-run="${a.run}"]`);
      case 'case':
        return !!p.querySelector(`tr[data-path="${a.kase}"]`);
      default:
        return false;
    }
  });
}

const sha256 = (file: string): string => createHash('sha256').update(readFileSync(file)).digest('hex');

/** F-1012 (ADR 1148): the caller's engine variables, cleared for this spec and put back after it. */
const ENGINE_VARS = ['RCFD_BIN', 'RCFD_MCP_BIN', 'RCFD_RUNNER_BIN'] as const;
const savedEngineVars: Partial<Record<(typeof ENGINE_VARS)[number], string>> = {};

test.beforeAll(async () => {
  // F-1012: the Studio and the stand-in MCP client inherit this worker's environment; with RCFD_RUNNER_BIN (or the
  // others) naming another engine the runner, and so rcfd-solid-run, would come from that engine, not the package
  for (const k of ENGINE_VARS) {
    const v = process.env[k];
    if (v !== undefined) savedEngineVars[k] = v;
    delete process.env[k];
  }
  dir = await scratch('packaged-solid-f1003');
  project = await copyExample('quick-start', dir);
  userData = path.join(dir, 'user-data');
  copyFileSync(path.join(repoRoot, 'crates', 'rcfd-api', 'tests', 'solid_cases', 'cantilever_hex8.toml'), path.join(project, CASE));
});

test.afterAll(async () => {
  try {
    client?.close();
    await studio?.app.close();
    for (const p of mcpPids(project)) killPid(p);
    // the rcfd serve the Studio started with the project (its record is in this test's own user data folder)
    const record = path.join(userData, 'service', 'service.json');
    if (existsSync(record)) {
      const pid = (JSON.parse(readFileSync(record, 'utf8')) as { pid?: number }).pid;
      if (typeof pid === 'number') killIfRcfd(pid);
    }
  } finally {
    // ADR 0828: the runner start_run started is shut down (and killed only if still alive) before the folder is removed
    await endProjectRunner(project);
    await rm(dir, { recursive: true, force: true }).catch(() => undefined);
    Object.assign(process.env, savedEngineVars);
  }
});

test('P0: out/packaged carries the four programs of ENGINE_BINARIES, rcfd-solid-run among them, each the checkout engine\'s file', () => {
  const want = ENGINE_BINARIES.map((p) => engineFile(p.name));
  const have = readdirSync(bin).sort();
  console.log(`P0: ${bin}: ${have.join(', ')}`);
  expect(have).toEqual([...want].sort());
  const engine = checkoutRelease(process.env, appRoot);
  for (const f of want) expect(sha256(path.join(bin, f)), f).toBe(sha256(path.join(engine, f)));
});

test('P1: the packaged Studio runs a solid case of the repository with its own engine and shows the structural layout', async () => {
  studio = await launchStudio({}, [`--user-data-dir=${userData}`]);
  page = studio.page;
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  const mcp = path.join(bin, engineFile('rcfd-mcp'));
  expect((await projectState(page)).engine).toEqual({ configured: true, path: mcp, from: 'bundled' });
  await stubDialog(studio.app, project);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 30_000 });
  client = await McpClient.start(mcp, project);

  const t0 = Date.now();
  const started = await client.ok('start_run', { case: CASE, reason: 'F-1003 e2e: the cantilever on the packaged engine' });
  const run = started['run'] as string;
  let state = '';
  for (let i = 0; i < 10; i++) {
    const w = await client.ok('wait_run', { run, timeout_s: 60 });
    state = w['state'] as string;
    if (w['terminal'] === true) break;
  }
  const runMs = Date.now() - t0;
  console.log(`P1: ${run} ${state} ${runMs} ms after start_run (limit ${RUN_LIMIT_MS} ms)`);
  const runDir = path.join(project, 'runs', run);
  const launch = JSON.parse(readFileSync(path.join(runDir, 'launch.json'), 'utf8')) as { argv: string[] };
  console.log(`P1: launched ${launch.argv[0]}`);
  expect(state).toBe('finished');
  expect(runMs).toBeLessThanOrEqual(RUN_LIMIT_MS);
  expect(path.resolve(launch.argv[0]!).toLowerCase()).toBe(path.join(bin, engineFile('rcfd-solid-run')).toLowerCase());
  const report = JSON.parse(readFileSync(path.join(runDir, 'output', 'cantilever_hex8.json'), 'utf8')) as {
    displacement: { max_magnitude: number };
    stress: { von_mises_max: number };
  };
  const values = { displacement_max_magnitude: String(report.displacement.max_magnitude), von_mises_max: String(report.stress.von_mises_max) };
  const want: Want[] = [
    { kind: 'case' },
    { kind: 'field', field: 'u_magnitude' },
    { kind: 'field', field: 'von_mises' },
    { kind: 'monitor', monitor: 'displacement_max_magnitude' },
    { kind: 'monitor', monitor: 'von_mises_max' },
    { kind: 'table' },
  ];
  const r = await client.ok('show_view', { view: { version: 1, run }, reason: 'F-1003 e2e P1' });
  const t1 = Date.now();
  console.log(`P1: ${run} -> ${String(r['category'])} (${String(r['rule'])}), ${String(r['panels'])} panels, studios ${String(r['studios'])}`);
  expect(r['studios']).toBe(1);
  expect(r['category']).toBe('structural');
  const id = r['id'] as string;
  await page.waitForFunction(shownInPage, { id, want, title: 'Structural: ' }, { polling: 10, timeout: 20_000 });
  const ms = Date.now() - t1;
  console.log(`P1: shown with its ${want.length} registered panels ${ms} ms after the tool's result (limit ${LIMIT_MS} ms)`);
  await page.waitForFunction(drawnInPage, { id, run, kase: CASE, values }, { polling: 50, timeout: 30_000 });
  console.log(`P1: every panel holds its view, the monitors ${JSON.stringify(values)}, ${Date.now() - t1} ms after the tool's result`);
  expect(ms).toBeLessThanOrEqual(LIMIT_MS);
});
