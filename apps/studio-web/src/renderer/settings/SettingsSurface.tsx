// The schema-driven case settings surface for one service session.
// Every key of settings.schema gets a control made from the schema at run time (schema.ts), laid out by learner-first
// disclosure (disclosure.ts). Every read and change is an action of the registry dispatched through../actions;
// what a change did, or why it was refused, is the engine's reply, shown as the engine wrote it.
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode, type RefObject } from 'react';
import { ListBox, ListBoxItem } from 'react-aria-components';
import type { JsonObject, JsonValue } from '../../shared/actions/params.js';
import { availability, dispatch } from '../actions/index.js';
import { equivalents, SETTINGS_CONFLICT, type ActionContext, type Availability } from '../../shared/actions/registry.js';
import { arr, numOrNull, obj, str, strOrNull } from '../../shared/json.js';
import { asJson, asJsonOrUndefined } from '../actions/json.js';
import { findAction } from '../../shared/actions/all.js';
import { Button, EmptyMark, Icon, Quiet, StatePictogram, Switch, TextField } from '../ui/index.js';
import { Settings, useSettings, type SettingConflict, type SettingsContext } from './context.js';
import { filledCollections, keyCount, search, sectionOf, sections, setCount, setKeys, type Section } from './disclosure.js';
import { CollectionBody, GroupBody } from './Groups.js';
import { KeyRow } from './KeyRow.js';
import { entryNames, entrySeed, formatValue, valueAt, type CaseModel, type SettingNode } from './schema.js';
import { recoveryOf, useErrorCatalogue, type CatalogueEntry } from '../help/engine.js';
import { EngineRecovery } from '../help/Recovery.js';

interface SettingsSurfaceProps {
  readonly model: CaseModel;
  readonly session: string;
  /** host:port of the service, for the CLI equivalent of a change. */
  readonly address: string | null;
  /** Raised by the page when the service reports a settings change of this session (another writer included). */
  readonly settingsEpoch: number;
  /** Raised by the page when the session's run state may have changed. */
  readonly stateEpoch: number;
  /**
   * Sections put at the head of the right column, inside the surface's context:
   * the surface stays the same for every page that wraps it.
   */
  readonly aside?: ReactNode;
}

const SET_ID = 'set';
const sectionKey = (id: string) => `s:${id}`;
const plural = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;
/** Search results drawn at once; the count says how many more a longer query would narrow to. */
const MAX_HITS = 200;

interface CheckResult {
  readonly ok: boolean;
  readonly diagnostics: readonly { path: string; message: string; line: number | null }[];
}

type Check = CheckResult | 'running' | { readonly failed: string } | null;

interface LastChange {
  readonly action: 'settings.set' | 'settings.remove';
  readonly params: JsonObject;
  readonly stored?: JsonValue | undefined;
}

interface EngineError {
  readonly code: unknown;
  readonly message: string;
  readonly data?: unknown;
}

/**
 * The engine's words for a refused call: the diagnostics of 1003 for this path (or all of them), else its message; then
 * the error catalogue's recovery line for its code, when the engine has one. The message names
 * the problem, the catalogue the way out; neither is the Studio's.
 */
function engineMessage(error: EngineError, path: string, catalogue: readonly CatalogueEntry[] | null): string {
  const diags = arr(obj(error.data)['diagnostics']).map(obj);
  const mine = diags.filter((d) => d['path'] === path);
  const pick = (mine.length ? mine : diags).map((d) => str(d['message'])).filter((m) => m !== '');
  const problem = pick.length ? pick.join('; ') : error.message;
  const recovery = recoveryOf(catalogue, error.code);
  return recovery ? `${problem} ${recovery}` : problem;
}

