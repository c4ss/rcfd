// F-1152 (ADR 1057): the pure parts of the Studio's views through the quiet slots, without Electron.
//
// - W1: the widened rule (tests/support/quiet-glance.ts judgeWide) finds 7 long numbers once each and none in 10 clean texts.
// - W2: on ADR 1056's U2 controls it gives the violations judge gives.
// - G1: fmtGlanceTick is the tick text of the base where that has at most 4 significant digits, else fmtGlance's.
// - S1: the slots that show a number carry data-glance, format through src/shared/glance.ts and take no prose.
// - N1: no file of the renderer or the shared code but glance.ts formats a number itself (canvas/ and field/ are F-1153's,
//   dev/ is the developer's gallery).
import { expect, test } from '@playwright/test';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fmtGlance, fmtGlanceTick } from '../../src/shared/glance.js';
import { judge, type Collected } from '../support/quiet.js';
import { judgeWide, numberTokens, significantDigits } from '../support/quiet-glance.js';
import { appRoot as app } from '../support/rcfd.js';

const noComments = (s: string): string => s.replace(/\/\*[\s\S]*?\*\//g, '').replace(/(^|[^:])\/\/.*$/gm, '$1');
const none: Collected = { found: true, texts: [], paragraphs: [], panels: [] };
const texts = (...t: string[]): Collected => ({ ...none, texts: t.map((text) => ({ text, data: false })) });

const LONG = ['-4.4136e2', '12345', '1.2345', '0.0012345', '99,999', '1.0133e5', '-0.004911'];
const CLEAN = ['−0.223 Pa', '1.23e4', '1024', '1,024 cells', 'r-20261028T152641-f8c2', 'rcfd 0.1.0', '2026-12-05 10:11', '1e-7', 'it 1280', 'Re 100'];

test('W1: the widened rule finds every number of more than four significant digits once, and none in clean texts', () => {
  for (const text of LONG) expect(judgeWide(texts(text)), text).toEqual([{ rule: 'machine', what: 'long float', text }]);
  for (const text of CLEAN) expect(judgeWide(texts(text)), text).toEqual([]);
});

test('W2: the controls of ADR 1056 give the violations they gave', () => {
  // the controls of tests/unit/quiet-f995.spec.ts's U2, as they stand there
  const controls: readonly Collected[] = [
    texts('Pressure', '1.23 m/s', 'rcfd 0.1.0', 'r-20261028T152641-f8c2', 'Open project folder…', '−0.223 Pa'),
    texts('fnv64:0123abcd', '89abcdef01234567', 'runs/r-20261028', 'runs\\r-x', '{"client": "x"}', 'pid 4242', '2026-12-05T10:11:12', '0.2231117'),
    { ...none, texts: [{ text: 'fnv64:0123abcd', data: true }] },
    texts('One clause; another', 'A whole sentence.', 'First. Second'),
    { ...none, paragraphs: ['<p>Words</p>'] },
    {
      ...none,
      panels: [
        { name: 'over', area: 1000, textArea: 151, picture: true },
        { name: 'at', area: 1000, textArea: 150, picture: true },
        { name: 'words', area: 1000, textArea: 900, picture: false },
      ],
    },
  ];
  expect(controls.map((c) => judge(c).length)).toEqual([0, 8, 1, 3, 1, 1]);
  for (const c of controls) expect(judgeWide(c)).toEqual(judge(c));
});

/** The base's tickLabel (plots/range.ts at 39b40d6b8), run on 12 pairs. */
const PAIRS: readonly (readonly [number, number, string])[] = [
  [0, 0.1, '0'],
  [0.5, 0.1, '0.5'],
  [-0.15, 0.05, '-0.15'],
  [1500, 500, '1500'],
  [20000, 5000, '20000'],
  [-0.008, 0.002, '-0.008'],
  [100000, 50000, '1.0e5'],
  [150000, 50000, '1.5e5'],
  [0.0005, 0.0001, '5e-4'],
  [0.00012, 0.00002, '1.2e-4'],
  [2, 1, '2'],
  [1.25, 0.05, '1.25'],
];

test('G1: a tick is the text of its axis, at most four significant digits', () => {
  for (const [v, step, text] of PAIRS) expect(fmtGlanceTick(v, step), `${v} by ${step}`).toBe(text);
  for (const [v, step] of [[0.186007, 0.0000005], [12345, 5], [1.00025, 0.00005]] as const) expect(fmtGlanceTick(v, step), `${v} by ${step}`).toBe(fmtGlance(v));
  const out: string[] = [];
  for (let e = -6; e <= 6; e++) {
    for (const m of [1, 2, 5]) {
      const step = m * 10 ** e;
      for (let k = 0; k <= 10; k++) {
        const text = fmtGlanceTick(k * step, step);
        const n = numberTokens(text).map(significantDigits);
        if (text !== '0' && !(n.length === 1 && n[0]! >= 1 && n[0]! <= 4)) out.push(`${k} * ${step}: ${text}`);
      }
    }
  }
  expect(out).toEqual([]);
});

test('S1: the number slots are marked, format through the glance formatter and take no prose', () => {
  const code = noComments(readFileSync(path.join(app, 'src', 'renderer', 'ui', 'slots.tsx'), 'utf8'));
  const body = (name: string): string => {
    const at = code.indexOf(`export function ${name}(`);
    expect(at, name).toBeGreaterThan(-1);
    const end = code.indexOf('\n}', at);
    return code.slice(at, end);
  };
  for (const name of ['SlotKpi', 'SlotRange', 'SlotValue', 'SlotTick', 'SlotGlance']) expect(body(name), name).toContain('data-glance');
  expect(body('SlotValue')).toMatch(/\bfmtGlance\(/);
  expect(body('SlotTick')).toMatch(/\bfmtGlanceTick\(/);
  for (const [name, props] of [['SlotValue', 'ValueSlot'], ['SlotTick', 'TickSlot'], ['SlotGlance', 'GlanceSlot']] as const) {
    expect(body(name)).toContain(`: ${props})`);
    expect(code).toMatch(new RegExp(`interface ${props} extends NoProse\\b`));
  }
});

test('N1: no file outside canvas/, field/ and dev/ but glance.ts formats a number itself', () => {
  const files = (dir: string): string[] =>
    readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(path.join(dir, e.name)) : /\.tsx?$/.test(e.name) ? [path.join(dir, e.name)] : []));
  const src = path.join(app, 'src');
  const rel = (f: string) => path.relative(src, f).replace(/\\/g, '/');
  const read = [...files(path.join(src, 'renderer')), ...files(path.join(src, 'shared'))].filter((f) => !/^renderer\/(canvas|field|dev)\/|^shared\/glance\.ts$/.test(rel(f)));
  expect(read.length).toBeGreaterThan(100);
  const own = read.filter((f) => /\b(toFixed|toPrecision|toExponential|toLocaleString)\s*\(|Intl\.NumberFormat/.test(noComments(readFileSync(f, 'utf8')))).map(rel);
  expect(own).toEqual([]);
});
