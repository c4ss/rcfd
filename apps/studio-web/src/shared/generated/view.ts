// Generated from crates/rcfd-workspace/src/view/spec.rs by ts-rs; do not edit. Regenerate with
// RCFD_WRITE_TS=1 cargo test -p rcfd-workspace --lib generated_ts_is_fresh.

export type ViewSpec = { version: number, title?: string, layout?: ViewLayout, panels?: Array<ViewPanel>, run?: string, };

export type ViewLayout = { columns?: number, };

export type ViewPanel = { "kind": "case", title?: string, case: string, } | { "kind": "run", title?: string, run: string, } | { "kind": "field", title?: string, run?: string, case?: string, field: string, snapshot?: number, } | { "kind": "mesh", title?: string, mesh?: string, case?: string, } | { "kind": "plot", title?: string, run?: string, case?: string, } | { "kind": "monitor", title?: string, run?: string, case?: string, monitor: string, } | { "kind": "table", title?: string, runs: Array<string>, } | { "kind": "setting", title?: string, case: string, setting: string, } | { "kind": "process", title?: string, case: string, } | { "kind": "picture" } & PicturePanel | { "kind": "mesh_picture", title?: string, mesh: string, };

export type PicturePanel = { title?: string, run: string, field: string, snapshot?: number, picture: PictureKind, level?: number, axis?: AxisName, at?: number, keep?: Keep, vectors?: boolean, seeds?: number, };

export type PictureKind = "iso" | "streamlines" | "slice" | "cut_surface";

export type AxisName = "x" | "y" | "z";

export type Keep = "below" | "above";
