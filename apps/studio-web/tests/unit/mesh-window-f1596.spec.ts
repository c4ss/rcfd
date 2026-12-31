// F-1596 (ADR 1681): the Studio's side of a window that shows a mesh, its making and then a run, without Electron.
//
// - V1: what is read of an object of a mesh: its folder (a hash and nothing else), its regions and their numbers, the sides
//   of its cells, and the place in the colour table of each patch.
// - V2: an object of a mesh belongs to no run, and an empty camera is none.
// - V3: the engine's flags of the new kinds; a wrong value is refused.
// - V4: a session reads the windows at each poll while an open one shows a mesh, and not for a closed one.
import { expect, test } from '@playwright/test';
import { mkdirSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import { runsOf, shownRuns, viewOf, watchesMesh, type DrawnObject, type SceneWindow } from '../../src/shared/windows.js';
import { parseDeriveArgs } from '../../src/main/data/bridge.js';
import { deriveFlags } from '../../src/main/data/derive.js';
import { ProjectSession } from '../../src/main/project/session.js';
import type { ProjectServerLike } from '../../src/main/project/server.js';
import type { Glb } from '../../src/renderer/field/glb.js';
import { deriveArgs, edgesOf, partKey, rangeOf, regionsOf } from '../../src/renderer/scene/load.js';
import { scenePath } from '../../src/renderer/workspace/model.js';
import { until } from '../support/fake-service.js';
import { scratch } from '../support/project.js';

const HASH = '0123456789abcdef';
const body = (o: Partial<DrawnObject> = {}): DrawnObject => ({
  mesh: HASH,
  snapshot: 0,
  show: 'surface',
  box: { min: [0, 0, 0], max: [1, 1, 1] },
  field: 'patch',
  unit: null,
  range: null,
  patches: ['inlet', 'outlet', 'walls'],
  ...o,
});
const win = (o: Partial<SceneWindow> = {}): SceneWindow => ({ name: 'flow', open: true, pinned: false, place: 'left', ...o });

test('V1: what is read of an object of a mesh', () => {
  expect(scenePath('E:\\work\\duct', HASH)).toBe(`E:\\work\\duct\\.rcfd\\scenes\\${HASH}`);
  expect(scenePath('/work/duct/', HASH)).toBe(`/work/duct/.rcfd/scenes/${HASH}`);
  for (const bad of ['', '..', '../../../etc', HASH.toUpperCase(), `${HASH}0`, `${HASH.slice(0, 15)}/`, `${HASH}\n`]) expect(() => scenePath('/work/duct', bad), bad).toThrow('the engine named no mesh');

  expect(rangeOf(body())).toEqual([0, 2]);
  expect(rangeOf(body({ patches: ['one'] }))).toEqual([0, 1]);
  expect(rangeOf(body({ field: 'skewness', range: [0.1, 0.4] }))).toEqual([0.1, 0.4]);
  expect(partKey(body())).toBe(partKey(body({ range: [0, 1] })));
  for (const o of [{ mesh: 'fedcba9876543210' }, { edges: 12 }, { patch: 'walls' }, { derive: { kind: 'surface' } }]) expect(partKey(body(o))).not.toBe(partKey(body()));

  const tri = (region: number, x: number) => ({ mode: 4, attributes: { POSITION: new Float32Array([x, 0, 0, x + 1, 0, 0, x, 1, 0]) }, indices: null, extras: { region } });
  const sides = (region: number, x: number) => ({ mode: 1, attributes: { POSITION: new Float32Array([x, 0, 0, x + 1, 0, 0]) }, indices: new Uint32Array([1, 0]), extras: { region, edges: true } });
  const arrows = { ...sides(0, 9), extras: { arrows: 1 } };
  const g: Glb = { extras: {}, primitives: [tri(0, 0), tri(1, 5), arrows, sides(0, 0), sides(1, 5)] };
  const all = regionsOf(g, null, true);
  expect(all.count).toBe(2);
  expect([...all.scalars!]).toEqual([0, 0, 0, 1, 1, 1]);
  const one = regionsOf(g, 1, false);
  expect([one.count, one.scalars, one.positions[0]]).toEqual([1, null, 5]);
  expect([...edgesOf(g)]).toEqual([1, 0, 0, 0, 0, 0, 6, 0, 0, 5, 0, 0]);
  expect([...edgesOf(g, 1)]).toEqual([6, 0, 0, 5, 0, 0]);
});

test('V2: an object of a mesh belongs to no run, and an empty camera is none', () => {
  const run = body({ mesh: undefined, run: 'r-1' });
  expect(runsOf(win({ draw: { body: body() } }))).toEqual([]);
  expect(runsOf(win({ draw: { body: body(), other: run } }))).toEqual(['r-1']);
  expect([...shownRuns([win({ draw: { body: body(), other: run } })])]).toEqual(['r-1']);
  expect(viewOf(undefined)).toBeUndefined();
  expect(viewOf(win({ view: {} as never }))).toBeUndefined();
  const view = { eye: [1, 2, 3], target: [0, 0, 0], up: [0, 0, 1], fov: 30 } as const;
  expect(viewOf(win({ view }))).toEqual(view);
});

test('V3: the flags of the new kinds, and what is refused', () => {
  const cut = deriveArgs({ kind: 'slice', field: 'skewness', axis: 'x', at: 0.05, whole: true, edges: true });
  expect(parseDeriveArgs(cut)).toEqual(cut);
  expect(deriveFlags(0, cut)).toEqual(expect.arrayContaining(['--whole', '--edges']));
  expect(deriveFlags(0, deriveArgs({ kind: 'slice', field: 'p', axis: 'x', at: 0 }))).not.toEqual(expect.arrayContaining(['--edges']));
  expect(deriveFlags(3, { kind: 'edges', patch: 'walls' })).toEqual(['--kind', 'edges', '--snapshot', '3', '--patch', 'walls']);
  for (const good of [{ kind: 'edges' }, { kind: 'edges', patch: 'walls' }, { kind: 'surface' }]) expect(parseDeriveArgs(good)).toEqual(good);
  for (const bad of [{ kind: 'edges', patch: '--out' }, { kind: 'edges', patch: '' }, { kind: 'edges', field: 'p' }, { kind: 'surface', patch: 'walls' }, { ...cut, whole: 1 }, { kind: 'iso', field: 'p', level: 0, edges: true }])
    expect(typeof parseDeriveArgs(bad), JSON.stringify(bad)).toBe('string');
});

test('V4: the windows are read at each poll while an open one shows a mesh', async () => {
  const mesh = { of: 'meshes/box.rcfdmesh', showing: 'waiting', says: [] } as const;
  expect(watchesMesh([win({ mesh })])).toBe(true);
  expect(watchesMesh([win(), win({ mesh, open: false })])).toBe(false);

  const folder = await scratch('mesh-window-f1596-v4');
  let windows: SceneWindow[] = [win({ mesh })];
  let reads = 0;
  let polls = 0;
  const server: ProjectServerLike = {
    info: { name: 'rcfd', version: '0' },
    exited: false,
    call: async (tool) => {
      if (tool === 'list_windows') {
        reads++;
        return { windows, open: 1, limit: 4, studios: 1 };
      }
      if (tool === 'read_feed') polls++;
      return tool === 'read_feed' ? { cursor: 0, entries: [], next: null, dropped: 0 } : {};
    },
    onExit: () => undefined,
    close: async () => undefined,
  };
  try {
    mkdirSync(path.join(folder, '.rcfd', 'windows'), { recursive: true });
    const s = await ProjectSession.open(folder, '/e/rcfd-mcp', { startServer: async () => server, listFiles: async () => ({ names: [], total: 0 }), now: () => '', pollMs: 20 }, () => undefined);
    await until(() => (reads >= 4 ? true : null), 5000, 'the reads without a word in the feed');
    windows = [win({ mesh: { ...mesh, showing: 'mesh' } })];
    await until(() => (s.view.sceneWindows?.windows[0]?.mesh?.showing === 'mesh' ? true : null), 5000, 'the mesh');
    windows = [win({ mesh, open: false })];
    await until(() => (s.view.sceneWindows?.windows[0]?.open === false ? true : null), 5000, 'the closed window');
    const [r, p] = [reads, polls];
    await until(() => (polls >= p + 5 ? true : null), 5000, 'five more polls');
    expect(reads).toBe(r);
    await s.close();
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
});
