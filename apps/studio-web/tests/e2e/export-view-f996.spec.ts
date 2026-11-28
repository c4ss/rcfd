// F-996 (ADR 0848): the process panel in an exported page, read against the open Studio. The packaged Studio has the
// f996 project open (ADR 0848 D3): a copy of quick-start with cases/quiet-cavity.toml (no steps), cases/cavity-re100.toml
// edited through the tools (two set-ups, one with no reason, a mesh refinement) with its finished run, and
// cases/failed-cavity.toml with a failed run written by the test and an edit whose reason is 600 code points. The test
// is the MCP client (`rcfd-mcp --project`): for each registered view V0 to V3 it calls show_view, waits until each
// process panel of the canvas lists as many steps as read_view gives, reads the Studio's values, calls export_view {}
// (the view shown last), opens the page in a new window of the Studio's Electron in a session of its own where every
// request other than the page's own file: URL is cancelled and counted, and reads the page's values (E1 to E4: every
// value equal as text; 0 requests). P1: a PNG of V1's page is written into the test's output folder.
//
// No runner is started; ADR 0828's teardown runs in afterAll as a guard.
// Needs rcfd-mcp, with rcfd-runner and rcfd beside it (tests/support/project.ts); without rcfd-mcp the tests are skipped.
import { expect, test, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { cp, rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { launchStudio, type Studio } from '../support/studio.js';
import { copyExample, findMcp, mcpPids, NO_MCP, scratch, stubDialog } from '../support/project.js';
import { killPid } from '../support/rcfd.js';
import { endProjectRunner } from '../support/runner.js';

const mcp = findMcp();
test.skip(!mcp, NO_MCP);
test.describe.configure({ mode: 'serial' });

const RE100 = 'cases/cavity-re100.toml';
const QUIET = 'cases/quiet-cavity.toml';
const FAILED = 'cases/failed-cavity.toml';
const F8C2 = 'r-20261028T152641-f8c2';
const FA11 = 'r-20261128T120000-fa11';
/** ADR 0848 D3: the reason of 600 code points. */
const LONG = [...'F-996: a long reason é '.repeat(30)].slice(0, 600).join('');

const P0 = { kind: 'process', case: QUIET };
const P1 = { kind: 'process', case: RE100, title: 'Cavity' };
const P2 = { kind: 'process', case: FAILED };
const V = (panels: Record<string, unknown>[]) => ({ version: 1, title: 'Process', panels });
const V0 = V([P0]);
const V1 = V([P1]);
const V2 = V([P2]);
const V3 = { ...V([P0, P1, P2]), layout: { columns: 3 } };

let dir = '';
let project = '';
let studio: Studio;
let page: Page;
let client: McpClient | null = null;

/** A minimal MCP client over stdio (as in export-view-f980.spec.ts). */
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
      const t = setTimeout(() => reject(new Error(`${method}: no answer in 120 s`)), 120_000);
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
    if (!r || r.isError === true) throw new Error(`${name}: ${JSON.stringify(m).slice(0, 800)}`);
    return r.structuredContent ?? {};
  }
  close(): void {
    this.child.stdin.end();
    if (this.child.pid) killPid(this.child.pid);
  }
}

async function edit(file: string, set: Record<string, unknown>, reason?: string): Promise<void> {
  const hash = (await client!.ok('read_project_file', { path: file }))['hash'];
  await client!.ok('edit_case', { path: file, base_hash: hash, set, ...(reason === undefined ? {} : { reason }) });
}

/** One panel's values (ADR 0848 D3): its kind and title, then the values of its kind. */
type Values = { kind: string; title: string; v: Record<string, string | null> };

