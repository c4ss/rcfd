// The view a client asked this Studio to show with `show_view` (`rcfd-view` 1, crates/rcfd-workspace/src/view.rs), as
// the page holds it, and the decoders that turn `read_view`'s JSON into it. The engine validates the specification;
// the decoders only give it its type, dropping what does not fit. Shared by the main process (which decodes) and the
// page, so it uses neither Node nor DOM types.
import { AXIS_NAMES, type Axis, type Cut } from './data.js';

/** A derived picture a field view starts with (a picture panel's), its defaults filled in. */
export type ViewPicture =
  | { readonly kind: 'iso'; readonly level: number }
  | { readonly kind: 'cut_surface'; readonly cut: Cut | null; readonly vectors: boolean }
  | { readonly kind: 'streamlines'; readonly axis: Axis | null; readonly n: number }
  | { readonly kind: 'slice'; readonly axis: Axis; readonly at: number };

/** A plot, monitor or field panel names a run, or a case whose newest run it follows. */
export type Follows = { readonly run: string; readonly case?: undefined } | { readonly case: string; readonly run?: undefined };

/** One panel of a view specification, as the engine validated it. */
export type CanvasPanel = { readonly title?: string | undefined } & (
  | { readonly kind: 'case'; readonly case: string }
  | ({ readonly kind: 'mesh' } & ({ readonly mesh: string; readonly case?: undefined } | { readonly case: string; readonly mesh?: undefined }))
  | { readonly kind: 'run'; readonly run: string }
  | ({ readonly kind: 'plot' } & Follows)
  | ({ readonly kind: 'monitor'; readonly monitor: string } & Follows)
  | ({ readonly kind: 'field'; readonly field: string; readonly snapshot?: number | undefined } & Follows)
  | { readonly kind: 'setting'; readonly case: string; readonly setting: string }
  | { readonly kind: 'process'; readonly case: string }
  | { readonly kind: 'picture'; readonly run: string; readonly field: string; readonly snapshot?: number | undefined; readonly picture: ViewPicture }
  | { readonly kind: 'mesh_picture'; readonly mesh: string }
  | { readonly kind: 'table'; readonly runs: readonly string[] }
);

export type CanvasKind = CanvasPanel['kind'];

/** A view specification `rcfd-view` version 1. */
export interface CanvasSpec {
  readonly title?: string | undefined;
  readonly columns?: number | undefined;
  readonly panels: readonly CanvasPanel[];
}

/** One shown setting's value as `read_view` read it from its case file; `error` when it could not be read. */
export type CanvasSetting = { readonly panel: number; readonly case: string; readonly setting: string } & (
  | { readonly value: unknown; readonly error?: undefined }
  | { readonly error: string; readonly value?: undefined }
);

/** Who made a step: the client and its process id when the journal names them. */
export interface Actor {
  readonly client: string;
  readonly pid: number | null;
}

export interface SettingChangeEntry {
  readonly path: string;
  readonly old?: unknown;
  readonly new?: unknown;
}

/** One step of a case's process (read_view `process`): a journal line, or a run record. */
export type ProcessStep = {
  readonly i: number;
  readonly phase: string;
  readonly kind: string;
  readonly t: string | null;
  readonly text: string;
  readonly run?: string | undefined;
  readonly actor: Actor | null;
  readonly reason?: string | undefined;
  /** The view of the step's state (a view specification the engine checked), or null. */
  readonly opens: CanvasSpec | null;
} & (
  | { readonly source: 'journal'; readonly step: string; readonly seq?: number | undefined; readonly changes: readonly SettingChangeEntry[] }
  | { readonly source: 'run'; readonly step: 'state'; readonly from: string | null; readonly to: string }
  | { readonly source: 'run'; readonly step: 'warning'; readonly message: string }
  | { readonly source: 'run'; readonly step: 'stop' }
  | { readonly source: 'run'; readonly step: 'residuals'; readonly samples: number; readonly last: Readonly<Record<string, readonly [number, number | null]>> }
  | { readonly source: 'run'; readonly step: 'results'; readonly snapshots: number; readonly fields: readonly string[] }
);

/** The steps of one process panel. */
export interface CanvasProcess {
  readonly panel: number;
  readonly case: string;
  readonly steps: readonly ProcessStep[];
  readonly steps_total: number;
}

