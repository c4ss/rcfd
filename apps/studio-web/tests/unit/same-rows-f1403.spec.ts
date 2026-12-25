// F-1403 (ADR 1515): the rows of the run list are kept while the view says the same of them, and only then.
import { expect, test } from '@playwright/test';
import { keepSame, sameData } from '../../src/renderer/runs/same.js';

const row = (id: string, step: number, detail: unknown = null) => ({ id, step, detail });
/** As the project port hands it over: every object new. */
const sent = <T>(v: T): T => structuredClone(v);

test('a view that says the same keeps the list itself; one run that went on is the only new row', () => {
  const a = [row('a', 1, { finish: { state: 'converged' }, set: ['x'] }), row('b', 5), row('c', 9)];
  expect(keepSame(a, sent(a))).toBe(a);
  const next = sent(a);
  next[1]!.step = 6;
  const kept = keepSame(a, next);
  expect(kept).not.toBe(a);
  expect(kept[0]).toBe(a[0]);
  expect(kept[1]).toBe(next[1]);
  expect(kept[2]).toBe(a[2]);
});

test('a run more, a run less and another order are seen', () => {
  const a = [row('a', 1), row('b', 2)];
  expect(keepSame(a, [...sent(a), row('c', 3)]).map((r) => r.id)).toEqual(['a', 'b', 'c']);
  expect(keepSame(a, sent(a).slice(1))).toEqual([a[1]]);
  const turned = keepSame(a, sent(a).reverse());
  expect(turned.map((r) => r.id)).toEqual(['b', 'a']);
  expect(turned[0]).toBe(a[1]);
});

test('any difference in the data counts', () => {
  for (const [x, y] of [
    [{ a: 1 }, { a: 2 }],
    [{ a: 1 }, { a: 1, b: undefined }],
    [{ a: undefined }, { b: undefined }],
    [{ a: null }, { a: {} }],
    [[], {}],
    [[1, 2], [2, 1]],
    [{ a: { b: [1, { c: 1 }] } }, { a: { b: [1, { c: 2 }] } }],
    [0, -0],
    ['1', 1],
  ] as const)
    expect(sameData(x, y), JSON.stringify([x, y])).toBe(false);
  expect(sameData({ a: Number.NaN, b: [1, { c: null }] }, { b: [1, { c: null }], a: Number.NaN })).toBe(true);
});
