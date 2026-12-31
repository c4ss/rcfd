// F-1532 (ADR 1637): the window that shows a run while it computes, from the packaged rcfd-mcp on the packaged Studio as
// screens only, for a flow in time that goes on until the person stops it.
//
// - L12: open_window with no Studio open starts one, which shows the run (on Linux, where a script may be named as the
//   Studio, its page is read); and each step looked at in the file is on the page within the limit.
// - L13: the numbers of the legend are those of the line of their step; the zoom by wheel, drag and key stays while the
//   run goes on; reset, pin and Stop.
//
// Skipped only when out/packaged has no engine.
import { _electron as electron, expect, test, type ElectronApplication, type Page } from '@playwright/test';
import { execFileSync, spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { createServer, type AddressInfo } from 'node:net';
import readline from 'node:readline';
import path from 'node:path';
import { engineFile } from '../../scripts/installer-config.mjs';
import type { SceneWindow } from '../../src/shared/windows.js';
import { until } from '../support/fake-service.js';
import { launchArgs } from '../support/launch.js';
import { noteLaunch } from '../support/leftovers.js';
import { digitsHold } from '../support/probes-f1422.js';
import { emptyProject, mcpPids, scratch } from '../support/project.js';
import { appRoot, killPid } from '../support/rcfd.js';
import { endProjectRunner } from '../support/runner.js';
import { packagedBin } from '../support/studio.js';
import { FLOW_CASE, writeWing } from '../support/wing-f1421.js';

const bin = packagedBin();
const mcp = path.join(bin, engineFile('rcfd-mcp'));
test.skip(!existsSync(mcp), `out/packaged has no engine (${bin}): packaged with --no-engine`);
test.describe.configure({ mode: 'serial', timeout: 240_000 });

/** ADR 1637 L12: from a step in the file to the page. */
const LIVE_MS = 3000;
/** The steps looked at. */
const LOOKS = 8;
/** ADR 1625 K5: from the last close to the end. */
const END_MS = 25_000;
const LIVE_CASE = 'cases/wing-live.toml';

const { executable } = JSON.parse(readFileSync(path.join(appRoot, 'out', 'packaged.json'), 'utf8')) as { executable: string };
let dir = '';
let project = '';
let userData = '';
let env: Record<string, string> = {};
let run = '';
let app: ElectronApplication;
let page: Page;
let client: McpClient;
const clients: McpClient[] = [];

/** A minimal MCP client over stdio (as in windows-f1421.spec.ts). */
class McpClient {
  private n = 0;
  private readonly waiting = new Map<number, (m: Record<string, unknown>) => void>();
  private constructor(readonly child: ChildProcessWithoutNullStreams) {
    readline.createInterface({ input: child.stdout }).on('line', (l) => {
      const m = JSON.parse(l) as Record<string, unknown>;
      this.waiting.get(m['id'] as number)?.(m);
      this.waiting.delete(m['id'] as number);
    });
  }
  static async start(...more: string[]): Promise<McpClient> {
    const c = new McpClient(spawn(mcp, ['--project', project, ...more], { cwd: project, windowsHide: true, env }));
    clients.push(c);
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
  async ok(name: string, args: Record<string, unknown>): Promise<Record<string, unknown>> {
    const m = await this.request('tools/call', { name, arguments: args });
    const r = m['result'] as { isError?: boolean; structuredContent?: Record<string, unknown> } | undefined;
    if (!r || r.isError) throw new Error(`${name}: ${JSON.stringify(m).slice(0, 800)}`);
    return r.structuredContent ?? {};
  }
  async close(): Promise<void> {
    if (this.child.exitCode !== null || this.child.signalCode !== null) return;
    const ended = new Promise<void>((done) => this.child.once('exit', () => done()));
    this.child.stdin.end();
    await ended;
  }
}

/** A folder of this test as every command line has it: the temporary folder before it may be written in two ways (8.3 names). */
const own = (folder: string): string => folder.slice(path.dirname(dir).length);
/** The project servers of `folder` that no client of this file has started. */
const servers = (folder: string): number[] => mcpPids(own(folder)).filter((p) => !clients.some((c) => c.child.pid === p));

/** The main processes of the packaged Studio whose command line names `folder`. */
function studios(folder: string): number[] {
  const name = path.basename(executable);
  const lines =
    process.platform === 'win32'
      ? execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `Get-CimInstance Win32_Process -Filter "Name='${name}'" | ForEach-Object { "$($_.ProcessId) $($_.CommandLine)" }`], { encoding: 'utf8' })
      : execFileSync('ps', ['-eo', 'pid=,args='], { encoding: 'utf8' });
  return lines
    .split(/\r?\n/)
    .filter((l) => l.includes(name) && l.includes('--screens') && !l.includes('--type=') && l.toLowerCase().includes(own(folder).toLowerCase()))
    .map((l) => Number(l.trim().split(/\s+/)[0]));
}

