// F-1370 (ADR 1460 amendment 5): the way of the project's states does not stand still.
//
// H3: while states keep coming, faster than the window can draw them, it goes on drawing them, and the last is drawn soon
// after it came (the title of the canvas changes, nothing is made anew: amendment 6): a state drawn in slices (startTransition) is put off by the next one, but not for ever.
// H4: the main process sends states to a page that is reloading, or whose renderer is gone, without waiting for it, and
// the application still ends.
// Not covered: a renderer that crashes while the system writes a core dump of it (hosted Ubuntu). It is not gone for more
// than 40 s then, and the Studio does not learn of the crash (ADR 1475, addendum 3; F-1402). H4 ends it by SIGKILL.
//
// The states are the engine's own: quick-start with a canvas shown by show_view, as canvas-f977.spec.ts does it.
// Its panels need no graphics: a view thrown away while it makes its WebGPU renderer can stop the page inside Chromium
// (ADR 1460 addendum 2), which is not what is tested here.
import { expect, test } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { rm } from 'node:fs/promises';
import readline from 'node:readline';
import path from 'node:path';
import { launchStudio, type Studio } from '../support/studio.js';
import { copyExample, findMcp, mcpPids, NO_MCP, scratch, stubDialog } from '../support/project.js';
import { killPid } from '../support/rcfd.js';

const mcp = findMcp();
test.skip(!mcp, NO_MCP);
test.describe.configure({ mode: 'serial' });

const CHANNEL = 'studio.project-answer';
const RE100 = 'r-20261028T152641-f8c2';
const EVERY_MS = 5;
const FOR_MS = 10_000;
const SLOWER = 10;
/** React gives a transition up to 5 s before it draws it in one go (react-dom 19.3.1, computeExpirationTime). */
const GAP_MS = 6000;
const LAST_MS = 1000;
const ANSWER_MS = 1000;
const END_MS = 10_000;

/** A minimal MCP client over stdio (as in canvas-f976.spec.ts). */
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


type Sent = { line: number; state: { project: { canvas?: { id: string; view: { title?: string } } } } };
type Main = typeof globalThis & { __last1370?: Sent; __count1370?: number };

let dir = '';
let project = '';
let studio: Studio | null = null;
let client: McpClient | null = null;

