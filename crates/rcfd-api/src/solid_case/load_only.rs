//! F-1122 (ADR 1282): `[load_only.<name>]` with `element_set` makes an element set carry loads and mass but no stiffness.
//!
//! The table is taken out of the parsed file and checked by a schema of its own ([`load_only_schema`], D1). `build` replaces
//! the model by the structure (D2): the mesh without those elements and without the nodes only they have. The mass of each
//! connected part goes as point masses to the nodes the part shares with deformable elements (D3 to D5), and a surface or
//! nodal load on the part is moved to them with its resultant force and moment (D6). A case without the table takes every
//! path it took before.
//!
//! `mesh.excluded_sets` (F-1120) is applied first: the whole mesh of this module is the mesh it leaves (ADR 1285).

use super::{diag, sorted_names, str_at, strings, Diagnostic, SolidCase, SolidSetup};
use rcfd_core::settings::Schema;
use rcfd_core::vec3::{cross, dot, norm, sub, Vec3};
use rcfd_fem::element::element_for;
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::{ElementKind, FaceRef, FemError, Load, SolidMesh, SolidModel};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

/// The tables of the file whose use with point masses is not checked (D7, "Refusals").
const REFUSED_TABLES: [&str; 10] = [
    "rotating",
    "cyclic",
    "cyclic_modal",
    "nonlinear",
    "time_stepping",
    "fatigue",
    "random_vibration",
    "radiated_sound",
    "reduction",
    "superelements",
];

/// The tables whose entries hold the nodes or faces of their `set`.
const HOLDING_TABLES: [&str; 4] = ["constraints", "linear_constraints", "rigid_sets", "supports"];

/// The schema of `[load_only.<name>]` (D1), as the table `load_only` of an object.
pub fn load_only_schema() -> Schema {
    let entry = Schema::object()
        .doc("An element set without stiffness (F-1122, ADR 1282)")
        .field("element_set", Schema::string("").doc("The element set (required)"));
    Schema::object()
        .doc("The load-only element sets of a solid case file (F-1122, ADR 1282)")
        .field(
            "load_only",
            Schema::named(entry).doc(
                "Element sets that give no stiffness: their mass goes to the nodes they share with other elements, and \
                 the loads on them are moved there with their force and moment",
            ),
        )
}

/// The parsed file without `[load_only]` and that table alone (as `{"load_only": ...}`); `(None, None)` without it.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let Some(v) = raw.get("load_only") else {
        return (None, None);
    };
    let mut main = raw.clone();
    if let Some(m) = main.as_object_mut() {
        m.remove("load_only");
    }
    (Some(main), Some(json!({ "load_only": v })))
}

/// An entry's name and the elements of its set.
type Entry = (String, Vec<usize>);

/// One connected part of a load-only entry (D3).
struct Part {
    /// The nodes it shares with deformable elements, by their number in the whole mesh, with their weights (D4).
    shared: Vec<(usize, f64)>,
    /// The weighted centre of the shared nodes.
    centre: Vec3,
    /// `J` of D6.
    j: [Vec3; 3],
}

/// The load-only entries of a built case: what the loads need.
pub(super) struct LoadOnly {
    /// The whole mesh, without materials, constraints and loads.
    whole: SolidModel,
    /// Whether each element of the whole mesh is load-only.
    is_load_only: Vec<bool>,
    /// The number in the structure of each node of the whole mesh.
    kept: Vec<Option<usize>>,
    /// The part of each removed node.
    part_of: Vec<Option<usize>>,
    parts: Vec<Part>,
    /// The report's `load_only` (D7).
    pub(super) report: Value,
}

/// The connected parts of `elements` (those joined by a common node), in the order of their first element.
fn connected(mesh: &SolidMesh, elements: &[usize]) -> Vec<Vec<usize>> {
    let mut at_node: Vec<Vec<usize>> = vec![Vec::new(); mesh.nodes().len()];
    for (k, &e) in elements.iter().enumerate() {
        for &n in mesh.element_nodes(e) {
            at_node[n].push(k);
        }
    }
    let mut seen = vec![false; elements.len()];
    let mut out = Vec::new();
    for first in 0..elements.len() {
        if std::mem::replace(&mut seen[first], true) {
            continue;
        }
        let mut part = vec![first];
        let mut next = 0;
        while next < part.len() {
            for &n in mesh.element_nodes(elements[part[next]]) {
                for k in std::mem::take(&mut at_node[n]) {
                    if !std::mem::replace(&mut seen[k], true) {
                        part.push(k);
                    }
                }
            }
            next += 1;
        }
        part.sort_unstable();
        out.push(part.into_iter().map(|k| elements[k]).collect());
    }
    out
}

