// The run list and run state: the
// runs table of DESIGN.md (case and run, state pictogram and word, result; sortable, filtered by text and state;
// selection pulls one run forward and fades the others by colour, never a failure) and, beside it, the selected run's
// numbers and the state changes the runner recorded.
//
// Everything shown is the engine's answer as the main process pushes it on the project port (list_runs and run_status
// through the engine's project server;../project/door.ts): the runner owns the runs and the page keeps nothing of
// them but the selection, the sort and the filter.
import { useMemo, useState, type ReactNode } from 'react';
import type { ProjectView } from '../../shared/project.js';
import { Button, Cell, Column, Dash, EmptyMark, IconButton, Quiet, Row, Select, StateMark, StatePictogram, Table, TableBody, TableHeader, TextField, markWord } from '../ui/index.js';
import type { MarkState } from '../ui/index.js';
import { dateTime } from '../project/format.js';
import { projectActions } from '../project/door.js';
import {
  caseName,
  clock,
  filterRows,
  plain,
  result,
  runRows,
  shownState,
  sortRows,
  stateCounts,
  timeIsQuiet,
  timeNote,
  timeText,
  unknownWord,
  type RunRow,
  type Sort,
  type StateFilter,
} from './model.js';
import { pendingByRun, requestWords, withStartedRuns } from './control-model.js';
import { RunBar, SelectedRunControls } from './RunControls.js';
import type { RunRequest } from '../../shared/project.js';
import { Provenance, reportValue, statusValue } from '../provenance/index.js';
import { BUDGETS_FILE, BudgetsButton, BudgetsPanel, ResidualValue, residualColumns } from './RunExtras.js';
import { HowItRanTools } from './HowItRan.js';
import { SiteBadge } from './Sites.js';
import type { RunSite } from '../../shared/sites.js';
import { isOneOf } from '../../shared/json.js';
import './runs.css';

/** The order of the state filter's options. */
const FILTER_STATES: readonly MarkState[] = ['running', 'paused', 'queued', 'failed', 'cancelled', 'converged', 'finished'];

interface RunsViewProps {
  view: ProjectView;
  /** The selected run (kept by the project view, so it survives a switch of tab). */
  selected: string | null;
  onSelect: (id: string | null) => void;
  /** Opens the run workspace on the selected run (absent: no such button). */
  onOpenWorkspace?: (() => void) | undefined;
}

/** Every value of the state filter. */
const STATE_FILTERS: readonly StateFilter[] = ['all', ...FILTER_STATES, 'other'];
/** The sortable columns. */
const SORT_COLUMNS: readonly Sort['column'][] = ['case', 'state', 'result'];

/** The filter by text and by state, and the sort, of the runs table. */
function useTableState(all: readonly RunRow[]) {
  const [filter, setFilter] = useState('');
  const [stateFilter, setStateFilter] = useState<StateFilter>('all');
  const [sort, setSort] = useState<Sort>({ column: 'case', direction: 'ascending' });
  const rows = useMemo(() => sortRows(filterRows(all, filter, stateFilter), sort), [all, filter, stateFilter, sort]);
  const clear = () => {
    setFilter('');
    setStateFilter('all');
  };
  return { filter, setFilter, stateFilter, setStateFilter, sort, setSort, rows, clear, filtered: filter.trim() !== '' || stateFilter !== 'all' };
}