const within = <T>(p: Promise<T>, ms: number, what: string): Promise<T> => {
  let t: ReturnType<typeof setTimeout>;
  return Promise.race([p, new Promise<never>((_, no) => (t = setTimeout(() => no(new Error(`${what}: not in ${ms} ms`)), ms)))]).finally(() => clearTimeout(t));
};


const progress = () => ({ version: 1, chart: { of: 'progress', run } });
const windowOf = async (name: string): Promise<SceneWindow> => ((await client.ok('list_windows', {}))['windows'] as SceneWindow[]).find((w) => w.name === name)!;

interface Line {
  readonly step: number;
  readonly time: number;
  readonly residuals: Record<string, number>;
  readonly monitors: Record<string, number>;
}
/** The whole lines of the run's residuals. */
function lines(): Line[] {
  const text = readFileSync(path.join(project, 'runs', run, 'residuals.jsonl'), 'utf8');
  return text
    .slice(0, text.lastIndexOf('\n') + 1)
    .split('\n')
    .filter(Boolean)
    .map((l) => JSON.parse(l) as Line);
}

test.beforeAll(async () => {
  dir = await scratch('progress-f1532');
  project = await emptyProject(dir, 'Wing');
  userData = path.join(dir, 'user-data');
  // the engine of the package, and nothing of the user's own Studio
  env = Object.fromEntries(Object.entries(process.env).filter((e): e is [string, string] => e[1] !== undefined && !/^RCFD_(STUDIO_|BIN$|MCP_BIN$|RUNNER_BIN$)/.test(e[0])));
  env['RCFD_STUDIO_RECENT'] = path.join(dir, 'recent.json');
  env['RCFD_STUDIO_STATE_DIR'] = path.join(dir, 'state');
  env['RCFD_STUDIO_CLAUDE'] = path.join(dir, 'no-claude', 'claude.exe');
  env['RCFD_SITES_FILE'] = path.join(dir, 'no-sites.toml');
  writeWing(project);
  // the wing's flow in time, with a watched value, which goes on until it is stopped
  let text = readFileSync(path.join(project, FLOW_CASE), 'utf8');
  for (const [a, b] of [
    ['algorithm = "simplec"', 'algorithm = "piso"'],
    ['max_iterations = 40', 'dt = 0.01\nend_time = 1000000.0'],
    ['store_interval = 20', 'store_interval = 1000000'],
  ] as const) {
    expect(text).toContain(a);
    text = text.replace(a, b);
  }
  writeFileSync(path.join(project, LIVE_CASE), `${text}\n[reports.drag]\ntype = "force"\npatch = "wing"\ndirection = [0.0, 1.0, 0.0]\n`);
});

test.afterAll(async () => {
  try {
    for (const c of clients) await c.close();
    await app?.close().catch(() => undefined);
    for (const p of [...studios(dir), ...mcpPids(own(dir))]) killPid(p);
  } finally {
    await endProjectRunner(project);
    await rm(dir, { recursive: true, force: true }).catch(() => undefined);
  }
});

test('L12: with no Studio open, open_window starts one that shows the run', async () => {
  const more: string[] = [];
  const port = await freePort();
  if (process.platform === 'linux') {
    const script = path.join(dir, 'rcfd-studio-with-a-port');
    const flags = [`--user-data-dir=${path.join(dir, 'started')}`, `--remote-debugging-port=${port}`, '--remote-allow-origins=*', ...(process.env['RCFD_TEST_ELECTRON_ARGS'] ?? '').split(' ').filter(Boolean)];
    writeFileSync(script, `#!/bin/sh\nexec '${executable}' ${flags.map((f) => `'${f}'`).join(' ')} "$@"\n`, { mode: 0o755 });
    more.push('--studio', script);
  }
  client = await McpClient.start(...more);
  run = (await client.ok('start_run', { case: LIVE_CASE, reason: 'F-1532 e2e: a run to watch' }))['run'] as string;
  await until(() => (existsSync(path.join(project, 'runs', run, 'residuals.jsonl')) && lines().length > 12 ? true : null), 60_000, 'the first steps');
  expect(studios(project)).toEqual([]);
  const a = await client.ok('open_window', { window: 'progress', scene: progress(), reason: 'F-1532 e2e' });
  expect([a['did'], a['studios']]).toEqual(['opened', 1]);
  expect(studios(project)).toHaveLength(1);
  if (process.platform === 'linux') {
    const url = await until(async () => {
      const all = (await (await fetch(`http://127.0.0.1:${port}/json/list`).catch(() => null))?.json()) as { url: string; webSocketDebuggerUrl: string }[] | undefined;
      return all?.find((t) => t.url.endsWith('#/window/progress'))?.webSocketDebuggerUrl ?? null;
    }, 30_000, 'the page');
    const step = async () => Number(await ask(url, "document.querySelector('main[data-chart]')?.dataset.step ?? '0'"));
    const first = await until(async () => (await step()) || null, 30_000, 'a step on the page');
    await until(async () => ((await step()) > first ? true : null), 15_000, 'a further step');
  }
  await client.ok('close_window', { window: 'progress' });
  await until(() => (servers(project).length + studios(project).length === 0 ? true : null), END_MS, 'the end, with no process left');
});

