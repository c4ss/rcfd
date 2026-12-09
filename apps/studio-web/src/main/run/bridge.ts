// The main-process end of the run port: every message the renderer's preload script sends is
// checked here before the engine is asked. A request must have exactly the fields of its operation; a run is a run id
// (RUN_ID), a step a non-negative safe integer. The open project's read-only project server answers (series.ts).
//
// No Electron import: the port is any object with postMessage and message and close callbacks (the unit tests use
// Node's MessageChannel; src/main/index.ts adapts Electron's MessagePortMain).
import path from 'node:path';
import { BUDGET_KEYS, PNG_NAME, RUN_ID, type BudgetKey, type PageRect, type RunError, type RunReply, type RunRequest } from '../../shared/run.js';
import { readRunLog, reportFile, savePng, type PngDeps, type RunnerBudgetsEngine } from './extras.js';
import { readComparison, readRunAt, readRunSeries, type Query } from './series.js';
import { isId, isPlainObject, need, readRequest, type PartPort } from '../port.js';
import { isOneOf, type Obj } from '../../shared/json.js';
import { errorText } from '../errors.js';

/** Where the bridge asks: the open project's query, or null when no project is open. */
interface RunSource {
  query(): Query | null;
  readonly now: () => string;
  /** The open project's folder (null: none), its runner's budgets (through the engine), the system's opener and the picture of the page. */
  readonly extras?: {
    folder(): string | null;
    budgets: RunnerBudgetsEngine;
    /** Opens a file in the system's program for it; resolves to '' when it did, else to the reason (Electron's shell.openPath). */
    openPath(file: string): Promise<string>;
    png: PngDeps;
  };
}

type ParsedRun = { readonly ok: true; readonly request: RunRequest } | { readonly ok: false; readonly id: number | null; readonly error: RunError };
type RunOp = RunRequest['op'];

const isNum = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v);

function runOf(r: Obj, op: RunOp): string {
  const run = r['run'];
  need(typeof run === 'string' && RUN_ID.test(run), `${op}: the run must be a run id (letters, digits, ".", "_" and "-", at most 128)`);
  return run;
}

function budgetValues(values: unknown): Partial<Record<BudgetKey, number | null>> {
  need(isPlainObject(values), 'setBudgets: the values are an object');
  const out: Partial<Record<BudgetKey, number | null>> = {};
  for (const [k, v] of Object.entries(values)) {
    need(isOneOf(BUDGET_KEYS, k), `setBudgets: unknown key '${k.slice(0, 40)}'`);
    need(v === null || isNum(v), `setBudgets: ${k} is a number or null`);
    out[k] = v;
  }
  return out;
}

function pageRect(rect: unknown): PageRect {
  need(isPlainObject(rect) && Object.keys(rect).sort().join(',') === 'height,width,x,y', 'savePng: the rectangle has exactly x, y, width and height');
  const { x, y, width, height } = rect;
  need(isNum(x) && isNum(y) && isNum(width) && isNum(height), 'savePng: the rectangle is four finite numbers');
  return { x, y, width, height };
}

/** Each operation's members (sorted, with id and op), what is said when they differ, and its request from a message. */
const OPS: { readonly [K in RunOp]: { readonly keys: string; readonly takes: string; readonly read: (r: Obj, id: number) => Extract<RunRequest, { op: K }> } } = {
  series: { keys: 'id,op,run', takes: 'takes exactly a run', read: (r, id) => ({ op: 'series', id, run: runOf(r, 'series') }) },
  at: {
    keys: 'id,op,run,step',
    takes: 'takes exactly a run and a step',
    read: (r, id) => {
      const run = runOf(r, 'at');
      const step = r['step'];
      need(isId(step), 'at: the step must be a non-negative integer');
      return { op: 'at', id, run, step };
    },
  },
  compare: {
    keys: 'id,op,other,run',
    takes: 'takes exactly a run and another run',
    read: (r, id) => {
      const { run, other } = r;
      const isRun = (v: unknown): v is string => typeof v === 'string' && RUN_ID.test(v);
      need(isRun(run) && isRun(other), 'compare: both runs must be run ids (letters, digits, ".", "_" and "-", at most 128)');
      need(other !== run, 'compare: the two runs must differ');
      return { op: 'compare', id, run, other };
    },
  },
  log: { keys: 'id,op,run', takes: 'takes exactly a run', read: (r, id) => ({ op: 'log', id, run: runOf(r, 'log') }) },
  openReport: { keys: 'id,op,run', takes: 'takes exactly a run', read: (r, id) => ({ op: 'openReport', id, run: runOf(r, 'openReport') }) },
  budgets: { keys: 'id,op', takes: 'takes nothing', read: (_, id) => ({ op: 'budgets', id }) },
  setBudgets: {
    keys: 'base,id,op,replace,values',
    takes: 'takes exactly values, a base and replace',
    read: (r, id) => {
      const { base, replace } = r;
      need(base === null || (typeof base === 'string' && /^(fnv64|fnv1a64):[0-9a-f]{16}$/.test(base)), 'setBudgets: the base is the engine’s fnv64: hash, or null');
      need(typeof replace === 'boolean', 'setBudgets: replace is true or false');
      return { op: 'setBudgets', id, values: budgetValues(r['values']), base, replace };
    },
  },
  undoBudgets: {
    keys: 'force,id,op',
    takes: 'takes exactly force',
    read: (r, id) => {
      const force = r['force'];
      need(typeof force === 'boolean', 'undoBudgets: force is true or false');
      return { op: 'undoBudgets', id, force };
    },
  },
  savePng: {
    keys: 'id,name,op,rect',
    takes: 'takes exactly a rectangle and a name',
    read: (r, id) => {
      const rect = pageRect(r['rect']);
      const name = r['name'];
      need(typeof name === 'string' && PNG_NAME.test(name), 'savePng: the name is letters, digits, ".", "_" and "-", ending in .png');
      return { op: 'savePng', id, rect, name };
    },
  },
};

