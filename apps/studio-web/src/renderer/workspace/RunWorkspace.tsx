// The run workspace (DESIGN.md Layout and Run bands, the Studio's signature surface; the prototype's
// RunWorkspace for layout and behaviour): the project's runs on the left, the selected run's field in the centre, and
// the time panel below, where every run is one band on a shared axis and one scrubber line moves the field, the
// residual cursor, the monitor readout and the snapshot counter of the selected run together.
//
// Everything shown is the engine's: the runs from the project state (list_runs and run_status through the project
// door), the field through the data door (the run's store, runs/<id>/fields, route local), the residual and monitor
// histories through the run door (read_residuals of the project server). The scrubber stops only at the run's
// snapshots, and the residual and monitor values shown at a stop are the engine's samples at that snapshot's step,
// never interpolated. The workspace keeps only display state: the selection, the stop, Follow live.
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { ListBox, ListBoxItem } from 'react-aria-components';
import type { StoreInfo, StoreRef } from '../../shared/data.js';
import type { ProjectView } from '../../shared/project.js';
import type { RunSeries } from '../../shared/run.js';
import { openStore, cancelLoads } from '../data/door.js';
import { FieldViewport } from '../field/FieldViewport.js';
import { caseName, runRows, shownState, unknownWord, type RunRow } from '../runs/model.js';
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
import { REDUCED_PLAY_MS, usePrefersReducedMotion } from '../ui/motion.js';
import './workspace.css';
import { lifetime } from '../../shared/lifetime.js';

/** The scope of the workspace's own works (opening a run) in the work tracker. */
const WORK_SCOPE = 'workspace';

interface RunWorkspaceProps {
  readonly view: ProjectView;
  /** The selected run, shared with the Runs view (kept by the project view). */
  readonly selected: string | null;
  readonly onSelect: (id: string | null) => void;
  /** The palette's Compare runs (the run to compare with the selected one; `n` changes on every request). */
  readonly compareRequest?: { readonly run: string; readonly n: number } | null;
}

/** The workspace's readers-only heading: the run shown, and in compare mode the run it is compared with. */
function workspaceHeading(run: RunRow | null, other: RunRow | null): string {
  if (run === null) return 'Run workspace';
  return other === null ? `Run workspace: ${run.id}` : `Compare: ${run.id} with ${other.id}`;
}

const ACTIVE = new Set(['queued', 'running', 'paused']);

/**
 * Play's speed of each run (by project folder and run id), for as long as the Studio runs; a run
 * not in it plays at 1x.
 */
const playSpeeds = new Map<string, PlaySpeed>();

