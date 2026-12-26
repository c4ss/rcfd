// F-1422 (ADR 1543 D6): where the labels of the probes stand, so that none lies on another. Pure: tests/unit/probes-f1422.
export interface Box {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

const over = (a: Box, b: Box): boolean => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;

/**
 * The labels `wanted` (each at the place it would have alone) moved up or down, each as little as needed, so that no two
 * overlap; within a frame of `width` by `height` as long as there is room in it.
 */
export function spread(wanted: readonly Box[], width: number, height: number): Box[] {
  const placed: Box[] = [];
  const out: Box[] = new Array<Box>(wanted.length);
  const order = wanted.map((_, i) => i).sort((a, b) => wanted[a]!.y - wanted[b]!.y || a - b);
  for (const i of order) {
    const { w, h, ...at } = wanted[i]!;
    const x = Math.max(0, Math.min(at.x, width - w));
    const y = Math.max(0, Math.min(at.y, height - h));
    const free = (y: number) => !placed.some((p) => over({ x, y, w, h }, p));
    // its own place, or against the edge of one that is there
    const tries = [y, ...placed.flatMap((p) => [p.y + p.h, p.y - h])].filter(free);
    const inside = tries.filter((t) => t >= 0 && t + h <= height);
    const best = (inside.length > 0 ? inside : tries).reduce((a, b) => (Math.abs(b - y) < Math.abs(a - y) ? b : a));
    placed.push((out[i] = { x, y: best, w, h }));
  }
  return out;
}
