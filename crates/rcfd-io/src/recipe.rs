//! Mesh recipes (F-1027, ADR 0946; the recipe format of ADR 0173 D8 (b), scoped by ADR 0932): a JSON file
//! `<name>.recipe.json` that names a source mesh by path and hash and an ordered list of steps that define regions on it
//! without editing the mesh file.
//!
//! Form 1: `{"form": 1, "source": {"path", "hash"}, "steps": [...]}`. `source.path` is relative to the recipe's folder,
//! plain components only; `source.hash` is `fnv64:` of the file's bytes, or of a folder's sorted lines
//! `<relative path>\0<file hash>\n` (the hash of `rcfd_project::filehash`). A step is
//!
//! * `{"kind": "cell_zone", "name", "select"}` with `select.by` one of `cylinder` {`origin`, `axis`, `radius`, optional
//!   `axial` [h0, h1]}, `radius_band` {`origin`, `axis`, `r_min`, `r_max`}, `box` {`min`, `max`} or `union` {`zones`},
//!   tested on cell centres;
//! * `{"kind": "patch_split", "name", "patch", "select"}` with `select.by` one of `radius_band`, `plane_side`
//!   {`point`, `normal`} or `adjacent_zone` {`zone`}, tested on the face centres (the owner cell for `adjacent_zone`)
//!   of the patch `patch`; the faces taken become the patch `name` (same kind) right after `patch`, which is removed
//!   when it keeps no face.
//!
//! `origin` defaults to `[0, 0, 0]` and `axis` to `[0, 0, 1]`. With `d = x - origin`, `h = d . a` (`a` the unit axis)
//! and `r = |d - h a|`: cylinder `r <= radius` (and `h0 <= h <= h1`), radius band `r_min <= r <= r_max`, box
//! `min <= x <= max` per component, plane side `(x - point) . normal > 0`. Steps act on the source as its reader returns
//! it, before a case's `mesh.scale` and `[mesh.transform]`. Every refusal names its place in the recipe as a JSON
//! pointer ([`RecipeError`]); a selector that takes nothing and a name already used by a patch, cell zone or face zone
//! are refused. Surface-to-volume steps are not part of form 1.

use rcfd_core::hash::fnv64;
use rcfd_mesh::mesh::MeshTopology;
use rcfd_mesh::{Mesh, Patch, PatchKind, Zone};
use serde_json::{Map, Value};
use std::path::{Component, Path, PathBuf};

/// The recipe form this module reads and writes.
pub const FORM: u64 = 1;
/// The ending of a recipe's file name.
pub const SUFFIX: &str = ".recipe.json";
/// The step kinds of form 1.
pub const STEP_KINDS: [&str; 2] = ["cell_zone", "patch_split"];

/// A refusal located in a recipe: `file` the recipe, `at` a JSON pointer into it (empty for the file as a whole).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeError {
    /// The recipe file, as given.
    pub file: String,
    /// JSON pointer of the refused value (`/steps/2/select`), or empty.
    pub at: String,
    /// Why.
    pub message: String,
}

impl std::fmt::Display for RecipeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.at.is_empty() {
            write!(f, "{}: {}", self.file, self.message)
        } else {
            write!(f, "{}: {}: {}", self.file, self.at, self.message)
        }
    }
}

impl std::error::Error for RecipeError {}

/// A refusal before the file is known: (pointer, message).
type Loc = (String, String);

fn loc<T>(at: impl Into<String>, msg: impl Into<String>) -> Result<T, Loc> {
    Err((at.into(), msg.into()))
}

/// Whether `path` names a recipe: its file name ends in `.recipe.json` (ASCII case ignored).
pub fn is_recipe(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.len() > SUFFIX.len() && n.to_ascii_lowercase().ends_with(SUFFIX))
}

/// A parsed recipe: its source and its steps (each checked, kept as written).
#[derive(Debug, Clone, PartialEq)]
pub struct Recipe {
    /// `source.path`, relative to the recipe's folder.
    pub source_path: String,
    /// `source.hash`.
    pub source_hash: String,
    /// The steps as written.
    pub steps: Vec<Value>,
}

