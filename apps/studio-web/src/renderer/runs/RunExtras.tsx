// What the removed egui Studio showed of runs beside its run list, rebuilt for this one (src/main/run/extras.ts
// says where each comes from):
//
// - the latest residuals of each run, in two columns headed by the engine's own equation names (u, p), from
//   run_status's `last_residual` (the last line of residuals.jsonl);
// - the selected run's report (runs/<id>/output/report.html, opened in the system's program for HTML) and its log
//   (the end of log.txt) with its events, the runner's and the solver's warnings named as warnings and shown at rest;
// - the runner's budgets (.rcfd/runner-config.json, owned by rcfd-runner): read and written by the runner itself (
// its checks and its messages), never over another writer's change, and the last write undone by sending the
//   keys it set back with their values before it.
//
// Every control is an icon with its name as tooltip and accessible name; at rest the surfaces gain no chrome word
// (a column head is the engine's equation name, a warning speaks as an exception).
import { useCallback, useEffect, useRef, useState, type ReactNode, type RefObject } from 'react';
import { BUDGET_KEYS, BUDGET_KIND, type BudgetKey, type BudgetsOutcome, type RunLog, type RunnerBudgets } from '../../shared/run.js';
import { Button, IconButton, NumberField, Quiet, StateMark } from '../ui/index.js';
import { IconToggle } from '../ui/IconToggle.js';
import { useCommandHandlers } from '../commands/host.js';
import { Traced, budgetInUse, budgetValue, openMember, residualValue } from '../provenance/index.js';
import { openRunReport, runLog, runnerBudgets, setRunnerBudgets, undoRunnerBudgets } from '../workspace/door.js';
import { draftOf, feedStep, typedIn, type Draft } from './budgetsFeed.js';
import { clock } from './model.js';
import type { RunRow } from './model.js';

// ---- residual columns

/** The equations whose latest residual the run list shows (the egui Studio's two columns), in this order. */
const RESIDUAL_EQUATIONS = ['u', 'p'] as const;

/** The equations some run of the list has a latest residual for. */
export function residualColumns(rows: readonly RunRow[]): string[] {
  return RESIDUAL_EQUATIONS.filter((k) => rows.some((r) => r.detail?.lastResidual?.[k] !== undefined));
}

/** A residual in three significant figures (1.23e-6); the engine's full value is the tooltip. */
const residualText = (v: number): string => v.toExponential(2);

export function ResidualValue({ row, equation }: { row: RunRow; equation: string }) {
  const v = row.detail?.lastResidual?.[equation];
  if (v === undefined) return <span className="rv-res rv-res--none" aria-label={`No residual of ${equation} yet`} />;
  return (
    <span className="rv-res" data-words="data" data-residual={equation} data-value={v} title={`${equation}: ${v} (the last line of runs/${row.id}/residuals.jsonl)`}>
      {/* No tab stop; the cell (or the row) opens it by Ctrl+I, a click selects the row */}
      <Traced subject={() => ({ kind: 'number', source: residualValue({ run: row.id, equation, shown: residualText(v), value: v }) })}>{residualText(v)}</Traced>
    </span>
  );
}

// ---- the selected run's log, events and report

const isActive = (state: string): boolean => state === 'running' || state === 'queued' || state === 'paused';
/** How often an open log of an active run is read again. */
const LOG_POLL_MS = 2000;
/** Warnings shown at rest (the latest ones). */
const WARNINGS_AT_REST = 3;

/** The log and events of the selected run: read on selection and on every change of state or step, polled while open and active. */
function useRunLog(row: RunRow) {
  const [open, setOpen] = useState(false);
  const [log, setLog] = useState<RunLog | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [reportError, setReportError] = useState<string | null>(null);
  const seq = useRef(0);
  const read = useCallback(() => {
    const n = ++seq.current;
    void runLog(row.id).then((r) => {
      if (n !== seq.current) return;
      if (r.ok) {
        setLog(r.result);
        setError(null);
      } else setError(r.error.message);
    });
  }, [row.id]);
  // a new selection starts closed and is read; a change of state or step reads it again
  useEffect(() => {
    setOpen(false);
    setLog(null);
    setError(null);
    setReportError(null);
  }, [row.id]);
  useEffect(read, [read, row.state, row.step]);
  useEffect(() => {
    if (!open || !isActive(row.state)) return;
    const t = setInterval(read, LOG_POLL_MS);
    return () => clearInterval(t);
  }, [open, row.state, read]);
  const openReport = async (): Promise<string[]> => {
    setReportError(null);
    const r = await openRunReport(row.id);
    if (r.ok) return [`${r.result.path} was handed to the system’s program for HTML.`];
    setReportError(r.error.message);
    throw new Error(r.error.message);
  };
  return { open, setOpen, log, error, reportError, read, openReport };
}

