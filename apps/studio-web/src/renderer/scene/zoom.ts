// F-1532 (ADR 1637 D8): the part of the axis that the plots of a chart show, which is the person's from their first zoom until
// they reset it. `null` is the whole of it, which grows with the run. Pure: tests/unit/progress-f1532.spec.ts.
import { linearAxis, type Axis } from '../plots/range.js';

export type Range = readonly [number, number];

/** The smallest part that can be shown, of the whole. */
const SMALLEST = 1e-4;

/** The range `[lo, hi]` within `whole`, or `null` when it is all of it. */
function within(lo: number, hi: number, whole: Range): Range | null {
  const all = whole[1] - whole[0];
  const span = Math.max(hi - lo, all * SMALLEST);
  if (!(span < all)) return null;
  const from = Math.min(Math.max(lo, whole[0]), whole[1] - span);
  return [from, Math.min(from + span, whole[1])];
}

/** Closer by `factor` (below 1) or further (above 1), with the place `at` staying where it is. */
export function zoomAbout(now: Range | null, whole: Range, at: number, factor: number): Range | null {
  const [lo, hi] = now ?? whole;
  const p = Math.min(Math.max(at, lo), hi);
  return within(p - (p - lo) * factor, p + (hi - p) * factor, whole);
}

/** Moved by `part` of what is shown; the whole stays the whole. */
export function move(now: Range | null, whole: Range, part: number): Range | null {
  if (!now) return null;
  const d = (now[1] - now[0]) * part;
  return within(now[0] + d, now[1] + d, whole);
}

/** What was drawn over, from `a` to `b` in either direction; as before for a click. */
export function select(now: Range | null, whole: Range, a: number, b: number): Range | null {
  const [lo, hi] = [Math.min(a, b), Math.max(a, b)];
  return hi - lo < (whole[1] - whole[0]) * SMALLEST ? now : within(lo, hi, whole);
}

/** The key `key` on a plot; `undefined` for one that is none. */
export function onKey(key: string, now: Range | null, whole: Range): Range | null | undefined {
  const [lo, hi] = now ?? whole;
  const middle = (lo + hi) / 2;
  switch (key) {
    case '+':
    case '=':
      return zoomAbout(now, whole, middle, 0.5);
    case '-':
      return zoomAbout(now, whole, middle, 2);
    case 'ArrowLeft':
      return move(now, whole, -0.25);
    case 'ArrowRight':
      return move(now, whole, 0.25);
    case '0':
      return null;
    default:
      return undefined;
  }
}

/** The axis of exactly this range, with ticks at round places in it. */
export function axisOf([lo, hi]: Range, target = 5): Axis {
  const a = linearAxis(lo, hi, target);
  const inside = a.ticks.flatMap((t, i) => (t >= lo && t <= hi ? [i] : []));
  return { ...a, lo, hi, ticks: inside.map((i) => a.ticks[i]!), labels: inside.map((i) => a.labels[i]!) };
}
