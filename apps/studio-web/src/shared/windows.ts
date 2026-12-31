// F-1421 (ADR 1533): the named Studio windows, as the engine's `list_windows` gives them. The engine owns which windows
// are open, their place, their pin, their scene and their camera (.rcfd/windows/<name>.json); the Studio reads this and
// draws it. Shared by the renderer, the main process and the tests: no Node or DOM types.

import type { StageCommand } from './stage.js';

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
  /** The run it is of; absent for an object of a mesh. */
  readonly run?: string;
  /** F-1596 (ADR 1681): of a mesh or of a surface on its way to one: the hash that names its folder in .rcfd/scenes. */
  readonly mesh?: string;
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
  /** With the field `patch`: the names, in that order. */
  readonly patches?: readonly string[];
  /** The sides of cells drawn on it; or how many there are when they are too many to draw. */
  readonly edges?: number;
  readonly edges_over?: number;
  /** The other kinds, and a surface that is no patch of the store (F-1616): the arguments of the engine's `derive_picture`. */
  readonly derive?: Readonly<Record<string, unknown>>;
  /** F-1422: it cannot be made from this later snapshot of its run, and why: the picture is an earlier one. */
  readonly behind?: { readonly snapshot: number; readonly reason: string | null };
}

/** The values of a probe over the snapshots of its run (`sample_field` with `history`). */
export interface ProbeHistory {
  /** What tells the snapshots apart: the time, or the step of a steady run. */
  readonly x: 'time' | 'step';
  /** The snapshots there are; fewer values when they were thinned. */
  readonly of: number;
  readonly step: readonly number[];
  readonly time: readonly number[];
  readonly value: readonly (number | null)[];
}

/** F-1422 (ADR 1543): a probe in the scene of a window: its place, and what it says at the snapshot shown. */
export interface SceneProbe {
  readonly field: string;
  readonly point: readonly [number, number, number];
  readonly cell: number;
  readonly run: string;
  /** The value is the engine's; null when it is not finite, or with `error`. */
  readonly value: number | null;
  readonly error?: string;
  readonly unit?: string;
  readonly snapshot?: number;
  readonly snapshots?: number;
  readonly step?: number;
  readonly time?: number;
  /** The state of the run, so that a value on its way says so. */
  readonly state?: string | null;
  readonly history?: ProbeHistory;
}

/** F-1596 (ADR 1681 D5): what a window of a mesh shows now. All words are the engine's; a script's name and reason are inside. */
export interface MeshShown {
  /** The mesh file, or the case, that the scene names. */
  readonly of: string;
  readonly showing: 'waiting' | 'surface' | 'mesh' | 'run';
  readonly says: readonly string[];
  readonly run?: string;
  /** The stages of its making, when one was recorded. */
  readonly stages?: readonly { readonly stage: string; readonly state: string; readonly since?: string | null; readonly says: string }[];
  readonly making?: { readonly tool?: string; readonly state?: string; readonly reason?: string };
}

/** F-1532 (ADR 1637 D2): one named series of a chart: its last value and where it is. */
export interface ChartSeries {
  readonly name: string;
  readonly x: number | null;
  /** The engine's value; null when there is none yet or it is not finite. */
  readonly value: number | null;
  /** Its points, thinned from `of` of them. */
  readonly points?: { readonly x: readonly (number | null)[]; readonly y: readonly (number | null)[]; readonly of: number };
}

export interface ChartPlot {
  readonly name: string;
  /** null: the engine knows none. */
  readonly unit: string | null;
  readonly log: boolean;
  readonly limits: readonly { readonly name: string; readonly value: number }[];
  readonly series: readonly ChartSeries[];
}

/** Curves of named series over one named axis, and the state in a sentence. A chart that cannot be read has `error` alone. */
export interface Chart {
  readonly of: string;
  readonly run: string;
  readonly error?: string;
  /** The state of the run by the runner's word. */
  readonly state?: string;
  readonly says?: string;
  readonly unusual?: readonly string[];
  readonly step?: number | null;
  readonly time?: number | null;
  readonly elapsed_s?: number | null;
  readonly left?: { readonly seconds: number; readonly to: string; readonly at_most: boolean } | null;
  readonly x?: { readonly name: string; readonly unit: string };
  readonly plots?: readonly ChartPlot[];
  /** The names of the values that are not shown. */
  readonly left_out?: readonly string[];
}

/** F-1597 (ADR 1682 D2, D5): one place of a reading with what was read there; a section and a patch have means. */
export interface ReadingSample {
  readonly point?: readonly [number, number, number];
  readonly cell?: number | null;
  readonly value?: number | null;
  readonly mean?: number | null;
  /** The parts in which the plane cuts the mesh; 0: it does not meet it. */
  readonly parts?: number;
  readonly area?: number;
  /** The mesh has left this place at the time shown. */
  readonly there?: false;
}

