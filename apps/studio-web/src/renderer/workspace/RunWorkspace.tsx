// The run workspace (F-810; DESIGN.md Layout and Run bands, the Studio's signature surface; the prototype's
// RunWorkspace for layout and behaviour): the project's runs on the left, the selected run's field in the centre, and
// the time panel below, where every run is one band on a shared axis and one scrubber line moves the field, the
// residual cursor, the monitor readout and the snapshot counter of the selected run together.
//
// Everything shown is the engine's: the runs from the project state (list_runs and run_status through the project
// door), the field through the data door (the run's store, runs/<id>/fields, route local), the residual and monitor
// histories through the run door (read_residuals of the project server). The scrubber stops only at the run's
// snapshots, and the residual and monitor values shown at a stop are the engine's samples at that snapshot's step,
// never interpolated (G3). The workspace keeps only display state: the selection, the stop, Follow live (G12).
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { ListBox, ListBoxItem } from 'react-aria-components';
import type { StoreInfo, StoreRef } from '../../shared/data.js';
import type { ProjectView } from '../../shared/project.js';
import type { RunSeries } from '../../shared/run.js';
import { openStore, cancelLoads } from '../data/door.js';
import { FieldViewport } from '../field/FieldViewport.js';
import { badEndMark, badEndWhy, caseName, runRows, shownState, unknownWord, type RunRow } from '../runs/model.js';
import { SiteBadge } from '../runs/Sites.js';
import type { RunSite } from '../../shared/sites.js';
import { EmptyMark, Quiet, Select, StateMark, StatePictogram } from '../ui/index.js';
import { runSeries, runValuesAt } from './door.js';
import { bandOf, defaultField, lastStep, liveRun, playWait, positionsOf, sampleAt, sharedAxis, storePath, type PlaySpeed, type Position } from './model.js';
import { TimePanel, type CursorValue } from './TimePanel.js';
import { CompareControls, CompareFields, CompareMetrics, useComparison, type CompareState } from './Compare.js';
import { Provenance, countValue, counterValue, statusValue } from '../provenance/index.js';
import { READ_RESIDUALS, STORE_READER } from '../provenance/sources.js';
import { useWorkWhile, WorkProgress } from '../work/WorkProgress.js';
import { fmtCount, fmtGlance } from '../../shared/glance.js';
import { SlotSteps, SlotValue } from '../ui/slots.js';
import { RunId } from '../ui/RunId.js';
import { REDUCED_PLAY_MS, usePrefersReducedMotion } from '../ui/motion.js';
import './workspace.css';

/** F-832: the scope of the workspace's own works (opening a run) in the work tracker. */
const WORK_SCOPE = 'workspace';

export interface RunWorkspaceProps {
  readonly view: ProjectView;
  /** The selected run, shared with the Runs view (kept by the project view). */
  readonly selected: string | null;
  readonly onSelect: (id: string | null) => void;
  /** F-815: the palette's Compare runs (the run to compare with the selected one; `n` changes on every request). */
  readonly compareRequest?: { readonly run: string; readonly n: number } | null;
}

/** F-816: the workspace's readers-only heading: the run shown, and in compare mode the run it is compared with. */
export function workspaceHeading(run: string | null, other: string | null): string {
  if (run === null) return 'Run workspace';
  return other === null ? `Run workspace: ${run}` : `Compare: ${run} with ${other}`;
}

const ACTIVE = new Set(['queued', 'running', 'paused']);

/**
 * ADR 0801 Addendum 22: Play's speed of each run (by project folder and run id), for as long as the Studio runs; a run
 * not in it plays at 1x.
 */
const playSpeeds = new Map<string, PlaySpeed>();

/** How soon a running run's store is opened again after the last open answered (Follow live sees new snapshots). */
export const LIVE_STORE_MS = 250;

/** ADR 1545: numbers the reads below: the canvas can hold two workspaces of one run, and each cancels only its own. */
let storeReads = 0;

/**
 * The store of a run: opened again whenever the runner reports a new step of an active run (a live store grows), and
 * while the run is running every LIVE_STORE_MS after the last open answered (the run list is read once a second).
 */
