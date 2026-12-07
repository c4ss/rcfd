// The command palette: every action of the registries and every Studio command, found by
// its name or its id, with its shortcut and its CLI and Claude Code equivalents. Loaded on first use by ./PaletteHost.
//
// Steps, all inside one modal dialog (React Aria: the focus stays inside while it is open and goes back where it was
// when it closes; Escape closes it from any step):
//   list       the search field and the commands; an unavailable one is listed with its reason, never hidden
//   pick       a value a command needs, chosen from what the engine or the main process lists (a session, a case, a
//              run, a folder): never made up
//   form       the other parameters, as the registry describes them (left empty: the engine's default)
// confirm the words of an action that loses something, with the safe choice focused
//   result     the engine's answer or its refusal in words, and the same request from the CLI and Claude Code
//   detail     why a command cannot run now, and what to do
//   shortcuts  the one shortcut table (src/shared/commands/shortcuts.ts), by where the keys work
import { Fragment, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import {
  Autocomplete,
  Dialog,
  Header,
  Heading,
  Input,
  ListBox,
  ListBoxItem,
  ListBoxSection,
  Modal,
  ModalOverlay,
  Text,
  TextField as AriaTextField,
  type Key,
} from 'react-aria-components';
import type { ProjectState } from '../../shared/project.js';
import type { ServiceState } from '../../shared/service.js';
import type { Confirmation } from '../../shared/actions/runs.js';
import type { JsonValue } from '../../shared/actions/params.js';
import { isObj, obj } from '../../shared/json.js';
import {
  chordLabel,
  GROUP_ORDER,
  paletteModel,
  SCOPE_WORDS,
  SCOPES,
  searchPalette,
  SHORTCUTS,
  type PaletteEntry,
  type PaletteParam,
} from '../../shared/commands/index.js';
import { Button, Quiet, StatePictogram, TextField } from '../ui/index.js';
import { watchServiceState } from '../actions/index.js';
import { watchProjectState } from '../project/door.js';
import {
  choicesFor,
  confirmationFor,
  execute,
  followRun,
  isChoice,
  unavailableReason,
  valuesReason,
  type Choices,
  type Outcome,
  type PaletteEnv,
  type Values,
} from './run.js';
import type { PaletteRequest } from './PaletteHost.js';
import './palette.css';

type Done = Extract<Outcome, { kind: 'done' }>;

type Step =
  | { readonly kind: 'list' }
  | { readonly kind: 'shortcuts' }
  | { readonly kind: 'detail'; readonly entry: PaletteEntry; readonly reason: string }
  | { readonly kind: 'pick'; readonly entry: PaletteEntry; readonly param: PaletteParam; readonly values: Values; readonly choices: Choices | null }
  | { readonly kind: 'form'; readonly entry: PaletteEntry; readonly values: Values }
  | { readonly kind: 'confirm'; readonly entry: PaletteEntry; readonly values: Values; readonly confirmation: Confirmation }
  | { readonly kind: 'busy'; readonly entry: PaletteEntry }
  | { readonly kind: 'result'; readonly entry: PaletteEntry; readonly outcome: Done };

function useEnv(): PaletteEnv {
  const [project, setProject] = useState<ProjectState | null>(null);
  const [service, setService] = useState<ServiceState | null>(null);
  useEffect(() => watchProjectState(setProject), []);
  useEffect(() => watchServiceState(setService), []);
  return useMemo(() => ({ project, service }), [project, service]);
}

/** Runs `f` once the closing dialog has given the focus back, so a command that moves the focus has the last word. */
function afterFocusReturns(f: () => void): void {
  requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(f, 0)));
}

/** The parameters the form asks for: all but the required choices (asked one by one before it). */
const formParams = (e: PaletteEntry): PaletteParam[] => e.params.filter((p) => !(isChoice(p) && !p.optional));

const PARAM_WORD: Readonly<Record<string, string>> = {
  session: 'a session',
  case: 'a case file',
  run: 'a run',
  recent: 'a folder',
};

