//! F-1118 (ADR 1301): set-ups whose regions do not take part in the physics that uses them. VC261 a pair or coupling with
//! an excluded region, VC262 a pair on a piece that an exclusion cuts off, VC263 a rigid region with no deformable
//! neighbour that nothing holds, VC264 a motion's inertia from elements that are excluded or load-only, VC265 a boundary
//! condition or source on an excluded region. The faults that the builds refuse in full keep their diagnostics only.

use super::{diag, strings, walk, Input};
use crate::case::{locate_line, Case};
use crate::solid_case::SolidCase;
use rcfd_core::vec3::{cross, dot, norm, scale, sub, unit, Vec3};
use rcfd_fem::mesh::SolidMesh;
use rcfd_mesh::mesh::Mesh;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

const EXCLUDED_SETS: &str = "mesh.excluded_sets";
/// The radius and height within which two nodes of a cyclic pair are partners, over the size of the mesh (ADR 1301 D3).
const PARTNER_TOL: f64 = 1e-6;

/// A diagnostic of this module with the line of its key.
fn coded(
    input: &Input,
    code: &str,
    severity: &str,
    path: &str,
    region: &str,
    message: String,
    suggestion: &str,
) -> Value {
    let mut v = diag(
        code,
        severity,
        "participation",
        path,
        Some(region.into()),
        message,
        suggestion.into(),
    );
    if let Some(l) = (!input.is_json).then(|| locate_line(input.text, path)).flatten() {
        v["line"] = json!(l);
    }
    v
}

fn text<'v>(v: &'v Value, path: &str) -> &'v str {
    walk(v, path).and_then(Value::as_str).unwrap_or_default()
}

/// The names of the table at `path`, in order.
fn names(v: &Value, path: &str) -> Vec<String> {
    let table = walk(v, path).and_then(Value::as_object);
    let mut out: Vec<String> = table.into_iter().flat_map(|t| t.keys().cloned()).collect();
    out.sort();
    out
}

// ---- the flow ----

/// The flow mesh before `mesh.exclude` and `mesh.interfaces`, and its excluded cells (ADR 1301 D2).
pub(crate) struct ExcludedFlow {
    mesh: Mesh,
    zones: Vec<String>,
    gone: Vec<bool>,
}

impl ExcludedFlow {
    /// `None` for a case that excludes nothing, or whose mesh does not build.
    pub(crate) fn of(case: &Case) -> Option<ExcludedFlow> {
        let zones = crate::mesh_exclude::zones(case);
        if zones.is_empty() {
            return None;
        }
        let mut raw = case.clone();
        for n in names(&case.tree.to_json(), "mesh.interfaces") {
            raw.tree.remove_named("mesh.interfaces", &n).ok()?;
        }
        let built = catch_unwind(AssertUnwindSafe(|| crate::sim::build_untransformed_mesh(&raw)));
        let mesh = built.ok()?.ok()?;
        let mut gone = vec![false; mesh.n_cells()];
        for z in &zones {
            mesh.cell_zone(z)?.ids.iter().for_each(|&c| gone[c] = true);
        }
        Some(ExcludedFlow { mesh, zones, gone })
    }

    /// Why nothing is left of the region of the cells `cells`; `None` when a cell is left or there is none.
    fn why(&self, what: &str, mut cells: impl Iterator<Item = usize> + Clone) -> Option<String> {
        if cells.clone().next().is_none() || !cells.clone().all(|c| self.gone[c]) {
            return None;
        }
        let zone = |z: &&String| {
            let ids = self.mesh.cell_zone(z).map(|z| z.ids.as_slice()).unwrap_or_default();
            cells.any(|c| ids.contains(&c))
        };
        let zones: Vec<&str> = self.zones.iter().filter(zone).map(String::as_str).collect();
        Some(format!(
            "{what} lies in the excluded cell zone '{}' ({})",
            zones.join("', '"),
            crate::mesh_exclude::ZONES
        ))
    }

    /// Why nothing is left of the patch `name`.
    pub(crate) fn patch(&self, name: &str) -> Option<String> {
        let p = self.mesh.patch(name)?;
        self.why(&format!("the patch '{name}'"), p.faces().map(|f| self.mesh.owner()[f]))
    }

    /// Why nothing is left of the cell zone `name`.
    fn zone(&self, name: &str) -> Option<String> {
        let z = self.mesh.cell_zone(name)?;
        self.why(&format!("the cell zone '{name}'"), z.ids.iter().copied())
    }
}

