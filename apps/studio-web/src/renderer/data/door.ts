// The renderer's one door to bulk field data (F-804, src/shared/data.ts): the only renderer code that asks the data
// part of window.studio (tests/unit/data-door-static.spec.ts), as src/renderer/actions is for the service (F-827) and
// src/renderer/project/door.ts for the project folder (F-805). Values cross the port as ArrayBuffers and are handed on
// as typed arrays; every answer is `{ok, result}` or `{ok: false, error}`, never a throw.
//
// The data part is a main-process read of a store, not a service method of SERVICE_METHODS, so it has no entry in the
// action registry (G16; reported with F-804 and F-808).
import type { DataOptions, DataReply, DeriveArgs, DerivedData, DifferenceData, FieldData, PatchSurfaceData, StoreInfo, StoreRef, SurfaceData, SurfaceFieldData } from '../../shared/data.js';
import type { Reply } from '../../shared/ipc.js';

/** The reply with its result made by `f`. */
async function map<T, U>(reply: Promise<Reply<T>>, f: (t: T) => U): Promise<Reply<U>> {
  const r = await reply;
  return r.ok ? { ok: true, result: f(r.result) } : r;
}

const common = (options: DataOptions | undefined): DataOptions => ({
  ...(options?.tag !== undefined ? { tag: options.tag } : {}),
  ...(options?.timeoutMs !== undefined ? { timeoutMs: options.timeoutMs } : {}),
});

/** Sizes, snapshots and fields of a store. */
export function openStore(store: StoreRef, options?: DataOptions): Promise<DataReply<StoreInfo>> {
  return map(window.studio.request('data.open', { store, ...common(options) }), (x) => x.info);
}

/** One field of one snapshot (0-based index into `StoreInfo.snapshots`), as `f32`. */
export function loadField(store: StoreRef, snapshot: number, field: string, options?: DataOptions): Promise<DataReply<FieldData>> {
  return map(window.studio.request('data.field', { store, snapshot, field, ...common(options) }), (x) => ({ snapshot: x.snapshot, field: x.field, values: new Float32Array(x.values) }));
}

/** The boundary surface of the stored mesh (triangles, their points and owner cells). */
export function loadSurface(store: StoreRef, options?: DataOptions): Promise<DataReply<SurfaceData>> {
  return map(window.studio.request('data.surface', { store, ...common(options) }), (x) => ({
    points: new Float32Array(x.points),
    triangles: new Uint32Array(x.triangles),
    cells: new Uint32Array(x.cells),
  }));
}

/** F-819b: one field of one snapshot on the store's boundary surface only, one value per triangle of `loadSurface`'s surface. */
export function loadSurfaceField(store: StoreRef, snapshot: number, field: string, options?: DataOptions): Promise<DataReply<SurfaceFieldData>> {
  return map(window.studio.request('data.surfaceField', { store, snapshot, field, ...common(options) }), (x) => ({
    snapshot: x.snapshot,
    field: x.field,
    meshHash: x.meshHash,
    values: new Float32Array(x.values),
  }));
}

/** F-815: `other`'s field at `otherSnapshot` minus `store`'s at `snapshot`, in f64, on the same mesh. */
export function loadDifference(
  store: StoreRef,
  snapshot: number,
  other: StoreRef,
  otherSnapshot: number,
  field: string,
  options?: DataOptions,
): Promise<DataReply<DifferenceData>> {
  return map(window.studio.request('data.difference', { store, snapshot, other, otherSnapshot, field, ...common(options) }), (x) => ({
    snapshot: x.snapshot,
    otherSnapshot: x.otherSnapshot,
    field: x.field,
    values: new Float64Array(x.values),
  }));
}

/** F-836: the boundary surface of a mesh preview's store with the patch of each triangle. */
export function loadPatchSurface(store: StoreRef, options?: DataOptions): Promise<DataReply<PatchSurfaceData>> {
  return map(window.studio.request('data.patchSurface', { store, ...common(options) }), (x) => ({
    points: new Float32Array(x.points),
    triangles: new Uint32Array(x.triangles),
    cells: new Uint32Array(x.cells),
    patch: new Uint32Array(x.patch),
    meshHash: x.meshHash,
  }));
}

/** ADR 0738: a derived picture of one snapshot made by the engine (`rcfd post derive`), as GLB bytes. */
export async function loadDerived(store: StoreRef, snapshot: number, args: DeriveArgs, options?: DataOptions): Promise<DataReply<DerivedData>> {
  const r = await window.studio.request('data.derive', { store, snapshot, args, ...common(options) });
  if (!r.ok) return r;
  try {
    const summary: unknown = JSON.parse(r.result.summary);
    if (typeof summary !== 'object' || summary === null || Array.isArray(summary)) throw new Error('not an object');
    return { ok: true, result: { glb: r.result.glb, summary: { ...summary } } };
  } catch {
    return { ok: false, error: { code: 'internal', message: 'the engine’s reply is not a JSON object' } };
  }
}

/** Cancels every waiting request with this tag (G21: a superseded load is dropped). */
export function cancelLoads(tag: string | number): Promise<DataReply<number>> {
  return map(window.studio.request('data.cancel', { tag }), (x) => x.cancelled);
}