export function RunsView({ view, selected, onSelect, onOpenWorkspace }: RunsViewProps) {
  // A run this window started shows at once, from start_run's answer, until the list holds its record
  const items = useMemo(() => withStartedRuns(view.runs.items, view.runRequests), [view.runs.items, view.runRequests]);
  const all = useMemo(() => runRows(items, view.runDetails, view.runDetailErrors), [items, view.runDetails, view.runDetailErrors]);
  const table = useTableState(all);
  const picked = selected === null ? null : (all.find((r) => r.id === selected) ?? null);
  const [budgetsOpen, setBudgetsOpen] = useState(false);
  // The feed's latest change of the budgets file (by Claude Code, the CLI or another window)
  const budgetsChange = view.changes.find((c) => c.path === BUDGETS_FILE)?.n ?? 0;
  return (
    <div className="rv">
      <section className="rv-list" aria-labelledby="rv-title">
        <RunBar view={view} onStarted={onSelect} lead={<BudgetsButton open={budgetsOpen} onChange={setBudgetsOpen} />} />
        {budgetsOpen && <BudgetsPanel onClose={() => setBudgetsOpen(false)} fileChange={budgetsChange} project={view} />}
        <RunsTools view={view} all={all} table={table} />
        <RunsBody view={view} all={all} table={table} selected={selected} onSelect={onSelect} />
        <SkippedRuns view={view} />
      </section>
      <SelectedRun row={picked} selected={selected} onClear={() => onSelect(null)} view={view} onSelect={onSelect} onOpenWorkspace={onOpenWorkspace} />
    </div>
  );
}

type Table = ReturnType<typeof useTableState>;

function RunsTools({ view, all, table }: { view: ProjectView; all: readonly RunRow[]; table: Table }) {
  const counts = useMemo(() => stateCounts(all), [all]);
  const other = counts.get('other');
  const options = [
    { id: 'all', label: `All states, ${all.length}` },
    ...FILTER_STATES.map((s) => ({ id: s, label: `${markWord(s)}, ${counts.get(s) ?? 0}`, lead: <StatePictogram state={s} /> })),
    ...(other !== undefined ? [{ id: 'other', label: `Other, ${other}` }] : []),
  ];
  return (
    <div className="rv-tools">
      <h1 id="rv-title" className="rv-title sr-only">
        Runs <span className="rv-total" data-words="data">{view.runs.total}</span>
      </h1>
      <TextField aria-label="Filter runs by case or run id" placeholder="Filter" value={table.filter} onChange={table.setFilter} className="rv-filter" />
      <Select
        aria-label="Run state"
        options={options}
        selected={table.stateFilter}
        onChange={(k) => {
          if (isOneOf(STATE_FILTERS, k)) table.setStateFilter(k);
        }}
        className="rv-state"
      />
      {/* A filter's count is shown; the time of the reading is said to readers */}
      <span className="rv-read">
        {table.filtered ? <span data-words="data">{`${table.rows.length} of ${all.length} shown`}</span> : ''}
        <Quiet>{` · read ${clock(view.readAt)}`}</Quiet>
      </span>
    </div>
  );
}

function RunsBody(p: { view: ProjectView; all: readonly RunRow[]; table: Table; selected: string | null; onSelect: (id: string | null) => void }) {
  const { view } = p;
  if (view.runs.error !== null) {
    return (
      <div className="rv-error" role="alert" data-words="exception">
        <StateMark state="failed" label="Failed to list the runs" />
        <span>{view.runs.error}</span>
        <Button onPress={projectActions.refresh}>Read again</Button>
      </div>
    );
  }
  if (p.all.length === 0) {
    return (
      <EmptyMark
        className="rv-empty"
        text="No runs yet. A run solves one case and keeps its results in runs/; the runner owns it, so closing the Studio never stops it without asking. Choose a case above and Run it, or Queue it with a priority. Claude Code (start_run) and the CLI (rcfd-runner start) start the same runs; theirs appear here as they start."
      />
    );
  }
  return <RunsTable {...p} />;
}

