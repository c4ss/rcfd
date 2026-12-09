// The view a client asked this Studio to show with `show_view` (`rcfd-view` 1), as the page holds it, and the decoders
// that turn `read_view`'s JSON into it. The panels' types are generated from the engine's (generated/view.ts, from
// crates/rcfd-workspace/src/view/spec.rs); the engine validates the specification, the decoders only give it its type,
// dropping what does not fit. Shared by the main process (which decodes) and the page, so it uses neither Node nor DOM
// types.
import { AXIS_NAMES, type Axis, type Cut } from './data.js';
import type { PicturePanel, ViewPanel } from './generated/view.js';

/** A derived picture a field view starts with (a picture panel's), its defaults filled in. */
export type ViewPicture =
  | { readonly kind: 'iso'; readonly level: number }
  | { readonly kind: 'cut_surface'; readonly cut: Cut | null; readonly vectors: boolean }
  | { readonly kind: 'streamlines'; readonly axis: Axis | null; readonly n: number }
  | { readonly kind: 'slice'; readonly axis: Axis; readonly at: number };

/** A plot, monitor or field panel names a run, or a case whose newest run it follows. */
export type Follows = { readonly run: string; readonly case?: undefined } | { readonly case: string; readonly run?: undefined };

type Of<K extends ViewPanel['kind']> = Readonly<Extract<ViewPanel, { kind: K }>>;
type Following<P> = Omit<P, 'run' | 'case'> & Follows;

/** One panel of a view specification, as the engine validated it: the engine's panel, with a mesh panel's mesh or case
 * and a following panel's run or case as one of the two, and a picture panel's picture with its defaults. */
export type CanvasPanel =
  | Of<'case' | 'run' | 'table' | 'setting' | 'process' | 'mesh_picture'>
  | (Omit<Of<'mesh'>, 'mesh' | 'case'> & ({ readonly mesh: string; readonly case?: undefined } | { readonly case: string; readonly mesh?: undefined }))
  | Following<Of<'plot'>>
  | Following<Of<'monitor'>>
  | Following<Of<'field'>>
  | (Readonly<Pick<PicturePanel, 'title' | 'run' | 'field' | 'snapshot'>> & { readonly kind: 'picture'; readonly picture: ViewPicture });

/** A view specification `rcfd-view` version 1. */
interface CanvasSpec {
  readonly title?: string | undefined;
  readonly columns?: number | undefined;
  readonly panels: readonly CanvasPanel[];
}

/** One shown setting's value as `read_view` read it from its case file; `error` when it could not be read. */
type CanvasSetting = { readonly panel: number; readonly case: string; readonly setting: string } & (
  | { readonly value: unknown; readonly error?: undefined }
  | { readonly error: string; readonly value?: undefined }
);

/** Who made a step: the client and its process id when the journal names them. */
interface Actor {
  readonly client: string;
  readonly pid: number | null;
}

interface SettingChangeEntry {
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
interface CanvasProcess {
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
/** An optional key is absent, not undefined. */
const titled = (title: string | undefined): { title?: string } => (title === undefined ? {} : { title });
const snapshotted = (snapshot: number | undefined): { snapshot?: number } => (snapshot === undefined ? {} : { snapshot });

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

type Head = { title?: string };

/** The decoder of each panel kind: the panel, or null when `o` does not have the keys of its kind. */
const PANELS = new Map<unknown, (o: Obj, head: Head) => CanvasPanel | null>([
  ['case', (o, head) => ifDefined(str(o['case']), (kase) => ({ ...head, kind: 'case', case: kase }))],
  ['mesh', (o, head) => ifDefined(str(o['mesh']), (mesh) => ({ ...head, kind: 'mesh', mesh })) ?? ifDefined(str(o['case']), (kase) => ({ ...head, kind: 'mesh', case: kase }))],
  ['run', (o, head) => ifDefined(str(o['run']), (run) => ({ ...head, kind: 'run', run }))],
  ['plot', (o, head) => ifDefined(follows(o) ?? undefined, (f) => ({ ...head, kind: 'plot', ...f }))],
  [
    'monitor',
    (o, head) => {
      const f = follows(o);
      const monitor = str(o['monitor']);
      return f && monitor !== undefined ? { ...head, kind: 'monitor', monitor, ...f } : null;
    },
  ],
  [
    'field',
    (o, head) => {
      const f = follows(o);
      const field = str(o['field']);
      return f && field !== undefined ? { ...head, kind: 'field', field, ...snapshotted(num(o['snapshot'])), ...f } : null;
    },
  ],
  [
    'setting',
    (o, head) => {
      const kase = str(o['case']);
      const setting = str(o['setting']);
      return kase !== undefined && setting !== undefined ? { ...head, kind: 'setting', case: kase, setting } : null;
    },
  ],
  ['process', (o, head) => ifDefined(str(o['case']), (kase) => ({ ...head, kind: 'process', case: kase }))],
  [
    'picture',
    (o, head) => {
      const run = str(o['run']);
      const field = str(o['field']);
      const p = picture(o);
      return run !== undefined && field !== undefined && p ? { ...head, kind: 'picture', run, field, ...snapshotted(num(o['snapshot'])), picture: p } : null;
    },
  ],
  ['mesh_picture', (o, head) => ifDefined(str(o['mesh']), (mesh) => ({ ...head, kind: 'mesh_picture', mesh }))],
  ['table', (o, head) => ({ ...head, kind: 'table', runs: strings(o['runs']) })],
]);

const ifDefined = <T, R>(v: T | undefined, f: (v: T) => R): R | null => (v === undefined ? null : f(v));

/** One panel, or null when it does not have the keys of its kind. */
function decodePanel(v: unknown): CanvasPanel | null {
  const o = obj(v);
  return o ? (PANELS.get(o['kind'])?.(o, titled(str(o['title']))) ?? null) : null;
}

/** A view specification, or null when it has no list of panels. */
function decodeSpec(v: unknown): CanvasSpec | null {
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
  return RUN_STEPS.get(step)?.(o, base) ?? null;
}

type StepBase = Omit<ProcessStep, 'source' | 'step'>;

/** The decoder of each step of a run's process. */
const RUN_STEPS = new Map<string, (o: Obj, base: StepBase) => ProcessStep>([
  ['state', (o, base) => ({ ...base, source: 'run', step: 'state', from: str(o['from']) ?? null, to: str(o['to']) ?? '' })],
  ['warning', (o, base) => ({ ...base, source: 'run', step: 'warning', message: str(o['message']) ?? '' })],
  ['stop', (_o, base) => ({ ...base, source: 'run', step: 'stop' })],
  ['residuals', (o, base) => ({ ...base, source: 'run', step: 'residuals', samples: num(o['samples']) ?? 0, last: lastResiduals(obj(o['last']) ?? {}) })],
  ['results', (o, base) => ({ ...base, source: 'run', step: 'results', snapshots: num(o['snapshots']) ?? 0, fields: strings(o['fields']) })],
]);

function lastResiduals(o: Obj): Record<string, readonly [number, number | null]> {
  const last: Record<string, readonly [number, number | null]> = {};
  for (const [k, p] of Object.entries(o)) {
    const x = num(list(p)[0]);
    if (x !== undefined) last[k] = [x, num(list(p)[1]) ?? null];
  }
  return last;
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
