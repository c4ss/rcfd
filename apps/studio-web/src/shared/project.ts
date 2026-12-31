// The renderer's way to the open project folder (F-805): what the project home shows, the messages that cross the
// project port, and the bridge the preload script puts on `window.studioProject`. Shared by all three processes, so it
// uses neither Node nor DOM types.
//
// The Studio reads a project folder through the engine (docs/studio-guardrails.md G2, G12): the main process starts the
// engine's project server, `rcfd-mcp --project <folder> --read-only` (the workspace of ADR 0173, its tools in
// docs/mcp-tools.md), and asks it `project_info`, `list_runs`, `list_meshes` and `read_feed`. The server is read-only:
// this item writes nothing to the folder. The renderer never names a tool or a file: it asks for the operations below,
// and the main process checks every message on the port (src/main/project/bridge.ts). The page can open a folder only
// through the folder dialog of the main process or from the recent list the main process keeps.
//
// F-835: a new project is made by the engine, never by the Studio (G4, G12): `create` runs the engine's
// `rcfd project init <folder>` (ADR 0731; the MCP equivalent is `create_project`) on a folder chosen in the main
// process's folder dialog, or on the folder the engine has just refused as no project, and then opens it as `open` does.
import type { RunnerPlan } from './runner-lifetime.js';
import type { CancelOptions } from './work.js';
import type { RunSite, SiteCheckResult, SiteOp, SitesState } from './sites.js';
import type { Stage, StageCommand } from './stage.js';
import type { SceneWindows, WindowOp } from './windows.js';

/** The one IPC channel main uses to hand the preload script the project port (main -> renderer only). */
export const PROJECT_PORT_CHANNEL = 'studio.project-port';

/**
 * F-1370 (ADR 1460): the channel on which main says everything it has to say on the project port, states and replies
 * (main -> renderer only, `line, ProjectPortMessage`). Chromium holds a MessagePort's messages after a key press until
 * the next frame, which is slow without a GPU; this channel's it does not hold. `line` is the number handed over with
 * the port: the preload script drops a message meant for a page before it.
 */
export const PROJECT_ANSWER_CHANNEL = 'studio.project-answer';

/** The tools of the engine's project server that the main process calls; all of them only read. `run_status` (F-806):
 * one run's status.json, its last events and its record, for the runs table. `read_residuals` and `read_project_file`
 * (F-810): a run's residual and monitor histories and its output/monitors.json, for the run workspace (src/shared/run.ts).
 * `runner_config` (F-837, ADR 0733): the runner's budgets, which the runner itself writes (`set_runner_config`, on the
 * run-control server: BUDGETS_WRITE_TOOL). `hash_project_file` (F-828, ADR 0734 P4): the hash of the mesh a run names
 * now, against its run.json mesh_hash. `list_trash` (ADR 0736): the project trash. `read_view` (F-976, ADR 0805): the
 * view a client asked the canvas to show (show_view). */
export const PROJECT_TOOLS = ['project_info', 'list_runs', 'list_meshes', 'read_feed', 'run_status', 'read_residuals', 'read_project_file', 'compare_runs', 'runner_config', 'hash_project_file', 'list_trash', 'read_view', 'list_windows', 'sample_field'] as const;
export type ProjectTool = (typeof PROJECT_TOOLS)[number];

/** F-837 (ADR 0733): the one write tool of the runner's budgets, called on the run-control server only. */
export const BUDGETS_WRITE_TOOL = 'set_runner_config';
export type BudgetsWriteTool = typeof BUDGETS_WRITE_TOOL;

/**
 * ADR 0736 (F-829): the project trash. The engine moves an ended run, a run's results or a case file to `.rcfd/trash/`
 * and back (`trash_run`, `trash_results`, `trash_case`, `restore_trash`: class write_files) and removes trashed items
 * for good (`empty_trash`: class delete, which no allow-list holds), on the run-control server only. The Studio itself
 * never moves or removes a file of the project (G12); `list_trash` (read) is read on the read-only server.
 */
export const TRASH_WRITE_TOOLS = ['trash_run', 'trash_results', 'trash_case', 'restore_trash', 'empty_trash'] as const;
export type TrashWriteTool = (typeof TRASH_WRITE_TOOLS)[number];

/** What the renderer asks of the trash (the main process names the tool): `TRASH_OPS[what]`. */
export const TRASH_OPS = { run: 'trash_run', results: 'trash_results', case: 'trash_case', restore: 'restore_trash', empty: 'empty_trash' } as const satisfies Record<string, TrashWriteTool>;
export type TrashWhat = keyof typeof TRASH_OPS;

