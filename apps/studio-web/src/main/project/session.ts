// One open project folder: its engine project server, the lists of the project home as the engine answers them, and the
// live link. The main process asks the engine's change feed every FEED_POLL_MS what changed in
// the folder, from anyone (Claude Code, the CLI, an editor, the runner; each journal line names its actor, and the
// Studio's own servers are started with `--client studio`); when anything did, it reads the lists again.
// Nothing is cached beyond the last answers, and nothing is written to the folder.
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
  type SettingChange,
  VIEW_SHOWN,
  RESULT_PARTS,
  TRASH_OPS,
  type TrashItem,
  type TrashListing,
  type TrashOutcome,
  type TrashWhat,
} from '../../shared/project.js';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { RpcError } from '../service/rpc.js';
import { RunControl, settle, type ControlDeps } from './control.js';
import { entriesOf, type Names } from './listing.js';
import { isActive, readRunDetail, readRuns, stale } from './runs.js';
import type { ProjectServerLike } from './server.js';
import type { RunSite } from '../../shared/sites.js';
import { decodeActor, decodeCanvas, type CanvasView } from '../../shared/canvas.js';
import { arr, num, numOrNull, obj, str } from '../../shared/json.js';

/** Pages the Studio reads of a paged list (100 entries each): the home shows at most 2000 runs and 2000 meshes. */
const MAX_PAGES = 20;
const PAGE = 100;

/** Run details read between two pushes of the view while many are read (the first read of a large project). */
const DETAIL_BATCH = 25;

/** What a pass of `refresh` reads: the run details only, the run list (and details), or every list (and details). */
type ReadKind = 0 | 1 | 2;
const DETAILS: ReadKind = 0;
const RUNS: ReadKind = 1;
const FULL: ReadKind = 2;

interface SessionDeps {
  readonly startServer: (folder: string) => Promise<ProjectServerLike>;
  readonly listFiles: (root: string, top: string) => Promise<Names>;
  readonly now: () => string;
  pollMs?: number;
  /** The progress read of active runs (default RUN_POLL_MS). */
  runPollMs?: number;
  /** Run control (the not-read-only server and the runner's CLI); without it every run-control action is refused. */
  control?: ControlDeps;
  /** The link state of the project's remote runs (src/main/project/sites.ts); without it the view has no runSites. */
  runSites?(folder: string): RunSitesLike;
}

/** What the session asks of its runs' sites after each read of the run list (null: nothing changed). */
interface RunSitesLike {
  update(ids: readonly string[]): Promise<Readonly<Record<string, RunSite>> | null>;
}

const message = (e: unknown): string => (e instanceof Error ? e.message : String(e));
const norm = (p: string): string =>
  p
    .replace(/\\/g, '/')
    .split('/')
    .filter((c) => c !== '' && c !== '.')
    .join('/');

const empty = <T,>(error: string | null = null): Listing<T> => ({ items: [], total: 0, error });

/** One feed entry of `read_feed` as the home keeps it. */
export function changeEntry(e: unknown, seen: string): ChangeEntry {
  const o = obj(e);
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
    actor: decodeActor(o['actor']),
    // The reason and the settings changed, only where the entry has them
    ...(typeof o['reason'] === 'string' ? { reason: o['reason'] } : {}),
    ...(Array.isArray(o['changes']) ? { changes: settingChanges(o['changes']) } : {}),
  };
}

/** A feed entry's `changes` [{path, old, new}] as the journal wrote them (entries without a path dropped). */
function settingChanges(v: readonly unknown[]): SettingChange[] {
  return v.flatMap((c) => {
    const o = obj(c);
    return typeof o['path'] === 'string' ? [{ path: o['path'], old: o['old'] ?? null, new: o['new'] ?? null }] : [];
  });
}

/**
 * Whether a fresh feed entry changes what a shown view reads through `read_view`: the case file of
 * one of its setting panels.
 */
function canvasReadsAgain(canvas: CanvasView | undefined, entries: readonly ChangeEntry[]): boolean {
  // A process panel's steps follow every fresh entry but a view's own
  if ((canvas?.view.panels ?? []).some((p) => p.kind === 'process') && entries.some((e) => e.kind !== VIEW_SHOWN && e.kind !== 'view_exported')) return true;
  const cases = new Set((canvas?.view.panels ?? []).flatMap((p) => (p.kind === 'setting' ? [norm(p.case)] : [])));
  return cases.size > 0 && entries.some((e) => e.path !== null && cases.has(norm(e.path)));
}


