// F-1367 (ADR 1451): the words for a run that diverged. W1 a session (the plots' sentences), W2 a run of a project (note,
// mark, band) and the loss words, W3 every other end reads as it did at b8d306c9f (diverged-f1367.base.json).
import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import type { FeedSnapshot } from '../../src/renderer/plots/feed.js';
import type { RunStatus } from '../../src/renderer/plots/useRunFeed.js';
import * as words from '../../src/renderer/plots/words.js';
import * as runs from '../../src/renderer/runs/model.js';
import * as bands from '../../src/renderer/workspace/model.js';
import * as loss from '../../src/shared/actions/loss.js';
import { runDetail } from '../../src/main/project/runs.js';
import { endsAsShown } from '../support/ends-f1367.js';
import { appRoot } from '../support/rcfd.js';

const GUARD = 'PIMPLE divergence guard: maximum Courant number is 51.2 at step 10, end of step; lower solver.dt or the relaxation factors';
const ready = { status: 'ready' } as FeedSnapshot;
const unavailable = { status: 'unavailable', message: 'no histories' } as FeedSnapshot;
const failed = (over: Partial<RunStatus>): RunStatus => ({ session: 's1', state: 'failed', ...over });

test('W1 a session that diverged says so with the engine’s message; one that failed gives its reason', () => {
  const d = failed({ error: GUARD, diverged: true });
  for (const what of ['residuals', 'monitor values']) {
    expect(words.noSeriesSentence(ready, d, 's1', what, false)).toBe(`No ${what}: session s1 diverged before it recorded any: ${GUARD}.`);
    expect(words.noSeriesSentence(unavailable, d, 's1', what, false)).toBe(`No ${what}: session s1 has diverged: ${GUARD}. The service says: no histories`);
    expect(words.noSeriesSentence(ready, failed({ error: 'the user function failed.' }), 's1', what, false)).toBe(
      `No ${what}: session s1 failed before it recorded any: the user function failed.`,
    );
    expect(words.noSeriesSentence(ready, failed({}), 's1', what, false)).toBe(`No ${what}: session s1 failed before it recorded any.`);
  }
  expect(words.noSeriesSentence(ready, d, 's1', 'residuals', true)).toBeNull();
  expect(words.pictogramOf(d)).toBe('failed');
  expect(words.stateWords(d)).toBe('has diverged');
  expect(words.stateWords(failed({ error: 'x' }))).toBe('has failed');
});

/** A run of a project as rcfd-mcp's run_status answers it, ended with the solver's finish `state`. */
const ended = (state: string, finish: string, reason: string | null = GUARD) => {
  const why = `the solver ended in state '${finish}' (exit 6): ${reason} (log: C:\\p\\runs\\r\\log.txt)`;
  const detail = runDetail(
    'r',
    {
      run: 'r',
      solver_version: 'rcfd',
      status: { state, step: 10, time: 0.5, updated: 'then', pid: null, reason: why, exit_code: 6 },
      events: [
        { kind: 'solver', solver: { event: 'start', steady: false } },
        { kind: 'solver', solver: { event: 'finish', state: finish, iterations: 10, elapsed_s: 1, reason } },
      ],
    },
    'then',
  );
  return { why, row: runs.runRows([{ id: 'r', case: 'cases/a.toml', created: 't', state, step: 10, time: 0.5, metrics: {} }], { r: detail }, {})[0]! };
};

test('W2 a project run that diverged: the solver’s message in the note, the second word on mark and band', () => {
  const { row } = ended('failed', 'diverged');
  expect(runs.shownState(row)).toBe('failed');
  expect(runs.result(row)).toEqual({ head: 'Stopped at step 10', note: `Diverged: ${GUARD}` });
  expect(runs.divergedMark(row)).toBe('Failed, diverged');
  expect(bands.bandOf(row, 10, 400, false)).toMatchObject({ state: 'failed', label: 'failed, diverged · 0.5 s', why: `Diverged: ${GUARD}` });
  expect(runs.divergedWhy(ended('failed', 'diverged', null).row)).toBe('Diverged: the solver gave no message.');

  // a failure that is no divergence, and a run that ended well, keep what they had
  const other = ended('failed', 'failed');
  expect(runs.result(other.row).note).toBe(other.why);
  expect(runs.divergedMark(other.row)).toBeUndefined();
  expect(bands.bandOf(other.row, 10, 400, false).label).toBe('failed · 0.5 s');
  expect('why' in bands.bandOf(other.row, 10, 400, false)).toBe(false);
  expect(runs.divergedWhy(ended('finished', 'diverged').row)).toBeNull();
});

test('W2 what a session loses names the divergence', () => {
  const facts = loss.statusFacts({ state: 'failed', error: GUARD, diverged: true, simulation: { iteration: 10 } });
  expect(loss.resultsWords(facts)).toBe('its results (failed, diverged, iteration 10)');
  expect(loss.statusFacts({ state: 'failed', error: 'x' })).toEqual({ state: 'failed', iteration: null });
});

test('W3 every other end reads as at b8d306c9f', () => {
  const base = JSON.parse(readFileSync(path.join(appRoot, 'tests', 'unit', 'diverged-f1367.base.json'), 'utf8')) as Record<string, unknown>;
  const now = JSON.parse(JSON.stringify(endsAsShown({ words, runs, bands, loss }))) as Record<string, unknown>;
  expect(Object.keys(base).length).toBe(8 * 3 + 7 * 6 * 2 * 2 * 3);
  expect(now).toEqual(base);
});