/** The results of a run the trash takes apart from the run (`trash_results` `parts`). */
export const RESULT_PARTS = ['fields', 'output'] as const;

/** An item of the project trash (`list_trash`). */
export interface TrashItem {
  readonly token: string;
  /** `run`, `results` or `case`. */
  readonly kind: string;
  /** Where it came from and goes back to, project-relative (`runs/r-...`, `cases/a.toml`). */
  readonly path: string;
  /** For `results`: the parts moved (`fields`, `output`). */
  readonly parts: readonly string[];
  /** When it was moved (RFC 3339). */
  readonly trashed: string;
  /** The tool that moved it, and why when the caller said. */
  readonly who: string;
  readonly reason: string | null;
  readonly bytes: number;
}

/** The trash as the home shows it: its items (newest first), their size, and why it could not be read. */
export interface TrashListing extends Listing<TrashItem> {
  readonly bytes: number;
}

/** What the trash operation answers: the engine's result, or its refusal (code, message, data) in its words. */
export type TrashOutcome =
  | { readonly ok: true; readonly result: Readonly<Record<string, unknown>> }
  | { readonly ok: false; readonly code: number | string; readonly message: string; readonly data: unknown };

/** How often the main process asks the engine's change feed what changed (ms). */
export const FEED_POLL_MS = 400;

/**
 * F-806: while a run is queued, running or paused, how often the main process reads the run list again (ms). The feed
 * reports state changes (ADR 0188: `state`, `warning` and `stop` events), not progress; the step of a running run comes
 * from its status.json, which the runner replaces as the solver goes.
 */
export const RUN_POLL_MS = 1000;

/** Events of a run's events.jsonl the Studio asks `run_status` for (its state changes and the solver's start event). */
export const RUN_EVENTS = 50;

/**
 * Where the engine's project server comes from (src/main/project/config.ts, src/main/engine/locate.ts): `bundled`, a
 * packaged Studio's own <resources>/bin; `checkout`, the target folder of the checkout `electron .` runs from;
 * `--engine-dir`, the folder that switch names.
 */
export type EngineStatus =
  | {
      readonly configured: true;
      readonly path: string;
      readonly from: 'RCFD_STUDIO_MCP' | 'RCFD_STUDIO_RCFD' | 'bundled' | 'checkout' | '--engine-dir';
    }
  | { readonly configured: false; readonly reason: string };

/** One folder of the recent list: the folder and when it was last opened. Nothing of the project itself is kept. */
export interface RecentProject {
  readonly path: string;
  /** RFC 3339, when the Studio last opened it. */
  readonly opened: string;
  /** False when the folder is no longer there (checked when the list is read). */
  readonly exists: boolean;
}

/** `project_info` of the engine (docs/mcp-tools.md, Project tools). */
export interface ProjectInfo {
  readonly name: string;
  readonly root: string;
  readonly schema_version: number;
  readonly created: string;
  readonly solver_version_created: string;
  readonly migrated_from: number | null;
  readonly counts: {
    readonly cases: number;
    readonly meshes: number;
    readonly designs: number;
    readonly notes: number;
    readonly runs: number;
    readonly skipped_runs: number;
  };
  readonly runs_by_state: Readonly<Record<string, number>>;
  readonly issues: readonly { readonly path: string; readonly message: string }[];
  readonly issues_total: number;
}

/** A case file under `cases/`, with what the engine says about it. */
export interface CaseEntry {
  /** Project-relative, `/`-separated (`cases/cavity.toml`). */
  readonly path: string;
  /** Runs of the project whose case is this file (`list_runs`). */
  readonly runs: number;
  /** Mesh entries of `meshes/` this case's `mesh.file` names (`list_meshes`, `used_by`). */
  readonly meshes: readonly string[];
  /** The engine could not read this case (`list_meshes`, `unread`): its message. */
  readonly unread: string | null;
}

/** An entry of `list_meshes`. */
export interface MeshEntry {
  readonly path: string;
  /** `file`, or `openfoam` for a folder holding a polyMesh. */
  readonly kind: string;
  readonly bytes: number;
  readonly files: number;
  readonly used_by: readonly string[];
}