impl Part {
    /// The part of `elements` with its mass (D4, D5); `None` when it shares no node with a deformable element.
    fn new(
        mesh: &SolidMesh,
        elements: &[usize],
        deformable: &[bool],
        density: impl Fn(usize) -> f64,
    ) -> Result<Option<(Part, f64)>, FemError> {
        let nodes: BTreeSet<usize> = elements
            .iter()
            .flat_map(|&e| mesh.element_nodes(e).iter().copied())
            .filter(|&n| deformable[n])
            .collect();
        if nodes.is_empty() {
            return Ok(None);
        }
        let nodes: Vec<usize> = nodes.into_iter().collect();
        let mut s = vec![0.0; nodes.len()];
        let mut mass = 0.0;
        for &e in elements {
            let element = element_for(mesh.element_kind(e));
            let ids = mesh.element_nodes(e);
            let coords: Vec<Vec3> = ids.iter().map(|&n| mesh.nodes()[n]).collect();
            for ip in element.integration_points(&coords, element.mass_rule())? {
                mass += density(e) * ip.weight;
                for (n, na) in ids.iter().zip(&ip.geometry.n) {
                    if let Ok(k) = nodes.binary_search(n) {
                        s[k] += ip.weight * na * na;
                    }
                }
            }
        }
        let total: f64 = s.iter().sum();
        let shared: Vec<(usize, f64)> = nodes.into_iter().zip(s.iter().map(|v| v / total)).collect();
        let mut centre = [0.0; 3];
        for &(n, w) in &shared {
            for (c, x) in centre.iter_mut().zip(mesh.nodes()[n]) {
                *c += w * x;
            }
        }
        let mut j = [[0.0; 3]; 3];
        for &(n, w) in &shared {
            let r = sub(mesh.nodes()[n], centre);
            for (i, row) in j.iter_mut().enumerate() {
                for (k, v) in row.iter_mut().enumerate() {
                    *v += w * (if i == k { dot(r, r) } else { 0.0 } - r[i] * r[k]);
                }
            }
        }
        Ok(Some((Part { shared, centre, j }, mass)))
    }

    /// `b` of `J b = moment` (D6); `None` when `J` is singular.
    fn solve(&self, moment: Vec3) -> Option<Vec3> {
        let [a, b, c] = self.j;
        let det = dot(a, cross(b, c));
        let trace = a[0] + b[1] + c[2];
        if det <= 1e-12 * trace.powi(3) {
            return None;
        }
        // The rows of the symmetric J are its columns: Cramer's rule.
        Some([
            dot(moment, cross(b, c)) / det,
            dot(a, cross(moment, c)) / det,
            dot(a, cross(b, moment)) / det,
        ])
    }
}

/// The structure (D2): the mesh of the elements and nodes that stay, with what stays of every set.
fn structure(mesh: &SolidMesh, gone: &[bool], kept: &[Option<usize>]) -> Result<SolidMesh, FemError> {
    let nodes = kept.iter().zip(mesh.nodes()).filter(|(k, _)| k.is_some());
    let mut out = SolidMesh::new(nodes.map(|(_, p)| *p).collect())?;
    let mut element = 0;
    let mut stays: Vec<Option<usize>> = Vec::with_capacity(gone.len());
    let mut count = 0;
    for block in mesh.blocks() {
        let mut conn = Vec::new();
        for ids in block.connectivity().chunks(block.kind().nodes_per_element()) {
            stays.push((!gone[element]).then_some(count));
            if !gone[element] {
                conn.extend(ids.iter().filter_map(|&n| kept[n]));
                count += 1;
            }
            element += 1;
        }
        if conn.is_empty() {
            continue;
        }
        let b = out.add_block(block.kind(), conn)?;
        if let Some(p) = block.property() {
            out.set_block_property(b, p.clone())?;
        }
        if let Some(r) = block.shell_orientation() {
            out.set_shell_orientation(b, r)?;
        }
    }
    for name in mesh.node_set_names() {
        let set: Vec<usize> = mesh
            .node_set(name)
            .into_iter()
            .flatten()
            .filter_map(|&n| kept[n])
            .collect();
        if !set.is_empty() {
            out.add_node_set(name, set)?;
        }
    }
    for name in mesh.element_set_names() {
        let set: Vec<usize> = mesh
            .element_set(name)
            .into_iter()
            .flatten()
            .filter_map(|&e| stays[e])
            .collect();
        if !set.is_empty() {
            out.add_element_set(name, set)?;
        }
    }
    for name in mesh.surface_set_names() {
        let faces = mesh.surface_set(name).into_iter().flatten();
        let set: Vec<FaceRef> = faces
            .filter_map(|f| stays[f.element].map(|element| FaceRef { element, face: f.face }))
            .collect();
        if !set.is_empty() {
            out.add_surface_set(name, set)?;
        }
    }
    Ok(out)
}

