//! Project tools (ADR 0135): tools on one project folder (`rcfd-mcp --project <dir>`), its run records, stored
//! fields and the run service. They are listed only when the server was given a project; without one the tool list
//! is unchanged (F1).
//!
//! The tools are the commands and queries of the project's workspace (`rcfd_workspace`, ADR 0173 W2, ADR 0185 E3): this
//! module holds their MCP descriptors (names, descriptions, input schemas, access classes) and wraps each answer of
//! [`rcfd_workspace::Workspace::call`] as an MCP result. Paths, limits, error codes and the write rule are the
//! workspace's. The server's journal lines name the actor `mcp` of this process (ADR 0188 J3); the write tools take an
//! optional `reason`, and `read_feed` lists the project's change feed (J7).

use crate::policy::Access;
use crate::{obj, ok_result, Tool};
use rcfd_api::service::RpcError;
use rcfd_workspace::journal::{Actor, MCP};
use rcfd_workspace::{Answer, Workspace};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub use rcfd_workspace::{
    decimate_minmax, residual_series, CONFLICT, FILE_PAGE, LOCK_BUSY, MAX_WAIT_S, NOT_FOUND, TEXT_BUDGET,
};

const STATES: [&str; 6] = ["queued", "running", "paused", "finished", "failed", "cancelled"];

fn run_schema() -> Value {
    json!({"type": "string", "description": "run id (r-<yyyymmddThhmmss>-<4 hex>, see list_runs)"})
}

fn state_schema() -> Value {
    json!({"type": "string", "enum": STATES})
}

/// The optional `reason` of a write tool (ADR 0188 J4): kept with the change in the project journal. The workspace
/// enforces the length (the argument check here does not know `maxLength`).
fn reason_schema() -> Value {
    json!({"type": "string", "maxLength": rcfd_workspace::journal::MAX_REASON, "description": "why, in a short sentence; kept in the project journal (read_feed)"})
}

/// The name of a Studio window (F-1421, ADR 1533).
fn window_schema() -> Value {
    json!({"type": "string", "maxLength": rcfd_workspace::windows::MAX_NAME, "description": "the window's name: lower-case letters, digits, '_' and '-'"})
}

/// The place of a Studio window (F-1421, ADR 1533).
fn place_schema() -> Value {
    json!({"type": "string", "enum": rcfd_workspace::windows::PLACES, "description": "where the window stands on the screen; default the first free corner"})
}

/// What the person has just asked for (F-1423, ADR 1552).
fn request_schema() -> Value {
    json!({"type": "string", "maxLength": 500, "description": "what the person has just asked for, in their own words; it gives back a control they hold"})
}

/// A place in the mesh.
fn point_schema(what: &str) -> Value {
    json!({"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": what})
}

/// The run-time settings of `start_run` and `case_facts` (ADR 0737 P2): the engine's time-step rule of ADR 0153 and 0158.
fn run_time_schema() -> Value {
    json!({"type": "object", "description": "set the run's time step: solver.end_time = simulate_s (default the case's), a first step for the courant target (default 0.5) through the thinnest cell, then the solver's Courant controller up to max_dt (default simulate_s/100) (mode adaptive, the default), equal steps (fixed) or the case's own (case); adaptive_correctors (default true) adds solver.corrector_control=adaptive where the solver accepts it. Entries go before the store plan's and set's.",
        "properties": {
            "simulate_s": {"type": "number", "exclusiveMinimum": 0},
            "courant": {"type": "number", "exclusiveMinimum": 0},
            "max_dt": {"type": "number", "exclusiveMinimum": 0},
            "mode": {"type": "string", "enum": ["adaptive", "fixed", "case"]},
            "adaptive_correctors": {"type": "boolean"}
        },
        "additionalProperties": false})
}

/// A project case argument of the mesh tools (ADR 0187).
fn case_schema() -> Value {
    json!({"type": "string", "description": "project-relative case file (.toml or .json), e.g. cases/cavity.toml"})
}

/// The arguments of `new_case` (ADR 0186 G3), also `start_run`'s `new_case` object.
fn new_case_schema() -> Value {
    let examples: Vec<&str> = rcfd_workspace::examples::EXAMPLES.iter().map(|e| e.source).collect();
    let templates: Vec<&str> = rcfd_workspace::templates::TEMPLATES.iter().map(|t| t.0).collect();
    obj(
        json!({
            "name": {"type": "string", "description": "case name: letters, digits, '-' and '_', at most 64 characters, not taken in cases/ in any letter case; the file is cases/<name>.toml (.json for settings or a .json source)"},
            "example": {"type": "string", "enum": examples, "description": "a shipped example, written byte for byte with the data files it reads"},
            "template": {"type": "string", "enum": templates, "description": "a built-in template"},
            "toml": {"type": "string", "description": "case file text (TOML)"},
            "settings": {"type": "object", "description": "case settings as JSON, written as cases/<name>.json"},
            "copy": {"type": "string", "description": "project-relative case file to copy byte for byte"}
        }),
        &["name"],
    )
}

fn snapshot_props(extra: Value) -> Value {
    let mut p = json!({
        "run": run_schema(),
        "field": {"type": "string", "description": "stored field name (default store: ux, uy, uz, p)"},
        "step": {"type": "integer", "minimum": 0, "description": "snapshot by step (with pick nearest or floor)"},
        "time": {"type": "number", "description": "snapshot by simulated time"},
        "pick": {"type": "string", "enum": ["nearest", "floor", "linear"], "description": "how a step or time is matched (default nearest; linear interpolates in time)"}
    });
    for (k, v) in extra.as_object().into_iter().flatten() {
        p[k] = v.clone();
    }
    p
}