async function start(): Promise<Studio> {
  const s = await launchStudio({ RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  await stubDialog(s.app, project);
  // the last state sent, and how many
  await s.app.evaluate(({ BrowserWindow }, channel) => {
    const g = globalThis as Main;
    g.__count1370 = 0;
    const contents = BrowserWindow.getAllWindows()[0]!.webContents;
    const own = Object.getPrototypeOf(contents).send as typeof contents.send;
    contents.send = (c: string, ...args: unknown[]) => {
      const m = args[1] as { type: string; state: Sent['state'] } | undefined;
      if (c === channel && m?.type === 'state') {
        g.__count1370!++;
        if (m.state.project) g.__last1370 = { line: args[0] as number, state: m.state };
      }
      own.call(contents, c, ...args);
    };
  }, CHANNEL);
  await s.page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(s.page.locator('.ph-ptab')).toBeVisible({ timeout: 30_000 });
  return s;
}

const show = (title: string) =>
  client!.ok('show_view', { view: { version: 1, title, panels: [{ kind: 'case', case: 'cases/cavity-re100.toml' }, { kind: 'table', runs: [RE100] }] }, reason: 'F-1370' });
const states = () => studio!.app.evaluate(() => (globalThis as Main).__count1370!);

test.beforeAll(async () => {
  dir = await scratch('project-states-f1370');
  project = await copyExample('quick-start', dir);
  client = await McpClient.start(mcp!, project);
});

test.afterAll(async () => {
  client?.close();
  if (studio) await studio.app.close().catch(() => undefined);
  for (const p of mcpPids(project)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

test('H3b: states that keep coming are drawn on the way, and the last one soon after it came', async () => {
  studio = await start();
  const { app, page } = studio;
  const id = (await show('F-1370'))['id'] as string;
  await expect(page.locator(`[data-canvas-view="${id}"]`)).toBeVisible();
  await page.evaluate(() => {
    const w = window as unknown as { __drawn: { id: string; t: number }[] };
    w.__drawn = [];
    const note = () => {
      const at = document.querySelector('.cv-title')?.textContent ?? '';
      if (at !== w.__drawn.at(-1)?.id) w.__drawn.push({ id: at, t: Date.now() });
    };
    new MutationObserver(note).observe(document.body, { subtree: true, childList: true, characterData: true });
  });
  // slow enough that a state comes before the one before it is drawn
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Emulation.setCPUThrottlingRate', { rate: SLOWER });
  const sent = await app.evaluate(
    async ({ BrowserWindow }, a) => {
      const { line, state } = (globalThis as Main).__last1370!;
      const contents = BrowserWindow.getAllWindows()[0]!.webContents;
      const own = Object.getPrototypeOf(contents).send as typeof contents.send;
      const t0 = Date.now();
      let n = 0;
      const canvas = state.project.canvas!;
      const say = (title: string) => own.call(contents, a.channel, line, { type: 'state', state: { ...state, project: { ...state.project, canvas: { ...canvas, view: { ...canvas.view, title } } } } });
      await new Promise<void>((done) => {
        const t = setInterval(() => {
          say(`f1370-${n++}`);
          if (Date.now() - t0 >= a.forMs) {
            clearInterval(t);
            done();
          }
        }, a.everyMs);
      });
      say('f1370-last');
      return { t0, last: Date.now(), n };
    },
    { channel: CHANNEL, everyMs: EVERY_MS, forMs: FOR_MS },
  );
  await expect(page.locator('.cv-title')).toHaveText('f1370-last', { timeout: 20_000 });
  await cdp.send('Emulation.setCPUThrottlingRate', { rate: 1 });
  await cdp.detach();
  const drawn = (await page.evaluate(() => (window as unknown as { __drawn: { id: string; t: number }[] }).__drawn)).filter((d) => d.id.startsWith('f1370-'));
  const at = drawn.find((d) => d.id === 'f1370-last')!.t;
  const times = [sent.t0, ...drawn.map((d) => d.t)];
  const gap = Math.max(...times.slice(1).map((t, i) => t - times[i]!));
  console.log(`H3b: ${sent.n} states in ${sent.last - sent.t0} ms, ${drawn.length} drawn, longest time without one ${gap} ms, the last drawn ${at - sent.last} ms after it was sent`);
  expect(drawn.length, 'faster than the window can draw them').toBeLessThan(sent.n / 2);
  expect(gap).toBeLessThanOrEqual(GAP_MS);
  expect(at - sent.last).toBeLessThanOrEqual(LAST_MS);
});

test('H4: states sent to a page that is reloading reach the new page, and the main process does not wait', async () => {
  const { app, page } = studio!;
  for (let i = 0; i < 5; i++) {
    const reload = page.reload();
    const shown = show(`reload ${i}`);
    const t0 = Date.now();
    await app.evaluate(() => 1);
    expect(Date.now() - t0, 'the main process answers').toBeLessThanOrEqual(ANSWER_MS);
    await reload;
    const id = (await shown)['id'] as string;
    await expect(page.locator(`[data-canvas-view="${id}"]`)).toBeVisible();
  }
});

test('H4: states sent while the window is closing: the application ends', async () => {
  const { app } = studio!;
  // refused once the Studio has said that it closes the project: then there is no state to send
  const more = Promise.allSettled([show('closing 1'), show('closing 2'), show('closing 3')]);
  const t0 = Date.now();
  await app.close();
  const ms = Date.now() - t0;
  studio = null;
  await more;
  console.log(`H4: ended ${ms} ms after close`);
  expect(ms).toBeLessThanOrEqual(END_MS);
});

test('H4: a page whose renderer is gone: states go on, the main process answers, the application ends', async () => {
  studio = await start();
  const { app } = studio;
  await show('before');
  await expect.poll(states).toBeGreaterThan(0);
  await app.evaluate(({ BrowserWindow }) => {
    const c = BrowserWindow.getAllWindows()[0]!.webContents;
    return new Promise<void>((gone) => {
      c.once('render-process-gone', () => gone());
      // not forcefullyCrashRenderer(): where the system writes a core dump of it (hosted Ubuntu), the renderer is not gone
      // for more than 40 s, and Electron is not told that it has crashed (ADR 1475, addendum 3; F-1402)
      process.kill(c.getOSProcessId(), 'SIGKILL');
    });
  });
  for (let i = 0; i < 5; i++) {
    await show(`gone ${i}`);
    const t0 = Date.now();
    await app.evaluate(() => 1);
    expect(Date.now() - t0, 'the main process answers').toBeLessThanOrEqual(ANSWER_MS);
  }
  const t0 = Date.now();
  await app.close();
  const ms = Date.now() - t0;
  studio = null;
  console.log(`H4: ended ${ms} ms after close, its renderer gone`);
  expect(ms).toBeLessThanOrEqual(END_MS);
});
