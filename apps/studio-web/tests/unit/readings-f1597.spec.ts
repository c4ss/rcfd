// F-1597 (ADR 1682): what is read shows in the window, without a window.
//
// - G15: which marks and labels there are, how they fade, and the words.
// - G16: where the view goes for a reading, and when it stays.
// - D4: the session asks for the readings once the engine has told of one, and reads the windows again for each.
import { expect, test } from '@playwright/test';
import { mkdirSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import type { ProjectServerLike } from '../../src/main/project/server.js';
import { ProjectSession } from '../../src/main/project/session.js';
import { dot, normalize, sub, ViewCamera, lookRotation, type Vec3 } from '../../src/renderer/field/camera.js';
import { SceneCamera } from '../../src/renderer/scene/camera.js';
import { aimOf, canPin, Following, labelled, marked, pinName, placeNote, reasonOf, shapeOf, valueWords, viewTo, wellSeen, whatWords, whenWords } from '../../src/renderer/scene/reads.js';
import { unitOf } from '../../src/renderer/scene/simtime.js';
import { stageArgv, stageCommand } from '../../src/shared/stage.js';
import type { Reading, ReadingSample, SceneView, SceneWindow } from '../../src/shared/windows.js';
import { until } from '../support/fake-service.js';
import { scratch } from '../support/project.js';

const NOW = Date.parse('2026-12-27T12:00:00Z');
const read = (n: number, o: Partial<Reading> = {}): Reading => ({ n, at: '2026-12-27T12:00:00Z', by: 'mcp', run: 'r-1', field: 'p', unit: 'Pa', snapshot: 3, step: 700, time: 0.00213, what: 'points', samples: [{ point: [0, 0, 0], cell: 1, value: 2 }], ...o });
const places = (n: number, value: (i: number) => number | null = (i) => i): ReadingSample[] => Array.from({ length: n }, (_, i) => ({ point: [i, 0, 0] as const, cell: i, value: value(i) }));
const times = (n: number) => Array.from({ length: n }, (_, i) => read(i + 1));

test('G15: which readings have marks, and how they fade', () => {
  const steps = (all: Reading[], looked: number | null) => marked(all, looked).map((m) => [m.reading.n, m.step]);
  expect(steps([], null)).toEqual([]);
  expect(steps(times(1), null)).toEqual([[1, 0]]);
  expect(steps(times(6), null)).toEqual([[6, 0], [5, 1], [4, 2], [3, 3], [2, 4], [1, 5]]);
  expect(steps(times(50), null)).toEqual([[50, 0], [49, 1], [48, 2], [47, 3], [46, 4], [45, 5]]);
  expect(steps(times(50), 7)).toEqual([[7, 0], [50, 1], [49, 2], [48, 3], [47, 4], [46, 5]]);
  // one that is no longer kept
  expect(steps(times(2), 99)).toEqual([[2, 0], [1, 1]]);
});

test('G15: which places have labels', () => {
  const of = (samples: ReadingSample[]) => labelled(read(1, { samples }));
  expect(of([])).toEqual([]);
  expect(of(places(1))).toEqual([0]);
  expect(of(places(8))).toEqual([0, 1, 2, 3, 4, 5, 6, 7]);
  expect(of(places(9, (i) => (i - 4) ** 2 + i))).toEqual([3, 8]);
  expect(of(places(200, (i) => -i))).toEqual([0, 199]);
  expect(of(places(9, () => 5))).toEqual([0]);
  expect(of(places(9, () => null))).toEqual([0]);
  expect(of([...places(3), { cell: null, value: null }])).toEqual([0, 1, 2]);
});

test('G15: the words; a value belongs to the time it was read at', () => {
  const ms = { kind: 'time', unit: unitOf(0.005) } as const;
  const steady = { kind: 'steady', unit: unitOf(0) } as const;
  const r = read(1);
  expect(whenWords(r, ms, 3)).toBe('at 2.13 ms');
  expect(whenWords(r, ms, undefined)).toBe('at 2.13 ms');
  expect(whenWords(r, ms, 4)).toBe('read at 2.13 ms');
  expect(whenWords(r, steady, 3)).toBe('iteration 700');
  expect(whenWords(r, steady, 0)).toBe('read at iteration 700');
  expect(reasonOf(r)).toBe('no reason given');
  expect(reasonOf({ ...r, reason: 'the wake' })).toBe('the wake');

  const cut = read(2, { what: 'plane', samples: [{ point: [0, 0, 0], mean: 1, parts: 1 }, { point: [1, 0, 0], mean: null, parts: 0 }] });
  expect([valueWords(r), valueWords(read(1, { samples: places(4) })), valueWords(cut), valueWords(read(1, { samples: places(2, () => null) }))]).toEqual(['2 Pa', '0 to 3 Pa', '1 Pa', 'no value']);
  expect([whatWords(r), whatWords(read(1, { samples: places(4) })), whatWords(cut), whatWords(read(3, { what: 'patch', patch: 'wing' }))]).toEqual(['one place', '4 places', 'mean over 2 sections', 'mean over patch wing']);
  expect([placeNote(r, r.samples[0]!), placeNote(r, { ...r.samples[0]!, there: false }), placeNote(r, { cell: null, value: null }), placeNote(cut, cut.samples[1]!)]).toEqual([null, 'outside the mesh now', 'outside the mesh', 'no mesh in this plane']);
  expect(shapeOf(read(1, { what: 'line', line: { from: [0, 0, 0], to: [1, 0, 0] } }))).toEqual({ closed: false, lines: [[[0, 0, 0], [1, 0, 0]]] });
});

/** A camera of the page. */
const eye = (view: SceneView, aspect = 1.6): ViewCamera => Object.assign(new ViewCamera(30), { eye: view.eye, pivot: view.target, rot: lookRotation(sub(view.target, view.eye), view.up), fov: view.fov, aspect });
const FRONT: SceneView = { eye: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0], fov: 30 };
const near = (a: Vec3, b: Vec3) => a.forEach((x, k) => expect(x).toBeCloseTo(b[k]!, 9));

