// The main-process end of the data port (src/shared/data.ts): every message the renderer's preload script sends is
// checked here before any file is read or any request reaches the service. A request must have exactly the fields of
// its operation; a store is `{path}` with a bounded string path; a snapshot is a non-negative
// integer; a field name a bounded string. Local paths are checked again against the data roots (roots.ts) by the
// local route.
//
// No Electron import: the port is any object with postMessage and message and close callbacks, so the unit tests use
// Node's MessageChannel; src/main/data/port.ts adapts Electron's MessagePortMain.
import {
  DERIVE_KINDS,
  type DeriveArgs,
  type DeriveKind,
  DEFAULT_DATA_TIMEOUT_MS,
  MAX_DATA_PATH,
  MAX_DATA_PENDING,
  MAX_DATA_TIMEOUT_MS,
  MAX_FIELD_NAME,
  MIN_DATA_TIMEOUT_MS,
  type DataError,
  type DataReply,
  type DataRequest,
  type DataWireResult,
  type StoreRef,
  type Axis,
} from '../../shared/data.js';
import { isOneOf, type Obj } from '../../shared/json.js';
import { DataFailure, type Job } from './queue.js';
import { exactKeys, isId, isPlainObject, type PartPort } from '../port.js';

/** What serves the requests: src/main/data/service.ts (the two routes). */
export interface DataBackend {
  run(request: Exclude<DataRequest, { op: 'cancel' }>): Job<DataWireResult>;
}

/** A store reference `{path}` with a bounded path without NUL, or why not. */
function parseStore(v: unknown): StoreRef | string {
  if (!isPlainObject(v)) return 'store must be {path}';
  const k = exactKeys(v, ['path'], []);
  if (k) return `store: ${k}`;
  const p = v['path'];
  if (typeof p !== 'string' || p.length === 0 || p.length > MAX_DATA_PATH) return `store: path must be a string of 1 to ${MAX_DATA_PATH} characters`;
  if (p.includes('\0')) return 'store: path holds a NUL character';
  return { path: p };
}

const isTag = (v: unknown): v is string | number => (typeof v === 'string' && v.length <= 64) || isId(v);

/** Most seeds of a rake and steps of a streamline the Studio asks for. */
const MAX_RAKE_SEEDS = 1000;
const MAX_STREAM_STEPS = 10_000;

const isNum = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v);
const isIntIn = (v: unknown, lo: number, hi: number): v is number => typeof v === 'number' && Number.isInteger(v) && v >= lo && v <= hi;
const isPoint = (v: unknown): v is [number, number, number] => Array.isArray(v) && v.length === 3 && v.every(isNum);
const isAxis = (v: unknown): v is Axis => v === 0 || v === 1 || v === 2;
const isFieldName = (v: unknown): v is string => typeof v === 'string' && v.length > 0 && v.length <= MAX_FIELD_NAME;
const DIRECTIONS = ['forward', 'backward', 'both'] as const;
const KEEPS = ['below', 'above'] as const;

/** Why derive arguments are refused; thrown by `need`, caught by parseDeriveArgs. */
class ArgsProblem extends Error {}

function need(ok: boolean, message: string): asserts ok {
  if (!ok) throw new ArgsProblem(message);
}

/** The optional field name of derive arguments (a name, never a flag). */
function optField(v: Obj): string | undefined {
  const f = v['field'];
  need(f === undefined || (isFieldName(f) && !f.startsWith('-')), `args.field must be a field name of 1 to ${MAX_FIELD_NAME} characters`);
  return f;
}

/** The optional plane of a cut: both axis and at, or neither. */
function cutPlane(v: Obj): { readonly axis: Axis; readonly at: number } | null {
  const { axis, at } = v;
  need(axis === undefined || isAxis(axis), 'args.axis must be 0, 1 or 2');
  need(at === undefined || isNum(at), 'args.at must be a finite number');
  if (axis === undefined || at === undefined) {
    need(axis === at, 'args: a cut needs both axis and at');
    return null;
  }
  return { axis, at };
}