/** A run of `list_runs`. */
export interface RunEntry {
  readonly id: string;
  readonly case: string;
  readonly created: string;
  /** queued, running, paused, finished, failed or cancelled (the runner's states). */
  readonly state: string;
  /** F-1369 (ADR 1456): true for a failed run whose solver ended diverged (`list_runs` `diverged`); absent otherwise. */
  readonly diverged?: boolean;
  /** ADR 1534: the engine's sentence on a turbulence quantity that ran away (`turbulence_runaway.message`); absent otherwise. */
  readonly ranAway?: string;
  readonly step: number;
  /**
   * The simulated time of the last step as status.json holds it; null when the engine gives none (a `null` time, which
   * it writes for a NaN). A steady run's solver reports 0 here: it has no simulated time (see RunDetail.steady).
   */
  readonly time: number | null;
  /** The final report values (`list_runs` `metrics`: `reports` of metrics.json); empty while the run has none. */
  readonly metrics: Readonly<Record<string, number>>;
}

/** A state change of a run, from its events.jsonl as `run_status` returns it. */
export interface RunStateChange {
  /** When the runner wrote it (RFC 3339). */
  readonly t: string;
  readonly from: string | null;
  readonly to: string;
  readonly reason: string | null;
}

/** The solver's finish event of a run (`kind: solver`, `solver.event: finish`), as the runner forwarded it. */
export interface RunFinish {
  /** The solver's own word for how it ended: `converged`, `not_converged`, `finished`, `interrupted`, ... */
  readonly state: string;
  readonly iterations: number | null;
  /** Solver wall time, s (`elapsed_s`). */
  readonly elapsed: number | null;
  readonly reason: string | null;
}

/** One run as `run_status` answered (F-806): its status.json, record and last events. */
export interface RunDetail {
  readonly id: string;
  /** status.json: state, step, time (null when the engine has none), updated, pid, reason, exit code. */
  readonly state: string;
  readonly step: number;
  readonly time: number | null;
  readonly updated: string;
  readonly pid: number | null;
  readonly reason: string | null;
  readonly exitCode: number | null;
  readonly solverVersion: string;
  /**
   * The solver's start event says whether the run is steady (`solver.steady`). Null when the events read hold no start
   * event (a run not launched yet, or one whose start is older than the last RUN_EVENTS events).
   */
  readonly steady: boolean | null;
  readonly finish: RunFinish | null;
  /** ADR 1534: as RunEntry.ranAway, from `run_status`. */
  readonly ranAway?: string;
  /** State changes among the last RUN_EVENTS events, oldest first. */
  readonly history: readonly RunStateChange[];
  /**
   * F-837: the residuals of the last line of residuals.jsonl (run_status `last_residual.residuals`), by the engine's
   * equation name (`u`, `p`, `continuity`, ...); absent when the run has written none.
   */
  readonly lastResidual?: Readonly<Record<string, number>> | undefined;
  /** ADR 0734 P2: the unit of `time` as run_status names it (`s`); absent from an engine that names none. */
  readonly timeUnit?: string | undefined;
  /** When the Studio read it (RFC 3339). */
  readonly readAt: string;
}

/** A file under `notes/`. */
export interface NoteEntry {
  readonly path: string;
}

/** F-837: a top-level entry of `designs/` (a file, or a folder of a design's files), as the engine counts them. */
export interface DesignEntry {
  readonly path: string;
  readonly folder: boolean;
}

/** One list of the project home: its entries, how many there are in all, and why it could not be read, if so. */
export interface Listing<T> {
  readonly items: readonly T[];
  /** Entries in all (more than `items` when the list was cut at the Studio's limit). */
  readonly total: number;
  /** Why the list could not be read; `items` is then empty. */
  readonly error: string | null;
}

/** An entry of the engine's change feed (`read_feed`, ADR 0188), with the time the Studio received it. */
export interface ChangeEntry {
  readonly n: number;
  /** `journal`, `run` or `external`. */
  readonly source: string;
  readonly kind: string;
  /** The engine's own sentence: who changed what and why. */
  readonly text: string;
  readonly path: string | null;
  readonly run: string | null;
  /** When the change was written, if the engine knows (journal lines and run events). */
  readonly t: string | null;
  /** When the Studio received the entry (RFC 3339). */
  readonly seen: string;
  /** ADR 0801 Addendum 23: a journal line's command (`edit_case`, `start_run`, ...), when it names one. */
  readonly who?: string | null;
  /**
   * ADR 0801 Addendum 23: the journal line's actor client (`mcp`, `studio`, `cli`; the Studio starts its own servers
   * with `rcfd-mcp --client studio`), and its process id; null when the entry names none (run events, external changes).
   */
  readonly actor?: { readonly client: string; readonly pid: number | null } | null;
  /** F-979 (ADR 0807): why, as the caller said (the feed entry's `reason`); null or absent when none was given. */
  readonly reason?: string | null;
  /** F-979 (ADR 0807): the settings the change set, with their old and new values (the feed entry's `changes`). */
  readonly changes?: readonly SettingChange[] | null;
}

