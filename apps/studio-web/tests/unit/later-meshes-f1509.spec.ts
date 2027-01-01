// F-1509 (ADR 1673 amendment 4): a run that changed its mesh on the way records each later mesh with its hash in run.json
// settings.later_meshes. The commands "reproduce" and "rerun" say when one of them is another file now.
import { expect, test } from '@playwright/test';
import { laterMeshes, reproduceCommand, rerunCommand, type HashCheck, type RunRecordFacts } from '../../src/shared/provenance.js';

const HASH = 'fnv64:0000000000000002';
const record = (settings: Record<string, unknown>): RunRecordFacts => ({
  id: 'r-20261227T100000-abcd',
  case: 'cases/a.toml',
  caseSnapshotHash: HASH,
  caseSource: null,
  caseDir: null,
  solverVersion: 'rcfd 0.1.0',
  created: '2026-12-27T10:00:00.000Z',
  settings: { mem_mb: null, priority: 0, set: [], threads: 1, ...settings },
  mesh: null,
  labels: {},
  rerunOf: null,
});
const check = (hash: string): HashCheck => ({ path: 'meshes/b.rcfdmesh', hash, recorded: HASH, matches: hash === HASH, error: null });

test('a later mesh that changed since the run is a gap of both commands; an unchanged one is none', () => {
  const changing = record({ later_meshes: { second: { path: 'meshes/b.rcfdmesh', hash: HASH } } });
  expect(laterMeshes(changing)).toEqual([{ path: 'meshes/b.rcfdmesh', hash: HASH }]);
  expect(laterMeshes(record({}))).toEqual([]);
  const gaps = (r: RunRecordFacts, laterMeshChecks?: readonly (HashCheck | null)[]) => {
    const same: HashCheck = { path: 'x', hash: HASH, recorded: HASH, matches: true, error: null };
    const common = { record: r, folder: '/p', snapshotCheck: same, engineNow: { name: 'rcfd', version: '0.1.0' }, laterMeshChecks };
    const start = reproduceCommand({ ...common, casePath: '/p/cases/a.toml', caseCheck: same }).gaps;
    expect(rerunCommand({ ...common, run: r.id }).gaps).toEqual(start);
    return start;
  };
  expect(gaps(record({}))).toEqual([]);
  expect(gaps(changing, [check(HASH)])).toEqual([]);
  expect(gaps(changing, [check('fnv64:0000000000000003')])).toEqual([
    `The mesh meshes/b.rcfdmesh changed since the run (hash fnv64:0000000000000003 now, ${HASH} when the run was made).`,
  ]);
});