impl Recipe {
    /// The recipe as JSON (form 1).
    pub fn to_json(&self) -> Value {
        serde_json::json!({
            "form": FORM,
            "source": {"path": self.source_path, "hash": self.source_hash},
            "steps": self.steps,
        })
    }

    /// The recipe's text: pretty JSON with a final newline.
    pub fn to_text(&self) -> String {
        let mut t = serde_json::to_string_pretty(&self.to_json()).unwrap_or_default();
        t.push('\n');
        t
    }
}

fn only_keys(obj: &Map<String, Value>, at: &str, allowed: &[&str]) -> Result<(), Loc> {
    for k in obj.keys() {
        if !allowed.contains(&k.as_str()) {
            return loc(
                format!("{at}/{k}"),
                format!("unknown key '{k}' (the keys here are {})", allowed.join(", ")),
            );
        }
    }
    Ok(())
}

/// Parse a recipe's text and check its form, source and every step's syntax.
pub fn parse(text: &str) -> Result<Recipe, Loc> {
    let v: Value = serde_json::from_str(text).map_err(|e| (String::new(), format!("not JSON: {e}")))?;
    let Some(o) = v.as_object() else {
        return loc("", "a recipe is a JSON object");
    };
    only_keys(o, "", &["form", "source", "steps"])?;
    if o.get("form").and_then(Value::as_u64) != Some(FORM) {
        return loc("/form", format!("form {FORM} is the only recipe form"));
    }
    let Some(s) = o.get("source").and_then(Value::as_object) else {
        return loc("/source", "an object {path, hash}");
    };
    only_keys(s, "/source", &["path", "hash"])?;
    let Some(path) = s.get("path").and_then(Value::as_str) else {
        return loc("/source/path", "a path relative to the recipe's folder");
    };
    check_source_path(path)?;
    let Some(hash) = s.get("hash").and_then(Value::as_str) else {
        return loc("/source/hash", "the source's hash, fnv64:<16 hex digits>");
    };
    if !(hash.len() == 22 && hash.starts_with("fnv64:") && hash[6..].bytes().all(|b| b.is_ascii_hexdigit())) {
        return loc("/source/hash", format!("'{hash}' is not fnv64:<16 hex digits>"));
    }
    let Some(steps) = o.get("steps").and_then(Value::as_array) else {
        return loc("/steps", "a list of steps");
    };
    for (k, st) in steps.iter().enumerate() {
        parse_step(k, st)?;
    }
    Ok(Recipe {
        source_path: path.to_string(),
        source_hash: hash.to_string(),
        steps: steps.clone(),
    })
}

/// The source path rule: relative, plain components only, not a recipe.
fn check_source_path(path: &str) -> Result<(), Loc> {
    let p = Path::new(path);
    if path.is_empty() || p.is_absolute() || path.contains(':') || path.starts_with('/') || path.starts_with('\\') {
        return loc(
            "/source/path",
            format!("'{path}' is not a path relative to the recipe's folder"),
        );
    }
    if !p.components().all(|c| matches!(c, Component::Normal(_))) || path.split(['/', '\\']).any(|c| c.is_empty()) {
        return loc(
            "/source/path",
            format!("'{path}' leaves the recipe's folder or has empty, '.' or '..' parts"),
        );
    }
    if is_recipe(p) {
        return loc(
            "/source/path",
            format!("'{path}' is a recipe; a recipe's source is a mesh"),
        );
    }
    Ok(())
}

/// The source of a recipe at `recipe_path`.
pub fn source_file(recipe_path: &Path, recipe: &Recipe) -> PathBuf {
    recipe_path.parent().unwrap_or(Path::new("")).join(&recipe.source_path)
}

