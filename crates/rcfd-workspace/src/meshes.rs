//! Mesh set-up commands (ADR 0173 R2 and W4, registered for F-272 by ADR 0187): `check_case_mesh` (the report of
//! `rcfd check-mesh` and the patch list of a project case's mesh), `preview_mesh` (a PNG of that mesh coloured by a
//! cell-quality measure, drawn by the CPU renderer), `import_mesh` (a Gmsh, Fluent or OpenFOAM mesh of the project read
//! with the solver's readers and copied into `meshes/` without replacing anything) and `list_meshes` (`meshes/` with the
//! cases that use each mesh). The mesh of a case is set up by its settings through `edit_case`, which builds and checks
//! the edited mesh when a `mesh.*` setting changes ([`is_mesh_key`], `crate::write`).
//!
//! A case's mesh is built by `rcfd_api::sim::build_mesh`, which reads `mesh.file` without a limit; every command here
//! first confines that file to the project folder ([`resolve_mesh_file`], ADR 0187 M2).
//!
//! An import that wrote a file leaves one `mesh_imported` line in the project journal, with the caller's `reason`, the
//! files' hashes and the cell, face and patch counts (ADR 0188 J5).
//!
//! F-1024 (ADR 0990): `import_mesh` takes an optional `length_unit` and writes, with the mesh, the sidecar
//! `meshes/<name>.import.json` holding the unit, the source's hash, the region inventory of `inspect_mesh` and the import
//! warnings ([`crate::import_report`]); the result gains five keys after the old ones, and `list_meshes` does not list
//! sidecars. Nothing reads the sidecar and nothing writes `mesh.scale` from the unit.
//!
//! F-1089 (ADR 1003 D4): a `list_meshes` row of a `.rcfdmesh` file gains `origin` (`built`, `recipe`, `imported`, or
//! null for a file that does not read as a native mesh file); every other row is as before.

use crate::create::invalid;
use crate::import_report::{self, DEFAULT_LENGTH_UNIT, LENGTH_UNITS, SIDECAR_SUFFIX};
use crate::inventory::{exodus_tags, file_tags, inventory, Frame, Tags};
use crate::journal::{append, reason_arg};
use crate::layer_report;
use crate::making::Making;
use crate::{
    err, project_error as perr, str_arg, text_len, u64_arg, Answer, RpcError, Workspace, INTERNAL, NOT_FOUND, PARAMS,
    REFUSED, TEXT_BUDGET, VALIDATION,
};
use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::service::base64;
use rcfd_mesh::quality::{check_mesh, compute_metrics, QualityReport};
use rcfd_mesh::Mesh;
use rcfd_project::atomic;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Map, Value};
use std::path::{Component, Path, PathBuf};

/// The cell measures `preview_mesh` colours by (ADR 0187 M4, Q5).
pub const MEASURES: [&str; 3] = ["non_orthogonality", "skewness", "aspect_ratio"];
/// The measure of a preview without `measure` (ADR 0187 Q5 (a)).
pub const DEFAULT_MEASURE: &str = "non_orthogonality";
/// Default width of a preview, pixels (as `render_field`).
pub const PREVIEW_WIDTH: usize = 640;
/// Narrowest preview; a preview over the size budget is drawn again at half the width down to this (ADR 0187 Q4 (a)).
pub const MIN_PREVIEW_WIDTH: usize = 64;
/// Widest preview.
pub const MAX_PREVIEW_WIDTH: usize = 4096;
/// A measure whose largest value is within this of its ideal value colours the mesh as ideal (range ideal to ideal + 1).
pub const FLAT: f64 = 1e-9;
/// Longest name of an imported mesh in `meshes/`.
pub const MAX_MESH_NAME: usize = 128;
/// The files of an OpenFOAM `polyMesh` folder that `rcfd_io::openfoam::read_dir` reads (all needed).
pub const OPENFOAM_FILES: [&str; 5] = ["points", "faces", "owner", "neighbour", "boundary"];
/// The optional files of such a folder that it reads when they are there.
pub const OPENFOAM_ZONE_FILES: [&str; 2] = ["cellZones", "faceZones"];
/// Axis names of a preview's plane.
const AXES: [&str; 3] = ["x", "y", "z"];

/// True for a setting path of a case's mesh (`mesh` or `mesh.<...>`): an `edit_case` that sets one builds and checks
/// the edited mesh before it writes (ADR 0187 M7).
pub fn is_mesh_key(k: &str) -> bool {
    k == "mesh" || k.starts_with("mesh.")
}

/// The ideal value of a measure (the low end of a preview's colour range).
pub fn ideal(measure: &str) -> f64 {
    if measure == "aspect_ratio" {
        1.0
    } else {
        0.0
    }
}

/// The value of `measure` for each cell (ADR 0187 M4): `non_orthogonality` and `skewness` the largest of the cell's
/// faces (`rcfd_mesh::quality::compute_metrics`, per face), `aspect_ratio` the cell's. `None` for another name.
pub fn cell_measure(mesh: &Mesh, measure: &str) -> Option<Vec<f64>> {
    let m = compute_metrics(mesh);
    let per_face = match measure {
        "aspect_ratio" => return Some(m.aspect_ratio),
        "non_orthogonality" => m.non_orthogonality,
        "skewness" => m.skewness,
        _ => return None,
    };
    Some(
        (0..mesh.n_cells())
            .map(|c| mesh.cell_faces(c).iter().map(|&f| per_face[f]).fold(0.0, f64::max))
            .collect(),
    )
}

/// The plane `rcfd_post::render::render_scalar` draws by default: the thinnest bounding-box direction (the first of
/// equal ones) and its middle. `(axis, slice)`.
pub fn default_plane(mesh: &Mesh) -> (usize, f64) {
    let (lo, hi) = bounds(mesh).unwrap_or(([0.0; 3], [0.0; 3]));
    let axis = (0..3)
        .min_by(|&a, &b| (hi[a] - lo[a]).total_cmp(&(hi[b] - lo[b])))
        .unwrap_or(2);
    (axis, 0.5 * (lo[axis] + hi[axis]))
}