export function RunLogTools({ row, extra }: { row: RunRow; extra?: ReactNode }) {
  const { open, setOpen, log, error, reportError, read, openReport } = useRunLog(row);
  const report = log?.report ?? null;
  useCommandHandlers({
    'runs.log': {
      unavailable: () => null,
      run: () => {
        setOpen((o) => !o);
        read();
      },
    },
    'runs.report': {
      unavailable: () => (report ? null : `${row.id} has no report yet: the solver writes runs/${row.id}/output/report.html with its results when the run ends.`),
      run: openReport,
    },
  });
  return (
    <>
      <div className="rv-run-tools" data-log-open={open ? 'true' : 'false'}>
        <IconToggle icon="log" label={`Log and events of ${row.id}`} isSelected={open} onChange={setOpen} className="rv-log-toggle" />
        {report && (
          <IconButton
            variant="ghost"
            icon="report"
            label={`Open the report (${report.path})`}
            onPress={() => void openReport().catch(() => undefined)}
            className="rv-report"
            data-report={report.path}
          />
        )}
        {extra}
      </div>
      {reportError && (
        <p className="rv-why rv-why--failed" role="alert" data-words="exception">
          {reportError}
        </p>
      )}
      {/* A warning speaks at rest (the egui Studio's "warning:..." lines) */}
      {!open && <Warnings run={row.id} log={log} />}
      {open && <RunLogBlock row={row} log={log} error={error} />}
    </>
  );
}

function Warnings({ run, log }: { run: string; log: RunLog | null }) {
  const warnings = (log?.events ?? []).filter((e) => e.warning);
  if (warnings.length === 0) return null;
  return (
    <ul className="rv-warnings" data-words="exception" aria-label={`Warnings of ${run}`}>
      {warnings.slice(-WARNINGS_AT_REST).map((w, i) => (
        <li key={`${w.t}-${i}`} data-kind={w.kind}>
          {w.text}
        </li>
      ))}
      {warnings.length > WARNINGS_AT_REST && <li>{`and ${warnings.length - WARNINGS_AT_REST} more in the events`}</li>}
    </ul>
  );
}

function RunLogBlock({ row, log, error }: { row: RunRow; log: RunLog | null; error: string | null }) {
  return (
    <section className="rv-block rv-log" aria-label={`Log and events of ${row.id}`}>
      {error && (
        <p className="rv-why rv-why--failed" role="alert" data-words="exception">
          {error}
        </p>
      )}
      {!log ? (
        <Quiet>Reading the run’s log…</Quiet>
      ) : (
        <>
          <h3 className="rv-block-title sr-only">Events</h3>
          {log.eventsError && (
            <p className="rv-why rv-why--failed" data-words="exception">
              {log.eventsError}
            </p>
          )}
          {log.events.length > 0 ? (
            <ol className="rv-events" data-words="data">
              {log.events.map((e, i) => (
                <li key={`${e.t}-${i}`} data-kind={e.kind} data-warning={e.warning ? 'true' : 'false'} className={e.warning ? 'rv-event rv-event--warning' : 'rv-event'}>
                  {e.t && <time dateTime={e.t}>{clock(e.t)}</time>}
                  <span data-words={e.warning ? 'exception' : 'data'}>{e.text}</span>
                </li>
              ))}
            </ol>
          ) : (
            <Quiet>No events yet.</Quiet>
          )}
          <h3 className="rv-log-file" data-words="data">
            {log.log ? log.log.path : `runs/${row.id}/log.txt`}
          </h3>
          {log.logError && (
            <p className="rv-why rv-why--failed" data-words="exception">
              {log.logError}
            </p>
          )}
          {log.log ? (
            <pre className="rv-log-tail" data-words="data" tabIndex={0} role="region" aria-label={`The end of ${log.log.path}`} data-cut={log.log.cut ? 'true' : 'false'}>
              {log.log.lines.join('\n')}
            </pre>
          ) : (
            !log.logError && <Quiet>The run has no log yet.</Quiet>
          )}
          {log.log?.cut && <Quiet>{`The last ${log.log.lines.length} lines of ${log.log.size} bytes.`}</Quiet>}
        </>
      )}
    </section>
  );
}

