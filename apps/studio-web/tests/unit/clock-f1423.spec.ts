// F-1423 (ADR 1552): the one clock of the windows and the person's hand, without a window.
// - U1 (C8): the windows change together: a state may be shown when every page that takes part is ready, not before; a page
//   that is late, or that has never been ready, is not waited for; while the person has the clock in hand none is let through.
// - U2 (C11): a glide to the engine's camera ends where the hand is; without a hand it ends at the engine's camera.
// - U3 (C9): a touch counts at once, states older than it are not shown, and of a dragged slider the last place is sent.
// - U4: the project port takes the commands of the clock and the controls, and nothing else; the engine's command of each.
// - U5 (C8): the session reads a replay's next snapshot when it is due and all windows have shown the one before, and reads no
//   history again for it.
import { expect, test } from '@playwright/test';
import { mkdirSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import type { ProjectView } from '../../src/shared/project.js';
import { stageArgv, type StageCommand } from '../../src/shared/stage.js';
import type { SceneView, WindowOutcome } from '../../src/shared/windows.js';
import { parseProjectRequest } from '../../src/main/project/bridge.js';
import { ProjectSession } from '../../src/main/project/session.js';
import type { ProjectServerLike } from '../../src/main/project/server.js';
import { Together } from '../../src/main/project/together.js';
import { dot, length, normalize, rotate, sub } from '../../src/renderer/field/camera.js';
import { SceneCamera } from '../../src/renderer/scene/camera.js';
import { Hand } from '../../src/renderer/scene/hand.js';
import { until } from '../support/fake-service.js';
import { scratch } from '../support/project.js';

const wait = (ms: number) => new Promise((d) => setTimeout(d, ms));

test('U1 (C8): no window shows a state before all are ready for it', async () => {
  const shown: number[] = [];
  const t: Together = new Together(() => void shown.push(t.shown), 60);
  // no page has been ready yet: nothing to wait for
  t.next(['a', 'b']);
  expect([t.n, t.shown, shown.length]).toEqual([1, 1, 0]);
  t.ready('a', 1);
  t.ready('b', 1);
  t.next(['a', 'b']);
  expect(t.waiting).toBe(true);
  t.ready('a', 2);
  expect([t.shown, shown.length]).toEqual([1, 0]);
  t.ready('b', 2);
  expect(shown).toEqual([2]);
  // a word for a state that is over says nothing about the next
  t.next(['a', 'b']);
  t.next(['a', 'b']);
  t.ready('a', 3);
  t.ready('b', 4);
  expect(t.waiting).toBe(true);
  t.ready('a', 4);
  expect(shown).toEqual([2, 4]);
  // a window that is closed, and one that is late: the late one is waited for again when it has been ready again
  t.next(['a']);
  t.ready('a', 5);
  expect(shown).toEqual([2, 4, 5]);
  t.next(['a']);
  await wait(120);
  expect(shown).toEqual([2, 4, 5, 6]);
  t.next(['a']);
  expect(t.waiting).toBe(false);
  // in the person's hand
  t.ready('a', 7);
  t.next(['a']);
  t.hold();
  t.ready('a', 8);
  await wait(120);
  expect(t.shown).toBe(7);
  t.release();
  t.next(['a']);
  t.ready('a', 9);
  expect(shown.at(-1)).toBe(9);
  t.stop();
});

const VIEW: SceneView = { eye: [-3, 4, 5], target: [1, 0.5, 0.5], up: [0, 0, 1], fov: 30 };
const OTHER: SceneView = { eye: [6, -2, 1], target: [0, 0, 0], up: [0, 0, 1], fov: 30 };

test('U2 (C11): a hand on the camera ends a glide where it is', () => {
  const frames: ((t: number) => void)[] = [];
  const frame = (f: (t: number) => void) => frames.push(f);
  const run = (t: number) => frames.splice(0).forEach((f) => f(t));
  const c = new SceneCamera();
  // the first camera is taken at once
  c.go(VIEW, 400, frame);
  expect([c.camera.eye, c.gliding, frames.length]).toEqual([VIEW.eye, false, 0]);
  c.go(OTHER, 400, frame);
  run(1000);
  c.camera.eye.forEach((x, k) => expect(x).toBeCloseTo(VIEW.eye[k]!, 12));
  run(1200);
  // half way it looks at the middle of the two targets, from the middle of the two distances
  c.camera.pivot.forEach((x, k) => expect(x).toBeCloseTo((VIEW.target[k]! + OTHER.target[k]!) / 2, 12));
  const to = sub(c.camera.pivot, c.camera.eye);
  expect(dot(normalize(to), rotate(c.camera.rot, [0, 0, -1]))).toBeCloseTo(1, 12);
  expect(length(to)).toBeCloseTo((length(sub(VIEW.target, VIEW.eye)) + length(sub(OTHER.target, OTHER.eye))) / 2, 12);
  expect(c.gliding).toBe(true);
  // asked for again while it goes: the same way
  c.go({ ...OTHER }, 400, frame);
  expect(frames).toHaveLength(1);
  expect(c.key('ArrowRight')).toBe(true);
  const at = JSON.stringify([c.camera.eye, c.camera.rot, c.camera.pivot]);
  run(1300);
  run(1500);
  expect(JSON.stringify([c.camera.eye, c.camera.rot, c.camera.pivot])).toBe(at);
  expect([c.moved, c.gliding]).toEqual([true, false]);
  // given back: the engine's camera again, although it is the one taken last
  c.go({ ...OTHER }, 400, frame);
  run(2000);
  run(2400);
  expect([c.camera.eye, c.camera.pivot, c.moved, c.gliding]).toEqual([OTHER.eye, OTHER.target, false, false]);
  // less motion: at once
  c.go(VIEW, 0, frame);
  expect(c.camera.eye).toEqual(VIEW.eye);
});

test('U3 (C9): a touch counts at once, and of a drag the last place is sent', async () => {
  const sent: StageCommand[] = [];
  const answers: ((r: WindowOutcome) => void)[] = [];
  let changes = 0;
  const h = new Hand<number>(
    (c) => {
      sent.push(c);
      return new Promise((d) => answers.push(d));
    },
    () => void changes++,
  );
  const seek = (snapshot: number): StageCommand => ({ what: 'seek', run: 'r-1', snapshot });
  h.touch(seek(3), 3);
  expect([h.at, h.ahead, sent.length, changes]).toEqual([3, true, 1, 1]);
  h.touch(seek(4), 4);
  h.touch(seek(5), 5);
  expect([h.at, sent.length]).toEqual([5, 1]);
  expect(h.settled()).toBe(false);
  answers[0]!({ ok: true });
  await wait(0);
  // the engine knows that the person has it: its states are theirs from here on
  expect(h.ahead).toBe(false);
  expect(sent).toEqual([seek(3), seek(5)]);
  expect(h.settled()).toBe(false);
  answers[1]!({ ok: false, message: 'no' });
  await wait(0);
  expect([h.at, h.refused]).toEqual([5, 'no']);
  expect(h.settled()).toBe(true);
  expect([h.at, h.settled()]).toEqual([null, false]);
});

test('U4: the project port takes the commands of the clock and nothing else', () => {
  const run = '2026-01-01-a';
  const good: [StageCommand, string[] | null][] = [
    [{ what: 'ready', n: 3 }, null],
    [{ what: 'seek', run, snapshot: 0 }, ['window-seek', '/f', '--by-hand', '--run', run, '--to', '{"snapshot":0}']],
    [{ what: 'play', run, rate: 2.5, loop: true }, ['window-play', '/f', '--by-hand', '--run', run, '--speed', '2.5', '--loop', 'on']],
    [{ what: 'live', run }, ['window-play', '/f', '--by-hand', '--run', run, '--do', 'live']],
    [{ what: 'select', object: 'wing', at: [0, -1.5, 2] }, ['window-seek', '/f', '--by-hand', '--window', 'wing', '--to', '{"object":"wing","at":[0,-1.5,2]}']],
    [{ what: 'take', control: 'camera' }, ['window-control', '/f', 'camera', '--window', 'wing', '--take']],
    [{ what: 'give', control: 'all' }, ['window-control', '/f', 'all', '--window', 'wing', '--give']],
  ];
  for (const [command, argv] of good) {
    expect(parseProjectRequest({ op: 'stage', id: 1, name: 'wing', command })).toEqual({ ok: true, request: { op: 'stage', id: 1, name: 'wing', command } });
    if (command.what !== 'ready') expect(stageArgv('/f', 'wing', command)).toEqual(argv);
  }
  for (const command of [null, 'live', { what: 'close' }, { what: 'toString' }, { what: 'seek', run, snapshot: -1 }, { what: 'seek', run: '../a', snapshot: 1 }, { what: 'seek', run, snapshot: 1, more: 1 }, { what: 'play', run, rate: 0, loop: true }, { what: 'select', object: 'wing', at: [0, 1] }, { what: 'select', object: '../a', at: [0, 1, 2] }, { what: 'take', control: 'all' }, { what: 'give', control: 'clock' }])
    expect(parseProjectRequest({ op: 'stage', id: 1, name: 'wing', command }).ok, JSON.stringify(command)).toBe(false);
  expect(parseProjectRequest({ op: 'stage', id: 1, name: '--take', command: { what: 'ready', n: 1 } }).ok).toBe(false);
});

test('U5 (C8): a replay goes on when its next snapshot is due and every window has shown the one before', async () => {
  const folder = await scratch('clock-f1423-u5');
  mkdirSync(path.join(folder, '.rcfd', 'windows'), { recursive: true });
  let snapshot = -1;
  let histories = 0;
  const probe = (i: number) => ({ field: 'p', point: [0, 0, 0], cell: 0, run: 'r-1', value: i, snapshot: i, snapshots: 9 });
  const server: ProjectServerLike = {
    info: { name: 'rcfd', version: '0' },
    exited: false,
    call: async (tool) => {
      if (tool === 'read_feed') return { cursor: 0, entries: [], next: null, dropped: 0 };
      if (tool === 'sample_field') {
        histories++;
        // read later, so the clock has gone on
        return { probes: { nose: { ...probe(snapshot + 1), history: { x: 'time', of: 9, step: [], time: [], value: [] } } } };
      }
      if (tool !== 'list_windows') return {};
      snapshot++;
      const windows = [
        { name: 'wing', open: true, probes: { nose: probe(snapshot) } },
        { name: 'history', open: true, curve: { of: 'wing' } },
      ];
      return { windows, stage: { clock: { mode: 'playing', run: 'r-1', snapshot, next_ms: 20 }, held: {} } };
    },
    onExit: () => undefined,
    close: async () => undefined,
  };
  const states: ProjectView[] = [];
  try {
    const s = await ProjectSession.open(folder, '/e/rcfd-mcp', { startServer: async () => server, listFiles: async () => ({ names: [], total: 0 }), now: () => '', pollMs: 20 }, (v) => states.push(v));
    await until(() => (s.view.stage ? true : null), 5000, 'the first state');
    // both pages take part from here on, and one of them is slow
    s.together.ready('wing', 1e6);
    s.together.ready('history', s.view.stage!.n);
    await until(() => (s.together.waiting ? true : null), 5000, 'a state that waits');
    const at = snapshot;
    await wait(150);
    expect(snapshot).toBe(at);
    expect(s.view.stage!.shown).toBe(s.view.stage!.n - 1);
    s.together.ready('history', s.view.stage!.n);
    expect(s.view.stage!.shown).toBe(s.view.stage!.n);
    await until(() => (snapshot > at ? true : null), 5000, 'the next snapshot');
    expect(histories).toBe(1);
    for (const v of states) {
      const w = v.sceneWindows?.windows;
      if (w) expect([w[0]!.probes!['nose']!.snapshot, w[1]!.curves!['nose']!.snapshot]).toEqual([v.stage!.clock.snapshot, v.stage!.clock.snapshot]);
    }
    await s.close();
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
});