function RunsTable({ view, all, table, selected, onSelect }: { view: ProjectView; all: readonly RunRow[]; table: Table; selected: string | null; onSelect: (id: string | null) => void }) {
  const pending = useMemo(() => pendingByRun(view.runRequests), [view.runRequests]);
  // The latest residuals of the engine's equations u and p, when some run has them
  const resCols = useMemo(() => residualColumns(all), [all]);
  return (
    <div
      className="rv-scroll"
      onKeyDownCapture={(e) => {
        // Escape clears the selection; the table itself does not (disallowEmptySelection, so that Space selects and
        // never toggles the selected run off), and React Aria stops the key's propagation, hence the capture phase
        if (e.key === 'Escape' && selected !== null) onSelect(null);
      }}
    >
      <Table
        aria-label={`Runs of ${view.info?.name ?? view.folder}`}
        className="rv-table"
        selectionMode="single"
        selectionBehavior="replace"
        disallowEmptySelection
        selectedKeys={selected === null ? [] : [selected]}
        onSelectionChange={(keys) => {
          if (keys === 'all') return;
          const k = [...keys][0];
          onSelect(k === undefined ? null : String(k));
        }}
        sortDescriptor={table.sort}
        onSortChange={(d) => {
          if (isOneOf(SORT_COLUMNS, d.column)) table.setSort({ column: d.column, direction: d.direction });
        }}
      >
        <TableHeader>
          <Column id="case" isRowHeader allowsSorting className="rv-col-case">
            Case and run
          </Column>
          <Column id="state" allowsSorting className="rv-col-state">
            State
          </Column>
          <Column id="result" allowsSorting className="rv-col-result">
            Result
          </Column>
          {resCols.map((k) => (
            <Column key={k} id={`res-${k}`} className="rv-col-res" textValue={`Last residual of ${k}`}>
              <span className="sr-only">Last residual of </span>
              <span data-words="data">{k}</span>
            </Column>
          ))}
        </TableHeader>
        <TableBody
          items={table.rows}
          dependencies={[selected, view.runDetails, view.runRequests, resCols, view.runSites]}
          renderEmptyState={() => (
            <div className="rv-nomatch" data-words="exception">
              <p>No run matches this filter.</p>
              <Button variant="ghost" onPress={table.clear}>
                Clear the filter
              </Button>
            </div>
          )}
        >
          {(r) => <RunTableRow row={r} faded={selected !== null && r.id !== selected} pending={pending.get(r.id) ?? null} resCols={resCols} site={view.runSites?.[r.id]} />}
        </TableBody>
      </Table>
    </div>
  );
}

function SkippedRuns({ view }: { view: ProjectView }) {
  if (view.skippedRuns.length === 0) return null;
  return (
    <ul className="rv-skipped" data-words="exception">
      {view.skippedRuns.map((s) => (
        <li key={s.path}>
          <StateMark state="failed" label="Failed to read" />
          <span className="rv-file">{s.path}</span>
          <span>{s.message}</span>
        </li>
      ))}
    </ul>
  );
}

function StateCell({ row, faded }: { row: RunRow; faded: boolean }) {
  const s = shownState(row);
  return (
    <span data-words={row.state === 'failed' ? 'exception' : 'chrome'}>
      {s ? <StateMark state={s} faded={faded} quiet /> : <span className="ui-state rv-state-word">{unknownWord(row.state)}</span>}
    </span>
  );
}

function RunTableRow({ row, faded, pending, resCols, site }: { row: RunRow; faded: boolean; pending: RunRequest | null; resCols: readonly string[]; site?: RunSite | undefined }) {
  const r = result(row);
  const failed = row.state === 'failed';
  return (
    <Row id={row.id} textValue={`${caseName(row.case)} ${row.id}`} failed={failed} faded={faded} className="rv-row">
      <Cell className="rv-cell-case">
        <span className="rv-case" data-run={row.id} data-state={row.state} data-words="data">
          {caseName(row.case) || 'case not recorded'}
        </span>
        <span className="rv-id" data-words="data">
          {row.id}
          {/* A remote run's site and link state, on the id's line */}
          <SiteBadge site={site} />
        </span>
      </Cell>
      <Cell className="rv-cell-state">
        <StateCell row={row} faded={faded} />
      </Cell>
      <Cell className="rv-cell-result">
        <span className="rv-head" data-step={row.step} data-words="data">
          {row.state === 'queued' || row.step === 0 ? (
            r.head
          ) : (
            // not a tab stop (the rows take the arrow keys); a click, or Ctrl+I on the focused row, opens it
            <Provenance
              tabStop={false}
              subject={{ kind: 'number', source: statusValue({ run: row.id, quantity: row.detail?.steady === true ? 'iterations' : 'steps', shown: r.head, value: row.step, unit: STEP_UNIT }) }}
            >
              {r.head}
            </Provenance>
          )}
        </span>
        {/* A failure's or a stop's note is shown; a normal state's note is said to readers and in the tooltip */}
        {failed || row.state === 'cancelled' ? (
          <span className={failed ? 'rv-note rv-note--failed' : 'rv-note'} data-words="exception">
            {r.note}
          </span>
        ) : (
          <Quiet>{` ${r.note}`}</Quiet>
        )}
        {pending && (
          // What this window asked of the runner and has not seen it do yet (the state cell stays the runner's)
          <span className="rc-pending" data-request-seq={pending.seq} data-answered-at={pending.answeredAt} data-slow={pending.slow ? 'true' : 'false'}>
            {requestWords(pending)}
          </span>
        )}
      </Cell>
      {resCols.map((k) => (
        <Cell key={k} className="rv-cell-res">
          <ResidualValue row={row} equation={k} />
        </Cell>
      ))}
    </Row>
  );
}