interface Lists {
  readonly info: ProjectInfo | null;
  readonly infoError: string | null;
  readonly cases: Listing<CaseEntry>;
  readonly meshes: Listing<MeshEntry>;
  readonly runs: Listing<RunEntry>;
  readonly notes: Listing<NoteEntry>;
  readonly designs: Listing<DesignEntry>;
  /** The project trash. */
  readonly trash: TrashListing;
  readonly skippedRuns: readonly { readonly path: string; readonly message: string }[];
}

/** `project_info` as the home keeps it. */
function projectInfo(v: unknown): ProjectInfo {
  const o = obj(v);
  const c = obj(o['counts']);
  return {
    name: str(o['name']),
    root: str(o['root']),
    schema_version: num(o['schema_version']),
    created: str(o['created']),
    solver_version_created: str(o['solver_version_created']),
    migrated_from: numOrNull(o['migrated_from']),
    counts: { cases: num(c['cases']), meshes: num(c['meshes']), designs: num(c['designs']), notes: num(c['notes']), runs: num(c['runs']), skipped_runs: num(c['skipped_runs']) },
    runs_by_state: Object.fromEntries(Object.entries(obj(o['runs_by_state'])).map(([k, n]) => [k, num(n)])),
    issues: arr(o['issues']).map((i) => ({ path: str(obj(i)['path']), message: str(obj(i)['message']) })),
    issues_total: num(o['issues_total']),
  };
}

/** One entry of `list_meshes` as the home keeps it. */
function meshEntry(x: unknown): MeshEntry {
  const o = obj(x);
  return { path: str(o['path']), kind: str(o['kind'], 'file'), bytes: num(o['bytes']), files: num(o['files'], 1), used_by: arr(o['used_by']).map((c) => str(c)) };
}

/** What `read` gives, or an empty listing with the message of its failure. */
async function listing<T>(read: () => Promise<Listing<T>>): Promise<Listing<T>> {
  try {
    return await read();
  } catch (e) {
    return empty(message(e));
  }
}

/** The meshes (every page up to MAX_PAGES) and, from the first page, the mesh files the engine could not read. */
async function readMeshes(server: ProjectServerLike): Promise<{ readonly meshes: Listing<MeshEntry>; readonly unread: ReadonlyMap<string, string> }> {
  const unread = new Map<string, string>();
  const meshes = await listing(async () => {
    const items: MeshEntry[] = [];
    let total = 0;
    let offset: number | null = 0;
    for (let page = 0; page < MAX_PAGES && offset !== null; page++) {
      const r = obj(await server.call('list_meshes', { offset, limit: PAGE }));
      total = num(r['total']);
      items.push(...arr(r['meshes']).map(meshEntry));
      if (page === 0) for (const u of arr(r['unread'])) unread.set(norm(str(obj(u)['path'])), str(obj(u)['message']));
      offset = typeof r['next_offset'] === 'number' ? r['next_offset'] : null;
    }
    return { items, total, error: null };
  });
  return { meshes, unread };
}

/** The case files with their runs, meshes and the engine's reason when it could not read them. */
function caseEntries(names: Names, runs: readonly RunEntry[], meshes: readonly MeshEntry[], unread: ReadonlyMap<string, string>): Listing<CaseEntry> {
  const runsOf = new Map<string, number>();
  for (const r of runs) runsOf.set(norm(r.case), (runsOf.get(norm(r.case)) ?? 0) + 1);
  const meshesOf = new Map<string, string[]>();
  for (const m of meshes) for (const c of m.used_by) meshesOf.set(norm(c), [...(meshesOf.get(norm(c)) ?? []), m.path]);
  return {
    items: names.names.map((p) => ({ path: p, runs: runsOf.get(p) ?? 0, meshes: meshesOf.get(p) ?? [], unread: unread.get(p) ?? null })),
    total: names.total,
    error: null,
  };
}

/** Trash items the home reads (`list_trash` limit). */
const TRASH_SHOWN = 50;

