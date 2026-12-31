// F-1599 (ADR 1684): the simulated time in the windows, without a window.
//
// - T1, T2, T3: the unit of a run, the words, and which runs have a time at all.
// - T4, T5: the pace and the time left, and when nothing is said of them.
// - T6: a time that a person types. T7: the end by the case and the settings of the start. T8: the session's reads of it.
import { expect, test } from '@playwright/test';
import { mkdirSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import { runEnd } from '../../src/main/project/runEnd.js';
import type { ProjectServerLike } from '../../src/main/project/server.js';
import { ProjectSession } from '../../src/main/project/session.js';
import { kindOf, leftOf, momentWords, nearestTo, Pace, paceWords, simTime, spanWords, timeWords, typedTime, unitOf, type RunKind } from '../../src/renderer/scene/simtime.js';
import type { RunEnd, SceneWindow } from '../../src/shared/windows.js';
import type { ProjectView, RunDetail } from '../../src/shared/project.js';
import { until } from '../support/fake-service.js';
import { scratch } from '../support/project.js';

const said = (kind: RunKind, end: RunEnd, time: number, step: number) => {
  const w = timeWords({ kind, unit: unitOf(end.time ?? time), end }, time, step);
  return [w.main, w.of, w.beside];
};

test('T1: the unit and the words of a run in time', () => {
  for (const [span, name] of [[1e6, 's'], [60, 's'], [1, 's'], [0.999, 'ms'], [0.5, 'ms'], [5e-3, 'ms'], [1e-3, 'ms'], [9e-4, 'µs'], [1e-6, 'µs'], [1e-7, 'µs'], [0, 's']] as const) expect(unitOf(span).name, String(span)).toBe(name);
  expect(said('time', { time: 0.005 }, 0.00213, 1240)).toEqual(['2.13 ms', 'of 5 ms', 'step 1240']);
  expect(said('time', { time: 0.005 }, 0, 0)).toEqual(['0 ms', 'of 5 ms', 'step 0']);
  expect(said('time', { time: 2 }, 0.25, 25)).toEqual(['0.25 s', 'of 2 s', 'step 25']);
  expect(said('time', { time: 4e-5 }, 1.25e-5, 12_107)).toEqual(['12.5 µs', 'of 40 µs', 'step 12107']);
  expect(said('time', { time: 1e6 }, 0.25, 25)).toEqual(['0.25 s', 'of 1.00e6 s', 'step 25']);
  // no end in the case
  expect(said('time', {}, 0.0042, 7)).toEqual(['4.2 ms', null, 'step 7']);
  const unit = unitOf(0.005);
  expect(momentWords({ kind: 'time', unit }, { time: 0.0024, step: 24 })).toBe('2.4 ms');
  expect(momentWords({ kind: 'steady', unit }, { time: 0, step: 24 })).toBe('iteration 24');
});

/** A project with one run at `time`, which ends at `end`. */
const project = (time: number, end: RunEnd | null) =>
  ({
    runs: { items: [{ id: 'r-1', case: 'cases/a.toml', created: '', state: 'running', step: 1, time, metrics: {} }], total: 1, error: null },
    runDetails: {},
    runDetailErrors: {},
    sceneWindows: { windows: [], raised: null, error: null, ...(end ? { ends: { 'r-1': end } } : {}) },
  }) as unknown as ProjectView;

test('T2: a run has one unit from its start to its end', () => {
  const over = (end: number, by: RunEnd | null) => Array.from({ length: 1001 }, (_, i) => simTime(project((end * i) / 1000, by), 'r-1', 'time', (end * i) / 1000).unit);
  for (const end of [5e-6, 0.005, 0.24, 3]) expect([...new Set(over(end, { time: end }).map((u) => u.name))], String(end)).toEqual([unitOf(end).name]);
  // without an end the unit grows with the run and never goes back; a replay of it has the run's
  const per = over(3, null).slice(1).map((u) => u.per);
  expect(per).toEqual([...per].sort((x, y) => y - x));
  expect(simTime(project(3, null), 'r-1', 'time', 0.001).unit.name).toBe('s');
  expect(simTime(null, 'r-1', 'time', 0.001)).toMatchObject({ kind: 'time', unit: { name: 'ms' }, end: {}, row: null });
});

const row = (state: string, step: number, time: number | null, steady: boolean | null) => ({ state, step, time, detail: { steady } as RunDetail });

test('T3: only a run that is known to be in time has a time', () => {
  expect(kindOf('time', 0.1, null)).toBe('time');
  expect(kindOf('step', 0, row('finished', 800, 0, true))).toBe('steady');
  expect(kindOf('step', 0, row('running', 3, null, true))).toBe('steady');
  // the first snapshot of a run in time
  expect(kindOf('step', 0, row('running', 0, 0, false))).toBe('time');
  for (const r of [null, row('finished', 800, 0, null), row('queued', 0, 0, null), row('running', 0, null, null)]) expect(kindOf('step', 0, r)).toBe('unknown');
  expect(kindOf('iteration', null, null)).toBe('unknown');
  expect(said('steady', { iterations: 800 }, 0, 700)).toEqual(['steady, iteration 700', 'of 800', 'no time passes in it']);
  expect(said('steady', { iterations: 800, sooner: true }, 0, 700)).toEqual(['steady, iteration 700', null, 'no time passes in it']);
  expect(said('steady', {}, 0, 700)).toEqual(['steady, iteration 700', null, 'no time passes in it']);
  expect(said('unknown', { time: 0.005 }, 0, 700)).toEqual(['step 700', null, 'not known whether time passes in it']);
});

/** The pace after notes of [time, s], [ms]. */
function after(notes: readonly (readonly [number | null, number, string?])[]): number | null {
  const p = new Pace();
  for (const [time, at, state] of notes) p.take('r-1', state ?? 'running', time, at);
  return p.perSecond;
}

test('T4: how fast the time goes, and what is left', () => {
  // 1 ms of the run in 15 s
  const v = after([[0.001, 0], [0.0014, 5000], [0.002, 15_000]])!;
  expect(Math.abs(v / (0.001 / 15) - 1)).toBeLessThan(1e-12);
  expect(Math.abs(leftOf({ time: 0.005 }, 0.002, v)! / 45 - 1)).toBeLessThan(1e-12);
  expect(paceWords(v, unitOf(0.005), leftOf({ time: 0.005 }, 0.002, v))).toBe('about 4 ms a minute, about 45 s left');
  expect(paceWords(v, unitOf(0.005), null)).toBe('about 4 ms a minute');
  // only the last 5 minutes count: it was ten times as fast before
  const long = Array.from({ length: 11 }, (_, i) => [i < 5 ? i * 10 : 40 + (i - 4), i * 60_000] as const);
  expect(Math.abs(after(long)! / (5 / 300) - 1)).toBeLessThan(1e-12);
  expect([4.24, 45, 372, 7260].map(spanWords)).toEqual(['4.2 s', '45 s', '6 min 12 s', '2 h 1 min']);
});

test('T5: nothing is said without a basis', () => {
  const good = [[1, 0], [2, 5000], [3, 10_000]] as const;
  expect(after(good)).not.toBeNull();
  expect(after(good.slice(0, 2)), 'two notes').toBeNull();
  expect(after([[1, 0], [2, 4000], [3, 9000]]), '9 s').toBeNull();
  expect(after([[1, 0], [1, 5000], [1, 20_000]]), 'a time that stands').toBeNull();
  expect(after([[1, 0], [2, 0], [3, 0]]), 'one moment').toBeNull();
  // a pause: what was before it does not count, nor does the pause
  expect(after([...good, [3, 11_000, 'paused'], [4, 100_000], [5, 105_000]])).toBeNull();
  expect(after([...good, [3, 11_000, 'paused'], [4, 100_000], [5, 105_000], [6, 110_000]])).toBeCloseTo(0.2, 12);
  expect(after([...good, [3, 11_000, 'finished']]), 'the end').toBeNull();
  expect(after([...good, [0.5, 11_000]]), 'a time that falls').toBeNull();
  expect(after([...good, [null, 11_000]]), 'no time').toBeNull();
  const p = new Pace();
  for (const [time, at] of good) p.take('r-1', 'running', time, at);
  p.take('r-2', 'running', 4, 12_000);
  expect(p.perSecond, 'another run').toBeNull();
  expect(leftOf({}, 1, 1)).toBeNull();
  expect(leftOf({ time: 5, sooner: true }, 1, 1)).toBeNull();
  expect(leftOf({ time: 5 }, 1, 0)).toBeNull();
});

test('T6: a time that is typed', () => {
  const ms = unitOf(0.005);
  for (const [text, s] of [['2.5', 0.0025], [' 2,5 ', 0.0025], ['300 us', 0.0003], ['300µs', 0.0003], ['0.002 s', 0.002], ['2MS', 0.002], ['.5', 0.0005], ['1e-1', 0.0001], ['0', 0]] as const) expect(typedTime(text, ms), text).toBeCloseTo(s, 15);
  for (const text of ['', 'soon', '-1', '2 min', '2 3', '1..2', 'ms']) expect(typedTime(text, ms), text).toBeNull();
  const times = [0, 0.001, 0.002, 0.004];
  for (const [t, i] of [[0.002, 2], [0.0021, 2], [0.0031, 3], [0.0005, 0], [9, 3], [0, 0]] as const) expect(nearestTo(times, t), String(t)).toBe(i);
  expect(nearestTo([], 1)).toBe(-1);
});

const RECORD = JSON.stringify({ id: 'r-1', settings: { set: [], max_steps: null } });
const withSet = (...set: string[]) => JSON.stringify({ settings: { set } });

test('T7: the end by the case, or none', () => {
  const kase = '# end_time = 9\n[mesh]\nend_time = 7\n[solver] # in time\nalgorithm = "piso"\ndt = 1e-6\nend_time = 5e-3 # s\nmax_iterations = 1_000\n[solver.linear]\nmax_iterations = 50\n';
  expect(runEnd(kase, RECORD)).toEqual({ time: 0.005, iterations: 1000 });
  expect(runEnd(kase.replaceAll('\n', '\r\n'), RECORD)).toEqual({ time: 0.005, iterations: 1000 });
  expect(runEnd('solver.end_time = 0.25\n', RECORD)).toEqual({ time: 0.25 });
  expect(runEnd('{"solver": {"end_time": 0.004, "max_iterations": 20}}', RECORD)).toEqual({ time: 0.004, iterations: 20 });
  expect(runEnd('[about]\ntext = """\n[solver]\nend_time = 3\n"""\n', RECORD)).toEqual({});
  for (const v of ['"5 ms"', 'inf', '-1.0', '0.0', '[1.0]']) expect(runEnd(`[solver]\nend_time = ${v}\n`, RECORD), v).toEqual({});
  expect(runEnd('[solver]\nmax_iterations = 2.5\n', RECORD)).toEqual({});
  // the settings of the start stand over the case
  expect(runEnd(kase, withSet('solver.end_time=0.002', 'solver.dt=1e-7'))).toEqual({ time: 0.002, iterations: 1000 });
  expect(runEnd(kase, withSet('solver.end_time="x"'))).toEqual({ iterations: 1000 });
  expect(runEnd(kase, withSet('solver={"end_time": 1}'))).toEqual({});
  expect(runEnd(kase, JSON.stringify({ settings: { set: [], max_steps: 10 } }))).toEqual({ time: 0.005, iterations: 1000, sooner: true });
  // a chain has an end for each of its stages
  expect(runEnd(`${kase}[chain]\nsequence = ["a", "b"]\n`, RECORD)).toEqual({});
});

test('T8: the session reads the two files of a run once; a failed read costs the end only, until the next look', async () => {
  const folder = await scratch('simtime-f1599');
  mkdirSync(path.join(folder, '.rcfd', 'windows'), { recursive: true });
  const objects = { wing: { run: 'r-1', snapshot: 0, show: 'surface', field: 'p' } } as unknown as SceneWindow['draw'];
  const windows: SceneWindow[] = [
    { name: 'wing', open: true, draw: objects! },
    { name: 'old', open: false, draw: { wing: { ...objects!['wing']!, run: 'r-2' } } },
  ];
  for (const failed of [false, true]) {
    let fails = failed;
    const files: string[] = [];
    let lists = 0;
    const server: ProjectServerLike = {
      info: { name: 'rcfd', version: '0' },
      exited: false,
      call: async (tool, args) => {
        if (tool === 'list_windows') {
          lists++;
          return { windows, open: 1, limit: 4, studios: 1 };
        }
        if (tool === 'read_project_file') {
          const file = String(args?.['path']);
          files.push(file);
          if (fails) throw new Error('no answer');
          return { path: file, hash: 'h', size: 40, next_offset: null, text: file.endsWith('run.json') ? RECORD : '[solver]\nend_time = 0.005\n' };
        }
        return tool === 'read_feed' ? { cursor: 3, entries: [], next: null, dropped: 0 } : {};
      },
      onExit: () => undefined,
      close: async () => undefined,
    };
    const s = await ProjectSession.open(folder, '/e/rcfd-mcp', { startServer: async () => server, listFiles: async () => ({ names: [], total: 0 }), now: () => '', pollMs: 10, runPollMs: 60 }, () => undefined);
    await until(() => (s.view.sceneWindows ? true : null), 5000, 'the windows');
    const before = lists;
    for (let i = 0; i < 5; i++) await s.readWindows();
    expect(lists - before).toBe(5);
    expect(files).toEqual(failed ? Array<string>(lists).fill('runs/r-1/case.snapshot') : ['runs/r-1/case.snapshot', 'runs/r-1/run.json']);
    expect(s.view.sceneWindows).toEqual({ windows, raised: null, error: null, ...(fails ? {} : { ends: { 'r-1': { time: 0.005 } } }) });
    // the files are there now: the next look names the end, and the ones after it read nothing
    [fails, files.length] = [false, 0];
    await s.readWindows();
    await s.readWindows();
    expect(files).toEqual(failed ? ['runs/r-1/case.snapshot', 'runs/r-1/run.json'] : []);
    expect(s.view.sceneWindows!.ends).toEqual({ 'r-1': { time: 0.005 } });
    await s.close();
  }
  await rm(folder, { recursive: true, force: true });
});
