// Bulk field data for the renderer: the operations of the data part of
// the port. Shared by all three processes, so it uses
// neither Node nor DOM types.
//
// Two routes, one shape of reply:
// - `local` (R2): the main process reads `store.rts` of a project on this machine itself, in a worker thread
//   (src/main/data/tsstore.ts, a port of the Rust reader of crates/rcfd-tsstore). No service is needed to look at a run.
// - `service` (R1): the opt-in `data.*` methods of the connected service (`rcfd-data/1`, protocol 1.2): the call goes on
//   the service client's call connection, the bytes come over the service's data connection (docs/service-protocol.md).
//
// Every value the page receives is the Rust reader's value cast to `f32`, bit for bit: the same
// bytes, little-endian on both sides. The renderer never reads a file or opens a connection; the main process
// checks every request (src/main/data/bridge.ts) and does all I/O off its own thread or asynchronously.
import type { Reply } from './ipc.js';

/** The two routes: R2 (`local`) and R1 (`service`). */
export const DATA_ROUTES = ['local', 'service'] as const;
export type DataRoute = (typeof DATA_ROUTES)[number];

/**
 * A field store: the folder that holds `store.rts` (a run's `fields` folder, `runs/<id>/fields`).
 * - `local`: an absolute path on this machine, inside one of the Studio's data roots (src/main/data/roots.ts).
 * - `service`: the path as the service takes it: relative to its root, or absolute inside it (its own sandbox applies).
 */
export interface StoreRef {
  readonly route: DataRoute;
  readonly path: string;
}

/** A store's identity: its route and path (the same path on the other route is another store). */
export const storeKeyOf = (s: StoreRef): string => `${s.route}\u0000${s.path}`;

export interface FieldInfo {
  readonly name: string;
  readonly unit: string;
  readonly location: 'cell' | 'point';
  /** Number of values. */
  readonly n: number;
  readonly precision: 'f32' | 'f64';
  readonly codec: 'raw' | 'shuffle_deflate';
}

interface SnapshotInfo {
  readonly step: number;
  readonly time: number;
}

/** What `open` returns (the members of `data.open`, in camel case). */
export interface StoreInfo {
  readonly route: DataRoute;
  readonly path: string;
  readonly nCells: number;
  readonly nPoints: number;
  /** The stored mesh's content hash, 16 hexadecimal digits. */
  readonly meshHash: string;
  readonly snapshots: readonly SnapshotInfo[];
  /** The fields of the first snapshot (empty when there is none). */
  readonly fields: readonly FieldInfo[];
  /**
   * `local` only: `footer` for a finished store, `scanned` when the index was rebuilt from the frame heads (a live or
   * interrupted run; a later `open` picks up new snapshots). `null` for `service` (data.open does not say).
   */
  readonly index: 'footer' | 'scanned' | null;
  /**
   * The unit of the stored mesh's coordinates as the engine names it (`data.open`'s `length_unit`).
   * `null` for `local`: store.rts does not write it (the engine's derived pictures name it, `length_unit` of their reply).
   */
  readonly lengthUnit: string | null;
}

/** One field of one snapshot, as `f32` (a field stored as `f64` is rounded to the nearest single, as `as f32` does). */
export interface FieldData {
  readonly snapshot: number;
  readonly field: string;
  readonly values: Float32Array<ArrayBuffer>;
}

/**
 * The boundary faces of the stored mesh cut into triangles (a fan per face), as `data.surface` gives them: points
 * (three `f32` each, used points only, in order of first use), triangle corners (`u32`, three per triangle) and the
 * owner cell of each triangle (`u32`).
 */
/**
 * The difference of one cell field between a snapshot of a store (the baseline A) and a snapshot of another store
 * on the same mesh (the compared run B): `B - A` in `f64` of the stored values, every cell (
 * C2 and C3; src/shared/compare.ts). Route `local` only.
 */
export interface DifferenceData {
  readonly snapshot: number;
  readonly otherSnapshot: number;
  readonly field: string;
  readonly values: Float64Array<ArrayBuffer>;
}