/// The project tools, in `tools/list` order.
pub(crate) fn tools() -> Vec<Tool> {
    vec![
        Tool {
            name: "project_info",
            description: "The project folder: manifest, counts of cases, meshes, designs, notes and runs (by state), and the problems validate finds.",
            access: Access::Read,
            schema: || obj(json!({}), &[]),
        },
        Tool {
            name: "list_runs",
            description: "Runs of the project, oldest first, with state, step, time and numeric metrics; run folders that cannot be read are listed as skipped with the reason. Filter by state or case; paged (offset, limit; next_offset when more).",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "state": state_schema(),
                        "case": {"type": "string", "description": "project-relative case path, e.g. cases/cavity.toml"},
                        "offset": {"type": "integer", "minimum": 0},
                        "limit": {"type": "integer", "minimum": 1, "maximum": 100}
                    }),
                    &[],
                )
            },
        },
        Tool {
            name: "run_status",
            description: "One run: its record (case, created, solver version, settings), status (state, step, time, reason, exit code), the last residual line and the last events.",
            access: Access::Read,
            schema: || obj(json!({"run": run_schema(), "events": {"type": "integer", "minimum": 0, "maximum": 50}}), &["run"]),
        },
        Tool {
            name: "read_metrics",
            description: "metrics.json (final report values) of one or more runs (at most 50).",
            access: Access::Read,
            schema: || obj(json!({"runs": {"type": "array", "items": {"type": "string"}}}), &["runs"]),
        },
        Tool {
            name: "read_residuals",
            description: "Residual and monitor series of a run (residuals.<equation>, monitors.<name>, and, for runs with adaptive pressure correctors, correctors = the count of the step's final outer iteration and corrector_cap = the estimates so far that ended at the cap) against the step, each decimated to at most max_points (default 200) keeping first, last and every bucket's minimum and maximum. A result over the size budget is written to runs/<id>/mcp/ and returned as a path.",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "run": run_schema(),
                        "names": {"type": "array", "items": {"type": "string"}, "description": "series to return (default all)"},
                        "max_points": {"type": "integer", "minimum": 2, "maximum": 2000},
                        "since_step": {"type": "integer", "minimum": 0}
                    }),
                    &["run"],
                )
            },
        },
        Tool {
            name: "field_summary",
            description: "Minimum, maximum and mean (cell-volume weighted for cell fields) of a field stored in a run's field store (runs/<id>/fields), at a step or time (nearest, floor or linear in time); default the last snapshot.",
            access: Access::Read,
            schema: || obj(snapshot_props(json!({})), &["run", "field"]),
        },
        Tool {
            name: "render_field",
            description: "PNG image of a stored cell field of a 2D case at a step or time (default the last snapshot), drawn by the CPU renderer of render_image. An image over the size budget is written to runs/<id>/renders/ and returned as a path.",
            access: Access::Read,
            schema: || {
                obj(
                    snapshot_props(json!({"width": {"type": "integer", "minimum": 64, "maximum": 4096}})),
                    &["run", "field"],
                )
            },
        },
        Tool {
            name: "derive_picture",
            description: "A derived picture of a stored snapshot of a run (default the last) as a GLB file in runs/<id>/derived/ (metres; POSITION, _CELL the cell of each vertex, _VALUE, _TRIANGLE): kind iso (the surface where a cell field equals level, marching tetrahedra; colour_by another field), streamlines (RK4 from seeds through the velocity ux, uy, uz, linear over tets), slice (the cells cut by an axis plane, a value per triangle; vectors adds each triangle's stored vector) or cut_surface (the Studio's picture: the boundary surface on the kept side of an axis plane, with vectors its arrows). Fields are the stored cell fields and speed. The same arguments give the same file, which is reused; rcfd post derive makes it without a project.",
            access: Access::Read,
            schema: || {
                let point = json!({"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3});
                obj(
                    json!({
                        "run": run_schema(),
                        "kind": {"type": "string", "enum": ["iso", "streamlines", "slice", "cut_surface"]},
                        "snapshot": {"type": "integer", "minimum": 0, "description": "snapshot index (or step or time, the nearest)"},
                        "step": {"type": "integer", "minimum": 0},
                        "time": {"type": "number"},
                        "field": {"type": "string", "description": "a stored cell field or speed (iso, slice; cut_surface colours by it)"},
                        "level": {"type": "number", "description": "iso: the value of the surface, inside the field's range"},
                        "colour_by": {"type": "string", "description": "iso: the field coloured on the surface (default the level)"},
                        "seeds": {"type": "object", "description": "streamlines: {rake: {p0, p1, n}}, {points: [[x, y, z], ...]} or {patch: name, n}; at most 1000 seeds", "properties": {
                            "rake": {"type": "object", "properties": {"p0": point.clone(), "p1": point.clone(), "n": {"type": "integer", "minimum": 1}}},
                            "points": {"type": "array", "items": point},
                            "patch": {"type": "string"},
                            "n": {"type": "integer", "minimum": 1}}},
                        "direction": {"type": "string", "enum": ["forward", "backward", "both"]},
                        "max_steps": {"type": "integer", "minimum": 1, "maximum": 10000, "description": "streamlines: steps per line (default 2000)"},
                        "max_length": {"type": "number", "description": "streamlines: arc length per line, m (default 4 x the bounding box diagonal)"},
                        "min_speed": {"type": "number", "description": "streamlines: a line stops below this speed (default 1e-9 x the largest)"},
                        "step_fraction": {"type": "number", "description": "streamlines: the RK4 step as a part of the cell length (default 0.25)"},
                        "axis": {"type": "string", "enum": ["x", "y", "z"], "description": "slice, cut_surface: the plane's normal axis"},
                        "at": {"type": "number", "description": "slice, cut_surface: the plane's coordinate, m"},
                        "keep": {"type": "string", "enum": ["below", "above"], "description": "cut_surface: the side kept (default below)"},
                        "vectors": {"type": "boolean", "description": "slice, cut_surface: add the vectors (arrows for cut_surface)"}
                    }),
                    &["run", "kind"],
                )
            },
        },
        Tool {
            name: "compare_runs",
            description: "Metrics of 2 to 10 runs side by side with the differences to the first run, and each run's state and residual history length.",
            access: Access::Read,
            schema: || obj(json!({"runs": {"type": "array", "items": {"type": "string"}}}), &["runs"]),
        },
        Tool {
            name: "list_changes",
            description: "Project-relative paths created, changed or deleted since a change token. Call without since to get the current token; .rcfd/ is not watched.",
            access: Access::Read,
            schema: || obj(json!({"since": {"type": "integer", "minimum": 0}}), &[]),
        },
        Tool {
            name: "read_feed",
            description: "The project's change feed: who changed what and why. Each entry is a line of the project journal (an edit with its actor, command, changed settings with old and new values, and reason; a case created, a mesh imported, a run submitted, paused, resumed or cancelled), a run's state change, warning or stop, or a file changed outside the workspace (external, path only). Call without since to get the current cursor; with since, the entries numbered after it, oldest first (limit, default 50; next to continue).",
            access: Access::Read,
            schema: || {
                obj(
                    json!({"since": {"type": "integer", "minimum": 0}, "limit": {"type": "integer", "minimum": 1, "maximum": 200},
                        "from_seq": {"type": "integer", "minimum": 1, "description": "instead of since: replay the project journal from this seq on (1 for all of it), also what happened before this server started; entries carry no n; next_seq continues, and since = cursor continues live"}}),
                    &[],
                )
            },
        },
        Tool {
            name: "read_project_file",
            description: "Text of a project file (a case, mesh recipe or note) with the hash of the whole file, which is the base_hash for edit_case and write_note. Read in pages of at most 32000 bytes (offset, limit; next_offset when more).",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "path": {"type": "string", "description": "project-relative path"},
                        "offset": {"type": "integer", "minimum": 0},
                        "limit": {"type": "integer", "minimum": 1, "maximum": 32000}
                    }),
                    &["path"],
                )
            },
        },
        Tool {
            name: "hash_project_file",
            description: "The hash of a project file or folder, by the rule of run.json mesh_hash: a file is fnv64 of its bytes; a folder (an OpenFOAM mesh) is fnv64 over the sorted lines <relative path>\\0<file hash>\\n of every file below it. Symbolic links are refused; at most 4 GiB and 100000 files (error 1003 names the limit). Compare with run.json mesh_hash to see whether a run's mesh changed since.",
            access: Access::Read,
            schema: || obj(json!({"path": {"type": "string", "description": "project-relative file or folder"}}), &["path"]),
        },
        Tool {
            name: "edit_case",
            description: "Set dotted settings (e.g. physics.nu, solver.max_iterations) in a .toml or .json case file. The edited case is validated as set_setting does; the file is replaced atomically only if valid and only if it still has base_hash (else error 1200 with the current hash). The changed lines are edited in place (comments kept) when possible. dry_run validates without writing.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "path": {"type": "string", "description": "project-relative case file (.toml or .json)"},
                        "base_hash": {"type": "string", "description": "hash from read_project_file"},
                        "set": {"type": "object", "description": "{dotted setting path: value}"},
                        "dry_run": {"type": "boolean"},
                        "reason": reason_schema()
                    }),
                    &["path", "base_hash", "set"],
                )
            },
        },
        Tool {
            name: "write_note",
            description: "Create or replace a text file under notes/. Without base_hash the file must not exist yet; with it the file is replaced only if it still has that hash (else error 1200 with the current hash).",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "path": {"type": "string", "description": "project-relative path under notes/"},
                        "text": {"type": "string"},
                        "base_hash": {"type": "string"},
                        "reason": reason_schema()
                    }),
                    &["path", "text"],
                )
            },
        },
        Tool {
            name: "new_case",
            description: "Create a new case file cases/<name>.toml (or .json) in the project from exactly one source: a shipped example (byte for byte, with the data files it reads), a built-in template, TOML text, a settings object (written as JSON) or a copy of a project case. The case is validated before anything is written and no file is ever replaced. Returns its path and hash (the base_hash for edit_case).",
            access: Access::WriteFiles,
            schema: || {
                let mut s = new_case_schema();
                s["properties"]["reason"] = reason_schema();
                s
            },
        },
        Tool {
            name: "check_case_mesh",
            description: "Build a project case's mesh as its settings describe it (a generator, or mesh.file with mesh.scale and mesh.transform) and return the quality report of rcfd check-mesh and the boundary patches, whose names boundaries.* must use. The mesh file must be in the project folder. Change mesh settings with edit_case, which checks the edited mesh too.",
            access: Access::Read,
            schema: || obj(json!({"case": case_schema()}), &["case"]),
        },
        Tool {
            name: "preview_mesh",
            description: "PNG image of a project case's mesh coloured by a cell-quality measure (default non_orthogonality, the largest of the cell's faces, degrees), drawn by the CPU renderer of render_field: the cells cut by a plane, by default the middle of the thinnest direction (a 2D case face on). Colours run from the ideal value up to the largest value. An image over the size budget is drawn narrower.",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "case": case_schema(),
                        "measure": {"type": "string", "enum": rcfd_workspace::meshes::MEASURES},
                        "width": {"type": "integer", "minimum": 64, "maximum": 4096},
                        "axis": {"type": "string", "enum": ["x", "y", "z"], "description": "normal of the drawn plane"},
                        "slice": {"type": "number", "description": "coordinate of the plane along axis (default the middle)"}
                    }),
                    &["case"],
                )
            },
        },
        Tool {
            name: "import_mesh",
            description: "Bring a mesh that is in the project folder into meshes/: a Gmsh or Fluent .msh/.cas file, or an OpenFOAM polyMesh folder. It is read with the solver's readers first (cells, faces, patches, zones and bounds are returned), then copied to meshes/<name> without replacing anything. Point a case at it with edit_case: mesh.source = \"file\" and mesh.file = the returned mesh_file.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "path": {"type": "string", "description": "project-relative mesh file or OpenFOAM folder"},
                        "name": {"type": "string", "description": "name in meshes/ (default the source's name; a file keeps its extension)"},
                        // ADR 0990 D8 (F-1024): recorded in the sidecar meshes/<name>.import.json; mesh.scale is not set from it
                        "length_unit": {"type": "string", "enum": ["m", "cm", "mm", "in", "unknown"], "description": "length unit of the mesh file's coordinates, recorded with the import warnings and the region inventory in meshes/<name>.import.json (default unknown); mesh.scale is not set from it"},
                        "reason": reason_schema()
                    }),
                    &["path"],
                )
            },
        },
        // ADR 0988 (F-1088) D9: a mesh built by a named family into meshes/, right after import_mesh (amendment 2)
        Tool {
            name: "build_mesh",
            description: "Build a mesh into meshes/ by a named build family: runs the family's build code (today's generator, unchanged) with params and writes meshes/<name>.rcfdmesh (the native mesh file: the mesh, its regions, the provided structures and the recipe) and meshes/<name>.recipe.json ({form: 1, steps: [{kind: \"build\", family, params: {p: {value, default}} with every default filled in, rcfd_version}]}); one journal line. Families: cavity_2d (params nx, ny, lx, ly). Family surface makes a volume mesh from a closed STL, OBJ or glTF file of the project (params file, unit of the file, size = longest edge in m): each named region becomes a patch; an open surface is refused by place. Never replaces a file: an existing name is refused (1004). An unknown family, an unknown parameter or a value the generator refuses is refused (error 1003, data.diagnostics with the place in the arguments as a JSON pointer, the valid names and the generator's own message) and nothing is written. Returns the patches, zones and sets as import_mesh lists them, the provided structures and mesh_file, the value a case under cases/ names as mesh.file (with mesh.source = \"file\"). With verify = true (name only): rebuilds the file from its recipe and reports whether the bytes are equal; writes nothing.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "family": {"type": "string", "description": "the build family: cavity_2d"},
                        "params": {"type": "object", "description": "the family's parameters (cavity_2d: nx, ny, lx, ly); any left out takes its default"},
                        "name": {"type": "string", "description": "the mesh's name in meshes/, without extension"},
                        "verify": {"type": "boolean", "description": "rebuild meshes/<name>.rcfdmesh from its recipe and compare the bytes (give name only)"},
                        "reason": reason_schema()
                    }),
                    &["name"],
                )
            },
        },
        // ADR 0989 (F-1026) D6: the catalogue of every feature of the registry (ADR 1055), right after build_mesh (ADR 0995)
        Tool {
            name: "list_features",
            description: "Read-only catalogue of every feature of the feature registry (F-1108), with or without a region to attach to, built from the registry, the case schemas and a table of mesh needs: for each feature its name, case (flow or solid), case_path, switch {path, off, on, variant}, attachments [{path, region_kinds}] (cell_zone, patch, face_zone, node_set, element_set, surface_set), mesh_needs [{need, property, limit, checked_by}] (mrf: a cell zone whose boundary is a surface of revolution; sliding: an interface pair; the periodic pairs; boundaries: which patch kinds need an entry, also as patch_kinds), variants [{path, values}] (the schema's enumerations of its switch and settings), validation {status, items} (the roadmap status and the items that state it), default (the schema's default of the switch key, or absent or empty) and conflicts [{id, when, enforced_by}] (the registry's conflicts of the feature). The first page (offset 0, unless case is solid) also gives motions (kinds and DOFs), connectors (types with their parameters) and techniques (the motions each takes and the regions it needs), each with its validation. Filter by case; paged (offset, limit; next_offset when more). Nothing is read from or written to the project.",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "case": {"type": "string", "enum": ["flow", "solid"], "description": "only the features of this case kind"},
                        "offset": {"type": "integer", "minimum": 0},
                        "limit": {"type": "integer", "minimum": 1, "maximum": rcfd_api::feature_catalogue::MAX_LIMIT, "description": "features per page (default 100); a page also stops under the size budget"}
                    }),
                    &[],
                )
            },
        },
        Tool {
            name: "list_meshes",
            description: "Meshes under meshes/ (files, and OpenFOAM folders as one entry) with their size and the project cases whose mesh.file names each one; also case mesh files that are not in meshes/ and cases that could not be read. Paged (offset, limit; next_offset when more).",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "offset": {"type": "integer", "minimum": 0},
                        "limit": {"type": "integer", "minimum": 1, "maximum": 100}
                    }),
                    &[],
                )
            },
        },
        Tool {
            name: "inspect_mesh",
            description: "Read-only inventory of the regions of a mesh: a project case's mesh (as check_case_mesh builds it) or a mesh under meshes/ (a Gmsh or Fluent file, or an OpenFOAM folder). Every cell zone, patch and face zone with its kind, name, integer tag where the format has one, dimension, counts, volume or area, centroid, bounding box, the normal of a planar face set, the radial and axial extent and the surface-of-revolution measure about axis and origin (the measure of the MRF check: the largest |(a x r).S|/(|r_perp||S|) over its faces; a cell zone over the faces it shares with other cells or the boundary), the zones a patch bounds, zone-to-zone interfaces, and suggested roles, each with its rule and evidence. roles gives each region's role per physics, derived from the features that name it; a solid case (a file with materials) is taken too, its sets as regions. Suggestions are never applied: a role is set by naming the region in the case (boundaries.*, sources.*.zone). Nothing is written. Paged (offset, limit; next_offset when more).",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "case": case_schema(),
                        "path": {"type": "string", "description": "project-relative mesh under meshes/: a .msh or .cas file, or an OpenFOAM folder (give case or path, not both)"},
                        "axis": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": "axis of the radial extent and the revolution measure (default [0, 0, 1])"},
                        "origin": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": "a point on that axis (default [0, 0, 0])"},
                        "offset": {"type": "integer", "minimum": 0},
                        "limit": {"type": "integer", "minimum": 1, "maximum": rcfd_workspace::inventory::MAX_LIMIT, "description": "regions per page (default 100); a page also stops under the size budget"},
                        "shape": {"type": "object", "description": "walls, draft, volume of a closed surface instead (docs/mcp-tools.md)"}
                    }),
                    &[],
                )
            },
        },
        // ADR 0946 (F-1027) D8: one step appended to a mesh recipe, right after inspect_mesh
        Tool {
            name: "define_region",
            description: "Define a region on a mesh of meshes/ without editing the mesh file: append one step to the mesh recipe meshes/<name>.recipe.json (created over the mesh named by source when it does not exist; give base_hash, the recipe's hash from read_project_file, when it does). A step is {kind: \"cell_zone\", name, select} with select.by cylinder {origin, axis, radius, axial [h0, h1]}, radius_band {origin, axis, r_min, r_max}, box {min, max} or union {zones}, tested on cell centres, or {kind: \"patch_split\", name, patch, select} with select.by radius_band, plane_side {point, normal} or adjacent_zone {zone}, which moves the faces of patch it takes into the new patch name (origin default [0, 0, 0], axis [0, 0, 1]). The recipe is built before it is written: a selector that takes nothing, a name already used by a patch or zone, or any other error is refused (error 1003, data.diagnostics with the place in the recipe as a JSON pointer) and nothing is written. Returns the recipe's path and hashes, the step count and the new region's inventory entry (as inspect_mesh lists it); one journal line. Point a case at the recipe with edit_case: mesh.source = \"file\", mesh.file = the recipe.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "recipe": {"type": "string", "description": "project-relative recipe, meshes/<name>.recipe.json"},
                        "step": {"type": "object", "description": "the step to append: {kind, name, select} or {kind, name, patch, select}"},
                        "source": {"type": "string", "description": "project-relative mesh under meshes/ (a .msh, .cas or .rcfdmesh file or an OpenFOAM folder): required when the recipe does not exist yet"},
                        "base_hash": {"type": "string", "description": "the recipe's hash as read (required when it exists)"},
                        "reason": reason_schema()
                    }),
                    &["recipe", "step"],
                )
            },
        },
        Tool {
            name: "runner_config",
            description: "The run service's budgets: .rcfd/runner-config.json (exists, hash: the base_hash for set_runner_config, values, problem: why the runner would refuse the file), the runner's defaults on this machine, and in_use: the values the runner running now started with. The runner reads the file when it starts (applies: next_start).",
            access: Access::Read,
            schema: || obj(json!({}), &[]),
        },
        Tool {
            name: "set_runner_config",
            description: "Change the run service's budgets in .rcfd/runner-config.json (max_runs, cpu_threads, mem_budget_mb, mem_base_mb, mem_kb_per_cell, poll_ms, adopt_probe_ms, cancel_grace_ms): a number sets a key, null removes it (the runner's default). Checked as the runner checks the file (error 1003 at the key) and written atomically only if the file still has base_hash (null: there is no file yet; else error 1200 with the current hash). A file the runner cannot read is replaced only with replace: true and every key given. Applies at the next runner start; the runner is not restarted. Returns the budgets as runner_config does.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "set": {"type": "object", "description": "{key: number, or null for the runner's default}"},
                        "base_hash": {"type": ["string", "null"], "description": "hash from runner_config; null when there is no file"},
                        "replace": {"type": "boolean", "description": "write exactly set (every key) over a file the runner cannot read"},
                        "reason": reason_schema()
                    }),
                    &["set", "base_hash"],
                )
            },
        },
        Tool {
            name: "case_facts",
            description: "What a project case's time step depends on, without running it (ADR 0737): the kind of run, solver.dt and solver.end_time (and whether the file sets them), its own step control, cells, 2D, bounds, the thinnest and thickest cell (h_min, h_max, m), the fastest speed at the start (u0, m/s, and where), the pressure correctors; run_time: the plan of a run with the run_time settings of start_run (default: automatic step at Courant 0.5, adaptive correctors), its --set entries, first step, step and Courant estimates and a warning above Courant 2; memory: the runner's estimate with the project's budgets. Error 1003 when the case does not build.",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "case": {"type": "string", "description": "project-relative case file"},
                        "run_time": run_time_schema()
                    }),
                    &["case"],
                )
            },
        },
        // ADR 1007 (F-1032) D10: read-only, right after case_facts
        Tool {
            name: "validate_case",
            description: "Validate a project case (flow or solid: a file with materials is a solid case) without running it or changing it (the result is kept with the case's revision). Returns kind, ok (no error-level diagnostic), counts {error, warning, info}, diagnostics [{code, severity, check, path, region, message, suggestion, line?}] and the resolved spec [{path, value, source}] with source file (written in the file), default (the schema's default) or derived (computed, such as a unit string converted to SI), paged (offset, limit; next_offset when more). Codes: VC100 the case schema, VC101 the case's semantic checks, VC110 the mesh build, VC120 the simulation set-up (as rcfd validate), the F-240 rule ids (SVnnn, MT101, with fix), VS100 and VS110 the solid case read and build (as solid_check); and the regions against the mesh: VC200 a name the mesh does not have and VC220 a region of another kind (each with valid, valid_total and nearest: the three nearest valid names by edit distance), VC210 a region no feature names (info), VC230 a cyclic (periodic or interface) pair that does not overlap; and the topology of the mesh: MG002 a named region or patch with no members, MG003 a face-connected cell component that no pair joins to the rest and that has no pressure reference of its own (cells, bbox), MG004 an element set of shell_sections whose shell normals disagree (misoriented_edges, the first five edges), MG005 an element set whose skin is not a closed manifold (free_edges, nonmanifold_edges, open_loops), MG006 duplicated nodes (warning; count, pairs), MG007 a mesh read that fails Mesh::validate (count of the faulty cells, cells_total, first_cells); and VC260 a region with two roles in one physics (roles, paths). Every region of the mesh has its roles per physics on its node of setup_graph. On regions that are excluded, load-only or rigid: VC261 a pair or coupling with an excluded side, VC262 a cyclic pair on a part that an exclusion cuts off, VC263 a rigid region with no deformable neighbour that nothing holds, VC264 a motion's inertia from elements that are excluded or load-only (a warning where others are left), VC265 a boundary condition or source on an excluded region; and CP007 a solid case whose axis or origin differs from that of the flow run's motion it takes its speed history from. On motions: MO004 a region that is not in the mesh, MO005 an axis that misses its region, MO101 a solved motion without a wet wall, MO102 a motion that nothing moves, MO104 a driven rotation that nothing resists (warnings), MO201 a loop of springs without a damper (info). On the time step (warnings, with dt_limit): TS101 a mesh that turns more than 5 degrees a step, TS102 a spring and TS103 a coupled or solid mode with fewer than 20 steps per period, TS104 an explicit coupling below the inertia that the fluid needs at this step, TS105 a sliding pair too fast for two pressure correctors. The region references are the attachment paths of list_features. setup_graph gives the set-up as a graph: nodes (regions, motions, DOFs, connectors, techniques, pairs, coupling surfaces, linked solid cases) and edges (moves, drives, loads, joins, couples).",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "case": case_schema(),
                        "offset": {"type": "integer", "minimum": 0},
                        "limit": {"type": "integer", "minimum": 1, "maximum": rcfd_api::validate_case::MAX_LIMIT, "description": "spec entries per page (default 200); a page also stops under the size budget"}
                    }),
                    &["case"],
                )
            },
        },
        Tool {
            name: "refine_case_mesh",
            description: "Refine x2 (ADR 0737): double every cell count of the case's generator mesh (mesh.nx, mesh.ny, mesh.nz and the second block's _right counts), written through edit_case's rule (only if the file still has base_hash, else error 1200; comments kept). For a case on a mesh build_mesh wrote (ADR 1343), build the mesh again from its recipe with every count doubled, as meshes/<name>_x2.rcfdmesh with its recipe, and set mesh.file to it. Refused with the reason, nothing written: 1009 for any other mesh file; 1004 for a generator counted by other settings (axial_fan_sector) and a count over its maximum. Returns the edits (for a built mesh also counts and mesh), cells before and after, the runner's memory estimate after, and edit_case's result.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "case": {"type": "string", "description": "project-relative case file"},
                        "factor": {"type": "integer", "enum": [2], "description": "only 2"},
                        "base_hash": {"type": "string", "description": "hash from read_project_file"},
                        "reason": reason_schema()
                    }),
                    &["case", "factor", "base_hash"],
                )
            },
        },
        // ADR 1360 (F-1115) D1, amendment 5: a registry feature switched on or off, right after refine_case_mesh
        Tool {
            name: "set_feature",
            description: "Switch a feature of the registry on or off in a project case (.toml or .json; flow, or a solid .toml) and attach it to named regions. list_features gives the features, their switch, attachment paths with region kinds, and settings. On writes the switch, the attachment keys and params; a feature that is one of several models or a table needs its value or settings in params. regions is a list of region names, or {attachment path: name or list} for a feature with several attachments; {name} in a path stands for the entry, one per region, named after it (write a name in its place to choose it). Off gives back the file as it was before the feature was switched on when nothing else changed since (restored: true), else writes the registry's off value or removes the feature's tables. A region the mesh lacks or has as another kind is refused (error 1003) with the valid names and the nearest three, and so is a case that is not valid after the edit: nothing is written. Written by edit_case's rule: the file's own lines, one journal line, one revision, error 1200 when base_hash is given and the file changed. Returns the feature's resolved state (on, switch, regions, settings) and the validate_case diagnostics of its requirements, conflicts and regions; counts is of the whole case.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "case": {"type": "string", "description": "project-relative case file"},
                        "feature": {"type": "string", "description": "a feature name of list_features"},
                        "enabled": {"type": "boolean", "description": "true switches it on, false off"},
                        "regions": {"type": ["array", "object"], "description": "region names, or {attachment path: name or list of names} (only with enabled: true)"},
                        "params": {"type": "object", "description": "{dotted setting path: value} of the feature's own settings; {name} in a path stands for each entry made from regions (only with enabled: true)"},
                        "base_hash": {"type": "string", "description": "hash from read_project_file; without it the file as this call reads it"},
                        "dry_run": {"type": "boolean", "description": "check and reply without writing"},
                        "reason": reason_schema()
                    }),
                    &["case", "feature", "enabled"],
                )
            },
        },
        // ADR 1555 (F-1102) D1: a generator case on a built mesh file, right after set_feature
        Tool {
            name: "migrate_case",
            description: "Translate a project case whose mesh comes from a generator (mesh.source = \"generator\"; a flow case, .toml or .json, or a solid .toml) into a new case on a built mesh file. Builds the mesh as build_mesh does and writes three new files: meshes/<name>.rcfdmesh, meshes/<name>.recipe.json with the generator's settings, and the new case <name> beside the old one with mesh.source = \"file\" and mesh.file; the generator's keys are cut out, every other key and every comment stays byte for byte. The old case is not changed and no file is replaced (1004). Before anything is written the new case is read with the built mesh and the mesh compared with the generator's, bit for bit. A generator whose built mesh is not yet proven equal is refused with the roadmap item that enables it (annulus_3d_cylindrical_interface and annulus_3d_sector_cylindrical_interface: F-1093). An error has data.diagnostics [{path, message}]; nothing is written then. Returns case, hash, from, family, mesh, recipe, mesh_file, removed (the keys), files and the mesh's counts.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "case": {"type": "string", "description": "project-relative case file"},
                        "name": {"type": "string", "description": "the name of the new case and mesh, without extension (default: the case's name with -built)"},
                        "reason": reason_schema()
                    }),
                    &["case"],
                )
            },
        },
        Tool {
            name: "list_sites",
            description: "The run sites of the user's sites file (ADR 0739): name, kind, host, engine and work folders, budgets, whether MCP clients may name the site (assistant) and whether the user confirmed it. start_run with site queues a run on one with assistant true. Nothing is started and nothing is sent.",
            access: Access::Read,
            schema: || obj(json!({}), &[]),
        },
        Tool {
            name: "start_run",
            description: "Queue a run of a project case with the project's run service and start the service if none is alive. set holds rcfd run --set overrides (path=value). Returns the run id.",
            access: Access::Execute,
            schema: || {
                obj(
                    json!({
                        "new_case": {"description": "instead of case: a new case made first, with the arguments of new_case, then run", "type": "object", "properties": new_case_schema()["properties"], "required": ["name"], "additionalProperties": false},
                        "store": {"type": "string", "enum": ["plan", "none"], "description": "plan: the Studio's start plan stores the run's fields (about 100 snapshots, f32) unless the case or set gives the store; none: only what the case asks for. Default plan; none is the way back to a run that stores only what its case asks for"},
                        "reason": reason_schema(),
                        "case": {"type": "string", "description": "project-relative case file"},
                        "set": {"type": "array", "items": {"type": "string"}, "description": "overrides path=value, in order"},
                        "priority": {"type": "integer"},
                        "threads": {"type": "integer", "minimum": 1, "maximum": 256},
                        "mem_mb": {"type": "integer", "minimum": 1},
                        "validation": {"type": "boolean", "description": "true: the reply gains validation {revision, errors, warnings}, the check of the case revision started (the check itself always runs: a revision with an error-level diagnostic is refused with 1003 and nothing is queued)"},
                        "run_time": run_time_schema(),
                        "dry_run": {"type": "boolean", "description": "return what the call would do (case, set, store and run-time plans, the check, memory, whether a runner would start) and write nothing (ADR 0737)"},
                        "continue_from": {"type": "string", "description": "a run id of this project: the run starts from that ended run's output/restart.rcfd"},
                        "max_steps": {"type": "integer", "minimum": 1, "description": "at most this many steps"},
                        "from_run": {"type": "string", "description": "instead of case or new_case: rerun that run id from its case.snapshot with its run.json settings (priority, threads and mem_mb given override them); the new run.json has rerun_of"},
                        "site": {"type": "string", "description": "a site of list_sites with assistant true: the run goes there (its inputs are uploaded, its folder here is kept up to date from the site); any other site is refused before anything is sent"}
                    }),
                    &[],
                )
            },
        },
        Tool {
            name: "pause_run",
            description: "Hold a run: a queued run is not launched, a running one stops between two steps.",
            access: Access::Execute,
            schema: || obj(json!({"run": run_schema(), "reason": reason_schema()}), &["run"]),
        },
        Tool {
            name: "resume_run",
            description: "Release a held run.",
            access: Access::Execute,
            schema: || obj(json!({"run": run_schema(), "reason": reason_schema()}), &["run"]),
        },
        Tool {
            name: "cancel_run",
            description: "Cancel a run; a running solver stops cleanly and writes its results.",
            access: Access::Execute,
            schema: || obj(json!({"run": run_schema(), "reason": reason_schema()}), &["run"]),
        },
        Tool {
            name: "wait_run",
            description: "Wait until a run's state differs from from (default: its state now) or the run is finished, failed or cancelled, for at most timeout_s seconds (default 30, at most 60). Call again to keep waiting.",
            access: Access::Read,
            schema: || {
                obj(
                    json!({"run": run_schema(), "timeout_s": {"type": "number", "minimum": 0.0, "maximum": MAX_WAIT_S}, "from": state_schema()}),
                    &["run"],
                )
            },
        },
        // ADR 1533 (F-1421): named windows, each with one scene; before the trash, since tests on main fix the end of the list
        Tool {
            name: "open_window",
            description: "Open a named window of the Studio with a scene: named objects in one 3D picture. A new window needs scene; a closed one comes back with its scene and camera without it; an open one is reused, and a scene given takes the place of its scene. At most four windows are open at a time (1004 names them). scene is {version: 1, run: a run that stores fields, objects: {<name>: object, 1 to 16}, camera?}. An object is {show, run?: its own run in place of the scene's, field?: what colours it, range?: [low, high], opacity?: above 0 to 1} with, by show: surface {patch?: one patch, default the whole outer surface; without field a plain body}, cut {field, axis: x, y or z, at: the plane's coordinate (m)}, iso {of: the field, level: its value, field?: another field for the colour}, streamlines {seeds?: 1 to 1000, default 10; coloured by speed}. camera is {frame?: [object names], default all, from?: the side the eye is on: three-quarter (default), x, -x, y, -y, z, -z, above, below, upstream, downstream, upstream-above, downstream-above} or {eye: [x, y, z], target: [x, y, z], up?}; the engine works it out and returns it as view. The last stored snapshot is shown. In place of run, mesh: a mesh file of the project or a case shows the mesh itself, surface and cut coloured by patch, non_orthogonality, skewness or aspect_ratio; the window follows the mesh while it is made and then a run on it. edges: true on a surface or cut draws the cells' edges. To watch a run while it computes, scene is {version: 1, chart: {of: progress, run, watch?: [1 to 8 names of watched values]}}: its residuals and watched values as live curves, with the state, the time so far and the time left; list_windows returns the same in words (chart.says, chart.unusual). A wrong scene is refused (1003) with every key, the reason and what is possible in data.errors, and nothing changes. With no Studio open, error 1002 says so.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "window": window_schema(),
                        "scene": {"type": "object", "description": "the scene (version 1)"},
                        "place": place_schema(),
                        "reason": reason_schema()
                    }),
                    &["window"],
                )
            },
        },
        Tool {
            name: "change_scene",
            description: "Change one named part of a window's scene and nothing else: object with set (the keys to change, merged into the object; null takes a key away; a new name with all its keys adds an object) or remove: true, or camera (as open_window takes it), or place. The other objects stay as they are, and the camera stays where it is unless camera is given, so set {run, field} on one object goes from flow to stress on the same picture (patch: null when the other run has no such patch). A new field without a range drops the old range. Works on a closed window too. Returns the keys that changed. A wrong value is refused (1003) with its key and what is possible, and nothing changes.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "window": window_schema(),
                        "object": {"type": "string", "description": "the object's name"},
                        "set": {"type": "object", "description": "the object's keys to change; null takes one away"},
                        "remove": {"type": "boolean", "description": "take the object out of the scene"},
                        "camera": {"type": "object", "description": "{frame?, from?} or {eye, target, up?}"},
                        "place": place_schema(),
                        "reason": reason_schema()
                    }),
                    &["window"],
                )
            },
        },
        Tool {
            name: "close_window",
            description: "Close a named window of the Studio. Its scene and camera are kept: open_window with the name alone brings it back. Refused (1004) for a window that the person has pinned; only the person takes the pin off.",
            access: Access::WriteFiles,
            schema: || obj(json!({"window": window_schema(), "reason": reason_schema()}), &["window"]),
        },
        Tool {
            name: "list_windows",
            description: "The named windows of the project, open and closed: each one's place, whether it is pinned, its scene as asked, the camera the engine worked out (view) and what is drawn of each object (draw: run, snapshot, field, unit, range, box); how many are open, the limit, and how many Studios have the project open.",
            access: Access::Read,
            schema: || obj(json!({}), &[]),
        },
        // ADR 1543 (F-1422): probes in a window's scene, and the values at places
        Tool {
            name: "place_probe",
            description: "Put a named probe into the scene of a window: the Studio marks its place in the picture with its name, value and unit, and while the run computes the value follows by itself. The place is at: [x, y, z] in metres, or a patch with side (the face furthest to that side: upstream is the leading edge, downstream the trailing edge; the sides are those of a scene's camera) or with near: [x, y, z] (the face nearest to it). field is a stored field or speed; run is the scene's unless given. The value is the stored value of the cell that holds the place. A place outside the mesh is refused (1003) with the nearest place inside in data.errors[0].possible. The name of a probe that is there changes only the keys given; remove: true takes it away. monitor: true also writes it as a report into the run's case (edit_case), so that the next run records it at every step. curve: a window's name opens that window beside this one with the values over time of all probes of the scene, one plot for each field. At most 16 probes for a window.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "window": window_schema(),
                        "probe": {"type": "string", "maxLength": rcfd_workspace::windows::MAX_NAME, "description": "the probe's name: letters, digits, '_' and '-'"},
                        "at": point_schema("the place, metres"),
                        "patch": {"type": "string", "description": "a patch of the run's mesh, with side or near"},
                        "side": {"type": "string", "enum": rcfd_workspace::windows::SIDES, "description": "the face of the patch furthest to this side"},
                        "near": point_schema("the face of the patch nearest to this place, metres"),
                        "field": {"type": "string", "description": "the field it reads; required for a new probe"},
                        "run": run_schema(),
                        "monitor": {"type": "boolean", "description": "also a report of the run's case"},
                        "curve": window_schema(),
                        "remove": {"type": "boolean", "description": "take the probe away"},
                        "reason": reason_schema()
                    }),
                    &["window", "probe"],
                )
            },
        },
        Tool {
            name: "sample_field",
            description: "The stored values of a field of a run at places (points, at most 200) or along a line ({from, to, n}): for each the value, the cell that holds it and, on a line, the distance s; with the unit, the snapshot, its step and time, and the run's state. The value is the cell's stored value, not interpolated. A place outside the mesh has cell and value null and the nearest place inside. Default the last snapshot; else snapshot (index), step or time (the nearest). With window instead of run, field and place: the probes of that window (place_probe) by name. history: true adds the values at every snapshot up to that one, thinned to max_points for each place (least and greatest kept). line with mean: \"plane\" gives for each place the section square to the line, {patch: name} as line a whole patch: area, area and mass weighted mean, rms, least, greatest, flow out and back. windows names those that show the reading, with reason (a few plain words why); none open: [].",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "run": run_schema(),
                        "field": {"type": "string", "description": "a stored field of the cells, or speed"},
                        "points": {"type": "array", "items": point_schema("metres"), "description": "the places"},
                        "line": {"type": "object", "description": "{from: [x, y, z], to: [x, y, z], n: 2 to 200}, metres"},
                        "snapshot": {"type": "integer", "minimum": 0, "description": "snapshot by index"},
                        "step": {"type": "integer", "minimum": 0, "description": "snapshot by step (nearest)"},
                        "time": {"type": "number", "description": "snapshot by simulated time (nearest)"},
                        "window": window_schema(),
                        "history": {"type": "boolean", "description": "also the values over time, at most 16 places"},
                        "max_points": {"type": "integer", "minimum": 4, "maximum": rcfd_workspace::windows::probes::MAX_HISTORY},
                        "reason": {"type": "string"}
                    }),
                    &[],
                )
            },
        },
        // ADR 1552 (F-1423): the clock of the windows, and who holds which control
        Tool {
            name: "seek",
            description: "Move all open Studio windows to one stored moment, or one window to a place. A moment (to): time (s), step, snapshot (index), event first or last, or monitor with extreme max or min (the snapshot nearest to the largest or smallest recorded value; the answer has that value). Only stored snapshots are shown: between two of them the nearest is, and the answer names both (stored: false, asked, between). A place (to, with window): object, probe, at [x, y, z], or field with extreme, maybe on one surface object: it is marked with its value and the camera turns to it. The person always comes first: while they hold the clock, the selection or the camera, that control is not moved (1004, data.held_by) and nothing is written; give request, their own new words, only when they have just asked for this.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "to": {"type": "object", "description": "{time | step | snapshot | event | monitor and extreme} or {object | probe | at | field and extreme}"},
                        "window": window_schema(),
                        "run": run_schema(),
                        "request": request_schema(),
                        "reason": reason_schema()
                    }),
                    &["to"],
                )
            },
        },
        Tool {
            name: "play",
            description: "The clock of all open Studio windows: do play (default) replays the stored snapshots, all windows at the same one; pause stops where it stands; live follows the newest snapshot of a run that computes. from and to are moments as in seek (default: from where it stands, to the end), seconds the time the whole range takes or speed the snapshots a second (default 10 s), loop goes round. A replay that is faster than the windows can read leaves snapshots out. Refused (1004, data.held_by) while the person holds the clock, unless request has their own new words.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "do": {"type": "string", "enum": ["play", "pause", "live"]},
                        "from": {"type": "object", "description": "the first moment, as to of seek"},
                        "to": {"type": "object", "description": "the last moment, as to of seek"},
                        "seconds": {"type": "number", "exclusiveMinimum": 0, "description": "how long the whole range takes"},
                        "speed": {"type": "number", "exclusiveMinimum": 0, "description": "snapshots a second"},
                        "loop": {"type": "boolean"},
                        "window": window_schema(),
                        "run": run_schema(),
                        "request": request_schema(),
                        "reason": reason_schema()
                    }),
                    &[],
                )
            },
        },
        Tool {
            name: "take_control",
            description: "Take back a control the person holds (camera or window of one window, clock, selection), because they have just asked for something that needs it: request is what they said, in their words, and the same words count once. Without such a request leave it with them and say that they hold it; Follow Claude in the window gives it back too. list_windows says under stage.held what is held.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "control": {"type": "string", "enum": rcfd_workspace::windows::stage::CONTROLS},
                        "window": window_schema(),
                        "request": request_schema(),
                        "reason": reason_schema()
                    }),
                    &["control", "request"],
                )
            },
        },
        // ADR 0736 P1 (F-829 E-829a): the project trash, after the F-275 list
        Tool {
            name: "list_trash",
            description: "The project trash (.rcfd/trash/), newest first: each item's token, kind (run, results or case), original path, parts, when and by which command it was trashed, the reason, the hash of a case file and its bytes; bytes is the whole trash. Paged (offset, limit; next_offset when more). Nothing empties the trash by itself.",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "offset": {"type": "integer", "minimum": 0},
                        "limit": {"type": "integer", "minimum": 1, "maximum": 100}
                    }),
                    &[],
                )
            },
        },
        Tool {
            name: "trash_run",
            description: "Move a finished, failed or cancelled run's folder runs/<id>/ whole to the project trash, from where restore_trash brings it back. Refused (1002) while the run is queued, running or paused, and (1003, data.runs) while a run that has not ended continues from it (continue_from). Returns the trash token.",
            access: Access::WriteFiles,
            schema: || obj(json!({"run": run_schema(), "reason": reason_schema()}), &["run"]),
        },
        Tool {
            name: "trash_results",
            description: "Move a finished, failed or cancelled run's stored fields (runs/<id>/fields/) and/or its output (runs/<id>/output/) to the project trash as one item; the run's record, status, events and residuals stay. Refused as trash_run, and (1202) when a part is absent. Returns the trash token.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "run": run_schema(),
                        "parts": {"type": "array", "items": {"type": "string", "enum": ["fields", "output"]}, "minItems": 1, "description": "what to move"},
                        "reason": reason_schema()
                    }),
                    &["run", "parts"],
                )
            },
        },
        Tool {
            name: "trash_case",
            description: "Move a case file under cases/ to the project trash, only if it still has base_hash (else error 1200 with the current hash), under its edit lock. Runs keep their own case.snapshot, so no run changes. Returns the trash token.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "path": case_schema(),
                        "base_hash": {"type": "string", "description": "hash from read_project_file"},
                        "reason": reason_schema()
                    }),
                    &["path", "base_hash"],
                )
            },
        },
        Tool {
            name: "restore_trash",
            description: "Move a trashed item back to its original path. Refused (1200, data.path) when something occupies that path now; then nothing moves.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "token": {"type": "string", "description": "trash token (t-<yyyymmddThhmmss>-<4 hex>, see list_trash)"},
                        "reason": reason_schema()
                    }),
                    &["token"],
                )
            },
        },
        Tool {
            name: "empty_trash",
            description: "Remove items of the project trash for good: the tokens given (each must be in the trash, else 1202 and nothing is removed), or every item; with older_than_days, only items trashed longer ago. Cannot be undone. Class delete: no allow-list includes it, so the client asks for every call.",
            access: Access::Delete,
            schema: || {
                obj(
                    json!({
                        "tokens": {"type": "array", "items": {"type": "string"}, "description": "trash tokens (default: every item)"},
                        "older_than_days": {"type": "number", "minimum": 0.0},
                        "reason": reason_schema()
                    }),
                    &[],
                )
            },
        },
        // ADR 0805 (F-976): Claude's canvas, after the trash tools
        Tool {
            name: "show_view",
            description: "Show a view in the Studio that has this project open (Claude's canvas). view is a view specification, in one of two forms: {version: 1, title?, layout?: {columns: 1-4}, panels: [1 to 8 panels]}, or {version: 1, run, title?, layout?} without panels, a view of a run that takes the layout of its case's category (the panels chosen for the category of the run's case). Each panel is {kind, title?} with, by kind: case {case: a file under cases/}, run {run}, field {run, field: a stored field, snapshot?: index, default the last} or field {case, field: a field the case stores, no snapshot} (the latest snapshot of the case's newest run), mesh {mesh: an entry of list_meshes} or mesh {case} (the mesh of a case under cases/), plot {run} (the residuals) or plot {case} (the residuals of the case's newest run), monitor {run, monitor: a name of the run's monitors.<name>} or monitor {case, monitor: a report of the case, reports.<name>} (followed in the case's newest run), table {runs: 1 to 10 run ids}, setting {case, setting: a dotted setting path of the case, as edit_case takes it} (its value, which read_view gives under settings), process {case} (the case's steps from its creation to its last result, which read_view gives as process; each step names the view of its state), picture {run, field: a stored field, snapshot?: index, default the last, picture: one of iso {level: a value inside the field's range}, slice {axis: x, y or z, at: the plane's coordinate}, cut_surface {axis?, at? (a cut plane, the two together), keep?: below or above, vectors?: true for arrows; a cut or vectors: true} or streamlines {axis?, seeds?: 1 to 1000}} (a derived picture of derive_picture, drawn by the Studio's field view), mesh_picture {mesh: an entry of list_meshes that reads as a mesh} (the picture of that mesh). Checked against the project first: an invalid view is refused (error 1003) with every key and reason in data.errors, and nothing changes. With no Studio open, error 1002 says so and nothing is written. Otherwise the view is written to .rcfd/views/current.json with one journal line (view_shown), which every open Studio reads from the change feed and shows with its own views; returns its id and how many Studios have the project open.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "view": {"type": "object", "description": "the view specification (version 1)"},
                        "reason": reason_schema()
                    }),
                    &["view"],
                )
            },
        },
        Tool {
            name: "read_view",
            description: "The view shown last in the Studio (show_view): its id, when and by whom it was shown, the reason, and the view specification; exists false when none was shown.",
            access: Access::Read,
            schema: || obj(json!({}), &[]),
        },
        // ADR 0823 (F-980): the view exported as one self-contained styled HTML page, last
        Tool {
            name: "export_view",
            description: "Write a view as one self-contained HTML page (no script, nothing fetched: the Studio's theme and styles inline, every picture inline SVG), with the values of the views it names and where each came from (the files read and their hashes, the engine version). view is a view specification as show_view takes it (a view {version: 1, run} is written as its category's layout); without view, the view shown last. out is the page's project-relative path exports/<name>.html (default exports/view-<id>.html). An invalid view or out is refused (error 1003) with every key and reason in data.errors, and nothing is written; no Studio need be open. Returns the page's id, path, hash and size in bytes; one journal line (view_exported).",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "view": {"type": "object", "description": "the view specification (version 1); default the view shown last"},
                        "out": {"type": "string", "description": "the page's path, exports/<name>.html"},
                        "reason": reason_schema()
                    }),
                    &[],
                )
            },
        },
    ]
}