/** F-979: one setting of a feed entry's `changes`, as the journal wrote it. */
export interface SettingChange {
  readonly path: string;
  readonly old: unknown;
  readonly new: unknown;
}

/** The live link to the folder: the feed is being read, or why it is not. */
export type Liveness =
  | { readonly live: true; readonly since: string }
  | { readonly live: false; readonly since: string; readonly reason: string; readonly serverStopped: boolean };

/** The open project as the engine answered it, last read at `readAt`. */
export interface ProjectView {
  /** The folder as opened. */
  readonly folder: string;
  /** The engine project server's version (MCP `serverInfo.version`) and its path. */
  readonly engine: { readonly name: string; readonly version: string; readonly path: string };
  readonly info: ProjectInfo | null;
  readonly infoError: string | null;
  readonly cases: Listing<CaseEntry>;
  readonly meshes: Listing<MeshEntry>;
  readonly runs: Listing<RunEntry>;
  readonly notes: Listing<NoteEntry>;
  /** F-837: the top-level entries of designs/ (absent from a view made before F-837). */
  readonly designs?: Listing<DesignEntry>;
  /** ADR 0736: the project trash (`list_trash`; absent from a view made before it). */
  readonly trash?: TrashListing;
  /** Run folders the engine could not read (`list_runs`, `skipped`). */
  readonly skippedRuns: readonly { readonly path: string; readonly message: string }[];
  /**
   * F-806: `run_status` of each listed run, by run id (read after each read of the list; a run whose state and step
   * did not change keeps its last answer). A run missing here has not been read yet.
   */
  readonly runDetails: Readonly<Record<string, RunDetail>>;
  /** F-806: runs whose `run_status` failed, with the engine's message. */
  readonly runDetailErrors: Readonly<Record<string, string>>;
  /**
   * F-807: the run-control actions dispatched from this window since the project was opened, newest first (at most
   * RUN_REQUESTS_KEPT), each with the engine's answer and whether the runner has acted on it yet. The Studio's own
   * action log, not project state: the runs themselves are the runner's (G7, G12).
   */
  readonly runRequests?: readonly RunRequest[];
  /**
   * F-848 (ADR 0739): the remote runs among the listed runs, by run id: the site run.json names and the link state the
   * local runner wrote (src/shared/sites.ts). Absent while no run of the project went to a site, and always absent while
   * the user has no sites file.
   */
  readonly runSites?: Readonly<Record<string, RunSite>>;
  /** Feed entries since the project was opened, newest first (at most MAX_CHANGES). */
  readonly changes: readonly ChangeEntry[];
  readonly openedAt: string;
  /** When the lists were last read from the engine. */
  readonly readAt: string;
  readonly liveness: Liveness;
  /**
   * F-976 (ADR 0805): the view an MCP client asked this project's Studio to show (`show_view`), as `read_view` gave it
   * when the feed reported it; absent while none was shown. The engine validated it; the canvas shows it as given.
   */
  readonly canvas?: CanvasView;
  /** F-976: why the last `read_view` after a `view_shown` entry failed (absent when it did not). */
  readonly canvasError?: string;
  /** F-1421 (ADR 1533): the named windows of the project (`list_windows`); absent while the project has none. */
  readonly sceneWindows?: SceneWindows;
  /** F-1423 (ADR 1552): the windows' clock, the place selected and what the person holds; read with `sceneWindows`. */
  readonly stage?: Stage;
}

/** F-976 (ADR 0805): the feed entry kind of a view shown by `show_view`. */
export const VIEW_SHOWN = 'view_shown';

/** F-976: the kinds of panel of the view specification `rcfd-view` 1 (crates/rcfd-workspace/src/view.rs). */
export type CanvasKind = 'case' | 'run' | 'field' | 'mesh' | 'plot' | 'monitor' | 'table' | 'setting' | 'process' | 'picture' | 'mesh_picture';

/** F-976: one panel of a view specification, as the engine validated it. */
export interface CanvasPanel {
  readonly kind: CanvasKind;
  readonly title?: string;
  readonly case?: string;
  readonly run?: string;
  readonly field?: string;
  readonly snapshot?: number;
  readonly mesh?: string;
  readonly monitor?: string;
  readonly runs?: readonly string[];
  /** F-979 (ADR 0807 D1): a setting panel's dotted setting path. */
  readonly setting?: string;
  /** F-984 (ADR 0854 D1): a picture panel's derived picture and its keys, as the engine checked them. */
  readonly picture?: 'iso' | 'streamlines' | 'slice' | 'cut_surface';
  readonly level?: number;
  readonly axis?: 'x' | 'y' | 'z';
  readonly at?: number;
  readonly keep?: 'below' | 'above';
  readonly vectors?: boolean;
  readonly seeds?: number;
}

