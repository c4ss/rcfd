// Claude's canvas (F-976, ADR 0805; G23): the view an MCP client asked this project's Studio to show with show_view,
// laid out as its specification says, each panel drawn by the Studio's existing view of its kind:
//
//   case     the project home's case row (CasesTable)          run      the run workspace with the run selected
//   field    the field view of the run's store (FieldViewport) mesh     the project home's mesh row (MeshesTable)
//   plot     the run's residual lines (PlotFrame, as the time panel draws them)
//   monitor  one monitor line of the run (PlotFrame)           table    the project home's rows of the runs (RunsTable)
//
// F-979 (ADR 0807 D3) makes it live, as MCP clients and the runner change what it shows:
//
//   mesh {case}       the case's mesh drawn by the case editor's MeshPreview (the engine's mesh.preview store), on a
//                     session made from the case file, made again whenever the feed reports a change of the case's mesh
//   setting           one setting's value as the engine read it (read_view `settings`, read again by the session on a
//                     change of the case)
//   monitor {case}    the monitor of the newest run of the case; every monitor and plot panel reads its series again
//                     whenever the run's state or step changes, as the run workspace does
//
// and each of these panels names the latest change of what it shows: the command, the actor (the client and its
// process, or the runner) and the reason when one was given.
//
// The engine validated the specification (crates/rcfd-workspace/src/view.rs); the canvas computes nothing of its own
// (G16, G23): every value is what those views read from the engine. Test hooks: the root's data-canvas-view (the
// showing's id) and data-panels, each panel's data-canvas-panel and data-canvas-kind; F-979's data-mesh-build,
// data-setting, data-value, data-run, data-state, data-last-step, data-last-value and the change line's data-n,
// data-who, data-actor, data-pid, data-reason, data-old and data-new. F-977 (ADR 0817 D3): each panel's data-canvas-field
// and data-canvas-monitor (its field or monitor, where it names one), so a test reads which views a layout chose.
//
// F-978 (ADR 0826 D5): the kind `process`, the ordered steps of a case from its creation to its last result as the
// engine gave them (read_view `process`); a step picked draws the view of its state (the engine's `opens`) under it
// with the panels above, and picked again closes it. Hooks: ol.cv-process data-steps and data-steps-total, each li's
// data-step, data-step-kind, data-phase, data-source, data-seq, data-run and data-t, the opened view's
// data-opened-step and data-panels, and each opened panel's data-opened-panel and data-canvas-kind.
//
// F-984 (ADR 0854 D2) adds two kinds, each drawn by an existing view:
//
//   picture       a derived picture of derive_picture (iso, streamlines, slice, cut_surface) of a run's stored field,
//                 drawn by the field view, which asks the engine for it as its own controls do (the slice in its
//                 iso-surface layer); the view's hooks data-iso, data-slice, data-cut, data-arrows, data-streamlines
//   mesh_picture  a mesh of meshes/ drawn by the case editor's MeshPreview, on a session of the case
//                 {mesh: {source: "file", file}} made in the project folder, closed when the panel goes
//
// F-986 (ADR 0859 D2) adds two forms that follow the newest run of a case:
//
//   plot {case}    the residual lines of the newest run of the case (the SeriesPanel of monitor {case})
//   field {case}   the field view of the newest run of the case at its latest snapshot: the run's store opened again
//                  on each change of its state or step and, while the run is active, LIVE_STORE_MS after the last
//                  open answered, as the run workspace follows a live store; hooks data-follow-run, data-state and
//                  data-snapshots on its wrapper
//
// F-1008 (ADR 1031 D1): a field panel naming a run and no snapshot follows that run's latest snapshot while it is live,
// by the same reading of the store as field {case} (useFollowedStore); drawn without a wrapper, so its elements are
// those F-976 drew. A field panel naming a snapshot keeps it (FieldPanel, unchanged).
//
// F-1146 (ADR 1043 D1): a picture panel naming a run and no snapshot follows that run's latest snapshot in the same way
// (RunFieldPanel with its picture), the field view asking the engine for the picture again for each snapshot it shows;
// a picture panel naming a snapshot keeps it (FieldPanel, unchanged).
//
// F-1148 (ADR 1049): such a following field or picture panel finishes the picture it is drawing before it moves to a
// newer snapshot. While its run is live it holds two field views: the one shown is never moved; the other makes the
// picture of the newest snapshot out of sight (canvas.css), is not moved before it has finished with it (FieldViewport's
// onSettled), and then takes the shown one's place if its snapshot is newer. A finished run's panel holds one view, as
// before.
//
// F-1153 (ADR 1058 D1, D2; G22 Layers 1 and 3): the canvas's chrome goes through the typed slots (ui/slots.tsx): the
// titles are SlotLabels, a setting's value a SlotKpi (a number, through the one glance formatter, the exact value in
// data-value) or its text, a failure a SlotException. The change lines and a step's facts are the audit layer: each
// keeps its element, class, place and text, hidden at rest and shown by the panel's or the step's ⓘ button.
//
// F-1153 (ADR 1063 R1): a run id in the canvas title or a process step's text (texts the engine wrote, unchanged) is
// said to readers only (Quiet); the exact text of such a title or step is in a SlotProvenance beside it.
//
// F-1150 (ADR 1052): the views of such a panel share one camera (FieldViewport's `camera`): a user's orbit, pan or zoom
// of the shown view is taken by the other, so it is kept when the other is shown in its place.
//
// F-1151 (ADR 1053): they share the user's mesh-grid, derived-picture and colour-range choices too (FieldViewport's
// `choices`), so a choice made in the shown view is kept when the other is shown in its place; each view is shown only
// once every engine picture it draws, the panel's or the user's, is drawn for its snapshot.
//
// F-1164 (ADR 1289): a press and the keyboard focus belong to the view shown. The two views are not swapped while a press
// is down in the panel (a press on one view and its release on the other is no click), and the focus goes with the view
// shown (the view that leaves goes out of sight, which takes the focus from anything in it).
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import type { CanvasPanel, CanvasView, ChangeEntry, ProcessStep, ProjectView } from '../../shared/project.js';
import type { StoreInfo, StoreRef } from '../../shared/data.js';
import type { RunSeries } from '../../shared/run.js';
import { isActiveRunState } from '../../shared/runner-lifetime.js';
import { CasesTable, MeshesTable, RunsTable, changedAt } from '../project/ProjectHome.js';
import RunWorkspace, { LIVE_STORE_MS } from '../workspace/RunWorkspace.js';
import { FieldViewport, type ViewPicture } from '../field/FieldViewport.js';
import { SharedCamera } from '../field/sharedCamera.js';
import { SharedChoices } from '../field/sharedChoices.js';
import { PlotFrame } from '../plots/PlotFrame.js';
import { MONITOR_STYLE, residualStyles } from '../plots/style.js';
import { useSeriesMap } from '../workspace/TimePanel.js';
import { runSeries } from '../workspace/door.js';
import { cancelLoads, openStore } from '../data/door.js';
import { storePath } from '../workspace/model.js';
import { runRows } from '../runs/model.js';
import { MeshPreview } from '../case/MeshPreview.js';
import { dispatch } from '../actions/index.js';
import { actorOf, changeOf, holdsRunId, panelRun, runIdParts, settingChange, settingGlance } from './model.js';
import { Quiet } from '../ui/Quiet.js';
import { OnCanvas } from '../ui/RunId.js';
import { SlotException, SlotKpi, SlotLabel, SlotProvenance } from '../ui/slots.js';
import { whyOf } from '../project/activity.js';
// the mesh preview's own styles, as the case editor loads them
import '../case/case.css';
import './canvas.css';

