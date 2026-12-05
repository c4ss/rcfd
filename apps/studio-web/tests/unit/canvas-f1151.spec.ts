// F-1151 (ADR 1053), U1: the choices shared by the two field views of a following panel
// (src/renderer/field/sharedChoices.ts), without a window. Two views follow one SharedChoices as FieldViewport.tsx's
// useChoice makes them follow (each holds its own value, starts from the choice made, else its default, and takes every
// later choice of its key):
//
// - nothing chosen: no choice is held, and each view keeps its own default;
// - a mesh grid, a derived picture (the arrows and a rake) and a colour range (fixed, with its two ends) chosen in one
//   view are every view's, and a view made after them starts from them;
// - a choice of one key is not taken as another's, and a view no longer following is not told.
import { expect, test } from '@playwright/test';
import { SharedChoices, type Choice, type Choices } from '../../src/renderer/field/sharedChoices.js';

/** A view's own value of one choice, kept as useChoice keeps it. */
function view<K extends Choice>(shared: SharedChoices, key: K, start: Choices[K]): { value: Choices[K]; told: number; stop: () => void } {
  const v = { value: shared.has(key) ? shared.get(key)! : start, told: 0, stop: () => {} };
  v.stop = shared.follow((k) => {
    if (k !== key) return;
    v.told++;
    v.value = shared.get(key)!;
  });
  return v;
}

test('U1: nothing chosen, each view keeps its own default', () => {
  const shared = new SharedChoices();
  for (const k of ['grid', 'cut', 'vectors', 'iso', 'rake', 'rangeMode', 'fixedLo', 'fixedHi'] as const) {
    expect(shared.has(k)).toBe(false);
    expect(shared.get(k)).toBeUndefined();
  }
  expect(view(shared, 'grid', false).value).toBe(false);
  expect(view(shared, 'rangeMode', 'snapshot').value).toBe('snapshot');
  expect(Number.isNaN(view(shared, 'fixedLo', Number.NaN).value)).toBe(true);
});

test('U1: a grid, a derived picture and a fixed range chosen in one view are every view\'s, and a later view\'s start', () => {
  const shared = new SharedChoices();
  const a = { grid: view(shared, 'grid', false), vectors: view(shared, 'vectors', false), rake: view(shared, 'rake', null), mode: view(shared, 'rangeMode', 'snapshot'), lo: view(shared, 'fixedLo', Number.NaN), hi: view(shared, 'fixedHi', Number.NaN) };
  const b = { grid: view(shared, 'grid', false), vectors: view(shared, 'vectors', false), rake: view(shared, 'rake', null), mode: view(shared, 'rangeMode', 'snapshot'), lo: view(shared, 'fixedLo', Number.NaN), hi: view(shared, 'fixedHi', Number.NaN) };
  shared.choose('grid', true);
  shared.choose('vectors', true);
  shared.choose('rake', { axis: 1, n: 15 });
  shared.choose('rangeMode', 'fixed');
  shared.choose('fixedLo', -0.25);
  shared.choose('fixedHi', 0.75);
  for (const v of [a, b]) {
    expect(v.grid.value).toBe(true);
    expect(v.vectors.value).toBe(true);
    expect(v.rake.value).toEqual({ axis: 1, n: 15 });
    expect(v.mode.value).toBe('fixed');
    expect(v.lo.value).toBe(-0.25);
    expect(v.hi.value).toBe(0.75);
    expect(v.grid.told).toBe(1);
  }
  // a view made after the choices (the back view of a panel made later) starts from them, not from its default
  expect(view(shared, 'grid', false).value).toBe(true);
  expect(view(shared, 'rangeMode', 'snapshot').value).toBe('fixed');
  expect(view(shared, 'fixedHi', Number.NaN).value).toBe(0.75);
  // a choice undone is undone in every view
  shared.choose('vectors', false);
  expect(a.vectors.value).toBe(false);
  expect(b.vectors.value).toBe(false);
});

test('U1: a choice of one key is not another\'s; a view no longer following is not told', () => {
  const shared = new SharedChoices();
  const a = view(shared, 'iso', null);
  const b = view(shared, 'iso', null);
  shared.choose('grid', true);
  expect(a.value).toBeNull();
  expect(a.told).toBe(0);
  b.stop();
  shared.choose('iso', 0.5);
  expect(a.value).toBe(0.5);
  expect(a.told).toBe(1);
  expect(b.value).toBeNull();
  expect(b.told).toBe(0);
});
