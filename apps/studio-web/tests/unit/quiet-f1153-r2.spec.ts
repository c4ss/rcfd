// F-1153 (ADR 1063): run ids out of sight on the Canvas, without Electron.
//
// - U5: canvas/model.ts runIdParts on its controls and on the 9 texts of ADR 1058's E2o_a1: the parts joined are the
//   text, a run id (with its parentheses and the space before them) is hidden, and no shown part holds a long number.
// - U6: canvas/Canvas.tsx splits the canvas title and the step's text with runIdParts, says the hidden parts with Quiet
//   and keeps the exact text in a SlotProvenance.
import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { runIdParts } from '../../src/renderer/canvas/model.js';
import { longNumbers } from '../support/quiet-f1153.js';
import { appRoot as app } from '../support/rcfd.js';

/** ADR 1058 addendum 2: the 9 texts of E2o_a1, as the reading gave them. */
const E2O_A1 = [
  'run r-20261028T152641-f8c2: none to queued',
  'run r-20261028T152641-f8c2: queued to running',
  'run r-20261028T152641-f8c2: running to finished',
  'run r-20261028T152641-f8c2: 121 samples of residuals and monitors',
  'run r-20261028T152641-f8c2: 25 snapshots of ux, uy, p',
  'Internal flow and turbomachinery: cases/cavity-re100.toml (r-20261028T152641-f8c2)',
  'Heat transfer: cases/heated-cavity-ra1e4.toml (r-20261028T152641-3900)',
  'External aerodynamics: cases/cylinder-re100.toml (r-20261028T152128-d5cb)',
  'Internal flow and turbomachinery: cases/fan01-passage-upwind.toml (r-20261030T223519-0489)',
];

const split = (t: string) => {
  const parts = runIdParts(t);
  return { shown: parts.filter((p) => !p.hidden).map((p) => p.text), hidden: parts.filter((p) => p.hidden).map((p) => p.text), joined: parts.map((p) => p.text).join('') };
};

test('U5: runIdParts says a run id to readers only and keeps the text', () => {
  expect(split('run r-20261028T152641-f8c2: none to queued')).toEqual({ shown: ['run ', ': none to queued'], hidden: ['r-20261028T152641-f8c2'], joined: 'run r-20261028T152641-f8c2: none to queued' });
  const t = 'Heat transfer: cases/heated-cavity-ra1e4.toml (r-20261028T152641-3900)';
  expect(split(t)).toEqual({ shown: ['Heat transfer: cases/heated-cavity-ra1e4.toml'], hidden: [' (r-20261028T152641-3900)'], joined: t });
  expect(split('Cavity')).toEqual({ shown: ['Cavity'], hidden: [], joined: 'Cavity' });
  expect(E2O_A1.filter((x) => split(x).joined !== x)).toEqual([]);
  expect(E2O_A1.filter((x) => longNumbers(split(x).shown.join('')).length > 0)).toEqual([]);
});

test('U6: the canvas title and the step text go through runIdParts, Quiet and SlotProvenance', () => {
  const code = readFileSync(path.join(app, 'src', 'renderer', 'canvas', 'Canvas.tsx'), 'utf8').replace(/\/\/.*$/gm, '');
  expect((code.match(/runIdParts\(/g) ?? []).length).toBeGreaterThanOrEqual(2);
  expect(code).toMatch(/<Quiet\b/);
  expect(code).toMatch(/<SlotProvenance facts=\{\{ title: spec\.title \}\}/);
  expect(code).toMatch(/<SlotProvenance facts=\{\{ text: s\.text \}\}/);
});
