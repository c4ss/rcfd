// F-1367 (ADR 1451 W3): what the Studio's words say of every end of a run that is not a divergence, as one record. The
// unit test compares it with diverged-f1367.base.json, which this function wrote with the modules of b8d306c9f.
import type { RunDetail } from '../../src/shared/project.js';
import type * as Loss from '../../src/shared/actions/loss.js';
import type * as Runs from '../../src/renderer/runs/model.js';
import type * as Bands from '../../src/renderer/workspace/model.js';
import type { FeedSnapshot } from '../../src/renderer/plots/feed.js';
import type * as Words from '../../src/renderer/plots/words.js';

export interface Modules {
  readonly words: Pick<typeof Words, 'stateWords' | 'noSeriesSentence' | 'pictogramOf'>;
  readonly runs: Pick<typeof Runs, 'runRows' | 'result' | 'shownState'>;
  readonly bands: Pick<typeof Bands, 'bandOf'>;
  readonly loss: Pick<typeof Loss, 'statusFacts' | 'resultsWords'>;
}

const SESSION_STATES = ['defined', 'ready', 'running', 'paused', 'finished', 'stopped', 'failed', 'newer'];
const RUN_STATES = ['queued', 'running', 'paused', 'finished', 'failed', 'cancelled', 'newer'];
const FINISHES = [null, 'converged', 'not_converged', 'finished', 'interrupted', 'failed'];

export function endsAsShown(m: Modules): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  const feeds = [{ status: 'ready' } as FeedSnapshot, { status: 'unavailable', message: 'no histories' } as FeedSnapshot, null];
  for (const state of SESSION_STATES)
    for (const converged of [undefined, false, true]) {
      const status = { session: 's1', state, ...(converged === undefined ? {} : { converged }), simulation: { iteration: 7 } };
      const said = feeds.flatMap((f) =>
        ['residuals', 'monitor values'].flatMap((what) => [true, false].map((have) => m.words.noSeriesSentence(f, status, 's1', what, have))),
      );
      out[`session ${state} ${String(converged)}`] = [m.words.pictogramOf(status), m.words.stateWords(status), ...said, m.loss.resultsWords(m.loss.statusFacts(status))];
    }
  for (const state of RUN_STATES)
    for (const fin of FINISHES)
      for (const reason of [null, `${fin ?? 'created'}: residual targets met`])
        for (const step of [0, 10])
          for (const steady of [null, true, false]) {
            const time = steady === false ? 0.5 : 0;
            const finish = fin === null ? null : { state: fin, iterations: step, elapsed: 1, reason: 'residual targets met' };
            const detail: RunDetail = {
              id: 'r', state, step, time, updated: 'then', pid: null, reason, exitCode: 0, solverVersion: 'rcfd', steady, finish, history: [], readAt: 'then',
            };
            const row = m.runs.runRows([{ id: 'r', case: 'cases/a.toml', created: 't', state, step, time, metrics: {} }], { r: detail }, {})[0]!;
            out[`run ${state} ${fin} ${reason === null ? 'no reason' : 'reason'} ${step} ${String(steady)}`] = [m.runs.shownState(row), m.runs.result(row), m.bands.bandOf(row, step, 400, false)];
          }
  return out;
}