/** F-979 (ADR 0807 D2): one shown setting's value as `read_view` read it from its case file. */
export interface CanvasSetting {
  readonly panel: number;
  readonly case: string;
  readonly setting: string;
  /** The engine's value (Case::get); absent when `error` says why it could not be read. */
  readonly value?: unknown;
  readonly error?: string;
}

/** F-976: a view specification `rcfd-view` version 1. */
export interface CanvasSpec {
  readonly version: number;
  readonly title?: string;
  readonly layout?: { readonly columns?: number };
  readonly panels: readonly CanvasPanel[];
}

/** F-976: the shown view, `read_view`'s answer as the session keeps it. */
export interface CanvasView {
  /** The engine's id of this showing (the hash of .rcfd/views/current.json). */
  readonly id: string;
  readonly shown: string | null;
  readonly actor: { readonly client: string; readonly pid: number | null } | null;
  readonly reason: string | null;
  readonly view: CanvasSpec;
  /** When the session read it (the main process's clock). */
  readonly readAt: string;
  /** F-979 (ADR 0807 D2): the value of each setting panel, read again when a change of its case is in the feed. */
  readonly settings?: readonly CanvasSetting[];
  /** F-978 (ADR 0826 D5): the steps of each process panel, read again on each fresh entry of the feed. */
  readonly process?: readonly CanvasProcess[];
}

/** F-978 (ADR 0826 D2): one step of a case's process, as the engine gave it (read_view `process`). */
export interface ProcessStep {
  readonly i: number;
  /** created, mesh, setup, run, other (journal); state, warning, stop, residuals, results (run records). */
  readonly step: string;
  readonly phase: string;
  readonly source: 'journal' | 'run';
  readonly kind: string;
  readonly t: string | null;
  readonly text: string;
  readonly seq?: number;
  readonly run?: string;
  readonly who?: string;
  readonly actor?: unknown;
  readonly reason?: string;
  readonly changes?: readonly { readonly path: string; readonly old?: unknown; readonly new?: unknown }[];
  readonly from?: string | null;
  readonly to?: string;
  readonly message?: string;
  readonly samples?: number;
  /** residuals: the last point [step, value] of each residuals.* and monitors.* series. */
  readonly last?: Readonly<Record<string, readonly [number, number | null]>>;
  readonly snapshots?: number;
  readonly fields?: readonly string[];
  /** The view of the step's state (a view specification the engine checked), or null. */
  readonly opens: CanvasSpec | null;
}

/** F-978 (ADR 0826 D5): the steps of one process panel. */
export interface CanvasProcess {
  readonly panel: number;
  readonly case: string;
  readonly steps: readonly ProcessStep[];
  readonly steps_total: number;
}

/** Feed entries the Studio keeps for the home (the engine keeps 1000). */
export const MAX_CHANGES = 100;

/** Why a folder could not be opened, in words that name the problem and the next step (G6, G19). */
export interface OpenFailure {
  /** F-835: `not_created`, the engine's `rcfd project init` refused the folder or failed (its message is `detail`). */
  readonly kind: 'not_configured' | 'not_found' | 'not_a_project' | 'engine' | 'not_created';
  readonly folder: string;
  readonly message: string;
  /** The engine's own message, when it gave one. */
  readonly detail: string | null;
  /**
   * F-813: for `not_a_project`, what the folder holds as the main process saw it (names counted, nothing read), and
   * whether the home is watching for the project file to appear (it then opens the folder by itself).
   */
  readonly folderState?: FolderState;
}

/** F-813: a folder that is not a project yet. */
export interface FolderState {
  /** Entries at the folder's top level; null when it could not be listed. */
  readonly entries: number | null;
  /** True while the home checks, every FIRST_WATCH_MS, whether rcfd-project.json has appeared. */
  readonly watching: boolean;
}

/** F-813: how often the home checks whether a folder that was not a project has become one (ms). */
export const FIRST_WATCH_MS = 1000;

export interface ProjectState {
  readonly engine: EngineStatus;
  readonly recent: readonly RecentProject[];
  /** The folder being opened, while the engine starts. */
  readonly opening: string | null;
  readonly failure: OpenFailure | null;
  readonly project: ProjectView | null;
}

// ---- Messages on the project port (preload <-> main). The main process validates every request (src/main/project/bridge.ts).