impl SolidCase {
    /// The problems of `[load_only]` that need no mesh.
    pub(super) fn load_only_errors(&self) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        let names = sorted_names(&self.raw["load_only"]);
        for name in &names {
            if str_at(&self.raw["load_only"][name], "element_set").is_empty() {
                let path = format!("load_only.{name}.element_set");
                out.push(diag(&self.text, &path, "required: the element set without stiffness"));
            }
        }
        if !names.is_empty() {
            for table in REFUSED_TABLES.into_iter().filter(|k| self.given(k)) {
                let m = format!("[{table}] is not available with [load_only] (ADR 1282)");
                out.push(diag(&self.text, table, m));
            }
        }
        out
    }

    /// Whether `mesh.excluded_sets` names a set (ADR 1285 D2).
    fn excludes(&self) -> bool {
        !strings(&self.raw["mesh"], "excluded_sets").is_empty()
    }

    /// The element set of each entry and whether each element is load-only.
    fn load_only_sets(&self, mesh: &SolidMesh) -> Result<(Vec<Entry>, Vec<bool>), Vec<Diagnostic>> {
        let absent = if self.excludes() {
            "is not in the mesh that mesh.excluded_sets leaves"
        } else {
            "does not exist"
        };
        let mut errs = Vec::new();
        let mut entries: Vec<Entry> = Vec::new();
        let mut owner: Vec<Option<usize>> = vec![None; mesh.n_elements()];
        for name in sorted_names(&self.raw["load_only"]) {
            let mut refuse = |m: String| errs.push(diag(&self.text, &format!("load_only.{name}.element_set"), m));
            let set = str_at(&self.raw["load_only"][&name], "element_set");
            let Some(elements) = mesh.element_set(set) else {
                let known: Vec<&str> = mesh.element_set_names().collect();
                refuse(format!(
                    "element set '{set}' {absent} (element sets: {})",
                    known.join(", ")
                ));
                continue;
            };
            if let Some(&e) = elements.iter().find(|&&e| !mesh.element_kind(e).is_solid()) {
                let kind: ElementKind = mesh.element_kind(e);
                refuse(format!(
                    "element {e} of the set '{set}' is a {} element: a load-only set takes solid elements",
                    kind.name()
                ));
                continue;
            }
            if let Some((e, k)) = elements.iter().find_map(|&e| owner[e].map(|k| (e, k))) {
                refuse(format!("element {e} is also in load_only.{}", entries[k].0));
                continue;
            }
            for &e in elements {
                owner[e] = Some(entries.len());
            }
            entries.push((name.clone(), elements.to_vec()));
        }
        if errs.is_empty() {
            Ok((entries, owner.iter().map(Option::is_some).collect()))
        } else {
            Err(errs)
        }
    }

    /// The entries whose `set` would hold less than the case says, and the rigid regions with a load-only element (ADR 1287).
    fn load_only_held(&self, mesh: &SolidMesh, gone: &[bool], kept: &[Option<usize>]) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        for table in HOLDING_TABLES {
            for name in sorted_names(&self.raw[table]) {
                let v = &self.raw[table][&name];
                if table == "rigid_sets" && self.rigid_region(&name).is_some() {
                    out.extend(self.load_only_and_rigid(mesh, gone, &name));
                    continue;
                }
                let set = str_at(v, "set");
                let (lost, what) = if table == "supports" && str_at(v, "kind") == "foundation" {
                    let faces = mesh.surface_set(set).unwrap_or_default();
                    (faces.iter().filter(|f| gone[f.element]).count(), "faces")
                } else {
                    let nodes = mesh.node_set(set).unwrap_or_default();
                    (nodes.iter().filter(|&&n| kept[n].is_none()).count(), "nodes")
                };
                if lost > 0 {
                    let m = format!(
                        "{lost} {what} of the set '{set}' belong to load-only elements alone, which cannot be held: name \
                         a set of the deformable elements"
                    );
                    out.push(diag(&self.text, &format!("{table}.{name}.set"), m));
                }
            }
        }
        out
    }

    /// The refusal of `rigid_sets.<name>.element_set` where an element of the region is load-only (ADR 1287 D1).
    fn load_only_and_rigid(&self, mesh: &SolidMesh, gone: &[bool], name: &str) -> Option<Diagnostic> {
        let set = str_at(&self.raw["rigid_sets"][name], "element_set");
        let elements = mesh.element_set(set)?;
        let both = elements.iter().filter(|&&e| gone[e]).count();
        (both > 0).then(|| {
            let m = format!(
                "{both} of the {} elements of the set '{set}' are load-only: an element is rigid or has no stiffness, not \
                 both; name a set of the deformable elements",
                elements.len()
            );
            diag(&self.text, &format!("rigid_sets.{name}.element_set"), m)
        })
    }

    /// Replaces `model` (the whole mesh with its materials) by the structure with the point masses (D2 to D5); `None`, and
    /// the model as it is, without the table.
    pub(super) fn load_only(&self, model: &mut SolidModel) -> Result<Option<LoadOnly>, Vec<Diagnostic>> {
        if sorted_names(&self.raw["load_only"]).is_empty() {
            return Ok(None);
        }
        let t = &self.text;
        let mesh = model.mesh();
        let (entries, gone) = self.load_only_sets(mesh)?;
        let materials = model.material_indices().map_err(|e| {
            let holder = match e {
                FemError::MaterialUnassigned { element } => entries.iter().find(|(_, s)| s.contains(&element)),
                _ => None,
            };
            vec![match holder {
                Some((name, _)) => diag(
                    t,
                    &format!("load_only.{name}.element_set"),
                    format!("{e}: a load-only element needs one for its density"),
                ),
                None => diag(t, "materials", e.to_string()),
            }]
        })?;
        let density = |e: usize| model.materials()[materials[e]].1.density();
        let (mut used, mut deformable) = (vec![false; mesh.nodes().len()], vec![false; mesh.nodes().len()]);
        for (e, &load_only) in gone.iter().enumerate() {
            for &n in mesh.element_nodes(e) {
                used[n] = true;
                deformable[n] |= !load_only;
            }
        }
        // A node of no element stays, for the refusal it has today.
        let mut count = 0;
        let kept: Vec<Option<usize>> = (0..mesh.nodes().len())
            .map(|n| {
                (deformable[n] || !used[n]).then(|| {
                    count += 1;
                    count - 1
                })
            })
            .collect();
        let mut errs = Vec::new();
        let mut parts = Vec::new();
        let mut part_of = vec![None; mesh.nodes().len()];
        let mut masses = vec![0.0; count];
        let mut sets = Map::new();
        for (name, elements) in &entries {
            let path = format!("load_only.{name}.element_set");
            let set = str_at(&self.raw["load_only"][name], "element_set");
            let pieces = connected(mesh, elements);
            let mut shared = BTreeSet::new();
            let mut total = 0.0;
            for piece in &pieces {
                match Part::new(mesh, piece, &deformable, density) {
                    Err(e) => errs.push(diag(t, &path, e.to_string())),
                    Ok(None) => errs.push(diag(
                        t,
                        &path,
                        format!(
                            "{} of the {} elements of the load-only set '{set}' (the piece of element {}) share no node \
                             with a deformable element: nothing carries their mass and loads (nodes at one place are not \
                             shared unless they are one node)",
                            piece.len(),
                            elements.len(),
                            piece[0]
                        ),
                    )),
                    Ok(Some((part, mass))) => {
                        for &(n, w) in &part.shared {
                            shared.insert(n);
                            masses[kept[n].expect("a shared node stays")] += w * mass;
                        }
                        for &n in piece.iter().flat_map(|&e| mesh.element_nodes(e)) {
                            if kept[n].is_none() {
                                part_of[n].get_or_insert(parts.len());
                            }
                        }
                        total += mass;
                        parts.push(part);
                    }
                }
            }
            sets.insert(
                name.clone(),
                json!({"element_set": set, "elements": elements.len(), "parts": pieces.len(), "mass": total,
                       "shared_nodes": shared.len()}),
            );
        }
        errs.extend(self.load_only_held(mesh, &gone, &kept));
        if !errs.is_empty() {
            return Err(errs);
        }
        let build = || -> Result<SolidModel, FemError> {
            let mut out = SolidModel::new(structure(mesh, &gone, &kept)?);
            for (set, material) in model.materials() {
                if out.mesh().element_set(set).is_some() {
                    out.add_material(set, material.clone())?;
                }
            }
            for (node, &m) in masses.iter().enumerate().filter(|(_, &m)| m != 0.0) {
                out.add_nodal_mass(node, m)?;
            }
            Ok(out)
        };
        let new = build().map_err(|e| vec![diag(t, "load_only", e.to_string())])?;
        let whole = SolidModel::new(mesh.clone());
        let left_out = if self.excludes() {
            "the excluded and the load-only elements"
        } else {
            "the load-only elements"
        };
        *model = new;
        Ok(Some(LoadOnly {
            whole,
            is_load_only: gone,
            kept,
            part_of,
            parts,
            report: json!({
                "numbering": format!(
                    "the node and element numbers of this report and of the .vtu are those of the mesh without {left_out}"
                ),
                "sets": sets,
            }),
        }))
    }
}

