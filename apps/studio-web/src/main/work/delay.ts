// Test only: `RCFD_STUDIO_TEST_DELAY` holds a JSON object of delays in milliseconds before the engine is asked
// (`{"data": 1500, "projectOpen": 1500, "caseCheck": 1500, "caseSave": 1500}`), so the e2e tests can make an operation
// last longer than PROGRESS_AFTER_MS on any machine and cancel it while it is going. A delay ends at once when its
// operation is cancelled. Unset (always, outside the tests), every delay is 0 and nothing waits. No Electron import.

import { obj } from '../../shared/json.js';

type DelayPoint = 'data' | 'projectOpen' | 'caseCheck' | 'caseSave';

const MAX_DELAY_MS = 60_000;

/** A delay as the environment gives it, bounded; 0 for anything but a positive number. */
const delayMs = (v: unknown): number => (typeof v === 'number' && Number.isFinite(v) && v > 0 ? Math.min(MAX_DELAY_MS, Math.round(v)) : 0);

/** The delays of an environment (bad or missing values are 0). */
export function parseDelays(text: string | undefined): Readonly<Record<DelayPoint, number>> {
  let j: unknown = null;
  try {
    j = text ? JSON.parse(text) : null;
  } catch {
    // not JSON: no delays
  }
  const { data, projectOpen, caseCheck, caseSave } = obj(j);
  return { data: delayMs(data), projectOpen: delayMs(projectOpen), caseCheck: delayMs(caseCheck), caseSave: delayMs(caseSave) };
}

const delays = parseDelays(process.env['RCFD_STUDIO_TEST_DELAY']);

/** The configured delay of one point (0 unless the tests set it). */
export const testDelayMs = (point: DelayPoint): number => delays[point];

/** Waits the configured delay of `point`; resolves early (with `false`) when `signal` aborts. */
export function testDelay(point: DelayPoint, signal?: AbortSignal): Promise<boolean> {
  const ms = delays[point];
  if (ms <= 0) return Promise.resolve(true);
  if (signal?.aborted) return Promise.resolve(false);
  return new Promise((resolve) => {
    const t = setTimeout(() => {
      signal?.removeEventListener('abort', onAbort);
      resolve(true);
    }, ms);
    const onAbort = () => {
      clearTimeout(t);
      resolve(false);
    };
    signal?.addEventListener('abort', onAbort, { once: true });
  });
}