fn bounds(mesh: &Mesh) -> Option<([f64; 3], [f64; 3])> {
    let pts = mesh.points();
    if pts.is_empty() {
        return None;
    }
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for p in pts {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    Some((lo, hi))
}

/// Where a case's mesh file is, confined to the project (ADR 0187 M2): `file` as the case writes it, joined to the
/// case's folder `base` when relative (as `build_mesh` joins it) and normalised (`.` dropped, `..` taken as the system
/// takes it, [`rcfd_project::paths::parent`], refused when it would leave the project root), then checked with `rcfd_project::paths::resolve_in` (no
/// links, no drive or stream syntax). An absolute name must lie under the root. Returns the path and its
/// project-relative form, or the reason of the refusal.
pub fn resolve_mesh_file(root: &Path, base: &Path, file: &str) -> Result<(PathBuf, String), String> {
    let outside = || format!("mesh.file = {file:?} is outside the project folder {}", root.display());
    let given = Path::new(file);
    let rel_parts: Vec<String> = if given.is_absolute() {
        let full = if given.exists() {
            rcfd_project::paths::canonicalize(given).map_err(|e| format!("mesh.file = {file:?}: {e}"))?
        } else {
            normalise(given).ok_or_else(outside)?
        };
        let rel = full.strip_prefix(root).map_err(|_| outside())?;
        names(rel)
    } else {
        let base_rel = base.strip_prefix(root).map_err(|_| outside())?;
        let mut parts: Vec<String> = Vec::new();
        for c in base_rel.components().chain(given.components()) {
            match c {
                Component::Normal(s) => parts.push(s.to_string_lossy().into_owned()),
                Component::CurDir => {}
                Component::ParentDir => {
                    let at = parts.iter().fold(root.to_path_buf(), |p, s| p.join(s));
                    let up = if parts.is_empty() {
                        None
                    } else {
                        rcfd_project::paths::parent(&at)
                    };
                    let Some(rel) = up.as_deref().and_then(|p| p.strip_prefix(root).ok()) else {
                        return Err(format!("mesh.file = {file:?} leaves the project folder"));
                    };
                    parts = names(rel);
                }
                Component::Prefix(_) | Component::RootDir => return Err(outside()),
            }
        }
        parts
    };
    if rel_parts.is_empty() {
        return Err(format!("mesh.file = {file:?} names the project folder itself"));
    }
    let rel = rel_parts.join("/");
    let path = rcfd_project::paths::resolve_in(root, &rel).map_err(|e| format!("mesh.file = {file:?}: {e}"))?;
    Ok((path, rel))
}

/// The refusal `m` of [`resolve_mesh_file`] for the setting `key`. The file of a later mesh (`dynamic_mesh.meshes.<name>.file`,
/// ADR 1673) has its own key in place of `mesh.file`.
pub(crate) fn at_key(key: &str, m: &str) -> String {
    match m.strip_prefix("mesh.file = ") {
        Some(rest) if key.starts_with(rcfd_api::dynmesh::MESHES) => format!("{key} = {rest}"),
        _ => format!("{key}: {m}"),
    }
}

/// The first file of a later mesh of `case` that does not lie in the project `root`: its key and the refusal. No file is
/// opened (ADR 1673 amendment 4).
pub(crate) fn later_outside(root: &Path, case: &Case) -> Option<(String, String)> {
    let files = rcfd_api::dynmesh::later_mesh_files(case);
    files.into_iter().find_map(|(key, file)| {
        let m = resolve_mesh_file(root, &case.base_dir, &file).err()?;
        let m = at_key(&key, &m);
        Some((key, m))
    })
}

/// The names of the relative path `rel`.
fn names(rel: &Path) -> Vec<String> {
    rel.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect()
}

/// `p` without `.` and `..` components (`None` when a `..` would go above the start, or has no answer of
/// [`rcfd_project::paths::parent`]).
fn normalise(p: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::Prefix(_) | Component::RootDir => out.push(c.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                // nothing but a root left
                out.file_name()?;
                out = rcfd_project::paths::parent(&out)?;
            }
            Component::Normal(s) => out.push(s),
        }
    }
    Some(out)
}

fn get_str(case: &Case, path: &str) -> String {
    case.get(path)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}

/// The bytes, mesh, notes and tags of an Exodus II file read by `import_mesh` (F-1036, ADR 0951 D8; the tags for the
/// sidecar's inventory, ADR 0990 D2).
type ExodusRead = (Vec<u8>, Mesh, Vec<String>, Tags);

fn patch_json(mesh: &Mesh) -> Vec<Value> {
    mesh.patches()
        .iter()
        .map(|p| json!({"name": p.name, "faces": p.size, "kind": format!("{:?}", p.kind)}))
        .collect()
}

/// Drop entries from the end of `v[key]` (an array) until `v`'s text is at most `budget` bytes.
fn cut_to(v: &mut Value, key: &str, budget: usize) {
    while text_len(v) > budget {
        match v[key].as_array_mut() {
            Some(a) if !a.is_empty() => {
                a.pop();
            }
            _ => break,
        }
    }
}

/// The check of a built mesh as a result object of at most `budget` bytes of text (ADR 0187 M3): `ok`, `report` (the
/// `QualityReport` as `rcfd check-mesh --json` prints it), `patches` [{`name`, `faces`, `kind`}] and `patches_total`.
/// Over the budget, patches are dropped from the end, then the report's poor list is emptied (`poor_list_omitted`).
pub fn check_object(mesh: &Mesh, q: &QualityReport, budget: usize) -> Value {
    let patches = patch_json(mesh);
    let mut v = json!({"ok": q.is_ok(), "report": serde_json::to_value(q).unwrap_or(Value::Null),
        "patches_total": patches.len(), "patches": patches});
    cut_to(&mut v, "patches", budget);
    if text_len(&v) > budget {
        let n = v["report"]["poor_list"].as_array().map_or(0, Vec::len);
        v["report"]["poor_list"] = json!([]);
        v["poor_list_omitted"] = json!(n);
    }
    v
}

