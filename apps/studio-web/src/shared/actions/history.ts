// Undo and redo of the Studio's edits, built on the action log and the registry's undo hooks
// Every change action that succeeds from the UI and has an undo hook becomes a step of its session's
// history: settings.set, settings.remove, session.create (a session made from the page) and mesh.refine {apply: true}. Undo dispatches the step's
// inverse through the dispatcher (origin `undo`), redo dispatches the step's own call again (origin `redo`), so both are
// logged, replayable and the engine's.
//
// Three rules keep undo safe:
// - Scope: one history per session (the session the edit changed, or the session session.create made). A session that
//   closes takes its history with it; a restarted service clears every history (its sessions are gone).
// - Conflict: before undoing (or redoing) a step the settings it left are read again; a value another writer (Claude
//   Code, the CLI, a second window) changed since is a conflict, shown with the values on both sides and a choice,
// never overwritten silently. The write itself carries the value the step expects as its compare-and-set base
// So a value another writer set between the read
//   and the write is refused by the engine (1007) and shown as the same conflict; a forced undo sends no base.
// - Loss: undoing session.create closes the session, which cannot be undone in turn, so it is confirmed in words that
//   name what is lost (loss.ts); so is an undo or redo of a settings change on a session that holds results, which the
//   change discards.
//
// A step need not be a service action. A surface records an outside step (`recordStep`) with its own
// undo and redo through the engine: moving a run, its results or a case file to the project trash is undone by
// restore_trash, through the main process, never by the Studio touching a file.
//
// Shared by the renderer, the main process and the tests: no Node or DOM types.
import { jsonOrNull, type JsonValue } from './params.js';
import type { ActionReply, Dispatcher, LogEntry } from './dispatcher.js';
import { SETTINGS_CONFLICT, type ActionCall } from './registry.js';
import { findAction } from './all.js';
import { lossOf, NO_INVERSE, statusFacts, type SessionFacts } from './loss.js';
import { arr, isObj, obj, str } from '../json.js';

/** What a surface may say about a step it records (dispatch's `undo` option in the renderer). */
export interface RecordOptions {
  /**
   * The actions that undo this one, instead of the registry's inverse. The settings surface gives one when it makes a
   * named entry from its first key (the registry's inverse of that settings.set is none: the key did not exist before):
   * removing the entry it made.
   */
  readonly inverse?: readonly ActionCall[];
  /** The step's title instead of the one made from the action (for example "add boundaries.inlet"). */
  readonly title?: string;
}

/** A setting a step expects to find before it is undone or redone: the value it left; null for none (absent). */
interface Expectation {
  readonly path: string;
  readonly value: JsonValue;
}

/** One setting of a conflict: what the step left, what the session holds now, and what undo or redo would set. */
export interface ConflictRow {
  readonly path: string;
  /** The value this step left (null: absent). */
  readonly expected: JsonValue;
  /** The value now, set by another writer (null: absent). */
  readonly now: JsonValue;
}

type Direction = 'undo' | 'redo';

/** What an outside step's undo or redo answered: done, or the engine's refusal in its words. */
type StepResult = { readonly ok: true } | { readonly ok: false; readonly message: string };

/** An outside step: its title and the two ways it goes, each through the engine. */
interface OutsideStep {
  /** "move runs/r-1 to the trash": the button reads "Undo: move runs/r-1 to the trash". */
  readonly title: string;
  undo(): Promise<StepResult>;
  redo(): Promise<StepResult>;
}

export type HistoryOutcome =
  | { readonly kind: 'nothing'; readonly direction: Direction }
  | { readonly kind: 'busy'; readonly direction: Direction }
  /** The step cannot be undone this way; `reason` says why (the registry's note). */
  | { readonly kind: 'unavailable'; readonly direction: Direction; readonly title: string; readonly reason: string }
  /** Something would be lost: ask, then call again with `confirmed: true`. */
  | { readonly kind: 'confirm'; readonly direction: Direction; readonly title: string; readonly scope: string; readonly loss: string }
  /** Another writer changed what the step left: show the rows, then `force: true` or `drop`. */
  | { readonly kind: 'conflict'; readonly direction: Direction; readonly title: string; readonly scope: string; readonly rows: readonly ConflictRow[] }
  /** A call was refused; `done` calls of the step had gone through first. The step stays where it was. */
  | { readonly kind: 'failed'; readonly direction: Direction; readonly title: string; readonly message: string; readonly done: number }
  | { readonly kind: 'done'; readonly direction: Direction; readonly title: string; readonly scope: string };