/** The shown view, `read_view`'s answer as the session keeps it. */
export interface CanvasView {
  /** The engine's id of this showing (the hash of .rcfd/views/current.json). */
  readonly id: string;
  readonly shown: string | null;
  readonly actor: Actor | null;
  readonly reason: string | null;
  readonly view: CanvasSpec;
  /** When the session read it (the main process's clock). */
  readonly readAt: string;
  /** The value of each setting panel, read again when a change of its case is in the feed. */
  readonly settings: readonly CanvasSetting[];
  /** The steps of each process panel, read again on each fresh entry of the feed. */
  readonly process: readonly CanvasProcess[];
}

type Obj = Readonly<Record<string, unknown>>;
const obj = (v: unknown): Obj | null => (typeof v === 'object' && v !== null && !Array.isArray(v) ? Object.fromEntries(Object.entries(v)) : null);
const str = (v: unknown): string | undefined => (typeof v === 'string' ? v : undefined);
const num = (v: unknown): number | undefined => (typeof v === 'number' && Number.isFinite(v) ? v : undefined);
const list = (v: unknown): readonly unknown[] => (Array.isArray(v) ? v : []);
const strings = (v: unknown): string[] => list(v).filter((x): x is string => typeof x === 'string');
const axis = (v: unknown): Axis | undefined => {
  const i = AXIS_NAMES.findIndex((a) => a === v);
  return i === 0 || i === 1 || i === 2 ? i : undefined;
};

function follows(o: Obj): Follows | null {
  const run = str(o['run']);
  if (run !== undefined) return { run };
  const kase = str(o['case']);
  return kase === undefined ? null : { case: kase };
}

function picture(o: Obj): ViewPicture | null {
  const a = axis(o['axis']);
  const at = num(o['at']) ?? 0;
  switch (o['picture']) {
    case 'iso':
      return { kind: 'iso', level: num(o['level']) ?? 0 };
    case 'slice':
      return { kind: 'slice', axis: a ?? 0, at };
    case 'cut_surface':
      return { kind: 'cut_surface', cut: a === undefined ? null : { axis: a, at: Math.fround(at), keep: o['keep'] === 'above' ? 'above' : 'below' }, vectors: o['vectors'] === true };
    case 'streamlines':
      return { kind: 'streamlines', axis: a ?? null, n: num(o['seeds']) ?? 15 };
    default:
      return null;
  }
}

/** One panel, or null when it does not have the keys of its kind. */
export function decodePanel(v: unknown): CanvasPanel | null {
  const o = obj(v);
  if (!o) return null;
  const head = { title: str(o['title']) };
  const kase = str(o['case']);
  const run = str(o['run']);
  const mesh = str(o['mesh']);
  const field = str(o['field']);
  const snapshot = num(o['snapshot']);
  switch (o['kind']) {
    case 'case':
      return kase === undefined ? null : { ...head, kind: 'case', case: kase };
    case 'mesh':
      return mesh !== undefined ? { ...head, kind: 'mesh', mesh } : kase !== undefined ? { ...head, kind: 'mesh', case: kase } : null;
    case 'run':
      return run === undefined ? null : { ...head, kind: 'run', run };
    case 'plot': {
      const f = follows(o);
      return f && { ...head, kind: 'plot', ...f };
    }
    case 'monitor': {
      const f = follows(o);
      const monitor = str(o['monitor']);
      return f && monitor !== undefined ? { ...head, kind: 'monitor', monitor, ...f } : null;
    }
    case 'field': {
      const f = follows(o);
      return f && field !== undefined ? { ...head, kind: 'field', field, snapshot, ...f } : null;
    }
    case 'setting': {
      const setting = str(o['setting']);
      return kase !== undefined && setting !== undefined ? { ...head, kind: 'setting', case: kase, setting } : null;
    }
    case 'process':
      return kase === undefined ? null : { ...head, kind: 'process', case: kase };
    case 'picture': {
      const p = picture(o);
      return run !== undefined && field !== undefined && p ? { ...head, kind: 'picture', run, field, snapshot, picture: p } : null;
    }
    case 'mesh_picture':
      return mesh === undefined ? null : { ...head, kind: 'mesh_picture', mesh };
    case 'table':
      return { ...head, kind: 'table', runs: strings(o['runs']) };
    default:
      return null;
  }
}