// ---- the selected run

function Num({ caption, children, word, wide, named }: { caption: string; children: ReactNode; word?: boolean; wide?: boolean; named?: boolean }) {
  return (
    <div className={`rv-num${wide ? ' rv-num--wide' : ''}`}>
      <dt data-words={named ? 'data' : undefined}>{caption}</dt>
      <dd className={word ? 'rv-num-word' : undefined} data-words={word ? 'chrome' : 'data'}>
        {children}
      </dd>
    </div>
  );
}

/** Whether an RFC 3339 time is today, local time (then the clock alone says it). */
const sameDay = (iso: string): boolean => new Date(iso).toDateString() === new Date().toDateString();

/** Report values: six significant figures on screen, the engine's full value on hover. */
const report = (v: number): string => {
  const s = v.toPrecision(6);
  return s.includes('e') ? s : String(Number(s));
};

const READING = 'Reading the run’s status…';
const isEnded = (row: RunRow): boolean => row.state === 'finished' || row.state === 'failed' || row.state === 'cancelled';

function NoRunSelected({ selected, onClear }: { selected: string | null; onClear: () => void }) {
  return (
    <aside className="rv-run rv-run--none" aria-labelledby="rv-run-title">
      {/* Nothing selected is the normal state and says nothing; a selected run that is gone speaks */}
      <h2 id="rv-run-title" className={selected === null ? 'rv-run-title sr-only' : 'rv-run-title'} data-words={selected === null ? undefined : 'exception'}>
        {selected === null ? 'No run selected' : 'The selected run is gone'}
      </h2>
      {selected === null ? (
        <EmptyMark text="Select a run in the table (arrow keys and Space, or a click) to bring it forward: its numbers, why it is in its state and the state changes the runner recorded. Escape clears the selection." />
      ) : (
        <>
          <p className="rv-empty-line" data-words="exception">
            {`${selected} is no longer in the project folder: it was removed or renamed outside the Studio.`}
          </p>
          <Button onPress={onClear}>Clear the selection</Button>
        </>
      )}
    </aside>
  );
}

function SelectedRun({
  row,
  selected,
  onClear,
  view,
  onSelect,
  onOpenWorkspace,
}: {
  row: RunRow | null;
  selected: string | null;
  onClear: () => void;
  view: ProjectView;
  onSelect: (id: string | null) => void;
  onOpenWorkspace?: (() => void) | undefined;
}) {
  if (row === null) return <NoRunSelected selected={selected} onClear={onClear} />;
  return (
    <aside className="rv-run" aria-labelledby="rv-run-title" data-run={row.id}>
      <RunHead row={row} site={view.runSites?.[row.id]} onClear={onClear} />
      {onOpenWorkspace && (
        <div className="rv-open-workspace">
          <Button onPress={onOpenWorkspace}>Open in workspace</Button>
        </div>
      )}
      {row.detailError !== null && (
        <div className="rv-error" role="alert" data-words="exception">
          <StateMark state="failed" label="Failed to read the run’s status" />
          <span>{row.detailError}</span>
          <Button onPress={projectActions.refresh}>Read again</Button>
        </div>
      )}
      <SelectedRunControls view={view} row={row} onStarted={onSelect} />
      {/* Log and events, the report and How this ran: one row of icons */}
      <HowItRanTools row={row} />
      <RunGrid row={row} />
      <WhySection row={row} />
      <HistorySection row={row} />
      <RunSource row={row} />
    </aside>
  );
}

