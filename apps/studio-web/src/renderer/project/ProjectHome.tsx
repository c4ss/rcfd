// The project home:
// the window with no project open (open a folder, the recent list) and the home of an open project folder: one ruled
// index of what the folder holds, as the engine answers it, and a lane of every change the engine's feed reports.
//
// The renderer keeps no project state: everything shown comes in the state the main process pushes on the
// project part of the port (through ./door.ts, src/shared/project.ts), and the page only filters it for display.
import { lazy, Suspense, useEffect, useMemo, useState, type ReactNode } from 'react';
import type {
  CaseEntry,
  ChangeEntry,
  Listing,
  MeshEntry,
  NoteEntry,
  OpenFailure,
  ProjectState,
  ProjectView,
  RecentProject,
  RunActionResult,
} from '../../shared/project.js';
import { Button, Dash, EmptyMark, IconButton, Quiet, SegmentedToggle, StateMark, StatePictogram, Tabs, TextField, Unavailable } from '../ui/index.js';
import { baseName, clock, dateTime, inFolder, kilobytes, sourceWord } from './format.js';
import { RunsView } from '../runs/RunsView.js';
import { runRows, shownState, timeIsQuiet, timeNote, timeText, unknownWord, type RunRow } from '../runs/model.js';
import { cancelOpening, projectActions, watchProjectState } from './door.js';
import { useWorkWhile, WorkProgress } from '../work/WorkProgress.js';
import { ListTable, type ListColumn } from '../ui/ListTable.js';
import { caseHash } from '../case/hash.js';
import { closeProject } from '../case/closeGuard.js';
import { CaseRunButton, RunFailure } from '../runs/RunControls.js';
import { ClaudeActivity, ClaudeCodeIcons, ClaudeCodePanel } from './claudeCode.js';
import { requestCommand, useCommandFact, useCommandHandlers } from '../commands/host.js';
// A folder the engine refused as no project
import { NotAProjectYet } from './NotAProject.js';
import { DataFiles, DesignsGroup, UnsavedMark, isCaseFile, useUnsavedCases } from './HomeExtras.js';
import { STUDIO_SETTINGS_HASH } from '../studio-settings/hash.js';
import { UndoControls } from '../history/UndoControls.js';
import { isTerminalState } from '../../shared/actions/runs.js';
import { TrashButton, TrashGroup, caseTarget, resultsTarget, runTarget, trashScope } from './Trash.js';
import { isOneOf } from '../../shared/json.js';
import { ALL_KEYS, AllCount, Count, EngineCount, FirstOf, ISSUES_READ, KindCount, MoreCount, ShownCount, countKeys, filesKey, runsKey } from './HomeCounts.js';
import { openMember } from '../provenance/index.js';
import './project.css';

// The run workspace, loaded on demand (it brings three.js), so the project home costs nothing more at start
const RunWorkspace = lazy(() => import('../workspace/RunWorkspace.js'));
// Claude's canvas, loaded on demand (its field and run panels bring three.js)
const Canvas = lazy(() => import('../canvas/Canvas.js'));

let reported = false;

/** Tells the main process, once, that the view is in the document and one animation frame has passed (P10). */
function reportReady(): void {
  if (reported) return;
  reported = true;
  requestAnimationFrame(() => {
    void window.studio.request('app.ready', {});
  });
}

function useProjectState(): ProjectState | null {
  const [state, setState] = useState<ProjectState | null>(null);
  useEffect(() => watchProjectState(setState), []);
  return state;
}

const actions = projectActions;

/** The scope of the project home's works (opening a project) in the work tracker. */
const WORK_SCOPE = 'project-home';

/** The Unavailable chips' reason when there is no engine; the notice below them says what was looked for and what is missing. */
const NOT_CONFIGURED_SHORT = 'The Studio has no engine to open projects with.';

export function ProjectHome() {
  useEffect(reportReady, []);
  const state = useProjectState();
  const project = state?.project ?? null;
  // An opening shows its progress and Cancel after PROGRESS_AFTER_MS; Cancel keeps what was open before
  useWorkWhile(
    state?.opening != null,
    { kind: 'project.open', scope: WORK_SCOPE, label: `Opening project ${state?.opening ?? ''}`, word: 'Opening project', onCancel: cancelOpening },
    state?.opening ?? '',
  );
  // The "Use with Claude Code" panel, opened from its icon in the band or from the palette
  const [claudeOpen, setClaudeOpen] = useState(false);
  useCommandHandlers({ 'claude_code.show': { run: () => setClaudeOpen(true) } });
  return (
    <div className="ph-page">
      <header className="ph-top">
        <div className="ph-brand">
          rcfd <span>Studio</span>
        </div>
        {project && <ProjectBand project={project} state={state} claudeOpen={claudeOpen} setClaudeOpen={setClaudeOpen} />}
        {/* The command palette, also from the pointer */}
        <div className="ph-top-commands">
          {/* The Studio's settings (the theme among them), an icon with no word at rest */}
          <IconButton variant="ghost" icon="settings" label="Settings" onPress={() => void (location.hash = STUDIO_SETTINGS_HASH)} />
          {/* (approved 2026-11-17): the shortcut is the button's description, not part of its name or text */}
          <Button variant="ghost" onPress={() => requestCommand('palette.open')} aria-keyshortcuts="Control+K" aria-describedby="ph-commands-keys">
            Commands
          </Button>
          <span className="ph-top-key sr-only" id="ph-commands-keys">
            Ctrl+K
          </span>
        </div>
      </header>
      <main className="ph-main">
        {project && claudeOpen && <ClaudeCodePanel folder={project.folder} onClose={() => setClaudeOpen(false)} />}
        {project && state ? <OpenProject view={project} state={state} /> : <NoProject state={state} />}
      </main>
      <footer className="ph-foot">
        <span data-words="disclaimer">Early-stage software. Not validated for engineering decisions or for safety-critical use. No warranty.</span>
        {/* The footer's normal facts are said to readers; the disclaimer is the only standing text */}
        <Quiet>{project ? 'Read through the engine, read-only; runs started through the runner' : 'rcfd Studio'}</Quiet>
      </footer>
    </div>
  );
}