const noop = () => undefined;

export default function Canvas({ view, canvas }: { view: ProjectView; canvas: CanvasView }) {
  const spec = canvas.view;
  const panels = spec.panels;
  const columns = Math.max(1, Math.min(4, spec.layout?.columns ?? Math.min(2, panels.length)));
  return (
    <section className="cv" aria-label={spec.title ?? 'Canvas'} data-canvas-view={canvas.id} data-panels={panels.length}>
      {spec.title && (
        <h2 className="cv-title">
          {runIdParts(spec.title).map((part, k) => (part.hidden ? <Quiet key={k}>{part.text}</Quiet> : <SlotLabel key={k} label={part.text} />))}
        </h2>
      )}
      {spec.title && holdsRunId(spec.title) && <SlotProvenance facts={{ title: spec.title }} />}
      <div className="cv-grid" data-columns={columns}>
        {panels.map((p, i) => (
          <div key={`${canvas.id}-${i}`} className="cv-panel" data-canvas-panel={i} data-canvas-kind={p.kind} data-canvas-field={p.field} data-canvas-monitor={p.monitor}>
            {p.title && (
              <h3 className="cv-panel-title">
                <SlotLabel label={p.title} />
              </h3>
            )}
            <OnCanvas.Provider value={true}>
              <Panel view={view} panel={p} index={i} canvas={canvas} />
            </OnCanvas.Provider>
          </div>
        ))}
      </div>
    </section>
  );
}