/** Preload -> main. `id` pairs a request with its reply. */
export type ProjectRequest =
  | { readonly op: 'state'; readonly id: number }
  | { readonly op: 'pick'; readonly id: number }
  | { readonly op: 'open'; readonly id: number; readonly path: string }
  | { readonly op: 'forget'; readonly id: number; readonly path: string }
  /**
   * Closes the open project. `runs` (G7 as amended 2026-11-17, src/shared/runner-lifetime.ts): the close prompt's
   * answer for the active runs of a runner the Studio owns, `stop` or `keep`; absent, a runner with active runs is kept.
   */
  | { readonly op: 'close'; readonly id: number; readonly runs?: 'stop' | 'keep' }
  /** What a close means for the open project's runner: the reply's result is a RunnerPlan (src/shared/runner-lifetime.ts). */
  | { readonly op: 'runnerPlan'; readonly id: number }
  | { readonly op: 'refresh'; readonly id: number }
  | { readonly op: 'dismiss'; readonly id: number }
  /** F-807: a run-control action (src/shared/actions/runs.ts) with its parameters; the reply's result is a RunActionResult. */
  | { readonly op: 'action'; readonly id: number; readonly action: string; readonly params: Readonly<Record<string, unknown>> }
  /**
   * F-832 (G21): cancels the opening of a folder that is going (`opening` in the state): the project open before stays
   * open, the recent list is not touched, and a project server started for it is stopped. The reply's result is
   * `{cancelled: boolean}` (false when nothing was being opened).
   */
  | { readonly op: 'cancel'; readonly id: number }
  /**
   * F-835: makes a project with the engine (`rcfd project init <folder>`, ADR 0731) and opens it. `pick`: in a folder
   * chosen in the main process's folder dialog (a new or an existing one); `here`: in the folder of the failed open the
   * engine refused as no project. The reply's result is a PickResult (null when the dialog was cancelled).
   */
  | { readonly op: 'create'; readonly id: number; readonly where: CreateWhere }
  /**
   * ADR 0736: a trash operation of the engine (TRASH_OPS) with its arguments, checked in main; the reply's result is a
   * TrashOutcome. `case` needs no base: the main process reads the file's hash through the engine just before.
   */
  | { readonly op: 'trash'; readonly id: number; readonly what: TrashWhat; readonly params: Readonly<Record<string, unknown>> }
  /**
   * F-848 (ADR 0739): the user's run sites through the engine (src/shared/sites.ts): `list` (a SitesState), `check` and
   * `confirm` of the site `name` (a SiteCheckResult; confirm records the user's yes in the sites file), `open` (opens the
   * sites file in the system's editor; the result is {message}, empty when it opened).
   */
  | { readonly op: 'sites'; readonly id: number; readonly what: SiteOp; readonly name?: string }
  /**
   * ADR 0801 Addendum 23: Claude Code for the open project (CLAUDE_CODE_OPS). `status` reads the registration with
   * `claude mcp get`, `register` runs `claude mcp add --scope local` (replacing a registration of another engine),
   * `copy` puts the command on the system clipboard, `open` opens a terminal in the folder running `claude`. The reply's
   * result is a ClaudeCodeStatus (`status`, `register`, `copy`) or a ClaudeCodeOutcome (`open`).
   */
  | { readonly op: 'claudeCode'; readonly id: number; readonly what: ClaudeCodeWhat }
  /** F-1421 (ADR 1533 D5): the person's pin of a named window, by `rcfd project window-pin`; the result is a WindowOutcome. */
  | { readonly op: 'window'; readonly id: number; readonly what: WindowOp; readonly name: string }
  | { readonly op: 'stage'; readonly id: number; readonly name: string; readonly command: StageCommand };

/** F-835: where `create` makes the project. */
export const CREATE_WHERE = ['pick', 'here'] as const;
export type CreateWhere = (typeof CREATE_WHERE)[number];

export type ProjectOp = ProjectRequest['op'];

export interface ProjectError {
  /** `bad_request` (the message has the wrong shape), `not_recent` (open of a folder the recent list does not hold). */
  /** F-835: `no_folder` (create `here` with no folder the engine refused as no project). */
  readonly code: 'bad_request' | 'not_recent' | 'no_port' | 'timeout' | 'no_folder';
  readonly message: string;
}

export type ProjectReply<T = unknown> = { readonly ok: true; readonly result: T } | { readonly ok: false; readonly error: ProjectError };

/** Main -> preload. */
export type ProjectPortMessage =
  | { readonly type: 'reply'; readonly id: number; readonly reply: ProjectReply }
  | { readonly type: 'state'; readonly state: ProjectState };

