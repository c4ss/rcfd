// F-1369 (ADR 1456), row M1: the monitor plot of a failed run that recorded residuals and no monitor does not say that the
// run ended "before it recorded any"; without residuals the sentence of F-1367 stays.
import { expect, test } from '@playwright/test';
import type { FeedSnapshot } from '../../src/renderer/plots/feed.js';
import type { RunStatus } from '../../src/renderer/plots/useRunFeed.js';
import { noSeriesSentence } from '../../src/renderer/plots/words.js';

const feed = (...names: string[]) => ({ status: 'ready', series: new Map(names.map((n) => [n, {}])) }) as unknown as FeedSnapshot;
const run = (over: Partial<RunStatus>): RunStatus => ({ session: 's1', state: 'failed', error: 'the guard tripped.', ...over });

test('M1 the sentence of a failed run without monitors', () => {
  const say = (f: FeedSnapshot, s: RunStatus, what = 'monitor values', have = false) => noSeriesSentence(f, s, 's1', what, have);
  const residuals = feed('u', 'p');
  expect(say(residuals, run({ diverged: true }))).toBe('No monitor values: session s1 recorded only residuals before it diverged: the guard tripped.');
  expect(say(residuals, run({}))).toBe('No monitor values: session s1 recorded only residuals before it failed: the guard tripped.');
  expect(say(feed(), run({ diverged: true }))).toBe('No monitor values: session s1 diverged before it recorded any: the guard tripped.');
  expect(say(feed(), run({ diverged: true }), 'residuals')).toBe('No residuals: session s1 diverged before it recorded any: the guard tripped.');
  expect(say(residuals, run({ diverged: true }), 'monitor values', true)).toBeNull();
  expect(say(residuals, run({ state: 'finished', converged: true }))).toContain('it records no series besides its residuals');
});