test('G16: where the view goes', () => {
  const c = eye(FRONT);
  // half the height that is seen at the target is 10 tan 15 = 2.679; six tenths of it 1.608
  expect(wellSeen(c, [[0, 1.6, 0]], null)).toBe(true);
  expect(wellSeen(c, [[0, 1.62, 0]], null)).toBe(false);
  expect(wellSeen(c, [[2.57, 0, 0]], null)).toBe(true);
  expect(wellSeen(c, [[2.58, 0, 0]], null)).toBe(false);
  expect(wellSeen(c, [[0, 0, 11]], null), 'behind the eye').toBe(false);

  // one place: the same direction and distance
  const to = viewTo(c, [[5, 1, -2]], null);
  near(to.target, [5, 1, -2]);
  near(to.eye, [5, 1, 8]);
  // many: further away, until all of them are in the middle
  const wide: Vec3[] = [[-20, 0, 0], [20, 3, 0], [0, 0, 8]];
  const far = viewTo(c, wide, null);
  expect(wellSeen(eye(far), wide, null)).toBe(true);
  near(normalize(sub(far.eye, far.target)), [0, 0, 1]);
  for (const aspect of [0.5, 3]) expect(wellSeen(eye(viewTo(eye(FRONT, aspect), wide, null), aspect), wide, null), String(aspect)).toBe(true);

  // a section seen from its edge is turned to until 30 degrees from it, and no more
  const across: Vec3 = [1, 0, 0];
  expect(wellSeen(c, [[0, 0, 0]], across)).toBe(false);
  const turned = viewTo(c, [[0, 0, 0]], across);
  expect(Math.abs(dot(normalize(sub(turned.eye, turned.target)), across))).toBeCloseTo(0.5, 9);
  near(normalize(sub(turned.eye, turned.target)), [0.5, 0, Math.sqrt(3) / 2]);
  expect(wellSeen(eye(turned), [[0, 0, 0]], across)).toBe(true);
  near(viewTo(c, [[0, 0, 0]], [0, 0, 1]).eye, FRONT.eye);
  const cut = read(1, { what: 'plane', line: { from: [0, 0, 0], to: [2, 0, 0] }, outlines: [[[[0, 1, 1], [0, -1, 1]]]] });
  expect(aimOf(cut)).toEqual({ places: [[0, 0, 0], [0, 1, 1], [0, -1, 1]], normal: [1, 0, 0] });
});

test('G16: when the view goes, and a held camera stays', () => {
  const free = { on: true, held: false };
  const f = new Following();
  const all = times(1);
  expect(f.next([], { ...free, now: NOW })).toBeNull();
  // two within a second: the first at once, then the latest when 1.5 s are over
  expect(f.next(all, { ...free, now: NOW })).toEqual({ go: all[0] });
  f.moved(NOW);
  expect(f.next(all, { ...free, now: NOW })).toBeNull();
  all.push(read(2));
  expect(f.next(all, { ...free, now: NOW + 500 })).toEqual({ wait: 1000 });
  all.push(read(3));
  expect(f.next(all, { ...free, now: NOW + 1000 })).toEqual({ wait: 500 });
  expect(f.next(all, { ...free, now: NOW + 1500 })).toEqual({ go: all[2] });
  f.moved(NOW + 1500);

  // the person holds the camera
  const held = { on: true, held: true };
  all.push(read(4), read(5));
  expect(f.next(all, { ...held, now: NOW + 9000 })).toBeNull();
  expect(f.paused(all, held)).toBe(true);
  f.resume();
  expect(f.next(all, { ...free, now: NOW + 9001 })).toEqual({ go: all[4] });
  f.moved(NOW + 9001);

  // the person looks at an older one, and comes back to the newest
  f.look(2, all);
  expect(f.paused(all, free)).toBe(true);
  all.push(read(6));
  expect(f.next(all, { ...free, now: NOW + 20_000 })).toBeNull();
  f.look(6, all);
  expect(f.paused(all, free)).toBe(false);
  expect(f.next(all, { ...free, now: NOW + 20_000 })).toEqual({ go: all[5] });

  // switched off
  all.push(read(7));
  expect(f.next(all, { on: false, held: false, now: NOW + 40_000 })).toBeNull();
  expect(f.paused(all, { on: false, held: true })).toBe(false);

  // a window that opens does not go to what is old
  const late = new Following();
  expect(late.next(all, { ...free, now: NOW + 60_000 })).toBeNull();
  const young = read(8, { at: '2026-12-27T12:00:59Z' });
  expect(late.next([...all, young], { ...free, now: NOW + 60_000 })).toEqual({ go: young });
});