/// Whether `name` can be the actor client of `--client`: 1 to 32 of `a-z`, `0-9`, `_` and `-`.
pub fn valid_client(name: &str) -> bool {
    (1..=32).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

/// The project tools' state: the project's workspace (its project, run service and change watcher).
pub struct ProjectTools {
    ws: Workspace,
}

impl std::fmt::Debug for ProjectTools {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProjectTools").field("root", &self.ws.root()).finish()
    }
}

impl ProjectTools {
    /// Open the project folder `dir` (a located error when it is not a project). Runs are started with the
    /// `rcfd-runner` next to the current executable or named by `RCFD_RUNNER_BIN`. Journal lines name the actor `mcp` of
    /// this process.
    pub fn open(dir: &Path) -> Result<Self, String> {
        Self::open_as(dir, MCP)
    }

    /// As [`ProjectTools::open`], with journal lines naming the actor `client` of this process instead of `mcp`
    /// (`rcfd-mcp --client <name>`, ADR 0801 Addendum 23: the Studio starts its own servers with `--client studio`, so
    /// the feed tells its writes from those of an MCP client such as Claude Code). `client` is 1 to 32 of `a-z`, `0-9`,
    /// `_` and `-`; anything else is refused with the reason.
    pub fn open_as(dir: &Path, client: &str) -> Result<Self, String> {
        if !valid_client(client) {
            return Err(format!(
                "--client {client:?}: a client name is 1 to 32 of a-z, 0-9, '_' and '-'"
            ));
        }
        Ok(ProjectTools {
            ws: Workspace::open(dir)?.with_actor(Actor::this_process(client)),
        })
    }