/// A refusal of a case's mesh file (1004), located at `mesh.file`.
pub(crate) fn refused_file(rel: &str, message: String) -> RpcError {
    refused_at(rel, "mesh.file", message)
}

/// [`refused_file`] at the setting `key`.
fn refused_at(rel: &str, key: &str, message: String) -> RpcError {
    let diags = vec![Diagnostic {
        path: key.into(),
        line: None,
        message: message.clone(),
    }];
    RpcError {
        code: REFUSED,
        message: format!("{rel}: {message}"),
        data: Some(json!({"diagnostics": diags})),
    }
}

/// The largest mesh that `check_case_mesh` also moves through its motion: at most about half a minute.
const MOVED_CELLS: usize = 300_000;

/// What the worst cell of a stretched mesh with a prescribed motion has left on its way, by the smoothing of the case and by the
/// others (`rcfd check --motion`; F-1690, ADR 1775); `None` for a case without such a motion.
fn motion(case: &Case, cells: usize) -> Option<Value> {
    if !rcfd_api::dynmesh::can_check_motion(case) {
        return None;
    }
    if cells > MOVED_CELLS {
        return Some(json!({"skipped": format!(
            "{cells} cells: more than {MOVED_CELLS} are not moved here; `rcfd check <case> --motion` does it"
        )}));
    }
    Some(match rcfd_api::dynmesh::check_motion(case, 20) {
        Ok(m) => {
            let mut v = m.to_json();
            v["meaning"] = json!(
                "The mesh moved through its whole motion without the flow. ratio: the share of its first size that the worst cell has \
                 left at each of times; a run ends or breaks down at limit, below 0 a cell is turned over. best: the \
                 dynamic_mesh.smoothing that leaves the most."
            );
            v
        }
        Err(d) => json!({"ok": false, "errors": d.iter().map(ToString::to_string).collect::<Vec<_>>()}),
    })
}

impl Workspace {
    /// Read the case file `given` as `rcfd check-mesh` reads it (by extension; its folder as the base, the project as the
    /// data-file sandbox). Returns its normalised path and the case.
    fn read_case_file(&self, what: &str, given: &str) -> Result<(String, Case), RpcError> {
        let path = self.project.resolve(given).map_err(perr)?;
        let norm = self.rel(&path);
        let is_json = match path.extension().and_then(|e| e.to_str()) {
            Some("toml") => false,
            Some("json") => true,
            _ => {
                return Err(err(
                    VALIDATION,
                    format!("{norm}: {what} reads .toml or .json case files"),
                ))
            }
        };
        if path.is_dir() {
            return Err(err(NOT_FOUND, format!("{norm} is a directory")));
        }
        let bytes = atomic::read(&path).map_err(perr)?;
        let text =
            std::str::from_utf8(&bytes).map_err(|e| err(VALIDATION, format!("{norm} is not UTF-8 text ({e})")))?;
        let root = self.project.root();
        let base = path.parent().unwrap_or(root);
        let case = if is_json {
            Case::parse_json_with(text, base, Some(root))
        } else {
            Case::parse_toml_with(text, base, Some(root))
        }
        .map_err(|d| invalid(&format!("{norm}: the case is not valid"), d))?;
        Ok((norm, case))
    }

    /// Build the mesh of `case` (the file `rel`) after confining its mesh file (ADR 0187 M2): the mesh and its source
    /// object (`{source: "generator", generator}` or `{source: "file", file}`). A refused mesh file is 1004, a mesh that
    /// cannot be built 1003 with `build_mesh`'s located diagnostics.
    pub(crate) fn build_case_mesh(&self, rel: &str, case: &Case) -> Result<(Mesh, Value), RpcError> {
        self.build_case_mesh_if(rel, case, || Ok(()))
    }

    /// [`Workspace::build_case_mesh`] of a mesh within the workspace's cell limit (F-1365, ADR 1448 D4: the count reads the
    /// mesh file, so it is asked for once the file is confined).
    pub(crate) fn build_limited_mesh(&self, rel: &str, case: &Case) -> Result<(Mesh, Value), RpcError> {
        self.build_case_mesh_if(rel, case, || {
            self.within_limit(rel, rcfd_api::mesh_preview::mesh_cells(case))
        })
    }

    /// Refuse a case whose run would change to a mesh outside the project ([`later_outside`]).
    pub(crate) fn confine_later_meshes(&self, rel: &str, case: &Case) -> Result<(), RpcError> {
        later_outside(self.project.root(), case).map_or(Ok(()), |(key, m)| Err(refused_at(rel, &key, m)))
    }

    /// The mesh that a run of the case `rel` starts on, within the cell limit (F-1596, ADR 1681 D1). `file` is told its mesh
    /// file, with the path in the project, before that is read.
    pub(crate) fn case_run_mesh(&self, rel: &str, file: impl FnOnce(&Path, &str)) -> Result<Mesh, RpcError> {
        let (rel, case) = self.read_case_file("a window", rel)?;
        if get_str(&case, "mesh.source") == "file" {
            let given = get_str(&case, "mesh.file");
            let (p, r) =
                resolve_mesh_file(self.project.root(), &case.base_dir, &given).map_err(|m| refused_file(&rel, m))?;
            file(&p, &r);
        }
        self.within_limit(&rel, rcfd_api::mesh_preview::run_cells(&case))?;
        rcfd_api::mesh_preview::run_mesh(&case).map_err(|d| invalid(&format!("{rel}: the mesh cannot be built"), d))
    }

    /// The mesh file of the case `rel`, as its path in the project; `None` for a generator and a case that does not read.
    pub(crate) fn case_mesh_file(&self, rel: &str) -> Option<String> {
        let (_, case) = self.read_case_file("a window", rel).ok()?;
        let file = (get_str(&case, "mesh.source") == "file").then(|| get_str(&case, "mesh.file"))?;
        Some(resolve_mesh_file(self.project.root(), &case.base_dir, &file).ok()?.1)
    }