export default function CommandPalette({ request }: { request: PaletteRequest }) {
  const flow = usePaletteFlow(request);
  return (
    <ModalOverlay
      isOpen={flow.open}
      onOpenChange={(o) => {
        if (!o) flow.setOpen(false);
      }}
      isDismissable
      className="cp-overlay"
    >
      <Modal className="cp-modal">
        <Dialog className="cp-dialog" aria-label="Command palette">
          <StepBody flow={flow} />
        </Dialog>
      </Modal>
    </ModalOverlay>
  );
}

interface Flow {
  readonly env: PaletteEnv;
  readonly model: readonly PaletteEntry[];
  readonly open: boolean;
  readonly setOpen: (open: boolean) => void;
  readonly step: Step;
  readonly query: string;
  readonly setQuery: (q: string) => void;
  readonly toList: () => void;
  readonly closeThen: (after?: () => unknown) => void;
  readonly run: (e: PaletteEntry, values: Values) => Promise<void>;
  readonly next: (e: PaletteEntry, values: Values, formDone?: boolean) => Promise<void>;
  readonly startId: (id: string) => void;
}

/** The palette's steps: what each command needs next, and the window's state it is checked against. */
function usePaletteFlow(request: PaletteRequest): Flow {
  const env = useEnv();
  const envRef = useRef(env);
  envRef.current = env;
  const model = useMemo(() => paletteModel(), []);
  const byId = useMemo(() => new Map(model.map((e) => [e.id, e])), [model]);
  const [open, setOpen] = useState(false);
  const openRef = useRef(false);
  openRef.current = open;
  const [step, setStep] = useState<Step>({ kind: 'list' });
  const [query, setQuery] = useState('');
  const ready = useReady(env);

  const show = (s: Step) => {
    setStep(s);
    setOpen(true);
  };
  const toList = () => {
    setQuery('');
    show({ kind: 'list' });
  };
  const closeThen = (after?: () => unknown) => {
    setOpen(false);
    if (after) afterFocusReturns(() => void after());
  };

  const run = async (e: PaletteEntry, values: Values) => {
    if (openRef.current) setStep({ kind: 'busy', entry: e });
    const o = await execute(e, values, envRef.current);
    if (o.kind === 'close') closeThen(o.after);
    else show({ kind: 'result', entry: e, outcome: o });
  };

  /** The next thing a command needs: a choice, the form, a confirmation, then the run. */
  const next = async (e: PaletteEntry, values: Values, formDone = false) => {
    const p = e.params.find((x) => isChoice(x) && !x.optional && values[x.name] === undefined);
    if (p) {
      setQuery('');
      show({ kind: 'pick', entry: e, param: p, values, choices: null });
      const choices = await choicesFor(e, p, values, envRef.current);
      setStep((s) => (s.kind === 'pick' && s.entry === e && s.param === p ? { ...s, choices } : s));
      return;
    }
    const stop = nextStop(e, values, formDone, envRef.current);
    if (stop) show(stop);
    else await run(e, values);
  };

  const start = (e: PaletteEntry) => {
    if (e.id === 'palette.open') { toList(); return; }
    if (e.id === 'help.shortcuts') { show({ kind: 'shortcuts' }); return; }
    const reason = unavailableReason(e, envRef.current);
    if (reason) { show({ kind: 'detail', entry: e, reason }); return; }
    void next(e, {});
  };
  const startId = (id: string) => {
    const e = byId.get(id);
    if (e) start(e);
  };

  const handled = useRef(0);
  useEffect(() => {
    if (!ready || handled.current === request.n) return;
    handled.current = request.n;
    startId(request.id);
  }, [request, ready]);

  return { env, model, open, setOpen, step, query, setQuery, toList, closeThen, run, next, startId };
}

/** The window's state arrives a moment after the first mount: a shortcut waits for it (or 400 ms) before it is read. */
function useReady(env: PaletteEnv): boolean {
  const [waited, setWaited] = useState(false);
  useEffect(() => {
    const t = setTimeout(() => setWaited(true), 400);
    return () => clearTimeout(t);
  }, []);
  return env.project !== null || waited;
}