    /// Start runs with the runner executable `exe` instead.
    pub fn with_runner_exe(mut self, exe: impl Into<PathBuf>) -> Self {
        self.ws = self.ws.with_runner_exe(exe);
        self
    }

    /// The Studio program the window tools may start (`rcfd-mcp --studio`, ADR 1625 D5), or why it may not be started.
    pub fn with_studio(mut self, program: PathBuf) -> Result<Self, String> {
        self.ws = self.ws.with_studio(program)?;
        Ok(self)
    }

    /// The most cells of a mesh the project tools build (F-1365, ADR 1448 D3); none without this call.
    pub fn with_max_cells(mut self, max_cells: usize) -> Self {
        self.ws = self.ws.with_max_cells(max_cells);
        self
    }

    /// Only read the project (`rcfd-mcp --read-only`, ADR 1681 R1).
    pub fn with_read_only(mut self, read_only: bool) -> Self {
        self.ws = self.ws.with_read_only(read_only);
        self
    }

    /// Canonical project root.
    pub fn root(&self) -> &Path {
        self.ws.root()
    }

    /// The project's workspace.
    pub fn workspace(&self) -> &Workspace {
        &self.ws
    }

    /// `validate_case {case, offset?, limit?}` (ADR 1007 D10): the case file read through the project's path rule, its mesh
    /// and data files confined to the project; the case is not written. With `store`, the result is stored beside the
    /// case's revision when one is kept (ADR 1250 D3').
    fn validate_case(&self, args: &Value, store: bool) -> Result<Value, RpcError> {
        use rcfd_api::service::code::VALIDATION;
        use rcfd_project::records::hash_bytes;
        use rcfd_workspace::revisions;
        let err = |message: String| RpcError {
            code: VALIDATION,
            message,
            data: None,
        };
        let given = args.get("case").and_then(Value::as_str).unwrap_or_default();
        let path = self
            .ws
            .project()
            .resolve(given)
            .map_err(rcfd_workspace::project_error)?;
        let root = self.ws.root();
        let rel = path
            .strip_prefix(root)
            .map(|p| {
                p.components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/")
            })
            .unwrap_or_else(|_| given.to_string());
        let is_json = match path.extension().and_then(|e| e.to_str()) {
            Some("toml") => false,
            Some("json") => true,
            _ => return Err(err(format!("{rel}: validate_case reads .toml or .json case files"))),
        };
        if path.is_dir() {
            return Err(err(format!("{rel} is a directory")));
        }
        let bytes = std::fs::read(&path).map_err(|e| RpcError {
            code: if e.kind() == std::io::ErrorKind::NotFound {
                rcfd_workspace::NOT_FOUND
            } else {
                rcfd_api::service::code::INTERNAL
            },
            message: format!("{rel}: {e}"),
            data: None,
        })?;
        let text = std::str::from_utf8(&bytes).map_err(|e| err(format!("{rel} is not UTF-8 text ({e})")))?;
        let report = revisions::check(root, &path, &bytes, text, is_json);
        // ADR 1250 (F-1034) D3': the result is stored with the revision, when these bytes are one
        if store && revisions::is_kept(root, &bytes) {
            revisions::record(root, &rel, &hash_bytes(&bytes), &report).map_err(rcfd_workspace::project_error)?;
        }
        let offset = args.get("offset").and_then(Value::as_u64).unwrap_or(0) as usize;
        let limit = args
            .get("limit")
            .and_then(Value::as_u64)
            .unwrap_or(rcfd_api::validate_case::DEFAULT_LIMIT)
            .min(rcfd_api::validate_case::MAX_LIMIT) as usize;
        Ok(rcfd_api::validate_case::page(
            &report,
            &rel,
            offset,
            limit.max(1),
            rcfd_workspace::TEXT_BUDGET,
        ))
    }