/// The hash of a file (`fnv64:` of its bytes) or a folder (`fnv64:` of its sorted lines `<relative path>\0<file
/// hash>\n`, `/` between components): the value of `rcfd_project::filehash::hash_path`. Links are refused.
pub fn source_hash(path: &Path) -> Result<String, String> {
    let file_hash = |p: &Path| -> Result<String, String> {
        let b = std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
        Ok(format!("fnv64:{:016x}", fnv64(&b)))
    };
    let meta = std::fs::symlink_metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if meta.file_type().is_symlink() {
        return Err(format!("{}: a symbolic link is not hashed", path.display()));
    }
    if meta.is_file() {
        return file_hash(path);
    }
    let mut lines: Vec<(String, String)> = Vec::new();
    let mut stack = vec![(path.to_path_buf(), String::new())];
    while let Some((dir, rel)) = stack.pop() {
        let rd = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for e in rd {
            let e = e.map_err(|e| format!("{}: {e}", dir.display()))?;
            let p = e.path();
            let ft = e.file_type().map_err(|e| format!("{}: {e}", p.display()))?;
            let name = e.file_name().to_string_lossy().into_owned();
            let r = if rel.is_empty() { name } else { format!("{rel}/{name}") };
            if ft.is_symlink() {
                return Err(format!("{}: a symbolic link is not hashed", p.display()));
            } else if ft.is_dir() {
                stack.push((p, r));
            } else {
                lines.push((r, file_hash(&p)?));
            }
        }
    }
    lines.sort();
    let mut text = Vec::new();
    for (r, h) in &lines {
        text.extend_from_slice(r.as_bytes());
        text.push(0);
        text.extend_from_slice(h.as_bytes());
        text.push(b'\n');
    }
    Ok(format!("fnv64:{:016x}", fnv64(&text)))
}

/// Read a source mesh as a case's mesh build reads a mesh file: a folder by the OpenFOAM reader (its `polyMesh` folder
/// when it has one), a file with the container magic by the native reader, any other file by [`crate::read_msh_file`].
pub fn read_source(path: &Path) -> rcfd_core::Result<Mesh> {
    read_source_keeping(path, &mut None)
}

fn read_source_keeping(path: &Path, failed: &mut Option<MeshTopology>) -> rcfd_core::Result<Mesh> {
    if path.is_dir() {
        let sub = path.join("polyMesh");
        crate::openfoam::read_dir_keeping(if sub.is_dir() { &sub } else { path }, failed)
    } else if crate::native_mesh::has_magic(path) {
        crate::native_mesh::read_file_keeping(path, failed)?
            .mesh
            .ok_or_else(|| {
                rcfd_core::Error::Io(format!(
                    "{}: the native mesh file holds no finite-volume mesh",
                    path.display()
                ))
            })
    } else {
        crate::read_msh_keeping(path, failed).map(|(m, _)| m)
    }
}

/// A selector of form 1.
#[derive(Debug, Clone, PartialEq)]
enum Select {
    Cylinder {
        o: [f64; 3],
        a: [f64; 3],
        radius: f64,
        axial: Option<(f64, f64)>,
    },
    RadiusBand {
        o: [f64; 3],
        a: [f64; 3],
        r_min: f64,
        r_max: f64,
    },
    Box {
        min: [f64; 3],
        max: [f64; 3],
    },
    Union(Vec<String>),
    PlaneSide {
        p: [f64; 3],
        n: [f64; 3],
    },
    AdjacentZone(String),
}

#[derive(Debug, Clone, PartialEq)]
enum Step {
    CellZone { name: String, sel: Select },
    PatchSplit { name: String, patch: String, sel: Select },
}

fn num(o: &Map<String, Value>, at: &str, key: &str) -> Result<f64, Loc> {
    match o.get(key).and_then(Value::as_f64) {
        Some(x) if x.is_finite() => Ok(x),
        _ => loc(format!("{at}/{key}"), "a finite number"),
    }
}