export interface HistoryOptions {
  /** Undo or redo even though another writer changed the settings the step touches (the user chose to). */
  readonly force?: boolean;
  /** The user confirmed the loss the last outcome named. */
  readonly confirmed?: boolean;
}

/** What a control shows for one direction of a scope. */
interface StepView {
  /** "set solver.alpha_u": the button reads "Undo: set solver.alpha_u". */
  readonly title: string;
  readonly available: boolean;
  /** Why it is unavailable. */
  readonly reason: string | null;
}

export interface HistoryView {
  readonly scope: string;
  readonly undo: StepView | null;
  readonly redo: StepView | null;
  readonly undoDepth: number;
  readonly redoDepth: number;
  /** Titles of the steps that can be undone, oldest first (for the words of a close). */
  readonly titles: readonly string[];
}

type HistoryEvent = { readonly kind: 'changed' } | { readonly kind: 'renamed'; readonly from: string; readonly to: string };

interface Step {
  readonly id: number;
  readonly action: string;
  title: string;
  /** The call that redo makes again. */
  forward: ActionCall;
  /** The calls that undo it, in order; null when it cannot be undone. */
  backward: ActionCall[] | null;
  /** `backward` came from the surface (RecordOptions.inverse): a redo keeps it. */
  readonly fixed: boolean;
  /** Why there is no inverse. */
  readonly note: string | null;
  /** What the step left (checked before undo). */
  after: Expectation[];
  /** What undoing it left (checked before redo). */
  before: Expectation[];
  /** An outside step's own undo and redo; the calls above are then unused. */
  readonly outside?: OutsideStep;
}

interface Stacks {
  undo: Step[];
  redo: Step[];
}

/** Steps kept per session (oldest dropped first). */
const MAX_STEPS = 200;


/**
 * A settings write of an undo or redo with its compare-and-set base: the value the step expects at its
 * path; none when the step expects nothing there, or when the user chose to replace the value now (`force`).
 */
export function withBase(c: ActionCall, expect: readonly Expectation[], force: boolean): ActionCall {
  if (c.action !== 'settings.set' && c.action !== 'settings.remove') return c;
  const { base_value: _old, ...params } = c.params;
  const x = force ? undefined : expect.find((e) => e.path === params['path']);
  return { action: c.action, params: x ? { ...params, base_value: x.value } : params };
}

/** JSON with sorted keys: equal values give equal text. */
export function canonical(v: unknown): string {
  if (v === undefined || v === null) return 'null';
  if (Array.isArray(v)) return `[${v.map(canonical).join(',')}]`;
  if (isObj(v)) {
    return `{${Object.keys(v)
      .sort()
      .map((k) => `${JSON.stringify(k)}:${canonical(v[k])}`)
      .join(',')}}`;
  }
  return JSON.stringify(v);
}

/** The step's title from its call ("set solver.alpha_u", "remove boundaries.lid", "new session s3"). */
function stepTitle(call: ActionCall, made?: string): string {
  const path = typeof call.params['path'] === 'string' ? call.params['path'] : '';
  switch (call.action) {
    case 'settings.set':
      return `set ${path}`;
    case 'settings.remove':
      return `remove ${path}`;
    case 'session.create':
      return `new session ${made ?? ''}${path ? ` from ${path}` : ''}`.trim();
    default:
      return findAction(call.action, 'service')?.title.toLowerCase() ?? call.action;
  }
}