function useStore(folder: string, row: RunRow | null): { ref: StoreRef | null; info: StoreInfo | null; error: string | null } {
  const [got, setGot] = useState<{ run: string; info: StoreInfo | null; error: string | null } | null>(null);
  const [tick, setTick] = useState(0);
  const ref = useMemo<StoreRef | null>(() => (row ? { route: 'local', path: storePath(folder, row.id) } : null), [folder, row?.id]);
  const live = row ? `${row.state}/${row.step}` : '';
  const running = row?.state === 'running';
  useEffect(() => {
    if (!row || !ref || row.state === 'queued') return;
    let alive = true;
    let again: ReturnType<typeof setTimeout> | undefined;
    const tag = `ws-store-${++storeReads}`;
    void openStore(ref, { tag }).then((r) => {
      if (!alive) return;
      setGot((g) => {
        // the same store as before (no new snapshot): keep it, so nothing below renders again
        const same = g && g.run === row.id && g.info && r.ok && g.info.meshHash === r.result.meshHash && g.info.snapshots.length === r.result.snapshots.length;
        return same ? g : { run: row.id, info: r.ok ? r.result : null, error: r.ok ? null : r.error.message };
      });
      if (running) again = setTimeout(() => setTick((n) => n + 1), LIVE_STORE_MS);
    });
    return () => {
      alive = false;
      clearTimeout(again);
      void cancelLoads(tag);
    };
    // the run is named by its id; `live` changes with its state and step, `tick` while it runs
  }, [ref, row?.id, live, tick, running]);
  const own = got && row && got.run === row.id ? got : null;
  return { ref, info: own?.info ?? null, error: own?.error ?? null };
}

/** The run's residual and monitor histories: read again whenever the runner reports a new step of an active run. */
function useSeries(row: RunRow | null): { series: RunSeries | null; error: string | null; version: number } {
  const [got, setGot] = useState<{ run: string; series: RunSeries | null; error: string | null; version: number } | null>(null);
  const live = row ? `${row.state}/${row.step}` : '';
  useEffect(() => {
    if (!row || row.state === 'queued') return;
    let alive = true;
    void runSeries(row.id).then((r) => {
      if (!alive) return;
      setGot((g) => {
        const version = (g?.version ?? 0) + 1;
        // a failed read keeps what was read before for this run, with the reason
        if (!r.ok) return { run: row.id, series: g && g.run === row.id ? g.series : null, error: r.error.message, version };
        return { run: row.id, series: r.result, error: null, version };
      });
    });
    return () => {
      alive = false;
    };
    // the run is named by its id; `live` changes with its state and step
  }, [row?.id, live]);
  const own = got && row && got.run === row.id ? got : null;
  return { series: own?.series ?? null, error: own?.error ?? null, version: own?.version ?? 0 };
}

/**
 * The value of every series at the stop's step. A series the engine sent whole is looked up in what is held (exact);
 * when a series was decimated, or the step lies past what was read (a live run's store can be ahead of the last read
 * of its residuals), the engine is asked for that step (`read_residuals {since_step}`), latest stop wins.
 */
function useCursorValues(run: string | null, series: RunSeries | null, step: number | null): ReadonlyMap<string, CursorValue> {
  const [asked, setAsked] = useState<{ key: string; values: Readonly<Record<string, number>> | null; error: string | null } | null>(null);
  const past = (s: RunSeries['series'][number]): boolean => step !== null && (s.x.length === 0 || step > s.x[s.x.length - 1]!);
  const local = (s: RunSeries['series'][number]): boolean => !s.decimated && !past(s);
  const needEngine = !!series && series.series.some((s) => !local(s));
  const key = `${run}/${step}/${series?.readAt}`;
  useEffect(() => {
    if (!needEngine || run === null || step === null) return;
    let alive = true;
    const t = setTimeout(() => {
      void runValuesAt(run, step).then((r) => {
        if (alive) setAsked({ key, values: r.ok ? r.result.values : null, error: r.ok ? null : r.error.message });
      });
    }, 30);
    return () => {
      alive = false;
      clearTimeout(t);
    };
  }, [needEngine, run, step, key]);
  return useMemo(() => {
    const out = new Map<string, CursorValue>();
    if (!series || step === null) return out;
    for (const s of series.series) {
      if (local(s)) {
        const v = sampleAt(s.x, s.y, step);
        out.set(s.name, v === null ? { kind: 'none', step } : { kind: 'value', value: v, step });
      } else if (asked && asked.key === key) {
        const v = asked.values?.[s.name];
        out.set(s.name, asked.error !== null ? { kind: 'error', step, message: asked.error } : v === undefined ? { kind: 'none', step } : { kind: 'value', value: v, step });
      } else {
        out.set(s.name, { kind: 'reading', step });
      }
    }
    return out;
  }, [series, step, asked, key]);
}

