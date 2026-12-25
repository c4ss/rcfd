// F-1423 (ADR 1566): a hold that begins and is given back between two looks of the page, without a window.
//
// - H3: the class behind the camera and the frame, in every order of up to 7 events of a model of the engine, its states and
//   their way to the page: whichever of the last touch and the last request came later says whose the camera is; Claude moves it in no
//   order while it is the person's, and when all has arrived it follows if and only if it is not.
// - H4: the answer to a command names the first state read after it, also when that read failed or was not needed.
// - H5: the frame of a window is not moved while it is held or touched; a place that had to wait is taken afterwards.
import { expect, test } from '@playwright/test';
import { mkdirSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import type { ProjectView } from '../../src/shared/project.js';
import { Grip, type GripState } from '../../src/shared/grip.js';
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

/** The engine, the main process that reads it, and the page. Each event has a time of its own. */
class Model {
  held = false;
  /** The last request, as the engine says it. */
  gave: number | null = null;
  /** Whose the camera is, by the times of the last touch and of the last request. */
  touched = 0;
  ended = 0;
  private time = 0;
  private n = 0;
  private last: GripState = { n: 0, held: false, gave: null };
  readonly onTheWay: GripState[] = [];
  shown = this.last;
  follows = true;
  /** The command on its way: whether the engine has carried it out, and changed nothing by it. */
  command: { done: boolean; same: boolean; reply: (r: WindowOutcome) => void } | null = null;
  readonly grip = new Grip(
    () => new Promise((reply) => (this.command = { done: false, same: false, reply })),
    () => undefined,
    () => this.time,
  );

  get persons(): boolean {
    return this.touched > this.ended;
  }

  private look(): number {
    this.last = { n: ++this.n, held: this.held, gave: this.gave };
    this.onTheWay.push(this.last);
    return this.n;
  }

  /** False when the event cannot happen now. */
  async do(e: Event): Promise<boolean> {
    this.time++;
    const c = this.command;
    if (e === 'touch') {
      this.touched = this.time;
      this.grip.touch();
    } else if (e === 'request') {
      if (!this.held) return false;
      this.held = false;
      this.gave = this.ended = this.time;
    } else if (e === 'commit') {
      if (!c || c.done) return false;
      c.same = this.held;
      c.done = this.held = true;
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
    // the page looks again after every event
    this.follows = this.grip.follows(this.shown);
    await settle();
    return true;
  }
}

test('H3: in every order of touches, requests, states and answers the camera is whose it was last', async () => {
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
      if (m.follows && m.persons) wrong.push(`${events.join(' ')}: Claude moves the person's camera`);
    }
    orders++;
    // all that is on its way arrives, and what comes of it
    for (let i = 0; i < 40; i++) {
      if (m.command) await m.do(m.command.done ? 'answer' : 'commit');
      else await m.do(m.onTheWay.length > 0 ? 'show' : 'look');
      if (m.follows && m.persons) wrong.push(`${events.join(' ')}: Claude moves the person's camera at the end`);
    }
    if (m.follows === m.persons || m.held !== m.persons) wrong.push(`${events.join(' ')}: ends ${m.follows ? 'following' : 'not following'}, held ${m.held}, the person's ${m.persons}`);
    if (events.includes('request') && !seen && !m.persons) short++;
    if (events.length < 7) for (const e of EVENTS) await go([...events, e]);
  };
  await go([]);
  console.log(`H3: ${orders} orders, ${short} that end with a hold given back that the page had not seen; ${wrong.length} wrong`);
  expect(short).toBeGreaterThan(0);
  expect(wrong.slice(0, 10)).toEqual([]);
});

const NO = { held: false, gave: null };

test('H3: a touch that the engine refused stays the person’s, and the next one tries again', async () => {
  const answers: ((r: WindowOutcome) => void)[] = [];
  const g = new Grip(() => new Promise((d) => answers.push(d)), () => undefined);
  g.touch();
  answers[0]!({ ok: false, message: 'no' });
  await settle();
  expect([g.refused, g.follows({ n: 99, ...NO }), answers.length]).toEqual(['no', false, 1]);
  g.touch();
  answers[1]!({ ok: true, n: 100 });
  await settle();
  expect([g.refused, g.follows({ n: 99, ...NO }), g.follows({ n: 100, held: true, gave: null }), g.follows({ n: 101, ...NO })]).toEqual([null, false, false, true]);
});

test('H3: a hold that the person ends by the button is not taken again for an earlier touch', async () => {
  let time = 10;
  let takes = 0;
  const g = new Grip(async () => ({ ok: true, n: ++takes }), () => undefined, () => time);
  g.follows({ n: 0, ...NO });
  g.touch();
  await settle();
  // an entry of an earlier request is still there
  expect(g.follows({ n: 1, held: true, gave: 5 })).toBe(false);
  time = 20;
  g.touch();
  await g.give(async () => ({ ok: true, n: 3 }));
  await settle();
  expect([g.follows({ n: 2, held: true, gave: 5 }), g.follows({ n: 3, held: false, gave: 5 }), takes]).toEqual([false, true, 1]);
  // by another client, without a request
  g.touch();
  await settle();
  g.follows({ n: 4, held: true, gave: 5 });
  expect([g.follows({ n: 5, held: false, gave: 5 }), takes]).toEqual([true, 2]);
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
  let state: GripState = { n: 1, ...NO };
  const set = new SceneWindowSet({
    make: () => ({ move: (p) => moves.push(p), raise: () => undefined, end: () => undefined }),
    close: async () => ({ ok: true }),
    follows: () => g.follows(state),
  });
  const show = (place: string) => {
    const w: SceneWindow = { name: 'a', open: true, pinned: false, place };
    set.update({ folder: '/f', sceneWindows: { windows: [w], raised: null, error: null } } as unknown as ProjectView);
  };
  show('left');
  for (let i = 0; i < 100; i++) g.touch();
  state = { n: 2, ...NO };
  show('right');
  answers[0]!({ ok: true, n: 3 });
  await settle();
  show('right');
  state = { n: 3, held: true, gave: null };
  show('right');
  expect([moves, answers.length]).toEqual([[], 1]);
  state = { n: 4, ...NO };
  show('right');
  show('right');
  expect(moves).toEqual(['right']);
});
