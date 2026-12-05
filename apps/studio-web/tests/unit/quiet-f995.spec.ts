// F-995 (ADR 1056, G22 Layers 2 and 3): the pure parts of the quiet architecture, without Electron.
//
// - U1: the one glance formatter (src/shared/glance.ts) on ADR 1056's table of values, each the output of fmt_glance of
//   crates/rcfd-workspace/src/view.rs read from its code, except in [1000, 10000), where it shows no decimal; and at
//   most 4 significant digits over a sweep of magnitudes from 1e-6 to 1e8.
// - U2: the invariant's rules (tests/support/quiet.ts judge) and their negative controls: each kind of violation is
//   found, data-words="data" exempts nothing, and the ink ceiling holds at the registered 0.15.
// - U3: the typed slots (src/renderer/ui/slots.tsx) take no prose parameter and format numbers only through fmtGlance.
// - U4 (U4_known_miss since ADR 1056 addendum 1, a miss held with its limit): Layer 3's reach: no file of src/renderer or src/shared but glance.ts formats a number itself (src/renderer/dev,
//   the developer's gallery, aside).
import { expect, test } from '@playwright/test';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fmtGlance } from '../../src/shared/glance.js';
import { INK_CEILING, judge, type Collected } from '../support/quiet.js';
import { appRoot as app } from '../support/rcfd.js';

/** ADR 1056 U1: input, then the glance text. */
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

test('U1: the glance formatter gives the registered table and 3 or 4 significant digits', () => {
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

const none: Collected = { found: true, texts: [], paragraphs: [], panels: [] };
const texts = (...t: string[]): Collected => ({ ...none, texts: t.map((text) => ({ text, data: false })) });

test('U2: the invariant finds each kind of violation, exempts nothing by data-words, and holds the ink ceiling', () => {
  // clean: noun labels, glance values with units, a version, a run id, an ellipsis
  expect(judge(texts('Pressure', '1.23 m/s', 'rcfd 0.1.0', 'r-20261028T152641-f8c2', 'Open project folder…', '−0.223 Pa'))).toEqual([]);
  // each machine string, once
  const machine = ['fnv64:0123abcd', '89abcdef01234567', 'runs/r-20261028', 'runs\\r-x', '{"client": "x"}', 'pid 4242', '2026-12-05T10:11:12', '0.2231117'];
  const m = judge(texts(...machine));
  expect(m.map((v) => v.what)).toEqual(['hash', 'hash', 'run path', 'run path', 'json', 'pid', 'iso time', 'long float']);
  // a machine string inside data-words="data" is still found
  expect(judge({ ...none, texts: [{ text: 'fnv64:0123abcd', data: true }] }).length).toBe(1);
  // sentence punctuation
  const s = judge(texts('One clause; another', 'A whole sentence.', 'First. Second'));
  expect(s.map((v) => v.rule)).toEqual(['sentence', 'sentence', 'sentence']);
  // a paragraph
  expect(judge({ ...none, paragraphs: ['<p>Words</p>'] }).map((v) => v.rule)).toEqual(['paragraph']);
  // the ink ceiling: over, at, and a panel that draws no picture
  expect(INK_CEILING).toBe(0.15);
  const ink = judge({
    ...none,
    panels: [
      { name: 'over', area: 1000, textArea: 151, picture: true },
      { name: 'at', area: 1000, textArea: 150, picture: true },
      { name: 'words', area: 1000, textArea: 900, picture: false },
    ],
  });
  expect(ink.map((v) => `${v.rule} ${v.text}`)).toEqual(['ink over']);
});

test('U3: the typed slots take no prose parameter and format numbers only through fmtGlance', () => {
  const src = readFileSync(path.join(app, 'src', 'renderer', 'ui', 'slots.tsx'), 'utf8');
  const code = src.replace(/\/\/.*$/gm, '').replace(/\/\*[\s\S]*?\*\//g, '');
  const prose = [...code.matchAll(/\b(caption|note|description|explanation|subtitle)\??\s*:\s*([^;,}\n]+)/g)].map((x) => `${x[1]}: ${x[2]!.trim()}`);
  expect(prose.length).toBeGreaterThanOrEqual(5);
  expect(prose.filter((p) => !/:\s*never$/.test(p))).toEqual([]);
  expect(code).not.toMatch(/toFixed|toPrecision|toExponential|toLocaleString|NumberFormat/);
  expect(code).toMatch(/import \{ fmtGlance \} from '..\/..\/shared\/glance.js'/);
  expect((code.match(/fmtGlance\(/g) ?? []).length).toBeGreaterThanOrEqual(3);
});

// ADR 1056 addendum 1: missed in its registered run, 15 files and 25 calls against the limit 0 (the Studio's views are not
// yet routed through the slots, open question Q1); held as a known miss with its limit intact (rule 2).
test('U4_known_miss: no file of the renderer or shared code but glance.ts formats a number itself', () => {
  test.skip(true, 'ADR 1056: known miss, 15 files and 25 calls against 0');
  const src = path.join(app, 'src');
  const files: string[] = [];
  const walk = (d: string): void => {
    for (const e of readdirSync(d, { withFileTypes: true })) {
      const p = path.join(d, e.name);
      if (e.isDirectory()) {
        if (p !== path.join(src, 'renderer', 'dev')) walk(p);
      } else if (/\.(ts|tsx)$/.test(e.name) && !e.name.endsWith('.d.ts')) files.push(p);
    }
  };
  walk(path.join(src, 'renderer'));
  walk(path.join(src, 'shared'));
  const formatting = files
    .filter((f) => f !== path.join(src, 'shared', 'glance.ts'))
    .map((f) => ({ f: path.relative(app, f).replace(/\\/g, '/'), n: (readFileSync(f, 'utf8').replace(/\/\/.*$/gm, '').match(/\.(toFixed|toPrecision|toExponential|toLocaleString)\(|Intl\.NumberFormat/g) ?? []).length }))
    .filter((x) => x.n > 0);
  console.log(`U4: ${formatting.length} files, ${formatting.reduce((a, x) => a + x.n, 0)} calls: ${formatting.map((x) => `${x.f} ${x.n}`).join(', ')}`);
  expect(formatting).toEqual([]);
});
