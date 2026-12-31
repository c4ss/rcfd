// F-1423 (ADR 1552): the one clock of the named windows, the place selected in them and the controls the person holds, as
// the engine's `list_windows` gives them (`stage`), and what the person does to them by hand. The engine owns all of it
// (.rcfd/stage.json). Shared by the renderer, the main process and the tests: no Node or DOM types.
import { RUN_ID } from './run.js';

/** A stored moment of a run. */
export interface Moment {
  readonly snapshot: number;
  readonly step: number;
  readonly time: number;
}

/** Where the clock stands; `run` and the rest are absent while no window shows a run. */
export interface StageClock extends Partial<Moment> {
  readonly mode: 'live' | 'held' | 'playing';
  readonly run?: string;
  readonly snapshots?: number;
  /** What tells the snapshots apart: the time, or the step of a steady run. */
  readonly x?: 'time' | 'step';
  /** While it plays: the ms until the next snapshot is due. */
  readonly next_ms?: number;
  /** Snapshots a second. */
  readonly rate?: number;
  readonly loop?: boolean;
  /** What was asked for when it is no stored moment, and the two it lies between. */
  readonly asked?: { readonly time?: number; readonly step?: number };
  readonly between?: readonly [Moment, Moment];
}

/** The place selected in a window. */
export interface StagePlace {
  readonly window: string;
  readonly run: string;
  readonly point: readonly [number, number, number];
  readonly cell?: number;
  readonly field?: string | null;
  readonly extreme?: 'max' | 'min';
  readonly object?: string;
  readonly probe?: string;
  readonly value?: number | null;
  readonly unit?: string;
  readonly snapshot?: number;
  readonly snapshots?: number;
  readonly step?: number;
  readonly time?: number;
  readonly state?: string | null;
  readonly error?: string;
}

type Hold = { readonly since: string };

/** F-1423 (ADR 1556 D3): a request that gave controls back, until the person has answered it; `says` is the engine's sentence. */
export interface Taken {
  readonly id: number;
  readonly controls: readonly Control[];
  readonly window: string;
  readonly request: string;
  readonly says: string;
  /** When, in ms. */
  readonly at?: number;
}

export interface StageState {
  readonly clock: StageClock;
  readonly held: { readonly clock?: Hold; readonly selection?: Hold; readonly camera?: Readonly<Record<string, Hold & { readonly back?: boolean }>>; readonly window?: Readonly<Record<string, Hold>> };
  readonly selection?: StagePlace;
  readonly taken?: readonly Taken[];
  /** F-1597 (ADR 1682 D7): the person has switched it off that the windows go to what is read; no entry means on. */
  readonly follow?: false;
}

/** The stage as the project session last read it: state number `n`; the windows show it once `shown` has come to it. */
export interface Stage extends StageState {
  readonly n: number;
  readonly shown: number;
}

export type Control = 'camera' | 'clock' | 'selection' | 'window';

/** Whether the person holds anything that "Follow Claude" in window `name` gives back. */
export const holds = (s: StageState | undefined, name: string): boolean => !!s && !!(s.held.clock || s.held.selection || s.held.camera?.[name] || s.held.window?.[name]);

/** What a window's page asks for: the person's hand on a control, or that it is ready to show state `n`. */
export type StageCommand =
  | { readonly what: 'ready'; readonly n: number }
  | { readonly what: 'seek'; readonly run: string; readonly snapshot: number }
  | { readonly what: 'play'; readonly run: string; readonly rate: number; readonly loop: boolean }
  | { readonly what: 'live'; readonly run: string }
  /** The place under the pointer, on that object of the scene. */
  | { readonly what: 'select'; readonly object: string; readonly at: readonly [number, number, number] }
  | { readonly what: 'take'; readonly control: 'camera' | 'window' }
  | { readonly what: 'give'; readonly control: 'camera' | 'all' }
  /** F-1597: the windows go to what is read, or not. */
  | { readonly what: 'follow'; readonly on: boolean }
  /** F-1597: a place that was read becomes a probe; `run` is null where it is the scene's. */
  | { readonly what: 'probe'; readonly probe: string; readonly at: readonly [number, number, number]; readonly field: string; readonly run: string | null }
  /** The answer to an entry of `taken`: read, or its controls are the person's again. */
  | { readonly what: 'seen' | 'back'; readonly id: number };

