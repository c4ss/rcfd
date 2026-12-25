// F-1421 (ADR 1533): the named Studio windows, as the engine's `list_windows` gives them. The engine owns which windows
// are open, their place, their pin, their scene and their camera (.rcfd/windows/<name>.json); the Studio reads this and
// draws it. Shared by the renderer, the main process and the tests: no Node or DOM types.

/** The kinds of object of a scene (crates/rcfd-workspace/src/windows.rs, SHOWS). */
export type SceneShow = 'surface' | 'cut' | 'iso' | 'streamlines';

/** The camera the engine worked out for the scene. */
export interface SceneView {
  readonly eye: readonly [number, number, number];
  readonly target: readonly [number, number, number];
  readonly up: readonly [number, number, number];
  /** The vertical field of view, degrees. */
  readonly fov: number;
}

/** One object as the engine checked it: what to read and what colours it. */
export interface DrawnObject {
  readonly run: string;
  readonly snapshot: number;
  readonly show: SceneShow;
  readonly box: { readonly min: readonly number[]; readonly max: readonly number[] };
  /** What colours it; null for a plain body. */
  readonly field: string | null;
  readonly unit: string | null;
  readonly range: readonly [number, number] | null;
  readonly triangles?: number | null;
  readonly lines?: number | null;
  /** `surface`: the patch, null for the whole outer surface. */
  readonly patch?: string | null;
  /** Its place in the stored mesh's patch order. */
  readonly patch_index?: number | null;
  /** The other kinds: the arguments of the engine's `derive_picture`. */
  readonly derive?: Readonly<Record<string, unknown>>;
}

/** One window of the project, open or closed. */
export interface SceneWindow {
  readonly name: string;
  readonly open: boolean;
  /** Only on a file the engine could not read. */
  readonly error?: string;
  readonly pinned?: boolean;
  readonly place?: string;
  /** What was asked; the opacity of an object is only here. */
  readonly scene?: { readonly objects: Readonly<Record<string, { readonly opacity?: number }>> };
  readonly view?: SceneView;
  readonly draw?: Readonly<Record<string, DrawnObject>>;
}

/** The windows as the project session last read them. */
export interface SceneWindows {
  readonly windows: readonly SceneWindow[];
  /** The last `open_window` in the change feed: that window comes to the front, without the focus. */
  readonly raised: { readonly n: number; readonly name: string } | null;
  /** Why the last read failed. */
  readonly error: string | null;
}

/** What the person does to a window by hand: the pin, through the engine's `rcfd project window-pin`. */
export const WINDOW_OPS = ['pin', 'unpin'] as const;
export type WindowOp = (typeof WINDOW_OPS)[number];

export type WindowOutcome = { readonly ok: true } | { readonly ok: false; readonly message: string };

/** What the preload script puts on `window.studioScenes`, over the project port (op `window`); checked again in main. */
export interface ScenesBridge {
  pin(name: string, on: boolean): Promise<WindowOutcome>;
}

/** The journal kinds of windows (crates/rcfd-workspace/src/windows.rs) start with this. */
export const WINDOW_ENTRY = 'window_';

/** A window's name as the engine takes it: it never begins with a '-', so it is never read as a switch. */
export const isWindowName = (v: unknown): v is string => typeof v === 'string' && /^[a-z0-9_][a-z0-9_-]{0,31}$/.test(v);

/** The page of a window. */
export const WINDOW_HASH = '#/window/';