export default function RunWorkspace({ view, selected, onSelect, compareRequest = null }: RunWorkspaceProps) {
  const rows = useMemo(() => runRows(view.runs.items, view.runDetails, view.runDetailErrors), [view.runs.items, view.runDetails, view.runDetailErrors]);
  const live = liveRun(rows, selected);
  // F-832: a cancelled first opening leaves nothing selected, and the workspace does not select again on its own
  const [autoSelect, setAutoSelect] = useState(true);
  useEffect(() => {
    if (selected !== null) setAutoSelect(true);
  }, [selected]);
  // with nothing selected the workspace brings forward the live run, else the newest run
  useEffect(() => {
    if (selected !== null || rows.length === 0 || !autoSelect) return;
    const newest = [...rows].sort((a, b) => (a.created < b.created ? 1 : -1))[0]!;
    onSelect(live ?? newest.id);
  }, [selected, rows, live, onSelect, autoSelect]);
  const row = rows.find((r) => r.id === selected) ?? null;
  const steady = row?.detail?.steady ?? null;
  const store = useStore(view.folder, row);
  const { series, error: seriesError, version } = useSeries(row);

  // F-832 (G21): opening a run (its store and its histories) is a work; Cancel goes back to the run selected before
  // (or to none), and the hooks' own clean-ups cancel the store's request through the data door and drop the histories
  const before = useRef<{ now: string | null; was: string | null }>({ now: selected, was: null });
  if (before.current.now !== selected) before.current = { now: selected, was: before.current.now };
  const opening = row !== null && row.state !== 'queued' && ((store.info === null && store.error === null) || (series === null && seriesError === null));
  useWorkWhile(
    opening,
    {
      kind: 'run.open',
      scope: WORK_SCOPE,
      label: `Opening run ${row?.id ?? ''}`,
      word: 'Opening run',
      onCancel: () => {
        const back = before.current.was;
        if (back !== null && back !== selected && rows.some((r) => r.id === back)) onSelect(back);
        else {
          setAutoSelect(false);
          onSelect(null);
        }
      },
    },
    row?.id ?? '',
  );
  const positions = useMemo(() => positionsOf(store.info, series, steady), [store.info, series, steady]);
  const running = row !== null && ACTIVE.has(row.state) && row.state !== 'queued';

  // the stop of the selected run, and Follow live (on when a running run is selected)
  const [stop, setStop] = useState<{ run: string | null; index: number }>({ run: null, index: 0 });
  const [follow, setFollow] = useState(false);
  const [playing, setPlaying] = useState(false);
  const last = positions.length - 1;
  // the user moved the line since the run was selected: its start (seen after the selection) no longer turns Follow on
  const moved = useRef(false);
  useEffect(() => {
    moved.current = false;
    setPlaying(false);
    // a new run: its latest stop (set below once its stops are known)
  }, [row?.id]);
  useEffect(() => {
    if (!moved.current) setFollow(row?.state === 'running');
  }, [row?.id, row?.state]);
  const index = stop.run === row?.id ? Math.max(0, Math.min(last, stop.index)) : Math.max(0, last);
  useEffect(() => {
    // a run's first stop is set once its stops are known (its newest snapshot), not before
    if (!row || last < 0) return;
    if (stop.run !== row.id || (follow && stop.index !== last)) setStop({ run: row.id, index: Math.max(0, last) });
  }, [row?.id, last, follow, stop.run, stop.index]);
  const position: Position | null = positions[index] ?? null;

  const moveTo = useCallback(
    (i: number, from: 'user' | 'play' = 'user') => {
      if (!row || last < 0) return;
      const k = Math.max(0, Math.min(last, Math.round(i)));
      setStop({ run: row.id, index: k });
      if (from === 'user') {
        moved.current = true;
        setPlaying(false);
        setFollow(row.state === 'running' && k === last);
      }
    },
    [row, last],
  );

  // Play (ADR 0801 Addendum 22): one stored snapshot per wall-clock second (PLAY_SNAPSHOT_MS from the move to it, and
  // never before its field is drawn); every PLAY_SAMPLE_MS for a run without fields; under reduced motion (F-816, G8) no
  // faster than one stop every REDUCED_PLAY_MS
  const drawnAt = useRef<{ run: string | undefined; snapshot: number } | null>(null);
  const [drawTick, setDrawTick] = useState(0);
  const snap = position?.snapshot ?? null;
  const reduceMotion = usePrefersReducedMotion();
  const steppedAt = useRef(0);
  const speedKey = `${view.folder}\u0000${row?.id ?? ''}`;
  const [speedTick, setSpeedTick] = useState(0);
  const speed: PlaySpeed = playSpeeds.get(speedKey) ?? 1;
  const onSpeed = useCallback(
    (s: PlaySpeed) => {
      playSpeeds.set(speedKey, s);
      setSpeedTick((n) => n + 1);
    },
    [speedKey],
  );
  useEffect(() => {
    if (!playing) return;
    if (index >= last) {
      setPlaying(false);
      return;
    }
    if (snap !== null && !(drawnAt.current?.run === row?.id && drawnAt.current?.snapshot === snap)) return; // its draw re-runs this
    const wait = playWait(snap !== null, performance.now() - steppedAt.current, reduceMotion, REDUCED_PLAY_MS, speed);
    const t = setTimeout(() => {
      steppedAt.current = performance.now();
      moveTo(index + 1, 'play');
    }, wait);
    return () => clearTimeout(t);
    // `speedTick`: a new speed takes effect at once (the wait is counted again from the move to the stop shown)
  }, [playing, index, last, snap, row?.id, moveTo, drawTick, reduceMotion, speed, speedTick]);

  // timing marks for P5 and P6 (scripts/measure-scrub.mjs): the stop asked for, and its field drawn
  useEffect(() => {
    if (position?.snapshot !== null && position?.snapshot !== undefined) performance.mark('rcfd:scrub:request', { detail: { run: row?.id, snapshot: position.snapshot, step: position.step } });
  }, [row?.id, position?.snapshot, position?.step]);
  // F-832: a field load the user cancelled leaves the picture shown before; the line goes back to that snapshot
  const onCancelled = useCallback(
    (shownSnapshot: number | null) => {
      if (!row || shownSnapshot === null) return;
      const k = positions.findIndex((p) => p.snapshot === shownSnapshot);
      if (k < 0) return;
      moved.current = true;
      setPlaying(false);
      setFollow(false);
      setStop({ run: row.id, index: k });
    },
    [row, positions],
  );
  const onDrawn = useCallback(
    (snapshot: number) => {
      drawnAt.current = { run: row?.id, snapshot };
      performance.mark('rcfd:scrub:drawn', { detail: { run: row?.id, snapshot } });
      setDrawTick((n) => n + 1);
    },
    [row?.id],
  );

  // the field: p, or the store's first cell field; the user's choice while the run is selected
  const [fieldChoice, setFieldChoice] = useState<{ run: string; field: string } | null>(null);
  const cellFields = store.info?.fields.filter((f) => f.location === 'cell') ?? [];
  const field = fieldChoice && fieldChoice.run === row?.id && cellFields.some((f) => f.name === fieldChoice.field) ? fieldChoice.field : defaultField(store.info);

  const cursor = useCursorValues(row?.id ?? null, series, position?.step ?? null);

  // F-815: the compared run (B): its store, histories and values at the line, and the engine's compare_runs
  const [cmp, setCmp] = useState<CompareState>({ on: false, other: null, mode: 'side' });
  useEffect(() => {
    if (compareRequest) setCmp((c) => ({ ...c, on: true, other: compareRequest.run }));
  }, [compareRequest?.n]);
  const otherId = cmp.other !== null && cmp.other !== row?.id && rows.some((r) => r.id === cmp.other) ? cmp.other : (rows.find((r) => r.id !== row?.id)?.id ?? null);
  const otherRow = cmp.on && row ? (rows.find((r) => r.id === otherId) ?? null) : null;
  const otherStore = useStore(view.folder, otherRow);
  const otherSeries = useSeries(otherRow);
  const otherCursor = useCursorValues(otherRow?.id ?? null, otherSeries.series, otherRow ? (position?.step ?? null) : null);
  const comparison = useComparison(otherRow ? row : null, otherRow);

  // the bands: every run on one axis of steps
  const ends = useMemo(() => {
    const m = new Map<string, number>();
    for (const r of rows) m.set(r.id, r.id === row?.id ? lastStep(r, positions) : r.step);
    return m;
  }, [rows, row?.id, positions]);
  const axis = useMemo(() => sharedAxis([...ends.values()]), [ends]);
  const bands = useMemo(() => rows.map((r) => bandOf(r, ends.get(r.id) ?? r.step, axis.hi, r.id === live)), [rows, ends, axis.hi, live]);

  if (rows.length === 0) {
    return (
      <div className="ws ws--empty">
        <h1 className="sr-only">Run workspace</h1>
        <EmptyMark
          className="ws-empty"
          text="No runs yet. The run workspace shows a run’s field, residuals and monitors together once the project holds a run: start one from Claude Code (start_run) or the CLI (rcfd-runner start)."
        />
      </div>
    );
  }

  return (
    <div className="ws" data-run={row?.id} data-index={index} data-step={position?.step} data-snapshot={position?.snapshot ?? undefined}>
      {/* F-816: the page's heading, for readers only (axe page-has-heading-one); nothing is shown (G22) */}
      <h1 className="sr-only">{workspaceHeading(row?.id ?? null, otherRow?.id ?? null)}</h1>
      <div className="ws-top">
        <section className="ws-runs" aria-labelledby="ws-runs-title">
          <h2 id="ws-runs-title" className="ws-head sr-only">
            Runs <span className="ws-head-note" data-words="data">{rows.length}</span>
          </h2>
          <ListBox
            aria-label="Runs of the project"
            className="ws-list"
            selectionMode="single"
            selectionBehavior="replace"
            disallowEmptySelection
            selectedKeys={selected === null ? [] : [selected]}
            onSelectionChange={(keys) => {
              if (keys === 'all') return;
              const k = [...keys][0];
              if (k !== undefined) onSelect(String(k));
            }}
            items={rows}
            dependencies={[view.runSites, selected]}
          >
            {(r) => <RunItem row={r} faded={selected !== null && r.id !== selected} site={view.runSites?.[r.id]} />}
          </ListBox>
          {row && <RunNumbers row={row} store={store.info} storeError={store.error} series={series} seriesError={seriesError} position={position} positionsCount={positions.length} />}
          {row && otherRow && <CompareMetrics a={row} b={otherRow} comparison={comparison.comparison} error={comparison.error} />}
        </section>
        <section className="ws-field" aria-label="Field view">
          {row && store.ref && store.info && field !== null && position?.snapshot !== null && position?.snapshot !== undefined ? (
            <>
              <div className="ws-field-bar">
                <Select
                  aria-label="Field"
                  valueWords="data"
                  className="ws-field-select"
                  options={cellFields.map((f) => ({ id: f.name, label: f.unit ? `${f.name}, ${f.unit}` : f.name }))}
                  selected={field}
                  onChange={(f) => setFieldChoice({ run: row.id, field: f })}
                />
                <CompareControls rows={rows} selected={row.id} state={cmp} other={otherId} onChange={setCmp} />
                <span className="ws-field-note">
                  <span data-words="data">{caseName(row.case)}</span> · <span data-words="data">
                    <RunId id={row.id} />
                  </span>
                  <Quiet> · stored fields of runs/{row.id}/fields</Quiet>
                </span>
              </div>
              {otherRow ? (
                <CompareFields
                  mode={cmp.mode}
                  a={{ row, ref: store.ref, info: store.info }}
                  b={{ row: otherRow, ref: otherStore.ref, info: otherStore.info, error: otherStore.error }}
                  field={field}
                  snapshot={position.snapshot}
                  reopenA={store.info.snapshots.length}
                  reopenB={otherStore.info?.snapshots.length ?? 0}
                  onDrawn={onDrawn}
                />
              ) : (
                <FieldViewport
                  store={store.ref}
                  snapshot={position.snapshot}
                  field={field}
                  reopen={store.info.snapshots.length}
                  onDrawn={onDrawn}
                  onCancelled={onCancelled}
                />
              )}
            </>
          ) : (
            <NoField row={row} storeError={store.error} store={store.info} hasStops={positions.length > 0} />
          )}
          <WorkProgress scope={WORK_SCOPE} />
        </section>
      </div>
      {row && (
        <TimePanel
          rows={rows}
          bands={bands}
          axis={axis}
          row={row}
          onSelect={onSelect}
          positions={positions}
          index={index}
          onMove={moveTo}
          series={series}
          seriesError={seriesError}
          version={version}
          cursor={cursor}
          running={running}
          follow={follow}
          onFollow={(on) => {
            moved.current = true;
            setFollow(on);
            if (on) moveTo(last, 'play');
          }}
          playing={playing}
          speed={speed}
          onSpeed={onSpeed}
          onPlay={(on) => {
            // the stop shown when Play is pressed stays its whole second too
            if (on) steppedAt.current = performance.now();
            setPlaying(on);
          }}
          compare={otherRow ? { row: otherRow, series: otherSeries.series, version: otherSeries.version, cursor: otherCursor } : null}
        />
      )}
    </div>
  );
}

