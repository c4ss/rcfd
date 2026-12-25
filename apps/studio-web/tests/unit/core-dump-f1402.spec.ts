// F-1402 (ADR 1514): when a process counts as dumping core, when it may be ended, and the question of a crash that the
// main process opens by itself (D7), and what one reading costs (D9).
import { expect, test } from '@playwright/test';
import { endDumping, isDumpingCore } from '../../src/main/coreDump.js';
import { CloseRequest, questionOf, type Choice, type CloseParts, type Question } from '../../src/main/closeQuestion.js';

const status = (line: string) => () => `Name:\trcfd-studio\nState:\tD (disk sleep)\n${line}THP_enabled:\t1\nThreads:\t1\n`;
const settle = async () => {
  for (let i = 0; i < 20; i++) await Promise.resolve();
};

test('only the line CoreDumping with 1 is a crash', () => {
  expect(isDumpingCore(42, status('CoreDumping:\t1\n'))).toBe(true);
  expect(isDumpingCore(42, status('CoreDumping:\t0\n'))).toBe(false);
  expect(isDumpingCore(42, status('CoreDumping:\t10\n'))).toBe(false);
  expect(isDumpingCore(42, status(''))).toBe(false);
  expect(
    isDumpingCore(42, () => {
      throw new Error('ENOENT');
    }),
  ).toBe(false);
  // Electron gives 0 for a page with no renderer; 0 and 1 are never asked for
  for (const pid of [0, 1, -1, Number.NaN]) expect(isDumpingCore(pid, status('CoreDumping:\t1\n')), String(pid)).toBe(false);
});

test('a process is ended only while it is dumping core', () => {
  const killed: number[] = [];
  const kill = (p: number) => void killed.push(p);
  expect(endDumping(42, status('CoreDumping:\t0\n'), kill)).toBe(false); // another process under the number, or busy
  expect(
    endDumping(42, () => {
      throw new Error('ENOENT');
    }, kill),
  ).toBe(false);
  expect(killed).toEqual([]);
  expect(endDumping(42, status('CoreDumping:\t1\n'), kill)).toBe(true);
  expect(killed).toEqual([42]);
  expect(
    endDumping(42, status('CoreDumping:\t1\n'), () => {
      throw new Error('ESRCH');
    }),
  ).toBe(false);
});

test('the time of one reading: 95 of 100 within 1 ms', () => {
  test.skip(process.platform !== 'linux', 'ADR 1514: only Linux has /proc and is asked');
  const ms: number[] = [];
  for (let i = 0; i < 1000; i++) {
    const t = performance.now();
    expect(isDumpingCore(process.pid)).toBe(false);
    ms.push(performance.now() - t);
  }
  ms.sort((a, b) => a - b);
  console.log(`one reading: median ${ms[500]!.toFixed(3)} ms, 95th percentile ${ms[950]!.toFixed(3)} ms, largest ${ms[999]!.toFixed(3)} ms`);
  expect(ms[950]!).toBeLessThanOrEqual(1);
});

const CHANGED = [{ session: 's1', path: 'cases/a.toml', count: 1, paths: ['physics.nu'] }];

test('the words: a report being written is named, and what loading again does to it', () => {
  const dumping = questionOf('dumping', CHANGED, null, true);
  expect(dumping.message).toBe('The window of rcfd Studio has failed.');
  expect(dumping.detail).toContain('cases/a.toml: 1 change (physics.nu)');
  expect(dumping.detail).toContain('still writing a report');
  expect(dumping.buttons.map((b) => b.label)).toEqual(['Load the window again (ends the report)', 'Wait for the report', 'Save and close', 'Close and lose them']);
  const crashed = questionOf('crashed', [], null, true);
  expect(crashed.detail).toBe('');
  expect(crashed.buttons.map((b) => b.label)).toEqual(['Load the window again', 'Not now', 'Close']);
});

interface Shown {
  readonly q: Question;
  readonly signal: AbortSignal;
  readonly choose: (c: Choice) => void;
}
function make(open: boolean, notice = true) {
  const shown: Shown[] = [];
  let reloads = 0;
  const parts: CloseParts = {
    cases: () => (open ? [{ session: 's1', path: 'cases/a.toml' }] : []),
    changes: async () => ({ count: 1, paths: ['physics.nu'] }),
    save: async () => null,
    show: (q, signal) =>
      new Promise((choose) => {
        shown.push({ q, signal, choose });
        signal.addEventListener('abort', () => choose('stay'));
      }),
    ping: () => new Promise(() => undefined),
    reload: () => void reloads++,
  };
  const request = new CloseRequest(parts, { ackMs: 30, readMs: 40 }, notice);
  return { request, shown, reloads: () => reloads };
}

test('the notice asks with no case open too; Wait loads nothing and closes nothing; a close then is the answer', async () => {
  for (const open of [true, false]) {
    const c = make(open);
    c.request.pageCrashed(true);
    await settle();
    expect(c.shown).toHaveLength(1);
    c.shown[0]!.choose('wait');
    expect(await c.request.answer).toBe(false);
    expect(c.reloads()).toBe(0);
  }
  const closed = make(false);
  closed.request.pageCrashed(true);
  await settle();
  closed.request.again();
  expect(await closed.request.answer).toBe(true);
  expect(closed.shown[0]!.signal.aborted).toBe(true);
  expect(closed.reloads()).toBe(0);
});

test('the report ends while the question is open: the question without it takes its place, and nothing is loaded by that', async () => {
  const c = make(true);
  c.request.pageCrashed(true);
  await settle();
  c.request.pageCrashed();
  await settle();
  expect(c.shown.map((s) => s.signal.aborted)).toEqual([true, false]);
  expect(c.shown[1]!.q.buttons[0]!.label).toBe('Load the window again');
  expect(c.reloads()).toBe(0);
  c.shown[1]!.choose('stay');
  expect(await c.request.answer).toBe(false);
  expect(c.reloads()).toBe(1);
});