    fn build_case_mesh_if(
        &self,
        rel: &str,
        case: &Case,
        allowed: impl FnOnce() -> Result<(), RpcError>,
    ) -> Result<(Mesh, Value), RpcError> {
        let source = if get_str(case, "mesh.source") == "file" {
            let file = get_str(case, "mesh.file");
            let (_, frel) =
                resolve_mesh_file(self.project.root(), &case.base_dir, &file).map_err(|m| refused_file(rel, m))?;
            json!({"source": "file", "file": frel})
        } else {
            json!({"source": "generator", "generator": get_str(case, "mesh.generator")})
        };
        self.confine_later_meshes(rel, case)?;
        allowed()?;
        let mesh =
            rcfd_api::sim::build_mesh(case).map_err(|d| invalid(&format!("{rel}: the mesh cannot be built"), d))?;
        Ok((mesh, source))
    }

    pub(crate) fn check_case_mesh(&self, args: &Value) -> Result<Value, RpcError> {
        let (rel, case) = self.read_case_file("check_case_mesh", str_arg(args, "case"))?;
        let (mesh, source) = self.build_limited_mesh(&rel, &case)?;
        let q = check_mesh(&mesh);
        let mut v = json!({"case": rel, "mesh": source});
        let nearly = import_report::nearly_plane(&mesh);
        if !nearly.is_empty() {
            v["nearly_plane"] = json!(nearly);
            cut_to(&mut v, "nearly_plane", TEXT_BUDGET / 4);
        }
        if let Some(l) = layer_report::layers(&mesh, || layer_report::wanted_of_case(&case)) {
            v["layers"] = l;
        }
        if let Some(m) = motion(&case, mesh.n_cells()) {
            v["motion"] = m;
        }
        let budget = TEXT_BUDGET.saturating_sub(text_len(&v) + 16);
        if let (Some(o), Value::Object(c)) = (v.as_object_mut(), check_object(&mesh, &q, budget)) {
            o.extend(c);
        }
        Ok(v)
    }

