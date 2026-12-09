// One case key as a row: its name with its unit, the engine's description, a control made from its schema node,
// its default and range, whether the case set it, and the engine's message when a change was refused. The control kind
// comes from the schema (schema.ts): a switch for a boolean, a select for an enumeration, a text field for the rest.
// With the engine's UI metadata the row is named by the engine's label (the key's path stays
// beside it), its tooltip is the engine's one line of help, and its focus detail adds the usual range with the source the
// engine cites and the docs heading that explains it. None of these words is the Studio's.
import { useId, useState, type KeyboardEvent, type MouseEvent } from 'react';
import { Button, Select, StatePictogram, Switch, TextField } from '../ui/index.js';
import type { JsonValue } from '../../shared/actions/params.js';
import { useSettings } from './context.js';
import { encode, formatValue, isSet, rangeText, recommendedText, unitOf, valueAt, type Leaf } from './schema.js';
import { openTrigger, Provenance, settingValue } from '../provenance/index.js';
import '../history/history.css';

interface KeyRowProps {
  readonly leaf: Leaf;
  /** The concrete path (`boundaries.lid.velocity`). */
  readonly path: string;
  /** The visible name; default the key's own name (a search result shows its whole path). */
  readonly label?: string;
}

const TEXT_HINT: Partial<Record<Leaf['control'], string>> = {
  list: 'Values separated by commas, or a JSON list.',
  json: 'A JSON value.',
};

export function KeyRow({ leaf, path, label }: KeyRowProps) {
  const c = useSettings();
  const value = valueAt(c.tree, path);
  const set = isSet(leaf, value);
  const error = c.errors.get(path) ?? null;
  const pending = c.pending.has(path);
  const unit = unitOf(leaf);
  const descId = useId();
  const errId = useId();
  const name = label ?? keyName(leaf, path);
  const describedBy = error ? `${descId} ${errId}` : descId;
  const hint = TEXT_HINT[leaf.control];
  const shown = value ?? leaf.default;
  const numeric = isNumeric(shown);
  const pkey = `st:${path}`;

  return (
    <div
      className="st-key"
      data-path={path}
      data-pattern={leaf.pattern}
      data-control={leaf.control}
      data-set={set ? 'true' : 'false'}
      aria-busy={pending}
      data-provenance={numeric ? pkey : undefined}
      onClick={numeric ? openFromName : undefined}
    >
      <div className="st-key-head">
        {/* the tooltip: the engine's one line of help, else its description */}
        <span className="st-key-name" data-words="data" title={(leaf.help ?? leaf.description) || undefined}>
          <KeyName leaf={leaf} path={path} name={name} unit={unit} shown={numeric ? shown : undefined} set={set} pkey={pkey} />
        </span>
        {label === undefined && (
          <span className="st-key-path" data-words="data">
            {path}
          </span>
        )}
        <KeyDescription leaf={leaf} id={descId} />
      </div>
      <div className="st-key-control" data-words="data">
        <KeyControl leaf={leaf} path={path} shown={shown} name={unit ? `${path}, ${unit}` : path} describedBy={describedBy} invalid={error !== null} />
        <ConflictNote path={path} />
        {hint && <span className="st-key-hint st-key-detail" data-words="chrome">{hint}</span>}
        {error && (
          <span className="st-key-error" id={errId} data-words="exception">
            <StatePictogram state="failed" size={12} />
            <span>Change failed. {error}</span>
          </span>
        )}
      </div>
      <KeyMeta leaf={leaf} />
      <KeyState leaf={leaf} path={path} pending={pending} set={set} />
    </div>
  );
}

const isNumeric = (v: JsonValue | undefined): boolean => typeof v === 'number' || (Array.isArray(v) && v.length > 0 && v.every((x) => typeof x === 'number'));

/** A click on a numeric key's name opens its provenance, with the focus put in the key's control. */
function openFromName(e: MouseEvent<HTMLDivElement>): void {
  if (!(e.target instanceof Element)) return;
  const t = e.target.closest('[data-provenance-trigger]');
  if (!t || !e.currentTarget.contains(t)) return;
  e.currentTarget.querySelector<HTMLElement>('.st-key-control input')?.focus();
  openTrigger(t);
}

/**
 * The key's name with its unit. A number's name carries its provenance (the session, settings.get, the schema's unit, the
 * engine): Show provenance (Ctrl+I, the palette) while its control has the focus, or a click on the name (which also puts
 * the focus in the control); the name is not a tab stop of its own, so Tab and Enter stay the control's.
 */