/** The step a command stops at before it runs (the form, why not, a confirmation), or null to run it. */
function nextStop(e: PaletteEntry, values: Values, formDone: boolean, env: PaletteEnv): Step | null {
  if (!formDone && formParams(e).length > 0) return { kind: 'form', entry: e, values };
  const why = valuesReason(e, values, env);
  if (why) return { kind: 'detail', entry: e, reason: why };
  const confirmation = confirmationFor(e, values, env);
  return confirmation ? { kind: 'confirm', entry: e, values, confirmation } : null;
}

function StepBody({ flow }: { flow: Flow }): ReactNode {
  const { step, query, setQuery, toList, closeThen } = flow;
  switch (step.kind) {
    case 'list':
      return <CommandList model={flow.model} env={flow.env} query={query} setQuery={setQuery} onRun={flow.startId} />;
    case 'shortcuts':
      return <ShortcutList onBack={toList} />;
    case 'detail':
      return <DetailStep entry={step.entry} reason={step.reason} onBack={toList} />;
    case 'pick':
      return (
        <ChoiceList
          step={step}
          query={query}
          setQuery={setQuery}
          onChoose={(v) => void flow.next(step.entry, { ...step.values, [step.param.name]: v })}
          onBack={toList}
        />
      );
    case 'form':
      return <ParamForm entry={step.entry} values={step.values} onSubmit={(v) => void flow.next(step.entry, v, true)} onBack={toList} />;
    case 'confirm':
      return (
        <>
          <StepHead title={step.confirmation.title} sub={step.entry.id} />
          <div className="cp-body">
            <p className="cp-confirm-body">{step.confirmation.body}</p>
          </div>
          <div className="cp-actions">
            <Button variant="primary" autoFocus onPress={() => closeThen()}>
              {step.confirmation.keep}
            </Button>
            <Button onPress={() => void flow.run(step.entry, step.values)}>{step.confirmation.confirm}</Button>
          </div>
        </>
      );
    case 'busy':
      return (
        <>
          <StepHead title={step.entry.title} sub={step.entry.id} />
          <div className="cp-body">
            <p role="status">Asking the engine…</p>
          </div>
        </>
      );
    case 'result':
      return <ResultStep entry={step.entry} outcome={step.outcome} closeThen={closeThen} onBack={toList} />;
  }
}

function DetailStep({ entry, reason, onBack }: { entry: PaletteEntry; reason: string; onBack: () => void }) {
  return (
    <>
      <StepHead title={entry.title} sub={entry.id} />
      <div className="cp-body">
        <p className="cp-reason">
          <span className="cp-unavailable-word">Unavailable.</span> {reason}
        </p>
        <Facts entry={entry} />
      </div>
      <div className="cp-actions">
        <Button variant="primary" autoFocus onPress={onBack}>
          Back to commands
        </Button>
      </div>
    </>
  );
}

function ResultStep({ entry, outcome: o, closeThen, onBack }: { entry: PaletteEntry; outcome: Done; closeThen: Flow['closeThen']; onBack: () => void }) {
  const run = o.run;
  return (
    <>
      <StepHead title={o.title} sub={entry.id} failed={!o.ok} />
      <div className="cp-body" role={o.ok ? 'status' : 'alert'}>
        {o.lines.map((l, i) => (
          <p key={i}>{l}</p>
        ))}
        {o.reply !== null && (
          <pre className="cp-reply" tabIndex={0} aria-label="The engine’s reply">
            {o.reply}
          </pre>
        )}
        {o.equivalents.length > 0 && (
          <ul className="cp-equivalents" aria-label="The same request elsewhere">
            {o.equivalents.map((l) => (
              <li key={l}>{l}</li>
            ))}
          </ul>
        )}
      </div>
      <div className="cp-actions">
        <Button variant="primary" autoFocus onPress={() => closeThen()}>
          Done
        </Button>
        {run && <Button onPress={() => closeThen(() => followRun(run))}>Show run {run} in Runs</Button>}
        <Button onPress={onBack}>Back to commands</Button>
      </div>
    </>
  );
}

