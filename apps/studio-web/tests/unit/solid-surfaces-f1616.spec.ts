// F-1616 (ADR 1699): the Studio's side of a surface of a solid run that is no patch of its store, without Electron.
//
// - U1: the arguments of the new kind go to the engine as they are; a surface without a name and a key of another kind are
//   refused.
// - U2: another surface, field or snapshot reads the object again; a change of its range does not.
import { expect, test } from '@playwright/test';
import { parseDeriveArgs } from '../../src/main/data/bridge.js';
import { deriveFlags } from '../../src/main/data/derive.js';
import { deriveArgs, partKey } from '../../src/renderer/scene/load.js';
import type { DrawnObject } from '../../src/shared/windows.js';

const derive = (o: Record<string, unknown> = {}) => ({ kind: 'patch', patch: 'upper end', field: 'von_mises', edges: true, ...o });
const body = (o: Partial<DrawnObject> = {}): DrawnObject => ({
  run: 'r-1',
  snapshot: 0,
  show: 'surface',
  box: { min: [0, 0, 0], max: [1, 1, 1] },
  field: 'von_mises',
  unit: 'Pa',
  range: [0, 1],
  patch: 'upper end',
  patch_index: null,
  derive: derive(),
  ...o,
});

test('U1: the arguments of the new kind, and what is refused', () => {
  const args = deriveArgs(derive());
  expect(args).toEqual(derive());
  expect(parseDeriveArgs(args)).toEqual(args);
  expect(deriveFlags(0, args)).toEqual(['--kind', 'patch', '--snapshot', '0', '--field', 'von_mises', '--edges', '--patch', 'upper end']);
  // a plain body: the engine says no field and no edges
  expect(deriveArgs(derive({ field: null, edges: false }))).toEqual({ kind: 'patch', patch: 'upper end' });
  expect(parseDeriveArgs({ kind: 'patch', patch: 'load' })).toEqual({ kind: 'patch', patch: 'load' });
  for (const bad of [{ kind: 'patch' }, { kind: 'patch', patch: '' }, { kind: 'patch', patch: '--out' }, { kind: 'patch', patch: 'load', axis: 0, at: 0 }, { kind: 'patch', patch: 'load', edges: 1 }, { kind: 'cut_surface', patch: 'load' }])
    expect(typeof parseDeriveArgs(bad), JSON.stringify(bad)).toBe('string');
});

test('U2: what reads the object again', () => {
  expect(partKey(body({ range: [0, 2] }))).toBe(partKey(body()));
  for (const o of [{ patch: 'load', derive: derive({ patch: 'load' }) }, { field: null, derive: derive({ field: null }) }, { snapshot: 1 }, { derive: undefined }]) expect(partKey(body(o))).not.toBe(partKey(body()));
});