/// VC261 of a flow case: the pairs and couplings with an excluded region.
fn excluded_pairs(ex: &ExcludedFlow, settings: &Value, input: &Input, out: &mut Vec<Value>) {
    let mut report = |path: String, why: Option<String>| -> bool {
        let Some(why) = why else { return false };
        out.push(coded(
            input,
            "VC261",
            "error",
            &path,
            text(settings, &path),
            format!("{why}, so the pair or coupling has nothing on this side"),
            "take the zone out of mesh.exclude.zones, or remove the entry",
        ));
        true
    };
    let patch = |path: &str| ex.patch(text(settings, path));
    for n in names(settings, "mesh.periodic_pairs") {
        for end in ["a", "b"] {
            let path = format!("mesh.periodic_pairs.{n}.{end}");
            let why = patch(&path);
            report(path, why);
        }
    }
    for n in names(settings, "mesh.interfaces") {
        let at = |k: &str| format!("mesh.interfaces.{n}.{k}");
        if !report(at("rotor_zone"), ex.zone(text(settings, &at("rotor_zone")))) {
            report(at("rotor_patch"), patch(&at("rotor_patch")));
        }
        report(at("stator_patch"), patch(&at("stator_patch")));
    }
    if walk(settings, "mixing_plane.enabled") == Some(&json!(true)) {
        for end in ["mixing_plane.upstream_patch", "mixing_plane.downstream_patch"] {
            report(end.into(), patch(end));
        }
    }
    for n in names(settings, "solids") {
        if text(settings, &format!("solids.{n}.zone")) == "cell_zone" {
            let path = format!("solids.{n}.cell_zone");
            let why = ex.zone(text(settings, &path));
            report(path, why);
        }
    }
}

/// VC265: the boundary conditions and the sources on an excluded region.
fn excluded_loads(ex: &ExcludedFlow, settings: &Value, input: &Input, out: &mut Vec<Value>) {
    let mut found: Vec<(String, String, String)> = Vec::new();
    for n in names(settings, "boundaries") {
        if let Some(why) = ex.patch(&n) {
            found.push((format!("boundaries.{n}"), n, why));
        }
    }
    for n in names(settings, "sources") {
        if text(settings, &format!("sources.{n}.zone")) != "cell_zone" {
            continue;
        }
        let path = format!("sources.{n}.cell_zone");
        let zone = text(settings, &path);
        if let Some(why) = ex.zone(zone) {
            found.push((path, zone.into(), why));
        }
    }
    for (path, region, why) in found {
        out.push(coded(
            input,
            "VC265",
            "error",
            &path,
            &region,
            format!("{why}, so the entry acts on nothing"),
            "remove the entry, or take the zone out of mesh.exclude.zones",
        ));
    }
}

/// VC264: the solved motions whose inertia comes from elements that the solid case leaves out (ADR 1301 D1, D7).
fn inertia_left_out(settings: &Value, input: &Input, out: &mut Vec<Value>) {
    for n in names(settings, "motions") {
        let from = format!("motions.{n}.inertia_from");
        let (file, set) = (
            text(settings, &format!("{from}.solid_case")),
            text(settings, &format!("{from}.set")),
        );
        if text(settings, &format!("motions.{n}.kind")) != "solved" || file.is_empty() || set.is_empty() {
            continue;
        }
        let read = || linked_solid(input, &format!("{from}.solid_case"), file);
        let Ok(Some(solid)) = catch_unwind(AssertUnwindSafe(read)) else {
            continue;
        };
        let elements = solid.mesh.element_set(set).unwrap_or_default();
        let count = |flags: &[bool]| elements.iter().filter(|&&e| flags[e]).count();
        let (excluded, load_only) = (count(&solid.excluded), count(&solid.load_only));
        let left = elements.iter().filter(|&&e| solid.stays(e)).count();
        if left == elements.len() {
            continue;
        }
        let keys: Vec<String> = [(excluded, EXCLUDED_SETS), (load_only, "load_only")]
            .iter()
            .filter(|(k, _)| *k > 0)
            .map(|(k, key)| format!("{k} by {key}"))
            .collect();
        let (severity, what) = if left == 0 {
            ("error", "the motion has no inertia it can take".to_string())
        } else {
            ("warning", format!("the inertia is that of the other {left} alone"))
        };
        out.push(coded(
            input,
            "VC264",
            severity,
            &format!("{from}.set"),
            set,
            format!(
                "{} of the {} elements of the set '{set}' are not in the structure of {file} ({}): {what}",
                elements.len() - left,
                elements.len(),
                keys.join(", ")
            ),
            "name a set of elements that the solid case keeps, name a solid case that keeps them, or give inertia",
        ));
    }
}

