// The arrays the field viewport draws, made from's surface and field. Pure: typed arrays in, typed arrays
// out, no three.js and no DOM, so the unit tests import it and the mesh-grid worker runs it.
//
// The surface is `data.surface`'s: the boundary faces of the stored mesh cut into triangles (a fan per face), the points
// they use, and the owner cell of each triangle. A cell field colours each triangle with its owner cell's value, as
// rcfd-render's per-face colouring and rcfd-studio's viewport do: what is drawn is exactly the stored cell value.
import type { SurfaceData } from '../../shared/data.js';

/** A surface's arrays, of any buffer (the worker receives copies). */
export interface SurfaceArrays {
  readonly points: Float32Array;
  readonly triangles: Uint32Array;
  readonly cells: Uint32Array;
}

/** The triangles without an index: 9 floats (three corners) per triangle, as the GPU draws them. */
export function cornerPositions(s: Pick<SurfaceArrays, 'points' | 'triangles'>): Float32Array<ArrayBuffer> {
  const t = s.triangles;
  const p = s.points;
  const out = new Float32Array(3 * t.length);
  let c = 0;
  for (const v of t) {
    const i = 3 * v;
    out[c++] = p[i] ?? 0;
    out[c++] = p[i + 1] ?? 0;
    out[c++] = p[i + 2] ?? 0;
  }
  return out;
}

/**
 * The raw scalar at each corner (3 per triangle): the owner cell's value, unchanged (the shader maps it to a colour). The
 * values are written into `into` when it has the right length (scrubbing reuses the buffer).
 */
export function cornerScalars(cells: Uint32Array, values: Float32Array, into?: Float32Array<ArrayBuffer>): Float32Array<ArrayBuffer> {
  const out = into && into.length === 3 * cells.length ? into : new Float32Array(3 * cells.length);
  let c = 0;
  for (const cell of cells) {
    const v = values[cell] ?? 0;
    out[c++] = v;
    out[c++] = v;
    out[c++] = v;
  }
  return out;
}

/** Min and max of the shown values (the cells that own a surface triangle), as rcfd-studio's snapshot range. */
export function shownRange(cells: Uint32Array, values: Float32Array): { lo: number; hi: number } | null {
  let lo = Number.POSITIVE_INFINITY;
  let hi = Number.NEGATIVE_INFINITY;
  for (const cell of cells) {
    const v = values[cell] ?? 0;
    if (v < lo) lo = v;
    if (v > hi) hi = v;
  }
  return lo <= hi ? { lo, hi } : null;
}

/**
 * `cornerScalars` of surface values (one per triangle, `values[t]` the owner cell's value, as
 * src/shared/surface-values.ts gathers them): the same arrays, from the same values in the same order.
 */
export function cornerScalarsOf(values: Float32Array, into?: Float32Array<ArrayBuffer>): Float32Array<ArrayBuffer> {
  const out = into && into.length === 3 * values.length ? into : new Float32Array(3 * values.length);
  let c = 0;
  for (const v of values) {
    out[c++] = v;
    out[c++] = v;
    out[c++] = v;
  }
  return out;
}

/** `shownRange` of surface values (one per triangle): the same comparisons over the same values in the same order. */
export function rangeOf(values: Float32Array): { lo: number; hi: number } | null {
  let lo = Number.POSITIVE_INFINITY;
  let hi = Number.NEGATIVE_INFINITY;
  for (const v of values) {
    if (v < lo) lo = v;
    if (v > hi) hi = v;
  }
  return lo <= hi ? { lo, hi } : null;
}

/** A surface's bounding box. */
export function bounds(points: Float32Array): { min: Vec3; max: Vec3 } {
  const lo = [Infinity, Infinity, Infinity];
  const hi = [-Infinity, -Infinity, -Infinity];
  let k = 0;
  for (const v of points.subarray(0, points.length - (points.length % 3))) {
    if (v < (lo[k] ?? 0)) lo[k] = v;
    if (v > (hi[k] ?? 0)) hi[k] = v;
    k = k === 2 ? 0 : k + 1;
  }
  const [x0 = 0, y0 = 0, z0 = 0] = lo;
  const [x1 = 0, y1 = 0, z1 = 0] = hi;
  if (!(x0 <= x1)) return { min: [0, 0, 0], max: [0, 0, 0] };
  return { min: [x0, y0, z0], max: [x1, y1, z1] };
}

type Vec3 = [number, number, number];

/**
 * The drawn surface's frame: its bounding box, the box's centre and the farthest drawn corner from it (as three's
 * computeBoundingSphere), from the points and the corner positions (cornerPositions).
 */
