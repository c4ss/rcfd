// The renderer's one door to the engine. Surfaces call actions of the registry (src/shared/actions/)
// through the dispatcher made here; this module is the only renderer code that asks the service (`service.*` on window.studio), and
// tests/unit/actions-static.spec.ts fails when any other file under src/renderer does.
//
//   import { dispatch, availability } from '../actions';
//   const r = await dispatch('run.start', { session });   // r.ok ? r.result : r.error (code, message): never throws
//   const a = availability('run.pause', { session }, { session: { id: session, state } });  // a.available, a.reason
//
// Besides actions it passes on the two streams that are not calls: the connection state and the service's events
//
// Every edit dispatched here is recorded in the history of its session (src/shared/actions/history.ts), which
// the undo controls (src/renderer/history/) take back and do again through the same dispatcher. `undo: false` keeps a
// change out of it (opening a case file is not an edit); `undo: {inverse, title}` gives a step the surface knows better.
import type { ServiceEventBatch, ServiceReply, ServiceState } from '../../shared/service.js';
import { Dispatcher, type ActionReply, type ActionTransport, type DispatchOptions } from '../../shared/actions/dispatcher.js';
import { History, type RecordOptions } from '../../shared/actions/history.js';
import { availability as registryAvailability, type ActionContext, type ActionId, type ActionParams, type Availability, type RegisteredAction } from '../../shared/actions/registry.js';

let made: { readonly dispatcher: Dispatcher; readonly history: History } | null = null;
let state: ServiceState | null = null;

/** dispatch's options: the dispatcher's, and how the edit enters the undo history. */
interface StudioDispatchOptions extends DispatchOptions {
  readonly undo?: RecordOptions | false;
}

/** The renderer's dispatcher and undo history, made on first use (the action log lives as long as the page). */
function setup(): { readonly dispatcher: Dispatcher; readonly history: History } {
  if (made) return made;
  const dispatcher = new Dispatcher({ call: serviceCall }, { context: () => ({ service: state }) });
  const history = new History(dispatcher);
  made = { dispatcher, history };
  onServiceState((s) => {
    // a restarted service holds none of the sessions the histories are about
    if (state && s.instance !== state.instance) history.clear();
    state = s;
  });
  void serviceState().then((s) => {
    if (s) state ??= s;
  });
  return made;
}

/** The renderer's dispatcher. */
export const actions = (): Dispatcher => setup().dispatcher;

/** The undo history of the page's edits, one per session. */
export const history = (): History => setup().history;

/** Dispatches one action: parameters checked, availability checked, the engine call made and logged. */
export async function dispatch<Id extends ActionId>(id: Id, params: ActionParams<Id>, options?: StudioDispatchOptions): Promise<ActionReply> {
  return record(await actions().dispatch(id, params, options), options);
}

/** Dispatches an action named at run time with parameters of unknown shape (the palette); the dispatcher checks them. */
export async function dispatchNamed(action: string, params: Readonly<Record<string, unknown>>): Promise<ActionReply> {
  return record(await actions().dispatchCall({ action, params }), {});
}

function record(r: ActionReply, options: StudioDispatchOptions | undefined): ActionReply {
  if (options?.undo !== false) history().record(r, options?.undo ?? {});
  return r;
}

/** Whether an action is available now, and why not. */
export function availability<Id extends ActionId>(id: Id, params: Partial<ActionParams<Id>> = {}, context: ActionContext = {}): Availability {
  return actions().availability(id, params, context);
}

/** availability of an action found at run time (the palette), with parameters of unknown shape. */
export function availabilityOf(a: RegisteredAction, params: Readonly<Record<string, unknown>> = {}, context: ActionContext = {}): Availability {
  setup();
  return registryAvailability(a, { service: state, ...context }, params);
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