fn vec3(o: &Map<String, Value>, at: &str, key: &str, default: Option<[f64; 3]>) -> Result<[f64; 3], Loc> {
    match o.get(key) {
        None if default.is_some() => Ok(default.unwrap_or_default()),
        Some(Value::Array(a)) if a.len() == 3 && a.iter().all(|x| x.as_f64().is_some_and(f64::is_finite)) => Ok([
            a[0].as_f64().unwrap_or(0.0),
            a[1].as_f64().unwrap_or(0.0),
            a[2].as_f64().unwrap_or(0.0),
        ]),
        _ => loc(format!("{at}/{key}"), "three finite numbers"),
    }
}

fn unit(v: [f64; 3], at: &str, key: &str) -> Result<[f64; 3], Loc> {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if n > 0.0 && n.is_finite() {
        Ok([v[0] / n, v[1] / n, v[2] / n])
    } else {
        loc(format!("{at}/{key}"), "a non-zero vector")
    }
}

fn name_list(o: &Map<String, Value>, at: &str) -> Result<Vec<String>, Loc> {
    let at = format!("{at}/zones");
    let Some(a) = o.get("zones").and_then(Value::as_array) else {
        return loc(at, "a list of two or more cell zone names");
    };
    let mut out: Vec<String> = Vec::new();
    for (i, z) in a.iter().enumerate() {
        match z.as_str() {
            Some(s) if !s.is_empty() && !out.iter().any(|x| x == s) => out.push(s.to_string()),
            _ => return loc(format!("{at}/{i}"), "a cell zone name, not given before"),
        }
    }
    if out.len() < 2 {
        return loc(at, "a union names two or more cell zones");
    }
    Ok(out)
}

fn parse_select(o: &Map<String, Value>, at: &str, cell: bool) -> Result<Select, Loc> {
    let by = o.get("by").and_then(Value::as_str).unwrap_or("");
    let kinds: &[&str] = if cell {
        &["cylinder", "radius_band", "box", "union"]
    } else {
        &["radius_band", "plane_side", "adjacent_zone"]
    };
    if !kinds.contains(&by) {
        return loc(
            format!("{at}/by"),
            format!(
                "'{by}' is not a selector of a {}: one of {}",
                if cell { "cell zone" } else { "patch split" },
                kinds.join(", ")
            ),
        );
    }
    let axis_keys = |extra: &[&'static str]| {
        let mut k = vec!["by", "origin", "axis"];
        k.extend_from_slice(extra);
        k
    };
    let z = [0.0, 0.0, 0.0];
    let e3 = [0.0, 0.0, 1.0];
    Ok(match by {
        "cylinder" => {
            only_keys(o, at, &axis_keys(&["radius", "axial"]))?;
            let radius = num(o, at, "radius")?;
            if radius <= 0.0 {
                return loc(format!("{at}/radius"), "a radius above 0");
            }
            let axial = match o.get("axial") {
                None => None,
                Some(Value::Array(a))
                    if a.len() == 2
                        && a.iter().all(|x| x.as_f64().is_some_and(f64::is_finite))
                        && a[0].as_f64() < a[1].as_f64() =>
                {
                    Some((a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(0.0)))
                }
                _ => return loc(format!("{at}/axial"), "two finite numbers [h0, h1] with h0 < h1"),
            };
            Select::Cylinder {
                o: vec3(o, at, "origin", Some(z))?,
                a: unit(vec3(o, at, "axis", Some(e3))?, at, "axis")?,
                radius,
                axial,
            }
        }
        "radius_band" => {
            only_keys(o, at, &axis_keys(&["r_min", "r_max"]))?;
            let (r_min, r_max) = (num(o, at, "r_min")?, num(o, at, "r_max")?);
            if r_min < 0.0 {
                return loc(format!("{at}/r_min"), "a radius of 0 or more");
            }
            if r_max <= r_min {
                return loc(format!("{at}/r_max"), "a radius above r_min");
            }
            Select::RadiusBand {
                o: vec3(o, at, "origin", Some(z))?,
                a: unit(vec3(o, at, "axis", Some(e3))?, at, "axis")?,
                r_min,
                r_max,
            }
        }
        "box" => {
            only_keys(o, at, &["by", "min", "max"])?;
            let (min, max) = (vec3(o, at, "min", None)?, vec3(o, at, "max", None)?);
            if (0..3).any(|i| min[i] > max[i]) {
                return loc(format!("{at}/max"), "max at or above min in each component");
            }
            Select::Box { min, max }
        }
        "union" => {
            only_keys(o, at, &["by", "zones"])?;
            Select::Union(name_list(o, at)?)
        }
        "plane_side" => {
            only_keys(o, at, &["by", "point", "normal"])?;
            Select::PlaneSide {
                p: vec3(o, at, "point", None)?,
                n: unit(vec3(o, at, "normal", None)?, at, "normal")?,
            }
        }
        _ => {
            only_keys(o, at, &["by", "zone"])?;
            match o.get("zone").and_then(Value::as_str) {
                Some(s) if !s.is_empty() => Select::AdjacentZone(s.to_string()),
                _ => return loc(format!("{at}/zone"), "a cell zone name"),
            }
        }
    })
}