/** The header band's part for an open project: its tab, its actions, and its live word, Claude Code icons and Close. */
function ProjectBand({ project, state, claudeOpen, setClaudeOpen }: { project: ProjectView; state: ProjectState | null; claudeOpen: boolean; setClaudeOpen: (open: boolean) => void }) {
  const canOpen = state === null || state.engine.configured;
  return (
    <>
      <div className="ph-ptab" title={project.folder} data-words="data">
        {project.info?.name ?? baseName(project.folder)}
      </div>
      <div className="ph-top-actions">
        <WorkProgress scope={WORK_SCOPE} placement="band" />
        {canOpen ? (
          <Button variant="ghost" icon="plus" onPress={actions.pick} isDisabled={state?.opening != null}>
            Open project…
          </Button>
        ) : (
          <Unavailable label="Open project…" reason={NOT_CONFIGURED_SHORT} />
        )}
        <Button variant="ghost" onPress={() => void (location.hash = '#/settings')}>
          Case settings
        </Button>
        <Button variant="ghost" icon="plus" onPress={() => void (location.hash = caseHash.new)}>
          New case
        </Button>
      </div>
      <div className="ph-top-right">
        <LiveWord view={project} />
        <ClaudeCodeIcons open={claudeOpen} onOpenChange={setClaudeOpen} />
        <IconButton variant="ghost" icon="close" label="Close project" onPress={() => void closeProject()} />
      </div>
    </>
  );
}

function LiveWord({ view }: { view: ProjectView }) {
  return view.liveness.live ? (
    // Live is the normal state: the mark alone, the word its name and tooltip
    <span className="ph-live" role="status" aria-label="Live" title="Live: what the folder holds is kept up to date as the engine reports changes">
      <span className="ph-live-mark" aria-hidden="true" />
    </span>
  ) : (
    <span className="ph-live ph-live--off" role="status" data-words="exception">
      <StatePictogram state="failed" />
      Not live
    </span>
  );
}

// ---- no project open