// ---- the runner's budgets

const kindWords: Readonly<Record<(typeof BUDGET_KIND)[BudgetKey], string>> = {
  positive: 'a whole number from 1',
  count: 'a whole number from 0',
  real: 'a number from 0',
};

export function BudgetsButton({ open, onChange }: { open: boolean; onChange: (v: boolean) => void }) {
  useCommandHandlers({ 'runs.budgets': { unavailable: () => null, run: () => onChange(!open) } });
  return <IconToggle icon="budgets" label="Runner budgets (.rcfd/runner-config.json)" isSelected={open} onChange={onChange} className="rv-budgets-toggle" />;
}

/** The runner's budgets file, project-relative, as the engine's change feed names it. */
export const BUDGETS_FILE = '.rcfd/runner-config.json';

type Note = { kind: 'done' | 'conflict' | 'refused' | 'undo-conflict'; text: string };
type Changes = Partial<Record<BudgetKey, number | null>>;

/** The keys a Write sends: the fields that differ from the file read (null: back to the runner's default). */
function changesOf(b: RunnerBudgets | null, draft: Draft | null): Changes {
  const out: Changes = {};
  if (!b || !draft) return out;
  // a file the runner cannot read is replaced whole: every key, empty ones at the runner's default
  if (b.needsReplace) {
    for (const k of BUDGET_KEYS) out[k] = Number.isNaN(draft[k]) ? null : draft[k];
    return out;
  }
  for (const k of BUDGET_KEYS) {
    const now = draft[k];
    const was = b.values[k];
    if (Number.isNaN(now)) {
      if (was !== undefined) out[k] = null;
    } else if (now !== was) out[k] = now;
  }
  return out;
}

/** The note of a write's or an undo's answer. */
function outcomeNote(o: BudgetsOutcome, undo: boolean): Note {
  if (o.kind === 'written') return { kind: 'done', text: undo ? `${o.budgets.path} is as it was.` : `Written to ${o.budgets.path}; applies at the next runner start.` };
  if (o.kind !== 'conflict') return { kind: 'refused', text: o.message };
  return undo
    ? { kind: 'undo-conflict', text: `${o.budgets.path} was changed by another writer after this window wrote it. Undo anyway sets the keys this window wrote back to their values before it.` }
    : { kind: 'conflict', text: `${o.budgets.path} was changed by another writer since it was read: nothing was written. Read it again, then set your values.` };
}

/** The file the panel holds and the fields typed over it; `held` is readable at once by an answer that comes back before the next render. */
function useHeldBudgets(setNote: (n: Note | null) => void) {
  const [b, setBState] = useState<RunnerBudgets | null>(null);
  const [draft, setDraftState] = useState<Draft | null>(null);
  const held = useRef<{ b: RunnerBudgets | null; draft: Draft | null }>({ b: null, draft: null });
  const setB = useCallback((v: RunnerBudgets) => {
    held.current = { ...held.current, b: v };
    setBState(v);
  }, []);
  const setDraft = useCallback((v: Draft) => {
    held.current = { ...held.current, draft: v };
    setDraftState(v);
  }, []);
  const take = useCallback(
    (v: RunnerBudgets) => {
      setB(v);
      setDraft(draftOf(v));
    },
    [setB, setDraft],
  );
  const load = useCallback(async () => {
    const r = await runnerBudgets();
    if (!r.ok) setNote({ kind: 'refused', text: r.error.message });
    else take(r.result);
  }, [take, setNote]);
  useEffect(() => {
    void load();
  }, [load]);
  return { b, draft, held, setB, setDraft, take, load };
}

/**
 * A feed entry about the file: look at the file, and act only if it is not the file held. Not while a write of this
 * window is on its way: its answer brings the file, and the entry is looked at after it. Returns the entry finished with.
 */