export interface SurfaceData {
  readonly points: Float32Array<ArrayBuffer>;
  readonly triangles: Uint32Array<ArrayBuffer>;
  readonly cells: Uint32Array<ArrayBuffer>;
}

/**
 * One cell field of one snapshot on the boundary surface only: `values[t]` is the stored value (as `f32`, bit for
 * bit the same as `FieldData`'s) of the owner cell of triangle `t` of the store's surface (`SurfaceData.cells[t]`).
 * `meshHash` names the stored mesh the surface was made from, so a page can tell it holds that surface. Route `local`
 * only (the store reader gathers it where it read the whole field).
 */
export interface SurfaceFieldData {
  readonly snapshot: number;
  readonly field: string;
  readonly meshHash: string;
  readonly values: Float32Array<ArrayBuffer>;
}

/**
 * The boundary surface of a store's mesh as `SurfaceData` gives it, with the patch of each triangle: `patch[t]` is
 * the index, in the stored mesh's patch order (the order of `mesh.preview`'s `patches`), of the patch whose boundary face
 * triangle `t` was cut from. Route `local` only.
 */
export interface PatchSurfaceData extends SurfaceData {
  readonly patch: Uint32Array<ArrayBuffer>;
  /** The stored mesh's content hash, 16 hexadecimal digits. */
  readonly meshHash: string;
}

/** Errors of the data bridge itself; errors of the service keep their JSON-RPC codes (for example -32602, 1004). */
export type DataErrorCode =
  | 'bad_request' // the message or its arguments have the wrong shape
  | 'not_allowed' // a local path outside the data roots, or not absolute
  | 'store' // the local store cannot be read, or failed a check (the reader's message says which)
  | 'cancelled' // cancelled by `cancel(tag)`
  | 'no_data' // the service has no `data.*` methods
  | 'not_configured' // no service configured (route `service`)
  | 'disconnected' // the service or its data connection is not there right now
  | 'timeout' // no answer within the request's time limit
  | 'protocol' // the service's data connection sent something that is not rcfd-data/1
  | 'no_port' // the preload script has no data port (main never sent one)
  | 'internal'; // the reader's worker failed

export interface DataError {
  readonly code: number | DataErrorCode;
  readonly message: string;
  readonly data?: unknown;
}

export type DataReply<T = unknown> = Reply<T>;

/** Default and bounds of a request's time limit in milliseconds. */
export const DEFAULT_DATA_TIMEOUT_MS = 60_000;
export const MIN_DATA_TIMEOUT_MS = 1;
export const MAX_DATA_TIMEOUT_MS = 600_000;
/** Longest path and field name a request may carry. */
export const MAX_DATA_PATH = 4096;
export const MAX_FIELD_NAME = 256;
/** Requests one window may have waiting at once; more are refused with `bad_request`. */
export const MAX_DATA_PENDING = 256;

export interface DataOptions {
  /**
   * A label of the caller's choosing; `cancel(tag)` cancels every waiting request that carries it (: a load can be
   * cancelled, for example when the user scrubs on). A string of at most 64 characters or a non-negative integer.
   */
  readonly tag?: string | number;
  /** Time limit in milliseconds (MIN_DATA_TIMEOUT_MS to MAX_DATA_TIMEOUT_MS; default DEFAULT_DATA_TIMEOUT_MS). */
  readonly timeoutMs?: number;
}

// ---- Messages on the data port (preload <-> main). The main process validates every request (src/main/data/bridge.ts).

type Common = { readonly id: number; readonly tag?: string | number; readonly timeoutMs?: number };

/** Preload -> main. */
export type DataRequest =
  | ({ readonly op: 'open'; readonly store: StoreRef } & Common)
  | ({ readonly op: 'field'; readonly store: StoreRef; readonly snapshot: number; readonly field: string } & Common)
  | ({ readonly op: 'surface'; readonly store: StoreRef } & Common)
  | ({ readonly op: 'surfaceField'; readonly store: StoreRef; readonly snapshot: number; readonly field: string } & Common)
  | ({ readonly op: 'patchSurface'; readonly store: StoreRef } & Common)
  | ({
      readonly op: 'difference';
      readonly store: StoreRef;
      readonly snapshot: number;
      readonly other: StoreRef;
      readonly otherSnapshot: number;
      readonly field: string;
    } & Common)
  | ({ readonly op: 'derive'; readonly store: StoreRef; readonly snapshot: number; readonly args: DeriveArgs } & Common)
  | { readonly op: 'cancel'; readonly id: number; readonly tag: string | number };