const whole = (v: unknown): v is number => typeof v === 'number' && Number.isSafeInteger(v) && v >= 0;
const isPoint = (v: unknown): boolean => Array.isArray(v) && v.length === 3 && v.every((x) => typeof x === 'number' && Number.isFinite(x));
const isRun = (v: unknown): v is string => typeof v === 'string' && RUN_ID.test(v);

const SHAPES: Readonly<Record<StageCommand['what'], Readonly<Record<string, (v: unknown) => boolean>>>> = {
  ready: { n: whole },
  seek: { run: isRun, snapshot: whole },
  play: { run: isRun, rate: (v) => typeof v === 'number' && v > 0 && v <= 1000, loop: (v) => typeof v === 'boolean' },
  live: { run: isRun },
  select: { object: (v) => typeof v === 'string' && /^[A-Za-z0-9_-]{1,32}$/.test(v), at: isPoint },
  take: { control: (v) => v === 'camera' || v === 'window' },
  give: { control: (v) => v === 'camera' || v === 'all' },
  follow: { on: (v) => typeof v === 'boolean' },
  probe: { probe: (v) => typeof v === 'string' && /^[a-z][a-z0-9-]{0,31}$/.test(v), at: isPoint, field: (v) => typeof v === 'string' && /^[A-Za-z_][\w.:-]{0,63}$/.test(v), run: (v) => v === null || isRun(v) },
  seen: { id: whole },
  back: { id: whole },
};

/** A command from a page, or null when it is none. */
export function stageCommand(raw: unknown): StageCommand | null {
  if (typeof raw !== 'object' || raw === null) return null;
  const o = raw as Record<string, unknown>;
  const shape = typeof o['what'] === 'string' && Object.hasOwn(SHAPES, o['what']) ? SHAPES[o['what'] as StageCommand['what']] : null;
  if (!shape || Object.keys(o).sort().join() !== ['what', ...Object.keys(shape)].sort().join()) return null;
  return Object.entries(shape).every(([k, ok]) => ok(o[k])) ? (o as unknown as StageCommand) : null;
}

/** The engine's command for what the person did in window `name` of the project `folder`. */
export function stageArgv(folder: string, name: string, c: Exclude<StageCommand, { what: 'ready' }>): string[] {
  const play = (...more: string[]) => ['window-play', folder, '--by-hand', ...more];
  switch (c.what) {
    case 'seek':
      return ['window-seek', folder, '--by-hand', '--run', c.run, '--to', JSON.stringify({ snapshot: c.snapshot })];
    case 'select':
      return ['window-seek', folder, '--by-hand', '--window', name, '--to', JSON.stringify({ object: c.object, at: c.at })];
    case 'play':
      return play('--run', c.run, '--speed', String(c.rate), '--loop', c.loop ? 'on' : 'off');
    case 'live':
      return play('--run', c.run, '--do', 'live');
    case 'follow':
      return ['window-follow', folder, c.on ? '--on' : '--off'];
    case 'probe':
      return ['window-probe', folder, name, c.probe, '--set', JSON.stringify({ at: c.at, field: c.field, ...(c.run === null ? {} : { run: c.run }) }), '--reason', 'pinned by the person in the window'];
    case 'seen':
    case 'back':
      return ['window-answer', folder, String(c.id), `--${c.what}`];
    default:
      return ['window-control', folder, c.control, '--window', name, `--${c.what}`];
  }
}