function Panel({ view, panel, index, canvas }: { view: ProjectView; panel: CanvasPanel; index: number; canvas: CanvasView }) {
  const changed = useMemo(() => changedAt(view.changes), [view.changes]);
  switch (panel.kind) {
    case 'case':
      return <CasesTable cases={view.cases.items.filter((c) => c.path === panel.case)} changed={changed} view={view} onRunResult={noop} unsaved={new Map()} />;
    case 'mesh':
      if (typeof panel.case === 'string') return <CaseMeshPanel view={view} panel={panel} />;
      return <MeshesTable meshes={view.meshes.items.filter((m) => m.path === panel.mesh)} changed={changed} view={view} />;
    case 'setting':
      return <SettingPanel view={view} panel={panel} index={index} canvas={canvas} />;
    case 'table': {
      const want = new Set(panel.runs ?? []);
      const rows = runRows(view.runs.items, view.runDetails, view.runDetailErrors).filter((r) => want.has(r.id));
      return <RunsTable runs={rows} changed={changed} folder={view.folder} />;
    }
    case 'run':
      return <RunWorkspace view={view} selected={panel.run ?? null} onSelect={noop} />;
    case 'field':
      if (typeof panel.case === 'string') return <CaseFieldPanel view={view} panel={panel} />;
      if (panel.snapshot === undefined) return <RunFieldPanel view={view} run={panel.run ?? ''} field={panel.field ?? ''} />;
      return <FieldPanel folder={view.folder} run={panel.run ?? ''} field={panel.field ?? ''} snapshot={panel.snapshot} />;
    case 'plot':
    case 'monitor':
      return <SeriesPanel view={view} panel={panel} />;
    case 'process':
      return <ProcessPanel view={view} index={index} canvas={canvas} />;
    case 'picture':
      if (panel.snapshot === undefined) return <RunFieldPanel view={view} run={panel.run ?? ''} field={panel.field ?? ''} picture={viewPicture(panel)} />;
      return <FieldPanel folder={view.folder} run={panel.run ?? ''} field={panel.field ?? ''} snapshot={panel.snapshot} picture={viewPicture(panel)} />;
    case 'mesh_picture':
      return <MeshFilePanel folder={view.folder} mesh={panel.mesh ?? ''} />;
  }
}

const AXES = { x: 0, y: 1, z: 2 } as const;

/** F-984 (ADR 0854 D2): the field view's starting picture of a picture panel, its keys as the engine checked them. */
function viewPicture(p: CanvasPanel): ViewPicture | undefined {
  const axis = p.axis === undefined ? null : AXES[p.axis];
  switch (p.picture) {
    case 'iso':
      return { kind: 'iso', level: p.level ?? 0 };
    case 'slice':
      return { kind: 'slice', axis: axis ?? 0, at: p.at ?? 0 };
    case 'cut_surface':
      return { kind: 'cut_surface', cut: axis === null ? null : { axis, at: Math.fround(p.at ?? 0), keep: p.keep ?? 'below' }, vectors: p.vectors === true };
    case 'streamlines':
      return { kind: 'streamlines', axis, n: p.seeds ?? 15 };
    default:
      return undefined;
  }
}

/**
 * F-984 (ADR 0854 D2 and amendment 1): a mesh of meshes/ drawn by MeshPreview, on a session of the case that names the
 * file as its mesh; the session is closed when the panel goes.
 */
function MeshFilePanel({ folder, mesh }: { folder: string; mesh: string }) {
  const [session, setSession] = useState<string | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  useEffect(() => {
    let alive = true;
    let made: string | null = null;
    void dispatch('session.create', { settings: { mesh: { source: 'file', file: mesh } }, base_dir: folder }, { undo: false }).then((r) => {
      const s = r.ok ? (r.result as { session?: unknown }).session : null;
      if (typeof s !== 'string') {
        if (alive) setFailure(r.ok ? 'session.create answered without a session' : r.error.message);
        return;
      }
      if (!alive) {
        void dispatch('session.close', { session: s }, { undo: false });
        return;
      }
      made = s;
      setSession(s);
    });
    return () => {
      alive = false;
      if (made) void dispatch('session.close', { session: made }, { undo: false });
    };
  }, [folder, mesh]);
  return (
    <div className="cv-mesh" data-mesh-file={mesh}>
      {session && <MeshPreview key={session} session={session} folder={folder} settingsEpoch={0} />}
      {failure && <SlotException text={`The mesh ${mesh} could not be read: ${failure}`} />}
    </div>
  );
}

/** F-978: what a step holds beyond its text, as the engine wrote it. */
function stepFacts(s: ProcessStep): string[] {
  const out: string[] = [];
  for (const c of s.changes ?? []) out.push(`${c.path}: ${JSON.stringify(c.old ?? null)} to ${JSON.stringify(c.new ?? null)}`);
  if (s.step === 'state' && s.reason) out.push(s.reason);
  if (s.last) for (const [k, v] of Object.entries(s.last)) out.push(`${k} ${String(v[1])} at step ${v[0]}`);
  if (s.fields) out.push(`fields ${s.fields.join(', ')} at the last of ${s.snapshots ?? 0} snapshots`);
  return out;
}

/** F-273: the process id of a step's actor ({client, instance {pid}}), or null. */
function stepPid(actor: unknown): number | null {
  const pid = actor && typeof actor === 'object' ? (actor as { instance?: { pid?: unknown } }).instance?.pid : undefined;
  return typeof pid === 'number' ? pid : null;
}

/**
 * F-978 (ADR 0826 D5): the process of a case, its steps in the engine's order; a picked step draws the view of its
 * state (`opens`) with the canvas's own panels. Picking writes nothing.
 */
