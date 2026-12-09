// The main-process end of the project port (src/shared/project.ts): every message the renderer's preload script sends is
// checked here before the home acts on it. A request must have exactly the fields of its operation; a path is a string
// of at most 4096 characters, and `open` accepts only a folder of the recent list (home.ts). State changes go back the
// same way.
//
// No Electron import: the port is any object with postMessage and message and close callbacks (the unit tests use
// Node's MessageChannel; src/main/index.ts adapts Electron's MessagePortMain).
import {
  CLAUDE_CODE_OPS,
  CREATE_WHERE,
  type ClaudeCodeWhat,
  TRASH_OPS,
  type CreateWhere,
  type ProjectError,
  type ProjectReply,
  type ProjectRequest,
  type ProjectState,
  type RunActionResult,
  type TrashOutcome,
  type TrashWhat,
} from '../../shared/project.js';
import { NO_PLAN, type RunnerChoice, type RunnerPlan } from '../../shared/runner-lifetime.js';
import { HomeRefusal } from './home.js';
import { isSiteName, LOCAL, SITE_OPS, type SiteOp } from '../../shared/sites.js';
import { isId, isPlainObject, type PartPort } from '../port.js';
import { isOneOf, type Obj } from '../../shared/json.js';
import { errorText } from '../errors.js';
import type { PortMessage } from '../../shared/ipc.js';

export const MAX_PATH_CHARS = 4096;

/** The part of ProjectHome the bridge uses. */
interface BridgeHome {
  readonly state: ProjectState;
  onState(listener: (s: ProjectState) => void): () => void;
  pick(): Promise<unknown>;
  openRecent(path: string): Promise<void>;
  forget(path: string): Promise<void>;
  /** `runs`: the close prompt's answer for an owned runner's active runs (src/shared/runner-lifetime.ts). */
  close(runs?: RunnerChoice): Promise<void>;
  refresh(): Promise<void>;
  /** What a close means for the open project's runner (optional so that a home without it answers NO_PLAN). */
  runnerPlan?(): Promise<RunnerPlan>;
  dismiss(): void;
  /** A run-control action (the home answers it; optional so that a home without run control refuses it). */
  action?(id: string, params: Readonly<Record<string, unknown>>): Promise<RunActionResult>;
  /** Cancels the opening that is going; true when there was one. */
  cancelOpen?(): boolean;
  /** Makes a project with the engine and opens it (optional so that a home without it refuses it). */
  create?(where: CreateWhere): Promise<unknown>;
  /** A trash operation of the engine on the open project (optional so that a home without it refuses it). */
  trash?(what: TrashWhat, params: Readonly<Record<string, unknown>>): Promise<TrashOutcome>;
  /** The user's run sites (optional so that a home without it answers that there are none). */
  sites?(what: SiteOp, name?: string): Promise<unknown>;
}

/** Claude Code's registration and launch (src/main/claudecode/register.ts). */
interface BridgeClaudeCode {
  do(what: ClaudeCodeWhat): Promise<unknown>;
}

/** The longest action id the port accepts, and the most bytes of an action's parameters as JSON. */
const MAX_ACTION_CHARS = 64;
const MAX_ACTION_PARAMS_BYTES = 64 * 1024;

/** Null when `v` is a plain object of JSON values (no functions, no class instances, nothing nested deeper than 8). */
function jsonObjectProblem(v: unknown, depth = 0): string | null {
  if (depth > 8) return 'nested too deep';
  if (v === null || typeof v === 'boolean' || typeof v === 'string') return null;
  if (typeof v === 'number') return Number.isFinite(v) ? null : 'not a finite number';
  if (Array.isArray(v)) {
    for (const x of v) {
      const p = jsonObjectProblem(x, depth + 1);
      if (p) return p;
    }
    return null;
  }
  if (isPlainObject(v)) {
    for (const x of Object.values(v)) {
      const p = jsonObjectProblem(x, depth + 1);
      if (p) return p;
    }
    return null;
  }
  return 'not a JSON value';
}

type ParsedProject =
  | { readonly ok: true; readonly request: ProjectRequest }
  | { readonly ok: false; readonly id: number | null; readonly error: ProjectError };

/** The operations without arguments. */
const NO_ARGS = ['state', 'pick', 'runnerPlan', 'refresh', 'dismiss', 'cancel'] as const;

const isTrashWhat = (v: unknown): v is TrashWhat => typeof v === 'string' && Object.hasOwn(TRASH_OPS, v);

