// The provenance of a residual of the runs table, and the order in which Ctrl+I steps through the numbers of a
// focused element (src/renderer/provenance/registry.ts).
import { expect, test } from '@playwright/test';
import { numberFacts, type Fact, type RunProvenance } from '../../src/shared/provenance.js';
import { residualValue } from '../../src/renderer/provenance/sources.js';
import { numbersOf, type TriggerEntry } from '../../src/renderer/provenance/registry.js';

const of = (rows: readonly Fact[]): Record<string, string> => Object.fromEntries(rows);
const RUN = 'r-20261028T152641-f8c2';

/** A run's provenance as the port gives it, as far as a number's facts read it. */
const run = (units: Record<string, string>): RunProvenance =>
  ({ run: RUN, record: { solverVersion: 'rcfd 0.1.0' }, recordError: null, units, unitsNote: null, timeUnit: 's' }) as unknown as RunProvenance;

test('a residual of the runs table: run_status’s value of that run, the unit of that run’s series', () => {
  const src = residualValue({ run: RUN, equation: 'u', shown: '7.40e-7', value: 7.395e-7 });
  expect(of(numberFacts(src, run({ res_u: '', res_p: 'Pa' })))).toEqual({
    Value: '7.40e-7 (7.395e-7)',
    Unit: `none, empty in runs/${RUN}/output/monitors.json`,
    Run: RUN,
    Snapshot: 'none: the last line of residuals.jsonl, not a snapshot',
    File: `runs/${RUN}/residuals.jsonl`,
    'Read by': 'run_status (rcfd-mcp, read-only), last_residual.residuals.u, the file’s last line',
    Rounded: 'by the Studio, to 3 significant figures',
    Engine: 'rcfd 0.1.0',
  });
  const p = residualValue({ run: RUN, equation: 'p', shown: 'x', value: 1 });
  expect(of(numberFacts(p, run({ res_u: 'm', res_p: 'Pa' })))['Unit']).toBe(`Pa, runs/${RUN}/output/monitors.json`);
  expect(of(numberFacts(src, run({})))['Unit']).toMatch(/^none: .* has no series res_u$/);
});

// ---- the registry's order, on stand-in elements

interface El {
  readonly name: string;
  readonly parent: El | null;
  contains(o: El): boolean;
  closest(): El | null;
  compareDocumentPosition(o: El): number;
  readonly dataset: Record<string, string | undefined>;
}
function el(name: string, parent: El | null, keys?: string): El {
  const e: El = {
    name,
    parent,
    dataset: keys === undefined ? {} : { provenance: keys },
    contains: (o) => {
      for (let a: El | null = o; a; a = a.parent) if (a === e) return true;
      return false;
    },
    closest: () => {
      for (let a: El | null = e; a; a = a.parent) if (a.dataset['provenance'] !== undefined) return a;
      return null;
    },
    // in this test a name is its place in the document
    compareDocumentPosition: (o) => (o.name > e.name ? 4 : 2),
  };
  return e;
}
const entry = (e: El, key: string | null, member: boolean): TriggerEntry => ({ el: () => e as unknown as HTMLElement, key, member, open: () => undefined });
const steps = (all: TriggerEntry[], at: El) => numbersOf(all, at as unknown as Element).map((t) => (t.el() as unknown as El).name);

test('the numbers of a focused element: its own; the row’s; the named ones in order; then the passive ones inside, in document order', () => {
  const row = el('row', null);
  const cell = el('cell', row);
  const result = entry(el('result', row), null, false);
  const b = entry(el('m2', row), null, true);
  const a = entry(el('m1', cell), null, true);
  const all = [b, result, a];
  expect(steps(all, row)).toEqual(['result', 'm1', 'm2']);
  expect(steps(all, cell)).toEqual(['m1']);
  expect(steps(all, result.el() as unknown as El)).toEqual(['result']);
  // a view that names its readout, its domain, a scale bar (inside it) and the ticks: the readout first, the bar once
  const view = el('view', null, 'readout domain scale tick-0 tick-1 not-here');
  const listed = [
    entry(el('tick1', null), 'tick-1', true),
    entry(el('bar', view), 'scale', true),
    entry(el('tick0', null), 'tick-0', true),
    entry(el('domain', null), 'domain', true),
    entry(el('readout', null), 'readout', false),
    entry(el('other', null), 'other', true),
  ];
  expect(steps(listed, view)).toEqual(['readout', 'domain', 'bar', 'tick0', 'tick1']);
  expect(steps(listed, el('inner', view))).toEqual(['readout', 'domain', 'bar', 'tick0', 'tick1']);
  expect(steps(listed, el('elsewhere', null))).toEqual([]);
  // a key with a space (a case key's path) is one key when a number has it
  const key = el('key', null, 'st:boundaries.my wall.velocity');
  expect(steps([entry(el('v', null), 'st:boundaries.my wall.velocity', false)], key)).toEqual(['v']);
});
