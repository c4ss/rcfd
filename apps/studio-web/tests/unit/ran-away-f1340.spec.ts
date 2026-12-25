// F-1340 (ADR 1534), row W1: a run or a session whose turbulence quantities ran away (the engine's `turbulence_runaway`) says so
// beside its state, with the engine's sentence, and is not marked as converged; every other end reads as before.
import { expect, test } from '@playwright/test';
import { runDetail, runEntry } from '../../src/main/project/runs.js';
import type { RunStatus } from '../../src/renderer/plots/useRunFeed.js';
import * as words from '../../src/renderer/plots/words.js';
import * as runs from '../../src/renderer/runs/model.js';
import * as bands from '../../src/renderer/workspace/model.js';
import { endWord, ranAwayOf, runChoice } from '../../src/shared/ends.js';

const MESSAGE = 'omega has run away: 2.553e10 at step 23, in cell 7 at (1, 0, 0); the numbers of this run from there on are not a solution';
const record = { quantity: 'omega', step: 23, message: MESSAGE };
const entry = { id: 'r', case: 'cases/a.toml', created: 't', state: 'finished', step: 30, time: 0.3, metrics: {} };

/** A finished run as run_status answers it, with the solver's finish `state`. */
const ended = (state: string, finish: string, more: object = {}) => {
  const answer = {
    run: 'r',
    solver_version: 'rcfd',
    status: { state, step: 30, time: 0.3, updated: 'then', pid: null, reason: `${finish}: end time reached`, exit_code: 0 },
    events: [
      { kind: 'solver', solver: { event: 'start', steady: false } },
      { kind: 'solver', solver: { event: 'finish', state: finish, iterations: 30, elapsed_s: 1, reason: 'end time reached' } },
    ],
    ...more,
  };
  return runs.runRows([{ ...entry, state }], { r: runDetail('r', answer, 'then') }, {})[0]!;
};

test('W1 the lists', () => {
  const away = runEntry({ ...entry, turbulence_runaway: record });
  expect(away).toEqual({ ...entry, ranAway: MESSAGE });
  expect(runChoice(away)).toBe('cases/a.toml · finished, ran away · step 30');
  expect(endWord({ state: 'finished', ...ranAwayOf({ turbulence_runaway: record }) })).toBe('finished, ran away');
  expect(endWord({ state: 'failed', diverged: true, ranAway: MESSAGE })).toBe('failed, diverged');
  // a record without a sentence is still one
  expect(ranAwayOf({ turbulence_runaway: {} })).toEqual({ ranAway: 'the engine gave no message.' });
  for (const none of [entry, {}, null, undefined, { turbulence_runaway: null }]) expect(ranAwayOf(none)).toEqual({});
  expect('ranAway' in runEntry(entry)).toBe(false);
});

test('W1 a run of a project', () => {
  for (const finish of ['finished', 'converged']) {
    const row = ended('finished', finish, { turbulence_runaway: record });
    expect(runs.shownState(row)).toBe('finished');
    expect(runs.badEndMark(row)).toBe('Finished, ran away');
    expect(runs.ranAwayMark(row)).toBe('Finished, ran away');
    expect(runs.badEndWhy(row)).toBe(`Ran away: ${MESSAGE}`);
    expect(runs.result(row).note).toBe(`Ran away: ${MESSAGE}`);
    const band = bands.bandOf(row, 30, 400, false);
    expect(band).toMatchObject({ state: 'finished', label: 'finished, ran away · 0.3 s', why: `Ran away: ${MESSAGE}` });
    expect(band.segments.some((s) => s.kind === 'converged')).toBe(false);
  }
});

test('W1 every other run reads as before', () => {
  for (const [finish, state] of [['finished', 'finished'], ['converged', 'converged'], ['not_converged', 'finished']] as const) {
    const row = ended('finished', finish);
    expect(runs.shownState(row)).toBe(state);
    expect(runs.badEndMark(row)).toBeUndefined();
    expect(runs.badEndWhy(row)).toBeNull();
    expect(runs.result(row).note).not.toContain('Ran away');
    expect('why' in bands.bandOf(row, 30, 400, false)).toBe(false);
  }
  // a failed run keeps its own end, and in the Runs view, whose note says why, its own word
  expect(runs.ranAwayMark(ended('failed', 'diverged', { turbulence_runaway: record }))).toBeUndefined();
  expect(runs.badEndWhy(ended('failed', 'diverged', { turbulence_runaway: record }))).toBe('Diverged: end time reached');
  expect(runs.badEndMark(ended('failed', 'failed', { turbulence_runaway: record }))).toBeUndefined();
});

test('W1 a session', () => {
  const done = (over: Partial<RunStatus>): RunStatus => ({ session: 's1', state: 'finished', ...over });
  const away = done({ converged: false, turbulence_runaway: record });
  expect(words.stateWords(away)).toBe('has finished, but its turbulence ran away');
  expect(words.pictogramOf(away)).toBe('finished');
  expect(words.stateWords(done({ converged: true }))).toBe('has finished and converged');
  expect(words.stateWords(done({ converged: false }))).toBe('has finished without converging');
});