/**
 * Main -> preload. Bulk values travel as ArrayBuffers (one structured-clone copy across the process boundary: Electron's
 * MessagePortMain transfers ports only); the preload script wraps them in typed arrays.
 */
export type DataWireResult =
  | { readonly kind: 'open'; readonly info: StoreInfo }
  | { readonly kind: 'field'; readonly snapshot: number; readonly field: string; readonly values: ArrayBuffer }
  | { readonly kind: 'surface'; readonly points: ArrayBuffer; readonly triangles: ArrayBuffer; readonly cells: ArrayBuffer }
  | { readonly kind: 'surfaceField'; readonly snapshot: number; readonly field: string; readonly meshHash: string; readonly values: ArrayBuffer }
  | { readonly kind: 'patchSurface'; readonly points: ArrayBuffer; readonly triangles: ArrayBuffer; readonly cells: ArrayBuffer; readonly patch: ArrayBuffer; readonly meshHash: string }
  | { readonly kind: 'difference'; readonly snapshot: number; readonly otherSnapshot: number; readonly field: string; readonly values: ArrayBuffer }
  | { readonly kind: 'derive'; readonly glb: ArrayBuffer; readonly summary: string }
  | { readonly kind: 'cancel'; readonly cancelled: number };

// ----: derived pictures made by the engine ------------------------------------------------------

/** The pictures the Studio asks the engine for (`rcfd post derive --kind`). */
// `slice` appended, drawn by the field view in its iso layer
export const DERIVE_KINDS = ['cut_surface', 'iso', 'streamlines', 'slice'] as const;
export type DeriveKind = (typeof DERIVE_KINDS)[number];

/**
 * What `rcfd post derive` is asked to make of one snapshot (docs/mcp-tools.md, `derive_picture`). Main checks every
 * member and passes it as the command's flags; nothing else reaches the command line.
 * - `cut_surface`: the boundary surface the Studio draws, cut by `axis`/`at`/`keep` when given, with the arrows when
 * `vectors`;
 * - `iso`: where the cell field `field` (a stored cell field or `speed`) equals `level`;
 * - `streamlines`: from `rake` (`n` points from `p0` to `p1`), `direction`, at most `maxSteps` steps each.
 */
/** A coordinate axis by index; AXIS_NAMES[a] is its name. */
export type Axis = 0 | 1 | 2;
export const AXIS_NAMES = ['x', 'y', 'z'] as const;

/** A cut plane: the axis, the plane's coordinate (an f32), and the side kept. */
export interface Cut {
  readonly axis: Axis;
  readonly at: number;
  /** `below` keeps n . p <= d with n = e_a; `above` the other side. */
  readonly keep: 'below' | 'above';
}

type DerivePoint = readonly [number, number, number];

export type DeriveArgs =
  | ({ readonly kind: 'cut_surface'; readonly vectors?: boolean } & (
      | { readonly axis?: never; readonly at?: never; readonly keep?: never }
      | { readonly axis: Axis; readonly at: number; readonly keep?: 'below' | 'above' }
    ))
  | { readonly kind: 'iso'; readonly field: string; readonly level: number }
  | {
      readonly kind: 'streamlines';
      readonly rake: { readonly p0: DerivePoint; readonly p1: DerivePoint; readonly n: number };
      readonly direction?: 'forward' | 'backward' | 'both';
      readonly maxSteps?: number;
    }
  | { readonly kind: 'slice'; readonly field: string; readonly axis: Axis; readonly at: number };

/** The engine's GLB and its reply (`kind`, `snapshot`, `bounds`, `length_unit`, the counts; JSON). */
export interface DerivedData {
  readonly glb: ArrayBuffer;
  readonly summary: Record<string, unknown>;
}