function RunHead({ row, site, onClear }: { row: RunRow; site: RunSite | undefined; onClear: () => void }) {
  return (
    <header className="rv-run-head">
      <h2 id="rv-run-title" className="rv-run-title" data-words="data">
        {caseName(row.case) || 'case not recorded'}
      </h2>
      <RunState row={row} />
      <span className="rv-id" data-words="data">
        <Provenance runOpener subject={{ kind: 'run', run: row.id }}>
          {row.id}
        </Provenance>
      </span>
      <SiteBadge site={site} />
      <IconButton variant="ghost" icon="close" label="Clear selection" onPress={onClear} className="rv-clear" />
    </header>
  );
}

function RunState({ row }: { row: RunRow }) {
  const s = shownState(row);
  return <span data-words={row.state === 'failed' ? 'exception' : 'chrome'}>{s ? <StateMark state={s} quiet /> : <span className="ui-state">{unknownWord(row.state)}</span>}</span>;
}

/** The selected run's numbers, and the report values of its case. */
function RunGrid({ row }: { row: RunRow }) {
  const d = row.detail;
  const reports = Object.entries(row.metrics);
  return (
    <>
      <dl className="rv-grid" aria-label={`Numbers of ${row.id}`}>
        <Num caption={d?.steady === true ? 'Iterations' : 'Steps'}>
          <Provenance subject={{ kind: 'number', source: statusValue({ run: row.id, quantity: d?.steady === true ? 'iterations' : 'steps', shown: String(row.step), value: row.step, unit: STEP_UNIT }) }}>
            {row.step}
          </Provenance>
        </Num>
        {/* The unit run_status names; the caption kept its s before the engine named one */}
        <Num caption={`Time, ${d?.timeUnit ?? 's'}`} word={timeNote(row) !== null}>
          <TimeValue row={row} />
        </Num>
        <Num caption="Solver time, s" word={d?.finish?.elapsed == null}>
          <SolverTime row={row} />
        </Num>
        <Num caption="Solver process" word={d?.pid == null}>
          <SolverProcess row={row} />
        </Num>
        <Num caption="Exit code" word={d?.exitCode == null}>
          <ExitCode row={row} />
        </Num>
        <Num caption="Updated" word>
          <span data-words="data">{d ? updatedText(d.updated) : '…'}</span>
        </Num>
        {reports.map(([k, v]) => (
          <Num key={k} caption={k} named>
            <span title={String(v)}>
              <Provenance subject={{ kind: 'number', source: reportValue({ run: row.id, name: k, shown: report(v), value: v }) }}>{report(v)}</Provenance>
            </span>
          </Num>
        ))}
      </dl>
      <ReportCaption count={reports.length} />
    </>
  );
}

/** A known miss stays visible: the engine gives the report values no unit; where they come from is said to readers. */
function ReportCaption({ count }: { count: number }) {
  if (count === 0) return null;
  return (
    <p className="rv-caption" data-words="exception">
      <Quiet>{count === 1 ? 'The report value' : 'The report values'} of the case, as the runner recorded them in metrics.json; </Quiet>
      No unit from the engine.
    </p>
  );
}

const STEP_UNIT = { why: 'a count of the solver’s steps, status.json step' } as const;

function SolverProcess({ row }: { row: RunRow }) {
  const d = row.detail;
  if (d?.pid == null) return d ? <Dash words="none" /> : '…';
  return (
    <Provenance subject={{ kind: 'number', source: statusValue({ run: row.id, quantity: 'solver process', shown: String(d.pid), value: d.pid, unit: { why: 'a process id, status.json pid' } }) }}>
      {d.pid}
    </Provenance>
  );
}

function ExitCode({ row }: { row: RunRow }) {
  const d = row.detail;
  if (d?.exitCode == null) return <Dash words={isEnded(row) ? 'none' : 'not ended'} />;
  return (
    <Provenance subject={{ kind: 'number', source: statusValue({ run: row.id, quantity: 'exit code', shown: String(d.exitCode), value: d.exitCode, unit: { why: 'the solver’s exit code, status.json exit_code' } }) }}>
      {d.exitCode}
    </Provenance>
  );
}