/** What `pick` resolves with: the folder chosen, or null when the dialog was cancelled. */
export type PickResult = { readonly folder: string | null };

/** What the preload script puts on `window.studioProject`. Each function's arguments are checked again in main. */
export interface ProjectBridge {
  /** The current state (also pushed to `onState` listeners on every change). */
  state(): Promise<ProjectState>;
  onState(listener: (state: ProjectState) => void): number;
  offState(id: number): void;
  /**
   * Shows the folder dialog of the main process and opens the folder chosen. F-832: `options.onCancel` receives the
   * function that cancels the opening (the project port's `cancel`).
   */
  pick(options?: CancelOptions): Promise<ProjectReply<PickResult>>;
  /** Opens a folder of the recent list (any other path is refused with `not_recent`). F-832: `options` as for pick. */
  open(path: string, options?: CancelOptions): Promise<ProjectReply<null>>;
  /** Removes a folder from the recent list. */
  forget(path: string): Promise<ProjectReply<null>>;
  /**
   * Closes the open project (stops its project server). `runs`: the close prompt's answer for the active runs of a runner
   * the Studio owns (src/shared/runner-lifetime.ts); without it such a runner is kept, and an idle one is shut down.
   */
  close(runs?: 'stop' | 'keep'): Promise<ProjectReply<null>>;
  /** What a close means for the open project's runner (whether the Studio owns it, and its active runs). */
  runnerPlan(): Promise<ProjectReply<RunnerPlan>>;
  /** Reads the project again now; when the project server stopped, starts it again. */
  refresh(): Promise<ProjectReply<null>>;
  /** Clears the message of a failed open. */
  dismiss(): Promise<ProjectReply<null>>;
  /**
   * F-835: makes a project with the engine and opens it: in a folder chosen in the main process's folder dialog
   * (`pick`), or in the folder the engine has just refused as no project (`here`). `options` as for pick.
   */
  create(where: CreateWhere, options?: CancelOptions): Promise<ProjectReply<PickResult>>;
}

// ---- F-807: run control (src/shared/actions/runs.ts; src/main/project/control.ts)

/** Run-control requests the view keeps (newest first). */
export const RUN_REQUESTS_KEPT = 20;

/**
 * After this long (ms) without the change a request asks for, the request is marked slow: the runner has not acted on it,
 * and the page says that the runner may not be running (the engine has no query for whether it is) and offers to start it.
 */
export const RUN_SLOW_MS = 3000;

/** For this long (ms) after a run-control action, the main process reads the feed at RUN_FAST_POLL_MS. */
export const RUN_BOOST_MS = 5000;
export const RUN_FAST_POLL_MS = 100;

/** Why a run-control action was refused or failed, in words that name the problem and the way to recover (G19). */
export interface RunActionFailure {
  readonly code:
    | 'unknown_action'
    | 'bad_request'
    | 'unavailable'
    | 'no_project'
    | 'not_found'
    | 'bad_state'
    | 'refused_path'
    | 'runner'
    | 'engine'
    | 'disconnected';
  readonly problem: string;
  readonly recovery: string;
  /** The engine's own code and message, when the refusal is the engine's. */
  readonly engine: { readonly code: number | string; readonly message: string } | null;
}

/** One run-control action as the view keeps it: what was asked, the engine's answer, and what the runner did since. */
export interface RunRequest {
  /** Increases by one with each action dispatched in this project. */
  readonly seq: number;
  /** The action id (src/shared/actions/runs.ts). */
  readonly action: string;
  readonly params: Readonly<Record<string, unknown>>;
  /** The run it is about; for a run started by it, the new run (null when the engine made none). */
  readonly run: string | null;
  readonly case: string | null;
  /** When it was dispatched (RFC 3339). */
  readonly at: string;
  /** When the main process had the engine's answer: ms since the epoch, fractional (performance.timeOrigin + now). */
  readonly answeredAt: number;
  /** Milliseconds from the dispatch to the engine's answer. */
  readonly ms: number;
  readonly outcome: 'accepted' | 'refused';
  /** The run's state in the engine's answer (start_run, pause_run, ... return it). */
  readonly state: string | null;
  /** The runner has done what was asked (the run list shows the run, held, released or ended). */
  readonly settled: boolean;
  /** Not settled after RUN_SLOW_MS. */
  readonly slow: boolean;
  readonly failure: RunActionFailure | null;
  /**
   * ADR 0737: start_run's store plan as it answered (`store`): applied (the case and the set gave no store, so the plan
   * stores about `snapshots` snapshots, `estimatedBytes` at f32) or not (the case's own store is kept); null for other
   * actions or an answer without it.
   */
  readonly store?: { readonly applied: boolean; readonly snapshots: number | null; readonly estimatedBytes: number | null; readonly note: string | null } | null;
  /** F-1677 (ADR 1761): the engine's sentence that the project's run service calculates with another build of rcfd; absent otherwise. */
  readonly serviceWarning?: string;
  /** The same from Claude Code and from the CLI (G16, G17). */
  readonly mcp: { readonly tool: string; readonly arguments: Readonly<Record<string, unknown>> } | null;
  readonly cli: { readonly argv: readonly string[]; readonly cwd: string };
}

