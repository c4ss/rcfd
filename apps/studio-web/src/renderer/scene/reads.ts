// F-1597 (ADR 1682 D6, D7): what was read at a place, as the window says it, and where the view goes for it. A value belongs
// to the time it was read at and always says it. Pure: tests/unit/readings-f1597.spec.ts.
import { fmtGlance } from '../../shared/glance.js';
import type { Reading, ReadingSample, SceneView } from '../../shared/windows.js';
import { add, dot, length, normalize, rotate, scale, sub, type Quat, type Vec3 } from '../field/camera.js';
import { momentWords, type SimTime } from './simtime.js';

/** Readings before the stressed one that still have marks. */
export const FADES = 5;
/** More places than this are dots, with labels at the least and the greatest value. */
export const MOST_LABELS = 8;

export interface ReadMark {
  readonly reading: Reading;
  /** 0 is stressed; each further one is fainter. */
  readonly step: number;
}

/** The readings with marks, of `all` (oldest first): the one looked at, else the newest, and the newest others. */
export function marked(all: readonly Reading[], looked: number | null): ReadMark[] {
  const newest = [...all].reverse();
  const first = newest.find((r) => r.n === looked) ?? newest[0];
  return first ? [first, ...newest.filter((r) => r !== first).slice(0, FADES)].map((reading, step) => ({ reading, step })) : [];
}

const isMean = (r: Reading): boolean => r.what === 'plane' || r.what === 'patch';
/** What stands at a place: its value, or the mean over its section or patch. */
export const valueOf = (r: Reading, s: ReadingSample): number | null => (isMean(r) ? s.mean : s.value) ?? null;

/** The places with a label, by their index. */
export function labelled(r: Reading): number[] {
  const at = r.samples.flatMap((s, i) => (s.point ? [i] : []));
  if (at.length <= MOST_LABELS) return at;
  const v = (i: number) => valueOf(r, r.samples[i]!)!;
  const some = at.filter((i) => valueOf(r, r.samples[i]!) !== null);
  if (some.length === 0) return at.slice(0, 1);
  const best = (over: (a: number, b: number) => boolean) => some.reduce((a, b) => (over(v(b), v(a)) ? b : a));
  return [...new Set([best((a, b) => a < b), best((a, b) => a > b)])].sort((a, b) => a - b);
}

/** Why a place has no value, or that it is no longer in the mesh; null when there is nothing to say. */
export function placeNote(r: Reading, s: ReadingSample): string | null {
  if (s.there === false) return 'outside the mesh now';
  if (valueOf(r, s) !== null) return null;
  return r.what === 'plane' && s.parts === 0 ? 'no mesh in this plane' : r.what === 'points' || r.what === 'line' ? 'outside the mesh' : 'no value';
}

/** When it was read; `shown` is the snapshot of its run that the window shows. */
export function whenWords(r: Reading, sim: Pick<SimTime, 'kind' | 'unit'>, shown: number | undefined): string {
  const at = momentWords(sim, r);
  if (shown !== undefined && shown !== r.snapshot) return `read at ${at}`;
  return sim.kind === 'time' ? `at ${at}` : at;
}

export const reasonOf = (r: Reading): string => r.reason ?? 'no reason given';

/** What was read, for the list. */
export function whatWords(r: Reading): string {
  const n = r.samples.length;
  switch (r.what) {
    case 'plane':
      return `mean over ${n} sections`;
    case 'patch':
      return `mean over patch ${r.patch ?? ''}`;
    case 'line':
      return `${n} places on a line`;
    case 'probe':
      return `probe ${r.probe ?? ''}`;
    default:
      return n === 1 ? 'one place' : `${n} places`;
  }
}

/** The value, or the least and the greatest. */
export function valueWords(r: Reading): string {
  const v = r.samples.flatMap((s) => valueOf(r, s) ?? []);
  if (v.length === 0) return 'no value';
  const [lo, hi] = [fmtGlance(Math.min(...v)), fmtGlance(Math.max(...v))];
  return `${lo === hi ? lo : `${lo} to ${hi}`} ${r.unit}`.trim();
}

/** The lines drawn over the picture: the outlines of the sections, or the line. */
export function shapeOf(r: Reading): { readonly closed: boolean; readonly lines: readonly (readonly Vec3[])[] } {
  if (r.what === 'line' && r.line) return { closed: false, lines: [[r.line.from, r.line.to]] };
  return { closed: true, lines: (r.outlines ?? []).flat() };
}

// ---- where the view goes

/** The part of the view, each way from its middle, in which a reading is seen well enough. */
export const MIDDLE = 0.6;
/** A section is not looked at closer to its edge than this. */
const EDGE = Math.sin(Math.PI / 6);

/** A camera, as ViewCamera has it. */
export interface Eye {
  readonly eye: Vec3;
  readonly pivot: Vec3;
  readonly rot: Quat;
  readonly fov: number;
  readonly aspect: number;
}