function NoProject({ state }: { state: ProjectState | null }) {
  const engine = state?.engine;
  return (
    <div className="ph-empty">
      <section className="ph-empty-main" aria-labelledby="ph-title">
        {/* No project open is the normal first state: the action carries it; what a project is, is said to readers */}
        <h1 id="ph-title" className="sr-only">
          No project open
        </h1>
        <Quiet id="ph-what">
          A project is a folder that holds an rcfd-project.json and the folders cases, meshes, runs and notes. The Studio reads it through the engine,
          changes nothing in it, and shows what Claude Code, the CLI or an editor change there as it happens.
          {engine?.configured ? ` Projects are read by ${engine.path}, without writing.` : ''}
        </Quiet>
        <div className="ph-empty-actions">
          {engine === undefined || engine.configured ? (
            <>
              <Button variant="primary" icon="plus" onPress={actions.pick} isDisabled={state?.opening != null} aria-describedby="ph-what">
                Open project folder…
              </Button>
              {/* The engine makes the project (rcfd project init), then it opens.: an icon at rest, its name
                  and tooltip "New project…", so the empty home keeps its budget of six words */}
              <IconButton icon="new-project" label="New project…" onPress={actions.create} isDisabled={state?.opening != null} aria-describedby="ph-new-what" />
              <Quiet id="ph-new-what">Choose or make a folder; the engine makes it a project, and it opens.</Quiet>
            </>
          ) : (
            <>
              <Unavailable label="Open project folder…" reason={NOT_CONFIGURED_SHORT} />
              <Unavailable label="New project…" reason={NOT_CONFIGURED_SHORT} />
            </>
          )}
        </div>
        {engine && !engine.configured && (
          <Notice title="Projects cannot be opened yet">
            <p>{engine.reason}</p>
          </Notice>
        )}
        <WorkProgress scope={WORK_SCOPE} placement="inline" />
        {state?.failure && <FailureNotice failure={state.failure} recent={state.recent} />}
      </section>
      <section className="ph-recent" aria-labelledby="ph-recent-title">
        <h2 id="ph-recent-title" className="ph-section-title sr-only">
          Recent projects
        </h2>
        {!state || state.recent.length === 0 ? (
          <EmptyMark text="No recent projects. The folders you open appear here, the latest first." />
        ) : (
          <ul className="ph-recent-list">
            {state.recent.map((r) => (
              <RecentRow key={r.path} r={r} canOpen={state.engine.configured && state.opening === null} />
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}

function RecentRow({ r, canOpen }: { r: RecentProject; canOpen: boolean }) {
  const name = baseName(r.path);
  return (
    <li className={`ph-recent-row${r.exists ? '' : ' ph-recent-row--gone'}`}>
      <div className="ph-recent-text">
        <span className="ph-recent-name" data-words="data">{name}</span>
        <span className="ph-recent-path" data-words="data">{r.path}</span>
      </div>
      <span className="ph-recent-when">
        {r.exists ? (
          <>
            <Quiet>opened </Quiet>
            <span data-words="data">{dateTime(r.opened)}</span>
          </>
        ) : (
          <span data-words="exception">
            <StateMark state="failed" label="Not found" />
          </span>
        )}
      </span>
      <div className="ph-recent-actions">
        {r.exists && canOpen ? (
          <Button onPress={() => actions.open(r.path)} aria-label={`Open ${name}`}>
            Open
          </Button>
        ) : (
          <Unavailable
            label="Open"
            reason={
              r.exists
                ? 'Projects cannot be opened: the Studio has no engine (the project home says why).'
                : 'The folder is not there any more: it may have been moved, renamed or deleted.'
            }
          />
        )}
        <IconButton variant="ghost" icon="close" label={`Forget ${name}`} onPress={() => actions.forget(r.path)} />
      </div>
    </li>
  );
}

function Notice({ title, children, failed }: { title: string; children: ReactNode; failed?: boolean }) {
  return (
    <div className={`ph-notice${failed ? ' ph-notice--failed' : ''}`} role={failed ? 'alert' : 'note'} data-words="exception">
      <p className="ph-notice-title">
        {failed && <StatePictogram state="failed" />}
        {title}
      </p>
      {children}
    </div>
  );
}

const FAILURE_TITLE: Record<OpenFailure['kind'], string> = {
  not_configured: 'Failed to open: no project server',
  not_found: 'Failed to open: folder not found',
  not_a_project: 'Failed to open: not an rcfd project',
  engine: 'Failed to open: the engine could not read the folder',
  not_created: 'Failed to make the project',
};

function FailureNotice({ failure, recent }: { failure: OpenFailure; recent: readonly RecentProject[] }) {
  const inRecent = recent.some((r) => r.path === failure.folder);
  return (
    <>
      <Notice title={FAILURE_TITLE[failure.kind]} failed>
        <p>{failure.message}</p>
        {failure.detail && (
          <p className="ph-detail">
            <span className="ph-detail-caption">The engine said</span>
            {failure.detail}
          </p>
        )}
        <div className="ph-notice-actions">
          {failure.kind !== 'not_configured' && <Button onPress={actions.pick}>Choose another folder…</Button>}
          {failure.kind === 'not_found' && inRecent && <Button onPress={() => actions.forget(failure.folder)}>Forget this folder</Button>}
          <Button variant="ghost" onPress={actions.dismiss}>
            Dismiss
          </Button>
        </div>
      </Notice>
      {/* What the folder is missing and the next step, beside the failure */}
      {failure.kind === 'not_a_project' && <NotAProjectYet failure={failure} />}
    </>
  );
}

// ---- an open project

type Kind = 'all' | 'cases' | 'meshes' | 'runs' | 'notes';

const DESCRIBE: Record<Exclude<Kind, 'all'>, string> = {
  cases: 'settings files the solver reads',
  meshes: 'mesh files and recipes the cases name',
  runs: 'one folder per run, kept by the runner',
  notes: 'free text',
};

type View = 'home' | 'runs' | 'workspace' | 'canvas';

/** Puts the focus on the first element that matches, once the view has changed. */
function focusLater(...selectors: string[]): void {
  requestAnimationFrame(() =>
    requestAnimationFrame(() => {
      for (const sel of selectors) {
        const el = document.querySelector<HTMLElement>(sel);
        if (el) { el.focus(); return; }
      }
    }),
  );
}

const KINDS: readonly Kind[] = ['all', 'cases', 'meshes', 'runs', 'notes'];
const VIEWS: readonly View[] = ['home', 'runs', 'workspace', 'canvas'];

/** The views' display state: the tab, the selected run, the file shown on Home and the palette's Compare runs, with the palette's commands of these views. */
function useProjectViews(view: ProjectView) {
  const [tab, setTab] = useState<View>('home');
  // the selected run belongs to the project view, so it survives a switch of view; it is display state, not project state
  const [run, setRun] = useState<string | null>(null);
  // A file the Claude Code activity line links, shown on Home (n changes on every request)
  const [focus, setFocus] = useState<{ path: string; n: number } | null>(null);
  // The palette's Compare runs, handed to the run workspace (`n` changes on every request)
  const [compareReq, setCompareReq] = useState<{ run: string; n: number } | null>(null);
  // A view a client shows (show_view) brings the canvas to the front, once per showing
  const canvasId = view.canvas?.id ?? null;
  useEffect(() => {
    if (canvasId !== null) setTab('canvas');
  }, [canvasId]);
  const openFile = (p: string) => {
    setFocus((f) => ({ path: p, n: (f?.n ?? 0) + 1 }));
    setTab('home');
  };
  // The command palette's commands of these views (src/shared/commands/studio.ts), and the run selected in Runs
  // for the palette to offer first
  useCommandFact('selectedRun', run);
  useCommandHandlers({
    'go.home': {
      run: () => {
        setTab('home');
        focusLater('.ph-views [role="tab"][aria-selected="true"]');
      },
    },
    'go.runs': {
      run: (a) => {
        if (typeof a['run'] === 'string') setRun(a['run']);
        setTab('runs');
        focusLater('.ph-views [role="tab"][aria-selected="true"]');
      },
    },
    'home.show_path': { run: (a) => (typeof a['path'] === 'string' ? openFile(a['path']) : undefined) },
    'workspace.compare': {
      run: (a) => {
        const other = a['run'];
        if (typeof other === 'string') setCompareReq((c) => ({ run: other, n: (c?.n ?? 0) + 1 }));
        setTab('workspace');
        focusLater('.cmp-other button', '.ph-views [role="tab"][aria-selected="true"]');
      },
    },
  });
  // A case run from the home is followed in the Runs view
  const onStarted = (id: string) => {
    setRun(id);
    setTab('runs');
  };
  return { tab, setTab, run, setRun, focus, compareReq, onStarted };
}

/**
 * An open project: three views under the header band, Home, Runs and the run
 * workspace, which share the selected run. The header's Claude Code activity line opens
 * a run in Runs or shows a file on Home through the handlers registered here (`go.runs`, `home.show_path`).
 */
function OpenProject({ view, state }: { view: ProjectView; state: ProjectState }) {
  const v = useProjectViews(view);
  const notLive = !view.liveness.live && <NotLive view={view} />;
  return (
    <div className="ph-open">
      <Tabs
        aria-label="Project views"
        className="ph-views"
        selected={v.tab}
        onChange={(t) => {
          if (isOneOf(VIEWS, t)) v.setTab(t);
        }}
        items={[
          { id: 'home', label: 'Home', panel: <HomeBody view={view} state={state} onStarted={v.onStarted} focus={v.focus} /> },
          {
            id: 'runs',
            label: 'Runs',
            panel: (
              <div className="ph-runs">
                {state.failure && <FailureNotice failure={state.failure} recent={state.recent} />}
                {notLive}
                <RunsView view={view} selected={v.run} onSelect={v.setRun} onOpenWorkspace={() => v.setTab('workspace')} />
              </div>
            ),
          },
          {
            id: 'workspace',
            label: 'Workspace',
            panel: (
              <div className="ph-runs">
                {notLive}
                <Suspense fallback={<p className="ph-empty-line">Opening the run workspace…</p>}>
                  <RunWorkspace view={view} selected={v.run} onSelect={v.setRun} compareRequest={v.compareReq} />
                </Suspense>
              </div>
            ),
          },
          ...canvasItem(view, notLive),
        ]}
      />
    </div>
  );
}

/** The Canvas view, when a client shows one. */
function canvasItem(view: ProjectView, notLive: ReactNode) {
  if (!view.canvas) return [];
  return [
    {
      id: 'canvas',
      label: 'Canvas',
      panel: (
        <div className="ph-runs">
          {notLive}
          <Suspense fallback={<p className="ph-empty-line">Opening the canvas…</p>}>
            <Canvas view={view} canvas={view.canvas} />
          </Suspense>
        </div>
      ),
    },
  ];
}

/** Home's filter by name and by kind; a file the Claude Code activity line links is shown by filtering the index to it. */
function useHomeFilter(view: ProjectView, focus: { path: string; n: number } | null | undefined) {
  const [kind, setKind] = useState<Kind>('all');
  const [filter, setFilter] = useState('');
  useEffect(() => {
    if (!focus) return;
    setKind('all');
    setFilter(focus.path);
  }, [focus]);
  const q = filter.trim().toLowerCase();
  const match = (...texts: string[]) => q === '' || texts.some((t) => t.toLowerCase().includes(q));
  const lists = {
    cases: view.cases.items.filter((c) => match(c.path)),
    meshes: view.meshes.items.filter((m) => match(m.path, ...m.used_by)),
    runs: view.runs.items.filter((r) => match(r.id, r.case, r.state)),
    notes: view.notes.items.filter((n) => match(n.path)),
  };
  const shown = (k: Exclude<Kind, 'all'>) => kind === 'all' || kind === k;
  const nothing = q !== '' && (['cases', 'meshes', 'runs', 'notes'] as const).every((k) => !shown(k) || lists[k].length === 0);
  return { kind, setKind, filter, setFilter, q, match, lists, shown, nothing };
}

type HomeFilter = ReturnType<typeof useHomeFilter>;

function HomeBody({
  view,
  state,
  onStarted,
  focus,
}: {
  view: ProjectView;
  state: ProjectState;
  onStarted: (run: string) => void;
  focus?: { path: string; n: number } | null;
}) {
  const [runFailure, setRunFailure] = useState<RunActionResult | null>(null);
  const onRunResult = (r: RunActionResult) => {
    if (r.ok && r.request.run) onStarted(r.request.run);
    else setRunFailure(r);
  };
  const f = useHomeFilter(view, focus);
  return (
    <div className="ph-home" onClick={openMember}>
      <HomeStrip view={view} />
      {view.infoError && (
        <Notice title="Failed to read the project's description" failed>
          <p>{view.infoError}</p>
        </Notice>
      )}
      {state.failure && <FailureNotice failure={state.failure} recent={state.recent} />}
      {!view.liveness.live && <NotLive view={view} />}
      {runFailure && !runFailure.ok && <RunFailure failure={runFailure.failure} onDismiss={() => setRunFailure(null)} />}
      <HomeTools view={view} state={state} f={f} />
      <div className="ph-work">
        <HomeIndex view={view} f={f} onRunResult={onRunResult} />
        <ChangesLane view={view} />
      </div>
    </div>
  );
}

/** The project's name and the folder's facts, and what Claude Code changed last. */
function HomeStrip({ view }: { view: ProjectView }) {
  const info = view.info;
  return (
    <section className="ph-strip" aria-labelledby="ph-name">
      <h1 id="ph-name" className="ph-name" data-words="data">
        {info?.name ?? baseName(view.folder)}
      </h1>
      <dl className="ph-facts">
        <Fact caption="Folder" plain>
          {view.folder}
        </Fact>
        {/* The folder's normal facts are said to readers; issues and a migrated format speak */}
        {info && <InfoFacts info={info} />}
        <Fact caption="Read by" quiet>
          {view.engine.name} {view.engine.version}, read-only
        </Fact>
      </dl>
      {/* What Claude Code changed last, one quiet line at the strip's end */}
      <ClaudeActivity view={view} />
    </section>
  );
}

function InfoFacts({ info }: { info: NonNullable<ProjectView['info']> }) {
  return (
    <>
      <Fact caption="Created" quiet>
        {dateTime(info.created)}
      </Fact>
      <Fact caption="Created with" quiet>
        {info.solver_version_created}
      </Fact>
      <Fact caption="Folder format" quiet={info.migrated_from === null}>
        {info.schema_version}
        {info.migrated_from !== null ? ` (read from ${info.migrated_from})` : ''}
      </Fact>
      <Fact caption="Issues" quiet={info.issues_total === 0}>
        {info.issues_total === 0 ? 'none' : info.issues_total}
      </Fact>
    </>
  );
}

function HomeTools({ view, state, f }: { view: ProjectView; state: ProjectState; f: HomeFilter }) {
  const total = view.cases.total + view.meshes.total + view.runs.total + view.notes.total;
  // the counts' provenance: a segment names those of its kind, a click opens one outside a button
  const counted = (k: Exclude<Kind, 'all'>) => ({ count: view[k].total, counted: <KindCount view={view} kind={k} pkey={`home:seg:${k}`} value={view[k].total} />, provenance: countKeys(view, k) });
  return (
    <div className="ph-tools">
      <TextField aria-label="Filter by name" placeholder="Filter" value={f.filter} onChange={f.setFilter} className="ph-filter" />
      <SegmentedToggle
        aria-label="Show"
        options={[
          { id: 'all', label: 'All', count: total, counted: <AllCount view={view} value={total} />, provenance: ALL_KEYS },
          { id: 'cases', label: 'Cases', ...counted('cases') },
          { id: 'meshes', label: 'Meshes', ...counted('meshes') },
          { id: 'runs', label: 'Runs', ...counted('runs') },
          { id: 'notes', label: 'Notes', ...counted('notes') },
        ]}
        selected={f.kind}
        onChange={(k) => {
          if (isOneOf(KINDS, k)) f.setKind(k);
        }}
      />
      {state.opening ? (
        <span className="ph-read">
          Opening <span data-words="data">{state.opening}</span>…
        </span>
      ) : (
        <Quiet id="ph-read">Read {clock(view.readAt)}</Quiet>
      )}
      {view.liveness.live && (
        <Button onPress={actions.refresh} aria-describedby="ph-read">
          Read again
        </Button>
      )}
      {/* Undo of a move to the project trash */}
      <UndoControls scope={trashScope(view.folder)} label="moves to the project trash" />
    </div>
  );
}

/** One ruled index of what the folder holds, filtered. */
function HomeIndex({ view, f, onRunResult }: { view: ProjectView; f: HomeFilter; onRunResult: (r: RunActionResult) => void }) {
  const info = view.info;
  const changed = useMemo(() => changedAt(view.changes), [view.changes]);
  const all = f.kind === 'all';
  return (
    <div className="ph-index" role="region" aria-label="What the project folder holds">
      {info && info.issues_total > 0 && <Issues info={info} view={view} />}
      {f.nothing && (
        <div className="ph-nomatch" data-words="exception">
          <p>No entry matches “{f.filter.trim()}”.</p>
          <Button variant="ghost" onPress={() => f.setFilter('')}>
            Clear the filter
          </Button>
        </div>
      )}
      {f.shown('cases') && <CasesGroup view={view} cases={f.lists.cases} q={f.q} changed={changed} onRunResult={onRunResult} />}
      {f.shown('meshes') && <MeshesGroup view={view} meshes={f.lists.meshes} q={f.q} changed={changed} />}
      {f.shown('runs') && <RunsGroup view={view} runs={f.lists.runs} q={f.q} changed={changed} />}
      {all && view.designs && <DesignsGroup view={view} listing={view.designs} engineCount={info?.counts.designs} filter={(p) => f.match(p)} />}
      {f.shown('notes') && <NotesGroup view={view} notes={f.lists.notes} q={f.q} changed={changed} />}
      {all && <TrashGroup view={view} />}
    </div>
  );
}

function CasesGroup({ view, cases, q, changed, onRunResult }: { view: ProjectView; cases: CaseEntry[]; q: string; changed: Map<string, string>; onRunResult: (r: RunActionResult) => void }) {
  // The files of cases/ that are not case files are listed apart; the case editor's unsaved files are marked
  const caseFiles = cases.filter((c) => isCaseFile(c.path));
  const dataFiles = cases.filter((c) => !isCaseFile(c.path));
  const unsaved = useUnsavedCases(view.folder);
  return (
    <Group view={view} id="cases" title="Cases" listing={view.cases} engineCount={view.info?.counts.cases} shown={cases.length} filter={q}>
      {caseFiles.length > 0 && <CasesTable cases={caseFiles} changed={changed} view={view} onRunResult={onRunResult} unsaved={unsaved} />}
      <DataFiles files={dataFiles} changed={changed} />
      {view.cases.total === 0 && !view.cases.error && (
        <Empty text="No cases yet. A case is a settings file (.toml or .json) in cases/. Ask Claude Code to make one (its new_case tool), or copy a case file into the folder; it appears here." />
      )}
    </Group>
  );
}

function MeshesGroup({ view, meshes, q, changed }: { view: ProjectView; meshes: MeshEntry[]; q: string; changed: Map<string, string> }) {
  return (
    <Group view={view} id="meshes" title="Meshes" listing={view.meshes} engineCount={view.info?.counts.meshes} shown={meshes.length} filter={q}>
      {meshes.length > 0 && <MeshesTable meshes={meshes} changed={changed} view={view} />}
      {view.meshes.total === 0 && !view.meshes.error && (
        <Empty text="No mesh files. A case can build its own mesh from its settings, so this is often fine. To use a mesh file (Gmsh, Fluent or OpenFOAM), ask Claude Code to bring it in with import_mesh." />
      )}
    </Group>
  );
}

function NotesGroup({ view, notes, q, changed }: { view: ProjectView; notes: NoteEntry[]; q: string; changed: Map<string, string> }) {
  return (
    <Group view={view} id="notes" title="Notes" listing={view.notes} engineCount={view.info?.counts.notes} shown={notes.length} filter={q}>
      {notes.length > 0 && <NotesTable notes={notes} changed={changed} />}
      {view.notes.total === 0 && !view.notes.error && <Empty text="No notes. Notes are free text in notes/, written by you or by Claude Code (write_note)." />}
    </Group>
  );
}

function RunsGroup({ view, runs, q, changed }: { view: ProjectView; runs: ProjectView['runs']['items']; q: string; changed: Map<string, string> }) {
  return (
    <Group view={view} id="runs" title="Runs" listing={view.runs} engineCount={view.info?.counts.runs} shown={runs.length} filter={q}>
      {runs.length > 0 && <RunsTable runs={runRows(runs, view.runDetails, view.runDetailErrors)} changed={changed} folder={view.folder} />}
      {view.runs.total === 0 && !view.runs.error && (
        <Empty text="No runs yet. A run solves one case and keeps its results in runs/. Run a case from the list above; Claude Code (start_run) and the CLI start the same runs, and theirs appear here as they start." />
      )}
      {view.skippedRuns.length > 0 && <SkippedRuns skipped={view.skippedRuns} />}
    </Group>
  );
}

/** A fact of the folder: `quiet` when it is normal; `plain` when the value says what it is. */
function Fact({ caption, children, quiet, plain }: { caption: string; children: ReactNode; quiet?: boolean; plain?: boolean }) {
  return (
    <div className={quiet ? 'ph-fact sr-only' : 'ph-fact'}>
      <dt className={plain ? 'sr-only' : undefined}>{caption}</dt>
      <dd data-words="data">{children}</dd>
    </div>
  );
}

function NotLive({ view }: { view: ProjectView }) {
  const l = view.liveness;
  if (l.live) return null;
  return (
    <Notice title={l.serverStopped ? 'Live link failed: the project server stopped' : 'Live link failed: the change feed cannot be read'} failed>
      <p>
        {l.reason} What is shown is the folder as read at {clock(view.readAt)}; edits made since then do not appear until the link is back.
      </p>
      <div className="ph-notice-actions">
        <Button onPress={actions.refresh}>{l.serverStopped ? 'Reconnect' : 'Read again'}</Button>
      </div>
    </Notice>
  );
}

function Issues({ info, view }: { info: NonNullable<ProjectView['info']>; view: ProjectView }) {
  return (
    <section className="ph-group" aria-labelledby="ph-g-issues">
      <h2 id="ph-g-issues" className="ph-group-head">
        <span className="ph-group-title">Issues</span>
        <span className="ph-group-count" data-words="data">
          <Count view={view} pkey="home:issues" quantity="issues" value={info.issues_total} file="the project folder" readBy={ISSUES_READ} counted="by the engine: what its check of the folder found" />
        </span>
        <span className="ph-group-what">what the engine found wrong in the folder</span>
      </h2>
      <ul className="ph-issues">
        {info.issues.map((i) => (
          <li key={`${i.path}:${i.message}`}>
            <span className="ph-issue-word">Issue</span>
            <span className="ph-issue-path" data-words="data">{i.path}</span>
            <span data-words="data">{i.message}</span>
          </li>
        ))}
        {info.issues_total > info.issues.length && (
          <li className="ph-more" data-words="data">
            and <MoreCount view={view} pkey="home:issues:more" quantity="issues not listed" total={info.issues_total} listed={info.issues.length} file="the project folder" readBy={`${ISSUES_READ} and issues`} /> more
          </li>
        )}
      </ul>
    </section>
  );
}

function Group<T>({
  view,
  id,
  title,
  listing,
  engineCount,
  shown,
  filter,
  children,
}: {
  view: ProjectView;
  id: Exclude<Kind, 'all'>;
  title: string;
  listing: Listing<T>;
  engineCount: number | undefined;
  shown: number;
  /** The filter's text as it is compared; empty, no filter. */
  filter: string;
  children: ReactNode;
}) {
  const disagree = engineCount !== undefined && listing.error === null && engineCount !== listing.total;
  return (
    <section className="ph-group" aria-labelledby={`ph-g-${id}`} data-group={id}>
      <h2 id={`ph-g-${id}`} className="ph-group-head">
        <span className="ph-group-title">{title}</span>
        <span className="ph-group-count" data-words="data">
          <KindCount view={view} kind={id} pkey={`home:${id}`} value={listing.total} />
        </span>
        {/* What the folder is for is said to readers; a filter's count and a disagreement are shown */}
        <Quiet>
          {id}/ {DESCRIBE[id]}
        </Quiet>
        <span className="ph-group-what">
          {filter !== '' && listing.total > 0 ? (
            <>
              ;{' '}
              <span data-words="data">
                <ShownCount view={view} kind={id} value={shown} filter={filter} />
              </span>{' '}
              shown
            </>
          ) : (
            ''
          )}
          {disagree ? (
            <span data-words="exception">
              ; the engine counts <EngineCount view={view} kind={id} value={engineCount} />
            </span>
          ) : (
            ''
          )}
        </span>
      </h2>
      {listing.error !== null ? (
        <div className="ph-group-error" role="alert" data-words="exception">
          <StateMark state="failed" label={`Failed to list ${title.toLowerCase()}`} />
          <span>{listing.error}</span>
          <Button onPress={actions.refresh}>Read again</Button>
        </div>
      ) : (
        children
      )}
      {listing.error === null && listing.total > listing.items.length && (
        <p className="ph-more" data-words="exception">
          <FirstOf view={view} kind={id} listed={listing.items.length} total={listing.total} />
        </p>
      )}
    </section>
  );
}

/** An empty group at rest: the hatch, its sentence the name and tooltip. */
function Empty({ text }: { text: string }) {
  return <EmptyMark text={text} className="ph-empty-line--group" />;
}

function Changed({ at }: { at: string | undefined }) {
  if (!at) return null;
  return (
    <span className="ph-changed">
      <Quiet>changed </Quiet>
      <span data-words="data">{clock(at)}</span>
    </span>
  );
}

/** Also a canvas panel's view of a case (src/renderer/canvas/Canvas.tsx). */
export function CasesTable({
  cases,
  changed,
  view,
  onRunResult,
  unsaved,
}: {
  cases: readonly CaseEntry[];
  changed: Map<string, string>;
  view: ProjectView;
  onRunResult: (r: RunActionResult) => void;
  unsaved: ReadonlyMap<string, string>;
}) {
  const columns: ListColumn<CaseEntry>[] = [
    {
      head: 'Case file',
      cell: (c) => {
        const session = unsaved.get(c.path);
        return (
          <>
            {inFolder(c.path, 'cases')}
            {session !== undefined && <UnsavedMark path={c.path} session={session} />}
            {c.unread && (
              <span className="ph-unread" data-words="exception">
                <StateMark state="failed" label="failed to read" />
                <span>{c.unread}</span>
              </span>
            )}
          </>
        );
      },
    },
    { head: 'Mesh file', cell: (c) => (c.meshes.length > 0 ? c.meshes.map((m) => inFolder(m, 'meshes')).join(', ') : <Dash words="none in meshes/" />) },
    {
      head: 'Runs',
      num: true,
      cell: (c) => (
        <Count
          view={view}
          pkey={runsKey(c.path)}
          quantity={`runs of ${c.path}`}
          value={c.runs}
          file="runs/"
          readBy="list_runs (rcfd-mcp, read-only), case of each run"
          counted={`by the Studio: the runs of the list whose case is ${c.path}`}
        />
      ),
    },
    { head: 'Last change', hidden: true, className: 'ph-change-cell', cell: (c) => <Changed at={changed.get(c.path)} /> },
    {
      head: 'Edit',
      hidden: true,
      className: 'ph-edit-cell',
      words: () => 'chrome',
      // The case editor opens the file into a service session through the engine
      cell: (c) => (
        <Button variant="chip" onPress={() => void (location.hash = caseHash.open(c.path))} aria-label={`Edit ${c.path}`}>
          Edit
        </Button>
      ),
    },
    { head: 'Run', hidden: true, className: 'rc-case-run', words: () => 'chrome', cell: (c) => <CaseRunButton view={view} casePath={c.path} onResult={onRunResult} /> },
    {
      head: 'Trash',
      hidden: true,
      className: 'ph-trash-cell',
      words: () => 'chrome',
      cell: (c) => <TrashButton folder={view.folder} target={caseTarget(c.path, unsaved.get(c.path))} />,
    },
  ];
  return <ListTable rows={cases} columns={columns} rowKey={(c) => c.path} rowAttrs={(c) => ({ 'data-path': c.path, 'data-provenance': runsKey(c.path) })} />;
}

/** The files of a mesh of several files, as list_meshes counts them. */
function MeshFiles({ view, mesh }: { view: ProjectView; mesh: MeshEntry }) {
  return (
    <>
      <Count view={view} pkey={filesKey(mesh.path)} quantity={`files of ${mesh.path}`} value={mesh.files} file={mesh.path} readBy="list_meshes (rcfd-mcp, read-only), files" counted="by the engine: the files of the mesh" />{' '}
      {mesh.files === 1 ? 'file' : 'files'}
    </>
  );
}

/** Also a canvas panel's view of a mesh. */
export function MeshesTable({ meshes, changed, view }: { meshes: readonly MeshEntry[]; changed: Map<string, string>; view: ProjectView }) {
  const columns: ListColumn<MeshEntry>[] = [
    { head: 'Mesh', cell: (m) => inFolder(m.path, 'meshes') },
    {
      head: 'Kind',
      cell: (m) => (
        <>
          {m.kind === 'openfoam' ? 'OpenFOAM folder, ' : ''}
          {m.kind === 'openfoam' || m.files > 1 ? <MeshFiles view={view} mesh={m} /> : 'file'}
        </>
      ),
    },
    { head: 'Size, kB', num: true, cell: (m) => kilobytes(m.bytes) },
    { head: 'Used by', cell: (m) => (m.used_by.length > 0 ? m.used_by.map((c) => inFolder(c, 'cases')).join(', ') : <Dash words="no case names it" />) },
    { head: 'Last change', hidden: true, className: 'ph-change-cell', cell: (m) => <Changed at={changed.get(m.path)} /> },
  ];
  return <ListTable rows={meshes} columns={columns} rowKey={(m) => m.path} rowAttrs={(m) => ({ 'data-path': m.path })} />;
}

/** Also a canvas table's view of runs. */
export function RunsTable({ runs, changed, folder }: { runs: readonly RunRow[]; changed: Map<string, string>; folder: string }) {
  const columns: ListColumn<RunRow>[] = [
    {
      head: 'Case and run',
      cell: (r) => (
        <>
          <span className="ph-run-case">{inFolder(r.case.replace(/\\/g, '/'), 'cases') || 'case not recorded'}</span>
          <span className="ph-run-id">{r.id}</span>
        </>
      ),
    },
    {
      head: 'State',
      words: (r) => (r.state === 'failed' ? 'exception' : 'chrome'),
      cell: (r) => {
        const picto = shownState(r);
        return picto ? <StateMark state={picto} quiet /> : <span className="ui-state ph-state-word">{unknownWord(r.state)}</span>;
      },
    },
    { head: 'Step', num: true, cell: (r) => r.step },
    // A steady run's solver reports time 0, which is no simulated time; words where the engine has no number
    {
      head: 'Time, s',
      num: true,
      words: (r) => (timeNote(r) === null ? 'data' : timeIsQuiet(timeNote(r)) ? 'chrome' : 'exception'),
      cell: (r) => (timeIsQuiet(timeNote(r)) ? <Dash words={timeText(r)} /> : timeText(r)),
    },
    { head: 'Created', cell: (r) => dateTime(r.created) },
    { head: 'Last change', hidden: true, className: 'ph-change-cell', cell: (r) => <Changed at={changed.get(`run:${r.id}`)} /> },
    // An ended run, or its results, moves to the project trash (the engine refuses one still going)
    {
      head: 'Trash',
      hidden: true,
      className: 'ph-trash-cell',
      words: () => 'chrome',
      cell: (r) =>
        isTerminalState(r.state) && (
          <>
            <TrashButton folder={folder} target={resultsTarget(r.id)} />
            <TrashButton folder={folder} target={runTarget(r.id)} />
          </>
        ),
    },
  ];
  return (
    <ListTable
      className="ph-table ph-table--runs"
      rows={runs}
      columns={columns}
      rowKey={(r) => r.id}
      rowAttrs={(r) => ({ 'data-run': r.id, className: r.state === 'failed' ? 'ph-row--failed' : undefined })}
    />
  );
}

function NotesTable({ notes, changed }: { notes: readonly NoteEntry[]; changed: Map<string, string> }) {
  const columns: ListColumn<NoteEntry>[] = [
    { head: 'Note', cell: (n) => inFolder(n.path, 'notes') },
    { head: 'Last change', hidden: true, className: 'ph-change-cell', cell: (n) => <Changed at={changed.get(n.path)} /> },
  ];
  return <ListTable rows={notes} columns={columns} rowKey={(n) => n.path} rowAttrs={(n) => ({ 'data-path': n.path })} />;
}

function SkippedRuns({ skipped }: { skipped: ProjectView['skippedRuns'] }) {
  return (
    <ul className="ph-issues ph-issues--failed" data-words="exception">
      {skipped.map((s) => (
        <li key={s.path}>
          <StateMark state="failed" label="failed to read" />
          <span className="ph-issue-path">{s.path}</span>
          <span>{s.message}</span>
        </li>
      ))}
    </ul>
  );
}

/** The latest change of each path (`cases/a.toml`) and run (`run:<id>`), from the feed entries (newest first). */
/** When each path and run last changed, from the feed entries kept. */
export function changedAt(changes: readonly ChangeEntry[]): Map<string, string> {
  const m = new Map<string, string>();
  for (const c of changes) {
    const at = c.seen;
    if (c.path && !m.has(c.path)) m.set(c.path, at);
    if (c.run && !m.has(`run:${c.run}`)) m.set(`run:${c.run}`, at);
  }
  return m;
}

function ChangesLane({ view }: { view: ProjectView }) {
  return (
    <aside className="ph-lane" aria-labelledby="ph-lane-title">
      <div className="ph-lane-head">
        <h2 id="ph-lane-title" className="ph-lane-title">
          Changes
        </h2>
        <span className="ph-lane-since">
          <Quiet>since </Quiet>
          <span data-words="data">{clock(view.openedAt)}</span>
        </span>
      </div>
      {view.changes.length === 0 ? (
        <EmptyMark
          className="ph-lane-empty"
          text="Nothing has changed since the project was opened. What Claude Code, the CLI, the runner or an editor changes in the folder appears here as the engine reports it."
        />
      ) : (
        <ol className="ph-changes" aria-live="polite" aria-relevant="additions" data-words="data">
          {view.changes.map((c) => (
            <li key={c.n} className="ph-change" data-source={c.source}>
              <span className="ph-change-head">
                <time dateTime={c.seen} title={c.t && c.t !== c.seen ? `written ${dateTime(c.t)}` : undefined}>
                  {clock(c.seen)}
                </time>
                <span className="ph-change-source">{sourceWord(c.source)}</span>
              </span>
              <span className="ph-change-text">{c.text}</span>
            </li>
          ))}
        </ol>
      )}
    </aside>
  );
}