/// Whether `name` is a region name of form 1: 1 to 64 of `A-Z a-z 0-9 _ - .`.
pub fn valid_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.')
}

fn parse_step(k: usize, v: &Value) -> Result<Step, Loc> {
    let at = format!("/steps/{k}");
    let Some(o) = v.as_object() else {
        return loc(at, "a step is an object {kind, name, ...}");
    };
    let kind = o.get("kind").and_then(Value::as_str).unwrap_or("");
    let keys: &[&str] = match kind {
        "cell_zone" => &["kind", "name", "select"],
        "patch_split" => &["kind", "name", "patch", "select"],
        _ => {
            return loc(
                format!("{at}/kind"),
                format!(
                    "'{kind}' is not a step kind of recipe form {FORM}: a step is {}; surface-to-volume steps are not part of the format",
                    STEP_KINDS.join(" or ")
                ),
            )
        }
    };
    only_keys(o, &at, keys)?;
    let name = match o.get("name").and_then(Value::as_str) {
        Some(n) if valid_name(n) => n.to_string(),
        _ => return loc(format!("{at}/name"), "a name of 1 to 64 of A-Z a-z 0-9 _ - ."),
    };
    let Some(so) = o.get("select").and_then(Value::as_object) else {
        return loc(format!("{at}/select"), "a selector object {by, ...}");
    };
    let sat = format!("{at}/select");
    Ok(if kind == "cell_zone" {
        Step::CellZone {
            name,
            sel: parse_select(so, &sat, true)?,
        }
    } else {
        let patch = match o.get("patch").and_then(Value::as_str) {
            Some(p) if !p.is_empty() => p.to_string(),
            _ => return loc(format!("{at}/patch"), "the name of the patch to split"),
        };
        Step::PatchSplit {
            name,
            patch,
            sel: parse_select(so, &sat, false)?,
        }
    })
}

/// `(h, r)` of point `x` about the axis `a` (unit) through `o`.
fn axial_radial(x: [f64; 3], o: [f64; 3], a: [f64; 3]) -> (f64, f64) {
    let d = [x[0] - o[0], x[1] - o[1], x[2] - o[2]];
    let h = d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
    let p = [d[0] - h * a[0], d[1] - h * a[1], d[2] - h * a[2]];
    (h, (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt())
}

/// Whether the centre `x` is taken by a geometric selector.
fn takes(sel: &Select, x: [f64; 3]) -> bool {
    match sel {
        Select::Cylinder { o, a, radius, axial } => {
            let (h, r) = axial_radial(x, *o, *a);
            r <= *radius && axial.map_or(true, |(h0, h1)| h0 <= h && h <= h1)
        }
        Select::RadiusBand { o, a, r_min, r_max } => {
            let (_, r) = axial_radial(x, *o, *a);
            *r_min <= r && r <= *r_max
        }
        Select::Box { min, max } => (0..3).all(|i| min[i] <= x[i] && x[i] <= max[i]),
        Select::PlaneSide { p, n } => (x[0] - p[0]) * n[0] + (x[1] - p[1]) * n[1] + (x[2] - p[2]) * n[2] > 0.0,
        Select::Union(_) | Select::AdjacentZone(_) => false,
    }
}

/// The region that already has `name`, if any: "patch", "cell zone" or "face zone".
fn used_by(mesh: &Mesh, name: &str) -> Option<&'static str> {
    if mesh.patches().iter().any(|p| p.name == name) {
        Some("patch")
    } else if mesh.cell_zones().iter().any(|z| z.name == name) {
        Some("cell zone")
    } else if mesh.face_zones().iter().any(|z| z.name == name) {
        Some("face zone")
    } else {
        None
    }
}

