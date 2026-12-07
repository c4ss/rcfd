// What serves the data port (F-804): the reader of `store.rts` of a project on this machine (local.ts), and the engine's
// derived pictures (derive.ts).
import type { DataRequest, DataWireResult } from '../../shared/data.js';
import type { DataBackend } from './bridge.js';
import { LocalData, WORKER_URL } from './local.js';
import { DataFailure, type Job } from './queue.js';
import type { DataRoots } from './roots.js';
import { DataFailure as Failure } from './queue.js';
import { testDelayMs } from '../work/delay.js';
import { runDerive, type DeriveEngine } from './derive.js';

/**
 * F-832: the tests' delay before a request reaches its route (none outside them). A cancel during it sends nothing to
 * the reader or the service; the job rejects at once, as SerialQueue's do.
 */
function delayed(ms: number, make: () => Job<DataWireResult>): Job<DataWireResult> {
  let inner: Job<DataWireResult> | null = null;
  let stop: ((e: DataFailure) => void) | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const promise = new Promise<DataWireResult>((resolve, reject) => {
    stop = reject;
    timer = setTimeout(() => {
      stop = null;
      inner = make();
      inner.promise.then(resolve, reject);
    }, ms);
  });
  return {
    promise,
    cancel: (reason = new Failure('cancelled', 'cancelled')) => {
      if (inner) return inner.cancel(reason);
      clearTimeout(timer);
      stop?.(reason);
      stop = null;
    },
  };
}

export class StudioData implements DataBackend {
  readonly local: LocalData;

  constructor(
    roots: DataRoots,
    workerUrl: URL = WORKER_URL,
    /** ADR 0738: the engine's rcfd that makes the derived pictures (src/main/data/derive.ts), or why there is none. */
    private readonly engine: DeriveEngine = { ok: false, reason: 'The Studio was not given the engine (rcfd) for derived pictures.' },
  ) {
    this.local = new LocalData(roots, workerUrl);
  }

  /** ADR 0738: `rcfd post derive` on a local store folder inside a data root. */
  private derive(p: string, snapshot: number, r: Extract<DataRequest, { op: 'derive' }>): Job<DataWireResult> {
    const engine = this.engine;
    if (!engine.ok) {
      const promise = Promise.reject(new DataFailure('not_configured', engine.reason));
      return { promise, cancel: () => undefined };
    }
    let inner: Job<DataWireResult> | null = null;
    let cancelled: DataFailure | null = null;
    const promise = (async () => {
      const dir = await this.local.roots.resolve(p);
      if (!dir.ok) throw new DataFailure('not_allowed', dir.message);
      if (cancelled) throw cancelled;
      inner = runDerive(engine.rcfd, dir.dir, snapshot, r.args);
      return inner.promise;
    })();
    return {
      promise,
      cancel: (reason = new DataFailure('cancelled', 'cancelled')) => {
        cancelled = reason;
        (inner as Job<DataWireResult> | null)?.cancel(reason);
      },
    };
  }

  run(r: Exclude<DataRequest, { op: 'cancel' }>): Job<DataWireResult> {
    const ms = testDelayMs('data');
    return ms > 0 ? delayed(ms, () => this.route(r)) : this.route(r);
  }

  private route(r: Exclude<DataRequest, { op: 'cancel' }>): Job<DataWireResult> {
    const p = r.store.path;
    switch (r.op) {
      case 'open':
        return this.local.open(p);
      case 'field':
        return this.local.field(p, r.snapshot, r.field);
      case 'surface':
        return this.local.surface(p);
      case 'surfaceField':
        return this.local.surfaceField(p, r.snapshot, r.field);
      case 'patchSurface':
        return this.local.patchSurface(p);
      case 'difference':
        return this.local.difference(p, r.snapshot, r.other.path, r.otherSnapshot, r.field);
      case 'derive':
        return this.derive(p, r.snapshot, r);
    }
  }

  async close(): Promise<void> {
    await this.local.close();
  }
}