function ProcessPanel({ view, index, canvas }: { view: ProjectView; index: number; canvas: CanvasView }) {
  const got = canvas.process?.find((p) => p.panel === index) ?? null;
  const [open, setOpen] = useState<number | null>(null);
  // F-1153 (ADR 1058 D2): the steps whose audit layer (who and why, facts) is shown
  const [audit, setAudit] = useState<ReadonlySet<number>>(() => new Set());
  const steps = got?.steps ?? [];
  return (
    <ol className="cv-process" data-steps={steps.length} data-steps-total={got?.steps_total ?? 0}>
      {steps.map((s) => {
        const actor = s.actor && typeof s.actor === 'object' ? (s.actor as { client?: unknown }).client : undefined;
        const pid = stepPid(s.actor);
        const why = whyOf(s.reason);
        const opened = open === s.i && s.opens !== null;
        const facts = stepFacts(s);
        const line = s.source === 'journal' || ((typeof actor === 'string' || !!s.reason) && s.step !== 'state');
        const shownAudit = audit.has(s.i);
        return (
          <li key={s.i} className="cv-step" data-step={s.i} data-step-kind={s.step} data-phase={s.phase} data-source={s.source} data-seq={s.seq} data-run={s.run} data-t={s.t ?? undefined}>
            <button type="button" className="cv-step-pick" aria-expanded={opened} disabled={s.opens === null} onClick={() => setOpen(open === s.i ? null : s.i)} data-words="data">
              <span className="cv-step-phase">{s.phase}</span> {runIdParts(s.text).map((part, k) => (part.hidden ? <Quiet key={k}>{part.text}</Quiet> : part.text))}
            </button>
            {holdsRunId(s.text) && <SlotProvenance facts={{ text: s.text }} />}
            {(line || facts.length > 0) && (
              // ADR 1058 amendment 2: in a span, so that the pick button stays the step's one direct-child button
              <span className="cv-step-audit">
              <AuditToggle
                of={`step ${s.i + 1}`}
                open={shownAudit}
                onToggle={() =>
                  setAudit((a) => {
                    const next = new Set(a);
                    if (next.has(s.i)) next.delete(s.i);
                    else next.add(s.i);
                    return next;
                  })
                }
              />
              </span>
            )}
            {s.source === 'journal' ? (
              // F-273 (ADR 0837 D4): who and why of every journaled step; the reason only as text (D3)
              <p hidden={!shownAudit} className="cv-change" data-words="data" data-actor={typeof actor === 'string' ? actor : undefined} data-pid={pid ?? undefined} data-why={why.given ? 'given' : 'none'} data-reason-cut={why.cut ? 'true' : undefined}>
                {typeof actor === 'string' && `by ${actor}${pid !== null ? ` (pid ${pid})` : ''}; `}
                <span className="cv-change-reason">why: {why.text}</span>
              </p>
            ) : (
              (typeof actor === 'string' || s.reason) &&
              s.step !== 'state' && (
                <p hidden={!shownAudit} className="cv-change" data-words="data">
                  {typeof actor === 'string' && `by ${actor}`}
                  {s.reason && <span className="cv-change-reason"> : {s.reason}</span>}
                </p>
              )
            )}
            {facts.map((f, j) => (
              <p key={j} hidden={!shownAudit} className="cv-step-fact" data-words="data">
                {f}
              </p>
            ))}
            {opened && s.opens && (
              <div className="cv-opened" data-opened-step={s.i} data-panels={s.opens.panels.length}>
                {s.opens.panels.map((p, j) => (
                  <div key={`${canvas.id}-${s.i}-${j}`} className="cv-panel" data-opened-panel={j} data-canvas-kind={p.kind}>
                    <Panel view={view} panel={p} index={-1} canvas={canvas} />
                  </div>
                ))}
              </div>
            )}
          </li>
        );
      })}
    </ol>
  );
}

/** The field view of a run's store at a snapshot (default the last, from the store's own list). */
function FieldPanel({ folder, run, field, snapshot, picture }: { folder: string; run: string; field: string; snapshot: number | undefined; picture?: ViewPicture | undefined }) {
  const store = useMemo<StoreRef>(() => ({ route: 'local', path: storePath(folder, run) }), [folder, run]);
  const [count, setCount] = useState<number | null>(null);
  useEffect(() => {
    let alive = true;
    void openStore(store, { tag: `canvas-${run}` }).then((r) => {
      if (alive && r.ok) setCount(r.result.snapshots.length);
    });
    return () => {
      alive = false;
    };
  }, [store, run]);
  if (count === null || count === 0) return null;
  return picture ? <FieldViewport store={store} snapshot={snapshot ?? count - 1} field={field} picture={picture} /> : <FieldViewport store={store} snapshot={snapshot ?? count - 1} field={field} />;
}

/** ADR 1545: numbers the reads below, so that a panel cancels its own and never that of another panel of the same run. */
let follows = 0;