export function surfaceFrame(points: Float32Array, positions: Float32Array): { min: Vec3; max: Vec3; centre: Vec3; radius: number } {
  const { min, max } = bounds(points);
  const centre: Vec3 = [(min[0] + max[0]) / 2, (min[1] + max[1]) / 2, (min[2] + max[2]) / 2];
  let r2 = 0;
  for (let i = 0; i + 2 < positions.length; i += 3) {
    const dx = (positions[i] ?? 0) - centre[0];
    const dy = (positions[i + 1] ?? 0) - centre[1];
    const dz = (positions[i + 2] ?? 0) - centre[2];
    const d = dx * dx + dy * dy + dz * dz;
    if (d > r2) r2 = d;
  }
  return { min, max, centre, radius: Math.sqrt(r2) };
}

function unitNormal(p: Float32Array, a: number, b: number, c: number): [number, number, number] {
  const at = (i: number) => p[i] ?? 0;
  const ax = at(3 * a), ay = at(3 * a + 1), az = at(3 * a + 2);
  const ux = at(3 * b) - ax, uy = at(3 * b + 1) - ay, uz = at(3 * b + 2) - az;
  const vx = at(3 * c) - ax, vy = at(3 * c + 1) - ay, vz = at(3 * c + 2) - az;
  const nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx;
  const l = Math.hypot(nx, ny, nz) || 1;
  return [nx / l, ny / l, nz / l];
}

/**
 * The mesh grid: the edges of the stored mesh's boundary faces, as line segments (6 floats each). A triangle edge is a
 * face edge unless it is the diagonal of a face's fan: shared by exactly two triangles of the same owner cell that lie in
 * one plane. Edges of the boundary (one triangle) and edges where faces of different cells, or two faces of one cell at
 * an angle, meet are drawn.
 */
export function gridEdges(s: SurfaceArrays): Float32Array<ArrayBuffer> {
  const { points: p, triangles: tri, cells } = s;
  const nT = cells.length;
  const nP = p.length / 3;
  // edge key (lo * nP + hi) -> the first triangle that has it, or -1 once it is decided
  const first = new Map<number, number>();
  const keep: number[] = [];
  const normals = new Float32Array(3 * nT);
  const corner = (t: number, e: number) => tri[3 * t + (e % 3)] ?? 0;
  const nrm = (i: number) => normals[i] ?? 0;
  for (let t = 0; t < nT; t++) {
    const n = unitNormal(p, corner(t, 0), corner(t, 1), corner(t, 2));
    normals.set(n, 3 * t);
  }
  const interior = (t: number, u: number) =>
    cells[t] === cells[u] && nrm(3 * t) * nrm(3 * u) + nrm(3 * t + 1) * nrm(3 * u + 1) + nrm(3 * t + 2) * nrm(3 * u + 2) > 1 - 1e-6;
  for (let t = 0; t < nT; t++) {
    for (let e = 0; e < 3; e++) {
      const a = corner(t, e);
      const b = corner(t, e + 1);
      const key = a < b ? a * nP + b : b * nP + a;
      const seen = first.get(key);
      if (seen === undefined) first.set(key, t);
      else if (seen >= 0) {
        if (!interior(t, seen)) keep.push(key);
        first.set(key, -1);
      } else keep.push(key); // a third triangle on one edge (a non-manifold surface): draw it
    }
  }
  for (const [key, t] of first) if (t >= 0) keep.push(key);
  const out = new Float32Array(6 * keep.length);
  keep.forEach((key, i) => {
    const a = Math.floor(key / nP);
    const b = key - a * nP;
    out.set(p.subarray(3 * a, 3 * a + 3), 6 * i);
    out.set(p.subarray(3 * b, 3 * b + 3), 6 * i + 3);
  });
  return out;
}

/**
 * The P8 surface (measurement only, `#/dev/field?bench=p8`): a 1000 x 500 grid of quads in two triangles each,
 * 1e6 triangles, on a height field; each triangle's value is its height. Synthetic: never shown as a result.
 */
export function benchSoup(nx = 1000, ny = 500): { surface: SurfaceData; values: Float32Array<ArrayBuffer> } {
  const z = (x: number, y: number) => 0.25 * Math.sin(3 * Math.PI * x) * Math.cos(3 * Math.PI * y);
  const points = new Float32Array(3 * (nx + 1) * (ny + 1));
  for (let j = 0; j <= ny; j++) {
    for (let i = 0; i <= nx; i++) {
      const k = 3 * (j * (nx + 1) + i);
      points[k] = i / nx;
      points[k + 1] = j / ny;
      points[k + 2] = z(i / nx, j / ny);
    }
  }
  const triangles = new Uint32Array(6 * nx * ny);
  const cells = new Uint32Array(2 * nx * ny);
  const values = new Float32Array(2 * nx * ny);
  let t = 0;
  for (let j = 0; j < ny; j++) {
    for (let i = 0; i < nx; i++) {
      const a = j * (nx + 1) + i;
      const b = a + 1;
      const c = a + nx + 2;
      const d = a + nx + 1;
      triangles.set([a, b, c, a, c, d], 3 * t);
      for (let half = 0; half < 2; half++) {
        cells[t] = t;
        values[t] = z((i + 0.5) / nx, (j + 0.5) / ny);
        t++;
      }
    }
  }
  return { surface: { points, triangles, cells }, values };
}
