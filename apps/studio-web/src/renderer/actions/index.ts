// The renderer's one door to the engine (F-827, G16). Surfaces call actions of the registry (src/shared/actions/)
// through the dispatcher made here; this module is the only renderer code that asks the service (`service.*` on window.studio), and
// tests/unit/actions-static.spec.ts fails when any other file under src/renderer does.
//
//   import { dispatch, availability } from '../actions';
//   const r = await dispatch('run.start', { session });   // r.ok ? r.result : r.error (code, message): never throws
//   const a = availability('run.pause', { session }, { session: { id: session, state } });  // a.available, a.reason
//
// Besides actions it passes on the two streams that are not calls: the connection state and the service's events
// (the main process owns events.poll; ADR 0801 addendum 2).
//
// F-829: every edit dispatched here is recorded in the history of its session (src/shared/actions/history.ts), which
// the undo controls (src/renderer/history/) take back and do again through the same dispatcher. `undo: false` keeps a
// change out of it (opening a case file is not an edit); `undo: {inverse, title}` gives a step the surface knows better.
import type { ServiceEventBatch, ServiceReply, ServiceState } from '../../shared/service.js';
import { Dispatcher, type ActionReply, type ActionTransport, type DispatchOptions } from '../../shared/actions/dispatcher.js';
import { History, type RecordOptions } from '../../shared/actions/history.js';
import type { ActionContext, ActionId, ActionParams, Availability } from '../../shared/actions/registry.js';

let dispatcher: Dispatcher | null = null;
let undoHistory: History | null = null;
let state: ServiceState | null = null;

/** dispatch's options: the dispatcher's, and how the edit enters the undo history (F-829). */
export interface StudioDispatchOptions extends DispatchOptions {
  readonly undo?: RecordOptions | false;
}

/** The renderer's dispatcher, made on first use (the action log lives as long as the page). */
export function actions(): Dispatcher {
  if (!dispatcher) {
    dispatcher = new Dispatcher({ call: serviceCall }, { context: () => ({ service: state }) });
    const made = new History(dispatcher);
    undoHistory = made;
    onServiceState((s) => {
      // a restarted service holds none of the sessions the histories are about
      if (state && s.instance !== state.instance) made.clear();
      state = s;
    });
    void serviceState().then((s) => {
      if (s) state ??= s;
    });
  }
  return dispatcher;
}

/** Dispatches one action: parameters checked, availability checked, the engine call made and logged. */
export async function dispatch<Id extends ActionId>(id: Id, params: ActionParams<Id>, options?: StudioDispatchOptions): Promise<ActionReply> {
  const r = await actions().dispatch(id, params, options);
  if (options?.undo !== false) history().record(r, options?.undo ?? {});
  return r;
}

/** The undo history of the page's edits, one per session (F-829). */
export function history(): History {
  actions();
  return undoHistory!;
}

/** Whether an action is available now (for a control's disabled state and its tooltip, G19), and why not. */
export function availability<Id extends ActionId>(id: Id, params: Partial<ActionParams<Id>> = {}, context: ActionContext = {}): Availability {
  return actions().availability(id, params as Record<string, unknown>, context);
}

/** The engine call of an action: one service method on the page's port. */
const serviceCall: ActionTransport['call'] = (method, params, options) =>
  window.studio.request('service.call', {
    method,
    ...(params !== undefined ? { params } : {}),
    ...(options?.timeoutMs !== undefined ? { timeoutMs: options.timeoutMs } : {}),
  });

/** The connection state now (null when the port cannot answer). */
async function serviceState(): Promise<ServiceState | null> {
  const r = await window.studio.request('service.state', {});
  return r.ok ? r.result : null;
}

/** Every later change of the connection state; returns the function that stops listening. */
function onServiceState(listener: (s: ServiceState) => void): () => void {
  const id = window.studio.onPush((p) => {
    if (p.kind === 'service.state') listener(p.state);
  });
  return () => window.studio.offPush(id);
}

/** The connection state now, and every later change; returns the function that stops listening. */
export function watchServiceState(listener: (s: ServiceState) => void): () => void {
  actions();
  const off = onServiceState(listener);
  void serviceState().then((s) => s && listener(s));
  return off;
}

let nextSubscription = 1;

/** The service's events from now on (optionally of one session); resolves with the function that stops them. */
export async function watchEvents(listener: (b: ServiceEventBatch) => void, session?: string): Promise<ServiceReply<() => void>> {
  const subscription = nextSubscription++;
  const id = window.studio.onPush((p) => {
    if (p.kind === 'service.events' && p.subscription === subscription) listener(p);
  });
  const r = await window.studio.request('service.subscribe', { subscription, ...(session !== undefined ? { session } : {}) });
  if (!r.ok) {
    window.studio.offPush(id);
    return r;
  }
  return {
    ok: true,
    result: () => {
      window.studio.offPush(id);
      void window.studio.request('service.unsubscribe', { subscription });
    },
  };
}
