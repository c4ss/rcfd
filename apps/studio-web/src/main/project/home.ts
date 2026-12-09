// The project home of the main process: the engine's configuration, the recent list, the folder being opened, the last
// failed open and the open project's session. The renderer reaches it only through the project port (bridge.ts), and
// gets the whole state after every change.
//
// No Electron import: the folder dialog is passed in, so the unit tests drive the home with fakes.
import { existsSync } from 'node:fs';
import { readdir, stat } from 'node:fs/promises';
import path from 'node:path';
import { FIRST_WATCH_MS, type CreateWhere, type EngineStatus, type OpenFailure, type PickResult, type ProjectState, type ProjectTool, type RunActionResult, type TrashOutcome, type TrashWhat } from '../../shared/project.js';
import { initProjectCli, rcfdBeside, type InitResult } from './create.js';
import { ensureRunnerCli, type ControlDeps } from './control.js';
import { filesUnder, type Names } from './listing.js';
import { sameFolder, withExistence, withOpened, without, type StoredRecent } from './recent.js';
import { ProjectServer, START_TIMEOUT_MS, StartFailure, type ProjectServerLike } from './server.js';
import { ProjectSession } from './session.js';
import { cliRunnerEngine, RunnerWatch, type RunnerEngine } from './runner-lifetime.js';
import { NO_PLAN, type KeepRunner, type RunnerChoice, type RunnerPlan } from '../../shared/runner-lifetime.js';
import { testDelay } from '../work/delay.js';
import { RunSites, SiteChoices, Sites } from './sites.js';
import { LOCAL, SITE_RUN_CASE, type SiteCheckResult, type SiteOp, type SitesState } from '../../shared/sites.js';

export interface RecentLike {
  load(): Promise<StoredRecent[]>;
  save(list: readonly StoredRecent[]): Promise<void>;
}

interface HomeDeps {
  readonly engine: EngineStatus;
  readonly recent: RecentLike;
  /** Shows the folder dialog; null when cancelled. */
  readonly pickFolder: () => Promise<string | null>;
  /** The folder dialog for a new project (it can make a folder); default: pickFolder. */
  readonly pickNewFolder?: () => Promise<string | null>;
  /** The engine makes the project (default: `rcfd project init <folder>` with the rcfd beside the engine). */
  readonly initProject?: (folder: string) => Promise<InitResult>;
  readonly startServer?: (exe: string, folder: string) => Promise<ProjectServerLike>;
  readonly listFiles?: (root: string, top: string) => Promise<Names>;
  readonly isDirectory?: (p: string) => Promise<boolean>;
  readonly now?: () => string;
  pollMs?: number;
  /** The run-control server (default: rcfd-mcp --project <folder>, not read-only, the engine's path). */
  readonly startControlServer?: (exe: string, folder: string) => Promise<ProjectServerLike>;
  /** `rcfd-runner ensure` (default: the rcfd-runner beside the engine's project server). */
  readonly ensureRunner?: (folder: string) => ReturnType<ControlDeps['ensureRunner']>;
  /** How often a folder that is not a project is checked for its project file (default FIRST_WATCH_MS; 0: never). */
  firstWatchMs?: number;
  /**
   * (src/shared/runner-lifetime.ts): what keeps the runner going whatever its runs, the
   * --keep-runner switch or the Studio setting (default: nothing, the runner the Studio owns closes with it).
   */
  readonly keepRunner?: () => KeepRunner;
  /** The engine's side of the runner's close (default: rcfd-runner beside the project server, and cancel_run). */
  readonly runnerEngine?: (folder: string, cancelRun: (run: string) => Promise<boolean>) => RunnerEngine;
  /** How often the open project's runner is looked at, ms (default RUNNER_LOOK_MS; 0: only at the open, around actions and at the close). */
  runnerLookMs?: number;
  /** Where the Studio keeps the Where choice of each project (its user data; none: not kept). */
  siteChoicesFile?: string;
  /** Opens a file in the system's program for it (Electron's shell.openPath); an error message, empty when it opened. */
  readonly openPath?: (file: string) => Promise<string>;
  /** The environment the sites file is found from (default process.env). */
  sitesEnv?: Readonly<Record<string, string | undefined>>;
}

/** The project file whose appearance turns a folder into a project (rcfd_workspace::project's MANIFEST). */
export const PROJECT_FILE = 'rcfd-project.json';

/** Entries at the top of `folder` (names only, nothing read), or null when it cannot be listed. */
export async function countEntries(folder: string): Promise<number | null> {
  try {
    return (await readdir(folder)).length;
  } catch {
    return null;
  }
}