    pub(crate) fn preview_mesh(&self, args: &Value) -> Result<Answer, RpcError> {
        use rcfd_post::render::{render_scalar, RenderOptions};
        let (rel, case) = self.read_case_file("preview_mesh", str_arg(args, "case"))?;
        let measure = args.get("measure").and_then(Value::as_str).unwrap_or(DEFAULT_MEASURE);
        if !MEASURES.contains(&measure) {
            return Err(err(PARAMS, format!("measure: one of {MEASURES:?}, not {measure:?}")));
        }
        let (mesh, _) = self.build_limited_mesh(&rel, &case)?;
        let values = cell_measure(&mesh, measure).expect("a known measure");
        let finite: Vec<f64> = values.iter().copied().filter(|x| x.is_finite()).collect();
        let (min, max) = finite
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |a, &x| (a.0.min(x), a.1.max(x)));
        let lo = ideal(measure);
        let hi = if finite.is_empty() || max - lo <= FLAT {
            lo + 1.0
        } else {
            max
        };
        let (def_axis, def_slice) = default_plane(&mesh);
        let axis = match args.get("axis").and_then(Value::as_str) {
            None => def_axis,
            Some(a) => AXES
                .iter()
                .position(|x| *x == a)
                .ok_or_else(|| err(PARAMS, format!("axis: x, y or z, not {a:?}")))?,
        };
        let slice = match args.get("slice").and_then(Value::as_f64) {
            Some(s) => s,
            None if axis == def_axis => def_slice,
            None => {
                let (l, h) = bounds(&mesh).unwrap_or(([0.0; 3], [0.0; 3]));
                0.5 * (l[axis] + h[axis])
            }
        };
        let asked = u64_arg(args, "width")
            .unwrap_or(PREVIEW_WIDTH as u64)
            .clamp(MIN_PREVIEW_WIDTH as u64, MAX_PREVIEW_WIDTH as u64) as usize;
        let none = finite.is_empty();
        let mut width = asked;
        loop {
            let opt = RenderOptions {
                width,
                axis: Some(axis),
                slice: Some(slice),
                range: Some((lo, hi)),
                ..Default::default()
            };
            let r = render_scalar(&mesh, &values, &opt).map_err(|e| err(VALIDATION, e.to_string()))?;
            if r.cells_drawn == 0 {
                return Err(err(
                    VALIDATION,
                    format!("{rel}: the plane {} = {slice} cuts no cell of the mesh", AXES[axis]),
                ));
            }
            let png = r.image.to_png().map_err(|e| err(INTERNAL, e.to_string()))?;
            let b64 = base64(&png);
            let mut meta = json!({"case": rel, "measure": measure,
                "min": if none { Value::Null } else { json!(min) }, "max": if none { Value::Null } else { json!(max) },
                "non_finite": values.len() - finite.len(), "range": [lo, hi], "cells": mesh.n_cells(),
                "cells_drawn": r.cells_drawn, "axis": AXES[axis], "slice": slice, "width": r.image.width,
                "height": r.image.height, "png_bytes": png.len()});
            if width != asked {
                meta["reduced_from"] = json!(asked);
            }
            if b64.len() + text_len(&meta) <= TEXT_BUDGET {
                return Ok(Answer::Image { png_base64: b64, meta });
            }
            if width == MIN_PREVIEW_WIDTH {
                return Err(err(
                    VALIDATION,
                    format!("{rel}: the preview is over the size budget even {MIN_PREVIEW_WIDTH} pixels wide"),
                ));
            }
            width = (width / 2).max(MIN_PREVIEW_WIDTH);
        }
    }

    pub(crate) fn import_mesh(&self, args: &Value) -> Result<Value, RpcError> {
        // F-1596 (ADR 1681 D5): begun when the name is known, so a refusal before that leaves no record
        let mut making = None;
        let r = self.import_mesh_in_stages(args, &mut making);
        match making {
            Some(m) => m.end(r),
            None => r,
        }
    }

    fn import_mesh_in_stages<'a>(&'a self, args: &Value, making: &mut Option<Making<'a>>) -> Result<Value, RpcError> {
        let reason = reason_arg(args)?;
        // ADR 0990 D1: checked before anything is read or written
        let length_unit = match args.get("length_unit") {
            None | Some(Value::Null) => DEFAULT_LENGTH_UNIT,
            Some(v) => match v.as_str().and_then(|u| LENGTH_UNITS.iter().find(|x| **x == u)) {
                Some(u) => u,
                None => return Err(err(PARAMS, format!("length_unit: one of {LENGTH_UNITS:?}, not {v}"))),
            },
        };
        let given = str_arg(args, "path");
        let src = self.project.resolve(given).map_err(perr)?;
        let src_rel = self.rel(&src);
        let meta = match std::fs::metadata(&src) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(err(
                    NOT_FOUND,
                    format!("import_mesh: {src_rel}: no such file or folder"),
                ))
            }
            Err(e) => return Err(err(INTERNAL, format!("import_mesh: {src_rel}: {e}"))),
        };
        // ADR 1623 D10: a surface has no cells; say which call makes them
        if crate::build::surface::file_type(&src_rel).is_some() && meta.is_file() {
            let unit = match crate::build::surface::is_cad_file(&src_rel) {
                true => "",
                false => "unit: \"mm\" or the file's unit, ",
            };
            return Err(err(
                VALIDATION,
                format!(
                    "import_mesh: {src_rel} is a surface, not a mesh; make a mesh from it with build_mesh {{name, family: \"surface\", params: {{file: \"{src_rel}\", {unit}size: the longest edge in metres}}}}: each named region becomes a patch"
                ),
            ));
        }
        // the name it will have, as far as it is known before the file is read
        let given_name = args.get("name").and_then(Value::as_str).map(String::from);
        let own_name = || src.file_name().map(|n| n.to_string_lossy().into_owned());
        let early = given_name.or_else(|| own_name().filter(|_| !meta.is_dir()));
        if let Some(n) = early.filter(|n| check_mesh_name(n, None).is_ok() && !root_has(self.project.root(), n)) {
            let m = making.insert(self.making(&n, "import_mesh"));
            m.step("inside", "now", Value::Null);
        }
        // read first: nothing is written for a source no reader reads
        let mut dropped = Vec::new(); // ADR 1339: what the Fluent, CGNS and Exodus II readers leave out, by kind
        let (mesh, notes, format, files, folder, tags) = if meta.is_dir() {
            let sub = format!("{src_rel}/polyMesh");
            let dir = match self.project.resolve(&sub) {
                Ok(p) if p.is_dir() => p,
                Ok(_) => src.clone(),
                Err(e) => return Err(perr(e)),
            };
            let mesh = rcfd_io::openfoam::read_dir(&dir).map_err(|e| {
                err(
                    VALIDATION,
                    format!("import_mesh: {src_rel} is not an OpenFOAM polyMesh folder: {e}"),
                )
            })?;
            let mut files = Vec::new();
            for name in OPENFOAM_FILES.iter().chain(&OPENFOAM_ZONE_FILES) {
                let p = dir.join(name);
                if p.is_file() {
                    files.push((name.to_string(), atomic::read(&p).map_err(perr)?));
                }
            }
            (mesh, Vec::new(), "openfoam", files, true, Tags::default())
        } else if let Some((bytes, mesh, notes, tags)) = self.read_exodus(&src, &src_rel, &mut dropped)? {
            // F-1036 (ADR 0951 D8): an Exodus II file, before the Fluent and Gmsh family rule
            let name = src
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            (mesh, notes, "exodus", vec![(name, bytes)], false, tags)
        } else if rcfd_io::calculix::claims(&src) {
            // F-1037 (ADR 0954 D8): a CalculiX input deck by its extension `.inp`
            let bytes = atomic::read(&src).map_err(perr)?;
            let (mesh, report) = std::str::from_utf8(&bytes)
                .map_err(|e| {
                    err(
                        VALIDATION,
                        format!("import_mesh: {src_rel}: calculix: the deck is not UTF-8 text: {e}"),
                    )
                })
                .and_then(|t| {
                    rcfd_io::calculix::read_str_with_report(t)
                        .map_err(|e| err(VALIDATION, format!("import_mesh: {src_rel}: {e}")))
                })?;
            let name = src
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            (
                mesh,
                report.notes,
                "calculix",
                vec![(name, bytes)],
                false,
                Tags::default(),
            )
        } else if rcfd_io::cgns::claims_file(&src) {
            // F-1232 (ADR 1242 D4): a `.cgns` file with the HDF5 signature, before the Fluent and Gmsh family rule
            let bytes = atomic::read(&src).map_err(perr)?;
            let (mesh, left_out) = rcfd_io::cgns::read_bytes_with_dropped(bytes.clone())
                .map_err(|e| err(VALIDATION, format!("import_mesh: {src_rel}: {e}")))?;
            dropped = left_out;
            let name = src
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            (mesh, Vec::new(), "cgns", vec![(name, bytes)], false, Tags::default())
        } else {
            let bytes = atomic::read(&src).map_err(perr)?;
            let (mesh, notes, left_out) = rcfd_io::read_msh_with_dropped(&src, &mut None).map_err(|e| {
                err(
                    VALIDATION,
                    format!("import_mesh: {src_rel}: no mesh reader reads it: {e}"),
                )
            })?;
            dropped = left_out;
            // the family rule of rcfd_io::read_msh_with_notes
            let first = bytes.iter().copied().find(|b| !b.is_ascii_whitespace());
            let fluent = first == Some(b'(') || bytes.starts_with(&[0x1f, 0x8b]) || bytes.starts_with(b"\x89HDF");
            let name = src
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let tags = file_tags(&bytes);
            (
                mesh,
                notes,
                if fluent { "fluent" } else { "gmsh" },
                vec![(name, bytes)],
                false,
                tags,
            )
        };
        let name = match args.get("name").and_then(Value::as_str) {
            Some(n) => n.to_string(),
            None if folder => Path::new(&src_rel)
                .components()
                .rev()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .find(|c| !c.eq_ignore_ascii_case("polyMesh") && !c.eq_ignore_ascii_case("constant"))
                .unwrap_or_default(),
            None => files[0].0.clone(),
        };
        let src_ext = if folder {
            None
        } else {
            Some(
                Path::new(&files[0].0)
                    .extension()
                    .map(|e| e.to_string_lossy().into_owned()),
            )
        };
        check_mesh_name(&name, src_ext.as_ref().map(|e| e.as_deref()))
            .map_err(|m| err(REFUSED, format!("import_mesh: name '{name}': {m}")))?;
        let root = self.project.root();
        // names differing only in letter case are one file on Windows
        if let Ok(rd) = std::fs::read_dir(root.join("meshes")) {
            for e in rd.flatten() {
                let other = e.file_name().to_string_lossy().into_owned();
                if other != name && other.eq_ignore_ascii_case(&name) {
                    return Err(err(
                        REFUSED,
                        format!("import_mesh: meshes/{other} exists; meshes/{name} would be the same file on Windows"),
                    ));
                }
            }
        }
        let target_rel = format!("meshes/{name}");
        let target = self.project.resolve(&target_rel).map_err(perr)?;
        if let Some(m) = making {
            m.step(
                "inside",
                "done",
                json!({"cells": mesh.n_cells(), "points": mesh.n_points()}),
            );
        }
        // ADR 0990 D2 to D5: the warnings and the sidecar, made before anything is written
        let census = (format == "gmsh").then(|| import_report::census(&files[0].1));
        let mut warnings = import_report::warnings(census.as_ref(), &mesh, format == "gmsh");
        warnings.extend(import_report::dropped_elements(&dropped));
        let sidecar_rel = format!("{target_rel}{SIDECAR_SUFFIX}");
        let sidecar_path = self.project.resolve(&sidecar_rel).map_err(perr)?;
        // a hash that cannot be made (over the caps of `filehash`) is recorded as null; the import goes on as before
        let source_hash = crate::filehash::hash_path(&src).map_or(Value::Null, |h| json!(h.hash));
        let sidecar_bytes = {
            let fr = Frame::new([0.0, 0.0, 1.0], [0.0; 3]).expect("a unit axis");
            let (mut inv, regions) = inventory(&mesh, &fr, &tags);
            inv["axis"] = json!(fr.axis);
            inv["origin"] = json!(fr.origin);
            inv["regions_total"] = json!(regions.len());
            inv["regions"] = json!(regions);
            let file_list: Vec<Value> = files
                .iter()
                .map(|(f, b)| {
                    let path = if folder {
                        format!("{target_rel}/{f}")
                    } else {
                        target_rel.clone()
                    };
                    json!({"path": path, "bytes": b.len(), "hash": hash_bytes(b)})
                })
                .collect();
            let doc = json!({"form": 1, "mesh": target_rel, "length_unit": length_unit, "source": src_rel,
                "source_hash": source_hash, "format": format, "files": file_list, "inventory": inv,
                "warnings": warnings, "notes": notes});
            let mut t = serde_json::to_string_pretty(&doc).map_err(|e| err(INTERNAL, e.to_string()))?;
            t.push('\n');
            t.into_bytes()
        };
        if !target.exists() {
            if sidecar_path.is_dir() {
                return Err(err(
                    REFUSED,
                    format!("import_mesh: {sidecar_rel} exists and is a folder"),
                ));
            }
            if std::fs::read(&sidecar_path).is_ok_and(|old| old != sidecar_bytes) {
                return Err(err(
                    REFUSED,
                    format!("import_mesh: {sidecar_rel} exists with other content; import the mesh under another name"),
                ));
            }
        }
        let written = if folder {
            write_folder(&target, &target_rel, &files)?
        } else {
            write_file(&target, &target_rel, &files[0].1)?
        };
        if let Some(m) = making {
            m.quality(&mesh);
        }
        let file_rel = |f: &str| {
            if folder {
                format!("{target_rel}/{f}")
            } else {
                target_rel.clone()
            }
        };
        let files_json: Vec<Value> = files
            .iter()
            .map(|(f, b)| json!({"path": file_rel(f), "bytes": b.len(), "hash": hash_bytes(b), "written": written}))
            .collect();
        let zones: Vec<Value> = mesh
            .cell_zones()
            .iter()
            .map(|z| json!({"name": z.name, "kind": "cell", "size": z.ids.len()}))
            .chain(
                mesh.face_zones()
                    .iter()
                    .map(|z| json!({"name": z.name, "kind": "face", "size": z.ids.len()})),
            )
            .collect();
        let patches = patch_json(&mesh);
        let sidecar_written = if written {
            write_file(&sidecar_path, &sidecar_rel, &sidecar_bytes)?
        } else {
            false
        };
        if written {
            let mut line = Map::new();
            line.insert("path".into(), json!(target_rel));
            line.insert("source".into(), json!(src_rel));
            line.insert("format".into(), json!(format));
            let files: Vec<Value> = files
                .iter()
                .map(|(f, b)| json!({"path": file_rel(f), "bytes": b.len(), "hash": hash_bytes(b)}))
                .collect();
            line.insert("files".into(), json!(files));
            line.insert("cells".into(), json!(mesh.n_cells()));
            line.insert("faces".into(), json!(mesh.n_faces()));
            line.insert("patches".into(), json!(patches.len()));
            line.insert("length_unit".into(), json!(length_unit));
            line.insert(
                "sidecar".into(),
                json!({"path": sidecar_rel, "hash": hash_bytes(&sidecar_bytes)}),
            );
            append(root, "mesh_imported", &self.origin("import_mesh", reason), line);
        }
        let mut v = json!({
            "source": src_rel, "path": target_rel, "copied": written, "format": format, "files": files_json,
            "cells": mesh.n_cells(), "faces": mesh.n_faces(), "internal_faces": mesh.n_internal_faces(),
            "points": mesh.n_points(), "patches_total": patches.len(), "patches": patches,
            "zones_total": zones.len(), "zones": zones,
            "bounds": bounds(&mesh).map(|(lo, hi)| json!({"min": lo, "max": hi})),
            "notes": notes, "mesh_file": format!("../{target_rel}"),
        });
        cut_to(&mut v, "zones", TEXT_BUDGET);
        cut_to(&mut v, "patches", TEXT_BUDGET);
        let sidecar = sidecar_path.is_file().then_some(sidecar_rel.as_str());
        import_report::add_new_fields(&mut v, length_unit, sidecar, sidecar_written, &warnings, TEXT_BUDGET);
        Ok(v)
    }

    /// The bytes, mesh and notes of an Exodus II file (F-1036, ADR 0951 D8), or `None` for a file the Exodus reader does
    /// not claim.
    fn read_exodus(
        &self,
        src: &Path,
        src_rel: &str,
        dropped: &mut Vec<(String, usize)>,
    ) -> Result<Option<ExodusRead>, RpcError> {
        let bytes = atomic::read(src).map_err(perr)?;
        if !rcfd_io::exodus::claims(src, &bytes) {
            return Ok(None);
        }
        let (mesh, report) = rcfd_io::exodus::read_bytes_with_report(&bytes)
            .map_err(|e| err(VALIDATION, format!("import_mesh: {src_rel}: {e}")))?;
        let tags = exodus_tags(&report);
        *dropped = report.dropped;
        Ok(Some((bytes, mesh, report.notes, tags)))
    }

    pub(crate) fn list_meshes(&self, args: &Value) -> Result<Value, RpcError> {
        let root = self.project.root();
        let mut entries = mesh_entries(root);
        let mut outside = Vec::new();
        let mut unread = Vec::new();
        for c in self.project.cases().map_err(perr)? {
            let is_json = match c.rsplit_once('.').map(|(_, e)| e) {
                Some("toml") => false,
                Some("json") => true,
                _ => continue,
            };
            let path = root.join(&c);
            let text = match atomic::read(&path) {
                Ok(b) => String::from_utf8(b).map_err(|e| e.to_string()),
                Err(e) => Err(e.to_string()),
            };
            let parsed = text.and_then(|t| {
                if is_json {
                    serde_json::from_str::<Value>(&t).map_err(|e| e.to_string())
                } else {
                    toml::from_str::<Value>(&t).map_err(|e| e.to_string())
                }
            });
            let v = match parsed {
                Ok(v) => v,
                Err(m) => {
                    unread.push(json!({"path": c, "message": m}));
                    continue;
                }
            };
            let text = |p: &str| v.pointer(p).and_then(Value::as_str).unwrap_or_default();
            let mut files = Vec::new();
            if text("/mesh/source") == "file" {
                files.push(text("/mesh/file"));
            }
            // F-1509: and the meshes that a run of the case changes to
            if v.pointer("/dynamic_mesh/enabled") == Some(&Value::Bool(true)) {
                let later = v.pointer("/dynamic_mesh/meshes").and_then(Value::as_object);
                files.extend(later.into_iter().flatten().filter_map(|(_, m)| m["file"].as_str()));
            }
            files.retain(|f| !f.is_empty());
            let base = path.parent().unwrap_or(root);
            for file in files {
                match resolve_mesh_file(root, base, file) {
                    Ok((p, rel)) => {
                        let same = |e: &str| {
                            if cfg!(windows) {
                                e.eq_ignore_ascii_case(&rel)
                            } else {
                                e == rel
                            }
                        };
                        match entries.iter_mut().find(|e| same(&e.path)) {
                            Some(e) if e.used_by.last() == Some(&c) => {}
                            Some(e) => e.used_by.push(c.clone()),
                            None => outside.push(json!({"case": c, "mesh_file": file, "path": rel,
                                "exists": p.exists(), "refused": null})),
                        }
                    }
                    Err(m) => outside.push(json!({"case": c, "mesh_file": file, "path": null, "exists": false,
                        "refused": m})),
                }
            }
        }
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        let offset = u64_arg(args, "offset").unwrap_or(0) as usize;
        let limit = u64_arg(args, "limit").unwrap_or(50) as usize;
        let (outside_total, unread_total) = (outside.len(), unread.len());
        outside.truncate(20);
        unread.truncate(20);
        let mut v = json!({"meshes": [], "total": entries.len(), "offset": offset, "next_offset": null,
            "outside": outside, "outside_total": outside_total, "unread": unread, "unread_total": unread_total});
        let mut size = text_len(&v);
        let mut out = Vec::new();
        for e in entries.iter().skip(offset).take(limit) {
            let mut row = json!({"path": e.path, "kind": e.kind, "bytes": e.bytes, "files": e.files,
                "used_by": e.used_by});
            if e.kind == "file" && e.path.ends_with(".rcfdmesh") {
                row["origin"] = native_origin(&root.join(&e.path));
            }
            let n = text_len(&row) + 1;
            if size + n > TEXT_BUDGET {
                break;
            }
            size += n;
            out.push(row);
        }
        let end = offset + out.len();
        v["meshes"] = json!(out);
        if end < entries.len() {
            v["next_offset"] = json!(end);
        }
        Ok(v)
    }
}