/// The solid case `file` that the flow case names at `key`; `None` when a file is refused or does not read.
fn linked_solid(input: &Input, key: &str, file: &str) -> Option<Solid> {
    (input.confine)(key, file).ok()?;
    let path = input.base_dir.join(file);
    let text_of = std::fs::read_to_string(&path).ok()?;
    let case = SolidCase::parse_toml_in(&text_of, path.parent()?).ok()?;
    let settings = case.tree.to_json();
    if text(&settings, "mesh.source") == "file" {
        // as the flow case's own folder sees it
        let mesh = Path::new(file).parent()?.join(text(&settings, "mesh.file"));
        (input.confine)("mesh.file", &mesh.to_string_lossy().replace('\\', "/")).ok()?;
    }
    Solid::of(&case, &text_of)
}

/// The checks of a flow case whose mesh was built (ADR 1301).
pub(super) fn flow(case: &Case, settings: &Value, input: &Input, out: &mut Vec<Value>) {
    if let Some(ex) = ExcludedFlow::of(case) {
        excluded_pairs(&ex, settings, input, out);
        excluded_loads(&ex, settings, input, out);
    }
    inertia_left_out(settings, input, out);
}

// ---- the solid ----

/// A solid case's file and its whole mesh, with the elements that are not in the structure.
pub(crate) struct Solid {
    file: Value,
    mesh: SolidMesh,
    excluded: Vec<bool>,
    load_only: Vec<bool>,
}

/// The nodes that a table of the file holds: table, key of the set.
const HOLDING: [(&str, &str); 4] = [
    ("constraints", "set"),
    ("linear_constraints", "set"),
    ("supports", "set"),
    ("superelements", "set"),
];

impl Solid {
    /// The case `case` of the text `text_of`; `None` when its mesh or its node sets cannot be made.
    pub(crate) fn of(case: &SolidCase, text_of: &str) -> Option<Solid> {
        let file = crate::features::solid_settings(text_of).ok()?;
        let mesh = case.mesh_with_sets().ok()?;
        let flags = |sets: Vec<String>| {
            let mut out = vec![false; mesh.n_elements()];
            for s in sets {
                let ids = mesh.element_set(&s).unwrap_or_default();
                ids.iter().for_each(|&e| out[e] = true);
            }
            out
        };
        let excluded = flags(walk(&file, EXCLUDED_SETS).map(strings).unwrap_or_default());
        let entries = names(&file, "load_only").into_iter();
        let load_only = flags(
            entries
                .map(|n| text(&file, &format!("load_only.{n}.element_set")).into())
                .collect(),
        );
        Some(Solid {
            file,
            mesh,
            excluded,
            load_only,
        })
    }

    /// Whether the element `e` is in the structure.
    fn stays(&self, e: usize) -> bool {
        !self.excluded[e] && !self.load_only[e]
    }

    /// Whether every face of the surface set `set` is on an excluded element.
    pub(crate) fn surface_excluded(&self, set: &str) -> bool {
        let faces = self.mesh.surface_set(set).unwrap_or_default();
        !faces.is_empty() && faces.iter().all(|f| self.excluded[f.element])
    }

    /// The nodes of the faces of `set` on elements for which `on` holds.
    fn surface_nodes(&self, set: &str, on: impl Fn(usize) -> bool) -> Vec<usize> {
        let faces = self.mesh.surface_set(set).unwrap_or_default().iter();
        faces
            .filter(|f| on(f.element))
            .flat_map(|&f| self.mesh.face_nodes(f))
            .collect()
    }

    fn cyclic(&self) -> Option<[&str; 2]> {
        let c = self.file.get("cyclic")?;
        let end = |k: &str, default| c.get(k).and_then(Value::as_str).unwrap_or(default);
        Some([end("low", "ymin"), end("high", "ymax")])
    }