/** A shell word in single quotes. */
const sq = (s: string) => (/^[A-Za-z0-9_./:@=-]+$/.test(s) ? s : `'${s.replaceAll("'", `'\\''`)}'`);

function withValue(tree: unknown, path: string, value: JsonValue | undefined): unknown {
  const parts = path.split('.');
  const step = (node: unknown, i: number): unknown => {
    const o = obj(node);
    const k = parts[i] ?? '';
    if (i >= parts.length - 1) return { ...o, [k]: value };
    return { ...o, [k]: step(o[k], i + 1) };
  };
  return step(tree, 0);
}

/** A copy of `m` with `k` set to `v`, or without `k` when `v` is null. */
function updated<V>(m: ReadonlyMap<string, V>, k: string, v: V | null): Map<string, V> {
  const n = new Map(m);
  if (v === null) n.delete(k);
  else n.set(k, v);
  return n;
}

/** A copy of `s` with `k` in it or not. */
function flagged(s: ReadonlySet<string>, k: string, on: boolean): Set<string> {
  const n = new Set(s);
  if (on) n.add(k);
  else n.delete(k);
  return n;
}

/** The session's settings tree and run state, read again on every change the service reports. */
function useSettingsTree(session: string, settingsEpoch: number, stateEpoch: number) {
  const [tree, setTree] = useState<unknown>(null);
  const [loadError, setLoadError] = useState<{ message: string; code: unknown } | null>(null);
  const [runState, setRunState] = useState<string | undefined>(undefined);
  /** Accepted changes so far (here or by another writer); a check result older than the latest one says so. */
  const [changes, setChanges] = useState(0);

  const refresh = useCallback(async () => {
    const [t, s] = await Promise.all([dispatch('settings.get', { session }), dispatch('run.status', { session })]);
    if (t.ok) {
      setTree(obj(t.result)['value'] ?? null);
      setLoadError(null);
    } else {
      setLoadError({ message: t.error.message, code: t.error.code });
    }
    if (s.ok) setRunState(strOrNull(obj(s.result)['state']) ?? undefined);
  }, [session]);

  useEffect(() => {
    setTree(null);
    void refresh();
  }, [refresh]);
  // a change reported by the service (this surface's own, or another writer's: Claude Code, the CLI)
  useEffect(() => {
    if (settingsEpoch > 0 || stateEpoch > 0) void refresh();
  }, [settingsEpoch, stateEpoch, refresh]);
  useEffect(() => {
    if (settingsEpoch > 0) setChanges((n) => n + 1);
  }, [settingsEpoch]);
  return { tree, setTree, loadError, runState, refresh, changes };
}

/** What the surface shows of its edits: errors, changes in flight, conflicts, open disclosures, the last change. */
function useEditState(session: string) {
  const [open, setOpen] = useState<ReadonlySet<string>>(new Set());
  const [showAll, setShowAll] = useState(false);
  const [errors, setErrors] = useState<ReadonlyMap<string, string>>(new Map());
  const [pending, setPending] = useState<ReadonlySet<string>>(new Set());
  const [prefill, setPrefill] = useState<ReadonlyMap<string, string>>(new Map());
  const [conflicts, setConflicts] = useState<ReadonlyMap<string, SettingConflict>>(new Map());
  const [last, setLast] = useState<LastChange | null>(null);
  const [announce, setAnnounce] = useState('');
  useEffect(() => {
    setErrors(new Map());
    setConflicts(new Map());
    setLast(null);
  }, [session]);
  return {
    open,
    setOpen,
    showAll,
    setShowAll,
    errors,
    pending,
    prefill,
    setPrefill,
    conflicts,
    last,
    setLast,
    announce,
    setAnnounce,
    mark: (path: string, on: boolean) => setPending((p) => flagged(p, path, on)),
    putError: (path: string, message: string | null) => setErrors((m) => updated(m, path, message)),
    putConflict: (path: string, c: SettingConflict | null) => setConflicts((m) => updated(m, path, c)),
  };
}

type EditState = ReturnType<typeof useEditState>;

/** What the edit operations need of the surface. */
interface Surface {
  readonly model: CaseModel;
  readonly session: string;
  readonly tree: unknown;
  readonly ctxSession: ActionContext;
  readonly catalogue: readonly CatalogueEntry[] | null;
  readonly edit: EditState;
  /** The value of the tree as this page read it (none when the tree does not hold the path). */
  readonly readBase: (path: string) => JsonValue | undefined;
  readonly refresh: () => Promise<void>;
  readonly setTree: (f: (t: unknown) => unknown) => void;
}

/** 1007: another writer changed the value since this page read it; nothing was changed. */
function conflicted(s: Surface, error: EngineError, path: string, mine: JsonValue, remove: boolean): boolean {
  if (error.code !== SETTINGS_CONFLICT) return false;
  const now = asJson(obj(error.data)['current_value'] ?? null);
  s.edit.putConflict(path, { now, mine, remove });
  s.edit.putError(path, null);
  s.edit.setAnnounce(`${path} was not changed: another writer set it to ${formatValue(now) || 'empty'} since it was read.`);
  void s.refresh();
  return true;
}

/** A refused call: the engine's words at `key`, and said to readers. */
function refused(s: Surface, key: string, error: EngineError, path: string, what: string): false {
  const msg = engineMessage(error, path, s.catalogue);
  s.edit.putError(key, msg);
  s.edit.setAnnounce(`${what} ${msg}`);
  return false;
}

const baseOf = (b: JsonValue | undefined) => (b !== undefined ? { base_value: b } : {});

async function changeValue(s: Surface, path: string, value: JsonValue, base?: JsonValue): Promise<boolean> {
  const { edit } = s;
  edit.mark(path, true);
  const r = await dispatch('settings.set', { session: s.session, path, value, ...baseOf(base === undefined ? s.readBase(path) : base) }, { context: s.ctxSession });
  edit.mark(path, false);
  if (!r.ok && conflicted(s, r.error, path, value, false)) return false;
  edit.putConflict(path, null);
  if (!r.ok) return refused(s, path, r.error, path, `${path}: change failed.`);
  const stored = asJsonOrUndefined(obj(r.result)['value']);
  edit.putError(path, null);
  s.setTree((t) => withValue(t, path, stored));
  edit.setLast({ action: 'settings.set', params: r.entry.params, stored });
  edit.setAnnounce(`${path} is now ${formatValue(stored) || 'empty'}.`);
  void s.refresh();
  return true;
}

async function addEntry(s: Surface, collectionPath: string, typed: string): Promise<boolean> {
  const { edit, session } = s;
  const key = `add:${collectionPath}`;
  const name = typed.trim();
  if (name === '') {
    edit.putError(key, 'Type the name of the new entry first.');
    return false;
  }
  const node = nodeAt(s.model, collectionPath);
  const made = `${collectionPath}.${name}`;
  const seed = node?.kind === 'collection' ? entrySeed(node.entry, made) : null;
  if (!seed) {
    edit.putError(key, `The schema of ${collectionPath} has no key with a default to start an entry with; set one of its keys by path.`);
    return false;
  }
  edit.mark(key, true);
  // The entry is made by its first key, which had no value before; undo removes the entry it made
  const fresh = !entryNames(s.tree, collectionPath).includes(name);
  const undo = fresh ? { inverse: [{ action: 'settings.remove', params: { session, path: made } }], title: `add ${made}` } : {};
  const r = await dispatch('settings.set', { session, path: seed.path, value: seed.value }, { context: s.ctxSession, undo });
  edit.mark(key, false);
  if (!r.ok) return refused(s, key, r.error, seed.path, `Adding ${typed} failed.`);
  edit.putError(key, null);
  edit.setOpen((o) => new Set([...o, `entry:${made}`, `group:${collectionPath}`]));
  edit.setPrefill((m) => updated(m, collectionPath, null));
  edit.setLast({ action: 'settings.set', params: r.entry.params, stored: asJsonOrUndefined(obj(r.result)['value']) });
  edit.setAnnounce(`${made} added.`);
  await s.refresh();
  return true;
}

async function removeEntry(s: Surface, path: string, base?: JsonValue): Promise<boolean> {
  const { edit } = s;
  edit.mark(path, true);
  const r = await dispatch('settings.remove', { session: s.session, path, ...baseOf(base === undefined ? s.readBase(path) : base) }, { context: s.ctxSession });
  edit.mark(path, false);
  if (!r.ok && conflicted(s, r.error, path, null, true)) return false;
  edit.putConflict(path, null);
  if (!r.ok) return refused(s, path, r.error, path, `Removing ${path} failed.`);
  edit.putError(path, null);
  edit.setLast({ action: 'settings.remove', params: r.entry.params });
  edit.setAnnounce(`${path} removed.`);
  await s.refresh();
  return true;
}

async function currentValue(session: string, path: string): Promise<{ readonly ok: true; readonly value: JsonValue } | { readonly ok: false }> {
  const r = await dispatch('settings.get', { session, path });
  if (r.ok) return { ok: true, value: asJson(obj(r.result)['value'] ?? null) };
  // the engine answers -32602 for a path the case does not hold
  return r.error.code === -32602 ? { ok: true, value: null } : { ok: false };
}

/** What goTo opens: every disclosure on the way (the prefixes of the path as groups, entries and "more keys"), and a name to offer when the case lacks the entry. */
function goToPlan(model: CaseModel, tree: unknown, path: string): { readonly ids: readonly string[]; readonly prefill: readonly [string, string] | null } {
  const parts = path.split('.');
  const ids = parts.flatMap((_, i) => {
    const p = parts.slice(0, i + 1).join('.');
    return [`group:${p}`, `entry:${p}`, `more:${parts.slice(0, i).join('.')}`];
  });
  const parent = parts.slice(0, -1).join('.');
  const name = parts.at(-1) ?? '';
  const lacks = nodeAt(model, parent)?.kind === 'collection' && !entryNames(tree, parent).includes(name);
  return { ids, prefill: lacks ? [parent, name] : null };
}

/** The engine's check of the case (settings.validate). */
function useCheck(session: string, catalogue: readonly CatalogueEntry[] | null, changes: number, say: (s: string) => void) {
  const [check, setCheck] = useState<Check>(null);
  const [checkedAt, setCheckedAt] = useState(0);
  useEffect(() => setCheck(null), [session]);
  const run = async () => {
    setCheck('running');
    setCheckedAt(changes);
    const r = await dispatch('settings.validate', { session });
    if (!r.ok) {
      setCheck({ failed: engineMessage(r.error, '', catalogue) });
      return;
    }
    const res = obj(r.result);
    const diagnostics = arr(res['diagnostics'])
      .map(obj)
      .map((d) => ({ path: str(d['path']), message: str(d['message']), line: numOrNull(d['line']) }));
    const ok = res['ok'] === true;
    setCheck({ ok, diagnostics });
    say(ok ? 'The engine found no problems.' : `The engine found ${plural(diagnostics.length, 'problem', 'problems')}.`);
  };
  return { check, stale: check !== null && check !== 'running' && changes > checkedAt, run };
}

/** After goTo: scroll to the key (or the nearest thing on its way) and put focus on its control. */
function useFocusTarget(mainRef: RefObject<HTMLDivElement | null>, focusTarget: { path: string; n: number } | null): void {
  useEffect(() => {
    if (!focusTarget) return;
    const id = requestAnimationFrame(() => {
      const root = mainRef.current;
      const el = root ? nearestOnTheWay(root, focusTarget.path) : null;
      if (!el) return;
      el.scrollIntoView({ block: 'center' });
      const f = el.matches('button') ? el : el.querySelector<HTMLElement>('input, button, [tabindex="0"]');
      f?.focus();
    });
    return () => cancelAnimationFrame(id);
  }, [focusTarget]);
}

function nearestOnTheWay(root: HTMLElement, path: string): HTMLElement | null {
  const parts = path.split('.');
  for (let i = parts.length; i > 0; i--) {
    const p = parts.slice(0, i).join('.');
    const el =
      root.querySelector<HTMLElement>(`[data-path="${CSS.escape(p)}"]`) ??
      (i < parts.length ? root.querySelector<HTMLElement>(`[data-path="${CSS.escape(`add:${p}`)}"]`) : null);
    if (el) return el;
  }
  return null;
}

/** The surface's context for its parts: the edit state, and the operations through the action layer. */
function settingsContext(s: Surface, setAvail: Availability, goTo: (path: string) => void): SettingsContext {
  const { edit, model, tree, session } = s;
  return {
    session,
    ui: model.ui,
    tree,
    editable: setAvail.available,
    readOnlyReason: setAvail.available ? null : setAvail.reason,
    errors: edit.errors,
    pending: edit.pending,
    prefill: edit.prefill,
    isOpen: (id) => edit.showAll || edit.open.has(id),
    toggle: (id) => {
      if (edit.showAll) {
        // "Show every key" is on: closing one disclosure turns it off and keeps every other one open
        edit.setShowAll(false);
        edit.setOpen(new Set(allDisclosures(model, tree).filter((d) => d !== id)));
      } else {
        edit.setOpen((o) => flagged(o, id, !o.has(id)));
      }
    },
    change: (path, value, base) => changeValue(s, path, value, base),
    conflicts: edit.conflicts,
    keepTheirs: (path) => edit.putConflict(path, null),
    clearError: (path) => edit.putError(path, null),
    addEntry: (collectionPath, name) => addEntry(s, collectionPath, name),
    removeEntry: (path, base) => removeEntry(s, path, base),
    current: (path) => currentValue(session, path),
    goTo,
  };
}

export function SettingsSurface({ model, session, address, settingsEpoch, stateEpoch, aside }: SettingsSurfaceProps) {
  const list = useMemo(() => sections(model), [model]);
  const { tree, setTree, loadError, runState, refresh, changes } = useSettingsTree(session, settingsEpoch, stateEpoch);
  const edit = useEditState(session);
  const [selected, setSelected] = useState<string>(SET_ID);
  const [query, setQuery] = useState('');
  const [focusTarget, setFocusTarget] = useState<{ path: string; n: number } | null>(null);
  const mainRef = useRef<HTMLDivElement>(null);
  const catalogue = useErrorCatalogue();
  const check = useCheck(session, catalogue, changes, edit.setAnnounce);
  useFocusTarget(mainRef, focusTarget);

  const ctxSession = useMemo(() => ({ session: { id: session, ...(runState !== undefined ? { state: runState } : {}) } }), [session, runState]);
  const treeRef = useRef<unknown>(null);
  treeRef.current = tree;
  const surface: Surface = { model, session, tree, ctxSession, catalogue, edit, readBase: (p) => valueAt(treeRef.current, p), refresh, setTree };

  const setAvail = availability('settings.set', { session }, ctxSession);
  const ctx = settingsContext(surface, setAvail, (path) => {
    setQuery('');
    setSelected(sectionKey(sectionOf(path, list)));
    const plan = goToPlan(model, tree, path);
    edit.setOpen((o) => new Set([...o, ...plan.ids]));
    const prefill = plan.prefill;
    if (prefill) edit.setPrefill((m) => updated(m, ...prefill));
    setFocusTarget((f) => ({ path, n: (f?.n ?? 0) + 1 }));
  });

  const current = list.find((s) => sectionKey(s.id) === selected) ?? null;
  const setList = useMemo(() => (tree === null ? [] : setKeys(model, tree)), [model, tree]);

  return (
    <Settings.Provider value={ctx}>
      <div className="st-body">
        <IndexNav
          list={list}
          tree={tree}
          setCount={setList.length}
          selected={selected}
          onSelect={(k) => {
            setSelected(k);
            setQuery('');
          }}
          query={query}
          setQuery={setQuery}
          showAll={edit.showAll}
          setShowAll={edit.setShowAll}
        />
        <main className="st-col" ref={mainRef} aria-labelledby="st-view-title">
          {!setAvail.available && (
            <div className="st-banner" role="status" data-words="exception">
              {setAvail.reason} Values are shown read-only.
            </div>
          )}
          <MainView model={model} session={session} tree={tree} loadError={loadError} refresh={refresh} query={query} current={current} setList={setList} />
        </main>
        <aside className="st-col st-check" aria-label="Check and changes">
          {aside}
          <SessionFacts session={session} runState={runState} setCount={setList.length} leaves={model.leaves.length} address={address} />
          <CheckSection check={check} onGo={ctx.goTo} />
          <LastSection last={edit.last} address={address} />
        </aside>
      </div>
      <div className="sr-only" aria-live="polite">
        {edit.announce}
      </div>
    </Settings.Provider>
  );
}

function IndexNav(p: {
  list: readonly Section[];
  tree: unknown;
  setCount: number;
  selected: string;
  onSelect: (key: string) => void;
  query: string;
  setQuery: (q: string) => void;
  showAll: boolean;
  setShowAll: (on: boolean) => void;
}) {
  const { list, tree, query, setQuery } = p;
  const items = useMemo(
    () => [
      { id: SET_ID, title: 'Set in this case', count: p.setCount },
      ...list.map((s) => ({ id: sectionKey(s.id), title: s.title, count: tree === null ? 0 : setCount(s.node, tree, s.id) })),
    ],
    [list, p.setCount, tree],
  );
  return (
    <nav className="st-col" aria-label="Case sections">
      <div className="st-find">
        <TextField
          aria-label="Find a setting"
          placeholder="Find a setting"
          value={query}
          onChange={setQuery}
          onKeyDown={(e) => {
            if (e.key === 'Escape' && query !== '') {
              e.preventDefault();
              setQuery('');
            }
          }}
        />
        <Switch isSelected={p.showAll} onChange={p.setShowAll}>
          Show every key
        </Switch>
      </div>
      <ListBox
        aria-label="Sections of the case"
        className="st-index"
        selectionMode="single"
        selectionBehavior="replace"
        disallowEmptySelection
        selectedKeys={[p.selected]}
        onSelectionChange={(keys) => {
          if (keys === 'all') return;
          const k = [...keys][0];
          if (k !== undefined) p.onSelect(String(k));
        }}
        items={items}
      >
        {(item) => (
          <ListBoxItem id={item.id} textValue={item.title} className={item.id === SET_ID ? 'st-index-item st-index-item--first' : 'st-index-item'}>
            <span className="st-index-name" data-words={item.id === SET_ID ? undefined : 'data'}>
              {item.title}
            </span>
            <span className="st-index-count">
              {item.count > 0 ? (
                <>
                  <span data-words="data">{item.count}</span> set
                </>
              ) : (
                ''
              )}
            </span>
          </ListBoxItem>
        )}
      </ListBox>
    </nav>
  );
}

function MainView(p: {
  model: CaseModel;
  session: string;
  tree: unknown;
  loadError: { message: string; code: unknown } | null;
  refresh: () => Promise<void>;
  query: string;
  current: Section | null;
  setList: ReturnType<typeof setKeys>;
}) {
  const { model, tree, query } = p;
  const hits = useMemo(() => (tree === null ? [] : search(model, tree, query)), [model, tree, query]);
  if (p.loadError) {
    return (
      <div className="st-empty" data-words="exception">
        <h2 id="st-view-title">The settings could not be read</h2>
        <p>The engine answered: {p.loadError.message}</p>
        {/* The catalogue's way out of its code (a session another writer closed, 1001) */}
        <EngineRecovery code={p.loadError.code} />
        <Button onPress={() => void p.refresh()}>Read again</Button>
      </div>
    );
  }
  if (tree === null) {
    return (
      <div className="st-empty">
        <h2 id="st-view-title">Reading the settings of {p.session}</h2>
      </div>
    );
  }
  if (query.trim() !== '') return <SearchView hits={hits} query={query} />;
  return p.current === null ? <SetView model={model} tree={tree} rows={p.setList} /> : <SectionView section={p.current} />;
}

/** The session's normal facts are said to readers (the session is named in the header band). */
function SessionFacts(p: { session: string; runState: string | undefined; setCount: number; leaves: number; address: string | null }) {
  return (
    <section aria-labelledby="st-session-title" className="sr-only">
      <h2 id="st-session-title">
        Session <span data-words="data">{p.session}</span>
      </h2>
      <dl className="st-facts">
        <dt>Run state</dt>
        <dd data-words="data">{p.runState ?? 'unknown'}</dd>
        <dt>Keys set</dt>
        <dd>
          <span data-words="data">{p.setCount}</span> of <span data-words="data">{p.leaves}</span> in the schema
        </dd>
        <dt>Service</dt>
        <dd data-words="data">{p.address ?? 'unknown address'}</dd>
      </dl>
    </section>
  );
}

function CheckSection({ check, onGo }: { check: ReturnType<typeof useCheck>; onGo: (path: string) => void }) {
  return (
    <section aria-labelledby="st-check-title">
      <h2 id="st-check-title" className="sr-only">
        Check the case
      </h2>
      <Quiet id="st-check-what">The engine checks the settings against its rules and builds the mesh (settings.validate).</Quiet>
      <Button variant="primary" onPress={() => void check.run()} isDisabled={check.check === 'running'} aria-describedby="st-check-what">
        {check.check === 'running' ? 'Checking' : 'Check the case'}
      </Button>
      <CheckView check={check.check} onGo={onGo} />
      {check.stale && <p className="st-small" data-words="exception">The settings changed after this check; check again for the engine's view of them now.</p>}
    </section>
  );
}

/** Before the first change this section says nothing on the screen. */
function LastSection({ last, address }: { last: LastChange | null; address: string | null }) {
  return (
    <section aria-labelledby="st-last-title">
      <h2 id="st-last-title" className={last ? undefined : 'sr-only'}>
        Last change
      </h2>
      {last ? (
        <LastView last={last} address={address} />
      ) : (
        <Quiet>Changes made here are sent to the engine one key at a time; the command that repeats the last one appears here.</Quiet>
      )}
    </section>
  );
}

function SectionView({ section }: { section: Section }) {
  const { tree } = useSettings();
  const node = section.node;
  const n = setCount(node, tree, section.id);
  return (
    <>
      <header className="st-head">
        <h2 id="st-view-title" data-words="data">
          {section.title}
        </h2>
        <p className="st-head-counts sr-only">
          {node.kind === 'collection'
            ? `Named entries: ${plural(entryNames(tree, section.id).length, 'entry', 'entries')}, ${plural(keyCount(node.entry), 'key', 'keys')} each`
            : plural(keyCount(node), 'key', 'keys')}
          {n > 0 ? `, ${n} set` : ''}
        </p>
        {node.description && <Quiet>{node.description}</Quiet>}
      </header>
      {node.kind === 'collection' ? <CollectionBody collection={node} path={section.id} /> : <GroupBody group={node} path={section.id} />}
    </>
  );
}

function SearchView({ hits, query }: { hits: ReturnType<typeof search>; query: string }) {
  const c = useSettings();
  return (
    <>
      <header className="st-head">
        <h2 id="st-view-title">
          {plural(hits.length, 'key matches', 'keys match')} “{query.trim()}”
        </h2>
        <p>
          {hits.length > MAX_HITS ? `The first ${MAX_HITS} are shown; add a word to narrow the search. ` : ''}
          Search reads every key of the schema, at every step of disclosure.
        </p>
      </header>
      {hits.slice(0, MAX_HITS).map((h) =>
        h.path !== null ? (
          <KeyRow key={h.path} leaf={h.leaf} path={h.path} label={h.path} />
        ) : (
          <div className="st-pending-key" key={h.leaf.pattern} data-pattern={h.leaf.pattern} data-words="data">
            <strong>{h.leaf.pattern}</strong>
            <span>{h.collection} has no entry yet.</span>
            <Button onPress={() => c.goTo(h.collection ?? '')}>Go to {h.collection}</Button>
          </div>
        ),
      )}
    </>
  );
}

function SetView({ model, tree, rows }: { model: CaseModel; tree: unknown; rows: ReturnType<typeof setKeys> }) {
  const c = useSettings();
  const filled = filledCollections(model, tree);
  return (
    <>
      <header className="st-head">
        <h2 id="st-view-title">Set in this case</h2>
        <Quiet>The keys whose value differs from the schema's default, and the lists that hold values. Every other key has the engine's default.</Quiet>
      </header>
      {filled.map((f) => (
        <div className="st-filled" key={f.path} data-words="data">
          <strong>{f.path}</strong>
          <span>{f.entries.join(', ')}</span>
          <Button onPress={() => c.goTo(`${f.path}.${f.entries[0]}`)}>Go to {f.path}</Button>
        </div>
      ))}
      {rows.length === 0 && filled.length === 0 ? (
        <EmptyMark
          className="st-empty"
          text="Every key has its default. A key you change appears here, wherever it sits in the schema; pick a section on the left, or find a key by name."
        />
      ) : (
        rows.map((r) => <KeyRow key={r.path} leaf={r.leaf} path={r.path} label={r.path} />)
      )}
    </>
  );
}

function CheckView({ check, onGo }: { check: Check; onGo: (p: string) => void }) {
  if (check === null || check === 'running') return null;
  if ('failed' in check) {
    return (
      <p className="st-verdict st-verdict--failed" role="status" data-words="exception">
        <StatePictogram state="failed" />
        The check failed to run. {check.failed}
      </p>
    );
  }
  if (check.ok) {
    return (
      <p className="st-verdict" role="status">
        <Icon name="check" />
        The engine found no problems.
      </p>
    );
  }
  return (
    <>
      <p className="st-verdict st-verdict--failed" role="status" data-words="exception">
        <StatePictogram state="failed" />
        Check failed: {plural(check.diagnostics.length, 'problem', 'problems')}
      </p>
      <ul className="st-diags" aria-label="Problems found by the engine" data-words="exception">
        {check.diagnostics.map((d, i) => (
          <li key={`${d.path}:${i}`}>
            <span>{d.message}</span>
            {d.path !== '' && (
              <Button variant="chip" onPress={() => onGo(d.path)} aria-label={`Go to ${d.path}`}>
                {d.path}
                {d.line !== null ? `, line ${d.line}` : ''}
              </Button>
            )}
          </li>
        ))}
      </ul>
    </>
  );
}

function LastView({ last, address }: { last: LastChange; address: string | null }) {
  const action = findAction(last.action, 'service');
  if (!action) return null;
  const eq = equivalents(action, last.params, address ?? undefined);
  const path = str(last.params['path']);
  return (
    <>
      <p>
        {last.action === 'settings.remove' ? `Removed ${path}.` : `${path} is now ${formatValue(last.stored) || 'empty'} (the value the engine stored).`}
      </p>
      <p className="st-small">The same change from the command line:</p>
      <pre className="st-cli" data-words="data">
        {eq.cli.map(sq).join(' ')}
      </pre>
      {eq.mcp ? (
        <p className="st-small">From Claude Code: the MCP tool {eq.mcp.tool}.</p>
      ) : (
        <p className="st-small">{eq.mcpNote}</p>
      )}
    </>
  );
}

// ---- helpers

/** The schema node at a concrete path (entries matched by `*`), or null. */
function nodeAt(model: CaseModel, path: string): SettingNode | null {
  if (path === '') return model.root;
  let n: SettingNode = model.root;
  for (const part of path.split('.')) {
    if (n.kind === 'group') {
      const next: SettingNode | undefined = n.children.find((c) => c.name === part);
      if (!next) return null;
      n = next;
    } else if (n.kind === 'collection') {
      n = n.entry;
    } else {
      return null;
    }
  }
  return n;
}

/** Every disclosure id of the tree as it is (for turning "Show every key" off without closing anything). */
function allDisclosures(model: CaseModel, tree: unknown): string[] {
  const ids: string[] = [];
  const walk = (n: SettingNode, path: string) => {
    if (n.kind === 'group') {
      ids.push(`group:${path}`, `more:${path}`);
      for (const c of n.children) walk(c, path === '' ? c.name : `${path}.${c.name}`);
    } else if (n.kind === 'collection') {
      ids.push(`group:${path}`);
      for (const e of entryNames(tree, path)) {
        ids.push(`entry:${path}.${e}`);
        walk(n.entry, `${path}.${e}`);
      }
    }
  };
  walk(model.root, '');
  return ids;
}