/// The name rule of an imported mesh (ADR 0187 M5): one path component of letters, digits, `-`, `_` and `.`, starting
/// with a letter or digit, not ending in `.`, at most [`MAX_MESH_NAME`] characters, not a Windows device name; a file
/// (`ext` is `Some(its source's extension)`) keeps its source's extension.
pub fn check_mesh_name(name: &str, ext: Option<Option<&str>>) -> Result<(), String> {
    if name.is_empty() {
        return Err("give a name for the mesh in meshes/".into());
    }
    let n = name.chars().count();
    if n > MAX_MESH_NAME {
        return Err(format!("at most {MAX_MESH_NAME} characters (this name has {n})"));
    }
    if name.contains(['/', '\\']) {
        return Err("no path separators: the mesh is imported directly in meshes/".into());
    }
    if let Some(c) = name
        .chars()
        .find(|c| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')))
    {
        return Err(format!(
            "{c:?} is not allowed: use letters, digits, '-', '_' and '.' only"
        ));
    }
    if !name.starts_with(|c: char| c.is_ascii_alphanumeric()) {
        return Err("start the name with a letter or a digit".into());
    }
    if name.ends_with('.') {
        return Err("a name cannot end in '.'".into());
    }
    let stem = name.split('.').next().unwrap_or_default().to_ascii_uppercase();
    if crate::cases::RESERVED.contains(&stem.as_str()) {
        return Err(format!("'{name}' is a reserved device name on Windows"));
    }
    if let Some(want) = ext {
        let have = Path::new(name).extension().map(|e| e.to_string_lossy().into_owned());
        let same = match (want, have.as_deref()) {
            (None, None) => true,
            (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
            _ => false,
        };
        if !same {
            return Err(format!(
                "a mesh file keeps its extension ({})",
                want.map_or("none".to_string(), |e| format!(".{e}"))
            ));
        }
    }
    Ok(())
}

/// Write an imported mesh file at `target` without replacing anything: `Ok(true)` written, `Ok(false)` already there
/// with the same bytes; another file there is 1004.
fn write_file(target: &Path, rel: &str, bytes: &[u8]) -> Result<bool, RpcError> {
    if target.is_dir() {
        return Err(err(REFUSED, format!("import_mesh: {rel} exists and is a folder")));
    }
    match std::fs::read(target) {
        Ok(old) if old == bytes => return Ok(false),
        Ok(_) => {
            return Err(err(
                REFUSED,
                format!("import_mesh: {rel} exists with other content; import the mesh under another name"),
            ))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(err(INTERNAL, format!("import_mesh: {rel}: {e}"))),
    }
    if let Some(dir) = target.parent() {
        rcfd_api::cancel::begin_write();
        std::fs::create_dir_all(dir).map_err(|e| err(INTERNAL, format!("import_mesh: {}: {e}", dir.display())))?;
    }
    atomic::write_new(target, bytes).map_err(|e| match e {
        rcfd_project::ProjectError::Exists { .. } => err(REFUSED, format!("import_mesh: {rel} exists")),
        e => err(INTERNAL, format!("import_mesh: {rel}: {e}")),
    })?;
    Ok(true)
}

/// Write an imported OpenFOAM mesh as the folder `target` holding `files` (name, bytes), never replacing anything:
/// `Ok(true)` written, `Ok(false)` when every file is there with the same bytes; anything else there is 1004. On a
/// failure the files written are removed again.
fn write_folder(target: &Path, rel: &str, files: &[(String, Vec<u8>)]) -> Result<bool, RpcError> {
    if target.exists() {
        if !target.is_dir() {
            return Err(err(REFUSED, format!("import_mesh: {rel} exists and is not a folder")));
        }
        let same = files
            .iter()
            .all(|(f, b)| std::fs::read(target.join(f)).is_ok_and(|old| old == *b));
        return if same {
            Ok(false)
        } else {
            Err(err(
                REFUSED,
                format!("import_mesh: {rel}/ exists with other content; import the mesh under another name"),
            ))
        };
    }
    rcfd_api::cancel::begin_write();
    std::fs::create_dir_all(target).map_err(|e| err(INTERNAL, format!("import_mesh: {rel}: {e}")))?;
    let mut done: Vec<PathBuf> = Vec::new();
    for (f, b) in files {
        let p = target.join(f);
        if let Err(e) = atomic::write_new(&p, b) {
            for w in &done {
                let _ = std::fs::remove_file(w);
            }
            let _ = std::fs::remove_dir(target);
            return Err(err(INTERNAL, format!("import_mesh: {rel}/{f}: {e}")));
        }
        done.push(p);
    }
    Ok(true)
}

/// ADR 1003 D3: the origin of a native mesh file, or null when the file does not read as one.
fn native_origin(p: &Path) -> Value {
    if !rcfd_io::native_mesh::has_magic(p) {
        return Value::Null;
    }
    match atomic::read(p) {
        Ok(b) => rcfd_io::native_mesh::from_bytes(&b, "")
            .map(|nm| json!(crate::inventory::origin_of(&nm)))
            .unwrap_or(Value::Null),
        Err(_) => Value::Null,
    }
}

/// One entry of `list_meshes`.
struct Entry {
    path: String,
    kind: &'static str,
    bytes: u64,
    files: usize,
    used_by: Vec<String>,
}

fn is_openfoam_dir(d: &Path) -> bool {
    OPENFOAM_FILES.iter().all(|f| d.join(f).is_file())
}

/// The meshes under `meshes/`: each file, except that a folder holding an OpenFOAM `polyMesh` (the files of
/// [`OPENFOAM_FILES`]) is one entry and its files are not listed.
/// Whether `meshes/` has something of this name: nothing is made then.
fn root_has(root: &Path, name: &str) -> bool {
    root.join("meshes").join(name).exists()
}

/// The paths of [`Workspace::list_meshes`], sorted.
pub(crate) fn mesh_paths(root: &Path) -> Vec<String> {
    let mut all: Vec<String> = mesh_entries(root).into_iter().map(|e| e.path).collect();
    all.sort();
    all
}

fn mesh_entries(root: &Path) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut stack = vec![root.join("meshes")];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if atomic::is_temp_name(&name) {
                continue;
            }
            let p = e.path();
            let Some(rel) = rcfd_project::paths::rel_string(root, &p) else {
                continue;
            };
            match e.file_type() {
                Ok(t) if t.is_dir() && is_openfoam_dir(&p) => {
                    let (mut bytes, mut files) = (0, 0);
                    for f in std::fs::read_dir(&p).into_iter().flatten().flatten() {
                        if f.file_type().is_ok_and(|t| t.is_file()) {
                            bytes += f.metadata().map_or(0, |m| m.len());
                            files += 1;
                        }
                    }
                    out.push(Entry {
                        path: rel,
                        kind: "openfoam",
                        bytes,
                        files,
                        used_by: Vec::new(),
                    });
                }
                Ok(t) if t.is_dir() => stack.push(p),
                // ADR 0990 D7: an import sidecar is not a mesh
                Ok(t) if t.is_file() && name.ends_with(SIDECAR_SUFFIX) => {}
                Ok(t) if t.is_file() => out.push(Entry {
                    path: rel,
                    kind: "file",
                    bytes: e.metadata().map_or(0, |m| m.len()),
                    files: 1,
                    used_by: Vec::new(),
                }),
                _ => {}
            }
        }
    }
    out
}