/** The parameters of an action or a trash operation: a plain object of JSON values of bounded size, or why not. */
function parseParams(op: 'action' | 'trash', params: unknown): Obj | string {
  if (!isPlainObject(params)) return `${op}: params must be a plain object`;
  const problem = jsonObjectProblem(params);
  if (problem) return `${op}: params: ${problem}`;
  if (JSON.stringify(params).length > MAX_ACTION_PARAMS_BYTES) return `${op}: params are larger than ${MAX_ACTION_PARAMS_BYTES} bytes`;
  return params;
}

function parseClose(raw: Obj, id: number, keys: string): ProjectRequest | string {
  if (keys === 'id,op') return { op: 'close', id };
  const runs = raw['runs'];
  if (keys !== 'id,op,runs' || (runs !== 'stop' && runs !== 'keep')) return "close: takes nothing, or runs: 'stop' or 'keep'";
  return { op: 'close', id, runs };
}

function parsePath(op: 'open' | 'forget', raw: Obj, id: number, keys: string): ProjectRequest | string {
  if (keys !== 'id,op,path') return `${op}: takes exactly a path`;
  const path = raw['path'];
  if (typeof path !== 'string' || path.length === 0 || path.length > MAX_PATH_CHARS || path.includes('\0')) {
    return `${op}: the path must be a non-empty string of at most ${MAX_PATH_CHARS} characters`;
  }
  return { op, id, path };
}

function parseAction(raw: Obj, id: number, keys: string): ProjectRequest | string {
  if (keys !== 'action,id,op,params') return 'action: takes exactly an action and its params';
  const action = raw['action'];
  if (typeof action !== 'string' || !/^[a-z]+(\.[a-z_]+)+$/.test(action) || action.length > MAX_ACTION_CHARS) {
    return `action: the action must be an action id of at most ${MAX_ACTION_CHARS} characters`;
  }
  const params = parseParams('action', raw['params']);
  return typeof params === 'string' ? params : { op: 'action', id, action, params };
}

function parseTrash(raw: Obj, id: number, keys: string): ProjectRequest | string {
  if (keys !== 'id,op,params,what') return 'trash: takes exactly what and its params';
  const what = raw['what'];
  if (!isTrashWhat(what)) return `trash: what must be one of ${Object.keys(TRASH_OPS).join(', ')}`;
  const params = parseParams('trash', raw['params']);
  return typeof params === 'string' ? params : { op: 'trash', id, what, params };
}

function parseSites(raw: Obj, id: number, keys: string): ProjectRequest | string {
  const { what, name } = raw;
  if (!isOneOf(SITE_OPS, what)) return `sites: what must be one of ${SITE_OPS.join(', ')}`;
  if (what === 'check' || what === 'confirm') {
    if (keys !== 'id,name,op,what') return `sites: ${what} takes exactly what and a site name`;
    if (!isSiteName(name) || name === LOCAL) return `sites: ${what}: the name must be a site name (letters, digits, _ and -, at most 64)`;
    return { op: 'sites', id, what, name };
  }
  return keys === 'id,op,what' ? { op: 'sites', id, what } : `sites: ${what} takes exactly what`;
}

function parseOp(raw: Obj, id: number): ProjectRequest | string {
  const op = raw['op'];
  const keys = Object.keys(raw).sort().join(',');
  if (isOneOf(NO_ARGS, op)) return keys === 'id,op' ? { op, id } : `${op}: takes no arguments`;
  switch (op) {
    case 'close':
      return parseClose(raw, id, keys);
    case 'open':
    case 'forget':
      return parsePath(op, raw, id, keys);
    case 'create': {
      if (keys !== 'id,op,where') return 'create: takes exactly where';
      const where = raw['where'];
      return isOneOf(CREATE_WHERE, where) ? { op, id, where } : `create: where must be one of ${CREATE_WHERE.join(', ')}`;
    }
    case 'action':
      return parseAction(raw, id, keys);
    case 'trash':
      return parseTrash(raw, id, keys);
    case 'claudeCode': {
      if (keys !== 'id,op,what') return 'claudeCode: takes exactly what';
      const what = raw['what'];
      return isOneOf(CLAUDE_CODE_OPS, what) ? { op, id, what } : `claudeCode: what must be one of ${CLAUDE_CODE_OPS.join(', ')}`;
    }
    case 'sites':
      return parseSites(raw, id, keys);
    default:
      return `unknown op '${String(op).slice(0, 40)}'`;
  }
}