function useFeedEntry(fileChange: number, busy: boolean, h: ReturnType<typeof useHeldBudgets>, setNote: (n: Note | null) => void): number {
  const [handled, setHandled] = useState(fileChange);
  const { held, take } = h;
  useEffect(() => {
    if (busy || fileChange === handled) return;
    let stale = false;
    void runnerBudgets().then((r) => {
      if (stale) return;
      if (!r.ok) setNote({ kind: 'refused', text: r.error.message });
      else {
        const step = feedStep(held.current.b, r.result, typedIn(held.current.draft, held.current.b));
        if (step === 'take') take(r.result);
        else if (step === 'say') {
          setNote({ kind: 'conflict', text: `${BUDGETS_FILE} was changed by another writer; the values typed here are kept. Read it again to see its values.` });
        }
      }
      setHandled(fileChange);
    });
    return () => {
      stale = true;
    };
  }, [fileChange, handled, busy, held, take, setNote]);
  return handled;
}

/**
 * The runner's budgets. `fileChange`: the number of the change feed's latest entry about the
 * budgets file. When it moves on while the panel is open, the file is read again and compared with the file the panel
 * holds: the same file, nothing (the entry was this window's own write, or a change
 * already read); another file, its values are shown (with nothing typed), or the panel says another writer changed it
 * (with values typed, which are kept). `data-file-change` is the number of the entry the panel has finished with.
 */
/** The project the budgets belong to: its folder and the engine's project server that answered, for their provenance. */
export interface BudgetsProject {
  readonly folder: string;
  readonly engine: { readonly name: string; readonly version: string } | null;
}

export function BudgetsPanel({ onClose, fileChange = 0, project }: { onClose: () => void; fileChange?: number; project: BudgetsProject }) {
  const [note, setNote] = useState<Note | null>(null);
  const [busy, setBusy] = useState(false);
  const h = useHeldBudgets(setNote);
  const { b, draft } = h;
  const handled = useFeedEntry(fileChange, busy, h, setNote);
  const panelRef = useRef<HTMLElement>(null);
  const noteRef = useRef<HTMLParagraphElement>(null);
  // a button that went with a note (Undo anyway, Keep it, Read again) leaves the focus nowhere: it goes to the note, or
  // to the panel, so Escape and Tab still work from the keyboard
  useEffect(() => {
    if (document.activeElement && document.activeElement !== document.body) return;
    (noteRef.current ?? panelRef.current)?.focus();
  }, [note, busy]);
  const answered = (r: Awaited<ReturnType<typeof undoRunnerBudgets>>, undo: boolean) => {
    setBusy(false);
    if (!r.ok) {
      setNote({ kind: 'refused', text: r.error.message });
      return;
    }
    const o = r.result;
    if (o.kind === 'written') h.take(o.budgets);
    else if (o.kind === 'conflict') h.setB(o.budgets);
    setNote(outcomeNote(o, undo));
  };
  const save = async () => {
    if (!b) return;
    setBusy(true);
    answered(await setRunnerBudgets(changesOf(b, draft), b.hash, b.needsReplace), false);
  };
  const undo = async (force: boolean) => {
    setBusy(true);
    answered(await undoRunnerBudgets(force), true);
  };
  const changed = Object.keys(changesOf(b, draft)).length > 0;
  return (
    <section
      className="rv-budgets"
      aria-label="Runner budgets"
      data-file-change={handled}
      ref={panelRef}
      tabIndex={-1}
      onClick={openMember}
      onKeyDown={(e) => {
        if (e.key === 'Escape') {
          e.stopPropagation();
          onClose();
        }
      }}
    >
      <h2 className="rv-block-title sr-only">Runner budgets</h2>
      <BudgetsFile b={b} />
      {draft && b && <BudgetFields b={b} draft={draft} onChange={h.setDraft} project={project} />}
      {note && <BudgetsNote note={note} noteRef={noteRef} />}
      <div className="rv-budgets-actions">
        <Button variant="primary" onPress={() => void save()} isDisabled={busy || !changed || !b} data-budgets="write">
          {b?.needsReplace ? 'Replace the file' : 'Write'}
        </Button>
        {note?.kind === 'conflict' && <Button onPress={() => void h.load().then(() => setNote(null))}>Read again</Button>}
        <UndoButtons note={note} canUndo={!!b?.undo} busy={busy} undo={(force) => void undo(force)} keep={() => setNote(null)} />
        <Button variant="ghost" onPress={onClose}>
          Close
        </Button>
      </div>
    </section>
  );
}