/**
 * F-986 (ADR 0859 D2), F-1008 (ADR 1031 D1): a run's store followed while the run is live. The store is opened again
 * when the run changes, on each change of its state or step and, while the run is active, LIVE_STORE_MS after the last
 * open answered; a failed open keeps what was read before. Gives the run's row, its store and the store as last read.
 */
function useFollowedStore(view: ProjectView, run: string | null): { row: ReturnType<typeof runRows>[number] | null; store: StoreRef | null; info: StoreInfo | null } {
  const row = useMemo(() => (run === null ? null : (runRows(view.runs.items, view.runDetails, view.runDetailErrors).find((r) => r.id === run) ?? null)), [run, view.runs.items, view.runDetails, view.runDetailErrors]);
  const store = useMemo<StoreRef | null>(() => (run === null ? null : { route: 'local', path: storePath(view.folder, run) }), [view.folder, run]);
  const live = row ? `${row.state}/${row.step}` : '';
  const active = row ? isActiveRunState(row.state) : false;
  const [tick, setTick] = useState(0);
  const [got, setGot] = useState<{ run: string; info: StoreInfo } | null>(null);
  useEffect(() => {
    if (run === null || store === null) return;
    let alive = true;
    let again: ReturnType<typeof setTimeout> | undefined;
    const tag = `canvas-follow-${++follows}`;
    void openStore(store, { tag }).then((r) => {
      if (!alive) return;
      if (r.ok) {
        setGot((g) => {
          // the same store as before (no new snapshot): kept, so nothing below renders again
          const same = g && g.run === run && g.info.meshHash === r.result.meshHash && g.info.snapshots.length === r.result.snapshots.length;
          return same ? g : { run, info: r.result };
        });
      }
      if (active) again = setTimeout(() => setTick((n) => n + 1), LIVE_STORE_MS);
    });
    return () => {
      alive = false;
      clearTimeout(again);
      void cancelLoads(tag);
    };
    // the store is named by the run; `live` changes with its state and step, `tick` while it is active
  }, [run, live, tick, active]);
  return { row, store, info: got && got.run === run ? got.info : null };
}

/**
 * F-986 (ADR 0859 D2): the field view of the newest run of a case at its latest snapshot (useFollowedStore). The field
 * view is keyed by the run, so a new run is drawn anew, and reads the store's snapshots again when their number grows
 * (`reopen`, F-810).
 * F-1149 (ADR 1051): the run is drawn by RunFieldPanel with the store read here, so while it is live the panel finishes
 * each picture before it moves (F-1148, ADR 1049); the wrapper and its hooks are as before.
 */
function CaseFieldPanel({ view, panel }: { view: ProjectView; panel: CanvasPanel }) {
  const run = panelRun(panel, view.runs.items);
  const { row, store, info } = useFollowedStore(view, run);
  const n = info?.snapshots.length ?? 0;
  return (
    <div className="cv-follow" data-follow-run={run ?? undefined} data-state={row?.state} data-snapshots={info ? n : undefined}>
      {store && run !== null && n > 0 && <RunFieldPanel key={run} view={view} run={run} field={panel.field ?? ''} followed={{ row, store, info }} />}
    </div>
  );
}

/**
 * F-1008 (ADR 1031 D1): the field view of a run named with no snapshot, at the latest snapshot of its store, followed
 * while the run is live (useFollowedStore); for a run that is not live the store is read once and its last snapshot
 * drawn, as FieldPanel draws it. No wrapper: the panel holds the field view alone, as before.
 * F-1146 (ADR 1043 D1): a picture panel naming a run and no snapshot is drawn here too, with its picture; the field view
 * asks the engine for the picture of each snapshot it shows (useDerived), so a new snapshot is derived again.
 */