test('G16: a camera in the person’s hand is equal bit for bit', () => {
  const c = new SceneCamera();
  const f = new Following();
  // with 0 ms it is there at once, so no frame of the page is asked for
  const frame = () => expect(false, 'no frame').toBe(true);
  c.go(FRONT, 0, frame);
  c.key('ArrowLeft');
  const before = JSON.stringify([c.camera.eye, c.camera.pivot, c.camera.rot]);
  const step = f.next([read(1, { samples: [{ point: [50, 0, 0], cell: 1, value: 1 }] })], { on: true, held: c.moved, now: NOW });
  if (step && 'go' in step) c.go(viewTo(c.camera, aimOf(step.go).places, null), 0, frame);
  expect(JSON.stringify([c.camera.eye, c.camera.pivot, c.camera.rot])).toBe(before);
});

const argv = (raw: unknown) => {
  const c = stageCommand(raw);
  return c && c.what !== 'ready' ? stageArgv('C:/p', 'flow', c) : null;
};

test('G19: what a pin says to the engine', () => {
  const line = read(4, { what: 'line', samples: places(3) });
  expect([pinName(read(4), 0), pinName(line, 2)]).toEqual(['reading-4', 'reading-4-3']);
  expect(canPin(line, line.samples[0]!)).toBe(true);
  expect(canPin(line, { ...line.samples[0]!, there: false })).toBe(false);
  expect(canPin(line, { point: [0, 0, 0], cell: null, value: null })).toBe(false);
  expect(canPin(read(1, { what: 'plane' }), { point: [0, 0, 0], mean: 1 })).toBe(false);

  const pin = { what: 'probe', probe: 'reading-4', at: [1, 2, 3], field: 'p', run: null } as const;
  expect(stageCommand(pin)).toEqual(pin);
  expect(argv(pin)).toEqual(['window-probe', 'C:/p', 'flow', 'reading-4', '--set', '{"at":[1,2,3],"field":"p"}', '--reason', 'pinned by the person in the window']);
  for (const bad of [{ probe: '--set' }, { at: [1, 2] }, { at: [1, 2, null] }, { field: '--x' }, { run: '../r-1' }, { more: 1 }]) expect(stageCommand({ ...pin, ...bad }), JSON.stringify(bad)).toBeNull();
  for (const on of [true, false]) expect(argv({ what: 'follow', on })).toEqual(['window-follow', 'C:/p', on ? '--on' : '--off']);
  expect(stageCommand({ what: 'follow', on: 1 })).toBeNull();
});

test('D4: the readings are asked for once the engine has told of one', async () => {
  const folder = await scratch('readings-f1597');
  mkdirSync(path.join(folder, '.rcfd', 'windows'), { recursive: true });
  const asked: unknown[] = [];
  let told: number | null = null;
  const windows: SceneWindow[] = [{ name: 'flow', open: true, pinned: false, place: 'left' }];
  const server: ProjectServerLike = {
    info: { name: 'rcfd', version: '0' },
    exited: false,
    call: async (tool, args) => {
      if (tool === 'list_windows') {
        asked.push(args);
        return { windows: windows.map((w) => (args?.['readings'] === true ? { ...w, readings: [read(asked.length)] } : w)), open: 1, limit: 4, studios: 1 };
      }
      if (tool !== 'read_feed') return {};
      const readings = told;
      if (args?.['since'] !== undefined) told = null;
      return { cursor: 0, entries: [], next: null, dropped: 0, ...(args?.['since'] !== undefined && readings !== null ? { readings } : {}) };
    },
    onExit: () => undefined,
    close: async () => undefined,
  };
  try {
    const s = await ProjectSession.open(folder, '/e/rcfd-mcp', { startServer: async () => server, listFiles: async () => ({ names: [], total: 0 }), now: () => '', pollMs: 20 }, () => undefined);
    await until(() => (s.view.sceneWindows ? true : null), 5000, 'the windows at the open');
    expect(asked).toEqual([undefined]);
    for (const n of [1, 2]) {
      told = n;
      await until(() => (asked.length === n + 1 ? true : null), 5000, `reading ${n}`);
      await until(() => (s.view.sceneWindows?.windows[0]?.readings?.[0]?.n === n + 1 ? true : null), 5000, 'it is in the state');
    }
    expect(asked).toEqual([undefined, { readings: true }, { readings: true }]);
    await s.close();
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
});
