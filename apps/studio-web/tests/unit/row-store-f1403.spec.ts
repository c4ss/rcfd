// F-1403 (ADR 1515): the store of the run list tells the cells of a run that has changed, and no others.
import { expect, test } from '@playwright/test';
import type { RunRow } from '../../src/renderer/runs/model.js';
import { RowStore } from '../../src/renderer/runs/rowStore.js';

const row = (id: string, step: number) => ({ id, step }) as RunRow;

test('only the cells of a changed run are told, once, after the rows are in', () => {
  const s = new RowStore();
  const a = row('a', 1);
  s.put([a, row('b', 1)]);
  s.tell();
  const told: string[] = [];
  const off = s.subscribe('a', () => told.push(`a ${s.get('a').step}`));
  s.subscribe('b', () => told.push(`b ${s.get('b').step}`));
  s.put([a, row('b', 2)]);
  expect(told, 'nothing before tell').toEqual([]);
  s.tell();
  s.tell();
  expect(told).toEqual(['b 2']);
  off();
  s.put([row('a', 5)]);
  s.tell();
  expect(told).toEqual(['b 2']);
  expect(s.get('b').step, 'a run that is gone keeps its last row').toBe(2);
  expect(() => s.get('c')).toThrow('no row of c');
});