test('L12: each step is on the page in time', async () => {
  // it comes back while a stand-in counts as the Studio, so that none is started for it
  const standIn = await McpClient.start('--canvas');
  await client.ok('open_window', { window: 'progress' });
  await standIn.close();
  noteLaunch({ dir: userData });
  app = await electron.launch({ executablePath: executable, ...launchArgs([`--user-data-dir=${userData}`, '--screens', project]), env });
  page = await until(() => app.windows().find((p) => p.url().endsWith('#/window/progress')) ?? null, 30_000, 'the page');
  const main = page.locator('main[data-chart="progress"]');
  await expect(main).toHaveAttribute('data-state', 'running', { timeout: 30_000 });
  await expect(main).toHaveAttribute('data-step', /^\d+$/, { timeout: 15_000 });
  await page.evaluate(() => {
    const seen: { t: number; step: number }[] = [];
    const note = () => {
      const step = Number(document.querySelector<HTMLElement>('main')?.dataset['step'] ?? 0);
      if (step !== seen.at(-1)?.step) seen.push({ t: Date.now(), step });
    };
    note();
    new MutationObserver(note).observe(document.body, { subtree: true, childList: true, attributes: true });
    (window as unknown as { seen: typeof seen }).seen = seen;
  });
  const looks: { t: number; step: number }[] = [];
  for (let i = 0; i < LOOKS; i++) {
    looks.push({ step: lines().at(-1)!.step, t: Date.now() });
    // not in step with the session's own period
    await new Promise((done) => setTimeout(done, 1300));
  }
  await new Promise((done) => setTimeout(done, LIVE_MS + 500));
  const seen = await page.evaluate(() => (window as unknown as { seen: { t: number; step: number }[] }).seen);
  const late = looks.map((l) => Math.max(0, (seen.find((s) => s.step >= l.step)?.t ?? Number.POSITIVE_INFINITY) - l.t));
  console.log(`L12: ms from the file to the page (limit ${LIVE_MS}): ${JSON.stringify(late)}; the page changed ${seen.length} times`);
  expect(new Set(looks.map((l) => l.step)).size).toBeGreaterThanOrEqual(6);
  expect(Math.max(...late)).toBeLessThanOrEqual(LIVE_MS);
});

test('L13: the numbers are those of the line, and the state is said', async () => {
  const shown = await page.evaluate(() => {
    const main = document.querySelector<HTMLElement>('main')!;
    return {
      step: Number(main.dataset['step']),
      says: main.querySelector('.sc-says')!.textContent ?? '',
      series: [...main.querySelectorAll<HTMLElement>('[data-series]')].map((e) => {
        const v = e.querySelector<HTMLElement>('[data-value]')!;
        return { name: e.dataset['series']!, plot: e.closest<HTMLElement>('[data-plot]')!.dataset['plot']!, end: Number(e.dataset['end']), of: Number(e.dataset['of']), value: v.dataset['value']!, text: v.firstChild?.textContent ?? '', unit: v.querySelector('.gl-unit')?.textContent ?? '' };
      }),
    };
  });
  const all = lines();
  const at = all.findIndex((l) => l.step === shown.step);
  const line = all[at]!;
  expect(shown.says).toContain(run);
  expect(shown.says).toContain('Running: t = ');
  expect(shown.says).toContain(`step ${shown.step}`);
  expect(shown.says).toContain(' left.');
  expect(shown.series.map((s) => s.name).sort()).toEqual([...Object.keys(line.residuals), 'drag'].sort());
  for (const s of shown.series) {
    const value = (s.plot === 'residuals' ? line.residuals : line.monitors)[s.name]!;
    expect(s.value, s.name).toBe(String(value));
    expect(digitsHold(s.text, value), `${s.name}: '${s.text}' of ${value}`).toBe(true);
    expect([s.end, s.of]).toEqual([line.time, at + 1]);
    expect(s.unit).toBe(s.plot === 'drag' ? 'N' : '');
  }
  await expect(page.locator('.plot-xcaption').first()).toHaveText('time, s');
  await page.screenshot({ path: test.info().outputPath('progress.png') });
});