// ---- parts

/** A step's title, and its sub-line. */
function StepHead({ title, sub, failed, quietSub }: { title: string; sub?: string; failed?: boolean; quietSub?: boolean }) {
  return (
    <div className="cp-head">
      <Heading slot="title" className="cp-title">
        {failed && <StatePictogram state="failed" />}
        {title}
      </Heading>
      {sub && (quietSub ? <Quiet>{sub}</Quiet> : <span className="cp-sub">{sub}</span>)}
    </div>
  );
}

/** A chord as key caps: "Ctrl+Shift+P" is Ctrl, Shift, P. */
export function Keys({ keys }: { keys: string }) {
  const parts = keys === '+' ? ['+'] : keys.endsWith('++') ? [...keys.slice(0, -2).split('+'), '+'] : keys.split('+');
  return (
    <span className="cp-keys" aria-label={keys}>
      {/* the spaces between the keys are not drawn (flex items); they keep the keys apart as text */}
      {parts.map((k, i) => (
        <Fragment key={i}>
          {i > 0 && ' '}
          <kbd className="cp-kbd" aria-hidden="true">
            {chordLabel(k)}
          </kbd>
        </Fragment>
      ))}
    </span>
  );
}

/** What the palette knows of a command: its words, its id, its shortcuts and its equivalents. */
function Facts({ entry }: { entry: PaletteEntry }) {
  return (
    <dl className="cp-facts">
      <dt>What it does</dt>
      <dd>{entry.description}</dd>
      <dt>Id</dt>
      <dd>{entry.id}</dd>
      {entry.shortcuts.length > 0 && (
        <>
          <dt>Shortcut</dt>
          <dd>
            {entry.shortcuts.map((s) => (
              <span key={`${s.scope}:${s.keys}`} className="cp-fact-key">
                <Keys keys={s.keys} /> {s.scope === 'global' ? '' : SCOPE_WORDS[s.scope].toLowerCase()}
              </span>
            ))}
          </dd>
        </>
      )}
      <dt>Engine</dt>
      <dd>{entry.engine ?? 'none: a view of the Studio'}</dd>
      <dt>Command line</dt>
      <dd>{entry.cli ?? 'none'}</dd>
      <dt>Claude Code</dt>
      <dd>{entry.mcp ?? 'none'}</dd>
      {entry.note && (
        <>
          <dt>Note</dt>
          <dd>{entry.note}</dd>
        </>
      )}
    </dl>
  );
}

/** Tells the palette which option has the (virtual) focus, for the facts under the list. */
function FocusReport({ focused, id, report }: { focused: boolean; id: string; report: (id: string) => void }) {
  useEffect(() => {
    if (focused) report(id);
  }, [focused, id, report]);
  return null;
}

/** A command of the list: its title, id, group and keys, and why it is unavailable. */
function CommandRow({ entry: e, reason, query, report }: { entry: PaletteEntry; reason: string | null; query: string; report: (id: string) => void }) {
  return (
    <ListBoxItem id={e.id} textValue={e.title} className={reason ? 'cp-item cp-item--unavailable' : 'cp-item'}>
      {({ isFocused }) => (
        <>
          <FocusReport focused={isFocused} id={e.id} report={report} />
          {/* (axe label-content-name-mismatch): the option is named by all it shows, in the order shown (title,
              id, group, keys, the reason it is unavailable), so no slot names it by its title alone; the spaces
              between the parts are not drawn (flex items) but keep the words apart in the name */}
          <span className="cp-item-line">
            <span className="cp-item-title">{e.title}</span>{' '}
            <span className="cp-item-id">{e.id}</span>{' '}
            <span className="cp-item-side">
              {query !== '' && <span className="cp-item-group">{e.group}</span>}
              {query !== '' && e.shortcut && ' '}
              {e.shortcut && <Keys keys={e.shortcut} />}
            </span>
          </span>{' '}
          <span className="cp-item-reason">
            {reason && (
              <span data-words="exception">
                <span className="cp-unavailable-word">Unavailable:</span> {reason}
              </span>
            )}
          </span>
        </>
      )}
    </ListBoxItem>
  );
}

