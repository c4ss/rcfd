// F-1423 (ADR 1566): a hold that begins and is given back between two looks of the page, without a window.
//
// - H3: the class behind the camera and the frame, in every order of up to 7 events of a model of the engine, its states and
//   their way to the page: it follows Claude in no order where a touch is not yet in the state shown or the engine has the
//   hold; when all has arrived it follows if and only if the engine has no hold.
// - H4: the answer to a command names the first state read after it, also when that read failed or was not needed.
// - H5: the frame of a window is not moved while it is held or touched; a place that had to wait is taken afterwards.
import { expect, test } from '@playwright/test';
import { mkdirSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import type { ProjectView } from '../../src/shared/project.js';
import { Grip } from '../../src/shared/grip.js';
import type { SceneWindow, WindowOutcome } from '../../src/shared/windows.js';
import { ProjectSession } from '../../src/main/project/session.js';
import type { ProjectServerLike } from '../../src/main/project/server.js';
import { SceneWindowSet } from '../../src/main/windows.js';
import { Hand } from '../../src/renderer/scene/hand.js';
import { until } from '../support/fake-service.js';
import { scratch } from '../support/project.js';

const EVENTS = ['touch', 'request', 'commit', 'answer', 'lost', 'same', 'look', 'show'] as const;
type Event = (typeof EVENTS)[number];
/** All that a promise of the class waits for has run. */
const settle = async () => {
  for (let i = 0; i < 6; i++) await Promise.resolve();
};

/** The engine, the main process that reads it, and the page. */
class Model {
  held = false;
  /** Touches, those that the engine knows, and those that the state shown knows. */
  touches = 0;
  known = 0;
  n = 0;
  readonly onTheWay: { n: number; held: boolean; known: number }[] = [];
  shown = { n: 0, held: false, known: 0 };
  /** The state read last. */
  last = this.shown;
  /** The command on its way: how many touches it stands for, whether the engine has carried it out, and changed nothing by it. */
  command: { of: number; done: boolean; same: boolean; reply: (r: WindowOutcome) => void } | null = null;
  readonly grip = new Grip(
    () => new Promise((reply) => (this.command = { of: this.touches, done: false, same: false, reply })),
    () => undefined,
  );

  private look(): number {
    this.last = { n: ++this.n, held: this.held, known: this.known };
    this.onTheWay.push(this.last);
    return this.n;
  }

  /** False when the event cannot happen now. */
  async do(e: Event): Promise<boolean> {
    const c = this.command;
    if (e === 'touch') {
      this.touches++;
      this.grip.touch();
    } else if (e === 'request') {
      if (!this.held) return false;
      this.held = false;
    } else if (e === 'commit') {
      if (!c || c.done) return false;
      c.same = this.held;
      c.done = this.held = true;
      this.known = c.of;
    } else if (e === 'answer' || e === 'lost') {
      if (!c?.done) return false;
      this.command = null;
      c.reply({ ok: true, n: e === 'answer' ? this.look() : this.n + 1 });
    } else if (e === 'same') {
      // the main process has the hold already: it reads nothing
      if (!c?.same || !this.last.held) return false;
      this.command = null;
      c.reply({ ok: true, n: this.n });
    } else if (e === 'look') this.look();
    else {
      const s = this.onTheWay.shift();
      if (!s) return false;
      this.shown = s;
    }
    await settle();
    return true;
  }

  get follows(): boolean {
    return this.grip.follows(this.shown.n, this.shown.held);
  }
}

test('H3: in every order of touches, requests, states and answers the camera follows only when nobody holds it', async () => {
  test.setTimeout(300_000);
  let orders = 0;
  let short = 0;
  const wrong: string[] = [];
  const go = async (events: readonly Event[]): Promise<void> => {
    const m = new Model();
    let seen = false;
    for (const e of events) {
      if (!(await m.do(e))) return;
      seen ||= m.shown.held;
      if (m.follows && (m.held || m.shown.known < m.touches)) wrong.push(`${events.join(' ')}: follows a held camera`);
    }
    orders++;
    const gave = events.includes('request') && !seen;
    // all that is on its way arrives
    while (m.command) await m.do(m.command.done ? 'answer' : 'commit');
    await m.do('look');
    while (m.onTheWay.length > 0) {
      await m.do('show');
      if (m.follows && m.held) wrong.push(`${events.join(' ')}: follows a held camera at the end`);
    }
    if (m.follows === m.held) wrong.push(`${events.join(' ')}: ends ${m.follows ? 'following' : 'not following'}, held ${m.held}`);
    if (gave && !m.held) short++;
    if (events.length < 7) for (const e of EVENTS) await go([...events, e]);
  };
  await go([]);
  console.log(`H3: ${orders} orders, ${short} with a hold that the page never saw; ${wrong.length} wrong`);
  expect(short).toBeGreaterThan(0);
  expect(wrong.slice(0, 10)).toEqual([]);
});

test('H3: a touch that the engine refused stays the person’s, and the next one tries again', async () => {
  const answers: ((r: WindowOutcome) => void)[] = [];
  const g = new Grip(() => new Promise((d) => answers.push(d)), () => undefined);
  g.touch();
  answers[0]!({ ok: false, message: 'no' });
  await settle();
  expect([g.refused, g.follows(99, false), answers.length]).toEqual(['no', false, 1]);
  g.touch();
  answers[1]!({ ok: true, n: 100 });
  await settle();
  expect([g.refused, g.follows(99, false), g.follows(100, true), g.follows(100, false)]).toEqual([null, false, false, true]);
});

test('H4: the hand on the clock waits for the state that its answer names', async () => {
  const h = new Hand<number>(async () => ({ ok: true, n: 5 }), () => undefined);
  h.touch({ what: 'seek', run: 'r-1', snapshot: 3 }, 3);
  await settle();
  expect([h.settled(4), h.at, h.settled(5), h.at]).toEqual([false, 3, true, null]);
});

test('H4: the answer to a command names the first state read after it', async () => {
  const folder = await scratch('hold-f1423-h4');
  mkdirSync(path.join(folder, '.rcfd', 'windows'), { recursive: true });
  let fails = false;
  let reads = 0;
  const server: ProjectServerLike = {
    info: { name: 'rcfd', version: '0' },
    exited: false,
    call: async (tool) => {
      if (tool === 'read_feed') return { cursor: 0, entries: [], next: null, dropped: 0 };
      if (tool !== 'list_windows') return {};
      reads++;
      if (fails) throw new Error('no answer');
      return { windows: [], stage: { clock: { mode: 'live' }, held: {} } };
    },
    onExit: () => undefined,
    close: async () => undefined,
  };
  try {
    const s = await ProjectSession.open(folder, '/e/rcfd-mcp', { startServer: async () => server, listFiles: async () => ({ names: [], total: 0 }), now: () => '', pollMs: 20 }, () => undefined);
    await until(() => (s.view.stage ? true : null), 5000, 'the first state');
    const n = s.view.stage!.n;
    expect(await s.byHand(false, async () => ({ ok: true }))).toEqual({ ok: true, n: n + 1 });
    expect(s.view.stage!.n).toBe(n + 1);
    const before = reads;
    expect(await s.byHand(false, async () => ({ ok: true, same: true }))).toEqual({ ok: true, n: n + 1 });
    expect(reads).toBe(before);
    fails = true;
    expect(await s.byHand(false, async () => ({ ok: true }))).toEqual({ ok: true, n: n + 2 });
    expect(s.view.stage!.n).toBe(n + 1);
    fails = false;
    expect(await s.byHand(false, async () => ({ ok: false, message: 'refused' }))).toEqual({ ok: false, message: 'refused' });
    expect(s.view.stage!.n).toBe(n + 2);
    await s.close();
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
});

test('H5: the frame of a window is not moved out of the hand, and a place that had to wait is taken afterwards', async () => {
  const moves: string[] = [];
  const answers: ((r: WindowOutcome) => void)[] = [];
  const g = new Grip(() => new Promise((d) => answers.push(d)), () => undefined);
  let state = { n: 1, held: false };
  const set = new SceneWindowSet({
    make: () => ({ move: (p) => moves.push(p), raise: () => undefined, end: () => undefined }),
    close: async () => ({ ok: true }),
    follows: () => g.follows(state.n, state.held),
  });
  const show = (place: string) => {
    const w: SceneWindow = { name: 'a', open: true, pinned: false, place };
    set.update({ folder: '/f', sceneWindows: { windows: [w], raised: null, error: null } } as unknown as ProjectView);
  };
  show('left');
  for (let i = 0; i < 100; i++) g.touch();
  state = { n: 2, held: false };
  show('right');
  answers[0]!({ ok: true, n: 3 });
  await settle();
  show('right');
  answers[1]!({ ok: true, n: 3 });
  await settle();
  show('right');
  state = { n: 3, held: true };
  show('right');
  expect([moves, answers.length]).toEqual([[], 2]);
  state = { n: 4, held: false };
  show('right');
  show('right');
  expect(moves).toEqual(['right']);
});