/** The project trash, newest first (the home shows the first TRASH_SHOWN; the total says how many in all). */
async function readTrash(server: ProjectServerLike): Promise<TrashListing> {
  try {
    const r = obj(await server.call('list_trash', { limit: TRASH_SHOWN }));
    return { items: arr(r['items']).map(trashItem), total: num(r['total']), bytes: num(r['bytes']), error: null };
  } catch (e) {
    return { ...empty<TrashItem>(message(e)), bytes: 0 };
  }
}

/** Reads every list of the home from the engine (and the case and note names, listing.ts). */
export async function readLists(server: ProjectServerLike, root: string, listFiles: SessionDeps['listFiles']): Promise<Lists> {
  let info: ProjectInfo | null = null;
  let infoError: string | null = null;
  try {
    info = projectInfo(await server.call('project_info'));
  } catch (e) {
    infoError = message(e);
  }
  let runs: Listing<RunEntry>;
  let skippedRuns: Lists['skippedRuns'] = [];
  try {
    ({ runs, skippedRuns } = await readRuns(server));
  } catch (e) {
    runs = empty(message(e));
  }
  const { meshes, unread } = await readMeshes(server);
  const cases = await listing(async () => caseEntries(await listFiles(root, 'cases'), runs.items, meshes.items, unread));
  const notes = await listing(async (): Promise<Listing<NoteEntry>> => {
    const names = await listFiles(root, 'notes');
    return { items: names.names.map((p) => ({ path: p })), total: names.total, error: null };
  });
  // Designs/, as the engine counts it (no query of the engine lists it; the names only, as listing.ts does)
  const designs = await listing(async (): Promise<Listing<DesignEntry>> => {
    const d = await entriesOf(root, 'designs');
    return { items: d.entries, total: d.total, error: null };
  });
  return { info, infoError, cases, meshes, runs, notes, designs, trash: await readTrash(server), skippedRuns };
}

