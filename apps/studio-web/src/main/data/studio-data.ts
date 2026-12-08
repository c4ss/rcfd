// The two bulk data routes behind the data port: `local` reads `store.rts` of a project on this machine itself (R2,
// local.ts), `service` asks the connected service's `data.*` methods (R1, remote.ts); and the engine's derived pictures
// of a local store (derive.ts). The page chooses the route per store; nothing falls back from one to the other silently.
import type { DataRequest, DataWireResult } from '../../shared/data.js';
import type { DataBackend } from './bridge.js';
import { LocalData, WORKER_URL } from './local.js';
import { DataFailure, type Job } from './queue.js';
import { RemoteData, type RemoteService } from './remote.js';
import type { DataRoots } from './roots.js';
import { DataFailure as Failure } from './queue.js';
import { testDelayMs } from '../work/delay.js';
import { runDerive, type DeriveEngine } from './derive.js';

/**
 * The tests' delay before a request reaches its route (none outside them). A cancel during it sends nothing to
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
      if (inner) { inner.cancel(reason); return; }
      clearTimeout(timer);
      stop?.(reason);
      stop = null;
    },
  };
}

/** A job that fails at once with `bad_request` (an operation the route cannot give). */
function failed(message: string): Job<DataWireResult> {
  const promise = Promise.reject(new DataFailure('bad_request', message));
  return { promise, cancel: () => undefined };
}

export class StudioData implements DataBackend {
  readonly local: LocalData;
  readonly remote: RemoteData;

  constructor(
    service: RemoteService,
    roots: DataRoots,
    workerUrl: URL = WORKER_URL,
    /** The engine's rcfd that makes the derived pictures (src/main/data/derive.ts), or why there is none. */
    private readonly engine: DeriveEngine = { ok: false, reason: 'The Studio was not given the engine (rcfd) for derived pictures.' },
  ) {
    this.local = new LocalData(roots, workerUrl);
    this.remote = new RemoteData(service);
  }

  /** `rcfd post derive` on a local store folder inside a data root. */
  private derive(p: string, snapshot: number, r: Extract<DataRequest, { op: 'derive' }>): Job<DataWireResult> {
    const engine = this.engine;
    if (!engine.ok) {
      const promise = Promise.reject(new DataFailure('not_configured', engine.reason));
      return { promise, cancel: () => undefined };
    }
    let inner: Job<DataWireResult> | null = null;
    const cancelled: { reason: DataFailure | null } = { reason: null };
    const promise = (async () => {
      const dir = await this.local.roots.resolve(p);
      if (!dir.ok) throw new DataFailure('not_allowed', dir.message);
      if (cancelled.reason) throw cancelled.reason;
      inner = runDerive(engine.rcfd, dir.dir, snapshot, r.args);
      return inner.promise;
    })();
    return {
      promise,
      cancel: (reason = new DataFailure('cancelled', 'cancelled')) => {
        cancelled.reason = reason;
        inner?.cancel(reason);
      },
    };
  }

  run(r: Exclude<DataRequest, { op: 'cancel' }>, timeoutMs: number): Job<DataWireResult> {
    const ms = testDelayMs('data');
    return ms > 0 ? delayed(ms, () => this.route(r, timeoutMs)) : this.route(r, timeoutMs);
  }

  private route(r: Exclude<DataRequest, { op: 'cancel' }>, timeoutMs: number): Job<DataWireResult> {
    return r.store.route === 'local' ? this.routeLocal(r) : this.routeService(r, timeoutMs);
  }

  /** The local route: the Studio's own reader of store.rts, and the engine's derived pictures. */
  private routeLocal(r: Exclude<DataRequest, { op: 'cancel' }>): Job<DataWireResult> {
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
        if (r.other.route !== 'local') return failed('difference: both stores must be on the same route (local)');
        return this.local.difference(p, r.snapshot, r.other.path, r.otherSnapshot, r.field);
      case 'derive':
        return this.derive(p, r.snapshot, r);
    }
  }

  /** The service route: the connected service's data.* methods, which have the store, its surface and its fields only. */
  private routeService(r: Exclude<DataRequest, { op: 'cancel' }>, timeoutMs: number): Job<DataWireResult> {
    const p = r.store.path;
    switch (r.op) {
      case 'open':
        return this.remote.open(p, timeoutMs);
      case 'field':
        return this.remote.field(p, r.snapshot, r.field, timeoutMs);
      case 'surface':
        return this.remote.surface(p, timeoutMs);
      case 'surfaceField':
        // the service's data.* methods gather nothing; the page reads the whole field there (data.field)
        return failed('surfaceField: the service route has no surface values; read the whole field (data.field)');
      case 'patchSurface':
        // the mesh preview's store is a local file the engine wrote into the project
        return failed('patchSurface: the service route has no patch surface; the mesh preview reads its store locally');
      case 'difference':
        return failed('difference: the service route has no difference of two stores; it is computed by the local reader only');
      case 'derive':
        // no data.* method; the engine's rcfd post derive runs on a local store
        return failed('derive: the service route has no derived pictures; the engine makes them of a local store (rcfd post derive)');
    }
  }

  async close(): Promise<void> {
    this.remote.close();
    await this.local.close();
  }
}
