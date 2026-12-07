// A queue that runs one task at a time, in order, with cancellation. A task that has not
// started is taken out of the queue; one that has started is let finish (the reader's worker cannot be interrupted
// mid-read, and a data ticket of the service must be read to its end to keep the connection in step) and its result is
// dropped. Either way the caller's promise rejects with DataFailure('cancelled') at once.
import type { DataError, DataErrorCode } from '../../shared/data.js';

/** A failure with a data error code (or a service error code), carried to the page unchanged. */
export class DataFailure extends Error {
  readonly code: number | DataErrorCode;
  readonly data: unknown;
  constructor(code: number | DataErrorCode, message: string, data?: unknown) {
    super(message);
    this.name = 'DataFailure';
    this.code = code;
    this.data = data;
  }
  toDataError(): DataError {
    return this.data === undefined ? { code: this.code, message: this.message } : { code: this.code, message: this.message, data: this.data };
  }
}

export interface Job<T> {
  readonly promise: Promise<T>;
  /** Cancels the job: its promise rejects with `cancelled` (nothing happens once it has settled). */
  cancel(reason?: DataFailure): void;
}

interface Entry {
  /** Runs the task and settles the job with its outcome (unless it has settled already). */
  readonly run: () => Promise<void>;
  readonly reject: (e: unknown) => void;
  settled: boolean;
  started: boolean;
}

export class SerialQueue {
  private readonly entries: Entry[] = [];
  private running = false;

  /** Tasks waiting (not started). */
  get waiting(): number {
    return this.entries.length;
  }

  push<T>(task: () => Promise<T>): Job<T> {
    let settle!: { readonly resolve: (v: T) => void; readonly reject: (e: unknown) => void };
    const promise = new Promise<T>((resolve, reject) => {
      settle = { resolve, reject };
    });
    const entry: Entry = {
      // a task that throws at once rejects its job as one whose promise rejects
      run: async () => {
        let outcome: { readonly ok: true; readonly v: T } | { readonly ok: false; readonly err: unknown };
        try {
          outcome = { ok: true, v: await task() };
        } catch (err) {
          outcome = { ok: false, err };
        }
        if (entry.settled) return;
        entry.settled = true;
        if (outcome.ok) settle.resolve(outcome.v);
        else settle.reject(outcome.err);
      },
      reject: (e) => settle.reject(e),
      settled: false,
      started: false,
    };
    this.entries.push(entry);
    this.pump();
    return {
      promise,
      cancel: (reason = new DataFailure('cancelled', 'cancelled')) => {
        if (entry.settled) return;
        entry.settled = true;
        if (!entry.started) {
          const i = this.entries.indexOf(entry);
          if (i >= 0) this.entries.splice(i, 1);
        }
        entry.reject(reason);
      },
    };
  }

  private pump(): void {
    if (this.running) return;
    const e = this.entries.shift();
    if (!e) return;
    this.running = true;
    e.started = true;
    void Promise.resolve()
      .then(() => e.run())
      .finally(() => {
        this.running = false;
        this.pump();
      });
  }
}
