// F-1421 (ADR 1533 D8): one object of a scene as triangles or line segments with one value per corner. The engine checked
// the object and says what to read (`draw` of its window file); the values and the shapes are the engine's (G2), read by
// the doors the field view uses. Nothing is computed here but the choice of a patch's triangles.
import type { DeriveArgs, PatchSurfaceData, StoreInfo, StoreRef } from '../../shared/data.js';
import type { DrawnObject } from '../../shared/windows.js';
import { loadDerived, loadPatchSurface, loadPatchSurfaceAt, loadSurfaceField, openStore } from '../data/door.js';
import { isoOf, readGlb, type Glb, type GlbPrimitive } from '../field/glb.js';
import { cornerPositions, cornerScalarsOf } from '../field/surface.js';
import { scenePath, storePath } from '../workspace/model.js';

export interface Part {
  readonly kind: 'triangles' | 'lines';
  /** 3 corners a triangle, or 2 a segment. */
  readonly positions: Float32Array<ArrayBuffer>;
  /** One per corner; null for a plain body. */
  readonly scalars: Float32Array<ArrayBuffer> | null;
  /** Triangles, or whole lines. */
  readonly count: number;
  /** The snapshot drawn, for the legend's provenance. */
  readonly at: { readonly of: number; readonly step: number | null; readonly time: number | null };
  /** F-1596 (ADR 1681 D4): the sides of its cells as segments, when they are asked for. */
  readonly edges: Float32Array<ArrayBuffer> | null;
}

/** The field of a surface whose patches have a colour each (crates/rcfd-workspace/src/windows/mesh.rs, PATCH). */
export const PATCH = 'patch';

/** The colour range of an object: the engine's, or a place in the table for each of its patches. */
export const rangeOf = (o: DrawnObject): readonly [number, number] | null => o.range ?? (o.patches ? [0, Math.max(1, o.patches.length - 1)] : null);

/** What decides the object's shape and values: a change of anything else (range, opacity) reads nothing again. */
export const partKey = (o: DrawnObject): string => JSON.stringify([o.mesh ? { mesh: o.mesh } : o.run, o.snapshot, o.show, o.show === 'surface' ? [o.patch ?? null, o.field, o.derive ?? null] : o.derive, o.edges ?? null]);

/** The engine's `derive_picture` arguments as the data port takes them. */
export function deriveArgs(d: Readonly<Record<string, unknown>>): DeriveArgs {
  const seeds = d['seeds'] as { readonly rake?: DeriveArgs['rake'] } | undefined;
  return {
    kind: d['kind'] as DeriveArgs['kind'],
    ...(typeof d['field'] === 'string' ? { field: d['field'] } : {}),
    ...(typeof d['level'] === 'number' ? { level: d['level'] } : {}),
    ...(typeof d['colour_by'] === 'string' ? { colourBy: d['colour_by'] } : {}),
    ...(typeof d['axis'] === 'string' ? { axis: 'xyz'.indexOf(d['axis']) as 0 | 1 | 2 } : {}),
    ...(typeof d['at'] === 'number' ? { at: d['at'] } : {}),
    ...(seeds?.rake ? { rake: seeds.rake } : {}),
    ...(d['whole'] === true ? { whole: true } : {}),
    ...(d['edges'] === true ? { edges: true } : {}),
    ...(typeof d['patch'] === 'string' ? { patch: d['patch'] } : {}),
  };
}

/** Streamlines as line segments with the speed at both ends of each. */
export function speedLines(g: Glb): { readonly positions: Float32Array<ArrayBuffer>; readonly scalars: Float32Array<ArrayBuffer>; readonly lines: number } {
  const strips = g.primitives.filter((p) => p.mode === 3);
  const n = strips.reduce((s, p) => s + Math.max(0, p.attributes['POSITION']!.length / 3 - 1), 0);
  const positions = new Float32Array(6 * n);
  const scalars = new Float32Array(2 * n);
  let k = 0;
  for (const s of strips) {
    const p = s.attributes['POSITION']!;
    const v = s.attributes['_VALUE'];
    if (!v) throw new Error('the engine gave no speed on the streamlines');
    for (let i = 0; i + 1 < p.length / 3; i++, k++) {
      positions.set(p.subarray(3 * i, 3 * i + 6), 6 * k);
      scalars[2 * k] = v[i]!;
      scalars[2 * k + 1] = v[i + 1]!;
    }
  }
  return { positions, scalars, lines: strips.length };
}

/** The triangles of one patch (null: all of them), and their values. */
export function patchOf(s: PatchSurfaceData, patch: number | null, values: Float32Array | null): Pick<Part, 'positions' | 'scalars' | 'count'> {
  const keep = patch === null ? null : Uint32Array.from(s.patch.keys()).filter((t) => s.patch[t] === patch);
  const triangles = keep ? new Uint32Array(3 * keep.length) : s.triangles;
  keep?.forEach((t, i) => triangles.set(s.triangles.subarray(3 * t, 3 * t + 3), 3 * i));
  const own = values && keep ? Float32Array.from(keep, (t) => values[t]!) : values;
  return { positions: cornerPositions({ points: s.points, triangles }), scalars: own ? cornerScalarsOf(own) : null, count: triangles.length / 3 };
}