function KeyName({ leaf, path, name, unit, shown, set, pkey }: { leaf: Leaf; path: string; name: string; unit: string | null; shown: JsonValue | undefined; set: boolean; pkey: string }) {
  const c = useSettings();
  const text = (
    <>
      {name}
      {unit ? `, ${unit}` : ''}
    </>
  );
  if (shown === undefined) return text;
  const dimension = leaf.siDimension ?? leaf.item?.siDimension;
  return (
    <Provenance
      tabStop={false}
      pkey={pkey}
      subject={() => ({
        kind: 'session',
        source: settingValue({
          session: c.session,
          path,
          shown: formatValue(shown),
          value: shown,
          pattern: leaf.pattern,
          unit: leaf.unit ? { unit: leaf.unit, kind: 'x-rcfd-unit' } : dimension ? { unit: dimension, kind: 'x-rcfd-si-dimension' } : null,
          set,
        }),
      })}
    >
      {text}
    </Provenance>
  );
}

const keyName = (leaf: Leaf, path: string): string => leaf.label ?? (leaf.name === '*' ? (path.split('.').pop() ?? path) : leaf.name);

/** What is not at rest stays visible: a change on its way, and a set key's Reset (the word Set is for readers). */
function KeyState({ leaf, path, pending, set }: { leaf: Leaf; path: string; pending: boolean; set: boolean }) {
  if (!pending && !set) return null;
  return (
    <div className="st-key-meta">
      {pending && <span>Sending to the engine</span>}
      {set && (
        <span className="st-set">
          <span className="sr-only">Set</span>
          <ResetButton leaf={leaf} path={path} pending={pending} />
        </span>
      )}
    </div>
  );
}

function ResetButton({ leaf, path, pending }: { leaf: Leaf; path: string; pending: boolean }) {
  const c = useSettings();
  const d = leaf.default;
  if (d === undefined) return null;
  return (
    <Button isDisabled={!c.editable || pending} onPress={() => void c.change(path, d)} aria-label={`Reset ${path} to its default`}>
      Reset
    </Button>
  );
}

/** The engine's description is the field's description, shown as focus detail (and in the name's tooltip). */
function KeyDescription({ leaf, id }: { leaf: Leaf; id: string }) {
  const dimension = leaf.siDimension ?? leaf.item?.siDimension;
  return (
    <p className="st-key-desc st-key-detail" id={id}>
      {leaf.help && leaf.help !== leaf.description && <span className="st-key-help">{leaf.help}</span>}
      {leaf.description || 'The schema gives no description of this key.'}
      {dimension && <span className="st-key-si">Stored in SI ({dimension}); a number with a unit is converted by the engine.</span>}
      {leaf.see && <span className="st-key-see">Explained in docs/{leaf.see.replace('#', ', heading ')}.</span>}
    </p>
  );
}

/** The key's default, range, usual range and number of values. */
function KeyMeta({ leaf }: { leaf: Leaf }) {
  const range = rangeText(leaf.control === 'list' && leaf.item ? leaf.item : leaf);
  const usual = recommendedText(leaf);
  return (
    <div className="st-key-meta st-key-detail">
      <span>
        {leaf.default !== undefined ? (
          <>
            Default <span data-words="data">{formatValue(leaf.default) || '(empty)'}</span>
          </>
        ) : (
          'No default in the schema'
        )}
      </span>
      {range && (
        <span>
          Range <span data-words="data">{range}</span>
        </span>
      )}
      {usual && (
        <span className="st-key-usual">
          Usually <span data-words="data">{usual.range}</span> (source: <span data-words="data">{usual.source}</span>)
        </span>
      )}
      {leaf.control === 'enum' && leaf.options && (
        <span>
          <span data-words="data">{leaf.options.length}</span> values
        </span>
      )}
    </div>
  );
}

/** The control of a key: a switch for a boolean, a select for an enumeration, a text field for the rest. */
function KeyControl({ leaf, path, shown, name, describedBy, invalid }: { leaf: Leaf; path: string; shown: JsonValue | undefined; name: string; describedBy: string; invalid: boolean }) {
  const c = useSettings();
  if (leaf.control === 'boolean') {
    return (
      <Switch isSelected={shown === true} isReadOnly={!c.editable} onChange={(on) => void c.change(path, on)} aria-describedby={describedBy}>
        <span className="sr-only">{name}</span>
        <span aria-hidden="true" data-words="data">{shown === true ? 'true' : shown === false ? 'false' : formatValue(shown)}</span>
      </Switch>
    );
  }
  if (leaf.control === 'enum' && leaf.options) {
    const options = leaf.options.map((o) => ({ id: o, label: o }));
    if (typeof shown === 'string' && !leaf.options.includes(shown)) options.push({ id: shown, label: shown });
    return (
      <Select
        aria-label={name}
        options={options}
        selected={typeof shown === 'string' ? shown : null}
        onChange={(id) => {
          if (id !== shown) void c.change(path, id);
        }}
        isDisabled={!c.editable}
        placeholder="Choose a value"
      />
    );
  }
  return <TextControl leaf={leaf} path={path} shown={formatValue(shown)} name={name} describedBy={describedBy} invalid={invalid} />;
}

/**
 * A change the engine refused because another writer changed the value since this page read it:
 * both values and two choices; nothing is sent until the user picks one.
 */