function RunFieldPanel({ view, run, field, picture, followed }: { view: ProjectView; run: string; field: string; picture?: ViewPicture | undefined; followed?: ReturnType<typeof useFollowedStore> }) {
  // F-1149 (ADR 1051): a field {case} panel gives the store it follows (CaseFieldPanel); otherwise the run's own
  const own = useFollowedStore(view, followed ? null : run);
  const { row, store, info } = followed ?? own;
  const n = info?.snapshots.length ?? 0;
  const active = row ? isActiveRunState(row.state) : false;
  const [pair, setPair] = useState<Pair>({ run, front: 'a', a: null, b: null });
  const [settled, setSettled] = useState<Settled>({ run, a: null, b: null });
  const onA = useCallback((s: number) => setSettled((d) => (d.run === run && d.a === s ? d : { run, a: s, b: d.run === run ? d.b : null })), [run]);
  const onB = useCallback((s: number) => setSettled((d) => (d.run === run && d.b === s ? d : { run, a: d.run === run ? d.a : null, b: s })), [run]);
  // F-1150 (ADR 1052): one camera for the panel's views
  const camera = useMemo(() => new SharedCamera(), [run]);
  // F-1151 (ADR 1053): and one set of the user's choices
  const choices = useMemo(() => new SharedChoices(), [run]);
  // the first field view at the last snapshot, as before F-1148, in the render that first knows the store's snapshots
  const fresh = pair.run !== run || (pair.a === null && pair.b === null && n > 0);
  const now: Pair = !fresh ? pair : n > 0 ? { run, front: 'a', a: { snapshot: n - 1, reopen: n }, b: null } : { run, front: 'a', a: null, b: null };
  if (now !== pair) setPair(now);
  // F-1164 (ADR 1289): the two views' sections, and the view shown by the last commit
  const sectionA = useRef<HTMLElement | null>(null);
  const sectionB = useRef<HTMLElement | null>(null);
  // the end of a press renews the pair, so that the views are ordered and moved on again
  const pressed = usePressIn(sectionA, sectionB, useCallback(() => setPair((p) => ({ ...p })), []));
  const shown = useRef<Slot>(now.front);
  // Asked in the render that would swap them, which is one task with its commit: no press can come between.
  const front: Slot = pressed.current && now[shown.current] !== null ? shown.current : now.front;
  const carried = useRef<number | null>(null);
  if (front !== shown.current) {
    const old = (shown.current === 'a' ? sectionA : sectionB).current;
    const at = document.activeElement;
    carried.current = old && at && old.contains(at) ? focusStops(old).indexOf(at as HTMLElement) : null;
  }
  useLayoutEffect(() => {
    if (front === shown.current) return;
    const [old, next] = front === 'a' ? [sectionB.current, sectionA.current] : [sectionA.current, sectionB.current];
    shown.current = front;
    const i = carried.current;
    carried.current = null;
    if (i === null || !next) return;
    // the same control of the view now shown, or its frame where the two do not have the same controls
    const was = old ? focusStops(old)[i] : undefined;
    const twin = focusStops(next)[i];
    const same = was && twin && twin.tagName === was.tagName && twin.className === was.className;
    const to = same ? twin : next.querySelector<HTMLElement>('.fv-frame');
    to?.focus({ preventScroll: true });
  }, [front]);
  useEffect(() => {
    // a swap waits for the end of a press: the view still shown is the one that `now` would move
    if (front !== now.front) return;
    const next = nextPair(now, settled.run === run ? settled : { run, a: null, b: null }, n, active);
    if (next !== now) setPair(next);
  }, [now, settled, run, n, active]);
  if (store === null || n === 0) return null;
  const order: readonly Slot[] = now.front === 'a' ? ['a', 'b'] : ['b', 'a'];
  return (
    <>
      {(front === now.front ? order : [...order].reverse()).map((k) => {
        const s = now[k];
        if (s === null) return null;
        const onSettled = k === 'a' ? onA : onB;
        return picture ? (
          <FieldViewport key={k} store={store} snapshot={s.snapshot} field={field} reopen={s.reopen} picture={picture} onSettled={onSettled} camera={camera} choices={choices} sectionOut={k === 'a' ? sectionA : sectionB} />
        ) : (
          <FieldViewport key={k} store={store} snapshot={s.snapshot} field={field} reopen={s.reopen} onSettled={onSettled} camera={camera} choices={choices} sectionOut={k === 'a' ? sectionA : sectionB} />
        );
      })}
    </>
  );
}

/** F-1164 (ADR 1289): what can hold the keyboard focus in a field view, in document order. */
const focusStops = (section: HTMLElement): HTMLElement[] => Array.from(section.querySelectorAll<HTMLElement>('button, input, select, textarea, a[href], [tabindex]'));

/**
 * F-1164 (ADR 1289): whether a press is down in one of the two sections: a pointer, or Enter or Space on a control.
 * `over` is called once a press is over, in a task after its release, so that the click of that release comes first.
 */
function usePressIn(a: { readonly current: HTMLElement | null }, b: { readonly current: HTMLElement | null }, over: () => void): { readonly current: boolean } {
  const pressed = useRef(false);
  useEffect(() => {
    let after: ReturnType<typeof setTimeout> | undefined;
    const down = (e: Event) => {
      if (e instanceof KeyboardEvent && e.key !== 'Enter' && e.key !== ' ') return;
      const t = e.target as Node | null;
      if (!t || !(a.current?.contains(t) || b.current?.contains(t))) return;
      clearTimeout(after);
      pressed.current = true;
    };
    const up = () => {
      if (!pressed.current) return;
      clearTimeout(after);
      after = setTimeout(() => {
        pressed.current = false;
        over();
      }, 0);
    };
    const starts = ['pointerdown', 'keydown'];
    const ends = ['pointerup', 'pointercancel', 'keyup', 'blur'];
    for (const t of starts) window.addEventListener(t, down, true);
    for (const t of ends) window.addEventListener(t, up, t !== 'blur');
    return () => {
      clearTimeout(after);
      for (const t of starts) window.removeEventListener(t, down, true);
      for (const t of ends) window.removeEventListener(t, up, t !== 'blur');
    };
  }, [a, b, over]);
  return pressed;
}