function BudgetsNote({ note, noteRef }: { note: Note; noteRef: RefObject<HTMLParagraphElement | null> }) {
  const done = note.kind === 'done';
  return (
    <p ref={noteRef} tabIndex={-1} className={done ? 'rv-why' : 'rv-why rv-why--failed'} role={done ? 'status' : 'alert'} data-words={done ? 'data' : 'exception'} data-note={note.kind}>
      {!done && <StateMark state="failed" label="Not written" />} {note.text}
    </p>
  );
}

function UndoButtons({ note, canUndo, busy, undo, keep }: { note: Note | null; canUndo: boolean; busy: boolean; undo: (force: boolean) => void; keep: () => void }) {
  if (note?.kind === 'undo-conflict') {
    return (
      <>
        <Button onPress={() => undo(true)} isDisabled={busy}>
          Undo anyway
        </Button>
        <Button variant="ghost" onPress={keep}>
          Keep it
        </Button>
      </>
    );
  }
  return canUndo ? (
    <Button onPress={() => undo(false)} isDisabled={busy} data-budgets="undo">
      Undo the write
    </Button>
  ) : null;
}

/** The file's path, whether it exists, why the runner would refuse it, and what the running runner started with. */
function BudgetsFile({ b }: { b: RunnerBudgets | null }) {
  const inUse = b?.inUse;
  const differs = b && inUse ? BUDGET_KEYS.filter((k) => b.values[k] !== undefined && inUse.values[k] !== b.values[k]) : [];
  return (
    <>
      <p className="rv-budgets-file" data-words="data">
        {b ? b.path : '.rcfd/runner-config.json'}
        {b && !b.exists && <Quiet>{' · no file: the runner uses its defaults'}</Quiet>}
      </p>
      {b?.problem && (
        <p className="rv-why rv-why--failed" role="alert" data-words="exception">
          {`The runner would refuse this file: ${b.problem}`}
        </p>
      )}
      {inUse && differs.length > 0 && (
        <p className="rv-why" data-words="exception" data-differs={differs.join(',')}>
          {`The runner running since ${clock(inUse.started)} started with other values of ${differs.join(', ')}; it reads the file when it starts again.`}
        </p>
      )}
    </>
  );
}

function BudgetFields({ b, draft, onChange, project }: { b: RunnerBudgets; draft: Draft; onChange: (d: Draft) => void; project: BudgetsProject }) {
  const { folder, engine } = project;
  return (
    <div className="rv-budgets-fields">
      {BUDGET_KEYS.map((k) => (
        <NumberField
          key={k}
          // the key's name opens its number's provenance, the field by Ctrl+I (the number in use after it)
          data-provenance={`budget:${k} budget-in-use:${k}`}
          label={
            <span data-words="data">
              <Traced pkey={`budget:${k}`} subject={() => ({ kind: 'project', source: budgetValue({ folder, engine, key: k, path: b.path, hash: b.hash, exists: b.exists, inFile: b.values[k], typed: draft[k] }) })}>
                {k}
              </Traced>
            </span>
          }
          aria-label={k}
          value={draft[k]}
          onChange={(v) => onChange({ ...draft, [k]: v })}
          minValue={BUDGET_KIND[k] === 'positive' ? 1 : 0}
          step={BUDGET_KIND[k] === 'real' ? 0.5 : 1}
          formatOptions={{ useGrouping: false, maximumFractionDigits: BUDGET_KIND[k] === 'real' ? 6 : 0 }}
          description={
            <>
              {kindWords[BUDGET_KIND[k]]}
              {b.inUse?.values[k] !== undefined && (
                <>
                  {'; in use '}
                  <span data-words="data">
                    <InUse b={b} k={k} project={project} />
                  </span>
                </>
              )}
              {'; empty: the runner’s default'}
            </>
          }
          className="rv-budget"
        />
      ))}
    </div>
  );
}

/** A budget the running runner uses, with its provenance (the runner's own record of it). */
function InUse({ b, k, project }: { b: RunnerBudgets; k: BudgetKey; project: BudgetsProject }) {
  const inUse = b.inUse;
  const value = inUse?.values[k];
  if (!inUse || value === undefined) return null;
  return (
    <Traced pkey={`budget-in-use:${k}`} subject={() => ({ kind: 'project', source: budgetInUse({ ...project, key: k, value, source: inUse.source, started: inUse.started }) })}>
      {value}
    </Traced>
  );
}
