// The glance number formatter (3 or 4 significant digits) and the texts built on it.
import { expect, test } from '@playwright/test';
import { fmtGlance } from '../../src/shared/glance.js';
import { settingGlance } from '../../src/renderer/canvas/model.js';
import { domainGlance } from '../../src/renderer/field/viewExtras.js';

/** Input, then the glance text. */
const TABLE: readonly (readonly [number, string])[] = [
  [0, '0'],
  [-0, '0'],
  [Number.NaN, '—'],
  [Number.POSITIVE_INFINITY, '—'],
  [1, '1'],
  [1.5, '1.5'],
  [0.5, '0.5'],
  [3.14159, '3.142'],
  [0.123456, '0.123'],
  [0.0123456, '0.0123'],
  [0.00123456, '0.00123'],
  [12.3456, '12.35'],
  [100, '100'],
  [123.456, '123.5'],
  [1234.56, '1235'],
  [9999.4, '9999'],
  [-0.223111718893, '-0.223'],
  [12345.6, '1.23e4'],
  [1e6, '1.00e6'],
  [1e-4, '1.00e-4'],
  [0.0001234, '1.23e-4'],
  [-2.5e-5, '-2.50e-5'],
];

/** Significant digits of a glance text: the mantissa's digits without leading zeros (and an integer's trailing zeros). */
function significant(s: string): number {
  let m = s.replace(/^-/, '').replace(/e.*$/, '');
  if (!m.includes('.')) m = m.replace(/0+$/, '');
  return m.replace('.', '').replace(/^0+/, '').length;
}

test('the glance formatter gives its table and 3 or 4 significant digits', () => {
  const got = TABLE.map(([v]) => fmtGlance(v));
  expect(got).toEqual(TABLE.map(([, s]) => s));
  const over: string[] = [];
  for (let k = -6; k <= 8; k++) {
    for (const m of [1, 1.2345678, 9.87654321, 5.5555, 3.3333333]) {
      for (const v of [m * 10 ** k, -m * 10 ** k]) {
        const s = fmtGlance(v);
        const n = significant(s);
        if (n < 1 || n > 4) over.push(`${v}: ${s} (${n})`);
      }
    }
  }
  expect(over).toEqual([]);
});

test('settingGlance and domainGlance show their values through the glance formatter', () => {
  expect([0.01, 0.0123456, 101325, 'upwind', true, [1, 2]].map(settingGlance)).toEqual(['0.01', '0.0123', '1.01e5', 'upwind', 'true', null]);
  expect(domainGlance([2, 1])).toBe('2 × 1');
  expect(domainGlance([0.0123456, 1])).toBe('0.0123 × 1');
});