const RUNNER_EXE = process.platform === 'win32' ? 'rcfd-runner.exe' : 'rcfd-runner';

/** A request the home refuses (bridge.ts turns it into the reply's error). */
export class HomeRefusal extends Error {
  constructor(
    readonly code: 'not_recent' | 'no_folder',
    message: string,
  ) {
    super(message);
  }
}

const isDir = async (p: string): Promise<boolean> => {
  try {
    return (await stat(p)).isDirectory();
  } catch {
    return false;
  }
};

export class ProjectHome {
  private stored: StoredRecent[] = [];
  private session: ProjectSession | null = null;
  /** The open project's runner: whether the Studio owns it (src/main/project/runner-lifetime.ts). */
  private runner: RunnerWatch | null = null;
  private opening: string | null = null;
  private failure: OpenFailure | null = null;
  private recentView: ProjectState['recent'] = [];
  private readonly listeners = new Set<(s: ProjectState) => void>();
  private openSeq = 0;
  private readonly now: () => string;
  /** The timer that checks a not-a-project folder for its project file, and that folder. */
  private watch: { folder: string; timer: ReturnType<typeof setInterval> } | null = null;

  /** The user's run sites through the engine (null without an engine). */
  private readonly siteCommands: Sites | null;

  constructor(private readonly deps: HomeDeps) {
    this.now = deps.now ?? (() => new Date().toISOString());
    const e = deps.engine;
    this.siteCommands = e.configured
      ? new Sites({
          rcfd: rcfdBeside(e.path),
          runner: path.join(path.dirname(e.path), RUNNER_EXE),
          choices: deps.siteChoicesFile ? new SiteChoices(deps.siteChoicesFile) : null,
          ...(deps.openPath ? { openPath: deps.openPath } : {}),
          ...(deps.sitesEnv ? { env: deps.sitesEnv } : {}),
        })
      : null;
  }

  /**
   * The user's run sites. `list` reads nothing but the sites file's existence when it is absent;
   * `check` and `confirm` start the site's agent once (no project data goes there); `open` opens the sites file in the
   * system's editor.
   */
  async sites(what: SiteOp, name?: string): Promise<SitesState | SiteCheckResult | { readonly message: string }> {
    const s = this.siteCommands;
    switch (what) {
      case 'list':
        return s ? s.list(this.session?.folder ?? null) : { file: null, exists: false, sites: [], error: null, choice: LOCAL };
      case 'check':
      case 'confirm':
        return s ? s.check(name ?? '', what === 'confirm') : { ok: false, message: 'No engine is set up, so no site can be checked.' };
      case 'open':
        return { message: s ? await s.open() : 'No engine is set up.' };
    }
  }

  get state(): ProjectState {
    return {
      engine: this.deps.engine,
      recent: this.recentView,
      opening: this.opening,
      failure: this.failure,
      project: this.session?.view ?? null,
    };
  }