/** The segments of the engine's sides of cells (`edges: true`), those of one region when `region` is given. */
export function edgesOf(g: Glb, region: number | null = null): Float32Array<ArrayBuffer> {
  const all = g.primitives.filter((p) => p.mode === 1 && p.extras['edges'] === true && (region === null || p.extras['region'] === region)).map(corners);
  const out = new Float32Array(all.reduce((n, a) => n + a.length, 0));
  let k = 0;
  for (const a of all) {
    out.set(a, k);
    k += a.length;
  }
  return out;
}

/** The points of a primitive, one for each corner. */
function corners(p: GlbPrimitive): Float32Array<ArrayBuffer> {
  const pos = p.attributes['POSITION'];
  if (!(pos instanceof Float32Array)) throw new Error('the engine gave a shape without points');
  if (!p.indices) return pos as Float32Array<ArrayBuffer>;
  const out = new Float32Array(3 * p.indices.length);
  p.indices.forEach((v, i) => out.set(pos.subarray(3 * v, 3 * v + 3), 3 * i));
  return out;
}

/** F-1596: a surface that a mesh maker handed over: its regions, or the one at `region`; each corner has its region's number. */
export function regionsOf(g: Glb, region: number | null, coloured: boolean): Pick<Part, 'positions' | 'scalars' | 'count'> {
  const all = g.primitives.filter((p) => p.mode === 4 && (region === null || p.extras['region'] === region)).map((p) => ({ at: corners(p), region: Number(p.extras['region']) }));
  const n = all.reduce((n, a) => n + a.at.length, 0);
  const positions = new Float32Array(n);
  const scalars = new Float32Array(n / 3);
  let k = 0;
  for (const a of all) {
    positions.set(a.at, k);
    scalars.fill(a.region, k / 3, (k + a.at.length) / 3);
    k += a.at.length;
  }
  return { positions, scalars: coloured ? scalars : null, count: n / 9 };
}

type Answer<T> = { readonly ok: true; readonly result: T } | { readonly ok: false; readonly error: { readonly message: string } };
async function must<T>(answer: Promise<Answer<T>>): Promise<T> {
  const r = await answer;
  if (!r.ok) throw new Error(r.error.message);
  return r.result;
}

/**
 * The surfaces read so far, by store: a change of field reads the values only. A failed read is not kept. Of a run whose
 * mesh moves (F-1581) it is the surface of one snapshot, `at`, and another snapshot takes its place.
 */
const surfaces = new Map<string, { readonly at: number | null; readonly surface: Promise<PatchSurfaceData> }>();
function surfaceOf(store: StoreRef, at: number | null): Promise<PatchSurfaceData> {
  const had = surfaces.get(store.path);
  if (had && had.at === at) return had.surface;
  const surface = must(at === null ? loadPatchSurface(store) : loadPatchSurfaceAt(store, at));
  const own = { at, surface };
  surfaces.set(store.path, own);
  surface.catch(() => {
    if (surfaces.get(store.path) === own) surfaces.delete(store.path);
  });
  return surface;
}

export async function loadPart(folder: string, o: DrawnObject): Promise<Part> {
  const store: StoreRef = { route: 'local', path: o.mesh !== undefined ? scenePath(folder, o.mesh) : storePath(folder, o.run ?? '') };
  if (o.derive?.['kind'] === 'surface') {
    const g = readGlb((await must(loadDerived(store, 0, { kind: 'surface' }))).glb);
    const region = o.patch_index ?? null;
    return { kind: 'triangles', ...regionsOf(g, region, o.field === PATCH), at: { of: 1, step: null, time: null }, edges: o.edges ? edgesOf(g, region) : null };
  }
  const info: Promise<StoreInfo> = must(openStore(store));
  const shape = async (): Promise<Omit<Part, 'at'>> => {
    // a surface with `derive` is no patch of the store: the engine makes it, as it does a cut (F-1616, ADR 1699 D5)
    if (o.show === 'surface' && !o.derive) {
      const moves = (await info).moves === true;
      const byPatch = o.patches !== undefined && o.field === PATCH;
      const [s, f, e] = await Promise.all([
        surfaceOf(store, moves ? o.snapshot : null),
        o.field === null || byPatch ? null : must(loadSurfaceField(store, o.snapshot, o.field)),
        o.edges ? must(loadDerived(store, o.snapshot, { kind: 'edges', ...(typeof o.patch === 'string' ? { patch: o.patch } : {}) })) : null,
      ]);
      if (f && f.meshHash !== s.meshHash) {
        surfaces.delete(store.path);
        throw new Error(`${o.mesh !== undefined ? `mesh ${o.mesh}` : `run ${o.run}`}: the values belong to another mesh than the surface`);
      }
      return { kind: 'triangles', ...patchOf(s, o.patch_index ?? null, byPatch ? Float32Array.from(s.patch) : (f?.values ?? null)), edges: e && edgesOf(readGlb(e.glb)) };
    }
    const glb = readGlb((await must(loadDerived(store, o.snapshot, deriveArgs(o.derive ?? {})))).glb);
    if (o.show === 'streamlines') {
      const l = speedLines(glb);
      return { kind: 'lines', positions: l.positions, scalars: l.scalars, count: l.lines, edges: null };
    }
    const t = isoOf(glb);
    return { kind: 'triangles', positions: t.positions, scalars: o.field === null ? null : t.values, count: t.triangles, edges: o.edges ? edgesOf(glb) : null };
  };
  const [s, i] = await Promise.all([shape(), info]);
  const at = i.snapshots[o.snapshot];
  return { ...s, at: { of: i.snapshots.length, step: at?.step ?? null, time: at?.time ?? null } };
}
