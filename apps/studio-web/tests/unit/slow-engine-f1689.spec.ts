// F-1689 (ADR 1773 D3 to D7): a slow engine is not a failed one. No Electron.
//
// - R6: a stand-in engine, a process that takes six times the limit of a call to start and to read; the project opens.
// - R7: a request without a limit waits for its answer.
// - R8: the opening of a project waits, with screens only for the windows too; an engine that ends is started once more.
// - R9: the small window that says that the project is being read.
// - R10: after a final failure the project is closed before the reason is shown.
import { expect, test } from '@playwright/test';
import { chmod, mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { PassThrough } from 'node:stream';
import { ProjectHome } from '../../src/main/project/home.js';
import { ProjectServer, StartFailure, type ProjectServerLike } from '../../src/main/project/server.js';
import { ProjectSession } from '../../src/main/project/session.js';
import { afterFailure, READING_MS, ScreensLife } from '../../src/main/screens.js';
import { RpcConnection, RpcError } from '../../src/main/service/rpc.js';
import type { ProjectState } from '../../src/shared/project.js';
import { until } from '../support/fake-service.js';

const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));

/** A folder with windows, taken away after `use`. */
async function folderOf(use: (folder: string) => Promise<void>): Promise<void> {
  const folder = await mkdtemp(path.join(os.tmpdir(), 'rcfd-f1689-'));
  try {
    await mkdir(path.join(folder, '.rcfd', 'windows'), { recursive: true });
    await use(folder);
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
}

const LIMIT = 100;
/** Answers in order; the start and the first reading take six times the limit, and so does run_status. */
const STAND_IN = `
const slow = (m) => m.method === 'initialize' || m.params.name === 'run_status' || (m.params.name === 'read_feed' && m.params.arguments.since === undefined);
let last = Promise.resolve();
require('node:readline').createInterface({ input: process.stdin }).on('line', (line) => {
  const m = JSON.parse(line);
  if (m.id === undefined) return;
  last = last.then(() => new Promise((done) => setTimeout(done, slow(m) ? ${6 * LIMIT} : 0))).then(() => {
    const result = m.method === 'initialize' ? { serverInfo: { name: 'stand-in', version: '1' } } : { structuredContent: { cursor: 0, entries: [], windows: [{ name: 'a', open: false }] } };
    process.stdout.write(JSON.stringify({ jsonrpc: '2.0', id: m.id, result }) + '\\n');
  });
});
`;

test('R6: a project opens with an engine that is slower than the limit of a call', async () => {
  test.skip(process.platform === 'win32', 'ADR 1773: the stand-in engine is a script, which Windows does not start as a program');
  await folderOf(async (folder) => {
    const exe = path.join(folder, 'engine');
    await writeFile(exe, `#!${process.execPath}\n${STAND_IN}`);
    await chmod(exe, 0o755);
    const home = new ProjectHome({
      engine: { configured: true, path: exe } as never,
      recent: { load: async () => [], save: async () => undefined },
      pickFolder: async () => null,
      screens: true,
      pollMs: 60_000,
      startServer: (e, f) => ProjectServer.start(e, f, Infinity, { canvas: true, screens: true, callTimeoutMs: LIMIT }),
    });
    try {
      await home.open(folder);
      expect(home.state.failure).toBeNull();
      expect(home.state.project?.sceneWindows?.windows.map((w) => w.name)).toEqual(['a']);
      // once it is open a call has its limit again
      await expect(home.query('run_status', {})).rejects.toMatchObject({ code: 'timeout' });
    } finally {
      await home.shutdown();
    }
  });
});

test('R7: a request without a limit waits, and sets no timer', async () => {
  const [input, output] = [new PassThrough(), new PassThrough()];
  const warnings: string[] = [];
  const warned = (w: Error) => void warnings.push(w.name);
  process.on('warning', warned);
  const c = new RpcConnection(input, output, { timeoutMs: 20 });
  const slow = c.request('slow', {}, Infinity);
  await expect(c.request('usual')).rejects.toMatchObject({ code: 'timeout' });
  await wait(80);
  input.write('{"jsonrpc":"2.0","id":1,"result":7}\n');
  expect(await slow).toBe(7);
  // the end of the engine ends the wait
  const never = c.request('never', {}, Infinity);
  c.close('it ended');
  await expect(never).rejects.toMatchObject({ code: 'disconnected' });
  process.off('warning', warned);
  expect(warnings).toEqual([]);
});

/** Slow unless it is told to be waited for; `fails` instead of the first reading. */
class Slow implements ProjectServerLike {
  readonly info = { name: 'rcfd', version: '0' };
  readonly exited = false;
  patient = false;
  constructor(private readonly fails: Error | null = null) {}
  async call(tool: string): Promise<unknown> {
    if (tool === 'read_feed' && this.fails) throw this.fails;
    const waited = this.patient;
    await wait(waited ? 40 : 20);
    if (!waited) throw new RpcError('timeout', `${tool}: no reply`);
    return { cursor: 0, entries: [], windows: [{ name: 'a', open: false }] };
  }
  onExit(): void {}
  async close(): Promise<void> {}
}

test('R8: the opening waits for a slow engine, starts one that ended once more, and says an error at once', async () => {
  await folderOf(async (folder) => {
    const open = async (servers: (Slow | Error)[]) => {
      let starts = 0;
      const startServer = async () => {
        const s = servers[starts++]!;
        if (s instanceof Error) throw s;
        return s;
      };
      const deps = { startServer, listFiles: async () => ({ names: [], total: 0 }), now: () => '', pollMs: 60_000, windowsToo: true };
      const r = await ProjectSession.open(folder, '/e/rcfd-mcp', deps, () => undefined).catch((e: Error) => e);
      return { r, starts: () => starts };
    };
    const ended = () => new Slow(new RpcError('disconnected', 'it ended'));
    for (const [servers, starts] of [
      [[new Slow()], 1],
      [[ended(), new Slow()], 2],
    ] as const) {
      const { r, starts: n } = await open([...servers]);
      expect(r).toBeInstanceOf(ProjectSession);
      const s = r as ProjectSession;
      expect(s.view.sceneWindows?.windows.map((w) => w.name)).toEqual(['a']);
      expect([s.view.infoError, s.view.runs.error, s.view.trash?.error]).toEqual([null, null, null]);
      expect(n()).toBe(starts);
      expect(servers.at(-1)!.patient).toBe(false);
      await s.close();
    }
    for (const [servers, starts, says] of [
      [[ended(), ended(), new Slow()], 2, 'it ended'],
      [[new Slow(new RpcError(1100, 'cannot be listed')), new Slow()], 1, 'cannot be listed'],
      [[new StartFailure('not_a_project', 'not an rcfd project', null), new Slow()], 1, 'not an rcfd project'],
    ] as const) {
      const { r, starts: n } = await open([...servers]);
      expect((r as Error).message).toBe(says);
      expect(n()).toBe(starts);
    }
  });
});

const READING = 40;
const opening = { opening: '/p', failure: null, project: null } as unknown as ProjectState;
const opened = { opening: null, failure: null, project: { liveness: { live: true, since: '' }, sceneWindows: { windows: [{ name: 'a', open: true }], raised: null, error: null } } } as unknown as ProjectState;
const failure = { opening: null, project: null, failure: { kind: 'engine', folder: '/p', message: 'it ended', detail: null } } as unknown as ProjectState;

function life() {
  const did: string[] = [];
  const l: ScreensLife = new ScreensLife(
    {
      open: async () => undefined,
      close: async () => void did.push('close'),
      reconnect: async () => undefined,
      list: async () => null,
      // the native window says its own end too
      reading: { show: () => void did.push('show'), hide: () => (did.push('hide'), l.readingClosed()) },
      end: (why) => void did.push(why === null ? 'end' : `end: ${why}`),
    },
    60_000,
    READING,
  );
  return { l, did };
}

test('R9: a small window says that the project is being read, when that takes long', async () => {
  expect(READING_MS).toBe(5000);
  const quick = life();
  quick.l.update(opening);
  quick.l.update(opened);
  await wait(3 * READING);
  expect(quick.did).toEqual([]);

  const slow = life();
  slow.l.update(opening);
  slow.l.update(opening);
  await until(() => (slow.did.length > 0 ? true : null), 5000, 'the window');
  await wait(3 * READING);
  slow.l.update(opening);
  expect(slow.did).toEqual(['show']);
  slow.l.update(opened);
  slow.l.update(opened);
  expect(slow.did).toEqual(['show', 'hide']);

  const failed = life();
  failed.l.update(opening);
  await until(() => (failed.did.length > 0 ? true : null), 5000, 'the window');
  failed.l.update(failure);
  expect(failed.did).toEqual(['show', 'hide', 'end: it ended']);

  const closed = life();
  closed.l.update(opening);
  closed.l.readingClosed();
  expect(closed.did).toEqual([]);
  await until(() => (closed.did.length > 0 ? true : null), 5000, 'the window');
  closed.l.readingClosed();
  closed.l.update(opened);
  expect(closed.did).toEqual(['show', 'hide', 'end']);
});

test('R10: after a failure the project is closed before the reason stands on the screen', async () => {
  for (const [say, last] of [
    [async () => true, 'again'],
    [async () => false, 'end'],
    [() => Promise.reject(new Error('no screen')), 'end'],
  ] as const) {
    const did: string[] = [];
    await afterFailure({
      close: async () => {
        await wait(10);
        did.push('close');
        throw new Error('it was gone');
      },
      say: () => (did.push('say'), say()),
      again: () => void did.push('again'),
      end: () => void did.push('end'),
    });
    expect(did).toEqual(['close', 'say', last]);
  }
});