/** Checks one message from the port. Anything not exactly a ProjectRequest is refused, with the reason. */
export function parseProjectRequest(raw: unknown): ParsedProject {
  if (!isPlainObject(raw)) return { ok: false, id: null, error: { code: 'bad_request', message: 'a request is a plain object' } };
  const id = isId(raw['id']) ? raw['id'] : null;
  if (id === null) return { ok: false, id, error: { code: 'bad_request', message: "'id' must be a non-negative integer" } };
  const r = parseOp(raw, id);
  return typeof r === 'string' ? { ok: false, id, error: { code: 'bad_request', message: r } } : { ok: true, request: r };
}

/** The answer of a home without run control to an action. */
const NO_RUN_CONTROL: RunActionResult = {
  ok: false,
  request: null,
  failure: { code: 'engine', problem: 'This Studio has no run control.', recovery: 'Start a newer Studio.', engine: null },
};

/** The answer of a home without run sites. */
function noSites(what: SiteOp): unknown {
  if (what === 'list') return { file: null, exists: false, sites: [], error: null, choice: LOCAL };
  return what === 'open' ? { message: 'This Studio has no run sites.' } : { ok: false, message: 'This Studio has no run sites.' };
}

/** Serves one port: requests in, replies and state out. Ends when the port closes. */
export class ProjectPortBridge {
  private readonly offState: () => void;
  private disposed = false;
  /** Requests refused by parseProjectRequest (for tests and diagnostics). */
  refused = 0;

  constructor(
    private readonly port: PartPort,
    private readonly home: BridgeHome,
    private readonly claudeCode: BridgeClaudeCode | null = null,
  ) {
    port.onMessage((data) => void this.onMessage(data));
    port.onClose(() => this.dispose());
    this.offState = home.onState((state) => this.post({ type: 'push', push: { kind: 'project.state', state } }));
    this.post({ type: 'push', push: { kind: 'project.state', state: home.state } });
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    this.offState();
    try {
      this.port.close();
    } catch {
      // already closed
    }
  }

  private post(m: PortMessage): void {
    if (this.disposed) return;
    try {
      this.port.postMessage(m);
    } catch {
      this.dispose();
    }
  }

  private reply(id: number, reply: ProjectReply): void {
    this.post({ type: 'reply', id, reply });
  }

  private async onMessage(data: unknown): Promise<void> {
    const parsed = parseProjectRequest(data);
    if (!parsed.ok) {
      this.refused++;
      if (parsed.id !== null) this.reply(parsed.id, { ok: false, error: parsed.error });
      return;
    }
    const r = parsed.request;
    try {
      this.reply(r.id, { ok: true, result: await this.answer(r) });
    } catch (e) {
      const error: ProjectError = e instanceof HomeRefusal ? { code: e.code, message: e.message } : { code: 'bad_request', message: errorText(e) };
      this.reply(r.id, { ok: false, error });
    }
  }

  /** What the home answers to `r` (null for an operation without a result). */
  private async answer(r: ProjectRequest): Promise<unknown> {
    const h = this.home;
    switch (r.op) {
      case 'state':
        return h.state;
      case 'pick':
        return h.pick();
      case 'open':
        await h.openRecent(r.path);
        return null;
      case 'forget':
        await h.forget(r.path);
        return null;
      case 'close':
        await h.close(r.runs ?? 'unasked');
        return null;
      case 'runnerPlan':
        return h.runnerPlan ? h.runnerPlan() : NO_PLAN;
      case 'refresh':
        await h.refresh();
        return null;
      case 'dismiss':
        h.dismiss();
        return null;
      default:
        return this.answerMore(r);
    }
  }

  private async answerMore(r: Extract<ProjectRequest, { op: 'cancel' | 'create' | 'action' | 'sites' | 'trash' | 'claudeCode' }>): Promise<unknown> {
    const h = this.home;
    switch (r.op) {
      case 'cancel':
        return { cancelled: h.cancelOpen?.() ?? false };
      case 'create':
        if (!h.create) throw new Error('this Studio cannot make a project');
        return h.create(r.where);
      case 'action':
        return h.action ? h.action(r.action, r.params) : NO_RUN_CONTROL;
      case 'sites':
        return h.sites ? h.sites(r.what, r.name) : noSites(r.what);
      case 'trash':
        return h.trash ? h.trash(r.what, r.params) : ({ ok: false, code: 'unavailable', message: 'This Studio has no project trash.', data: null } satisfies TrashOutcome);
      case 'claudeCode':
        if (!this.claudeCode) throw new Error('this Studio cannot register or open Claude Code');
        return this.claudeCode.do(r.what);
    }
  }
}
