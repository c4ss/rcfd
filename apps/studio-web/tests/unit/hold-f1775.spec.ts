// F-1775 (ADR 1831): the hold of the person's hand on the clock lasts until the windows have been read again, and it always ends.
//
// - A1, A2: no state of the replay that was read before the engine knew of the touch is shown after it: not one whose last
//   page says ready as the command ends, and not one whose read was under way then.
// - B1: a new read that fails, a refused command and one that throws end the hold too.
// - B2: a page that never says ready is waited for no longer than the time to wait, also when that ran out during the hold.
// - B3: after a new read that failed the replay goes on.
import { expect, test } from '@playwright/test';
import { mkdirSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import type { WindowOutcome } from '../../src/shared/windows.js';
import { ProjectSession } from '../../src/main/project/session.js';
import type { ProjectServerLike } from '../../src/main/project/server.js';
import { Together } from '../../src/main/project/together.js';
import { until } from '../support/fake-service.js';
import { scratch } from '../support/project.js';

const PAGES = ['history', 'wing'];

/** A promise that is settled from outside. */
function gate<T>() {
  let open!: (v: T) => void;
  let fail!: (e: Error) => void;
  const wait = new Promise<T>((a, b) => ((open = a), (fail = b)));
  return { wait, open, fail };
}

/** A session with two windows on a replay, and an engine whose answers are given by hand when `byHand` is on. */
async function replay(tag: string, work: (o: Replay) => Promise<void>): Promise<void> {
  const folder = await scratch(`hold-f1775-${tag}`);
  mkdirSync(path.join(folder, '.rcfd', 'windows'), { recursive: true });
  const o = new Replay();
  try {
    o.s = await ProjectSession.open(
      folder,
      '/e/rcfd-mcp',
      { startServer: async () => o.server, listFiles: async () => ({ names: [], total: 0 }), now: () => '', pollMs: 20 },
      (v) => {
        const stage = v.stage;
        if (!stage || stage.shown < stage.n || stage.n === o.last) return;
        o.last = stage.n;
        o.shown.push(stage.clock.snapshot!);
      },
    );
    await until(() => (o.s.view.stage ? true : null), 5000, 'the first state');
    for (const p of PAGES) o.s.together.ready(p, o.s.view.stage!.n);
    await work(o);
  } finally {
    await o.s?.close();
    await rm(folder, { recursive: true, force: true });
  }
}

class Replay {
  s!: ProjectSession;
  /** The snapshots that the windows were let show. */
  readonly shown: number[] = [];
  last = 0;
  /** Where the engine's clock is, and whether it plays. */
  clock: { mode: 'playing' | 'held'; snapshot: number; next_ms?: number } = { mode: 'playing', snapshot: 7 };
  /** Reads under way; each has the clock of its beginning. */
  readonly reads: { done: () => void; fail: () => void }[] = [];
  byHand = false;
  readonly server: ProjectServerLike = {
    info: { name: 'rcfd', version: '0' },
    exited: false,
    call: async (tool) => {
      if (tool === 'read_feed') return { cursor: 0, entries: [], next: null, dropped: 0 };
      if (tool !== 'list_windows') return {};
      const windows = PAGES.map((name) => ({ name, open: true, pinned: false, place: 'left' }));
      const answer = { windows, stage: { clock: { ...this.clock }, held: {} } };
      if (this.byHand) {
        const g = gate<void>();
        this.reads.push({ done: () => g.open(), fail: () => g.fail(new Error('no answer')) });
        await g.wait;
      }
      return answer;
    },
    onExit: () => undefined,
    close: async () => undefined,
  };

  /** The read that has begun as number `k`, when it has. */
  read(k: number): Promise<{ done: () => void; fail: () => void }> {
    return until(() => this.reads[k - 1] ?? null, 5000, `read ${k}`);
  }
  /** State `n` has been read. */
  async state(n: number): Promise<void> {
    await until(() => (this.s.view.stage!.n >= n ? true : null), 5000, `state ${n}`);
  }
  ready(n: number, pages = PAGES): void {
    for (const p of pages) this.s.together.ready(p, n);
  }
}

test('A1: a state that waits for a page as the command ends is not shown', async () => {
  await replay('a1', async (o) => {
    const first = o.s.view.stage!.n;
    o.byHand = true;
    o.clock = { mode: 'playing', snapshot: 8 };
    void o.s.readWindows(undefined, 'tick');
    (await o.read(1)).done();
    await o.state(first + 1);
    o.ready(first + 1, ['wing']);
    const before = o.shown.length;
    const command = gate<WindowOutcome>();
    const all = o.s.byHand(true, () => command.wait);
    o.clock = { mode: 'held', snapshot: 0 };
    command.open({ ok: true });
    const next = await o.read(2);
    // the second page is ready only now, for the state of the replay
    o.ready(first + 1);
    expect(o.shown.slice(before), 'nothing from before the touch').toEqual([]);
    next.done();
    expect(await all).toEqual({ ok: true, n: first + 2 });
    o.ready(first + 2);
    expect(o.shown.slice(before)).toEqual([0]);
  });
});

test('A2: a read of the replay that is under way as the command ends is not shown', async () => {
  await replay('a2', async (o) => {
    const first = o.s.view.stage!.n;
    const before = o.shown.length;
    o.byHand = true;
    o.clock = { mode: 'playing', snapshot: 8 };
    void o.s.readWindows(undefined, 'tick');
    const old = await o.read(1);
    const command = gate<WindowOutcome>();
    const all = o.s.byHand(true, () => command.wait);
    o.clock = { mode: 'held', snapshot: 0 };
    command.open({ ok: true });
    await new Promise((done) => setTimeout(done, 20));
    old.done();
    await o.state(first + 1);
    o.ready(first + 1);
    expect(o.shown.slice(before), 'nothing from before the touch').toEqual([]);
    (await o.read(2)).done();
    expect(await all).toEqual({ ok: true, n: first + 2 });
    o.ready(first + 2);
    expect(o.shown.slice(before)).toEqual([0]);
  });
});

test('B1: the hold ends after a read that failed, a command that was refused and one that threw', async () => {
  await replay('b1', async (o) => {
    const go = async (snapshot: number) => {
      const n = o.s.view.stage!.n + 1;
      o.clock = { mode: 'held', snapshot };
      await o.s.readWindows(undefined, 'now');
      o.ready(n);
      expect(o.shown.at(-1)).toBe(snapshot);
    };
    o.byHand = true;
    const all = o.s.byHand(true, async () => ({ ok: true }));
    (await o.read(1)).fail();
    expect((await all).ok).toBe(true);
    o.byHand = false;
    await go(3);
    expect(await o.s.byHand(true, async () => ({ ok: false, message: 'refused' }))).toEqual({ ok: false, message: 'refused' });
    await go(4);
    await expect(o.s.byHand(true, () => Promise.reject(new Error('no process')))).rejects.toThrow('no process');
    await go(5);
  });
});

test('B2: a page that never says ready is not waited for for ever', async () => {
  const shown: number[] = [];
  const t: Together = new Together(() => shown.push(t.shown), 50);
  const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
  t.ready('a', 0);
  t.ready('b', 0);
  t.hold();
  t.next(['a', 'b']);
  t.ready('a', 1);
  // the time to wait runs out while the person's command is on its way
  await wait(150);
  expect([t.shown, shown]).toEqual([0, []]);
  t.release();
  expect(t.shown, 'b may still come').toBe(0);
  await wait(150);
  expect([t.shown, shown]).toEqual([1, [1]]);
  // all are ready before the hold ends: shown as it ends; and of two hands the second counts
  t.hold();
  t.hold();
  t.next(['a', 'b']);
  t.ready('a', 2);
  t.release();
  expect(t.shown).toBe(1);
  t.release();
  expect([t.shown, shown]).toEqual([2, [1, 2]]);
  t.stop();
});

test('B3: a replay goes on after a new read that failed', async () => {
  await replay('b3', async (o) => {
    o.byHand = true;
    o.clock = { mode: 'playing', snapshot: 8, next_ms: 10 };
    void o.s.readWindows(undefined, 'tick');
    (await o.read(1)).done();
    await o.state(o.last + 1);
    const n = o.s.view.stage!.n;
    o.ready(n);
    (await o.read(2)).done();
    await o.state(n + 1);
    o.ready(n + 1);
    const all = o.s.byHand(true, async () => ({ ok: true }));
    // the read of the replay that may have begun already, and the new one
    const begun = o.reads.length;
    for (let k = 3; k <= begun; k++) (await o.read(k)).fail();
    (await o.read(begun + 1)).fail();
    await all;
    const after = o.reads.length;
    (await o.read(after + 1)).done();
  });
});