fn zone_cells<'m>(mesh: &'m Mesh, name: &str, at: &str) -> Result<&'m Zone, Loc> {
    mesh.cell_zone(name).ok_or_else(|| {
        let names: Vec<&str> = mesh.cell_zones().iter().map(|z| z.name.as_str()).collect();
        (
            at.to_string(),
            format!("no cell zone named '{name}' (the cell zones here: {names:?})"),
        )
    })
}

/// Rebuild `mesh` with its boundary faces regrouped (as `rcfd_mesh::edit`'s `regroup_boundary`): each group is a patch
/// template and the old face ids it takes, in order. Internal faces keep their ids; face zones are remapped.
fn regroup(mesh: &Mesh, groups: Vec<(Patch, Vec<usize>)>) -> rcfd_core::Result<Mesh> {
    let ni = mesh.n_internal_faces();
    let nf = mesh.n_faces();
    let mut topo: MeshTopology = mesh.topology().clone();
    let mut new_of_old: Vec<usize> = (0..nf).collect();
    let mut order: Vec<usize> = (0..ni).collect();
    let mut seen = vec![false; nf];
    let mut patches = Vec::new();
    for (mut patch, faces) in groups {
        patch.start = order.len();
        patch.size = faces.len();
        for f in faces {
            if f < ni || f >= nf || seen[f] {
                return Err(rcfd_core::Error::Mesh(
                    "recipe: a face listed twice or not a boundary face".into(),
                ));
            }
            seen[f] = true;
            new_of_old[f] = order.len();
            order.push(f);
        }
        patches.push(patch);
    }
    if order.len() != nf {
        return Err(rcfd_core::Error::Mesh(
            "recipe: the patches do not cover every boundary face".into(),
        ));
    }
    topo.face_offsets = vec![0];
    topo.face_points = Vec::with_capacity(mesh.topology().face_points.len());
    topo.owner = Vec::with_capacity(nf);
    for &old in &order {
        topo.face_points.extend_from_slice(mesh.face_points(old));
        topo.face_offsets.push(topo.face_points.len());
        topo.owner.push(mesh.owner()[old]);
    }
    topo.patches = patches;
    topo.face_zones = mesh
        .face_zones()
        .iter()
        .map(|z| {
            let mut ids: Vec<usize> = z.ids.iter().map(|&f| new_of_old[f]).collect();
            ids.sort_unstable();
            Zone {
                name: z.name.clone(),
                ids,
            }
        })
        .collect();
    Mesh::from_topology(topo)
}