/** What the `action` operation answers. */
export type RunActionResult =
  | { readonly ok: true; readonly request: RunRequest; readonly result: Readonly<Record<string, unknown>> }
  | { readonly ok: false; readonly failure: RunActionFailure; readonly request: RunRequest | null };

/**
 * What the preload script puts on `window.studioRuns` (F-807): run-control actions over the project port. A separate
 * global, so that `window.studioProject` keeps exactly the functions of F-805.
 */
export interface RunsBridge {
  dispatch(action: string, params?: Readonly<Record<string, unknown>>): Promise<RunActionResult>;
  /** ADR 0736: moves to the project trash, restores from it, or empties it, through the engine. */
  trash(what: TrashWhat, params: Readonly<Record<string, unknown>>): Promise<TrashOutcome>;
  /** F-848: the user's run sites (list, check, confirm, open the sites file); never rejects. */
  sites(what: 'list'): Promise<SitesState>;
  sites(what: 'check' | 'confirm', name: string): Promise<SiteCheckResult>;
  sites(what: 'open'): Promise<{ readonly message: string }>;
}

// ---- ADR 0801 Addendum 23: Claude Code, in its own terminal (src/main/claudecode/)
//
// The Studio embeds no Claude Code. It registers the engine's project server for the open folder with Claude Code
// (`claude mcp add rcfd-project --scope local -- <rcfd-mcp> --project <folder>`, run in the folder, since local scope is
// keyed by the folder), without --read-only: Claude Code's own permission prompts govern the tools. What Claude Code then
// changes comes back through the engine's change feed like any other writer's; the home names the last change of an MCP
// client in one line. `claude` is found as RCFD_STUDIO_CLAUDE, then `--claude <path>`, then its installer's folder
// (%USERPROFILE%\.local\bin\claude.exe, ~/.local/bin/claude); never PATH.

/** The name the project server is registered under in Claude Code. */
export const CLAUDE_MCP_NAME = 'rcfd-project';

export const CLAUDE_CODE_OPS = ['status', 'register', 'copy', 'open'] as const;
export type ClaudeCodeWhat = (typeof CLAUDE_CODE_OPS)[number];

/** Where `claude` was found, or why it was not. */
export type ClaudeFound =
  | { readonly found: true; readonly path: string; readonly from: 'RCFD_STUDIO_CLAUDE' | '--claude' | 'installer' }
  | { readonly found: false; readonly reason: string };

/**
 * The registration of the open project in Claude Code: `registered` (this engine, this folder), `other` (registered with
 * another command: `registeredAs`), `not_registered`, or `unknown` (claude not found, or its answer not understood:
 * `detail`). `none` when no project is open or the Studio has no engine.
 */
export type ClaudeRegistration = 'registered' | 'other' | 'not_registered' | 'unknown' | 'none';

export interface ClaudeCodeStatus {
  readonly claude: ClaudeFound;
  /** The open project's folder, null without one. */
  readonly folder: string | null;
  /** The command to run in the folder, quoted for a shell; null without a project or an engine. */
  readonly command: string | null;
  readonly registration: ClaudeRegistration;
  /** For `other`: the command Claude Code has (`<command> <args>` as `claude mcp get` prints it). */
  readonly registeredAs: string | null;
  /** What the last `register` or `copy` did, or why `status` could not tell (in words). */
  readonly detail: string | null;
  /** When the status was read (RFC 3339). */
  readonly readAt: string;
}

/** What `open` answers. */
export type ClaudeCodeOutcome = { readonly ok: true; readonly message: string } | { readonly ok: false; readonly message: string };

/**
 * What the preload script puts on `window.studioClaudeCode`: the operations above, over the project port. A request
 * that does not reach the main process answers a status `unknown` (or an outcome not ok) with the reason, never rejects.
 */
export interface ClaudeCodeBridge {
  status(): Promise<ClaudeCodeStatus>;
  register(): Promise<ClaudeCodeStatus>;
  copy(): Promise<ClaudeCodeStatus>;
  open(): Promise<ClaudeCodeOutcome>;
}