  onState(listener: (s: ProjectState) => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  private emit(): void {
    const s = this.state;
    for (const l of this.listeners) {
      try {
        l(s);
      } catch {
        // a listener's failure is its own
      }
    }
  }

  async init(): Promise<void> {
    this.stored = await this.deps.recent.load();
    await this.updateRecentView();
    this.emit();
  }

  private async updateRecentView(): Promise<void> {
    this.recentView = await withExistence(this.stored);
  }

  /**
   * Applies one change to the recent list as the file holds it now, not as it was read at start: another Studio window
   * may have written it since, and its entries are kept.
   */
  private async setRecent(change: (list: StoredRecent[]) => StoredRecent[]): Promise<void> {
    let latest = this.stored;
    try {
      latest = await this.deps.recent.load();
    } catch {
      // unreadable: the list as read before
    }
    const list = change(latest);
    this.stored = list;
    try {
      await this.deps.recent.save(list);
    } catch {
      // the list is a convenience: a folder that cannot be written does not stop the Studio
    }
    await this.updateRecentView();
  }

  async pick(): Promise<PickResult> {
    const folder = await this.deps.pickFolder();
    if (folder !== null) await this.open(folder);
    return { folder };
  }

  /**
   * Makes a project with the engine and opens it. `pick`: in a folder
   * chosen in the folder dialog; `here`: in the folder of the failed open the engine refused as no project (the page
   * cannot name any other). The Studio writes nothing itself. When the engine refuses because the folder
   * already holds a project file (made meanwhile by someone else), the folder is opened.
   */
  async create(where: CreateWhere): Promise<PickResult> {
    let folder: string | null;
    if (where === 'here') {
      const f = this.failure;
      if (f === null || f.kind !== 'not_a_project') throw new HomeRefusal('no_folder', 'there is no folder that is not a project yet; choose one with New project…');
      folder = f.folder;
    } else {
      folder = await (this.deps.pickNewFolder ?? this.deps.pickFolder)();
      if (folder === null) return { folder };
    }
    const engine = this.deps.engine;
    if (!engine.configured) {
      this.fail({ kind: 'not_configured', folder, message: engine.reason, detail: null });
      this.emit();
      return { folder };
    }
    const seq = ++this.openSeq;
    this.stopWatch();
    this.opening = folder;
    this.failure = null;
    this.emit();
    const init = this.deps.initProject ?? ((f: string) => initProjectCli(rcfdBeside(engine.path), f));
    const r = await init(folder);
    // Cancelled while the engine worked; what it made stays (it is the engine's), nothing is opened
    if (seq !== this.openSeq) return { folder };
    this.opening = null;
    if (!r.ok && !existsSync(path.join(folder, PROJECT_FILE))) {
      this.fail({
        kind: 'not_created',
        folder,
        message: `The engine did not make a project in ${folder}. Choose another folder, or see what the engine said.`,
        detail: r.message,
      });
      this.emit();
      return { folder };
    }
    await this.open(folder);
    return { folder };
  }

  /** Opens a folder of the recent list; the renderer cannot name any other path. */
  async openRecent(path: string): Promise<void> {
    const r = this.stored.find((x) => sameFolder(x.path, path));
    if (!r) throw new HomeRefusal('not_recent', 'only a folder of the recent list can be opened by path; choose others with the folder dialog');
    await this.open(r.path);
  }

  private fail(f: OpenFailure): void {
    this.stopWatch();
    this.failure = f;
  }

  /**
   * A folder the engine refused as no project. Says what it holds (a count of names) and, when it has no project
   * file at all, checks every FIRST_WATCH_MS whether one has appeared (made by Claude Code, the CLI, another program or
   * by hand: the Studio cannot make one, the engine has no command for it) and then opens the folder. Nothing is written.
   */
  private async lookAt(folder: string, seq: number): Promise<void> {
    const entries = await countEntries(folder);
    const ms = this.deps.firstWatchMs ?? FIRST_WATCH_MS;
    const watching = ms > 0 && !existsSync(path.join(folder, PROJECT_FILE));
    const f = this.failure;
    if (seq !== this.openSeq || f === null || f.folder !== folder) return;
    this.failure = { ...f, folderState: { entries, watching } };
    if (!watching) return;
    const timer = setInterval(() => {
      if (!existsSync(path.join(folder, PROJECT_FILE))) return;
      this.stopWatch();
      if (this.opening === null && this.failure?.folder === folder) void this.open(folder);
    }, ms);
    timer.unref();
    this.watch = { folder, timer };
  }

  private stopWatch(): void {
    if (this.watch) clearInterval(this.watch.timer);
    this.watch = null;
  }

  /** Opens `folder`; the project open before stays open until the new one is open, and stays open if it fails. */
  async open(folder: string): Promise<void> {
    const seq = ++this.openSeq;
    const engine = this.deps.engine;
    if (!engine.configured) {
      this.fail({ kind: 'not_configured', folder, message: engine.reason, detail: null });
      this.emit();
      return;
    }
    if (!(await (this.deps.isDirectory ?? isDir)(folder))) {
      this.fail({
        kind: 'not_found',
        folder,
        message: `The folder ${folder} is not there. It may have been moved, renamed or deleted: open it where it is now, or forget it.`,
        detail: null,
      });
      await this.updateRecentView();
      this.emit();
      return;
    }
    this.opening = folder;
    this.stopWatch();
    this.failure = null;
    this.emit();
    // The tests' delay before the engine is asked (none outside them); a cancel during it starts nothing
    await testDelay('projectOpen');
    if (seq !== this.openSeq) return;
    let session: ProjectSession | null = null;
    try {
      session = await ProjectSession.open(folder, engine.path, this.sessionDeps(engine.path), () => this.onView(session));
    } catch (e) {
      if (seq === this.openSeq) {
        this.opening = null;
        const f = openFailure(folder, e);
        this.fail(f);
        if (f.kind === 'not_a_project') await this.lookAt(folder, seq);
        this.emit();
      }
      return;
    }
    if (seq !== this.openSeq) {
      // a later open overtook this one
      await session.close();
      return;
    }
    await this.adopt(folder, session);
  }

  /** What a project session of the engine at `exe` reads with. */
  private sessionDeps(exe: string): Parameters<typeof ProjectSession.open>[2] {
    // The session's reading server is this Studio's canvas of the project, which show_view counts
    const start = this.deps.startServer ?? ((e: string, f: string) => ProjectServer.start(e, f, undefined, { canvas: true }));
    return {
      startServer: (f) => start(exe, f),
      listFiles: this.deps.listFiles ?? filesUnder,
      now: this.now,
      ...(this.deps.pollMs ? { pollMs: this.deps.pollMs } : {}),
      control: this.controlDeps(exe),
      // The remote runs' link state. run.json's site is read once per run whether or not the sites file is
      // there, so a run whose site was removed keeps its badge; a local run adds nothing to the view
      ...(this.siteCommands ? { runSites: (f: string) => new RunSites(f, () => true) } : {}),
    };
  }

  /** Makes a newly opened session the open project's; the one before (and its runner's watch) is closed. */
  private async adopt(folder: string, session: ProjectSession): Promise<void> {
    const before = this.session;
    const beforeRunner = this.runner;
    const same = before !== null && sameFolder(before.folder, folder);
    this.session = session;
    // the same folder again keeps its runner's watch (what the Studio owns stays owned)
    this.runner = same && beforeRunner ? beforeRunner : this.watchRunner(folder, session);
    this.opening = null;
    this.failure = null;
    await this.setRecent((l) => withOpened(l, folder, this.now()));
    this.emit();
    // another project replaced this one without a prompt: its runner's step as for a close that did not ask
    if (beforeRunner && !same) await beforeRunner.close('unasked');
    if (before) await before.close();
  }

  /** The watch of a newly opened project's runner (none without an rcfd-runner beside the engine). */
  private watchRunner(folder: string, session: ProjectSession): RunnerWatch | null {
    const exe = this.deps.engine.configured ? this.deps.engine.path : null;
    const cancel = (run: string) => session.cancelForClose(run);
    let engine: RunnerEngine | null = null;
    if (this.deps.runnerEngine) engine = this.deps.runnerEngine(folder, cancel);
    else if (exe) {
      const runner = path.join(path.dirname(exe), RUNNER_EXE);
      if (existsSync(runner)) engine = cliRunnerEngine(runner, cancel);
    }
    if (!engine) return null;
    return new RunnerWatch(folder, engine, this.deps.keepRunner ?? (() => null), this.deps.runnerLookMs);
  }

  /** What a close of the open project means for its runner (the close prompt asks when it has active runs). */
  async runnerPlan(): Promise<RunnerPlan> {
    return this.runner ? this.runner.plan() : NO_PLAN;
  }

  /**
   * Cancels the opening that is going. The project open before stays open and the recent list is not
   * touched; the opening, overtaken, closes its session (and so its project server) when the engine answers. The
   * engine has no way to stop a project server's start half way, so that one finishes and is then stopped.
   */
  cancelOpen(): boolean {
    if (this.opening === null) return false;
    this.openSeq++;
    this.opening = null;
    this.emit();
    return true;
  }

  /** How run control reaches the engine for a project read by the project server at `exe`. */
  private controlDeps(exe: string): ControlDeps {
    const startControl = this.deps.startControlServer ?? ((e: string, f: string) => ProjectServer.start(e, f, START_TIMEOUT_MS, { readOnly: false }));
    // the runner beside the project server, as the engine's run tools find it (docs/mcp-tools.md); never from PATH (D3)
    const runner = path.join(path.dirname(exe), RUNNER_EXE);
    const ensure =
      this.deps.ensureRunner ??
      ((folder: string) =>
        existsSync(runner)
          ? ensureRunnerCli(runner, folder)
          : Promise.resolve({ ok: false as const, message: `there is no ${RUNNER_EXE} beside ${exe}; build it with cargo build --release -p rcfd-workspace` }));
    const sites = this.siteCommands;
    return {
      startControlServer: (f) => startControl(exe, f),
      ensureRunner: ensure,
      now: this.now,
      ...(sites ? { startOnSite: (f: string, argv: readonly string[]) => sites.start(f, argv) } : {}),
    };
  }

  /** A trash operation of the engine on the open project. */
  async trash(what: TrashWhat, params: Readonly<Record<string, unknown>>): Promise<TrashOutcome> {
    const s = this.session;
    if (!s) return { ok: false, code: 'no_project', message: 'No project is open: open a project folder first.', data: null };
    return s.trash(what, params);
  }

  /** A run-control action on the open project. */
  async action(id: string, params: Readonly<Record<string, unknown>>): Promise<RunActionResult> {
    const s = this.session;
    if (!s) {
      return {
        ok: false,
        request: null,
        failure: { code: 'no_project', problem: 'No project is open, so there is no run to control.', recovery: 'Open a project folder first (Open project folder…).', engine: null },
      };
    }
    // a look before and after: a runner this action starts is the Studio's (src/shared/runner-lifetime.ts)
    await this.runner?.look();
    const r = await s.dispatch(id, params);
    await this.runner?.look();
    // (Q8): the Where of the run just started is the project's next default, kept in the Studio's user data
    if (r.ok && this.siteCommands) {
      if (id === SITE_RUN_CASE && typeof params['site'] === 'string') await this.siteCommands.remember(s.folder, params['site']);
      else if ((id === 'project.run_case' || id === 'project.queue_case') && this.siteCommands.file().exists) await this.siteCommands.remember(s.folder, LOCAL);
    }
    return r;
  }

  private onView(session: ProjectSession | null): void {
    if (session !== null && session === this.session) this.emit();
  }

  async forget(path: string): Promise<void> {
    await this.setRecent((l) => without(l, path));
    if (this.failure && sameFolder(this.failure.folder, path)) {
      this.stopWatch();
      this.failure = null;
    }
    this.emit();
  }

  /**
   * Closes the open project. Its runner first, while the run-control server is there for cancel_run: the step that
   * `runs` (the close prompt's answer) and the rules of src/shared/runner-lifetime.ts give.
   */
  async close(runs: RunnerChoice = 'unasked'): Promise<void> {
    const w = this.runner;
    this.runner = null;
    if (w) await w.close(runs);
    const s = this.session;
    this.session = null;
    this.emit();
    if (s) await s.close();
  }

  /** Reads the open project again; when its server stopped, starts a new one. */
  async refresh(): Promise<void> {
    const s = this.session;
    if (!s) return;
    try {
      if (s.serverStopped) await s.reconnect();
      else await s.refresh();
    } catch (e) {
      this.fail(openFailure(s.folder, e));
      this.emit();
    }
  }

  /** The runner writes the open project's budgets (`set_runner_config`); refused when no project is open. */
  setRunnerConfig(args: Record<string, unknown>): Promise<unknown> {
    const s = this.session;
    if (!s) return Promise.reject(new Error('no project is open'));
    return s.setRunnerConfig(args);
  }

  /** One read-only query of the open project's server (the run workspace); refused when no project is open. */
  query(tool: ProjectTool, args: Record<string, unknown>): Promise<unknown> {
    const s = this.session;
    if (!s) return Promise.reject(new Error('no project is open'));
    return s.query(tool, args);
  }

  dismiss(): void {
    this.stopWatch();
    this.failure = null;
    this.emit();
  }

  /**
   * The Studio quits (src/main/index.ts, before anything else stops): the open project's runner gets the step that
   * `runs` gives, as for a close; the project stays open until shutdown().
   */
  async endRunner(runs: RunnerChoice): Promise<void> {
    const w = this.runner;
    this.runner = null;
    if (w) await w.close(runs);
  }

  /** The Studio quits: the open project's runner gets the step that `runs` gives (as for a close), then it closes. */
  async shutdown(runs: RunnerChoice = 'unasked'): Promise<void> {
    this.stopWatch();
    this.openSeq++;
    const w = this.runner;
    this.runner = null;
    if (w) await w.close(runs);
    const s = this.session;
    this.session = null;
    if (s) await s.close();
  }
}

/** A failed open in words: the problem and the next step. */
function openFailure(folder: string, e: unknown): OpenFailure {
  if (e instanceof StartFailure && e.kind === 'not_a_project') {
    return {
      kind: 'not_a_project',
      folder,
      message: `${folder} is not an rcfd project: the engine found no readable rcfd-project.json in it. Choose the project's top folder, the one that holds rcfd-project.json.`,
      detail: e.detail,
    };
  }
  if (e instanceof StartFailure) return { kind: 'engine', folder, message: e.message, detail: e.detail };
  return { kind: 'engine', folder, message: `The engine could not read ${folder}: ${e instanceof Error ? e.message : String(e)}`, detail: null };
}