/** The settings a successful call left, as the engine reported them. */
function left(call: ActionCall, result: unknown): Expectation[] {
  // An applied Refine x2 left each count of its reply's edits at `after`; its undo (a settings.set of each
  // count back to `before`) is checked against them and sends them as `base_value`, as a settings.set step's undo does
  if (call.action === 'mesh.refine') {
    if (call.params['apply'] !== true) return [];
    return arr(obj(result)['edits'])
      .filter(isObj)
      .flatMap((e) => (typeof e['path'] === 'string' ? [{ path: e['path'], value: jsonOrNull(e['after']) }] : []));
  }
  const path = typeof call.params['path'] === 'string' ? call.params['path'] : null;
  if (path === null) return [];
  if (call.action === 'settings.set') return [{ path, value: jsonOrNull(obj(result)['value']) }];
  if (call.action === 'settings.remove') return [{ path, value: null }];
  return [];
}

const sessionOfCall = (c: ActionCall): string | null => (typeof c.params['session'] === 'string' ? c.params['session'] : null);

type Done = Extract<ActionReply, { readonly ok: true }>;

/** Moves `step`, the top of `dir`'s stack, to the other stack. */
function shift(st: Stacks, step: Step, dir: Direction): void {
  (dir === 'undo' ? st.undo : st.redo).pop();
  (dir === 'undo' ? st.redo : st.undo).push(step);
}

/** The outcome of a call of a step that the engine refused, after `done` calls of the step went through. */
function refusal(dir: Direction, step: Step, scope: string, c: ActionCall, error: Extract<ActionReply, { readonly ok: false }>['error'], done: number): HistoryOutcome {
  if (error.code !== SETTINGS_CONFLICT || done > 0) return { kind: 'failed', direction: dir, title: step.title, message: error.message, done };
  const data = obj(error.data);
  const path = str(data['path'], str(c.params['path']));
  const x = (dir === 'undo' ? step.after : step.before).find((e) => e.path === path);
  return { kind: 'conflict', direction: dir, title: step.title, scope, rows: [{ path, expected: x?.value ?? null, now: jsonOrNull(data['current_value']) }] };
}

export class History {
  private readonly scopes = new Map<string, Stacks>();
  private readonly listeners = new Set<(e: HistoryEvent) => void>();
  private nextId = 1;
  private running = false;

  constructor(private readonly dispatcher: Pick<Dispatcher, 'dispatchCall'>) {}

  /**
   * Records a dispatched action: a step when it is an edit from the UI with an undo hook that succeeded. A closed
   * session's history goes with it. Anything else is ignored (reads, failures, replays, undo and redo themselves).
   */
  record(reply: ActionReply, options: RecordOptions = {}): void {
    const e = reply.entry;
    if (!reply.ok || e.effect !== 'change' || e.origin !== 'ui') return;
    if (e.action === 'session.close') {
      const s = sessionOfCall(e);
      if (s) this.forget(s);
      return;
    }
    const undo = findAction(e.action, 'service')?.undo;
    const scope = e.action === 'session.create' ? (e.session ?? null) : sessionOfCall(e);
    if (undo && scope) this.push(scope, this.step(e, reply.result, undo.note, options));
  }

  /** The step of a recorded edit. */
  private step(e: LogEntry, result: unknown, note: string | undefined, options: RecordOptions): Step {
    const call: ActionCall = { action: e.action, params: e.params };
    const backward = options.inverse ?? e.inverse;
    return {
      id: this.nextId++,
      action: e.action,
      title: options.title ?? stepTitle(call, e.session),
      forward: call,
      backward: backward ? [...backward] : null,
      fixed: options.inverse !== undefined,
      note: backward ? null : (note ?? 'The engine gives no way back for this change.'),
      after: left(call, result),
      before: [],
    };
  }

  /** Puts a new step on the undo stack of `scope`; the redo stack goes. */
  private push(scope: string, step: Step): void {
    const st = this.stacks(scope);
    st.undo.push(step);
    if (st.undo.length > MAX_STEPS) st.undo.shift();
    st.redo = [];
    this.emit({ kind: 'changed' });
  }

  /**
   * Records an outside step: one that is no service action, with its own undo and redo through the engine
   * (the project trash: restore_trash, then the move again). Its scope is the surface's (`project:<folder>`).
   */
  recordStep(scope: string, step: OutsideStep): void {
    this.push(scope, { id: this.nextId++, action: 'outside', title: step.title, forward: { action: 'outside', params: {} }, backward: [], fixed: true, note: null, after: [], before: [], outside: step });
  }

