// F-1153 (ADR 1058): the pure parts of the Canvas's panel kinds through the quiet slots, without Electron.
//
// - U1: the widened long-number rule (tests/support/quiet-f1153.ts longNumbers) on its controls, and the glance
//   formatter never flagged by it over 150 values from 1e-6 to 1e8.
// - U2: the shown text of a setting's value (canvas/model.ts settingGlance) and of the domain (field/viewExtras.ts
//   domainGlance).
// - U3: the static reach of the slots and the formatter in canvas/Canvas.tsx and the field view's files: no number
//   formatted by hand, no exact formatter as a JSX child, no paragraph in field/, the slots imported and used.
// ADR 1056's negative controls of judge (its U2, tests/unit/quiet-f995.spec.ts) are run as they are (ADR 1058 U4).
import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fmtGlance } from '../../src/shared/glance.js';
import { settingGlance } from '../../src/renderer/canvas/model.js';
import { domainGlance } from '../../src/renderer/field/viewExtras.js';
import { judgeWide, longNumbers } from '../support/quiet-f1153.js';
import { appRoot as app } from '../support/rcfd.js';

test('U1: longNumbers flags every number of more than four significant digits, and no glance text', () => {
  const flagged = ['-4.4136e2', '1.0133e5', '12,345 cells', '0.1860070', 'r-20261028T152641-3900', '12345', '9.600017471509944e-7'];
  const clean = ['1234', '0.0001234', '1,024 cells', '1.00e-4', '10000', '2026-12-05', 'rcfd 0.1.0', 'fnv64:0123abcd'];
  expect(flagged.filter((t) => longNumbers(t).length === 0)).toEqual([]);
  expect(clean.filter((t) => longNumbers(t).length > 0)).toEqual([]);
  // judgeWide: one finding per text that holds a long number, besides judge's own
  const v = judgeWide({ found: true, texts: flagged.concat(clean).map((text) => ({ text, data: false })), paragraphs: [], panels: [] });
  expect(v.filter((x) => x.what === 'long number').map((x) => x.text)).toEqual(flagged);
  // 150 values from 1e-6 to 1e8, each through the glance formatter
  const over: string[] = [];
  for (let i = 0; i < 150; i++) {
    const x = 10 ** (-6 + (14 * i) / 149) * (1 + 0.123456789 * (i % 7));
    const s = fmtGlance(i % 2 === 0 ? x : -x);
    if (longNumbers(s).length > 0) over.push(s);
  }
  expect(over).toEqual([]);
});

test('U2: settingGlance and domainGlance show their values through the glance formatter', () => {
  expect([0.01, 0.0123456, 101325, 'upwind', true, [1, 2]].map(settingGlance)).toEqual(['0.01', '0.0123', '1.01e5', 'upwind', 'true', null]);
  expect(domainGlance([2, 1])).toBe('2 × 1');
  expect(domainGlance([0.0123456, 1])).toBe('0.0123 × 1');
});

/** The code of a file without its comments. */
const code = (rel: string): string =>
  readFileSync(path.join(app, rel), 'utf8')
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/\{\/\*[\s\S]*?\*\/\}/g, '')
    .replace(/(^|[^:'"`])\/\/.*$/gm, '$1');

test('U3: the canvas and the field view format numbers only through the glance formatter and give their chrome through the slots', () => {
  const files = ['src/renderer/canvas/Canvas.tsx', 'src/renderer/field/FieldViewport.tsx', 'src/renderer/field/Legend.tsx', 'src/renderer/field/DerivedControls.tsx'];
  const found: string[] = [];
  for (const f of files) {
    const src = code(f);
    for (const m of src.matchAll(/\b(toFixed|toPrecision|toExponential|toLocaleString|NumberFormat)\b/g)) found.push(`${f}: ${m[1]}`);
    for (const line of src.split('\n')) {
      const t = line.trim();
      if (!(t.startsWith('{') || t.includes('>{'))) continue;
      for (const fn of ['tickLabel(', 'f32Text(', 'lengthText(', 'domainText(']) if (t.includes(fn)) found.push(`${f}: JSX child ${fn} in ${t.slice(0, 80)}`);
    }
    if (f.includes('/field/')) for (const m of src.matchAll(/<p\b[^>]*>/g)) if (!m[0].includes('role="alert"')) found.push(`${f}: ${m[0].slice(0, 60)}`);
  }
  expect(found).toEqual([]);
  const canvas = code('src/renderer/canvas/Canvas.tsx');
  expect(canvas).toMatch(/import \{[^}]*\bSlotException\b[^}]*\} from '\.\.\/ui\/slots\.js'/);
  for (const slot of ['SlotLabel', 'SlotKpi', 'SlotException']) {
    expect(canvas, `Canvas.tsx imports ${slot}`).toMatch(new RegExp(`import \\{[^}]*\\b${slot}\\b[^}]*\\} from '\\.\\./ui/slots\\.js'`));
    expect(canvas, `Canvas.tsx uses ${slot}`).toMatch(new RegExp(`<${slot}\\b`));
  }
  const legend = code('src/renderer/field/Legend.tsx');
  for (const slot of ['SlotLabel', 'SlotUnit']) expect(legend, `Legend.tsx uses ${slot}`).toMatch(new RegExp(`<${slot}\\b`));
  expect(legend).toMatch(/export interface LegendProps extends NoProse\b/);
});