/** The open Studio's values of view `id`, or null while a process panel does not list the steps read_view gives. */
function studioValues(a: { id: string; counts: number[] }): Values[] | null {
  const LI = ['data-step', 'data-step-kind', 'data-phase', 'data-source', 'data-seq', 'data-run', 'data-t'];
  const CHANGE = ['data-actor', 'data-pid', 'data-why', 'data-reason-cut'];
  const root = document.querySelector(`[data-canvas-view="${a.id}"]`);
  if (!root) return null;
  const out: Values[] = [];
  const panels = Array.from(root.querySelectorAll('[data-canvas-panel]'));
  for (const [k, p] of panels.entries()) {
    const kind = p.getAttribute('data-canvas-kind') ?? '';
    const title = p.querySelector('.cv-panel-title')?.textContent ?? '';
    const v: Record<string, string | null> = {};
    const ol = p.querySelector('ol.cv-process');
    if (!ol) return null;
    const items = Array.from(ol.querySelectorAll(':scope > li[data-step]'));
    if (ol.getAttribute('data-steps') !== String(a.counts[k]) || items.length !== a.counts[k]) return null;
    v['steps'] = ol.getAttribute('data-steps');
    v['total'] = ol.getAttribute('data-steps-total');
    items.forEach((li, j) => {
      v[`${j} attributes`] = JSON.stringify(LI.map((n) => li.getAttribute(n)));
      v[`${j} text`] = li.querySelector(':scope > button')?.textContent ?? null;
      const c = li.querySelector(':scope > p.cv-change');
      v[`${j} change`] = c ? JSON.stringify([CHANGE.map((n) => c.getAttribute(n)), c.textContent]) : null;
      v[`${j} facts`] = JSON.stringify(Array.from(li.querySelectorAll(':scope > p.cv-step-fact')).map((f) => f.textContent));
    });
    out.push({ kind, title, v });
  }
  return out;
}

/** The exported page's values, read the same way from its hooks (ADR 0848 D2). */
function pageValues(): Values[] {
  const LI = ['data-step', 'data-step-kind', 'data-phase', 'data-source', 'data-seq', 'data-run', 'data-t'];
  const CHANGE = ['data-actor', 'data-pid', 'data-why', 'data-reason-cut'];
  return Array.from(document.querySelectorAll('.cv-panel')).map((p) => {
    const kind = p.getAttribute('data-kind') ?? '';
    const title = p.querySelector('.cv-panel-title')?.textContent ?? '';
    const v: Record<string, string | null> = {};
    const ol = p.querySelector('ol.cv-process');
    v['steps'] = ol?.getAttribute('data-steps') ?? null;
    v['total'] = ol?.getAttribute('data-steps-total') ?? null;
    Array.from(ol?.querySelectorAll(':scope > li.cv-step') ?? []).forEach((li, j) => {
      v[`${j} attributes`] = JSON.stringify(LI.map((n) => li.getAttribute(n)));
      v[`${j} text`] = li.querySelector('.cv-step-text')?.textContent ?? null;
      const c = li.querySelector('p.cv-change');
      v[`${j} change`] = c ? JSON.stringify([CHANGE.map((n) => c.getAttribute(n)), c.textContent]) : null;
      v[`${j} facts`] = JSON.stringify(Array.from(li.querySelectorAll('p.cv-step-fact')).map((f) => f.textContent));
    });
    return { kind, title, v };
  });
}

/** The exported file opened offline: a new window in a session of its own, every request but the file's cancelled. */
async function openOffline(file: string): Promise<{ page: Page; requests: string[]; close: () => Promise<void> }> {
  const pending = studio.app.waitForEvent('window');
  await studio.app.evaluate(async ({ BrowserWindow, session }, f) => {
    const ses = session.fromPartition('f996-export-offline');
    const g = globalThis as unknown as { f996Requests: string[] };
    g.f996Requests = [];
    ses.webRequest.onBeforeRequest((d, cb) => {
      g.f996Requests.push(d.url);
      cb({ cancel: !d.url.startsWith('file:') });
    });
    const w = new BrowserWindow({ show: false, width: 1440, height: 900, webPreferences: { session: ses } });
    await w.loadFile(f);
  }, file);
  const pg = await pending;
  await pg.waitForLoadState('load');
  const requests = await studio.app.evaluate(() => (globalThis as unknown as { f996Requests: string[] }).f996Requests);
  return { page: pg, requests, close: () => pg.close() };
}