function parseRake(r: unknown): { readonly p0: [number, number, number]; readonly p1: [number, number, number]; readonly n: number } {
  need(isPlainObject(r), 'args.rake must be {p0, p1, n}');
  const k = exactKeys(r, ['p0', 'p1', 'n'], []);
  if (k) throw new ArgsProblem(`args.rake: ${k}`);
  const { p0, p1, n } = r;
  need(isPoint(p0) && isPoint(p1), 'args.rake: p0 and p1 must be three finite numbers');
  need(isIntIn(n, 1, MAX_RAKE_SEEDS), `args.rake.n must be an integer from 1 to ${MAX_RAKE_SEEDS}`);
  return { p0, p1, n };
}

/** The members each kind of derived picture may have, and how its arguments are read (throwing ArgsProblem). */
const DERIVE: { readonly [K in DeriveKind]: { readonly keys: readonly string[]; readonly parse: (v: Obj) => DeriveArgs } } = {
  cut_surface: {
    keys: ['axis', 'at', 'keep', 'vectors'],
    parse: (v) => {
      const plane = cutPlane(v);
      const { keep, vectors } = v;
      need(keep === undefined || isOneOf(KEEPS, keep), 'args.keep must be below or above');
      need(vectors === undefined || typeof vectors === 'boolean', 'args.vectors must be a boolean');
      const base = vectors === undefined ? { kind: 'cut_surface' as const } : { kind: 'cut_surface' as const, vectors };
      if (!plane) {
        need(keep === undefined, 'args: keep needs both axis and at');
        return base;
      }
      return keep === undefined ? { ...base, ...plane } : { ...base, ...plane, keep };
    },
  },
  iso: {
    keys: ['field', 'level'],
    parse: (v) => {
      const field = optField(v);
      const level = v['level'];
      need(field !== undefined && isNum(level), 'args: an iso-surface needs field and a finite level');
      return { kind: 'iso', field, level };
    },
  },
  streamlines: {
    keys: ['rake', 'direction', 'maxSteps'],
    parse: (v) => {
      const rake = parseRake(v['rake']);
      const { direction, maxSteps } = v;
      need(direction === undefined || isOneOf(DIRECTIONS, direction), 'args.direction must be forward, backward or both');
      need(maxSteps === undefined || isIntIn(maxSteps, 1, MAX_STREAM_STEPS), `args.maxSteps must be an integer from 1 to ${MAX_STREAM_STEPS}`);
      return { kind: 'streamlines', rake, ...(direction === undefined ? {} : { direction }), ...(maxSteps === undefined ? {} : { maxSteps }) };
    },
  },
  // A slice names its field and its plane, all three required
  slice: {
    keys: ['field', 'axis', 'at'],
    parse: (v) => {
      const field = optField(v);
      const plane = field === undefined ? null : cutPlane(v);
      if (!field || !plane) throw new ArgsProblem('args: a slice needs field, axis and at');
      return { kind: 'slice', field, ...plane };
    },
  },
};

/** Checks the arguments of a derived picture; the reason as a string when they are not exactly DeriveArgs. */
export function parseDeriveArgs(v: unknown): DeriveArgs | string {
  if (!isPlainObject(v)) return 'args must be a plain object';
  const kind = v['kind'];
  if (!isOneOf(DERIVE_KINDS, kind)) return `args.kind must be one of ${DERIVE_KINDS.join(', ')}`;
  const k = exactKeys(v, ['kind'], DERIVE[kind].keys);
  if (k) return `args: ${k}`;
  try {
    return DERIVE[kind].parse(v);
  } catch (e) {
    if (e instanceof ArgsProblem) return e.message;
    throw e;
  }
}

type ParsedData = { readonly ok: true; readonly request: DataRequest } | { readonly ok: false; readonly id: number | null; readonly error: DataError };

const DATA_OPS = ['open', 'field', 'surface', 'surfaceField', 'patchSurface', 'difference', 'derive'] as const;
type DataOp = (typeof DATA_OPS)[number];