const isOp = (v: unknown): v is RunOp => typeof v === 'string' && Object.hasOwn(OPS, v);

/** Checks one message from the port. Anything not exactly a RunRequest is refused, with the reason. */
export function parseRunRequest(raw: unknown): ParsedRun {
  if (!isPlainObject(raw)) return { ok: false, id: null, error: { code: 'bad_request', message: 'a request is a plain object' } };
  const id = isId(raw['id']) ? raw['id'] : null;
  const bad = (message: string): ParsedRun => ({ ok: false, id, error: { code: 'bad_request', message } });
  if (id === null) return bad("'id' must be a non-negative integer");
  const op = raw['op'];
  if (!isOp(op)) return bad(`unknown op '${String(op).slice(0, 40)}'`);
  const { keys, takes, read } = OPS[op];
  if (Object.keys(raw).sort().join(',') !== keys) return bad(`${op}: ${takes}`);
  const r = readRequest(() => read(raw, id));
  return r.ok ? { ok: true, request: r.value } : bad(r.message);
}

/** Serves one port: requests in, replies out. Ends when the port closes. */
export class RunPortBridge {
  private disposed = false;
  /** Requests refused by parseRunRequest (for tests and diagnostics). */
  refused = 0;

  constructor(
    private readonly port: PartPort,
    private readonly source: RunSource,
  ) {
    port.onMessage((data) => void this.onMessage(data));
    port.onClose(() => this.dispose());
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    try {
      this.port.close();
    } catch {
      // already closed
    }
  }

  private reply(id: number, reply: RunReply): void {
    if (this.disposed) return;
    try {
      this.port.postMessage({ type: 'reply', id, reply });
    } catch {
      this.dispose();
    }
  }

  private async onMessage(data: unknown): Promise<void> {
    const parsed = parseRunRequest(data);
    if (!parsed.ok) {
      this.refused++;
      if (parsed.id !== null) this.reply(parsed.id, { ok: false, error: parsed.error });
      return;
    }
    const r = parsed.request;
    if (r.op === 'savePng' || r.op === 'budgets' || r.op === 'setBudgets' || r.op === 'undoBudgets' || r.op === 'openReport') {
      this.reply(r.id, await this.extra(r));
      return;
    }
    const query = this.source.query();
    if (!query) {
      this.reply(r.id, { ok: false, error: { code: 'no_project', message: 'no project is open' } });
      return;
    }
    try {
      const result =
        r.op === 'series'
          ? await readRunSeries(query, r.run, this.source.now)
          : r.op === 'at'
            ? await readRunAt(query, r.run, r.step)
            : r.op === 'log'
              ? await readRunLog(query, r.run, this.source.now)
              : await readComparison(query, r.run, r.other);
      this.reply(r.id, { ok: true, result });
    } catch (e) {
      this.reply(r.id, { ok: false, error: { code: 'engine', message: errorText(e) } });
    }
  }

  /** 's operations that ask the engine about the runner's budgets, write a PNG the user names, or open a program, in the main process. */
  private async extra(r: Extract<RunRequest, { op: 'savePng' | 'budgets' | 'setBudgets' | 'undoBudgets' | 'openReport' }>): Promise<RunReply> {
    const x = this.source.extras;
    if (!x) return { ok: false, error: { code: 'io', message: 'this window cannot read or write files' } };
    const io = (e: unknown): RunReply => ({ ok: false, error: { code: 'io', message: errorText(e) } });
    if (r.op === 'savePng') {
      try {
        return { ok: true, result: await savePng(x.png, r.rect, r.name) };
      } catch (e) {
        return io(e);
      }
    }
    const folder = x.folder();
    if (folder === null) return { ok: false, error: { code: 'no_project', message: 'no project is open' } };
    try {
      if (r.op === 'budgets') return { ok: true, result: await x.budgets.read(folder) };
      if (r.op === 'setBudgets') return { ok: true, result: await x.budgets.write(folder, r.values, r.base, r.replace) };
      if (r.op === 'undoBudgets') return { ok: true, result: await x.budgets.undo(folder, r.force) };
      // openReport: only a report the engine finds in the run's folder (the run id is checked: no '..', no separator)
      const query = this.source.query();
      if (!query) return { ok: false, error: { code: 'no_project', message: 'no project is open' } };
      const rel = reportFile(r.run);
      try {
        await query('read_project_file', { path: rel, offset: 0, limit: 1 });
      } catch (e) {
        return { ok: false, error: { code: 'not_found', message: `${rel} is not there: ${errorText(e)}` } };
      }
      const why = await x.openPath(path.join(folder, ...rel.split('/')));
      return why === '' ? { ok: true, result: { path: rel } } : { ok: false, error: { code: 'io', message: `${rel} was not opened: ${why}` } };
    } catch (e) {
      return io(e);
    }
  }
}
