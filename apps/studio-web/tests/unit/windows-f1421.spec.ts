// F-1421 (ADR 1533 D6, D8, D9): the Studio's side of the named windows, without Electron.
//
// - U1: the rectangle of each place: in the work area, half its width, never higher than wide, no two corners over
//   each other.
// - U2: the native windows follow the engine's: opened, moved only when the place changes, brought to the front by an
//   `open_window` of the feed, closed without a word back; a close by the person goes to the engine, and one that the
//   engine refuses shows the window again; another project, a failed read, the end of the main window.
// - U3: a project session reads `list_windows` when the feed names a window and at no other time.
// - U4: the project port takes the pin of a window by its name, and nothing else.
// - U5 (A12, A14): the scene's camera: the engine's is taken when it has changed; a change of the objects leaves it as it
//   is, also after the person has moved it; the keys turn it as the field view's class does; Reset view goes back.
// - U6: what is read of an object: its key, the engine's arguments, the triangles of one patch, the speed of streamlines.
import { expect, test } from '@playwright/test';
import { mkdirSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import type { ProjectView } from '../../src/shared/project.js';
import { WINDOW_OPS, type DrawnObject, type SceneView, type SceneWindow } from '../../src/shared/windows.js';
import { parseProjectRequest } from '../../src/main/project/bridge.js';
import { ProjectSession } from '../../src/main/project/session.js';
import type { ProjectServerLike } from '../../src/main/project/server.js';
import { placeRect, SceneWindowSet } from '../../src/main/windows.js';
import { cameraAttributes, ORBIT_KEY_RAD, ViewCamera } from '../../src/renderer/field/camera.js';
import { SceneCamera } from '../../src/renderer/scene/camera.js';
import { deriveArgs, partKey, patchOf, speedLines } from '../../src/renderer/scene/load.js';
import { until } from '../support/fake-service.js';
import { scratch } from '../support/project.js';

test('U1: a place is half the width of the work area and never higher than wide', () => {
  const corners = ['top-left', 'top-right', 'bottom-left', 'bottom-right'];
  for (const area of [
    { x: 0, y: 0, width: 1920, height: 1040 },
    { x: -1200, y: 25, width: 1200, height: 1895 },
    { x: 1920, y: 0, width: 3440, height: 1400 },
  ]) {
    for (const place of ['left', 'right', ...corners]) {
      const r = placeRect(place, area);
      expect(r.width, place).toBe(area.width / 2);
      expect(r.height, place).toBeLessThanOrEqual(r.width);
      expect(r.x >= area.x && r.y >= area.y && r.x + r.width <= area.x + area.width && r.y + r.height <= area.y + area.height, place).toBe(true);
      expect(r.x === area.x, place).toBe(place.endsWith('left'));
    }
    const at = corners.map((c) => placeRect(c, area));
    for (const a of at) for (const b of at) if (a !== b) expect(a.x + a.width <= b.x || b.x + b.width <= a.x || a.y + a.height <= b.y || b.y + b.height <= a.y).toBe(true);
  }
});

const win = (name: string, o: Partial<SceneWindow> = {}): SceneWindow => ({ name, open: true, pinned: false, place: 'left', ...o });
const project = (windows: SceneWindow[] | null, raised: { n: number; name: string } | null = null, folder = '/f', error: string | null = null): ProjectView =>
  ({ folder, ...(windows ? { sceneWindows: { windows, raised, error } } : {}) }) as unknown as ProjectView;

test('U2: the native windows follow the engine, and only a close by the person goes back', async () => {
  const log: string[] = [];
  const byHand = new Map<string, () => void>();
  let answer: () => void = () => undefined;
  const set = new SceneWindowSet({
    make: (name, place, closed) => {
      log.push(`make ${name} ${place}`);
      byHand.set(name, closed);
      return { move: (p) => log.push(`move ${name} ${p}`), raise: () => log.push(`raise ${name}`), end: () => log.push(`end ${name}`) };
    },
    close: (name) => {
      log.push(`close ${name}`);
      return new Promise((done) => (answer = () => done({ ok: true })));
    },
  });
  const said = () => log.splice(0);
  set.update(project(null));
  expect(said()).toEqual([]);
  // an entry read before the project was opened raises nothing
  set.update(project([win('a'), win('b', { open: false })], { n: 4, name: 'a' }, '/g'));
  expect(said()).toEqual(['make a left']);
  set.update(project([win('a', { pinned: true }), win('b', { open: false })], { n: 4, name: 'a' }, '/g'));
  expect(said()).toEqual([]);
  set.update(project([win('a', { place: 'right' }), win('b')], { n: 5, name: 'b' }, '/g'));
  expect(said()).toEqual(['move a right', 'make b left', 'raise b']);
  // a read that failed says nothing about which are open
  set.update(project([], null, '/g', 'no answer'));
  expect(said()).toEqual([]);
  set.update(project([win('a', { place: 'right' }), win('b', { open: false })], { n: 5, name: 'b' }, '/g'));
  expect(said()).toEqual(['end b']);
  // the person closes a: until the engine has answered it is not made again
  byHand.get('a')!();
  set.update(project([win('a', { place: 'right' })], null, '/g'));
  expect(said()).toEqual(['close a']);
  set.update(project([win('a', { open: false })], null, '/g'));
  answer();
  await new Promise((done) => setTimeout(done));
  expect(said()).toEqual([]);
  // refused: the engine still says that it is open, so it is there again
  set.update(project([win('a')], null, '/g'));
  byHand.get('a')!();
  answer();
  await new Promise((done) => setTimeout(done));
  expect(said()).toEqual(['make a left', 'close a', 'make a left']);
  // another project, then no project: closed here, without a word to the engine
  set.update(project([win('a')], null, '/h'));
  expect(said()).toEqual(['end a', 'make a left']);
  set.update(null);
  expect(said()).toEqual(['end a']);
  set.update(project([win('a')], null, '/h'));
  set.end();
  set.update(project([win('a'), win('c')], null, '/h'));
  byHand.get('a')!();
  expect(said()).toEqual(['make a left', 'end a']);
});

test('U3: the session reads the windows when the feed names one, and at the open only when the project has any', async () => {
  const folder = await scratch('windows-f1421-u3');
  const feed: Record<string, unknown>[] = [];
  const calls: string[] = [];
  let windows: SceneWindow[] = [];
  const server: ProjectServerLike = {
    info: { name: 'rcfd', version: '0' },
    exited: false,
    call: async (tool, args) => {
      calls.push(tool);
      if (tool === 'list_windows') return { windows, open: windows.length, limit: 4, studios: 1 };
      if (tool !== 'read_feed') return {};
      const cursor = feed.length;
      if (args?.['since'] === undefined) return { cursor, entries: [] };
      const entries = feed.slice(Number(args['since']));
      return { cursor, entries, next: entries.length ? cursor : null, dropped: 0 };
    },
    onExit: () => undefined,
    close: async () => undefined,
  };
  const open = () =>
    ProjectSession.open(folder, '/e/rcfd-mcp', { startServer: async () => server, listFiles: async () => ({ names: [], total: 0 }), now: () => '', pollMs: 20 }, () => undefined);
  const reads = () => calls.filter((c) => c === 'list_windows').length;
  const push = (e: Record<string, unknown>) => feed.push({ n: feed.length + 1, source: 'journal', text: '', ...e });
  try {
    const s = await open();
    push({ kind: 'edit', path: 'cases/a.toml' });
    await until(() => (s.view.changes.length === 1 ? true : null), 5000, 'the edit');
    expect(reads()).toBe(0);
    expect('sceneWindows' in s.view).toBe(false);
    windows = [win('wing')];
    push({ kind: 'window_opened', path: '.rcfd/windows/wing.json' });
    await until(() => (s.view.changes.length === 2 ? true : null), 5000, 'the window');
    expect(s.view.sceneWindows).toEqual({ windows, raised: { n: 2, name: 'wing' }, error: null });
    push({ kind: 'window_changed', path: '.rcfd/windows/wing.json' });
    await until(() => (s.view.changes.length === 3 ? true : null), 5000, 'the change');
    expect(s.view.sceneWindows?.raised).toEqual({ n: 2, name: 'wing' });
    expect(reads()).toBe(2);
    await s.close();
    mkdirSync(path.join(folder, '.rcfd', 'windows'), { recursive: true });
    const again = await open();
    await until(() => (again.view.sceneWindows ? true : null), 5000, 'the windows at the open');
    expect(again.view.sceneWindows).toEqual({ windows, raised: null, error: null });
    await again.close();
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
});

test('U4: the project port takes the pin of a named window and nothing else', () => {
  for (const what of WINDOW_OPS) expect(parseProjectRequest({ op: 'window', id: 1, what, name: 'wing-2' })).toEqual({ ok: true, request: { op: 'window', id: 1, what, name: 'wing-2' } });
  for (const bad of [{ what: 'close', name: 'wing' }, { what: 'pin' }, { what: 'pin', name: '--off' }, { what: 'pin', name: '../a' }, { what: 'pin', name: 'Wing' }, { what: 'pin', name: 'a'.repeat(33) }, { what: 'pin', name: 'a', more: 1 }])
    expect(parseProjectRequest({ op: 'window', id: 1, ...bad }).ok, JSON.stringify(bad)).toBe(false);
});

const drawn = (o: Partial<DrawnObject> = {}): DrawnObject => ({ run: 'r-1', snapshot: 2, show: 'surface', box: { min: [0, 0, 0], max: [2, 1, 1] }, field: 'p', unit: 'Pa', range: [0, 1], ...o });
const VIEW: SceneView = { eye: [-3, 4, 5], target: [1, 0.5, 0.5], up: [0, 0, 1], fov: 30 };

test('U5 (A12, A14): a change of the objects leaves the camera; a new camera of the engine is taken', () => {
  const c = new SceneCamera();
  const seen = () => JSON.stringify(cameraAttributes(c.camera, c.moved));
  c.domain([drawn()]);
  expect(c.follow(VIEW)).toBe(true);
  expect(c.camera.eye).toEqual(VIEW.eye);
  const toward = c.camera.forward;
  const d = VIEW.target.map((t, k) => t - VIEW.eye[k]!);
  const l = Math.hypot(...d);
  d.forEach((x, k) => expect(toward[k]).toBeCloseTo(x / l, 12));

  // from flow to stress: another object, the same camera of the engine
  const first = seen();
  c.domain([drawn({ run: 'r-2', field: 'von_mises', box: { min: [0, 0, 0], max: [1, 1, 1] } })]);
  expect(c.follow({ ...VIEW })).toBe(false);
  expect(seen()).toBe(first);

  // moved by hand, as the field view's own class moves
  const own = new ViewCamera(30);
  Object.assign(own, { eye: c.camera.eye, rot: c.camera.rot, pivot: c.camera.pivot });
  expect(c.key('ArrowRight')).toBe(true);
  own.orbit(1, 0, ORBIT_KEY_RAD);
  expect(c.camera.eye).toEqual(own.eye);
  expect(c.moved).toBe(true);
  expect(c.key('x')).toBe(false);
  const hand = seen();
  expect(hand).not.toBe(first);
  c.domain([drawn()]);
  c.follow({ ...VIEW });
  expect(seen()).toBe(hand);

  c.reset();
  expect(seen()).toBe(first);
  c.byHand();
  expect(c.follow({ ...VIEW, eye: [9, 0, 0] })).toBe(true);
  expect(c.camera.eye).toEqual([9, 0, 0]);
  expect(c.moved).toBe(false);
});

test('U6: what is read of an object', () => {
  expect(partKey(drawn({ range: [5, 6] }))).toBe(partKey(drawn()));
  for (const o of [{ field: 'ux' }, { run: 'r-2' }, { snapshot: 3 }, { patch: 'tip' }]) expect(partKey(drawn(o))).not.toBe(partKey(drawn()));

  expect(deriveArgs({ kind: 'slice', field: 'p', axis: 'y', at: 0.5 })).toEqual({ kind: 'slice', field: 'p', axis: 1, at: 0.5 });
  expect(deriveArgs({ kind: 'iso', field: 'p', level: 0, colour_by: 'speed' })).toEqual({ kind: 'iso', field: 'p', level: 0, colourBy: 'speed' });
  const rake = { p0: [0, 0, 0], p1: [1, 0, 0], n: 3 };
  expect(deriveArgs({ kind: 'streamlines', seeds: { rake } })).toEqual({ kind: 'streamlines', rake });

  const s = {
    points: new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1]),
    triangles: new Uint32Array([0, 1, 2, 0, 1, 3, 1, 2, 3]),
    cells: new Uint32Array([0, 0, 0]),
    patch: new Uint32Array([1, 0, 1]),
    meshHash: '0',
  };
  const p = patchOf(s, 1, new Float32Array([10, 20, 30]));
  expect(p.count).toBe(2);
  expect([...p.scalars!]).toEqual([10, 10, 10, 30, 30, 30]);
  expect([...p.positions.subarray(9)]).toEqual([1, 0, 0, 0, 1, 0, 0, 0, 1]);
  const all = patchOf(s, null, null);
  expect(all.count).toBe(3);
  expect(all.scalars).toBeNull();

  const strip = (pos: number[], v: number[]) => ({ mode: 3, attributes: { POSITION: new Float32Array(pos), _VALUE: new Float32Array(v) }, indices: null, extras: {} });
  const l = speedLines({ extras: {}, primitives: [strip([0, 0, 0, 1, 0, 0, 2, 0, 0], [1, 2, 3]), strip([0, 1, 0, 1, 1, 0], [4, 5])] });
  expect(l.lines).toBe(2);
  expect([...l.scalars]).toEqual([1, 2, 2, 3, 4, 5]);
  expect([...l.positions.subarray(6, 12)]).toEqual([1, 0, 0, 2, 0, 0]);
});