/** The members of each operation besides op, id and store. */
const OP_KEYS: Readonly<Record<DataOp, readonly string[]>> = {
  open: [],
  surface: [],
  patchSurface: [],
  field: ['snapshot', 'field'],
  surfaceField: ['snapshot', 'field'],
  difference: ['snapshot', 'other', 'otherSnapshot', 'field'],
  derive: ['snapshot', 'args'],
};

type Common = { readonly id: number; readonly store: StoreRef; readonly tag?: string | number; readonly timeoutMs?: number };

const fieldProblem = (op: string): string => `${op}: the field name must be a string of 1 to ${MAX_FIELD_NAME} characters`;

/** The request of `op` from its checked common part and its own members, or why not. */
function opRequest(op: DataOp, raw: Obj, common: Common): DataRequest | string {
  const { snapshot, field } = raw;
  switch (op) {
    case 'open':
    case 'surface':
    case 'patchSurface':
      return { op, ...common };
    case 'field':
    case 'surfaceField':
      // SurfaceField has the arguments of field (the values come gathered on the store's surface)
      if (!isId(snapshot)) return `${op}: snapshot must be a non-negative integer`;
      return isFieldName(field) ? { op, snapshot, field, ...common } : fieldProblem(op);
    case 'difference':
      return differenceRequest(raw, common);
    case 'derive': {
      // The arguments of one `rcfd post derive`, member by member (parseDeriveArgs)
      if (!isId(snapshot)) return 'derive: snapshot must be a non-negative integer';
      const args = parseDeriveArgs(raw['args']);
      return typeof args === 'string' ? `derive: ${args}` : { op, snapshot, args, ...common };
    }
  }
}

/** Two stores, two snapshots, one field. */
function differenceRequest(raw: Obj, common: Common): DataRequest | string {
  const { snapshot, otherSnapshot, field } = raw;
  const other = parseStore(raw['other']);
  if (typeof other === 'string') return `difference: other ${other}`;
  if (!isId(snapshot) || !isId(otherSnapshot)) return 'difference: snapshot and otherSnapshot must be non-negative integers';
  return isFieldName(field) ? { op: 'difference', snapshot, other, otherSnapshot, field, ...common } : fieldProblem('difference');
}

function parseCancel(raw: Obj, id: number): DataRequest | string {
  const k = exactKeys(raw, ['op', 'id', 'tag'], []);
  if (k) return `cancel: ${k}`;
  const tag = raw['tag'];
  return isTag(tag) ? { op: 'cancel', id, tag } : 'cancel: tag must be a string of at most 64 characters or a non-negative integer';
}

/** The request of a message whose id is `id`, or why it is refused. */
function parseOp(raw: Obj, id: number): DataRequest | string {
  const op = raw['op'];
  if (op === 'cancel') return parseCancel(raw, id);
  if (!isOneOf(DATA_OPS, op)) return `unknown op '${String(op).slice(0, 40)}'`;
  const k = exactKeys(raw, ['op', 'id', 'store', ...OP_KEYS[op]], ['tag', 'timeoutMs']);
  if (k) return `${op}: ${k}`;
  const store = parseStore(raw['store']);
  if (typeof store === 'string') return `${op}: ${store}`;
  const { tag, timeoutMs: t } = raw;
  if (tag !== undefined && !isTag(tag)) return `${op}: tag must be a string of at most 64 characters or a non-negative integer`;
  if (t !== undefined && !isIntIn(t, MIN_DATA_TIMEOUT_MS, MAX_DATA_TIMEOUT_MS)) {
    return `${op}: timeoutMs must be an integer from ${MIN_DATA_TIMEOUT_MS} to ${MAX_DATA_TIMEOUT_MS}`;
  }
  return opRequest(op, raw, { id, store, ...(tag === undefined ? {} : { tag }), ...(t === undefined ? {} : { timeoutMs: t }) });
}

