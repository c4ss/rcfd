// F-984 (ADR 0854, U3): the data port takes the engine's slice, the derived picture a canvas `picture` panel draws in
// the field view's iso-surface layer: `parseDeriveArgs` accepts {kind: slice, field, axis, at} as given and refuses a
// slice that lacks any of the three or has a key beyond them; `deriveFlags` makes the `rcfd post derive` flags of it;
// the refusal of an unknown kind names slice after the three kinds of ADR 0738.
import { expect, test } from '@playwright/test';
import { parseDeriveArgs } from '../../src/main/data/bridge.js';
import { deriveFlags } from '../../src/main/data/derive.js';
import type { DeriveArgs } from '../../src/shared/data.js';

test('U3: parseDeriveArgs takes a slice with field, axis and at, and refuses one without them', () => {
  const good = { kind: 'slice', field: 'p', axis: 2, at: 0.2 };
  expect(parseDeriveArgs(good)).toEqual(good);
  const bad: [unknown, RegExp][] = [
    [{ kind: 'slice', axis: 2, at: 0.2 }, /a slice needs field, axis and at/],
    [{ kind: 'slice', field: 'p', at: 0.2 }, /a cut needs both axis and at|a slice needs field, axis and at/],
    [{ kind: 'slice', field: 'p', axis: 2 }, /a cut needs both axis and at|a slice needs field, axis and at/],
    [{ kind: 'slice', field: 'p', axis: 2, at: 0.2, keep: 'below' }, /unexpected 'keep'/],
  ];
  for (const [args, why] of bad) {
    const r = parseDeriveArgs(args);
    expect(typeof r, JSON.stringify(args)).toBe('string');
    expect(r as string, JSON.stringify(args)).toMatch(why);
  }
  expect(parseDeriveArgs({ kind: 'volume' })).toBe('args.kind must be one of cut_surface, iso, streamlines, slice');
});

test('U3: deriveFlags of a slice', () => {
  const a: DeriveArgs = { kind: 'slice', field: 'p', axis: 2, at: 0.2 };
  expect(deriveFlags(9, a)).toEqual(['--kind', 'slice', '--snapshot', '9', '--field', 'p', '--axis', 'z', '--at', '0.2', '--keep', 'below']);
});