    /// The nodes that something outside the elements holds (ADR 1301 D3).
    fn held(&self) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        for (table, key) in HOLDING {
            for n in names(&self.file, table) {
                let at = |k: &str| text(&self.file, &format!("{table}.{n}.{k}"));
                if table == "supports" && at("kind") == "foundation" {
                    out.extend(self.surface_nodes(at(key), |_| true));
                } else {
                    out.extend(self.mesh.node_set(at(key)).unwrap_or_default());
                }
            }
        }
        let interface = self.mesh.node_set(text(&self.file, "reduction.interface"));
        out.extend(interface.unwrap_or_default());
        out
    }

    /// The nodes of the elements for which `on` holds.
    fn nodes_of(&self, on: impl Fn(usize) -> bool) -> BTreeSet<usize> {
        let elements = (0..self.mesh.n_elements()).filter(|&e| on(e));
        elements
            .flat_map(|e| self.mesh.element_nodes(e).iter().copied())
            .collect()
    }

    /// The rigid sets of the model: path, name of the region, nodes in the structure.
    fn rigid(&self) -> Vec<(String, String, BTreeSet<usize>)> {
        let kept = self.nodes_of(|e| self.stays(e));
        let mut out = Vec::new();
        for n in names(&self.file, "rigid_sets") {
            let at = |k: &str| format!("rigid_sets.{n}.{k}");
            let region = text(&self.file, &at("element_set"));
            let (path, name, nodes) = if region.is_empty() {
                let set = text(&self.file, &at("set"));
                let nodes = self.mesh.node_set(set).unwrap_or_default().iter().copied();
                (at("set"), set, nodes.filter(|a| kept.contains(a)).collect())
            } else {
                let ids: BTreeSet<usize> = self
                    .mesh
                    .element_set(region)
                    .unwrap_or_default()
                    .iter()
                    .copied()
                    .collect();
                let nodes = self.nodes_of(|e| ids.contains(&e) && self.stays(e));
                (at("element_set"), region, nodes)
            };
            out.push((path, name.to_string(), nodes));
        }
        out
    }

    /// The partners of the cyclic pair: nodes at the same radius and height about its axis (ADR 1301 D3).
    fn partners(&self) -> Vec<(usize, usize)> {
        let Some(ends) = self.cyclic() else {
            return Vec::new();
        };
        let vector = |k: &str, default: Vec3| {
            let v = walk(&self.file, k).and_then(Value::as_array);
            let v: Vec<f64> = v.into_iter().flatten().filter_map(Value::as_f64).collect();
            <Vec3>::try_from(v).unwrap_or(default)
        };
        let axis = unit(vector("cyclic.axis", [0.0, 0.0, 1.0]));
        let origin = vector("cyclic.origin", [0.0; 3]);
        let points = self.mesh.nodes();
        let size = points.iter().map(|&p| norm(sub(p, origin))).fold(0.0, f64::max);
        let h = PARTNER_TOL * size.max(f64::MIN_POSITIVE);
        let mut at: HashMap<[i64; 2], usize> = HashMap::new();
        let mut out = Vec::new();
        for a in ends.iter().flat_map(|s| self.surface_nodes(s, |_| true)) {
            let d = sub(points[a], origin);
            let z = dot(d, axis);
            let r = norm(cross(axis, sub(d, scale(axis, z))));
            let (i, j) = ((r / h).floor() as i64, (z / h).floor() as i64);
            for key in [[i, j], [i + 1, j], [i, j + 1], [i + 1, j + 1]] {
                out.push((*at.entry(key).or_insert(a), a));
            }
        }
        out
    }

    /// A representative node of the piece of every node, joined through the elements for which `on` holds, the rigid sets
    /// and the cyclic partners.
    fn pieces(&self, on: impl Fn(usize) -> bool) -> Vec<usize> {
        let mut p: Vec<usize> = (0..self.mesh.nodes().len()).collect();
        for e in (0..self.mesh.n_elements()).filter(|&e| on(e)) {
            let ids = self.mesh.element_nodes(e);
            ids.iter().for_each(|&a| super::unite(&mut p, ids[0], a));
        }
        for (_, _, nodes) in self.rigid() {
            if let Some(&first) = nodes.first() {
                nodes.iter().for_each(|&a| super::unite(&mut p, first, a));
            }
        }
        for (a, b) in self.partners() {
            super::unite(&mut p, a, b);
        }
        (0..p.len()).map(|a| super::find(&mut p, a)).collect()
    }

    /// The faces of the surface set `set` on pieces that nothing holds and that were held before the exclusion, and the
    /// faces of the set in the structure (ADR 1301 D3).
    pub(crate) fn cut_off(&self, set: &str) -> (usize, usize) {
        let kept = self.nodes_of(|e| self.stays(e));
        let held = self.held();
        let roots = |p: &[usize], on: &dyn Fn(&usize) -> bool| -> BTreeSet<usize> {
            held.iter().filter(|a| on(a)).map(|&a| p[a]).collect()
        };
        let after = self.pieces(|e| self.stays(e));
        let before = self.pieces(|e| !self.load_only[e]);
        let held_after = roots(&after, &|a| kept.contains(a));
        let held_before = roots(&before, &|_| true);
        let faces = self.mesh.surface_set(set).unwrap_or_default().iter();
        let faces: Vec<usize> = faces
            .filter(|f| self.stays(f.element))
            .filter_map(|&f| self.mesh.face_nodes(f).first().copied())
            .collect();
        let cut = |a: &&usize| !held_after.contains(&after[**a]) && held_before.contains(&before[**a]);
        (faces.iter().filter(cut).count(), faces.len())
    }

    /// VC262 of the cyclic pair.
    fn cyclic_cut_off(&self, input: &Input, out: &mut Vec<Value>) {
        let Some([low, _]) = self.cyclic().filter(|_| self.excluded.contains(&true)) else {
            return;
        };
        let (cut, all) = self.cut_off(low);
        if cut > 0 {
            out.push(coded(
                input,
                "VC262",
                "error",
                "cyclic.low",
                low,
                format!(
                    "{cut} of the {all} faces of the cyclic pair's surface set '{low}' are on a part that only excluded \
                     elements ({EXCLUDED_SETS}) connected to what holds the model: nothing holds that part"
                ),
                "exclude the part too, hold it by a constraint, or keep the elements that connect it",
            ));
        }
    }

    /// VC263 of every rigid set alone (ADR 1301 D4).
    fn rigid_alone(&self, input: &Input, out: &mut Vec<Value>) {
        let free = walk(&self.file, "analysis.free_free") == Some(&json!(true))
            || text(&self.file, "nonlinear.study") == "transient";
        let rigid = self.rigid();
        if free || rigid.is_empty() {
            return;
        }
        let mut held = self.held();
        for s in self.cyclic().iter().flatten() {
            held.extend(self.surface_nodes(s, |_| true));
        }
        for (path, name, nodes) in rigid.iter().filter(|r| !r.2.is_empty()) {
            // the rigid sets that share a node, directly or through another
            let mut group = nodes.clone();
            loop {
                let before = group.len();
                for (_, _, other) in rigid.iter().filter(|r| !r.2.is_disjoint(&group)).collect::<Vec<_>>() {
                    group.extend(other);
                }
                if group.len() == before {
                    break;
                }
            }
            let neighbour = (0..self.mesh.n_elements()).filter(|&e| self.stays(e)).any(|e| {
                let ids = self.mesh.element_nodes(e);
                let inside = ids.iter().filter(|a| group.contains(a)).count();
                inside > 0 && inside < ids.len()
            });
            if neighbour || !held.is_disjoint(&group) {
                continue;
            }
            out.push(coded(
                input,
                "VC263",
                "error",
                path,
                name,
                format!(
                    "the rigid region '{name}' ({} nodes) shares no node with a deformable element of the structure and no \
                     constraint or support holds a node of it: it is free to move",
                    nodes.len()
                ),
                "constrain the region, connect it to deformable elements by common nodes, or leave it out (mesh.excluded_sets)",
            ));
        }
    }
}

/// The checks of a solid case that builds (ADR 1301).
pub(super) fn solid(case: &SolidCase, input: &Input, out: &mut Vec<Value>) {
    let Ok(file) = crate::features::solid_settings(input.text) else {
        return;
    };
    let cut = file.get("cyclic").is_some() && walk(&file, EXCLUDED_SETS).is_some();
    if !cut && file.get("rigid_sets").is_none() {
        return;
    }
    let found = catch_unwind(AssertUnwindSafe(|| {
        let mut found = Vec::new();
        if let Some(s) = Solid::of(case, input.text) {
            s.cyclic_cut_off(input, &mut found);
            s.rigid_alone(input, &mut found);
        }
        found
    }));
    out.extend(found.unwrap_or_default());
}
