// F-1422 (ADR 1543): the Studio's side of the probes, without Electron.
//
// - U1 (P13): the labels of probes whose places fall on one another do not overlap, and stay in the frame.
// - U2 (P10): the shown digits are those of the engine's number, and the full number is beside them.
// - U3 (P12): a session reads the windows again when the feed names a run of an open one in `grown`, with no entry; then
//   the curves; the probes of the scene and those of the curves come in one state and of one answer.
// - U4: a curve that only grew keeps what is drawn of it; another run, cell or field starts it again; 16 distinct lines.
// - U5: the runs the open windows show.
import { expect, test } from '@playwright/test';
import { mkdirSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import type { ProjectView } from '../../src/shared/project.js';
import { shownRuns, type SceneProbe, type SceneWindow } from '../../src/shared/windows.js';
import { fmtGlance } from '../../src/shared/glance.js';
import { ProjectSession } from '../../src/main/project/session.js';
import type { ProjectServerLike } from '../../src/main/project/server.js';
import { probeValue } from '../../src/renderer/provenance/sources.js';
import { Curves } from '../../src/renderer/scene/curves.js';
import { spread } from '../../src/renderer/scene/marks.js';
import { until } from '../support/fake-service.js';
import { digitsHold, overlaps } from '../support/probes-f1422.js';
import { scratch } from '../support/project.js';

test('U1 (P13): labels at one place stand clear of one another, in the frame', () => {
  const same = Array.from({ length: 16 }, () => ({ x: 300, y: 390, w: 120, h: 22 }));
  // a small generator of its own, so that the case is the same in every run
  let s = 1;
  const next = () => (s = (s * 48271) % 2147483647) / 2147483647;
  const cases = [same, ...Array.from({ length: 50 }, () => Array.from({ length: 16 }, () => ({ x: next() * 900 - 50, y: next() * 460 - 30, w: 60 + next() * 120, h: 22 })))];
  for (const wanted of cases) {
    const free = spread(wanted, 800, 400);
    expect(free).toHaveLength(16);
    expect(overlaps(free)).toEqual([]);
    for (const [i, b] of free.entries()) {
      expect([b.w, b.h]).toEqual([wanted[i]!.w, wanted[i]!.h]);
      expect(b.x >= 0 && b.x + b.w <= 800 && b.y >= 0 && b.y + b.h <= 400).toBe(true);
    }
  }
  // alone, and beside another, a label stands where it belongs
  const two = [{ x: 10, y: 10, w: 50, h: 20 }, { x: 10, y: 30, w: 50, h: 20 }];
  expect(spread(two, 800, 400)).toEqual(two);
  // more than the frame can hold: still clear of one another
  expect(overlaps(spread(same, 130, 100))).toEqual([]);
});

test('U2 (P10): the digits shown are those of the number', () => {
  for (const v of [0.12345678, -0.9996, 1.24999, 101325.4, -3.14159e-7, 9999.6, 0.0010005, 0, 5e-324, 12, -273.15]) expect(digitsHold(fmtGlance(v), v), `${v}`).toBe(true);
  // the check itself sees a wrong last digit and a lost sign
  expect(digitsHold('0.124', 0.12345678)).toBe(false);
  expect(digitsHold('0.123', -0.12345678)).toBe(false);
  const source = probeValue({ run: 'r-1', probe: 'nose', field: 'p', shown: '0.123', value: 0.12345678901234, unit: 'Pa', cell: 7, point: [0, 1, 2], snapshot: 2, of: 3, step: 60, time: 0.6 });
  expect(source.exact).toBe('0.12345678901234');
  expect(source).toMatchObject({ run: 'r-1', snapshot: { index: 2, of: 3, step: 60, time: 0.6 }, unit: { kind: 'engine', unit: 'Pa' }, file: 'runs/r-1/fields/store.rts' });
});

const probe = (n: number, o: Partial<SceneProbe> = {}): SceneProbe => ({ field: 'p', point: [0, 0, 0], cell: 4, run: 'r-1', unit: 'Pa', snapshot: n - 1, snapshots: n, step: n * 10, time: n / 10, state: 'running', value: n * 1.5, ...o });
const withHistory = (n: number, o: Partial<SceneProbe> = {}): SceneProbe => {
  const k = Array.from({ length: n }, (_, i) => i + 1);
  return probe(n, { history: { x: 'time', of: n, step: k.map((i) => i * 10), time: k.map((i) => i / 10), value: k.map((i) => i * 1.5) }, ...o });
};
const win = (name: string, o: Partial<SceneWindow> = {}): SceneWindow => ({ name, open: true, pinned: false, place: 'left', ...o });

test('U3 (P12): a run that has stored more brings the windows and the curves, in one state', async () => {
  const folder = await scratch('probes-f1422-u3');
  mkdirSync(path.join(folder, '.rcfd', 'windows'), { recursive: true });
  const calls: string[] = [];
  let grown: string[] = [];
  let stored = 1;
  const server: ProjectServerLike = {
    info: { name: 'rcfd', version: '0' },
    exited: false,
    call: async (tool, args) => {
      calls.push(tool);
      if (tool === 'list_windows') return { windows: [win('wing', { probes: { nose: probe(stored) } }), win('history', { curve: { of: 'wing' } }), win('shut', { open: false, probes: { x: probe(1, { run: 'r-9' }) } })], open: 2, limit: 4, studios: 1 };
      if (tool === 'sample_field') {
        expect(args).toEqual({ window: 'wing', history: true, max_points: 2000 });
        // one more snapshot has come since the answer before
        stored++;
        return { window: 'wing', probes: { nose: withHistory(stored) } };
      }
      if (tool !== 'read_feed') return {};
      const g = args?.['since'] === undefined ? [] : grown.splice(0);
      return { cursor: 3, entries: [], next: null, dropped: 0, ...(g.length > 0 ? { grown: g } : {}) };
    },
    onExit: () => undefined,
    close: async () => undefined,
  };
  const reads = () => calls.filter((c) => c === 'list_windows').length;
  const states: ProjectView[] = [];
  try {
    const s = await ProjectSession.open(folder, '/e/rcfd-mcp', { startServer: async () => server, listFiles: async () => ({ names: [], total: 0 }), now: () => '', pollMs: 20 }, () => states.push(s?.view));
    await until(() => (s.view.sceneWindows ? true : null), 5000, 'the windows at the open');
    expect(reads()).toBe(1);
    // nothing new, and a run that no open window shows: nothing is read
    grown = ['r-9', 'r-2'];
    await until(() => (grown.length === 0 ? true : null), 5000, 'the other runs');
    await new Promise((d) => setTimeout(d, 100));
    expect(reads()).toBe(1);
    const before = stored;
    grown = ['r-1'];
    await until(() => (stored > before ? true : null), 5000, 'the read after the growth');
    await until(() => (s.view.sceneWindows?.windows[0]?.probes?.['nose']?.snapshots === stored ? true : null), 5000, 'the new snapshot');
    expect(reads()).toBe(2);
    await s.close();
    for (const v of states) {
      const w = v?.sceneWindows?.windows;
      if (!w) continue;
      expect(w[1]!.curves!['nose']!.history!.of).toBe(w[0]!.probes!['nose']!.snapshots);
      expect(w[1]!.curves!['nose']!.snapshot).toBe(w[0]!.probes!['nose']!.snapshot);
    }
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
});

test('U4: a curve grows at its end, and starts again for another run, cell or field', () => {
  const c = new Curves();
  const [g] = c.take({ nose: withHistory(3), tip: withHistory(3, { field: 'ux', unit: 'm/s' }) });
  expect([g!.field, g!.unit, g!.x]).toEqual(['p', 'Pa', 'time']);
  const nose = g!.curves[0]!;
  expect([...nose.data.x]).toEqual([0.1, 0.2, 0.3]);
  expect([...nose.data.y]).toEqual([1.5, 3, 4.5]);
  const { version } = c;
  const { generation } = nose.data;
  c.take({ nose: withHistory(3), tip: withHistory(3, { field: 'ux', unit: 'm/s' }) });
  expect(c.version).toBe(version);
  const grew = c.take({ nose: withHistory(5) });
  expect(grew).toHaveLength(1);
  expect(grew[0]!.curves[0]!.data).toBe(nose.data);
  expect(nose.data.length).toBe(5);
  expect(nose.data.generation).toBe(generation);
  expect(c.version).toBeGreaterThan(version);
  c.take({ nose: withHistory(5, { run: 'r-2' }) });
  expect(nose.data.generation).toBe(generation + 1);
  expect(nose.data.length).toBe(5);
  // a value that is not finite is a gap, and a steady run has steps
  const gap = withHistory(2, { history: { x: 'step', of: 2, step: [10, 20], time: [0, 0], value: [1, null] } });
  const [s] = c.take({ nose: gap });
  expect([...s!.curves[0]!.data.x]).toEqual([10, 20]);
  expect(s!.curves[0]!.data.yAt(1)).toBeNaN();
  // a probe that could not be read has no line
  expect(c.take({ nose: probe(1, { value: null, error: 'no store' }) })).toEqual([]);

  const all = new Curves().take(Object.fromEntries(Array.from({ length: 16 }, (_, i) => [`p${i}`, withHistory(1)])));
  expect(all).toHaveLength(1);
  expect(new Set(all[0]!.curves.map((x) => JSON.stringify(x.style))).size).toBe(16);
});

test('U5: the runs shown are those of the open windows, and of the scene behind an open window of curves', () => {
  const drawn = { run: 'r-3', snapshot: 0, show: 'surface', box: { min: [0, 0, 0], max: [1, 1, 1] }, field: 'p', unit: 'Pa', range: [0, 1] } satisfies NonNullable<SceneWindow['draw']>[string];
  const wing = win('wing', { draw: { wing: drawn }, probes: { nose: probe(1) } });
  expect([...shownRuns([wing, win('b', { open: false, draw: { x: { ...drawn, run: 'r-4' } } })])].sort()).toEqual(['r-1', 'r-3']);
  expect([...shownRuns([{ ...wing, open: false }])]).toEqual([]);
  expect([...shownRuns([{ ...wing, open: false }, win('h', { curve: { of: 'wing' } })])].sort()).toEqual(['r-1', 'r-3']);
});