/** The places that are to be seen, and the direction square to a section. */
export function aimOf(r: Reading): { readonly places: readonly Vec3[]; readonly normal: Vec3 | null } {
  const at = r.samples.flatMap((s) => (s.point ? [s.point] : []));
  if (r.what !== 'plane') return { places: at, normal: null };
  return { places: [...at, ...(r.outlines ?? []).flat(2)], normal: r.line ? normalize(sub(r.line.to, r.line.from)) : null };
}

const back = (c: Eye): Vec3 => rotate(c.rot, [0, 0, 1]);
const across = (c: Eye, normal: Vec3 | null): boolean => normal === null || Math.abs(dot(back(c), normal)) >= EDGE - 1e-9;

/** All places are in the middle of the view, and a section is not seen from its edge. */
export function wellSeen(c: Eye, places: readonly Vec3[], normal: Vec3 | null): boolean {
  const [x, y, z, w] = c.rot;
  const t = Math.tan((c.fov * Math.PI) / 360);
  return (
    across(c, normal) &&
    places.every((p) => {
      const d = rotate([-x, -y, -z, w], sub(p, c.eye));
      return d[2] < 0 && Math.abs(d[0]) <= -d[2] * t * c.aspect * MIDDLE && Math.abs(d[1]) <= -d[2] * t * MIDDLE;
    })
  );
}

/**
 * The view with the places in its middle: from where they are looked at now and as far away, further when they need the
 * room; turned by the least there is when a section would be seen too near to its edge.
 */
export function viewTo(c: Eye, places: readonly Vec3[], normal: Vec3 | null): SceneView {
  const over = (pick: (...v: number[]) => number) => ([0, 1, 2] as const).map((k) => pick(...places.map((p) => p[k])));
  const [lo, hi] = [over(Math.min), over(Math.max)];
  const target: Vec3 = [(lo[0]! + hi[0]!) / 2, (lo[1]! + hi[1]!) / 2, (lo[2]! + hi[2]!) / 2];
  let from = back(c);
  if (normal && !across(c, normal)) {
    const s = dot(from, normal);
    from = add(scale(normal, s < 0 ? -EDGE : EDGE), scale(normalize(sub(from, scale(normal, s))), Math.sqrt(1 - EDGE * EDGE)));
  }
  const r = Math.max(...places.map((p) => length(sub(p, target))));
  const t = Math.tan((c.fov * Math.PI) / 360) * Math.min(1, c.aspect) * MIDDLE;
  const far = Math.max(length(sub(c.eye, c.pivot)), r > 0 ? r / t + r : 0);
  return { eye: add(target, scale(from, far)), target, up: rotate(c.rot, [0, 1, 0]), fov: c.fov };
}

// ---- when it goes there

/** The least time between two moves (ms). */
export const LEAST_MS = 1500;
/** A reading older than this when the window first sees any is not gone to (ms). */
const YOUNG_MS = 30_000;

/** Which reading the view of one window goes to, and when it stays where the person has it. */
export class Following {
  /** The older reading that the person looks at. */
  looked: number | null = null;
  /** The newest one that has been gone to, or was old when the window came. */
  private seen: number | null = null;
  private went = -Infinity;

  /** What to do for the readings `all` (oldest first): go to one, look again in `wait` ms, or nothing. */
  next(all: readonly Reading[], s: { readonly on: boolean; readonly held: boolean; readonly now: number }): { readonly go: Reading } | { readonly wait: number } | null {
    const newest = all.at(-1);
    if (!newest) return null;
    this.seen ??= Math.max(0, ...all.filter((r) => !(Date.parse(r.at) >= s.now - YOUNG_MS)).map((r) => r.n));
    if (this.paused(all, s) || !s.on || newest.n <= this.seen) return null;
    const wait = this.went + LEAST_MS - s.now;
    if (wait > 0) return { wait };
    this.seen = newest.n;
    return { go: newest };
  }

  /** The view has moved. */
  moved(now: number): void {
    this.went = now;
  }

  /** The person holds the camera or looks at an older reading. */
  paused(all: readonly Reading[], s: { readonly on: boolean; readonly held: boolean }): boolean {
    return s.on && all.length > 0 && (s.held || this.looked !== null);
  }

  /** The person looks at reading `n`; at the newest one they are back. */
  look(n: number, all: readonly Reading[]): void {
    this.looked = n === all.at(-1)?.n ? null : n;
  }

  /** The person ends the pause: the view goes to the newest one again. */
  resume(): void {
    this.looked = null;
    this.seen = 0;
    this.went = -Infinity;
  }
}

/** The name of a probe made of a place of a reading. */
export const pinName = (r: Reading, i: number): string => (r.samples.length === 1 ? `reading-${r.n}` : `reading-${r.n}-${i + 1}`);

/** Whether a place of a reading can be made a probe: a stored value at a point of the mesh. */
export const canPin = (r: Reading, s: ReadingSample): boolean => (r.what === 'points' || r.what === 'line') && s.point !== undefined && valueOf(r, s) !== null && s.there !== false;