/** A view specification, or null when it has no list of panels. */
export function decodeSpec(v: unknown): CanvasSpec | null {
  const o = obj(v);
  if (!o || !Array.isArray(o['panels'])) return null;
  const panels = o['panels'].map(decodePanel).filter((p): p is CanvasPanel => p !== null);
  return { title: str(o['title']), columns: num(obj(o['layout'])?.['columns']), panels };
}

export function decodeActor(v: unknown): Actor | null {
  const o = obj(v);
  const client = str(o?.['client']);
  if (!o || client === undefined) return null;
  return { client, pid: num(obj(o['instance'])?.['pid']) ?? num(o['pid']) ?? null };
}

function decodeStep(v: unknown): ProcessStep | null {
  const o = obj(v);
  const i = num(o?.['i']);
  const text = str(o?.['text']);
  if (!o || i === undefined || text === undefined) return null;
  const base = {
    i,
    text,
    phase: str(o['phase']) ?? '',
    kind: str(o['kind']) ?? '',
    t: str(o['t']) ?? null,
    actor: decodeActor(o['actor']),
    opens: decodeSpec(o['opens']),
    run: str(o['run']),
    reason: str(o['reason']),
  };
  const step = str(o['step']) ?? '';
  if (o['source'] === 'journal') {
    const changes = list(o['changes']).flatMap((c) => {
      const x = obj(c);
      const path = str(x?.['path']);
      return x && path !== undefined ? [{ path, old: x['old'], new: x['new'] }] : [];
    });
    return { ...base, source: 'journal', step, seq: num(o['seq']), changes };
  }
  switch (step) {
    case 'state':
      return { ...base, source: 'run', step, from: str(o['from']) ?? null, to: str(o['to']) ?? '' };
    case 'warning':
      return { ...base, source: 'run', step, message: str(o['message']) ?? '' };
    case 'stop':
      return { ...base, source: 'run', step };
    case 'residuals': {
      const last: Record<string, readonly [number, number | null]> = {};
      for (const [k, p] of Object.entries(obj(o['last']) ?? {})) {
        const x = num(list(p)[0]);
        if (x !== undefined) last[k] = [x, num(list(p)[1]) ?? null];
      }
      return { ...base, source: 'run', step, samples: num(o['samples']) ?? 0, last };
    }
    case 'results':
      return { ...base, source: 'run', step, snapshots: num(o['snapshots']) ?? 0, fields: strings(o['fields']) };
    default:
      return null;
  }
}

function decodeSetting(v: unknown): CanvasSetting | null {
  const o = obj(v);
  const panel = num(o?.['panel']);
  const kase = str(o?.['case']);
  const setting = str(o?.['setting']);
  if (!o || panel === undefined || kase === undefined || setting === undefined) return null;
  const error = str(o['error']);
  return error !== undefined ? { panel, case: kase, setting, error } : { panel, case: kase, setting, value: o['value'] };
}

function decodeProcess(v: unknown): CanvasProcess | null {
  const o = obj(v);
  const panel = num(o?.['panel']);
  if (!o || panel === undefined) return null;
  const steps = list(o['steps']).map(decodeStep).filter((s): s is ProcessStep => s !== null);
  return { panel, case: str(o['case']) ?? '', steps, steps_total: num(o['steps_total']) ?? steps.length };
}

/** `read_view`'s answer as the session keeps it, or null when no view is shown. */
export function decodeCanvas(r: unknown, readAt: string): CanvasView | null {
  const o = obj(r);
  if (!o || o['exists'] !== true) return null;
  const view = decodeSpec(o['view']);
  if (!view) return null;
  return {
    id: str(o['id']) ?? '',
    shown: str(o['shown']) ?? null,
    actor: decodeActor(o['actor']),
    reason: str(o['reason']) ?? null,
    view,
    readAt,
    settings: list(o['settings']).map(decodeSetting).filter((s): s is CanvasSetting => s !== null),
    process: list(o['process']).map(decodeProcess).filter((p): p is CanvasProcess => p !== null),
  };
}