function RunItem({ row, faded, site }: { row: RunRow; faded: boolean; site?: RunSite | undefined }) {
  const s = shownState(row);
  return (
    <ListBoxItem id={row.id} textValue={`${caseName(row.case)} ${row.id}`} className={`ws-item${row.state === 'failed' ? ' ws-item--failed' : ''}`}>
      <span className="ws-item-case" data-run={row.id} data-words="data">
        {caseName(row.case) || 'case not recorded'}
      </span>
      <span className="ws-item-id" data-words="data">
        <Provenance tabStop={false} runOpener subject={{ kind: 'run', run: row.id }}>
          <RunId id={row.id} />
        </Provenance>
      </span>
      <span className="ws-item-state" data-words={row.state === 'failed' || badEndWhy(row) !== null ? 'exception' : 'chrome'} title={badEndWhy(row) ?? undefined}>{s ? <StateMark state={s} label={badEndMark(row)} faded={faded} quiet /> : <span className="ui-state">{unknownWord(row.state)}</span>}</span>
      {/* F-848: a remote run's site and link state */}
      <SiteBadge site={site} />
    </ListBoxItem>
  );
}

function RunNumbers({
  row,
  store,
  storeError,
  series,
  seriesError,
  position,
  positionsCount,
}: {
  row: RunRow;
  store: StoreInfo | null;
  storeError: string | null;
  series: RunSeries | null;
  seriesError: string | null;
  position: Position | null;
  positionsCount: number;
}) {
  const decimated = series?.series.some((s) => s.decimated) ?? false;
  return (
    <div className="ws-numbers" aria-label={`Numbers of ${row.id}`}>
      <dl className="ws-grid" data-words="data">
        <div>
          <dt data-words="chrome">{row.detail?.steady === true ? 'Iterations' : 'Steps'}</dt>
          <dd>
            <Provenance
              subject={{
                kind: 'number',
                source: statusValue({ run: row.id, quantity: row.detail?.steady === true ? 'iterations' : 'steps', shown: fmtCount(row.step), value: row.step, unit: { why: 'a count of the solver’s steps, status.json step' } }),
              }}
            >
              <SlotSteps value={row.step} />
            </Provenance>
          </dd>
        </div>
        <div>
          <dt data-words="chrome">Snapshots stored</dt>
          <dd>
            {store ? (
              <Provenance
                subject={{
                  kind: 'number',
                  source: countValue({ run: row.id, quantity: 'snapshots stored', shown: fmtGlance(store.snapshots.length), file: `runs/${row.id}/fields/store.rts`, readBy: STORE_READER, what: 'a count of the store’s snapshots' }),
                }}
              >
                <SlotValue value={store.snapshots.length} />
              </Provenance>
            ) : storeError ? (
              'none'
            ) : (
              '…'
            )}
          </dd>
        </div>
        <div>
          <dt data-words="chrome">Residual lines</dt>
          <dd>
            {series ? (
              <Provenance
                subject={{
                  kind: 'number',
                  source: countValue({ run: row.id, quantity: 'residual lines', shown: fmtGlance(series.lines), file: `runs/${row.id}/residuals.jsonl`, readBy: READ_RESIDUALS, what: 'a count of residuals.jsonl’s lines' }),
                }}
              >
                <SlotValue value={series.lines} />
              </Provenance>
            ) : seriesError ? (
              'not read'
            ) : (
              '…'
            )}
          </dd>
        </div>
        <div>
          <dt data-words="chrome">At the line, step</dt>
          <dd>
            {position ? (
              <Provenance subject={{ kind: 'number', source: { ...counterValue({ run: row.id, shown: fmtCount(position.step), stop: { ...position, of: positionsCount } }), quantity: 'step' } }}>
                <SlotSteps value={position.step} />
              </Provenance>
            ) : (
              'none'
            )}
          </dd>
        </div>
      </dl>
      {/* G22: where the numbers come from is said to readers (and in each number's provenance); a decimation (G3) and a
          unit the engine does not give (G6) stay visible */}
      <div className="ws-source">
        <Quiet>
          Fields from runs/{row.id}/fields{store ? ` (${store.nCells} cells, index ${store.index ?? 'not said'})` : ''}; residuals and monitors from runs/
          {row.id}/residuals.jsonl, read by the engine’s read_residuals.
        </Quiet>
        {decimated ? (
          <span data-words="exception">{`Decimated by the engine to ${series!.maxPoints} samples per series for the lines (the values at the line are the engine’s at that step).`}</span>
        ) : null}
        {series?.unitsNote ? <span data-words="exception">{` Monitor units: ${series.unitsNote}.`}</span> : null}
      </div>
      {seriesError && (
        <p className="ws-error" role="alert" data-words="exception">
          <StatePictogram state="failed" /> Failed to read the histories: {seriesError}
        </p>
      )}
    </div>
  );
}