/** The words and equivalents of the command the list has the focus on. */
function FocusedDetail({ entry }: { entry: PaletteEntry | null }) {
  return (
    <div className="cp-detail" aria-live="polite" data-words="help">
      {entry && (
        <>
          <p className="cp-detail-text">{entry.description}</p>
          <p className="cp-detail-eq">
            <span>Command line: {entry.cli ?? 'none'}</span>
            <span>Claude Code: {entry.mcp ?? 'none'}</span>
          </p>
        </>
      )}
    </div>
  );
}

function CommandList({
  model,
  env,
  query,
  setQuery,
  onRun,
}: {
  model: readonly PaletteEntry[];
  env: PaletteEnv;
  query: string;
  setQuery: (q: string) => void;
  onRun: (id: string) => void;
}) {
  const found = useMemo(() => searchPalette(model, query), [model, query]);
  const [focused, setFocused] = useState<string | null>(null);
  const focusedEntry = found.find((e) => e.id === focused) ?? found[0] ?? null;
  const row = (e: PaletteEntry) => <CommandRow key={e.id} entry={e} reason={unavailableReason(e, env)} query={query} report={setFocused} />;
  return (
    <>
      {/* How to move and run is said to readers, and in the shortcut list (Ctrl+/) */}
      <StepHead title="Commands" sub={`${model.length} commands; ↑ ↓ to move, Enter to run, Esc to close`} quietSub />
      <Autocomplete inputValue={query} onInputChange={setQuery}>
        <AriaTextField aria-label="Find a command by its name or its id" className="cp-search" autoFocus>
          {/* (axe scrollable-region-focusable): a field over a list it moves in is a combobox whose list is always
              open; the list then needs no Tab stop of its own */}
          <Input className="ui-input cp-input" placeholder="Command or id" role="combobox" aria-expanded={true} />
        </AriaTextField>
        <ListBox
          aria-label="Commands"
          className="cp-list"
          data-words="help"
          onAction={(k: Key) => onRun(String(k))}
          renderEmptyState={() => <p className="cp-empty">No command matches “{query}”. Try a word of its name or of its id.</p>}
        >
          {query === ''
            ? GROUP_ORDER.map((g) => {
                const items = found.filter((e) => e.group === g);
                return items.length === 0 ? null : (
                  <ListBoxSection key={g} id={g} className="cp-section">
                    <Header className="cp-group">{g}</Header>
                    {items.map(row)}
                  </ListBoxSection>
                );
              })
            : found.map(row)}
        </ListBox>
      </Autocomplete>
      <FocusedDetail entry={focusedEntry} />
      <Quiet>Ctrl+/ lists every shortcut. Unavailable commands stay listed with the reason.</Quiet>
    </>
  );
}