    /// Execute project tool `name`; `None` if it is not one. `store` false (a read-only server): a read tool stores
    /// nothing either.
    pub(crate) fn call(&self, name: &str, args: &Value, store: bool) -> Option<Result<Value, RpcError>> {
        // ADR 0823 (F-980) D1: answered by the workspace's method, not one of its COMMANDS
        if name == "export_view" {
            return Some(self.ws.export_view(args).map(ok_result));
        }
        // ADR 1533 (F-1421) D5: answered by the workspace's window methods, not its COMMANDS
        if let Some(r) = self.ws.window_tool(name, args) {
            return Some(r.map(ok_result));
        }
        // ADR 0938 (F-1023) D7: read-only, answered by the workspace's inventory, not one of its COMMANDS
        if name == "inspect_mesh" {
            return Some(self.ws.inspect_mesh(args).map(ok_result));
        }
        // ADR 0946 (F-1027) D7: answered by the workspace's recipe method, not one of its COMMANDS
        if name == "define_region" {
            return Some(self.ws.define_region(args).map(ok_result));
        }
        // ADR 1360 (F-1115) D1: answered by the workspace's method, not one of its COMMANDS
        if name == "set_feature" {
            return Some(self.ws.set_feature(args).map(ok_result));
        }
        // ADR 0989 (F-1026) D6: read-only, answered by the feature catalogue of rcfd-api
        if name == "list_features" {
            return Some(
                rcfd_api::feature_catalogue::list(args)
                    .map(ok_result)
                    .map_err(|e| RpcError {
                        code: -32602,
                        message: e,
                        data: None,
                    }),
            );
        }
        // ADR 1007 (F-1032) D10: read-only, answered by rcfd-api's validate_case over the project's file
        if name == "validate_case" {
            return Some(self.validate_case(args, store).map(ok_result));
        }
        // ADR 1555 (F-1102) D1: answered by the workspace's method, not one of its COMMANDS
        if name == "migrate_case" {
            return Some(self.ws.migrate_case(args).map(ok_result));
        }
        // ADR 0988 (F-1088) D9: answered by the workspace's build method, not one of its COMMANDS
        if name == "build_mesh" {
            return Some(self.ws.build_mesh(args).map(ok_result));
        }
        Some(self.ws.call(name, args)?.map(|a| match a {
            Answer::Value(mut v) => {
                // F-1685 (ADR 1769 D4): the unit is asked for here, not first at the start
                if name == "import_mesh" && v["length_unit"] == "unknown" {
                    v["hint"] = json!(rcfd_workspace::import_report::UNIT_HINT);
                }
                ok_result(v)
            }
            Answer::Image { png_base64, meta } => json!({
                "content": [
                    {"type": "image", "data": png_base64, "mimeType": "image/png"},
                    {"type": "text", "text": meta.to_string()}
                ],
                "structuredContent": meta,
                "isError": false
            }),
        }))
    }
}