function NoField({ row, storeError, store, hasStops }: { row: RunRow | null; storeError: string | null; store: StoreInfo | null; hasStops: boolean }) {
  if (!row) return <EmptyMark className="ws-nofield" text="Select a run to see its field, residuals and monitors." />;
  const s = shownState(row);
  const name = caseName(row.case) || row.id;
  let text: string;
  if (row.state === 'queued') text = `${name} has not started. Its field appears with its first stored snapshot.`;
  else if (store && store.snapshots.length === 0) text = `${name} has stored no snapshot yet. Its field appears with the first one.`;
  else if (store && defaultField(store) === null) text = `${name} stores no cell field the viewport draws (${store.fields.map((f) => f.name).join(', ') || 'none'}).`;
  else if (storeError !== null)
    text = `${name} has no saved field: runs/${row.id}/fields cannot be read (${storeError}). A run stores fields when its case sets output.store_interval or output.store_time_interval.${hasStops ? ' Its residual and monitor samples are in the time panel below.' : ''}`;
  // F-832 (G22): reading is the normal state and says nothing; a long read shows the workspace's progress after 300 ms
  else return <div className="ws-nofield" aria-busy="true" />;
  return (
    <div className="ws-nofield" role="status" data-words={storeError !== null || row.state === 'failed' ? 'exception' : 'chrome'}>
      {s && <StatePictogram state={s} size={28} />}
      <p>{text}</p>
    </div>
  );
}