function ChoiceList({
  step,
  query,
  setQuery,
  onChoose,
  onBack,
}: {
  step: Extract<Step, { kind: 'pick' }>;
  query: string;
  setQuery: (q: string) => void;
  onChoose: (value: string) => void;
  onBack: () => void;
}) {
  const word = PARAM_WORD[step.param.kind] ?? step.param.name;
  const q = query.trim().toLowerCase();
  const choices = step.choices;
  const shown = (choices?.choices ?? []).filter((c) => q === '' || `${c.label} ${c.detail ?? ''} ${c.value}`.toLowerCase().includes(q));
  return (
    <>
      <StepHead title={step.entry.title} sub={`Choose ${word} (${step.param.name})`} />
      {choices === null ? (
        <div className="cp-body">
          <p role="status">Reading the list…</p>
        </div>
      ) : (
        <Autocomplete inputValue={query} onInputChange={setQuery}>
          <AriaTextField aria-label={`Find ${word}`} className="cp-search" autoFocus>
            <Input className="ui-input cp-input" placeholder={`Type to narrow the list of ${choices.choices.length}`} role="combobox" aria-expanded={true} />
          </AriaTextField>
          <ListBox
            aria-label={`Choose ${word}`}
            className="cp-list"
            onAction={(k: Key) => onChoose(String(k))}
            renderEmptyState={() => <p className="cp-empty">{choices.choices.length === 0 ? choices.empty : `Nothing matches “${query}”.`}</p>}
          >
            {shown.map((c) => (
              <ListBoxItem key={c.value} id={c.value} textValue={c.label} className={c.reason ? 'cp-item cp-item--unavailable' : 'cp-item'}>
                <span className="cp-item-line">
                  <Text slot="label" className="cp-item-title">
                    {c.label}
                  </Text>
                  {c.detail && <span className="cp-item-id">{c.detail}</span>}
                  {c.mark && <span className="cp-item-side cp-item-mark">{c.mark}</span>}
                </span>
                {c.reason && (
                  <Text slot="description" className="cp-item-reason">
                    <span className="cp-unavailable-word">Unavailable:</span> {c.reason}
                  </Text>
                )}
              </ListBoxItem>
            ))}
          </ListBox>
        </Autocomplete>
      )}
      <p className="cp-param-help">{step.param.description}</p>
      <div className="cp-actions">
        <Button onPress={onBack}>Back to commands</Button>
      </div>
    </>
  );
}

type Parsed = { readonly ok: true; readonly value: JsonValue | undefined } | { readonly ok: false; readonly error: string };

/** `v` as a JSON value: what JSON.parse gives back is one already; this only tells its type. */
function asJson(v: unknown): JsonValue {
  if (v === null || typeof v === 'string' || typeof v === 'number' || typeof v === 'boolean') return v;
  if (Array.isArray(v)) return v.map(asJson);
  return Object.fromEntries(Object.entries(obj(v)).map(([k, x]) => [k, asJson(x)]));
}

function parseNumber(p: PaletteParam, t: string): Parsed {
  const n = Number(t);
  if (!Number.isFinite(n) || (p.kind === 'integer' && !Number.isSafeInteger(n))) return { ok: false, error: `${p.name} must be ${p.kind === 'integer' ? 'a whole number' : 'a number'}.` };
  if (p.minimum !== undefined && n < p.minimum) return { ok: false, error: `${p.name} must be at least ${p.minimum}.` };
  if (p.maximum !== undefined && n > p.maximum) return { ok: false, error: `${p.name} must be at most ${p.maximum}.` };
  return { ok: true, value: n };
}

function parseJson(p: PaletteParam, t: string): Parsed {
  try {
    const v: unknown = JSON.parse(t);
    if (p.kind === 'object' && !isObj(v)) return { ok: false, error: `${p.name} must be a JSON object ({…}).` };
    return { ok: true, value: asJson(v) };
  } catch (err) {
    return { ok: false, error: `${p.name} is not JSON: ${String(err).replace(/^SyntaxError: /, '')}` };
  }
}

const PARSERS: Readonly<Record<string, (p: PaletteParam, t: string) => Parsed>> = {
  integer: parseNumber,
  number: parseNumber,
  boolean: (p, t) => (t === 'true' || t === 'false' ? { ok: true, value: t === 'true' } : { ok: false, error: `${p.name} must be true or false.` }),
  'string-array': (_p, t) => ({ ok: true, value: t.split(/\r?\n/).map((s) => s.trim()).filter(Boolean) }),
  object: parseJson,
  json: parseJson,
};

/** A typed value of a parameter from its text; empty and optional is left out (the engine's default applies). */
function parseParam(p: PaletteParam, text: string): Parsed {
  const t = text.trim();
  if (t === '') return p.optional ? { ok: true, value: undefined } : { ok: false, error: `${p.name} is needed: ${p.description}` };
  const parse = PARSERS[p.kind];
  if (parse) return parse(p, t);
  if (p.enum && !p.enum.includes(t)) return { ok: false, error: `${p.name} must be one of ${p.enum.join(', ')}.` };
  return { ok: true, value: t };
}