impl LoadOnly {
    /// The load on the structure (D6): the load itself when its set loses nothing.
    fn on_structure(&self, load: Load) -> Result<Load, String> {
        let mesh = self.whole.mesh();
        let loses = match &load {
            Load::NodalForce { set, .. } => mesh
                .node_set(set)
                .into_iter()
                .flatten()
                .any(|&n| self.kept[n].is_none()),
            Load::Traction { set, .. } | Load::Pressure { set, .. } => {
                let mut faces = mesh.surface_set(set).into_iter().flatten();
                faces.any(|f| self.is_load_only[f.element])
            }
            _ => false,
        };
        if !loses {
            return Ok(load);
        }
        let mut whole = self.whole.clone();
        whole.add_load(load).map_err(|e| e.to_string())?;
        let f = nodal_load_vector(&whole, &[]).map_err(|e| e.to_string())?;
        let dofs = whole.dof_map();
        let mut values = Vec::new();
        // Per part: the resultant force, the moment about its centre, and the size of the moment's terms.
        let mut sums = vec![([0.0; 3], [0.0; 3], 0.0); self.parts.len()];
        for (n, x) in mesh.nodes().iter().enumerate() {
            let force = [0, 1, 2].map(|c| dofs.equation(n, c).map_or(0.0, |eq| f[eq]));
            if force == [0.0; 3] {
                continue;
            }
            if let Some(k) = self.kept[n] {
                values.push((k, force));
            } else if let Some(p) = self.part_of[n] {
                let r = sub(*x, self.parts[p].centre);
                let m = cross(r, force);
                let (sum, moment, size) = &mut sums[p];
                for c in 0..3 {
                    sum[c] += force[c];
                    moment[c] += m[c];
                }
                *size += norm(r) * norm(force);
            }
        }
        for (part, (sum, moment, size)) in self.parts.iter().zip(sums) {
            if size == 0.0 && sum == [0.0; 3] {
                continue;
            }
            let b = match part.solve(moment) {
                Some(b) => b,
                None if norm(moment) <= 1e-12 * size => [0.0; 3],
                None => {
                    return Err(format!(
                    "the load has the moment {moment:?} N m about the {} nodes that its load-only elements share with \
                         the structure, which lie on one line and cannot carry it",
                    part.shared.len()
                ))
                }
            };
            for &(n, w) in &part.shared {
                let t = cross(b, sub(mesh.nodes()[n], part.centre));
                let k = self.kept[n].expect("a shared node stays");
                values.push((k, [w * (sum[0] + t[0]), w * (sum[1] + t[1]), w * (sum[2] + t[2])]));
            }
        }
        Ok(Load::nodal_forces(values))
    }
}

/// The mesh whose sets the loads name: the whole mesh.
pub(super) fn load_mesh<'a>(load_only: Option<&'a LoadOnly>, model: &'a SolidModel) -> &'a SolidMesh {
    load_only.map_or(model.mesh(), |l| l.whole.mesh())
}

/// The load on the structure; the load as it is without `[load_only]`.
pub(super) fn mapped(load_only: Option<&LoadOnly>, load: Load) -> Result<Load, String> {
    match load_only {
        Some(l) => l.on_structure(load),
        None => Ok(load),
    }
}

/// What the table adds to a report (D7); nothing without it.
pub(super) fn add_to_report(report: &mut Map<String, Value>, setup: &SolidSetup) {
    if let Some(v) = &setup.load_only {
        report.insert("load_only".into(), v.clone());
    }
}
