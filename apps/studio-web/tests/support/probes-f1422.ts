// F-1422 (ADR 1543): what the unit test and the e2e test of the probes share.

/**
 * Whether every digit of `text` (as a view shows a number) is that of `v` rounded there: `text` is within half a unit of its
 * last digit of `v`. Written from what the digits mean, without the Studio's formatter.
 */
export function digitsHold(text: string, v: number): boolean {
  const m = /^-?(\d+)(?:\.(\d+))?(?:e(-?\d+))?$/.exec(text.trim());
  if (!m) return false;
  const last = 10 ** (Number(m[3] ?? 0) - (m[2]?.length ?? 0));
  return Math.abs(Number(text) - v) <= 0.5 * last * (1 + 1e-9) && Math.sign(Number(text)) * Math.sign(v) >= 0;
}

export interface Rect {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

/** The pairs of `boxes` that lie on one another. */
export function overlaps(boxes: readonly Rect[]): [number, number][] {
  const out: [number, number][] = [];
  boxes.forEach((a, i) =>
    boxes.slice(0, i).forEach((b, j) => {
      const [w, h] = [Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x), Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y)];
      if (w > 1e-6 && h > 1e-6) out.push([j, i]);
    }),
  );
  return out;
}