/// Apply step `k` (already the `k`-th of its recipe) to `mesh`.
pub fn apply_step(mesh: Mesh, k: usize, step: &Value) -> Result<Mesh, (String, String)> {
    let st = parse_step(k, step)?;
    let at = format!("/steps/{k}");
    let sat = format!("{at}/select");
    let name = match &st {
        Step::CellZone { name, .. } | Step::PatchSplit { name, .. } => name,
    };
    if let Some(what) = used_by(&mesh, name) {
        return loc(
            format!("{at}/name"),
            format!("the name '{name}' is already used by a {what} of the mesh"),
        );
    }
    match st {
        Step::CellZone { name, sel } => {
            let ids: Vec<usize> = match &sel {
                Select::Union(zones) => {
                    let mut ids = Vec::new();
                    for (i, z) in zones.iter().enumerate() {
                        ids.extend_from_slice(&zone_cells(&mesh, z, &format!("{sat}/zones/{i}"))?.ids);
                    }
                    ids.sort_unstable();
                    ids.dedup();
                    ids
                }
                _ => (0..mesh.n_cells())
                    .filter(|&c| takes(&sel, mesh.cell_centres()[c]))
                    .collect(),
            };
            if ids.is_empty() {
                return loc(
                    sat,
                    format!("the selector takes no cell of the mesh's {} cells", mesh.n_cells()),
                );
            }
            let mut m = mesh;
            m.add_cell_zone(&name, ids).map_err(|e| (at, e.to_string()))?;
            Ok(m)
        }
        Step::PatchSplit { name, patch, sel } => {
            let Some(p) = mesh.patch(&patch) else {
                let names: Vec<&str> = mesh.patches().iter().map(|p| p.name.as_str()).collect();
                return loc(
                    format!("{at}/patch"),
                    format!("no patch named '{patch}' (the patches here: {names:?})"),
                );
            };
            if p.kind == PatchKind::Cyclic || p.periodic_with.is_some() || p.rotation.is_some() {
                return loc(
                    format!("{at}/patch"),
                    format!("'{patch}' is a periodic patch, which is not split"),
                );
            }
            let taken: Vec<usize> = match &sel {
                Select::AdjacentZone(z) => {
                    let zone = zone_cells(&mesh, z, &format!("{sat}/zone"))?;
                    p.faces()
                        .filter(|&f| zone.ids.binary_search(&mesh.owner()[f]).is_ok())
                        .collect()
                }
                _ => p.faces().filter(|&f| takes(&sel, mesh.face_centres()[f])).collect(),
            };
            if taken.is_empty() {
                return loc(
                    sat,
                    format!("the selector takes no face of the patch '{patch}' ({} faces)", p.size),
                );
            }
            let mut groups: Vec<(Patch, Vec<usize>)> = Vec::new();
            for q in mesh.patches() {
                if q.name == patch {
                    let rest: Vec<usize> = q.faces().filter(|f| taken.binary_search(f).is_err()).collect();
                    if !rest.is_empty() {
                        groups.push((q.clone(), rest));
                    }
                    let mut t = q.clone();
                    t.name = name.clone();
                    groups.push((t, taken.clone()));
                } else {
                    groups.push((q.clone(), q.faces().collect()));
                }
            }
            regroup(&mesh, groups).map_err(|e| (at, e.to_string()))
        }
    }
}

/// Build the mesh of the recipe text `text`, whose file is `recipe_path` (the source is found and its hash checked from
/// there): the source read and every step applied in order.
pub fn build(recipe_path: &Path, text: &str) -> Result<Mesh, RecipeError> {
    build_keeping(recipe_path, text, &mut None)
}

fn build_keeping(recipe_path: &Path, text: &str, failed: &mut Option<MeshTopology>) -> Result<Mesh, RecipeError> {
    let file = recipe_path.display().to_string();
    let fail = |(at, message): Loc| RecipeError {
        file: file.clone(),
        at,
        message,
    };
    let recipe = parse(text).map_err(fail)?;
    let src = source_file(recipe_path, &recipe);
    if !src.exists() {
        return Err(fail((
            "/source/path".into(),
            format!("no such file or folder: {}", src.display()),
        )));
    }
    let hash = source_hash(&src).map_err(|m| fail(("/source/path".into(), m)))?;
    if hash != recipe.source_hash {
        return Err(fail((
            "/source/hash".into(),
            format!(
                "the source {} has the hash {hash}, the recipe names {}: the source changed since the recipe was written",
                recipe.source_path, recipe.source_hash
            ),
        )));
    }
    let mut mesh =
        read_source_keeping(&src, failed).map_err(|e| fail(("/source/path".into(), format!("cannot be read: {e}"))))?;
    let lost = mesh.lost_faces().to_vec();
    for (k, st) in recipe.steps.iter().enumerate() {
        mesh = apply_step(mesh, k, st).map_err(fail)?;
    }
    Ok(mesh.with_lost_faces(lost))
}