/** F-1148 (ADR 1049): the two field views of a followed panel, `front` the one shown; each at a snapshot, read with `reopen`. */
type Slot = 'a' | 'b';
type Pair = { readonly run: string; readonly front: Slot; readonly a: { readonly snapshot: number; readonly reopen: number } | null; readonly b: { readonly snapshot: number; readonly reopen: number } | null };
/** The snapshot each field view last finished with (FieldViewport's onSettled). */
type Settled = { readonly run: string; readonly a: number | null; readonly b: number | null };

/**
 * F-1148 (ADR 1049): the next state of a followed panel's two field views; `p` itself when nothing changes. The view
 * shown (front) is never moved: the other (back) makes the picture of a newer snapshot out of sight and is not moved
 * before it has finished with it; then, if its snapshot is newer than the front's, it is shown in the front's place.
 * While the run is live (or the store holds a snapshot newer than the one shown) the back view exists, made at the
 * shown snapshot so that it is ready for the next; once the run is not live and the shown snapshot is the last, it goes.
 */
function nextPair(p: Pair, settled: Settled, n: number, active: boolean): Pair {
  if (p[p.front] === null || n === 0) return p;
  const fk = p.front;
  const bk: Slot = fk === 'a' ? 'b' : 'a';
  const front = p[fk]!;
  const back = p[bk];
  const latest = n - 1;
  const backDone = back !== null && settled[bk] === back.snapshot;
  if (back !== null && backDone && back.snapshot > front.snapshot) return { ...p, front: bk };
  if (latest > front.snapshot && (back === null || backDone)) return { ...p, [bk]: { snapshot: latest, reopen: n } };
  if (active && back === null) return { ...p, [bk]: { snapshot: front.snapshot, reopen: n } };
  if (!active && back !== null && backDone && latest === front.snapshot) return { ...p, [bk]: null };
  return p;
}

/**
 * F-1153 (ADR 1058 D2): the button that shows and hides a panel's or a step's audit layer (its change line, its facts),
 * hidden at rest (G17: one click away).
 */
function AuditToggle({ of, open, onToggle }: { of: string; open: boolean; onToggle: () => void }) {
  return (
    <button type="button" className="cv-audit" aria-label={`Provenance of ${of}`} aria-expanded={open} onClick={onToggle}>
      ⓘ
    </button>
  );
}

/**
 * F-979: the latest change of what a panel shows: the command, who made it, and why when the entry says. F-1153 (ADR
 * 1058 D2): hidden at rest, shown by its panel's ⓘ button (`of`, the panel's title or kind, names it).
 */
function ChangeLine({ entry, setting, of }: { entry: ChangeEntry | null; setting?: string | undefined; of: string }) {
  const [open, setOpen] = useState(false);
  if (!entry) return null;
  const actor = actorOf(entry);
  const values = setting ? settingChange(entry, setting) : null;
  const who = entry.who ?? entry.kind;
  return (
    <>
    <AuditToggle of={of} open={open} onToggle={() => setOpen((o) => !o)} />
    <p
      hidden={!open}
      className="cv-change"
      data-words="data"
      data-n={entry.n}
      data-who={who}
      data-actor={actor?.client}
      data-pid={actor?.pid ?? undefined}
      data-reason={entry.reason ?? undefined}
      data-old={values ? JSON.stringify(values.old) : undefined}
      data-new={values ? JSON.stringify(values.new) : undefined}
    >
      {who}
      {actor && ` by ${actor.client}${actor.pid !== null ? ` (pid ${actor.pid})` : ''}`}
      {values && `: ${JSON.stringify(values.old)} to ${JSON.stringify(values.new)}`}
      {entry.reason && <span className="cv-change-reason">: {entry.reason}</span>}
    </p>
    </>
  );
}

/** The case file of the project, in the folder's own separator (the service reads it as `session.create {path}`). */
function caseFile(folder: string, kase: string): string {
  const sep = folder.includes('\\') && !folder.includes('/') ? '\\' : '/';
  return [folder.replace(/[\\/]+$/, ''), ...kase.split('/')].join(sep);
}

/**
 * F-979: the picture of a case's mesh, drawn by the case editor's MeshPreview on a service session made from the case
 * file. A new session (and so a new picture, MeshPreview keyed by it) whenever the feed reports a change of the case's
 * mesh; the session before it is closed once the new one is made, the last when the panel goes.
 */