/** Checks one message from the port. Anything not exactly a DataRequest is refused, with the reason. */
export function parseDataRequest(raw: unknown): ParsedData {
  if (!isPlainObject(raw)) return { ok: false, id: null, error: { code: 'bad_request', message: 'a request is a plain object' } };
  const id = isId(raw['id']) ? raw['id'] : null;
  if (id === null) return { ok: false, id, error: { code: 'bad_request', message: "'id' must be a non-negative integer" } };
  const r = parseOp(raw, id);
  return typeof r === 'string' ? { ok: false, id, error: { code: 'bad_request', message: r } } : { ok: true, request: r };
}

interface Pending {
  readonly tag: string | number | undefined;
  readonly job: Job<DataWireResult>;
  readonly timer: NodeJS.Timeout;
}

/** Serves one port: requests in, replies out. Ends when the port closes; its waiting requests are cancelled then. */
export class DataPortBridge {
  private readonly pending = new Map<number, Pending>();
  private disposed = false;
  /** Requests refused by parseDataRequest (for tests and diagnostics). */
  refused = 0;

  constructor(
    private readonly port: PartPort,
    private readonly backend: DataBackend,
  ) {
    port.onMessage((data) => this.onMessage(data));
    port.onClose(() => this.dispose());
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    for (const p of this.pending.values()) {
      clearTimeout(p.timer);
      p.job.cancel();
    }
    this.pending.clear();
    try {
      this.port.close();
    } catch {
      // already closed
    }
  }

  private reply(id: number, reply: DataReply<DataWireResult>): void {
    if (this.disposed) return;
    try {
      this.port.postMessage({ type: 'reply', id, reply });
    } catch {
      this.dispose();
    }
  }

  private onMessage(data: unknown): void {
    const parsed = parseDataRequest(data);
    if (!parsed.ok) {
      this.refused++;
      if (parsed.id !== null) this.reply(parsed.id, { ok: false, error: parsed.error });
      return;
    }
    const r = parsed.request;
    if (r.op === 'cancel') {
      let n = 0;
      for (const [id, p] of this.pending) {
        if (p.tag !== r.tag) continue;
        n++;
        this.settle(id, { ok: false, error: { code: 'cancelled', message: `cancelled (tag ${String(r.tag).slice(0, 64)})` } });
        p.job.cancel();
      }
      this.reply(r.id, { ok: true, result: { kind: 'cancel', cancelled: n } });
      return;
    }
    if (this.pending.has(r.id)) {
      this.reply(r.id, { ok: false, error: { code: 'bad_request', message: `request ${r.id} is already waiting` } });
      return;
    }
    if (this.pending.size >= MAX_DATA_PENDING) {
      this.reply(r.id, { ok: false, error: { code: 'bad_request', message: `at most ${MAX_DATA_PENDING} data requests may wait per window` } });
      return;
    }
    const timeoutMs = r.timeoutMs ?? DEFAULT_DATA_TIMEOUT_MS;
    let job: Job<DataWireResult>;
    try {
      job = this.backend.run(r);
    } catch (e) {
      this.reply(r.id, { ok: false, error: failure(e) });
      return;
    }
    const timer = setTimeout(() => {
      this.settle(r.id, { ok: false, error: { code: 'timeout', message: `no data within ${timeoutMs} ms` } });
      job.cancel(new DataFailure('timeout', 'timeout'));
    }, timeoutMs);
    this.pending.set(r.id, { tag: r.tag, job, timer });
    job.promise.then(
      (result) => this.settle(r.id, { ok: true, result }),
      (e: unknown) => this.settle(r.id, { ok: false, error: failure(e) }),
    );
  }

  /** The first answer of a request wins; later ones (a result after a cancel) are dropped. */
  private settle(id: number, reply: DataReply<DataWireResult>): void {
    const p = this.pending.get(id);
    if (!p) return;
    this.pending.delete(id);
    clearTimeout(p.timer);
    this.reply(id, reply);
  }
}

function failure(e: unknown): DataError {
  if (e instanceof DataFailure) return e.toDataError();
  return { code: 'internal', message: e instanceof Error ? e.message : String(e) };
}
