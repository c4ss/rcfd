// F-738, ADR 1386 amendment 7: the number of the numerical defaults in a run's record (settings.numeric_defaults) is a gap of
// the reproduce and rerun commands only when it is not the engine's number now.
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { expect, test } from '@playwright/test';
import { NUMERIC_DEFAULTS, reproduceCommand, rerunCommand, type RunRecordFacts } from '../../src/shared/provenance.js';

const record = (more: Record<string, unknown>): RunRecordFacts => ({
  id: 'r',
  case: 'cases/x.toml',
  caseSnapshotHash: 'fnv64:0000000000000001',
  caseSource: null,
  caseDir: null,
  solverVersion: 'rcfd 0.1.0',
  created: '2026-12-24T00:00:00Z',
  settings: { mem_mb: null, priority: 0, set: [], threads: 1, ...more },
  mesh: null,
  labels: {},
  rerunOf: null,
});
const engineNow = { name: 'rcfd', version: '0.1.0' };
const same = { path: 'cases/x.toml', hash: 'fnv64:0000000000000001', recorded: 'fnv64:0000000000000001', matches: true, error: null };
const both = (r: RunRecordFacts) => [
  reproduceCommand({ record: r, casePath: '/p/cases/x.toml', folder: '/p', caseCheck: same, snapshotCheck: null, engineNow }),
  rerunCommand({ run: 'r', folder: '/p', record: r, snapshotCheck: null, engineNow }),
];

test('N1 the Studio holds the number of the engine', () => {
  // npx playwright runs in apps/studio-web
  const rust = readFileSync(path.resolve('../../crates/rcfd-project/src/records.rs'), 'utf8');
  expect(/pub const NUMERIC_DEFAULTS: u64 = (\d+);/.exec(rust)?.[1]).toBe(String(NUMERIC_DEFAULTS));
});

test('N2 a run under the present defaults leaves no gap, and the command does not carry the number', () => {
  for (const c of both(record({ numeric_defaults: NUMERIC_DEFAULTS }))) {
    expect(c.gaps).toEqual([]);
    expect(c.text).not.toContain('numeric');
  }
});

test('N3 a run under other defaults says so, once', () => {
  for (const c of both(record({ numeric_defaults: NUMERIC_DEFAULTS + 1 }))) {
    expect(c.gaps).toHaveLength(1);
    expect(c.gaps[0]).toContain(`settings.numeric_defaults is ${NUMERIC_DEFAULTS + 1}, now ${NUMERIC_DEFAULTS}`);
  }
});