/** One item of `list_trash` as the home keeps it. */
function trashItem(x: unknown): TrashItem {
  const o = obj(x);
  return {
    token: str(o['token']),
    kind: str(o['kind']),
    path: str(o['path']),
    parts: arr(o['parts']).map((p) => str(p)),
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

/**
 * The results a run holds, for a `results` trash without parts (the engine refuses a part the run does not hold: the
 * parts there are named; names read, nothing written), or the refusal.
 */
function resultParts(folder: string, run: unknown): string[] | TrashOutcome {
  if (typeof run !== 'string' || !/^[A-Za-z0-9_.-]+$/.test(run) || run.startsWith('.')) return { ok: false, code: -32602, message: 'results: the run is a run id', data: null };
  const parts = RESULT_PARTS.filter((p) => existsSync(join(folder, 'runs', run, p)));
  if (parts.length > 0) return parts;
  return { ok: false, code: 'nothing', message: `Run ${run} holds no stored fields and no output: there are no results to move.`, data: null };
}

export class ProjectSession {
  private server: ProjectServerLike;
  private cursor = 0;
  private timer: NodeJS.Timeout | null = null;
  private refreshing: Promise<void> | null = null;
  /** The widest read asked for while a pass runs (null: none). */
  private wanted: ReadKind | null = null;
  private closedNow = false;
  /** A method, not a field: it changes while a read awaits the engine. */
  private closed(): boolean {
    return this.closedNow;
  }
  private readonly pollMs: number;
  private readonly runPollMs: number;
  /** When the run list was last read (ms, Date.now()), for the progress read of active runs (RUN_POLL_MS). */
  private runsReadAt = 0;
  /** Run control, made on the first action. */
  private control: RunControl | null = null;
  /** Until when (Date.now) the feed is read at RUN_FAST_POLL_MS after a run-control action. */
  private boostUntil = 0;
  private polling = false;
  private readonly slowTimers = new Set<NodeJS.Timeout>();
  /** The remote runs' link state (null: not followed). */
  private readonly sites: RunSitesLike | null;
  view: ProjectView;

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

  /** Starts the folder's project server, reads the feed's cursor and then the lists, and starts following the feed. */
  static async open(folder: string, enginePath: string, deps: SessionDeps, onChange: (view: ProjectView) => void): Promise<ProjectSession> {
    const server = await deps.startServer(folder);
    try {
      // the cursor first: whatever changes after it is in the feed, so no change between the two reads is missed
      const cursor = num(obj(await server.call('read_feed'))['cursor']);
      const lists = await readLists(server, folder, deps.listFiles);
      const s = new ProjectSession(folder, enginePath, deps, onChange, server, lists, cursor);
      s.watch(server);
      s.schedule();
      // the runs' details after the first view is out, so a project with many runs opens at once
      void s.read(DETAILS);
      // The view shown last, if any (a failure here leaves the view without a canvas)
      void s.readCanvas(true);
      return s;
    } catch (e) {
      await server.close();
      throw e;
    }
  }

  private watch(server: ProjectServerLike): void {
    server.onExit((why) => {
      if (this.closed() || server !== this.server) return;
      this.stopTimer();
      this.set({ liveness: { live: false, since: this.deps.now(), reason: `The engine's project server stopped (${why}).`, serverStopped: true } });
    });
  }

  private set(patch: Partial<ProjectView>): void {
    const next = { ...this.view, ...patch };
    // Whether the runner has acted on each run-control request, from the lists just read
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
    if (this.closed() || this.server.exited) return;
    this.timer = setTimeout(() => void this.poll(), Date.now() < this.boostUntil ? Math.min(RUN_FAST_POLL_MS, this.pollMs) : this.pollMs);
  }

  /** The feed from the cursor on (at most 10 pages of 200): its fresh entries and how many it dropped. */
  private async readFeed(server: ProjectServerLike): Promise<{ readonly fresh: ChangeEntry[]; readonly dropped: number }> {
    const fresh: ChangeEntry[] = [];
    let dropped = 0;
    for (let i = 0; i < 10; i++) {
      const r = obj(await server.call('read_feed', { since: this.cursor, limit: 200 }));
      const seen = this.deps.now();
      for (const e of arr(r['entries'])) fresh.push(changeEntry(e, seen));
      dropped += num(r['dropped']);
      // `next` is the number of the last entry returned (null when none); `cursor` the feed's latest
      const next = r['next'];
      const latest = num(r['cursor'], this.cursor);
      if (typeof next !== 'number') {
        this.cursor = Math.max(this.cursor, latest);
        break;
      }
      this.cursor = next;
      if (latest <= next) break;
    }
    return { fresh, dropped };
  }

  /** What the feed's fresh entries ask for: the canvas and the lists read again, or the progress of active runs. */
  private async follow(fresh: ChangeEntry[], dropped: number): Promise<void> {
    if (fresh.length > 0 || dropped > 0) {
      // A view shown by a client is read first, so the canvas does not wait for the lists
      // And again when a setting panel's case changed, so the value comes with its change
      if (fresh.some((e) => e.kind === VIEW_SHOWN) || canvasReadsAgain(this.view.canvas, fresh)) await this.readCanvas(false);
      this.set({ changes: [...fresh.reverse(), ...this.view.changes].slice(0, MAX_CHANGES) });
      await this.refresh();
    } else if (this.hasActiveRun() && Date.now() - this.runsReadAt >= this.runPollMs) {
      // The feed reports state changes, not progress; an active run's step is read from its status.json
      await this.read(RUNS);
    }
  }

  /** One read of the feed; a refresh of the lists when it holds anything. */
  private async poll(): Promise<void> {
    if (this.closed() || this.server.exited || this.polling) return;
    this.polling = true;
    const server = this.server;
    try {
      const { fresh, dropped } = await this.readFeed(server);
      if (server !== this.server || this.closed()) return;
      if (!this.view.liveness.live) this.set({ liveness: { live: true, since: this.deps.now() } });
      await this.follow(fresh, dropped);
    } catch (e) {
      if (server === this.server && !this.closed() && !server.exited) {
        this.set({ liveness: { live: false, since: this.deps.now(), reason: `The engine's change feed could not be read: ${message(e)}`, serverStopped: false } });
      }
    } finally {
      this.polling = false;
      if (server === this.server) this.schedule();
    }
  }

  /**
   * One run-control action. The engine's answer is in the view at once (the request, with the run it made or is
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
    if (this.closed()) {
      return { ok: false, request: null, failure: { code: 'no_project', problem: 'The project was closed.', recovery: 'Open the project again.', engine: null } };
    }
    this.control ??= new RunControl(this.folder, this.deps.control);
    const r = await this.control.dispatch(action, params, this.view);
    if (this.closed() || !r.request) return r;
    this.set({ runRequests: [r.request, ...(this.view.runRequests ?? [])].slice(0, RUN_REQUESTS_KEPT) });
    if (r.request.outcome === 'accepted') {
      this.boostUntil = Date.now() + RUN_BOOST_MS;
      if (!this.polling) this.schedule();
      void this.read(RUNS);
      const t = setTimeout(() => {
        this.slowTimers.delete(t);
        if (!this.closed()) this.set({});
      }, RUN_SLOW_MS + 20);
      this.slowTimers.add(t);
    }
    return r;
  }

  /**
   * `read_view`, the view a client asked this Studio to show, into the view's `canvas`. `quiet` (the
   * read when the project opens): a failure changes nothing; otherwise its message is the view's `canvasError`.
   */
  async readCanvas(quiet: boolean): Promise<void> {
    const server = this.server;
    try {
      const canvas = decodeCanvas(await server.call('read_view'), this.deps.now());
      if (this.closed() || server !== this.server || !canvas) return;
      const { canvasError: _dropped, ...rest } = this.view;
      this.view = rest;
      this.set({ canvas });
    } catch (e) {
      if (!quiet && !this.closed()) this.set({ canvasError: message(e) });
    }
  }

  /** Reads the lists again (coalesced: a request during a read makes one more read after it). */
  refresh(): Promise<void> {
    return this.read(FULL);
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
    this.wanted = this.wanted === null || kind > this.wanted ? kind : this.wanted;
    if (this.refreshing) return this.refreshing;
    this.refreshing = (async () => {
      try {
        while (this.wanted !== null) {
          const k = this.wanted;
          this.wanted = null;
          if (!(await this.pass(k))) break;
        }
      } finally {
        this.refreshing = null;
      }
    })();
    return this.refreshing;
  }

  /** One pass of `read`; false when the session closed or its server stopped. */
  private async pass(k: ReadKind): Promise<boolean> {
    if (this.closed() || this.server.exited) return false;
    if (k === FULL) {
      const lists = await readLists(this.server, this.folder, this.deps.listFiles);
      if (this.closed()) return false;
      this.runsReadAt = Date.now();
      this.set({ ...lists, readAt: this.deps.now() });
    } else if (k === RUNS && !(await this.readRunList())) {
      return false;
    }
    await this.readDetails(k === FULL);
    await this.readSites();
    return true;
  }

  /** The run list alone; false when the session closed meanwhile. */
  private async readRunList(): Promise<boolean> {
    let read: Awaited<ReturnType<typeof readRuns>> | null = null;
    try {
      read = await readRuns(this.server);
    } catch (e) {
      if (!this.closed()) this.set({ runs: { items: [], total: 0, error: message(e) }, readAt: this.deps.now() });
    }
    if (this.closed()) return false;
    this.runsReadAt = Date.now();
    if (read) this.set({ runs: read.runs, skippedRuns: read.skippedRuns, readAt: this.deps.now() });
    return true;
  }

  /** `run_status` of each listed run whose state or step changed since its last answer; details of runs gone are dropped. */
  private async readDetails(retryErrors: boolean): Promise<void> {
    const { items } = this.view.runs;
    const listed = new Set(items.map((r) => r.id));
    const details = new Map(Object.entries(this.view.runDetails).filter(([id]) => listed.has(id)));
    const errors = new Map(Object.entries(this.view.runDetailErrors).filter(([id]) => listed.has(id)));
    // a run the engine could not answer for is asked again when its state changes, when it is active, or on a full read
    const todo = items.filter((r) => stale(r, details.get(r.id)) && (retryErrors || !errors.has(r.id) || isActive(r.state)));
    const pruned = details.size !== Object.keys(this.view.runDetails).length || errors.size !== Object.keys(this.view.runDetailErrors).length;
    const push = () => this.set({ runDetails: Object.fromEntries(details), runDetailErrors: Object.fromEntries(errors) });
    if (todo.length === 0) {
      if (pruned) push();
      return;
    }
    const server = this.server;
    let n = 0;
    for (const r of todo) {
      if (this.closed() || server !== this.server || server.exited) return;
      try {
        details.set(r.id, await readRunDetail(server, r.id, this.deps.now));
        errors.delete(r.id);
      } catch (e) {
        errors.set(r.id, message(e));
      }
      if (++n % DETAIL_BATCH === 0) push();
    }
    if (this.closed() || server !== this.server) return;
    push();
  }

  /** The link state of the listed remote runs, when it changed (nothing at all while there is no sites file). */
  private async readSites(): Promise<void> {
    if (!this.sites || this.closed()) return;
    let next: Readonly<Record<string, RunSite>> | null = null;
    try {
      next = await this.sites.update(this.view.runs.items.map((r) => r.id));
    } catch {
      return;
    }
    if (next && !this.closed()) this.set({ runSites: next });
  }

  /** The close's "Stop runs and close": cancel_run through the run-control server; false when it cannot be reached. */
  async cancelForClose(run: string): Promise<boolean> {
    if (!this.deps.control || this.closed()) return false;
    this.control ??= new RunControl(this.folder, this.deps.control);
    try {
      await this.control.cancelForClose(run);
      return true;
    } catch {
      return false;
    }
  }

  /** The runner writes its budgets through the run-control server (made on first use, as for an action). */
  setRunnerConfig(args: Record<string, unknown>): Promise<unknown> {
    if (!this.deps.control) return Promise.reject(new Error('Run control is not set up in this Studio, so the runner’s budgets cannot be written.'));
    if (this.closed()) return Promise.reject(new Error('the project was closed'));
    this.control ??= new RunControl(this.folder, this.deps.control);
    return this.control.setRunnerConfig(args);
  }

  /**
   * A trash operation through the run-control server (made on first use, as for an action); the lists are
   * read again after it. For a case file the engine's hash of it is read first (read_project_file) and sent as the
   * base, so a file another writer changed since is refused (1200). Never rejects.
   */
  async trash(what: TrashWhat, params: Readonly<Record<string, unknown>>): Promise<TrashOutcome> {
    const refused = (code: number | string, msg: string, data: unknown = null): TrashOutcome => ({ ok: false, code, message: msg, data });
    if (!this.deps.control) return refused('unavailable', 'Run control is not set up in this Studio, so the engine’s trash cannot be reached.');
    if (this.closed()) return refused('no_project', 'The project was closed.');
    const extra = Object.keys(params).filter((k) => !TRASH_KEYS[what].includes(k));
    if (extra.length) return refused('bad_request', `${what}: takes ${TRASH_KEYS[what].join(', ')}, not ${extra.join(', ')}`);
    this.control ??= new RunControl(this.folder, this.deps.control);
    try {
      const args: Record<string, unknown> = { ...params };
      if (what === 'results' && params['parts'] === undefined) {
        const parts = resultParts(this.folder, params['run']);
        if (!Array.isArray(parts)) return parts;
        args['parts'] = parts;
      }
      if (what === 'case') {
        args['base_hash'] = obj(await this.server.call('read_project_file', { path: params['path'], limit: 1 }))['hash'];
      }
      const result = obj(await this.control.callTrash(TRASH_OPS[what], args));
      if (!this.closed()) void this.read(FULL);
      return { ok: true, result };
    } catch (e) {
      if (e instanceof RpcError) return refused(e.code, e.message, e.data ?? null);
      return refused('engine', message(e));
    }
  }

  /**
   * One query of this folder's read-only project server, for the run workspace (src/main/run/). Refused when
   * the session is closed or its server stopped.
   */
  query(tool: ProjectTool, args: Record<string, unknown>): Promise<unknown> {
    if (this.closed()) return Promise.reject(new Error('the project was closed'));
    if (this.server.exited) return Promise.reject(new Error("the engine's project server stopped; Reconnect starts a new one"));
    return this.server.call(tool, args);
  }

  get serverStopped(): boolean {
    return this.server.exited;
  }

  /** After the server stopped: a new one, a new cursor, the lists read again, and the feed followed again. */
  async reconnect(): Promise<void> {
    if (this.closed() || !this.server.exited) return this.refresh();
    const server = await this.deps.startServer(this.folder);
    if (this.closed()) {
      await server.close();
      return;
    }
    try {
      const cursor = num(obj(await server.call('read_feed'))['cursor']);
      const lists = await readLists(server, this.folder, this.deps.listFiles);
      this.server = server;
      this.cursor = cursor;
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
    this.closedNow = true;
    this.stopTimer();
    for (const t of this.slowTimers) clearTimeout(t);
    this.slowTimers.clear();
    await Promise.all([this.server.close(), this.control?.close()]);
  }
}
