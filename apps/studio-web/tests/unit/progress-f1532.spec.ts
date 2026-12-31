// F-1532 (ADR 1637): the Studio's side of the window that shows a run while it computes, without Electron.
//
// - L10: the session reads the windows again each period while an open one shows the progress of a run that has not ended,
//   with the points of its chart; not after the end, not for a closed one, not for windows of other kinds.
// - L11: the part of the axis: about the pointer, by a drag, by keys, at both ends, while the run grows; every point that
//   is seen is in the axis.
// - The lines of a chart: they grow at their ends, a limit goes from end to end, and another run starts them again.
import { expect, test } from '@playwright/test';
import { mkdirSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import type { Chart, SceneWindow } from '../../src/shared/windows.js';
import { shownRuns } from '../../src/shared/windows.js';
import { ProjectSession } from '../../src/main/project/session.js';
import type { ProjectServerLike } from '../../src/main/project/server.js';
import { linearAxis } from '../../src/renderer/plots/range.js';
import { ChartLines, wholeOf } from '../../src/renderer/scene/charts.js';
import { axisOf, move, onKey, select, zoomAbout, type Range } from '../../src/renderer/scene/zoom.js';
import { until } from '../support/fake-service.js';
import { scratch } from '../support/project.js';

/** The progress of a run of `n` steps, with a residual, a watched value and a limit. */
function chart(n: number, o: Partial<Chart> = {}, points = true): Chart {
  const x = Array.from({ length: n }, (_, i) => i + 1);
  const series = (name: string, f: (i: number) => number) => ({ name, x: n, value: f(n), ...(points ? { points: { x, y: x.map(f), of: n } } : {}) });
  return {
    of: 'progress',
    run: 'r-1',
    state: 'running',
    says: `Running: iteration ${n} of at most 400.`,
    unusual: [],
    step: n,
    x: { name: 'iteration', unit: '' },
    plots: [
      { name: 'residuals', unit: '', log: true, limits: [{ name: 'target of u', value: 1e-6 }], series: [series('u', (i) => 1 / i), series('p', (i) => 2 / i)] },
      { name: 'lift', unit: 'N', log: false, limits: [], series: [series('lift', (i) => Math.sin(i))] },
    ],
    ...o,
  };
}
const win = (name: string, o: Partial<SceneWindow> = {}): SceneWindow => ({ name, open: true, pinned: false, place: 'left', ...o });

test('L10: a run that computes is looked at each period, and no longer once it has ended', async () => {
  const folder = await scratch('progress-f1532');
  mkdirSync(path.join(folder, '.rcfd', 'windows'), { recursive: true });
  let step = 0;
  let state = 'running';
  let open = true;
  let points = 0;
  let lists = 0;
  const server: ProjectServerLike = {
    info: { name: 'rcfd', version: '0' },
    exited: false,
    call: async (tool, args) => {
      if (tool === 'list_windows') {
        lists++;
        step++;
        return { windows: [win('run', { open, chart: chart(step, { state }, false) }), win('picture', { draw: {} })], open: 2, limit: 4, studios: 1 };
      }
      if (tool === 'sample_field') {
        points++;
        expect(args).toEqual({ window: 'run', history: true, max_points: 1000 });
        return { window: 'run', chart: chart(step, { state }) };
      }
      return tool === 'read_feed' ? { cursor: 3, entries: [], next: null, dropped: 0 } : {};
    },
    onExit: () => undefined,
    close: async () => undefined,
  };
  const start = () => ProjectSession.open(folder, '/e/rcfd-mcp', { startServer: async () => server, listFiles: async () => ({ names: [], total: 0 }), now: () => '', pollMs: 10, runPollMs: 60 }, () => undefined);
  const quiet = async (what: string) => {
    await until(() => (lists > 0 ? true : null), 5000, what);
    await new Promise((d) => setTimeout(d, 100));
    const n = lists;
    await new Promise((d) => setTimeout(d, 400));
    expect(lists - n, what).toBe(0);
  };
  try {
    const s = await start();
    const t0 = performance.now();
    await until(() => (lists >= 6 ? true : null), 10_000, 'six looks');
    // the first look is the one at the open: five periods between them
    expect(performance.now() - t0).toBeGreaterThan(4 * 60);
    expect(points).toBeGreaterThanOrEqual(5);
    const seen = s.view.sceneWindows!.windows.find((w) => w.name === 'run')!.chart!;
    expect(seen.plots![0]!.series[0]!.points!.of).toBe(seen.step);
    state = 'finished';
    await until(() => (s.view.sceneWindows?.windows[0]?.chart?.state === 'finished' ? true : null), 5000, 'the end');
    await quiet('after the end');
    await s.close();
    // a closed window of a run that computes
    [state, open, lists] = ['running', false, 0];
    const before = points;
    const closed = await start();
    await quiet('a closed window');
    expect(points).toBe(before);
    await closed.close();
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
  // a change of the run's state reaches its window, as for every other kind
  expect([...shownRuns([win('a', { chart: chart(1) }), win('b', { open: false, chart: chart(1, { run: 'r-2' }) })])]).toEqual(['r-1']);
});

test('L11: the part of the axis that is shown', () => {
  const whole: Range = [1, 101];
  // about the pointer: the place under it stays where it is
  for (const at of [1, 26, 51, 101]) {
    const z = zoomAbout(null, whole, at, 0.5)!;
    expect(z[1] - z[0]).toBeCloseTo(50, 9);
    expect((at - z[0]) / 50).toBeCloseTo((at - 1) / 100, 9);
  }
  // out again, to the whole, which is no part of it any more
  expect(zoomAbout([26, 76], whole, 51, 2)).toBeNull();
  expect(zoomAbout([1, 21], whole, 21, 2)).toEqual([1, 41]);
  expect(zoomAbout(null, whole, 51, 2)).toBeNull();
  // never less than a ten-thousandth
  let small: Range | null = null;
  for (let i = 0; i < 100; i++) small = zoomAbout(small, whole, 51, 0.5);
  expect(small![1] - small![0]).toBeCloseTo(0.01, 9);
  // moved, up to the ends
  expect(move([41, 61], whole, 0.25)).toEqual([46, 66]);
  expect(move([90, 100], whole, 0.25)).toEqual([91, 101]);
  expect(move([2, 12], whole, -0.25)).toEqual([1, 11]);
  expect(move(null, whole, 0.25)).toBeNull();
  // drawn over, in either direction; a click is nothing
  expect(select(null, whole, 30, 50)).toEqual([30, 50]);
  expect(select(null, whole, 50, 30)).toEqual([30, 50]);
  expect(select([30, 50], whole, 40, 40)).toEqual([30, 50]);
  // keys
  expect(onKey('+', null, whole)).toEqual([26, 76]);
  expect(onKey('-', [26, 76], whole)).toBeNull();
  expect(onKey('ArrowRight', [26, 76], whole)).toEqual([38.5, 88.5]);
  expect(onKey('ArrowLeft', [26, 76], whole)).toEqual([13.5, 63.5]);
  expect(onKey('0', [26, 76], whole)).toBeNull();
  expect(onKey('x', null, whole)).toBeUndefined();
});

test('L11: every point that is seen is in the axis, and a part stays while the run grows', () => {
  const lines = new ChartLines();
  const range: Range = [10.5, 40.25];
  const axis = axisOf(range);
  expect([axis.lo, axis.hi]).toEqual([10.5, 40.25]);
  expect(axis.ticks.length).toBeGreaterThan(1);
  expect(axis.ticks.every((t) => t >= axis.lo && t <= axis.hi)).toBe(true);
  expect(axis.labels).toHaveLength(axis.ticks.length);
  for (const n of [50, 60, 400]) {
    const [residuals] = lines.take(chart(n), range);
    const u = residuals!.lines[0]!.data;
    expect([u.length, u.xAt(0), u.xAt(u.length - 1)]).toEqual([30, 11, 40]);
    // the limit goes from end to end of what is seen
    expect(Array.from(residuals!.lines[2]!.data.x)).toEqual([10.5, 40.25]);
  }
  // the whole of it again, and it grows with the run
  for (const n of [400, 401]) {
    const [residuals] = lines.take(chart(n), null);
    expect(residuals!.lines[0]!.data.length).toBe(n);
    expect(Array.from(residuals!.lines[2]!.data.x)).toEqual([1, n]);
    expect(wholeOf(chart(n))).toEqual([1, n]);
    expect(linearAxis(1, n).hi).toBeGreaterThanOrEqual(n);
  }
});

test('the lines of a chart grow at their ends, and start again for another run', () => {
  const lines = new ChartLines();
  const first = lines.take(chart(5), null);
  expect(first.map((p) => p.lines.map((l) => l.series?.name ?? l.limit?.name))).toEqual([['u', 'p', 'target of u'], ['lift']]);
  const u = first[0]!.lines[0]!.data;
  const [generation, version] = [u.generation, lines.version];
  lines.take(chart(5), null);
  expect(lines.version).toBe(version);
  const grown = lines.take(chart(9), null)[0]!.lines[0]!;
  expect([grown.data === u, u.generation, u.length]).toEqual([true, generation, 9]);
  expect(lines.version).toBeGreaterThan(version);
  // no two lines of a plot look the same
  expect(new Set(first[0]!.lines.map((l) => JSON.stringify(l.style))).size).toBe(3);
  expect(lines.take(chart(9, { run: 'r-2' }), null)[0]!.lines[0]!.data).not.toBe(u);
  // a value that is not finite is a gap, and a chart that cannot be read has nothing to draw
  const gap = chart(3);
  const s = gap.plots![1]!.series[0]!;
  const holed: Chart = { ...gap, plots: [{ ...gap.plots![1]!, series: [{ ...s, points: { ...s.points!, y: [1, null, 3] } }] }] };
  expect(Array.from(lines.take(holed, null)[0]!.lines[0]!.data.y)).toEqual([1, Number.NaN, 3]);
  expect(lines.take({ of: 'progress', run: 'r-3', error: 'no such run' }, null)).toEqual([]);
  expect(wholeOf(undefined)).toBeNull();
});
