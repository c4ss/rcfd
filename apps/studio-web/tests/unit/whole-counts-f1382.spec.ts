// ADR 1057 addendum 3: a whole count of steps or iterations is shown in full; every other number stays the glance
// formatter's, four significant digits at the most.
import { expect, test } from '@playwright/test';
import { result, type RunRow } from '../../src/renderer/runs/model.js';
import { flagText } from '../../src/renderer/workspace/model.js';
import { fmtCount, fmtGlance } from '../../src/shared/glance.js';

const row = (state: string, step: number, steady: boolean): RunRow =>
  ({ id: 'r', state, step, time: steady ? 0 : 1234.5678, detail: { steady, updated: '2026-12-24T10:00:00Z', reason: null, finish: null } }) as unknown as RunRow;

test('a whole count is written in full; a number that is not whole is the glance formatter’s', () => {
  for (const n of [0, 1, 999, 9999, 10_000, 12_107, 1_234_567]) expect(fmtCount(n)).toBe(String(n));
  for (const n of [12_345.6, 0.5, Number.NaN, Number.POSITIVE_INFINITY, 1e300]) expect(fmtCount(n)).toBe(fmtGlance(n));
});

test('a run’s words and the flag give the whole count; the time beside it keeps the glance form', () => {
  expect(result(row('cancelled', 12_107, true)).head).toBe('Stopped at iteration 12107');
  expect(result(row('failed', 12_107, false)).head).toBe('Stopped at step 12107');
  expect(result(row('finished', 12_107, true)).head).toBe('12107 iterations');
  expect(result(row('running', 12_107, false)).head).toBe('t = 1235 s, step 12107');
  expect(flagText({ time: 1234.5678, step: 12_107 } as Parameters<typeof flagText>[0])).toBe('t = 1235 s · it 12107');
});