/// Build the mesh of the recipe file at `path` ([`build`]).
pub fn build_file(path: &Path) -> Result<Mesh, RecipeError> {
    build_file_keeping(path, &mut None)
}

/// [`build_file`], keeping a source mesh that `Mesh::validate` refuses in `failed` (`Mesh::from_topology_keeping`; ADR 1298
/// D4). A step's own refusal is not kept.
pub fn build_file_keeping(path: &Path, failed: &mut Option<MeshTopology>) -> Result<Mesh, RecipeError> {
    let text = std::fs::read_to_string(path).map_err(|e| RecipeError {
        file: path.display().to_string(),
        at: String::new(),
        message: format!("cannot be read: {e}"),
    })?;
    build_keeping(path, &text, failed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn recipe(steps: Value) -> String {
        json!({"form": 1, "source": {"path": "m.msh", "hash": "fnv64:0123456789abcdef"}, "steps": steps}).to_string()
    }

    #[test]
    fn names_of_recipes() {
        assert!(is_recipe(Path::new("meshes/a.recipe.json")));
        assert!(is_recipe(Path::new("A.RECIPE.JSON")));
        assert!(!is_recipe(Path::new(".recipe.json")));
        assert!(!is_recipe(Path::new("a.json")));
        assert!(!is_recipe(Path::new("a.msh")));
    }

    #[test]
    fn parse_locates_each_refusal() {
        let at = |t: &str| parse(t).unwrap_err().0;
        assert_eq!(at("[]"), "");
        assert_eq!(at(r#"{"form": 2}"#), "/form");
        assert_eq!(at(&recipe(json!([{"kind": "extrude", "name": "a"}]))), "/steps/0/kind");
        assert_eq!(
            at(&recipe(json!([{"kind": "cell_zone", "name": "a", "selector": {}}]))),
            "/steps/0/selector"
        );
        assert_eq!(
            at(&recipe(
                json!([{"kind": "cell_zone", "name": "a b", "select": {"by": "box"}}])
            )),
            "/steps/0/name"
        );
        assert_eq!(
            at(&recipe(
                json!([{"kind": "cell_zone", "name": "a", "select": {"by": "plane_side"}}])
            )),
            "/steps/0/select/by"
        );
        assert_eq!(
            at(&recipe(
                json!([{"kind": "cell_zone", "name": "a", "select": {"by": "cylinder", "radius": 0}}])
            )),
            "/steps/0/select/radius"
        );
        assert_eq!(
            at(&recipe(
                json!([{"kind": "cell_zone", "name": "a", "select": {"by": "union", "zones": ["x"]}}])
            )),
            "/steps/0/select/zones"
        );
        let bad_path =
            json!({"form": 1, "source": {"path": "../m.msh", "hash": "fnv64:0123456789abcdef"}, "steps": []});
        assert_eq!(at(&bad_path.to_string()), "/source/path");
        let ok = recipe(json!([{"kind": "patch_split", "name": "a", "patch": "p",
            "select": {"by": "radius_band", "r_min": 0, "r_max": 1}}]));
        let r = parse(&ok).unwrap();
        assert_eq!(r.steps.len(), 1);
        assert_eq!(parse(&r.to_text()).unwrap(), r);
    }

    #[test]
    fn geometric_tests() {
        let c = Select::Cylinder {
            o: [0.0; 3],
            a: [0.0, 0.0, 1.0],
            radius: 1.0,
            axial: Some((0.0, 1.0)),
        };
        assert!(takes(&c, [0.6, 0.8, 0.5]));
        assert!(!takes(&c, [0.6, 0.8, 1.5]));
        assert!(!takes(&c, [0.7, 0.8, 0.5]));
        let p = Select::PlaneSide {
            p: [0.0; 3],
            n: [1.0, 0.0, 0.0],
        };
        assert!(takes(&p, [1e-9, 5.0, 5.0]));
        assert!(!takes(&p, [0.0, 5.0, 5.0]));
    }
}