const KIND_HINT: Readonly<Record<string, string>> = {
  'string-array': ' One per line.',
  object: ' A JSON object.',
  json: ' Any JSON value (a number, "text", true, [..], {..}).',
};

function ParamForm({ entry, values, onSubmit, onBack }: { entry: PaletteEntry; values: Values; onSubmit: (v: Values) => void; onBack: () => void }) {
  const params = formParams(entry);
  const [draft, setDraft] = useState<Record<string, string>>({});
  const [errors, setErrors] = useState<Record<string, string>>({});
  const chosen = Object.entries(values);
  const submit = (ev: { preventDefault(): void }) => {
    ev.preventDefault();
    const out: Record<string, JsonValue> = { ...values };
    const errs: Record<string, string> = {};
    for (const p of params) {
      const r = parseParam(p, draft[p.name] ?? '');
      if (!r.ok) errs[p.name] = r.error;
      else if (r.value !== undefined) out[p.name] = r.value;
    }
    setErrors(errs);
    if (Object.keys(errs).length === 0) onSubmit(out);
  };
  return (
    <>
      <StepHead title={entry.title} sub={entry.id} />
      <form className="cp-form" onSubmit={submit} aria-label={`Parameters of ${entry.title}`}>
        {chosen.length > 0 && (
          <p className="cp-chosen">
            {chosen.map(([k, v]) => (
              <span key={k}>
                {k}: <strong>{typeof v === 'string' ? v : JSON.stringify(v)}</strong>
              </span>
            ))}
          </p>
        )}
        {params.map((p, i) => (
          <TextField
            key={p.name}
            label={`${p.name}${p.optional ? ' (optional)' : ''}`}
            description={`${p.description}${KIND_HINT[p.kind] ?? ''}${p.optional ? ' Leave it empty for the engine’s default.' : ''}`}
            value={draft[p.name] ?? ''}
            onChange={(t) => setDraft((d) => ({ ...d, [p.name]: t }))}
            isInvalid={errors[p.name] !== undefined}
            errorMessage={errors[p.name]}
            autoFocus={i === 0}
            className="cp-field"
          />
        ))}
        <div className="cp-actions">
          <Button type="submit" variant="primary">
            {entry.title}
          </Button>
          <Button onPress={onBack}>Back to commands</Button>
        </div>
      </form>
    </>
  );
}

function ShortcutList({ onBack }: { onBack: () => void }) {
  return (
    <>
      <StepHead title="Keyboard shortcuts" sub="Ctrl is Cmd on macOS. Kept keys belong to the system or another item." />
      <div className="cp-shortcuts" tabIndex={0} role="region" aria-label="Keyboard shortcuts by where they work">
        {SCOPES.map((scope) => {
          const rows = SHORTCUTS.filter((s) => s.scope === scope);
          if (rows.length === 0) return null;
          return (
            <section key={scope} className="cp-scope" aria-labelledby={`cp-scope-${scope}`}>
              <h3 id={`cp-scope-${scope}`} className="cp-scope-title">
                {SCOPE_WORDS[scope]}
              </h3>
              <table className="cp-table">
                <tbody>
                  {rows.map((s) => (
                    <tr key={`${s.scope}:${s.keys}`} className={s.reserved ? 'cp-row--kept' : undefined}>
                      <th scope="row">
                        <Keys keys={s.keys} />
                      </th>
                      <td>{s.does}</td>
                      <td className="cp-owner">{s.reserved ? `kept: ${s.owner ?? 'Studio'}` : 'Studio'}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </section>
          );
        })}
      </div>
      <div className="cp-actions">
        <Button variant="primary" autoFocus onPress={onBack}>
          Back to commands
        </Button>
      </div>
    </>
  );
}