/** E1 to E4: show `view`, read the Studio, export, open offline, compare; `shot` writes P1's PNG. */
async function compare(tag: string, view: Record<string, unknown>, shot?: string): Promise<void> {
  const shown = await client!.ok('show_view', { view, reason: `F-996 e2e ${tag}` });
  const id = shown['id'] as string;
  const read = await client!.ok('read_view', {});
  const panels = (view['panels'] as unknown[]).length;
  const got = (read['process'] as { panel: number; steps: unknown[] }[]) ?? [];
  const counts = Array.from({ length: panels }, (_, k) => got.find((x) => x.panel === k)?.steps.length ?? -1);
  const handle = await page.waitForFunction(studioValues, { id, counts }, { polling: 100, timeout: 60_000 });
  const inStudio = (await handle.jsonValue()) as Values[];
  const t0 = Date.now();
  const r = await client!.ok('export_view', { reason: `F-996 e2e ${tag}` });
  const ms = Date.now() - t0;
  const file = path.join(project, r['path'] as string);
  console.log(`${tag}: steps ${JSON.stringify(counts)}; exported ${String(r['path'])}, ${String(r['bytes'])} bytes, in ${ms} ms`);
  const off = await openOffline(file);
  const inPage = await off.page.evaluate(pageValues);
  const others = off.requests.filter((u) => u !== off.requests[0] || !u.startsWith('file:'));
  console.log(`${tag}: requests ${JSON.stringify(off.requests)}; other than the page's own: ${others.length}`);
  if (shot) {
    try {
      // ADR 0848 amendment 4: the hidden window shown without focus and captured by the main process
      const png = await studio.app.evaluate(async ({ BrowserWindow }, f) => {
        const w = BrowserWindow.getAllWindows().find((x) => decodeURIComponent(x.webContents.getURL()).replace(/\\/g, '/').endsWith(f));
        if (!w) throw new Error(`no window of ${f}`);
        w.showInactive();
        await new Promise((r) => setTimeout(r, 500));
        return (await w.webContents.capturePage()).toPNG().toString('base64');
      }, (r['path'] as string).replace(/\\/g, '/'));
      writeFileSync(shot, Buffer.from(png, 'base64'));
      console.log(`${tag}: P1 PNG written to ${shot}`);
    } catch (e) {
      console.log(`${tag}: P1 PNG not written: ${e instanceof Error ? e.message : String(e)}`);
    }
  }
  await off.close();
  const misses: string[] = [];
  expect(inStudio.length).toBe(panels);
  expect(inPage.length).toBe(panels);
  let values = 0;
  inStudio.forEach((s, i) => {
    const p = inPage[i]!;
    if (s.kind !== p.kind) misses.push(`panel ${i}: kind ${s.kind} against ${p.kind}`);
    if (s.title !== p.title) misses.push(`panel ${i}: title ${s.title} against ${p.title}`);
    const keys = new Set([...Object.keys(s.v), ...Object.keys(p.v)]);
    for (const k of keys) {
      const sv = s.v[k] ?? null;
      const pv = p.v[k] ?? null;
      values++;
      if (sv !== pv) {
        console.log(`${tag} panel ${i} ${k}: Studio ${String(sv)}, page ${String(pv)} MISS`);
        misses.push(`panel ${i} ${k}: Studio ${String(sv)}, page ${String(pv)}`);
      }
    }
  });
  console.log(`${tag}: ${values} values compared, ${misses.length} differ`);
  expect(misses).toEqual([]);
  expect(others).toEqual([]);
}