function CaseMeshPanel({ view, panel }: { view: ProjectView; panel: CanvasPanel }) {
  const title = panel.title;
  const entry = useMemo(() => changeOf(panel, view.changes), [panel, view.changes]);
  const build = entry?.n ?? 0;
  const kase = panel.case ?? '';
  const [made, setMade] = useState<{ session: string; build: number } | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  const current = useRef<string | null>(null);
  useEffect(() => {
    let alive = true;
    void dispatch('session.create', { path: caseFile(view.folder, kase) }, { undo: false }).then((r) => {
      const s = r.ok ? (r.result as { session?: unknown }).session : null;
      if (typeof s !== 'string') {
        if (alive) setFailure(r.ok ? 'session.create answered without a session' : r.error.message);
        return;
      }
      if (!alive) {
        void dispatch('session.close', { session: s }, { undo: false });
        return;
      }
      const old = current.current;
      current.current = s;
      setMade({ session: s, build });
      setFailure(null);
      if (old) void dispatch('session.close', { session: old }, { undo: false });
    });
    return () => {
      alive = false;
    };
  }, [view.folder, kase, build]);
  useEffect(
    () => () => {
      if (current.current) void dispatch('session.close', { session: current.current }, { undo: false });
      current.current = null;
    },
    [],
  );
  return (
    <div className="cv-mesh" data-mesh-build={made?.build ?? undefined}>
      {made && <MeshPreview key={made.session} session={made.session} folder={view.folder} settingsEpoch={0} />}
      {failure && <SlotException text={`The mesh of ${kase} could not be read: ${failure}`} />}
      <ChangeLine entry={entry} of={title ?? 'mesh'} />
    </div>
  );
}

/** F-979: one setting's value as the engine read it (read_view `settings`), with its latest change. */
function SettingPanel({ view, panel, index, canvas }: { view: ProjectView; panel: CanvasPanel; index: number; canvas: CanvasView }) {
  const got = canvas.settings?.find((s) => s.panel === index) ?? null;
  const entry = useMemo(() => changeOf(panel, view.changes), [panel, view.changes]);
  const value = got && got.error === undefined ? JSON.stringify(got.value) : null;
  const path = panel.setting ?? '';
  // F-1153 (ADR 1058 D1): a number through SlotKpi, a string or a boolean as its text, anything else in the provenance
  const shown = got && got.error === undefined ? settingGlance(got.value) : null;
  return (
    <div className="cv-setting" data-setting={panel.setting} data-value={value ?? undefined}>
      <div className="cv-setting-value" data-words="data">
        {got && got.error === undefined && typeof got.value === 'number' ? (
          <SlotKpi label={path} value={got.value} />
        ) : (
          <>
            <SlotLabel label={path} />
            {shown !== null && (
              <>
                {' '}
                <span className="gl-value">{shown}</span>
              </>
            )}
            {value !== null && shown === null && <SlotProvenance facts={{ value }} />}
          </>
        )}
      </div>
      {got?.error !== undefined && <SlotException text={got.error} />}
      <ChangeLine entry={entry} setting={panel.setting} of={panel.title ?? path} />
    </div>
  );
}

/**
 * The run's residual lines, or one monitor's line, as the run workspace's time panel draws them. F-979: read again
 * whenever the run's state or step changes (the key of the run workspace's useSeries), and a panel of a case follows
 * the newest run of the case.
 */
function SeriesPanel({ view, panel }: { view: ProjectView; panel: CanvasPanel }) {
  const run = panelRun(panel, view.runs.items);
  const monitor = panel.kind === 'monitor' ? (panel.monitor ?? '') : null;
  const row = useMemo(() => (run === null ? null : (runRows(view.runs.items, view.runDetails, view.runDetailErrors).find((r) => r.id === run) ?? null)), [run, view.runs.items, view.runDetails, view.runDetailErrors]);
  const live = row ? `${row.state}/${row.step}` : '';
  const [got, setGot] = useState<{ run: string; series: RunSeries | null; version: number }>({ run: '', series: null, version: 0 });
  useEffect(() => {
    if (run === null || row?.state === 'queued') return;
    let alive = true;
    void runSeries(run).then((r) => {
      if (alive && r.ok) setGot((g) => ({ run, series: r.result, version: g.version + 1 }));
    });
    return () => {
      alive = false;
    };
    // the run is named by its id; `live` changes with its state and step
  }, [run, live]);
  const series = got.run === run ? got.series : null;
  const residuals = useSeriesMap(series, got.version, residualStyles, 'residual');
  const monitors = useSeriesMap(series, got.version, (n) => new Map(n.map((k) => [k, MONITOR_STYLE])), 'monitor', monitor ?? '');
  const line = monitor === null ? null : (series?.series.find((s) => s.kind === 'monitor' && s.name === monitor) ?? null);
  const last = line && line.x.length > 0 ? { step: line.x[line.x.length - 1]!, value: line.y[line.y.length - 1]! } : null;
  const entry = useMemo(() => changeOf(panel, view.changes, run), [panel, view.changes, run]);
  return (
    <div className="cv-series" data-run={run ?? undefined} data-state={row?.state} data-last-step={last?.step} data-last-value={last ? String(last.value) : undefined}>
      {monitor === null ? (
        <PlotFrame series={residuals} version={got.version} log xCaption="iteration" height={120} />
      ) : (
        <PlotFrame series={monitors} version={got.version} log={false} xCaption="iteration" height={80} />
      )}
      <ChangeLine entry={entry} of={panel.title ?? (monitor === null ? 'residuals' : monitor)} />
    </div>
  );
}