/** How soon a running run's store is opened again after the last open answered (Follow live sees new snapshots). */
export const LIVE_STORE_MS = 250;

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
    const life = lifetime();
    let again: ReturnType<typeof setTimeout> | undefined;
    const tag = `ws-store-${row.id}-${live}-${tick}`;
    void openStore(ref, { tag }).then((r) => {
      if (!life.alive()) return;
      setGot((g) => {
        // the same store as before (no new snapshot): keep it, so nothing below renders again
        const same = g && g.run === row.id && g.info && r.ok && g.info.meshHash === r.result.meshHash && g.info.snapshots.length === r.result.snapshots.length;
        return same ? g : { run: row.id, info: r.ok ? r.result : null, error: r.ok ? null : r.error.message };
      });
      if (running) again = setTimeout(() => setTick((n) => n + 1), LIVE_STORE_MS);
    });
    return () => {
      life.end();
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
    const life = lifetime();
    void runSeries(row.id).then((r) => {
      if (!life.alive()) return;
      setGot((g) => {
        const version = (g?.version ?? 0) + 1;
        // a failed read keeps what was read before for this run, with the reason
        if (!r.ok) return { run: row.id, series: g && g.run === row.id ? g.series : null, error: r.error.message, version };
        return { run: row.id, series: r.result, error: null, version };
      });
    });
    return () => {
      life.end();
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
  const past = (s: RunSeries['series'][number]): boolean => {
    const lastX = s.x.at(-1);
    return step !== null && (lastX === undefined || step > lastX);
  };
  const local = (s: RunSeries['series'][number]): boolean => !s.decimated && !past(s);
  const needEngine = !!series && series.series.some((s) => !local(s));
  const key = `${run}/${step}/${series?.readAt}`;
  useEffect(() => {
    if (!needEngine || run === null || step === null) return;
    const life = lifetime();
    const t = setTimeout(() => {
      void runValuesAt(run, step).then((r) => {
        if (life.alive()) setAsked({ key, values: r.ok ? r.result.values : null, error: r.ok ? null : r.error.message });
      });
    }, 30);
    return () => {
      life.end();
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

/** With nothing selected the workspace brings forward the live run, else the newest run; a cancelled first opening stops that. */
function useAutoSelect(rows: readonly RunRow[], selected: string | null, live: string | null, onSelect: (id: string | null) => void) {
  const [autoSelect, setAutoSelect] = useState(true);
  useEffect(() => {
    if (selected !== null) setAutoSelect(true);
  }, [selected]);
  useEffect(() => {
    if (selected !== null || !autoSelect) return;
    const newest = [...rows].sort((a, b) => (a.created < b.created ? 1 : -1))[0];
    const pick = live ?? newest?.id;
    if (pick !== undefined) onSelect(pick);
  }, [selected, rows, live, onSelect, autoSelect]);
  return setAutoSelect;
}

/**
 * Opening a run (its store and its histories) is a work; Cancel goes back to the run selected before (or to none), and
 * the hooks' own clean-ups cancel the store's request through the data door and drop the histories.
 */
function useOpening(p: { row: RunRow | null; opening: boolean; selected: string | null; rows: readonly RunRow[]; onSelect: (id: string | null) => void; stopAuto: () => void }) {
  const { selected } = p;
  const before = useRef<{ now: string | null; was: string | null }>({ now: selected, was: null });
  if (before.current.now !== selected) before.current = { now: selected, was: before.current.now };
  useWorkWhile(
    p.opening,
    {
      kind: 'run.open',
      scope: WORK_SCOPE,
      label: `Opening run ${p.row?.id ?? ''}`,
      word: 'Opening run',
      onCancel: () => {
        const back = before.current.was;
        if (back !== null && back !== selected && p.rows.some((r) => r.id === back)) p.onSelect(back);
        else {
          p.stopAuto();
          p.onSelect(null);
        }
      },
    },
    p.row?.id ?? '',
  );
}

/** The stop of the selected run, Follow live (on when a running run is selected) and Play. */
function useStop(row: RunRow | null, positions: readonly Position[]) {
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
  // A field load the user cancelled leaves the picture shown before; the line goes back to that snapshot
  const onCancelled = useCallback(
    (shownSnapshot: number | null) => {
      const k = shownSnapshot === null ? -1 : positions.findIndex((p) => p.snapshot === shownSnapshot);
      if (!row || k < 0) return;
      moved.current = true;
      setPlaying(false);
      setFollow(false);
      setStop({ run: row.id, index: k });
    },
    [row, positions],
  );
  const onFollow = (on: boolean) => {
    moved.current = true;
    setFollow(on);
    if (on) moveTo(last, 'play');
  };
  return { index, last, follow, onFollow, playing, setPlaying, moveTo, onCancelled };
}

/**
 * Play: one stored snapshot per wall-clock second (PLAY_SNAPSHOT_MS from the move to it, and never before its field
 * is drawn); every PLAY_SAMPLE_MS for a run without fields; under reduced motion no faster than one stop every
 * REDUCED_PLAY_MS. Play's speed is kept per run.
 */
function usePlay(folder: string, run: string | undefined, snap: number | null, s: ReturnType<typeof useStop>) {
  const { playing, setPlaying, index, last, moveTo } = s;
  const drawnAt = useRef<{ run: string | undefined; snapshot: number } | null>(null);
  const [drawTick, setDrawTick] = useState(0);
  const reduceMotion = usePrefersReducedMotion();
  const steppedAt = useRef(0);
  const speedKey = `${folder}\u0000${run ?? ''}`;
  const [speedTick, setSpeedTick] = useState(0);
  const speed: PlaySpeed = playSpeeds.get(speedKey) ?? 1;
  const onSpeed = useCallback(
    (sp: PlaySpeed) => {
      playSpeeds.set(speedKey, sp);
      setSpeedTick((n) => n + 1);
    },
    [speedKey],
  );
  // a stop's time counts from when it is on the page, not from the timer that asked for it: a slow render of one stop
  // does not shorten the next (under reduced motion the gaps the user sees stay at least REDUCED_PLAY_MS)
  useLayoutEffect(() => {
    if (playing) steppedAt.current = performance.now();
  }, [playing, index]);
  useEffect(() => {
    if (!playing) return;
    if (index >= last) {
      setPlaying(false);
      return;
    }
    if (snap !== null && !(drawnAt.current?.run === run && drawnAt.current?.snapshot === snap)) return; // its draw re-runs this
    const wait = playWait(snap !== null, performance.now() - steppedAt.current, reduceMotion, REDUCED_PLAY_MS, speed);
    const t = setTimeout(() => {
      steppedAt.current = performance.now();
      moveTo(index + 1, 'play');
    }, wait);
    return () => clearTimeout(t);
    // `speedTick`: a new speed takes effect at once (the wait is counted again from the move to the stop shown)
  }, [playing, index, last, snap, run, moveTo, drawTick, reduceMotion, speed, speedTick]);
  const onDrawn = useCallback(
    (snapshot: number) => {
      drawnAt.current = { run, snapshot };
      performance.mark('rcfd:scrub:drawn', { detail: { run, snapshot } });
      setDrawTick((n) => n + 1);
    },
    [run],
  );
  const onPlay = (on: boolean) => {
    // the stop shown when Play is pressed stays its whole second too
    if (on) steppedAt.current = performance.now();
    setPlaying(on);
  };
  return { speed, onSpeed, onDrawn, onPlay };
}

/** The compared run (B): its store, histories and values at the line, and the engine's compare_runs. */
function useCompared(folder: string, rows: readonly RunRow[], row: RunRow | null, step: number | null, compareRequest: RunWorkspaceProps['compareRequest']) {
  const [cmp, setCmp] = useState<CompareState>({ on: false, other: null, mode: 'side' });
  useEffect(() => {
    if (compareRequest) setCmp((c) => ({ ...c, on: true, other: compareRequest.run }));
  }, [compareRequest?.n]);
  const otherId = cmp.other !== null && cmp.other !== row?.id && rows.some((r) => r.id === cmp.other) ? cmp.other : (rows.find((r) => r.id !== row?.id)?.id ?? null);
  const otherRow = cmp.on && row ? (rows.find((r) => r.id === otherId) ?? null) : null;
  const store = useStore(folder, otherRow);
  const series = useSeries(otherRow);
  const cursor = useCursorValues(otherRow?.id ?? null, series.series, otherRow ? step : null);
  const comparison = useComparison(otherRow ? row : null, otherRow);
  return { cmp, setCmp, otherId, otherRow, store, series, cursor, comparison };
}

/** The bands: every run on one axis of steps. */
function useBands(rows: readonly RunRow[], row: RunRow | null, positions: readonly Position[], live: string | null) {
  const ends = useMemo(() => {
    const m = new Map<string, number>();
    for (const r of rows) m.set(r.id, r.id === row?.id ? lastStep(r, positions) : r.step);
    return m;
  }, [rows, row?.id, positions]);
  const axis = useMemo(() => sharedAxis([...ends.values()]), [ends]);
  const bands = useMemo(() => rows.map((r) => bandOf(r, ends.get(r.id) ?? r.step, axis.hi, r.id === live)), [rows, ends, axis.hi, live]);
  return { axis, bands };
}

/** The field: p, or the store's first cell field; the user's choice while the run is selected. */
function useField(info: StoreInfo | null, run: string | undefined) {
  const [fieldChoice, setFieldChoice] = useState<{ run: string; field: string } | null>(null);
  const cellFields = info?.fields.filter((f) => f.location === 'cell') ?? [];
  const field = fieldChoice && fieldChoice.run === run && cellFields.some((f) => f.name === fieldChoice.field) ? fieldChoice.field : defaultField(info);
  return { cellFields, field, choose: (r: string, f: string) => setFieldChoice({ run: r, field: f }) };
}

const isRunning = (row: RunRow | null): boolean => row !== null && ACTIVE.has(row.state) && row.state !== 'queued';

/** The runs of the project, the one selected, its store and histories (opening them is a work), and its stops. */
function useSelectedRun(view: ProjectView, selected: string | null, onSelect: (id: string | null) => void) {
  const rows = useMemo(() => runRows(view.runs.items, view.runDetails, view.runDetailErrors), [view.runs.items, view.runDetails, view.runDetailErrors]);
  const live = liveRun(rows, selected);
  const stopAuto = useAutoSelect(rows, selected, live, onSelect);
  const row = rows.find((r) => r.id === selected) ?? null;
  const store = useStore(view.folder, row);
  const series = useSeries(row);
  const unread = (store.info === null && store.error === null) || (series.series === null && series.error === null);
  useOpening({ row, opening: row !== null && row.state !== 'queued' && unread, selected, rows, onSelect, stopAuto: () => stopAuto(false) });
  const steady = row?.detail?.steady ?? null;
  const positions = useMemo(() => positionsOf(store.info, series.series, steady), [store.info, series.series, steady]);
  return { rows, live, row, store, series, positions };
}

/** Timing marks for P5 and P6 (scripts/measure-scrub.mjs): the stop asked for (its field drawn is marked by onDrawn). */
function useScrubMark(run: string | undefined, position: Position | null): void {
  const snapshot = position?.snapshot ?? null;
  const step = position?.step;
  useEffect(() => {
    if (snapshot !== null) performance.mark('rcfd:scrub:request', { detail: { run, snapshot, step } });
  }, [run, snapshot, step]);
}

export default function RunWorkspace({ view, selected, onSelect, compareRequest = null }: RunWorkspaceProps) {
  const { rows, live, row, store, series: own, positions } = useSelectedRun(view, selected, onSelect);
  const { series, error: seriesError, version } = own;
  const running = isRunning(row);
  const stop = useStop(row, positions);
  const position: Position | null = positions[stop.index] ?? null;
  const step = position?.step ?? null;
  const runId = row?.id;
  const play = usePlay(view.folder, runId, position?.snapshot ?? null, stop);
  useScrubMark(runId, position);
  const cursor = useCursorValues(runId ?? null, series, step);
  const compared = useCompared(view.folder, rows, row, step, compareRequest);
  const { otherRow } = compared;
  const { axis, bands } = useBands(rows, row, positions, live);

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
    <div className="ws" data-run={runId} data-index={stop.index} data-step={step ?? undefined} data-snapshot={position?.snapshot ?? undefined}>
      {/* The page's heading, for readers only (axe page-has-heading-one); nothing is shown */}
      <h1 className="sr-only">{workspaceHeading(row, otherRow)}</h1>
      <div className="ws-top">
        <section className="ws-runs" aria-labelledby="ws-runs-title">
          <RunList view={view} rows={rows} selected={selected} onSelect={onSelect} />
          {row && <RunFacts row={row} store={store} own={own} position={position} positionsCount={positions.length} compared={compared} />}
        </section>
        <FieldSection row={row} rows={rows} store={store} position={position} hasStops={positions.length > 0} compared={compared} onDrawn={play.onDrawn} onCancelled={stop.onCancelled} />
      </div>
      {row && (
        <TimePanel
          rows={rows}
          bands={bands}
          axis={axis}
          row={row}
          onSelect={onSelect}
          positions={positions}
          index={stop.index}
          onMove={stop.moveTo}
          series={series}
          seriesError={seriesError}
          version={version}
          cursor={cursor}
          running={running}
          follow={stop.follow}
          onFollow={stop.onFollow}
          playing={stop.playing}
          speed={play.speed}
          onSpeed={play.onSpeed}
          onPlay={play.onPlay}
          compare={comparedLines(compared)}
        />
      )}
    </div>
  );
}

/** The selected run's numbers, and the comparison's when a run is compared with it. */
function RunFacts(p: { row: RunRow; store: ReturnType<typeof useStore>; own: ReturnType<typeof useSeries>; position: Position | null; positionsCount: number; compared: ReturnType<typeof useCompared> }) {
  const { row, compared } = p;
  return (
    <>
      <RunNumbers row={row} store={p.store.info} storeError={p.store.error} series={p.own.series} seriesError={p.own.error} position={p.position} positionsCount={p.positionsCount} />
      {compared.otherRow && <CompareMetrics a={row} b={compared.otherRow} comparison={compared.comparison.comparison} error={compared.comparison.error} />}
    </>
  );
}

/** The compared run's lines for the time panel, or null. */
function comparedLines(c: ReturnType<typeof useCompared>) {
  return c.otherRow ? { row: c.otherRow, series: c.series.series, version: c.series.version, cursor: c.cursor } : null;
}

function RunList({ view, rows, selected, onSelect }: { view: ProjectView; rows: readonly RunRow[]; selected: string | null; onSelect: (id: string | null) => void }) {
  return (
    <>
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
    </>
  );
}

function FieldSection(p: {
  row: RunRow | null;
  rows: readonly RunRow[];
  store: ReturnType<typeof useStore>;
  position: Position | null;
  hasStops: boolean;
  compared: ReturnType<typeof useCompared>;
  onDrawn: (snapshot: number) => void;
  onCancelled: (shown: number | null) => void;
}) {
  const { row, store, compared } = p;
  const { cellFields, field, choose } = useField(store.info, row?.id);
  const snapshot = p.position?.snapshot ?? null;
  const shown = row && store.ref && store.info && field !== null && snapshot !== null ? { row, ref: store.ref, info: store.info, field, snapshot } : null;
  return (
    <section className="ws-field" aria-label="Field view">
      {shown ? (
        <>
          <div className="ws-field-bar">
            <Select
              aria-label="Field"
              valueWords="data"
              className="ws-field-select"
              options={cellFields.map((f) => ({ id: f.name, label: f.unit ? `${f.name}, ${f.unit}` : f.name }))}
              selected={shown.field}
              onChange={(f) => choose(shown.row.id, f)}
            />
            <CompareControls rows={p.rows} selected={shown.row.id} state={compared.cmp} other={compared.otherId} onChange={compared.setCmp} />
            <span className="ws-field-note">
              <span data-words="data">{caseName(shown.row.case)}</span> · <span data-words="data">{shown.row.id}</span>
              <Quiet> · stored fields of runs/{shown.row.id}/fields</Quiet>
            </span>
          </div>
          {compared.otherRow ? (
            <CompareFields
              mode={compared.cmp.mode}
              a={{ row: shown.row, ref: shown.ref, info: shown.info }}
              b={{ row: compared.otherRow, ref: compared.store.ref, info: compared.store.info, error: compared.store.error }}
              field={shown.field}
              snapshot={shown.snapshot}
              reopenA={shown.info.snapshots.length}
              reopenB={compared.store.info?.snapshots.length ?? 0}
              onDrawn={p.onDrawn}
            />
          ) : (
            <FieldViewport store={shown.ref} snapshot={shown.snapshot} field={shown.field} reopen={shown.info.snapshots.length} onDrawn={p.onDrawn} mode={{ kind: 'run', onCancelled: p.onCancelled }} />
          )}
        </>
      ) : (
        <NoField row={row} storeError={store.error} store={store.info} hasStops={p.hasStops} />
      )}
      <WorkProgress scope={WORK_SCOPE} />
    </section>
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
          {row.id}
        </Provenance>
      </span>
      <span className="ws-item-state" data-words={row.state === 'failed' ? 'exception' : 'chrome'}>{s ? <StateMark state={s} faded={faded} quiet /> : <span className="ui-state">{unknownWord(row.state)}</span>}</span>
      {/* A remote run's site and link state */}
      <SiteBadge site={site} />
    </ListBoxItem>
  );
}

const STEP_UNIT = { why: 'a count of the solver’s steps, status.json step' } as const;

function StepsValue({ row }: { row: RunRow }) {
  return (
    <Provenance subject={{ kind: 'number', source: statusValue({ run: row.id, quantity: row.detail?.steady === true ? 'iterations' : 'steps', shown: String(row.step), value: row.step, unit: STEP_UNIT }) }}>
      {row.step}
    </Provenance>
  );
}

function SnapshotsStored({ run, store }: { run: string; store: StoreInfo }) {
  const n = store.snapshots.length;
  return (
    <Provenance subject={{ kind: 'number', source: countValue({ run, quantity: 'snapshots stored', shown: String(n), file: `runs/${run}/fields/store.rts`, readBy: STORE_READER, what: 'a count of the store’s snapshots' }) }}>
      {n}
    </Provenance>
  );
}

function ResidualLines({ run, series }: { run: string; series: RunSeries }) {
  return (
    <Provenance subject={{ kind: 'number', source: countValue({ run, quantity: 'residual lines', shown: String(series.lines), file: `runs/${run}/residuals.jsonl`, readBy: READ_RESIDUALS, what: 'a count of residuals.jsonl’s lines' }) }}>
      {series.lines}
    </Provenance>
  );
}

/** What stands for a number not read: a word when its read failed, an ellipsis while it is read. */
const notRead = (failed: boolean, word: string): string => (failed ? word : '…');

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
  const decimatedTo = series?.series.some((s) => s.decimated) ? series.maxPoints : null;
  return (
    <div className="ws-numbers" aria-label={`Numbers of ${row.id}`}>
      <dl className="ws-grid" data-words="data">
        <div>
          <dt data-words="chrome">{row.detail?.steady === true ? 'Iterations' : 'Steps'}</dt>
          <dd>
            <StepsValue row={row} />
          </dd>
        </div>
        <div>
          <dt data-words="chrome">Snapshots stored</dt>
          <dd>{store ? <SnapshotsStored run={row.id} store={store} /> : notRead(storeError !== null, 'none')}</dd>
        </div>
        <div>
          <dt data-words="chrome">Residual lines</dt>
          <dd>{series ? <ResidualLines run={row.id} series={series} /> : notRead(seriesError !== null, 'not read')}</dd>
        </div>
        <div>
          <dt data-words="chrome">At the line, step</dt>
          <dd>
            {position ? (
              <Provenance subject={{ kind: 'number', source: { ...counterValue({ run: row.id, shown: String(position.step), stop: { ...position, of: positionsCount } }), quantity: 'step' } }}>
                {position.step}
              </Provenance>
            ) : (
              'none'
            )}
          </dd>
        </div>
      </dl>
      {/* Where the numbers come from is said to readers (and in each number's provenance); a decimation and a
          unit the engine does not give stay visible */}
      <p className="ws-source">
        <Quiet>
          Fields from runs/{row.id}/fields{store ? ` (${store.nCells} cells, index ${store.index ?? 'not said'})` : ''}; residuals and monitors from runs/
          {row.id}/residuals.jsonl, read by the engine’s read_residuals.
        </Quiet>
        {decimatedTo !== null ? (
          <span data-words="exception">{`Decimated by the engine to ${decimatedTo} samples per series for the lines (the values at the line are the engine’s at that step).`}</span>
        ) : null}
        {series?.unitsNote ? <span data-words="exception">{` Monitor units: ${series.unitsNote}.`}</span> : null}
      </p>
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
  // Reading is the normal state and says nothing; a long read shows the workspace's progress after 300 ms
  else return <div className="ws-nofield" aria-busy="true" />;
  return (
    <div className="ws-nofield" role="status" data-words={storeError !== null || row.state === 'failed' ? 'exception' : 'chrome'}>
      {s && <StatePictogram state={s} size={28} />}
      <p>{text}</p>
    </div>
  );
}