const updatedText = (iso: string): string => (sameDay(iso) ? clock(iso) : dateTime(iso));

function TimeValue({ row }: { row: RunRow }) {
  const note = timeNote(row);
  if (timeIsQuiet(note)) return <Dash words={timeText(row)} />;
  if (note !== null) return <span data-words="exception">{timeText(row)}</span>;
  return <Provenance subject={{ kind: 'number', source: statusValue({ run: row.id, quantity: 'time', shown: timeText(row), value: row.time, unit: 'time' }) }}>{timeText(row)}</Provenance>;
}

function SolverTime({ row }: { row: RunRow }) {
  const elapsed = row.detail?.finish?.elapsed;
  if (elapsed != null) {
    return (
      <Provenance
        subject={{
          kind: 'number',
          source: statusValue({
            run: row.id,
            quantity: 'solver time',
            shown: plain(elapsed, 2),
            value: elapsed,
            unit: { unit: 's', from: 'the key elapsed_s of the solver’s finish event' },
            file: `runs/${row.id}/events.jsonl`,
            readBy: 'run_status (rcfd-mcp, read-only), the solver’s finish event',
          }),
        }}
      >
        {plain(elapsed, 2)}
      </Provenance>
    );
  }
  return isEnded(row) ? <span data-words="exception">not reported</span> : <Dash words="not finished" />;
}

function whyTitle(row: RunRow): string {
  if (isEnded(row)) return 'Why it ended';
  if (row.state === 'queued') return 'Why it is waiting';
  const s = shownState(row);
  return `Why it is ${s ? markWord(s).toLowerCase() : row.state}`;
}

function WhySection({ row }: { row: RunRow }) {
  const d = row.detail;
  const failed = row.state === 'failed';
  return (
    <section className="rv-block" aria-labelledby="rv-why">
      <h3 id="rv-why" className="rv-block-title sr-only">
        {whyTitle(row)}
      </h3>
      {/* The runner's reason is data and stays; the Studio's own words for a normal state are said to readers */}
      {d?.reason || failed ? (
        <p className={failed ? 'rv-why rv-why--failed' : 'rv-why'} data-words={failed ? 'exception' : 'data'}>
          {d?.reason ?? (d ? 'The runner recorded no reason.' : READING)}
        </p>
      ) : (
        <Quiet>{d ? (row.state === 'running' ? 'Launched by the runner; the solver is working.' : 'The runner recorded no reason.') : READING}</Quiet>
      )}
    </section>
  );
}

function HistorySection({ row }: { row: RunRow }) {
  const d = row.detail;
  return (
    <section className="rv-block" aria-labelledby="rv-history">
      <h3 id="rv-history" className="rv-block-title sr-only">
        State changes the runner recorded
      </h3>
      {d && d.history.length > 0 ? (
        <ol className="rv-history" data-words="data">
          {d.history.map((h, i) => (
            <li key={`${h.t}-${i}`}>
              <time dateTime={h.t}>{clock(h.t)}</time>
              <span className="rv-history-to">{h.from === null ? `created ${h.to}` : `${h.from} to ${h.to}`}</span>
              {h.reason && <span className="rv-history-why">{h.reason}</span>}
            </li>
          ))}
        </ol>
      ) : (
        <Quiet>{d ? 'None among the run’s last events.' : 'Reading the run’s events…'}</Quiet>
      )}
    </section>
  );
}

/** Where the numbers come from is said to readers and one step away in the provenance. */
function RunSource({ row }: { row: RunRow }) {
  const d = row.detail;
  return (
    <p className="rv-source sr-only">
      Created <span data-words="data">{dateTime(row.created)}</span>
      {d ? (
        <>
          , solver <span data-words="data">{d.solverVersion}</span>. Read through the engine (run_status of runs/<span data-words="data">{row.id}</span>) at{' '}
          <span data-words="data">{clock(d.readAt)}</span>.
        </>
      ) : (
        '.'
      )}
    </p>
  );
}