  /** What the controls of a scope show. */
  view(scope: string): HistoryView {
    const st = this.scopes.get(scope);
    const top = (s: Step | undefined, dir: Direction): StepView | null =>
      s ? { title: s.title, available: dir === 'redo' || s.backward !== null, reason: dir === 'undo' && s.backward === null ? s.note : null } : null;
    return {
      scope,
      undo: top(st?.undo.at(-1), 'undo'),
      redo: top(st?.redo.at(-1), 'redo'),
      undoDepth: st?.undo.length ?? 0,
      redoDepth: st?.redo.length ?? 0,
      titles: (st?.undo ?? []).map((s) => s.title),
    };
  }

  /** Calls `listener` after every change; returns the function that stops it. */
  subscribe(listener: (e: HistoryEvent) => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  undo(scope: string, options: HistoryOptions = {}): Promise<HistoryOutcome> {
    return this.move(scope, 'undo', options);
  }

  redo(scope: string, options: HistoryOptions = {}): Promise<HistoryOutcome> {
    return this.move(scope, 'redo', options);
  }

  /**
   * Drops the next step of a direction without running it: the user keeps what another writer set (a conflict's
   * "keep theirs"). The steps beyond it stay.
   */
  drop(scope: string, direction: Direction): void {
    const st = this.scopes.get(scope);
    const list = direction === 'undo' ? st?.undo : st?.redo;
    if (list?.length) {
      list.pop();
      this.emit({ kind: 'changed' });
    }
  }

  /** Forgets a scope (its session closed). */
  forget(scope: string): void {
    if (this.scopes.delete(scope)) this.emit({ kind: 'changed' });
  }

  /** Forgets every scope (the service restarted: its sessions are gone). */
  clear(): void {
    if (this.scopes.size) {
      this.scopes.clear();
      this.emit({ kind: 'changed' });
    }
  }

  private stacks(scope: string): Stacks {
    let st = this.scopes.get(scope);
    if (!st) {
      st = { undo: [], redo: [] };
      this.scopes.set(scope, st);
    }
    return st;
  }

  private emit(e: HistoryEvent): void {
    for (const l of this.listeners) {
      try {
        l(e);
      } catch {
        // a listener's failure is its own
      }
    }
  }

  private async move(scope: string, dir: Direction, options: HistoryOptions): Promise<HistoryOutcome> {
    if (this.running) return { kind: 'busy', direction: dir };
    const st = this.scopes.get(scope);
    const step = dir === 'undo' ? st?.undo.at(-1) : st?.redo.at(-1);
    if (!st || !step) return { kind: 'nothing', direction: dir };
    const calls = dir === 'undo' ? step.backward : [step.forward];
    if (!calls) return { kind: 'unavailable', direction: dir, title: step.title, reason: step.note ?? 'This step cannot be undone.' };
    this.running = true;
    try {
      if (step.outside) return await this.moveOutside(scope, st, step, step.outside, dir);
      return (await this.blocked(scope, dir, step, calls, options)) ?? (await this.run(scope, st, step, calls, dir, options.force === true));
    } finally {
      this.running = false;
    }
  }

  private async moveOutside(scope: string, st: Stacks, step: Step, outside: OutsideStep, dir: Direction): Promise<HistoryOutcome> {
    const r = dir === 'undo' ? await outside.undo() : await outside.redo();
    if (!r.ok) return { kind: 'failed', direction: dir, title: step.title, message: r.message, done: 0 };
    shift(st, step, dir);
    this.emit({ kind: 'changed' });
    return { kind: 'done', direction: dir, title: step.title, scope };
  }

  /** What stops the step before its calls: a conflict with another writer, or a loss to confirm. */
  private async blocked(scope: string, dir: Direction, step: Step, calls: readonly ActionCall[], options: HistoryOptions): Promise<HistoryOutcome | null> {
    // 1. what the step (or its undo) left must still be there
    if (!options.force) {
      const rows = await this.changedSince(scope, dir === 'undo' ? step.after : step.before);
      if (rows === 'gone') return { kind: 'failed', direction: dir, title: step.title, message: `Session ${scope} is no longer on the service.`, done: 0 };
      if (rows.length) return { kind: 'conflict', direction: dir, title: step.title, scope, rows };
    }
    // 2. what would be lost
    const loss = options.confirmed ? null : await this.lossOf(scope, step, calls);
    return loss ? { kind: 'confirm', direction: dir, title: step.title, scope, loss } : null;
  }

  /** 3. The calls, through the dispatcher, each settings write with the value it expects as its base. */
  private async run(scope: string, st: Stacks, step: Step, calls: readonly ActionCall[], dir: Direction, force: boolean): Promise<HistoryOutcome> {
    const expect = dir === 'undo' ? step.after : step.before;
    const done: { readonly call: ActionCall; readonly reply: Done }[] = [];
    for (const call of calls) {
      const reply = await this.dispatcher.dispatchCall(withBase(call, expect, force), { origin: dir });
      if (!reply.ok) return refusal(dir, step, scope, call, reply.error, done.length);
      done.push({ call, reply });
    }
    shift(st, step, dir);
    let target = scope;
    if (dir === 'undo') step.before = done.flatMap((d) => left(d.call, d.reply.result));
    else if (done[0]) target = this.redone(scope, step, done[0].reply);
    this.emit({ kind: 'changed' });
    if (target !== scope) this.emit({ kind: 'renamed', from: scope, to: target });
    return { kind: 'done', direction: dir, title: step.title, scope: target };
  }

  /** Updates a step that was redone by `r`; returns its scope, which follows a session made again under a new id. */
  private redone(scope: string, step: Step, r: Done): string {
    step.after = left(step.forward, r.result);
    if (!step.fixed) step.backward = r.entry.inverse ? [...r.entry.inverse] : step.backward;
    const made = r.entry.session;
    if (step.action !== 'session.create' || !made || made === scope) return scope;
    this.follow(scope, made);
    step.title = stepTitle(step.forward, made);
    step.backward = r.entry.inverse ? [...r.entry.inverse] : null;
    return made;
  }

  /** The settings of `expect` whose value now differs, or 'gone' when the session is not on the service. */
  private async changedSince(scope: string, expect: readonly Expectation[]): Promise<ConflictRow[] | 'gone'> {
    const rows: ConflictRow[] = [];
    for (const x of expect) {
      const r = await this.dispatcher.dispatchCall({ action: 'settings.get', params: { session: scope, path: x.path } }, { origin: 'undo' });
      if (!r.ok && r.error.code === 1001) return 'gone';
      // a path the engine does not find is absent (it answers -32602), like a value of null
      const now = r.ok ? jsonOrNull(obj(r.result)['value']) : null;
      if (canonical(now) !== canonical(x.value)) rows.push({ path: x.path, expected: x.value, now });
    }
    return rows;
  }

  /** What running `calls` (a step's undo or redo) on the session would lose, in words, or null. */
  private async lossOf(scope: string, step: Step, calls: readonly ActionCall[]): Promise<string | null> {
    const status = await this.dispatcher.dispatchCall({ action: 'run.status', params: { session: scope } }, { origin: 'undo' });
    const facts: SessionFacts = status.ok ? statusFacts(status.result) : {};
    for (const c of calls) {
      if (c.action === 'session.close') {
        // undoing session.create: the edits made here were undone before it (they wait on the redo side)
        const words = NO_INVERSE['session.close'](c.params, { ...facts, edits: [] });
        return step.action === 'session.create' ? `${words} Redo makes a new session the same way (${stepTitle(step.forward)}), then offers the undone changes again.` : words;
      }
      const words = lossOf(c.action, c.params, facts);
      if (words) return words;
    }
    return null;
  }

  /** Moves a scope to a new session id, its steps' session parameters with it. */
  private follow(from: string, to: string): void {
    const st = this.scopes.get(from);
    if (!st) return;
    this.scopes.delete(from);
    const map = (c: ActionCall): ActionCall => (c.params['session'] === from ? { action: c.action, params: { ...c.params, session: to } } : c);
    for (const s of [...st.undo, ...st.redo]) {
      s.forward = map(s.forward);
      if (s.backward) s.backward = s.backward.map(map);
    }
    const existing = this.scopes.get(to);
    this.scopes.set(to, existing ? { undo: [...existing.undo, ...st.undo], redo: st.redo } : st);
  }
}