test.beforeAll(async () => {
  dir = await scratch('export-f996');
  project = await copyExample('quick-start', dir);
  // ADR 0848 D3, items 1 and 3 (the files)
  await cp(path.join(project, RE100), path.join(project, QUIET));
  await cp(path.join(project, RE100), path.join(project, FAILED));
  const from = path.join(project, 'runs', F8C2);
  const to = path.join(project, 'runs', FA11);
  await cp(from, to, { recursive: true });
  const run = JSON.parse(readFileSync(path.join(to, 'run.json'), 'utf8')) as Record<string, unknown>;
  writeFileSync(path.join(to, 'run.json'), JSON.stringify({ ...run, id: FA11, case: FAILED }, null, 2));
  const status = JSON.parse(readFileSync(path.join(to, 'status.json'), 'utf8')) as Record<string, unknown>;
  writeFileSync(path.join(to, 'status.json'), JSON.stringify({ ...status, state: 'failed' }, null, 2));
  const first = readFileSync(path.join(from, 'events.jsonl'), 'utf8').split('\n').slice(0, 4);
  const added = [
    { kind: 'warning', event: 'warning', message: 'the residual of p rose for 20 steps', t: '2026-10-28T15:26:42.500000000Z' },
    { kind: 'stop', event: 'stop', reason: 'diverged', t: '2026-10-28T15:26:42.600000000Z' },
    { kind: 'state', event: 'state', from: 'running', to: 'failed', state: 'failed', reason: 'diverged: the residual of p rose above 1e+10', t: '2026-10-28T15:26:42.700000000Z' },
  ].map((x) => JSON.stringify(x));
  writeFileSync(path.join(to, 'events.jsonl'), `${[...first, ...added].join('\n')}\n`);
  studio = await launchStudio({ RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  page = studio.page;
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  await stubDialog(studio.app, project);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 30_000 });
  client = await McpClient.start(mcp!, project);
  // ADR 0848 D3, items 2 and 3 (through the tools)
  await edit(RE100, { 'physics.nu': 0.02 }, 'F-996: set-up');
  await edit(RE100, { 'solver.max_iterations': 400 });
  const hash = (await client.ok('read_project_file', { path: RE100 }))['hash'];
  await client.ok('refine_case_mesh', { case: RE100, factor: 2, base_hash: hash, reason: 'F-996: mesh' });
  // ADR 0848 amendment 2: the tools refuse a reason over 500 characters, so the long reason is a line written by hand
  await edit(FAILED, { 'physics.nu': 0.005 }, 'F-996: failed set-up');
  const journal = path.join(project, '.rcfd', 'edits.jsonl');
  const text = readFileSync(journal, 'utf8');
  const last = JSON.parse(text.trimEnd().split('\n').pop()!) as { t: string; seq: number };
  const line = {
    kind: 'edit',
    t: last.t,
    seq: last.seq + 1,
    path: FAILED,
    who: 'edit_case',
    actor: { client: 'mcp', instance: { pid: 4242, started: '2026-11-28T00:00:00Z' } },
    changes: [{ path: 'physics.nu', old: 0.005, new: 0.004 }],
    reason: LONG,
  };
  writeFileSync(journal, `${text}${JSON.stringify(line)}\n`);
});

test.afterAll(async () => {
  try {
    client?.close();
    await studio?.app.close();
    for (const p of mcpPids(project)) killPid(p);
  } finally {
    // ADR 0828: a runner of the project, if any were started, ended before the folder is removed
    await endProjectRunner(project);
    await rm(dir, { recursive: true, force: true }).catch(() => undefined);
  }
});

test('E1: a case with no steps', async () => {
  await compare('E1', V0);
});

test('E2: changed steps and a finished run', async () => {
  await compare('E2', V1, test.info().outputPath('f996-v1.png'));
});

test('E3: a failed step, a warning, a stop and a reason cut at 500', async () => {
  await compare('E3', V2);
});

test('E4: the three process panels in one view', async () => {
  await compare('E4', V3);
});