export function ConflictNote({ path }: { path: string }) {
  const c = useSettings();
  const x = c.conflicts.get(path);
  if (!x) return null;
  const now = formatValue(x.now ?? undefined) || 'empty';
  return (
    <div className="hi-overtaken" role="alert" data-words="exception">
      <p>
        Not changed: another writer changed {path} since the Studio read it. It is now {x.now === null ? 'not set' : now}.
      </p>
      <div className="hi-choices">
        <Button isDisabled={!c.editable} onPress={() => void (x.remove ? c.removeEntry(path, x.now) : c.change(path, x.mine, x.now))}>
          {x.remove ? 'Remove it anyway' : `Set mine: ${formatValue(x.mine) || 'empty'}`}
        </Button>
        <Button onPress={() => c.keepTheirs(path)}>Keep {x.now === null ? 'it as it is' : now}</Button>
      </div>
    </div>
  );
}

interface TextControlProps {
  readonly leaf: Leaf;
  readonly path: string;
  /** The engine's value as text. */
  readonly shown: string;
  readonly name: string;
  readonly describedBy: string;
  readonly invalid: boolean;
}

/**
 * A text field that sends on Enter or when focus leaves, and goes back to the engine's value on Escape. Before it sends,
 * it reads the engine's value again: when another writer changed it after the typing began, nothing is sent and the
 * field asks which to keep.
 */
/** The typed text of a key: sent on commit after the engine's value is read again, kept back when another writer changed it. */
function useDraft(leaf: Leaf, path: string, shown: string, invalid: boolean) {
  const c = useSettings();
  const [draft, setDraft] = useState<string | null>(null);
  const [refused, setRefused] = useState<string | null>(null);
  /** The engine's value as text when the typing began. */
  const [basis, setBasis] = useState<string | null>(null);
  /** The engine's value now, when another writer changed it after the typing began. */
  const [overtaken, setOvertaken] = useState<string | null>(null);
  const text = draft ?? shown;

  const send = (sent: string) => {
    void c.change(path, encode(leaf, sent)).then((ok) => {
      if (ok) {
        setDraft((d) => (d === sent ? null : d));
        setRefused(null);
        setBasis(null);
      } else {
        setRefused(sent);
      }
    });
  };

  const commit = (force: boolean) => {
    if (draft === null) return;
    if (draft === shown && !invalid) {
      setDraft(null);
      setBasis(null);
      return;
    }
    if (!force && (draft === refused || overtaken !== null)) return;
    const sent = draft;
    if (basis === null || !c.current) { send(sent); return; }
    const began = basis;
    void c.current(path).then((now) => {
      const nowText = now.ok ? formatValue(now.value ?? leaf.default) : null;
      if (nowText !== null && nowText !== began) setOvertaken(nowText);
      else send(sent);
    });
  };

  const keepTheirs = () => {
    setDraft(null);
    setRefused(null);
    setBasis(null);
    setOvertaken(null);
    c.clearError(path);
  };

  const onKeyDown = (e: KeyboardEvent) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      commit(true);
    } else if (e.key === 'Escape' && (draft !== null || invalid)) {
      e.preventDefault();
      keepTheirs();
    }
  };
  const onChange = (t: string) => {
    if (draft === null) setBasis(shown);
    setDraft(t);
  };
  const sendMine = (mine: string, now: string) => {
    setBasis(now);
    setOvertaken(null);
    send(mine);
  };
  return { text, draft, basis, overtaken, commit, keepTheirs, onKeyDown, onChange, sendMine, editable: c.editable };
}

function TextControl({ leaf, path, shown, name, describedBy, invalid }: TextControlProps) {
  const d = useDraft(leaf, path, shown, invalid);
  const { draft, overtaken } = d;

  return (
    <>
      <TextField
        aria-label={name}
        aria-describedby={describedBy}
        value={d.text}
        onChange={d.onChange}
        onKeyDown={d.onKeyDown}
        onBlur={() => d.commit(false)}
        isReadOnly={!d.editable}
        isInvalid={invalid}
        spellCheck="false"
        autoComplete="off"
      />
      {overtaken !== null && draft !== null && (
        <OvertakenNote
          path={path}
          now={overtaken}
          was={d.basis}
          mine={draft}
          onMine={() => d.sendMine(draft, overtaken)}
          onTheirs={d.keepTheirs}
        />
      )}
    </>
  );
}

/** Not sent: the value changed outside the Studio while the user typed; both values and two choices. */
function OvertakenNote(p: { path: string; now: string; was: string | null; mine: string; onMine: () => void; onTheirs: () => void }) {
  return (
    <div className="hi-overtaken" role="alert" data-words="exception">
      <p>
        Not sent: {p.path} changed outside the Studio while you typed. It is now {p.now || 'empty'} (it was {p.was || 'empty'} when you began).
      </p>
      <div className="hi-choices">
        <Button onPress={p.onMine}>Set mine: {p.mine || 'empty'}</Button>
        <Button onPress={p.onTheirs}>Keep {p.now || 'empty'}</Button>
      </div>
    </div>
  );
}
