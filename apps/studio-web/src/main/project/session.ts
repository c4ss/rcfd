// One open project folder: its engine project server, the lists of the project home as the engine answers them, and the
// live link. The main process asks the engine's change feed (`read_feed`, ADR 0188) every FEED_POLL_MS what changed in
// the folder, from anyone (Claude Code, the CLI, an editor, the runner; each journal line names its actor, and the
// Studio's own servers are started with `--client studio`, ADR 0801 Addendum 23); when anything did, it reads the lists again.
// Nothing is cached beyond the last answers, and nothing is written to the folder (G12).
//
// No Electron import: the unit tests drive it with a fake server.
import {
  FEED_POLL_MS,
  MAX_CHANGES,
  RUN_BOOST_MS,
  RUN_FAST_POLL_MS,
  RUN_POLL_MS,
  RUN_REQUESTS_KEPT,
  RUN_SLOW_MS,
  type RunActionResult,
  type RunDetail,
  type CaseEntry,
  type ChangeEntry,
  type Listing,
  type MeshEntry,
  type DesignEntry,
  type NoteEntry,
  type ProjectInfo,
  type ProjectView,
  type RunEntry,
  type ProjectTool,
  type CanvasView,
  type CanvasProcess,
  type CanvasSetting,
  type SettingChange,
  VIEW_SHOWN,
  RESULT_PARTS,
  TRASH_OPS,
  type TrashItem,
  type TrashListing,
  type TrashOutcome,
  type TrashWhat,
} from '../../shared/project.js';
import { existsSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { RpcError } from '../service/rpc.js';
import { RunControl, settle, type ControlDeps } from './control.js';
import { entriesOf, type Names } from './listing.js';
import { RunEnds } from './runEnd.js';
import { isActive, readRunDetail, readRuns, stale } from './runs.js';
import type { ProjectServerLike } from './server.js';
import type { Grip } from '../../shared/grip.js';
import type { RunSite } from '../../shared/sites.js';
import type { StageState } from '../../shared/stage.js';
import { shownRuns, watchesMesh, WINDOW_ENTRY, type Chart, type SceneWindow, type SceneWindows, type WindowOutcome } from '../../shared/windows.js';
import { Together } from './together.js';

/** Pages the Studio reads of a paged list (100 entries each): the home shows at most 2000 runs and 2000 meshes. */
export const MAX_PAGES = 20;
const PAGE = 100;

/** Run details read between two pushes of the view while many are read (the first read of a large project). */
const DETAIL_BATCH = 25;

/** The files of a run folder that the engine's `list_runs` reads. */
const RUN_FILES = ['run.json', 'status.json', 'metrics.json'];

/** What a pass of `refresh` reads: the run details only, the run list (and details), or every list (and details). */
type ReadKind = 0 | 1 | 2;
const DETAILS: ReadKind = 0;
const RUNS: ReadKind = 1;
const FULL: ReadKind = 2;

export interface SessionDeps {
  startServer(folder: string): Promise<ProjectServerLike>;
  listFiles(root: string, top: string): Promise<Names>;
  now(): string;
  pollMs?: number;
  /** F-1689 (ADR 1773 D4): the first reading of the windows belongs to the opening. */
  readonly windowsToo?: boolean;
  /** F-806: the progress read of active runs (default RUN_POLL_MS). */
  runPollMs?: number;
  /** F-807: run control (the not-read-only server and the runner's CLI); without it every run-control action is refused. */
  control?: ControlDeps;
  /** F-848: the link state of the project's remote runs (src/main/project/sites.ts); without it the view has no runSites. */
  runSites?(folder: string): RunSitesLike;
}

/** F-848: what the session asks of its runs' sites after each read of the run list (null: nothing changed). */
export interface RunSitesLike {
  update(ids: readonly string[]): Promise<Readonly<Record<string, RunSite>> | null>;
}

const message = (e: unknown): string => (e instanceof Error ? e.message : String(e));
const str = (v: unknown, d = ''): string => (typeof v === 'string' ? v : d);
const num = (v: unknown, d = 0): number => (typeof v === 'number' && Number.isFinite(v) ? v : d);
const norm = (p: string): string =>
  p
    .replace(/\\/g, '/')
    .split('/')
    .filter((c) => c !== '' && c !== '.')
    .join('/');

const empty = <T,>(error: string | null = null): Listing<T> => ({ items: [], total: 0, error });

/** One feed entry of `read_feed` as the home keeps it. */
export function changeEntry(e: unknown, seen: string): ChangeEntry {
  const o = (e ?? {}) as Record<string, unknown>;
  return {
    n: num(o['n']),
    source: str(o['source'], 'journal'),
    kind: str(o['kind']),
    text: str(o['text'], str(o['kind'])),
    path: typeof o['path'] === 'string' ? o['path'] : null,
    run: typeof o['run'] === 'string' ? o['run'] : null,
    t: typeof o['t'] === 'string' ? o['t'] : null,
    seen,
    who: typeof o['who'] === 'string' ? o['who'] : null,
    actor: actorOf(o['actor']),
    // F-979 (ADR 0807 D3): the reason and the settings changed, only where the entry has them
    ...(typeof o['reason'] === 'string' ? { reason: o['reason'] } : {}),
    ...(Array.isArray(o['changes']) ? { changes: settingChanges(o['changes']) } : {}),
  };
}

/** F-979: a feed entry's `changes` [{path, old, new}] as the journal wrote them (entries without a path dropped). */
function settingChanges(v: readonly unknown[]): SettingChange[] {
  return v.flatMap((c) => {
    const o = (c ?? {}) as Record<string, unknown>;
    return typeof o['path'] === 'string' ? [{ path: o['path'], old: o['old'] ?? null, new: o['new'] ?? null }] : [];
  });
}

/**
 * F-979 (ADR 0807 D3): whether a fresh feed entry changes what a shown view reads through `read_view`: the case file of
 * one of its setting panels.
 */
export function canvasReadsAgain(canvas: CanvasView | undefined, entries: readonly ChangeEntry[]): boolean {
  // F-978 (ADR 0826 D5): a process panel's steps follow every fresh entry but a view's own
  if ((canvas?.view.panels ?? []).some((p) => p.kind === 'process') && entries.some((e) => e.kind !== VIEW_SHOWN && e.kind !== 'view_exported')) return true;
  const cases = new Set((canvas?.view.panels ?? []).filter((p) => p.kind === 'setting' && typeof p.case === 'string').map((p) => norm(p.case!)));
  return cases.size > 0 && entries.some((e) => e.path !== null && cases.has(norm(e.path)));
}

/** ADR 0801 Addendum 23: a journal line's actor `{client, instance: {pid}}` as the home keeps it, or null. */
function actorOf(v: unknown): ChangeEntry['actor'] {
  if (typeof v !== 'object' || v === null) return null;
  const a = v as Record<string, unknown>;
  if (typeof a['client'] !== 'string') return null;
  const pid = (a['instance'] as Record<string, unknown> | undefined)?.['pid'];
  return { client: a['client'], pid: typeof pid === 'number' ? pid : null };
}

export interface Lists {
  readonly info: ProjectInfo | null;
  readonly infoError: string | null;
  readonly cases: Listing<CaseEntry>;
  readonly meshes: Listing<MeshEntry>;
  readonly runs: Listing<RunEntry>;
  readonly notes: Listing<NoteEntry>;
  readonly designs: Listing<DesignEntry>;
  /** ADR 0736: the project trash. */
  readonly trash: TrashListing;
  readonly skippedRuns: readonly { readonly path: string; readonly message: string }[];
}

/** Reads every list of the home from the engine (and the case and note names, listing.ts). */
export async function readLists(server: ProjectServerLike, root: string, listFiles: SessionDeps['listFiles']): Promise<Lists> {
  let info: ProjectInfo | null = null;
  let infoError: string | null = null;
  try {
    info = (await server.call('project_info')) as ProjectInfo;
  } catch (e) {
    infoError = message(e);
  }

  let runs: Listing<RunEntry>;
  let skippedRuns: readonly { readonly path: string; readonly message: string }[] = [];
  try {
    ({ runs, skippedRuns } = await readRuns(server));
  } catch (e) {
    runs = empty(message(e));
  }

  let meshes: Listing<MeshEntry>;
  const unread = new Map<string, string>();
  try {
    const items: MeshEntry[] = [];
    let total = 0;
    let offset: number | null = 0;
    for (let page = 0; page < MAX_PAGES && offset !== null; page++) {
      const r = (await server.call('list_meshes', { offset, limit: PAGE })) as Record<string, unknown>;
      total = num(r['total']);
      for (const x of (r['meshes'] as unknown[] | undefined) ?? []) {
        const o = x as Record<string, unknown>;
        items.push({
          path: str(o['path']),
          kind: str(o['kind'], 'file'),
          bytes: num(o['bytes']),
          files: num(o['files'], 1),
          used_by: ((o['used_by'] as unknown[] | undefined) ?? []).map((c) => str(c)),
        });
      }
      if (page === 0) for (const u of (r['unread'] as unknown[] | undefined) ?? []) unread.set(norm(str((u as Record<string, unknown>)['path'])), str((u as Record<string, unknown>)['message']));
      offset = typeof r['next_offset'] === 'number' ? r['next_offset'] : null;
    }
    meshes = { items, total, error: null };
  } catch (e) {
    meshes = empty(message(e));
  }

  let cases: Listing<CaseEntry>;
  try {
    const names = await listFiles(root, 'cases');
    const runsOf = new Map<string, number>();
    for (const r of runs.items) runsOf.set(norm(r.case), (runsOf.get(norm(r.case)) ?? 0) + 1);
    const meshesOf = new Map<string, string[]>();
    for (const m of meshes.items) for (const c of m.used_by) meshesOf.set(norm(c), [...(meshesOf.get(norm(c)) ?? []), m.path]);
    cases = {
      items: names.names.map((p) => ({ path: p, runs: runsOf.get(p) ?? 0, meshes: meshesOf.get(p) ?? [], unread: unread.get(p) ?? null })),
      total: names.total,
      error: null,
    };
  } catch (e) {
    cases = empty(message(e));
  }

  let notes: Listing<NoteEntry>;
  try {
    const names = await listFiles(root, 'notes');
    notes = { items: names.names.map((p) => ({ path: p })), total: names.total, error: null };
  } catch (e) {
    notes = empty(message(e));
  }

  // F-837: designs/, as the engine counts it (no query of the engine lists it; the names only, as listing.ts does)
  let designs: Listing<DesignEntry>;
  try {
    const d = await entriesOf(root, 'designs');
    designs = { items: d.entries, total: d.total, error: null };
  } catch (e) {
    designs = empty(message(e));
  }

  // ADR 0736: the project trash, newest first (the home shows the first TRASH_SHOWN; the total says how many in all)
  let trash: TrashListing;
  try {
    const r = (await server.call('list_trash', { limit: TRASH_SHOWN })) as Record<string, unknown>;
    trash = { items: ((r['items'] as unknown[] | undefined) ?? []).map(trashItem), total: num(r['total']), bytes: num(r['bytes']), error: null };
  } catch (e) {
    trash = { ...empty<TrashItem>(message(e)), bytes: 0 };
  }

  return { info, infoError, cases, meshes, runs, notes, designs, trash, skippedRuns };
}

/** F-1532: the most points read of one series of a chart, about the pixels it is drawn on. */
export const CHART_POINTS = 1000;

/** Trash items the home reads (`list_trash` limit). */
export const TRASH_SHOWN = 50;

/** One item of `list_trash` as the home keeps it. */
export function trashItem(x: unknown): TrashItem {
  const o = (x ?? {}) as Record<string, unknown>;
  return {
    token: str(o['token']),
    kind: str(o['kind']),
    path: str(o['path']),
    parts: ((o['parts'] as unknown[] | undefined) ?? []).map((p) => str(p)),
    trashed: str(o['trashed']),
    who: str(o['who']),
    reason: typeof o['reason'] === 'string' ? o['reason'] : null,
    bytes: num(o['bytes']),
  };
}

/** The arguments each trash operation takes from the renderer (the engine checks their values). */
const TRASH_KEYS: Readonly<Record<TrashWhat, readonly string[]>> = {
  run: ['run', 'reason'],
  results: ['run', 'parts', 'reason'],
  case: ['path', 'reason'],
  restore: ['token', 'reason'],
  empty: ['tokens', 'older_than_days', 'reason'],
};

/** A file's size and time as one word; `-` when it is not there or cannot be asked for. */
function fileMark(file: string): string {
  try {
    const s = statSync(file);
    return `${s.size}:${s.mtimeMs}`;
  } catch {
    return '-';
  }
}

export class ProjectSession {
  private server: ProjectServerLike;
  private cursor = 0;
  private timer: NodeJS.Timeout | null = null;
  private refreshing: Promise<void> | null = null;
  /** The widest read asked for while a pass runs (null: none). */
  private wanted: ReadKind | null = null;
  private closed = false;
  private readonly pollMs: number;
  private readonly runPollMs: number;
  /** When the run list was last read (ms, Date.now()), for the progress read of active runs (RUN_POLL_MS). */
  private runsReadAt = 0;
  /** F-807: run control, made on the first action. */
  private control: RunControl | null = null;
  /** F-807: until when (Date.now()) the feed is read at RUN_FAST_POLL_MS after a run-control action. */
  private boostUntil = 0;
  private polling = false;
  private slowTimers = new Set<NodeJS.Timeout>();
  /** F-1239 (ADR 1551): the runs that could not be read, by path, with their files' sizes and times before the last attempt. */
  private unreadRuns = new Map<string, string>();
  /** F-848: the remote runs' link state (null: not followed). */
  private readonly sites: RunSitesLike | null;
  view: ProjectView;
  /** F-1423 (ADR 1552 D6): the windows change together. */
  readonly together = new Together(() => this.shownNow());
  /** The last read of the windows, which the next one waits for. */
  private windowsRead: Promise<number | null> = Promise.resolve(null);
  /** F-1423 (ADR 1566): the person's hand on the frame of each window. */
  readonly frames = new Map<string, Grip>();
  /** When the windows were last read (ms, Date.now()). */
  private windowsReadAt = 0;
  /** A run has grown while the windows waited for one another. */
  private windowsAgain = false;
  /** F-1597: the engine has told of a reading, so it also gives them with the windows. */
  private readings = false;
  /** The next snapshot of a replay. */
  private tick: NodeJS.Timeout | null = null;
  /** F-1599: where the runs shown will end. */
  private readonly ends = new RunEnds();
  private due = 0;

  private constructor(
    readonly folder: string,
    private readonly enginePath: string,
    private readonly deps: SessionDeps,
    private readonly onChange: (view: ProjectView) => void,
    server: ProjectServerLike,
    lists: Lists,
    cursor: number,
  ) {
    this.server = server;
    this.cursor = cursor;
    this.pollMs = deps.pollMs ?? FEED_POLL_MS;
    this.runPollMs = deps.runPollMs ?? RUN_POLL_MS;
    this.runsReadAt = Date.now();
    this.sites = deps.runSites?.(folder) ?? null;
    const now = deps.now();
    this.view = {
      folder,
      engine: { ...server.info, path: enginePath },
      ...lists,
      runDetails: {},
      runDetailErrors: {},
      runRequests: [],
      changes: [],
      openedAt: now,
      readAt: now,
      liveness: { live: true, since: now },
    };
  }

  /**
   * Starts the folder's project server, reads the feed's cursor and then the lists, and starts following the feed. An
   * engine that ends without an answer meanwhile is started once more (F-1689, ADR 1773 D5).
   */
  static async open(folder: string, enginePath: string, deps: SessionDeps, onChange: (view: ProjectView) => void): Promise<ProjectSession> {
    try {
      return await ProjectSession.openOnce(folder, enginePath, deps, onChange);
    } catch (e) {
      if (!(e instanceof RpcError && e.code === 'disconnected')) throw e;
      return ProjectSession.openOnce(folder, enginePath, deps, onChange);
    }
  }

  private static async openOnce(folder: string, enginePath: string, deps: SessionDeps, onChange: (view: ProjectView) => void): Promise<ProjectSession> {
    const server = await deps.startServer(folder);
    server.patient = true;
    try {
      // the cursor first: whatever changes after it is in the feed, so no change between the two reads is missed
      const feed = (await server.call('read_feed')) as { cursor?: unknown };
      const lists = await readLists(server, folder, deps.listFiles);
      const s = new ProjectSession(folder, enginePath, deps, onChange, server, lists, num(feed.cursor));
      s.watch(server);
      s.schedule();
      // the runs' details after the first view is out, so a project with many runs opens at once (G21)
      void s.read(DETAILS);
      // F-976 (ADR 0805): the view shown last, if any (a failure here leaves the view without a canvas)
      void s.readCanvas(true);
      // F-1421 (ADR 1533 D8): the named windows, when the project has any (else nothing is asked)
      const windows = existsSync(join(folder, '.rcfd', 'windows')) ? s.readWindows() : null;
      if (deps.windowsToo) await windows;
      server.patient = false;
      return s;
    } catch (e) {
      await server.close();
      throw e;
    }
  }

  private watch(server: ProjectServerLike): void {
    server.onExit((why) => {
      if (this.closed || server !== this.server) return;
      this.stopTimer();
      this.set({ liveness: { live: false, since: this.deps.now(), reason: `The engine's project server stopped (${why}).`, serverStopped: true } });
    });
  }

  private set(patch: Partial<ProjectView>): void {
    const next = { ...this.view, ...patch };
    // F-807: whether the runner has acted on each run-control request, from the lists just read
    const requests = next.runRequests ?? [];
    const settled = requests.some((r) => !r.settled) ? settle(requests, next, performance.timeOrigin + performance.now()) : requests;
    this.view = settled === requests ? next : { ...next, runRequests: settled };
    this.onChange(this.view);
  }

  private stopTimer(): void {
    if (this.timer) clearTimeout(this.timer);
    this.timer = null;
  }

  private schedule(): void {
    this.stopTimer();
    if (this.closed || this.server.exited) return;
    this.timer = setTimeout(() => void this.poll(), Date.now() < this.boostUntil ? Math.min(RUN_FAST_POLL_MS, this.pollMs) : this.pollMs);
  }

  /** One read of the feed; a refresh of the lists when it holds anything. */
  private async poll(): Promise<void> {
    if (this.closed || this.server.exited || this.polling) return;
    this.polling = true;
    const server = this.server;
    try {
      const fresh: ChangeEntry[] = [];
      // F-1422: the runs that have stored more fields
      const grown = new Set<string>();
      // F-1597 (ADR 1682 D4): something was read at a place
      let read = false;
      let dropped = 0;
      for (let i = 0; i < 10; i++) {
        const r = (await server.call('read_feed', { since: this.cursor, limit: 200 })) as Record<string, unknown>;
        const seen = this.deps.now();
        for (const e of (r['entries'] as unknown[] | undefined) ?? []) fresh.push(changeEntry(e, seen));
        for (const run of (r['grown'] as string[] | undefined) ?? []) grown.add(run);
        if (typeof r['readings'] === 'number') read = this.readings = true;
        dropped += num(r['dropped']);
        // `next` is the number of the last entry returned (null when none); `cursor` the feed's latest
        const next = r['next'];
        const latest = num(r['cursor'], this.cursor);
        if (typeof next === 'number') {
          this.cursor = next;
          if (latest > next) continue;
        } else {
          this.cursor = Math.max(this.cursor, latest);
        }
        break;
      }
      // F-1596 (ADR 1681 D5): a window of a mesh is read each time, since no entry says that a stage has ended
      const listed = this.view.sceneWindows?.windows ?? [];
      if ((watchesMesh(listed) || (read && listed.some((w) => w.open))) && !fresh.some((e) => e.kind.startsWith(WINDOW_ENTRY))) {
        await this.readWindows();
        grown.clear();
      }
      if (server !== this.server || this.closed) return;
      if (!this.view.liveness.live) this.set({ liveness: { live: true, since: this.deps.now() } });
      // F-1532 (ADR 1637 D6): the feed does not name a run for a further step, so its progress is looked at again
      for (const run of this.progressDue()) grown.add(run);
      // F-1422 (ADR 1543 D5): an open window shows a run that has stored more, or whose state has changed
      for (const e of fresh) if (e.kind === 'run_state' && e.run) grown.add(e.run);
      const shown = shownRuns(this.view.sceneWindows?.windows ?? []);
      const more = [...grown].some((run) => shown.has(run));
      if (more && !fresh.some((e) => e.kind.startsWith(WINDOW_ENTRY))) await this.readWindows();
      if (fresh.length > 0 || dropped > 0) {
        // F-976 (ADR 0805): a view shown by a client is read first, so the canvas does not wait for the lists
        // F-979 (ADR 0807 D3): and again when a setting panel's case changed, so the value comes with its change
        if (fresh.some((e) => e.kind === VIEW_SHOWN) || canvasReadsAgain(this.view.canvas, fresh)) await this.readCanvas(false);
        // F-1421: the windows too, before the lists
        const windows = fresh.filter((e) => e.kind.startsWith(WINDOW_ENTRY));
        if (windows.length > 0) await this.readWindows(windows.findLast((e) => e.kind === 'window_opened'), 'now');
        this.set({ changes: [...fresh.reverse(), ...this.view.changes].slice(0, MAX_CHANGES) });
        await this.refresh();
      } else if (this.unreadRunsChanged()) {
        await this.refresh();
      } else if (this.hasActiveRun() && Date.now() - this.runsReadAt >= this.runPollMs) {
        // F-806: the feed reports state changes, not progress; an active run's step is read from its status.json
        await this.read(RUNS);
      }
    } catch (e) {
      if (server === this.server && !this.closed && !server.exited) {
        this.set({ liveness: { live: false, since: this.deps.now(), reason: `The engine's change feed could not be read: ${message(e)}`, serverStopped: false } });
      }
    } finally {
      this.polling = false;
      if (server === this.server) this.schedule();
    }
  }

  /**
   * F-807: one run-control action. The engine's answer is in the view at once (the request, with the run it made or is
   * about), the feed is then read fast for RUN_BOOST_MS so the runner's change shows as soon as it writes it, and the
   * run list is read again now. A request still waiting after RUN_SLOW_MS is marked slow.
   */
  async dispatch(action: string, params: Readonly<Record<string, unknown>>): Promise<RunActionResult> {
    if (!this.deps.control) {
      return {
        ok: false,
        request: null,
        failure: {
          code: 'engine',
          problem: 'Run control is not set up in this Studio: it has no way to reach the engine’s run tools.',
          recovery: 'Open the project in a Studio that has its whole engine (rcfd-mcp, rcfd-runner and rcfd in one folder); the project home says what is missing.',
          engine: null,
        },
      };
    }
    if (this.closed) {
      return { ok: false, request: null, failure: { code: 'no_project', problem: 'The project was closed.', recovery: 'Open the project again.', engine: null } };
    }
    this.control ??= new RunControl(this.folder, this.deps.control);
    const r = await this.control.dispatch(action, params, this.view);
    if (this.closed || !r.request) return r;
    this.set({ runRequests: [r.request, ...(this.view.runRequests ?? [])].slice(0, RUN_REQUESTS_KEPT) });
    if (r.request.outcome === 'accepted') {
      this.boostUntil = Date.now() + RUN_BOOST_MS;
      if (!this.polling) this.schedule();
      void this.read(RUNS);
      const t = setTimeout(() => {
        this.slowTimers.delete(t);
        if (!this.closed) this.set({});
      }, RUN_SLOW_MS + 20);
      this.slowTimers.add(t);
    }
    return r;
  }

  /**
   * F-976 (ADR 0805): `read_view`, the view a client asked this Studio to show, into the view's `canvas`. `quiet` (the
   * read when the project opens): a failure changes nothing; otherwise its message is the view's `canvasError`.
   */
  async readCanvas(quiet: boolean): Promise<void> {
    const server = this.server;
    try {
      const r = (await server.call('read_view')) as Record<string, unknown>;
      if (this.closed || server !== this.server || r['exists'] !== true) return;
      const view = r['view'] as CanvasView['view'] | null;
      if (!view || typeof view !== 'object' || !Array.isArray(view.panels)) return;
      const a = r['actor'];
      const canvas: CanvasView = {
        id: str(r['id']),
        shown: typeof r['shown'] === 'string' ? r['shown'] : null,
        actor: actorOf(a) ?? null,
        reason: typeof r['reason'] === 'string' ? r['reason'] : null,
        view,
        readAt: this.deps.now(),
        // F-979 (ADR 0807 D2): the values of the setting panels, when the view has any
        ...(Array.isArray(r['settings']) ? { settings: r['settings'] as CanvasSetting[] } : {}),
        // F-978 (ADR 0826 D5): the steps of the process panels, when the view has any
        ...(Array.isArray(r['process']) ? { process: r['process'] as CanvasProcess[] } : {}),
      };
      const { canvasError: _dropped, ...rest } = this.view;
      this.view = rest;
      this.set({ canvas });
    } catch (e) {
      if (!quiet && !this.closed) this.set({ canvasError: message(e) });
    }
  }

  /**
   * F-1421 (ADR 1533 D8): `list_windows` into the view's `sceneWindows`; `opened`, the feed's last `open_window`, brings
   * its window to the front. A failed read keeps the windows as last read and says why. F-1423: one read after the other;
   * `why`: a run has grown (this waits until the windows show the state before), a command (now), or a replay's next snapshot.
   */
  async readWindows(opened?: ChangeEntry, why: 'grown' | 'now' | 'tick' = 'grown'): Promise<void> {
    if (why === 'grown' && this.together.waiting) {
      this.windowsAgain = true;
      return;
    }
    await this.readNext(opened, why === 'tick');
  }

  /** The runs that have not ended whose progress an open window shows, when the windows were last read a period ago. */
  private progressDue(): string[] {
    if (Date.now() - this.windowsReadAt < this.runPollMs) return [];
    return (this.view.sceneWindows?.windows ?? []).flatMap((w) => (w.open && w.chart?.state !== undefined && isActive(w.chart.state) ? [w.chart.run] : []));
  }

  /** The number of the state read, or null when none was. */
  private readNext(opened?: ChangeEntry, tick = false): Promise<number | null> {
    this.windowsRead = this.windowsRead.then(() => this.readWindowsNow(opened, tick));
    return this.windowsRead;
  }

  private async readWindowsNow(opened: ChangeEntry | undefined, tick: boolean): Promise<number | null> {
    if (this.closed) return null;
    this.windowsReadAt = Date.now();
    const server = this.server;
    const before = this.view.sceneWindows;
    const name = opened?.path?.split('/').pop()?.replace(/\.json$/, '');
    const raised: SceneWindows['raised'] = opened && name ? { n: opened.n, name } : (before?.raised ?? null);
    try {
      const r = (await server.call('list_windows', this.readings ? { readings: true } : undefined)) as Record<string, unknown>;
      const at = performance.now();
      if (this.closed || server !== this.server) return null;
      const state = r['stage'] as StageState | undefined;
      const listed = Array.isArray(r['windows']) ? (r['windows'] as SceneWindow[]) : [];
      const windows = await this.readCharts(server, await this.readCurves(server, listed, state, tick), tick);
      const ends = await this.ends.of((tool, args) => server.call(tool, args), shownRuns(windows));
      if (this.closed || server !== this.server) return null;
      const states = r['value_states'] as SceneWindows['states'];
      const sceneWindows = { windows, raised, error: null, ...(states ? { states } : {}), ...(ends ? { ends } : {}) };
      if (!state) {
        this.set({ sceneWindows });
        return null;
      }
      this.together.next(windows.filter((w) => w.open).map((w) => w.name));
      this.due = at + (state.clock.next_ms ?? 0);
      this.set({ sceneWindows, stage: { ...state, n: this.together.n, shown: this.together.shown } });
      const n = this.together.n;
      this.goOn();
      return n;
    } catch (e) {
      if (!this.closed && server === this.server) this.set({ sceneWindows: { windows: before?.windows ?? [], raised, error: message(e) } });
      return null;
    }
  }

  /** F-1423: all windows are ready for the last state. */
  private shownNow(): void {
    const s = this.view.stage;
    if (this.closed || !s) return;
    this.set({ stage: { ...s, shown: this.together.shown } });
    this.goOn();
  }

  /** F-1423: what comes after a state that is shown: the next snapshot of a replay when it is due, or what a run has stored. */
  private goOn(): void {
    if (this.tick) clearTimeout(this.tick);
    this.tick = null;
    if (this.together.waiting) return;
    if (this.windowsAgain) {
      this.windowsAgain = false;
      void this.readWindows();
    } else if (this.view.stage?.clock.next_ms !== undefined) {
      this.tick = setTimeout(() => void this.readWindows(undefined, 'tick'), Math.max(0, this.due - performance.now()));
    }
  }

  /** F-1423 (ADR 1552 D7): a command of the person's; with `clock` no window shows a further state until one is read after it
   * (F-1775: a read of the replay can still be under way when the command ends). The hold ends also when that read fails.
   * The answer names the first state read after it (ADR 1566 D1); a command that changed nothing (`same`) needs no other. */
  async byHand(clock: boolean, command: () => Promise<WindowOutcome & { readonly same?: boolean }>): Promise<WindowOutcome> {
    if (clock) {
      this.together.hold();
      if (this.tick) clearTimeout(this.tick);
      this.tick = null;
    }
    try {
      const r = await command();
      if (r.ok && r.same) return { ok: true, n: this.together.n };
      // reads follow one another, so after one that failed the next is of a later moment too
      const n = (await this.readNext()) ?? this.together.n + 1;
      return r.ok ? { ok: true, n } : r;
    } finally {
      if (clock) {
        this.together.release();
        if (!this.closed) this.goOn();
      }
    }
  }

  /**
   * F-1422 (ADR 1543 D5): the windows with the histories of the probes that the open windows of curves show. The probes of
   * the scene are those of the same answer, so that a mark and the end of its curve are of one snapshot. F-1423: when the
   * clock does not follow live the values are those of `list_windows`, and a replay reads no history again.
   */
  private async readCurves(server: ProjectServerLike, windows: SceneWindow[], stage: StageState | undefined, tick: boolean): Promise<SceneWindow[]> {
    const live = !stage || stage.clock.mode === 'live';
    const probes = new Map<string, SceneWindow['probes']>();
    for (const w of windows) {
      if (!w.open || !w.curve || probes.has(w.curve.of)) continue;
      const of = w.curve.of;
      const now = windows.find((o) => o.name === of)?.probes ?? {};
      const last = this.view.sceneWindows?.windows.find((o) => o.name === w.name)?.curves;
      if (tick && !live && last && Object.keys(now).every((n) => last[n])) {
        probes.set(of, Object.fromEntries(Object.entries(now).map(([n, p]) => [n, { ...p, history: last[n]!.history }])));
        continue;
      }
      const r = (await server.call('sample_field', { window: of, history: true, max_points: 2000 })) as { probes?: SceneWindow['probes'] };
      const read = r.probes ?? {};
      probes.set(of, live ? read : Object.fromEntries(Object.entries(now).map(([n, p]) => [n, { ...p, history: read[n]?.history }])));
    }
    return probes.size === 0 ? windows : windows.map((w) => ({ ...w, ...(probes.has(w.name) ? { probes: probes.get(w.name) } : {}), ...(w.open && w.curve ? { curves: probes.get(w.curve.of) } : {}) }));
  }

  /** F-1532 (ADR 1637 D2): the windows with the points of the open charts; a replay, which no chart follows, reads none again. */
  private async readCharts(server: ProjectServerLike, windows: readonly SceneWindow[], tick: boolean): Promise<SceneWindow[]> {
    const out: SceneWindow[] = [];
    for (const w of windows) {
      if (!w.open || !w.chart) {
        out.push(w);
        continue;
      }
      const last = this.view.sceneWindows?.windows.find((o) => o.name === w.name)?.chart;
      if (tick && last && last.run === w.chart.run) {
        out.push({ ...w, chart: last });
        continue;
      }
      const r = (await server.call('sample_field', { window: w.name, history: true, max_points: CHART_POINTS })) as { chart?: Chart };
      out.push({ ...w, chart: r.chart ?? w.chart });
    }
    return out;
  }

  /** Reads the lists again (coalesced: a request during a read makes one more read after it). */
  refresh(): Promise<void> {
    return this.read(FULL);
  }

  /**
   * F-1239 (ADR 1551): whether a run the last list could not read may be readable now: one of its files has another size
   * or time than before the last attempt. The feed tells of a run by its events only, so a folder that was read while
   * it was still being copied has no later entry. A run seen here for the first time is tried once more.
   */
  private unreadRunsChanged(): boolean {
    const now = new Map<string, string>();
    for (const { path } of this.view.skippedRuns) now.set(path, RUN_FILES.map((f) => fileMark(join(this.folder, path, f))).join(' '));
    const changed = [...now].some(([path, mark]) => this.unreadRuns.get(path) !== mark);
    this.unreadRuns = now;
    return changed;
  }

  /** Whether a listed run is queued, running or paused (as last read, by its detail when that is newer). */
  private hasActiveRun(): boolean {
    return this.view.runs.items.some((r) => isActive(this.view.runDetails[r.id]?.state ?? r.state));
  }

  /**
   * One coalesced read: every list (FULL), the run list (RUNS) or nothing but the run details (DETAILS), then the
   * `run_status` of each run whose state or step changed since it was last read. A request during a pass makes one
   * more pass after it, as wide as the widest request.
   */
  private read(kind: ReadKind): Promise<void> {
    this.wanted = this.wanted === null ? kind : (Math.max(this.wanted, kind) as ReadKind);
    if (this.refreshing) return this.refreshing;
    this.refreshing = (async () => {
      try {
        while (this.wanted !== null) {
          const k = this.wanted;
          this.wanted = null;
          if (this.closed || this.server.exited) break;
          if (k === FULL) {
            const lists = await readLists(this.server, this.folder, this.deps.listFiles);
            if (this.closed) break;
            this.runsReadAt = Date.now();
            this.set({ ...lists, readAt: this.deps.now() });
          } else if (k === RUNS) {
            let read: Awaited<ReturnType<typeof readRuns>> | null = null;
            try {
              read = await readRuns(this.server);
            } catch (e) {
              if (!this.closed) this.set({ runs: { items: [], total: 0, error: message(e) }, readAt: this.deps.now() });
            }
            if (this.closed) break;
            this.runsReadAt = Date.now();
            if (read) this.set({ runs: read.runs, skippedRuns: read.skippedRuns, readAt: this.deps.now() });
          }
          await this.readDetails(k === FULL);
          await this.readSites();
        }
      } finally {
        this.refreshing = null;
      }
    })();
    return this.refreshing;
  }

  /** `run_status` of each listed run whose state or step changed since its last answer; details of runs gone are dropped. */
  private async readDetails(retryErrors: boolean): Promise<void> {
    const items = this.view.runs.items;
    const listed = new Set(items.map((r) => r.id));
    const details: Record<string, RunDetail> = {};
    const errors: Record<string, string> = {};
    for (const [id, d] of Object.entries(this.view.runDetails)) if (listed.has(id)) details[id] = d;
    for (const [id, m] of Object.entries(this.view.runDetailErrors)) if (listed.has(id)) errors[id] = m;
    // a run the engine could not answer for is asked again when its state changes, when it is active, or on a full read
    const todo = items.filter((r) => stale(r, details[r.id]) && (retryErrors || !(r.id in errors) || isActive(r.state)));
    const pruned = Object.keys(details).length !== Object.keys(this.view.runDetails).length || Object.keys(errors).length !== Object.keys(this.view.runDetailErrors).length;
    if (todo.length === 0) {
      if (pruned) this.set({ runDetails: details, runDetailErrors: errors });
      return;
    }
    const server = this.server;
    let n = 0;
    for (const r of todo) {
      if (this.closed || server !== this.server || server.exited) return;
      try {
        details[r.id] = await readRunDetail(server, r.id, this.deps.now);
        delete errors[r.id];
      } catch (e) {
        errors[r.id] = message(e);
      }
      if (++n % DETAIL_BATCH === 0) this.set({ runDetails: { ...details }, runDetailErrors: { ...errors } });
    }
    if (this.closed || server !== this.server) return;
    this.set({ runDetails: details, runDetailErrors: errors });
  }

  /** F-848: the link state of the listed remote runs, when it changed (nothing at all while there is no sites file). */
  private async readSites(): Promise<void> {
    if (!this.sites || this.closed) return;
    let next: Readonly<Record<string, RunSite>> | null = null;
    try {
      next = await this.sites.update(this.view.runs.items.map((r) => r.id));
    } catch {
      return;
    }
    if (next && !this.closed) this.set({ runSites: next });
  }

  /** The close's "Stop runs and close": cancel_run through the run-control server; false when it cannot be reached. */
  async cancelForClose(run: string): Promise<boolean> {
    if (!this.deps.control || this.closed) return false;
    this.control ??= new RunControl(this.folder, this.deps.control);
    try {
      await this.control.cancelForClose(run);
      return true;
    } catch {
      return false;
    }
  }

  /** F-837 (ADR 0733): the runner writes its budgets through the run-control server (made on first use, as for an action). */
  setRunnerConfig(args: Record<string, unknown>): Promise<unknown> {
    if (!this.deps.control) return Promise.reject(new Error('Run control is not set up in this Studio, so the runner’s budgets cannot be written.'));
    if (this.closed) return Promise.reject(new Error('the project was closed'));
    this.control ??= new RunControl(this.folder, this.deps.control);
    return this.control.setRunnerConfig(args);
  }

  /**
   * ADR 0736: a trash operation through the run-control server (made on first use, as for an action); the lists are
   * read again after it. For a case file the engine's hash of it is read first (read_project_file) and sent as the
   * base, so a file another writer changed since is refused (1200). Never rejects.
   */
  async trash(what: TrashWhat, params: Readonly<Record<string, unknown>>): Promise<TrashOutcome> {
    const refused = (code: number | string, msg: string, data: unknown = null): TrashOutcome => ({ ok: false, code, message: msg, data });
    if (!this.deps.control) return refused('unavailable', 'Run control is not set up in this Studio, so the engine’s trash cannot be reached.');
    if (this.closed) return refused('no_project', 'The project was closed.');
    const extra = Object.keys(params).filter((k) => !TRASH_KEYS[what].includes(k));
    if (extra.length) return refused('bad_request', `${what}: takes ${TRASH_KEYS[what].join(', ')}, not ${extra.join(', ')}`);
    this.control ??= new RunControl(this.folder, this.deps.control);
    try {
      const args: Record<string, unknown> = { ...params };
      if (what === 'results' && params['parts'] === undefined) {
        // the engine refuses a part the run does not hold: the parts there are named (names read, nothing written)
        const run = params['run'];
        if (typeof run !== 'string' || !/^[A-Za-z0-9_.-]+$/.test(run) || run.startsWith('.')) return refused(-32602, 'results: the run is a run id');
        const parts = RESULT_PARTS.filter((p) => existsSync(join(this.folder, 'runs', run, p)));
        if (parts.length === 0) return refused('nothing', `Run ${run} holds no stored fields and no output: there are no results to move.`);
        args['parts'] = parts;
      }
      if (what === 'case') {
        const read = (await this.server.call('read_project_file', { path: params['path'], limit: 1 })) as Record<string, unknown>;
        args['base_hash'] = read['hash'];
      }
      const result = (await this.control.callTrash(TRASH_OPS[what], args)) as Record<string, unknown>;
      if (!this.closed) void this.read(FULL);
      return { ok: true, result: result ?? {} };
    } catch (e) {
      if (e instanceof RpcError) return refused(e.code, e.message, e.data ?? null);
      return refused('engine', message(e));
    }
  }

  /**
   * F-810: one query of this folder's read-only project server, for the run workspace (src/main/run/). Refused when
   * the session is closed or its server stopped.
   */
  query(tool: ProjectTool, args: Record<string, unknown>): Promise<unknown> {
    if (this.closed) return Promise.reject(new Error('the project was closed'));
    if (this.server.exited) return Promise.reject(new Error("the engine's project server stopped; Reconnect starts a new one"));
    return this.server.call(tool, args);
  }

  get serverStopped(): boolean {
    return this.server.exited;
  }

  /** After the server stopped: a new one, a new cursor, the lists read again, and the feed followed again. */
  async reconnect(): Promise<void> {
    if (this.closed || !this.server.exited) return this.refresh();
    const server = await this.deps.startServer(this.folder);
    server.patient = true;
    if (this.closed) {
      await server.close();
      return;
    }
    try {
      const feed = (await server.call('read_feed')) as { cursor?: unknown };
      const lists = await readLists(server, this.folder, this.deps.listFiles);
      server.patient = false;
      this.server = server;
      this.cursor = num(feed.cursor);
      this.watch(server);
      const now = this.deps.now();
      this.runsReadAt = Date.now();
      this.set({ ...lists, engine: { ...server.info, path: this.enginePath }, readAt: now, liveness: { live: true, since: now } });
      this.schedule();
      void this.read(DETAILS);
    } catch (e) {
      await server.close();
      throw e;
    }
  }

  async close(): Promise<void> {
    this.closed = true;
    this.stopTimer();
    this.together.stop();
    if (this.tick) clearTimeout(this.tick);
    for (const t of this.slowTimers) clearTimeout(t);
    this.slowTimers.clear();
    await Promise.all([this.server.close(), this.control?.close()]);
  }
}