/** F-1597: what was read at a place, by the engine's record; `list_windows` with `readings`. Its texts are data. */
export interface Reading {
  readonly n: number;
  /** The time of day. */
  readonly at: string;
  readonly by: string;
  readonly client?: string;
  readonly reason?: string;
  readonly run: string;
  readonly field: string;
  readonly unit: string;
  readonly snapshot: number;
  readonly step: number;
  readonly time: number;
  readonly what: 'points' | 'line' | 'plane' | 'patch' | 'probe';
  readonly samples: readonly ReadingSample[];
  /** The closed lines around each section. */
  readonly outlines?: readonly (readonly (readonly (readonly [number, number, number])[])[])[];
  readonly line?: { readonly from: readonly [number, number, number]; readonly to: readonly [number, number, number] };
  readonly patch?: string;
  readonly probe?: string;
  readonly window?: string;
  /** A patch: its surface at the time shown. */
  readonly draw?: DrawnObject;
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
  readonly scene?: { readonly run?: string; readonly objects: Readonly<Record<string, { readonly opacity?: number }>> };
  /** Read it by `viewOf`: `{}` until a window of a mesh has its first picture. */
  readonly view?: SceneView;
  readonly mesh?: MeshShown;
  readonly draw?: Readonly<Record<string, DrawnObject>>;
  readonly probes?: Readonly<Record<string, SceneProbe>>;
  /** A window of curves: the window whose probes it shows. */
  readonly curve?: { readonly of: string };
  /** Those probes with their histories, as the session read them. */
  readonly curves?: Readonly<Record<string, SceneProbe>>;
  /** F-1532: what a window of a chart shows now, with its points as the session read them. */
  readonly chart?: Chart;
  /** F-1597: what was read of its runs, oldest first. */
  readonly readings?: readonly Reading[];
}

/** F-1456 (ADR 1595): what became of a run, as the engine says it (`value_states`). None of the words says that a value is
 * right. */
export type RunWorth = 'running' | 'stopped_early' | 'own_rule_not_met' | 'own_rule_met' | 'ran_away' | 'not_known';
export interface ValueState {
  readonly state: RunWorth;
  /** Absent when the windows show many runs. */
  readonly says?: string;
}

/** The runs whose fields the open windows show: a change of one of them changes what is shown. */
export function shownRuns(windows: readonly SceneWindow[]): ReadonlySet<string> {
  const of = new Set(windows.filter((w) => w.open).flatMap((w) => [w.name, ...(w.curve ? [w.curve.of] : [])]));
  return new Set(windows.filter((w) => of.has(w.name)).flatMap((w) => [...Object.values(w.draw ?? {}), ...Object.values(w.probes ?? {}), ...(w.chart ? [w.chart] : [])].flatMap((o) => o.run ?? [])));
}

/** The runs that window `w` shows, each once: those of its objects, its probes and its curves. */
export const runsOf = (w: SceneWindow | undefined): readonly string[] => [...new Set([w?.draw, w?.probes, w?.curves].flatMap((o) => Object.values(o ?? {}).flatMap((x: { readonly run?: string }) => x.run ?? [])))];

/** F-1596: an open window shows a mesh: its file, the stages of its making and a run of it can come without a word in the feed. */
export const watchesMesh = (windows: readonly SceneWindow[]): boolean => windows.some((w) => w.open && w.mesh !== undefined);

/** The camera of a window, when it has one. */
export const viewOf = (w: SceneWindow | undefined): SceneView | undefined => (w?.view && 'eye' in w.view ? w.view : undefined);

/** The windows as the project session last read them. */
/** F-1599 (ADR 1684 D2): where a run will end by the case it was started with; a member that is not plainly there is absent. */
export interface RunEnd {
  /** `solver.end_time`, s. */
  readonly time?: number;
  /** `solver.max_iterations`. */
  readonly iterations?: number;
  /** The run was given `max_steps`, so it may stop before either. */
  readonly sooner?: true;
}

export interface SceneWindows {
  readonly windows: readonly SceneWindow[];
  /** F-1599: by run id, for the runs that open windows show; absent when none names an end. */
  readonly ends?: Readonly<Record<string, RunEnd>>;
  /** The last `open_window` in the change feed: that window comes to the front, without the focus. */
  readonly raised: { readonly n: number; readonly name: string } | null;
  /** F-1456: by run id, what its values are worth so far; absent from an engine that does not say it. */
  readonly states?: Readonly<Record<string, ValueState>>;
  /** Why the last read failed. */
  readonly error: string | null;
}

/** What the person does to a window by hand: the pin, through the engine's `rcfd project window-pin`. */
export const WINDOW_OPS = ['pin', 'unpin'] as const;
export type WindowOp = (typeof WINDOW_OPS)[number];

/** `n` (F-1423, ADR 1566): the first state of the stage that was read after the command. */
export type WindowOutcome = { readonly ok: true; readonly n?: number } | { readonly ok: false; readonly message: string };

/** What the preload script puts on `window.studioScenes`, over the project port (op `window`); checked again in main. */
export interface ScenesBridge {
  pin(name: string, on: boolean): Promise<WindowOutcome>;
  /** F-1423: the person's hand on the clock, the camera or a place, and that the page is ready (op `stage`). */
  stage(name: string, command: StageCommand): Promise<WindowOutcome>;
}

/** The journal kinds of windows (crates/rcfd-workspace/src/windows.rs) start with this. */
export const WINDOW_ENTRY = 'window_';

/** A window's name as the engine takes it: it never begins with a '-', so it is never read as a switch. */
export const isWindowName = (v: unknown): v is string => typeof v === 'string' && /^[a-z0-9_][a-z0-9_-]{0,31}$/.test(v);

/** The page of the small window (F-1546, ADR 1625 addendum 3); after a `/` the name of the open project. */
export const SMALL_HASH = '#/small';

/** The page of the small window while the engine reads the project (F-1689, ADR 1773 D6); after the `/` the folder's name. */
export const READING_HASH = '#/reading';

/** The page of a window. */
export const WINDOW_HASH = '#/window/';