test('L13: zoom by wheel, drag and key, which stays while the run goes on; reset', async () => {
  const main = page.locator('main');
  const range = async (): Promise<[number, number]> => {
    const [lo, hi] = ((await main.getAttribute('data-zoom')) ?? '').split(' ').map(Number);
    return [lo!, hi!];
  };
  const drawn = () => page.locator('.plot-frame').evaluateAll((all) => all.map((e) => (e as HTMLElement).dataset['range']!.split(' ').slice(0, 2).map(Number)));
  await expect(main).not.toHaveAttribute('data-zoom', /./);
  const [lo, hi] = (await drawn())[0]! as [number, number];
  const box = (await page.locator('.sc-zoom .plot-area').first().boundingBox())!;
  const y = box.y + box.height / 2;
  await page.mouse.move(box.x + box.width / 2, y);
  await page.mouse.wheel(0, -100);
  await expect(main).toHaveAttribute('data-zoom', /./, { timeout: 15_000 });
  const wheeled = await range();
  expect(wheeled[1] - wheeled[0]).toBeLessThan(hi - lo);
  await expect.poll(async () => (await drawn())[0], { timeout: 15_000 }).toEqual(wheeled);

  await page.mouse.move(box.x + box.width * 0.25, y);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width * 0.4, y);
  await expect(page.locator('.sc-band')).toBeVisible();
  await page.mouse.move(box.x + box.width * 0.75, y);
  await page.mouse.up();
  await expect(page.locator('.sc-band')).toHaveCount(0);
  await expect.poll(range, { timeout: 15_000 }).not.toEqual(wheeled);
  const dragged = await range();
  const width = wheeled[1] - wheeled[0];
  for (const [i, part] of [0.25, 0.75].entries()) expect(Math.abs(dragged[i]! - (wheeled[0] + width * part))).toBeLessThan(width * 0.02);

  await page.locator('.sc-zoom').first().focus();
  await page.keyboard.press('+');
  await expect.poll(async () => ((r) => r[1] - r[0])(await range()), { timeout: 15_000 }).toBeCloseTo((dragged[1] - dragged[0]) / 2, 6);
  const kept = await range();
  // every plot has the same part of the axis
  await expect.poll(drawn, { timeout: 15_000 }).toEqual([kept, kept]);
  const step = Number(await main.getAttribute('data-step'));
  await expect.poll(async () => Number(await main.getAttribute('data-step')), { timeout: 15_000 }).toBeGreaterThan(step);
  expect(await range()).toEqual(kept);
  expect(await drawn()).toEqual([kept, kept]);
  await page.screenshot({ path: test.info().outputPath('zoomed.png') });

  await page.getByRole('button', { name: 'Reset view' }).click();
  await expect(main).not.toHaveAttribute('data-zoom', /./);
  await expect.poll(async () => (await drawn())[0]![1]!, { timeout: 15_000 }).toBeGreaterThanOrEqual(lines()[0]!.time + (step - lines()[0]!.step) * 0.01 - 1e-9);
});

test('L13: pin, and Stop with its question', async () => {
  const pin = page.getByRole('button', { name: 'Keep this window open' });
  await pin.click();
  await until(async () => ((await windowOf('progress')).pinned === true ? true : null), 15_000, 'the pin');
  await pin.click();
  await until(async () => ((await windowOf('progress')).pinned === true ? null : true), 15_000, 'the pin taken off');

  await page.getByRole('button', { name: 'Stop…' }).click();
  await page.getByRole('button', { name: 'Stop the run' }).click();
  const main = page.locator('main');
  await expect(main).toHaveAttribute('data-state', 'cancelled', { timeout: 60_000 });
  await expect(page.locator('.sc-says')).toContainText('Stopped: t = ');
  await expect(page.getByRole('button', { name: 'Stop…' })).toHaveCount(0, { timeout: 15_000 });
  // the last line of the run is what stays
  await expect(main).toHaveAttribute('data-step', String(lines().at(-1)!.step), { timeout: 15_000 });
  await expect(page.locator('[role="alert"]')).toHaveCount(0);
});

const freePort = (): Promise<number> =>
  new Promise((done, no) => {
    const s = createServer().once('error', no);
    s.listen(0, '127.0.0.1', () => {
      const { port } = s.address() as AddressInfo;
      s.close(() => done(port));
    });
  });

/** The value of an expression in a page, over its debugger. */
function ask(url: string, expression: string): Promise<string> {
  return within(
    new Promise<string>((done, no) => {
      const ws = new WebSocket(url);
      ws.addEventListener('error', () => no(new Error(`no connection to ${url}`)));
      ws.addEventListener('open', () => ws.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression, returnByValue: true } })));
      ws.addEventListener('message', (e) => {
        const m = JSON.parse(String(e.data)) as { id?: number; result?: { result?: { value?: unknown } } };
        if (m.id !== 1) return;
        ws.close();
        done(String(m.result?.result?.value ?? ''));
      });
    }),
    15_000,
    'the page’s answer',
  );
}
