// The action dispatcher: the one path from the Studio's UI to the engine. A surface names an action of the
// registry with its parameters; the dispatcher checks the parameters against the action's schema and its availability,
// makes the engine call through a transport (in the renderer: the service part of window.studio, src/renderer/actions/), and gives
// back the engine's reply as a value, with the entry the undo history records (history.ts).
//
// Transport-agnostic and free of Node and DOM types, so the unit tests drive it against the fake service and the real
// `rcfd serve`, and the main process could use it too.
import type { CallOptions, ServiceError, ServiceMethod, ServiceReply } from '../service.js';
import { isJsonObject, type JsonObject } from './params.js';
import {
  actionParamsProblem,
  availability,
  sessionOf,
  type ActionCall,
  type ActionContext,
  type ActionId,
  type ActionParams,
  type RegisteredAction,
} from './registry.js';
import { findAction } from './all.js';

/** What the dispatcher needs from the service (in the renderer: `service.call` of window.studio). */
export interface ActionTransport {
  call(method: ServiceMethod, params?: Record<string, unknown>, options?: CallOptions): Promise<ServiceReply>;
}

interface ActionError {
  /** A service error code, or the dispatcher's own `unknown_action` and `unavailable`. */
  readonly code: ServiceError['code'];
  readonly message: string;
  readonly data?: unknown;
}

/** Who dispatched an action: the UI, or undo and redo. */
type ActionOrigin = 'ui' | 'undo' | 'redo';

/** One dispatched action, as the undo history records it. */
export interface LogEntry {
  /** Increases by one with each dispatched action, reads and changes alike. */
  readonly seq: number;
  readonly action: string;
  readonly params: JsonObject;
  readonly effect: 'read' | 'change';
  readonly origin: ActionOrigin;
  /** When it was dispatched (ISO 8601). */
  readonly at: string;
  /** Milliseconds until the reply. */
  readonly ms: number;
  /** False when the dispatcher refused it (unknown action, bad parameters, unavailable): nothing reached the engine. */
  readonly sent: boolean;
  readonly ok: boolean;
  readonly error?: ActionError;
  /** The session the action made (an action with `produces: 'session'`). */
  readonly session?: string;
  /** The actions that undo this one, in order (actions with an undo hook, after success); null when there are none. */
  readonly inverse?: readonly ActionCall[] | null;
}

export type ActionReply<T = unknown> =
  | { readonly ok: true; readonly result: T; readonly entry: LogEntry }
  | { readonly ok: false; readonly error: ActionError; readonly entry: LogEntry };

export interface DispatchOptions {
  /** Time limit of the engine call (default: the action's, else the service port's default). */
  readonly timeoutMs?: number;
  readonly origin?: ActionOrigin;
  /** Merged over the dispatcher's own context (the service state) for the availability check. */
  readonly context?: ActionContext;
}

// ---- the dispatcher

interface DispatcherOptions {
  /** What the dispatcher knows of the service (its state) for the availability check. */
  readonly context?: () => ActionContext;
  /** The clock of the entries (tests). */
  readonly now?: () => Date;
}

export class Dispatcher {
  private seq = 0;
  private readonly context: () => ActionContext;
  private readonly now: () => Date;

  constructor(
    private readonly transport: ActionTransport,
    options: DispatcherOptions = {},
  ) {
    this.context = options.context ?? (() => ({}));
    this.now = options.now ?? (() => new Date());
  }

  /** Whether `id` can be dispatched now, and why not. */
  availability(id: ActionId, params: Record<string, unknown> = {}, context: ActionContext = {}) {
    const a = findAction(id, 'service');
    return a ? availability(a, { ...this.context(), ...context }, params) : { available: false, reason: `'${id}' is not a registered action` };
  }

  /** Dispatches a registered action with typed parameters. */
  dispatch<Id extends ActionId>(id: Id, params: ActionParams<Id>, options: DispatchOptions = {}): Promise<ActionReply> {
    return this.dispatchCall({ action: id, params: params }, options);
  }

  /** Dispatches an action by name with parameters of unknown shape (a replayed script, undo). Never rejects. */
  async dispatchCall(call: { readonly action: string; readonly params?: unknown }, options: DispatchOptions = {}): Promise<ActionReply> {
    const seq = ++this.seq;
    const started = this.now();
    const t0 = Date.now();
    const origin = options.origin ?? 'ui';
    const a = findAction(call.action, 'service');
    const params = clean(call.params ?? {});
    const refuse = (error: ActionError, effect: 'read' | 'change'): ActionReply => {
      const entry: LogEntry = { seq, action: call.action, params, effect, origin, at: started.toISOString(), ms: 0, sent: false, ok: false, error };
      return { ok: false, error, entry };
    };
    if (!a) return refuse({ code: 'unknown_action', message: `'${call.action}' is not a registered action` }, 'change');
    const problem = actionParamsProblem(a, call.params ?? {});
    if (problem) return refuse({ code: 'bad_request', message: `${a.id}: ${problem}` }, a.effect);
    const av = availability(a, { ...this.context(), ...options.context }, params);
    if (!av.available) return refuse({ code: 'unavailable', message: av.reason }, a.effect);

    const before = await this.before(a, params);
    const reply = await this.send(a, params, options.timeoutMs);
    const base = { seq, action: a.id, params, effect: a.effect, origin, at: started.toISOString(), ms: Date.now() - t0, sent: true } as const;
    if (!reply.ok) {
      const entry: LogEntry = { ...base, ok: false, error: reply.error };
      return { ok: false, error: reply.error, entry };
    }
    const made = a.produces === 'session' ? sessionOf(reply.result) : null;
    const entry: LogEntry = {
      ...base,
      ok: true,
      ...(made ? { session: made } : {}),
      ...(a.undo ? { inverse: a.undo.inverse(params, reply.result, before) } : {}),
    };
    return { ok: true, result: reply.result, entry };
  }

  /** The reply of the read the undo of `a` needs before `a` runs, if any. */
  private async before(a: RegisteredAction, params: JsonObject): Promise<ServiceReply | null> {
    const pre = a.undo?.before?.(params);
    const b = pre ? findAction(pre.action, 'service') : undefined;
    return pre && b ? this.send(b, pre.params, undefined) : null;
  }

  private async send(a: RegisteredAction, params: JsonObject, timeoutMs: number | undefined): Promise<ServiceReply> {
    const limit = timeoutMs ?? a.timeoutMs;
    try {
      return await this.transport.call(a.id, params, limit !== undefined ? { timeoutMs: limit } : undefined);
    } catch (e) {
      // the service bridge answers with values and never rejects; a transport that throws is reported the same way
      return { ok: false, error: { code: 'disconnected', message: `the call did not reach the service: ${String(e)}` } };
    }
  }
}

/** A JSON copy of the parameters without undefined members: what is sent and recorded. */
function clean(params: unknown): JsonObject {
  if (typeof params !== 'object' || params === null || Array.isArray(params)) return {};
  try {
    const v: unknown = JSON.parse(JSON.stringify(params));
    return isJsonObject(v) ? v : {};
  } catch {
    return {};
  }
}
