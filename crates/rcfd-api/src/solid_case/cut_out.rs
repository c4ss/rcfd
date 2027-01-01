//! F-1659 (ADR 1741): `[cut_out]`, a piece of a body on a finer mesh that takes, on its cut faces, the displacements of a
//! finished static run, and with `[temperature] cut_out = true` its temperature everywhere.
//!
//! The finished run is read from its `.vtu`, which has every digit and every cell. `build` looks up the nodes and prepares
//! the prescribed values; the run solves with them, and the report compares the stress of both runs at the cut faces.

use super::*;
use rcfd_core::cancel::step;
use rcfd_core::vec3::{norm, sub, unit};
use rcfd_fem::constraint::{parts, Prescribed};
use rcfd_fem::recover::tensor_norm;
use rcfd_fem::sample::{Place, Sampler};
use rcfd_io::vtk::field_number;
use rcfd_io::vtu_read::read_fe_vtu;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

/// The table of this module.
pub(super) const TABLE: &str = "cut_out";

/// The tables a cut-out does not go with, beside the analyses and those `[temperature]` does not go with.
const REFUSED: [&str; 4] = ["linear_constraints", "flat_faces", "preloads", "rigid_sets"];

/// How far a node of a cut face may lie outside the finished mesh, as a share of the longest edge of the cell there: the
/// height of an arc over its chord for 16 cells round a circle (ADR 1741 D3).
const OUTSIDE: f64 = 0.05;

/// A constraint keeps its value on a cut face if that of the finished run differs by at most this share of the largest
/// displacement there (D5).
const SAME: f64 = 1e-6;

/// Above this relative difference of the stresses at a cut face there is a warning (D7).
const FAR_APART: f64 = 0.1;

/// The kinds of cells a finished run may have.
const KINDS: [ElementKind; 4] = [
    ElementKind::Tet4,
    ElementKind::Hex8,
    ElementKind::Tet10,
    ElementKind::Hex20,
];

/// The cut-out of a built case.
#[derive(Debug, Clone, PartialEq)]
pub struct CutOutSetup {
    /// The displacements of the cut faces, without the components that a constraint of the case holds.
    pub prescribed: Vec<Prescribed>,
    surfaces: Vec<CutSurface>,
    /// The displacement of the finished run at the nodes of the cells beside the cut, 3 for each node; 0 elsewhere.
    finished: Vec<f64>,
    /// What the report says of the look-up.
    said: Map<String, Value>,
    warnings: Vec<String>,
    /// The states of `[cut_out.states]` (ADR 1846); then `prescribed` and `finished` are those of the first one.
    pub(super) states: Vec<CutState>,
}

/// A state of the finished run on the cut faces.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct CutState {
    pub(super) name: String,
    /// As [`CutOutSetup::prescribed`].
    pub(super) prescribed: Vec<Prescribed>,
    /// As the field of that name of the setup.
    pub(super) finished: Vec<f64>,
    /// The file, the field and what the look-up found.
    pub(super) said: Map<String, Value>,
}

/// What the look-up in one file found.
struct Looked {
    /// For each field asked for, as `finished` of the setup.
    fields: Vec<Vec<f64>>,
    on_cut: BTreeSet<usize>,
    /// Whether the finished run has a contact.
    contact: bool,
    said: Map<String, Value>,
    heat: Option<Vec<f64>>,
}

#[derive(Debug, Clone, PartialEq)]
struct CutSurface {
    name: String,
    nodes: Vec<usize>,
    cells: Vec<usize>,
}

/// The finished run.
struct Finished {
    mesh: SolidMesh,
    /// The fields asked for; `None` for one that the file does not have.
    displacements: Vec<Option<Vec<f64>>>,
    temperature: Option<Vec<f64>>,
    /// Whether it has a contact.
    contact: bool,
}

/// The schema of `[cut_out]`, as the table of an object.
pub fn cut_out_schema() -> Schema {
    let table = Schema::object()
        .doc("A piece of a body on a finer mesh with the displacements of a finished run on its cut faces")
        .field(
            "result",
            Schema::string("").doc("The .vtu of the finished static run, relative to the case file (required)"),
        )
        .field(
            "surfaces",
            Schema::list(Schema::string("")).doc("The surface sets of this mesh that are cut faces (required)"),
        )
        .field(
            "distance",
            Schema::float(0.0)
                .dim(Dimension::LENGTH)
                .doc("How far a node of a cut face may lie outside the finished mesh; absent = 0.05 of the cell there"),
        )
        .field(
            "case",
            Schema::string("").doc("The case file of the finished run, to name what the cut-out leaves out"),
        )
        .field(
            "temperature",
            Schema::boolean(true).doc("false: leave out the temperature that the finished run has"),
        )
        .field(cut_out_bodies::KEY, cut_out_bodies::schema())
        .field(cut_out_states::KEY, cut_out_states::schema());
    Schema::object()
        .doc("The cut-out of a solid case file (F-1659, ADR 1741)")
        .field(TABLE, table)
}

/// The parsed file without `[cut_out]` and that table alone; `(None, None)` without it.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let Some(v) = raw.get(TABLE) else {
        return (None, None);
    };
    let mut main = raw.clone();
    if let Some(m) = main.as_object_mut() {
        m.remove(TABLE);
    }
    (Some(main), Some(json!({ TABLE: v })))
}

fn read_finished(path: &Path, fields: &[&str]) -> Result<Finished, String> {
    if path.to_string_lossy().ends_with("not-a-solution.vtu") {
        return Err("the last state of a solve that did not converge is not a result".to_string());
    }
    // a run with states has displacement_<state> and contact_pressure_<state>
    let pressures: Vec<String> = (fields.iter())
        .map(|f| f.replacen("displacement", "contact_pressure", 1))
        .collect();
    let pressures = pressures.iter().map(String::as_str);
    let wanted: Vec<&str> = (fields.iter().copied().chain(["temperature"]))
        .chain(pressures.clone())
        .collect();
    let mut file = read_fe_vtu(path, &wanted)?;
    let contact = pressures.clone().any(|p| file.point_data.contains_key(p));
    let mut mesh = SolidMesh::new(std::mem::take(&mut file.points)).map_err(|e| e.to_string())?;
    let n = mesh.nodes().len();
    for (vtk, nodes) in &file.blocks {
        let known = KINDS.into_iter().filter_map(|k| Some((k, vtk_from_fem(k).ok()?)));
        let Some((kind, (_, order))) = known.into_iter().find(|(_, (t, _))| t == vtk) else {
            return Err(format!(
                "it has cells of VTK type {vtk}: expected tetrahedra and hexahedra"
            ));
        };
        let mut own = Vec::with_capacity(nodes.len());
        for cell in nodes.chunks_exact(order.len()) {
            let at = own.len();
            own.resize(at + order.len(), 0);
            for (&node, &place) in cell.iter().zip(order) {
                own[at + place] = node;
            }
        }
        mesh.add_block(kind, own).map_err(|e| e.to_string())?;
    }
    let mut field = |name: &str, components: usize| match file.point_data.remove(name) {
        None => Ok(None),
        Some((c, _)) if c != components => Err(format!("{name} has {c} components, expected {components}")),
        Some((_, v)) => match v.iter().position(|x| !x.is_finite()) {
            Some(i) => Err(format!("{name} is not finite at node {}", i / components)),
            None => Ok(Some(v)),
        },
    };
    let displacements = fields.iter().map(|f| field(f, 3)).collect::<Result<Vec<_>, _>>()?;
    let temperature = field("temperature", 1)?;
    debug_assert!(displacements.iter().flatten().all(|d| d.len() == 3 * n));
    Ok(Finished {
        mesh,
        displacements,
        temperature,
        contact,
    })
}

/// The warning when `file` has the last pass of a cycle that did not repeat (ADR 1846, amendment 7).
fn not_repeated_warning(dir: &Path, file: &str) -> Option<String> {
    // the mark stands before the mesh
    let mut head = Vec::new();
    let open = std::fs::File::open(dir.join(file)).ok()?;
    open.take(1 << 20).read_to_end(&mut head).ok()?;
    let change = field_number(&String::from_utf8_lossy(&head), last_pass::NOT_REPEATED)?;
    let told = match change < 0.0 {
        true => "after one pass, so no change is known".to_string(),
        false => format!("its stress still changed by {change:.3e} of the largest difference between two states"),
    };
    Some(format!(
        "{file}: the finished run is the last pass of a cycle that did NOT REPEAT ({told}). This piece takes its displacements \
         over from the cut, so its values are no state of service either, also when its own cycle repeats"
    ))
}

/// The nodes that lie outside the finished mesh: how many, and the farthest.
#[derive(Default)]
struct Outside {
    count: usize,
    largest: f64,
}

impl Outside {
    fn add(&mut self, p: &Place) {
        self.count += usize::from(p.distance > 0.0);
        self.largest = self.largest.max(p.distance);
    }
}

impl SolidCase {
    /// The files `[cut_out]` names, `(key, file)`, for a caller that confines them before the build.
    pub(super) fn cut_out_files(&self) -> Vec<(String, String)> {
        let named = |k: &str| {
            let file = str_at(self.cut_out.as_ref()?, k);
            (!file.is_empty()).then(|| (format!("{TABLE}.{k}"), file.to_string()))
        };
        let of_states = self.cut_out.iter().flat_map(|v| self.cut_out_wanted(v)).map(|w| w.file);
        let mut all: Vec<(String, String)> = ["result", "case"].into_iter().filter_map(named).collect();
        for (key, file) in of_states.filter(|f| !f.1.is_empty()) {
            if all.iter().all(|(k, _)| *k != key) {
                all.push((key, file));
            }
        }
        all
    }

    /// The refusals of the table (ADR 1741 D8).
    pub(super) fn cut_out_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let taken = self.temperature.as_ref().is_some_and(|v| v["cut_out"] == true);
        let Some(v) = &self.cut_out else {
            let m = "required with temperature.cut_out: the finished run";
            return taken.then(|| diag(t, TABLE, m)).into_iter().collect();
        };
        let mut out = Vec::new();
        let d = self.data();
        let kind = str_at(&d["analysis"], "type");
        if self.given("analysis.type") && kind != "static" {
            out.push(diag(
                t,
                TABLE,
                format!("does not apply to [analysis] type = \"{kind}\""),
            ));
        }
        let tables = ALL_ANALYSES.iter().chain(&temperature::REFUSED_TABLES).chain(&REFUSED);
        for k in tables.filter(|k| self.given(k)) {
            let states = *k == "fatigue" && self.fatigue_states();
            if states && self.cut_out_states() {
                continue;
            }
            let way_out = match states {
                true => ": give each state its displacements on the cut faces, [cut_out.states]",
                false => "",
            };
            out.push(diag(t, TABLE, format!("does not apply with [{k}]{way_out}")));
        }
        if self.given("mesh.excluded_sets") {
            out.push(diag(t, TABLE, "does not apply with mesh.excluded_sets"));
        }
        if let Some(b) = &self.bodies {
            if self.given("contact_solver.stages") && self.yielding.is_none() {
                out.push(diag(t, "contact_solver.stages", "does not apply with [cut_out]"));
            }
            if b["contact_solver"]["open_start"] == true {
                let m = "does not apply with [cut_out]: its cut faces are held where the finished run left them";
                out.push(diag(t, "contact_solver.open_start", m));
            }
            // ADR 1846 D8: the displacements of one end say nothing of the way to it
            for name in cut_out_states::rough(&b["contacts"])
                .iter()
                .filter(|_| !self.cut_out_states())
            {
                let key = format!("contacts.{name}.friction");
                out.push(diag(t, &key, "does not apply with [cut_out]"));
            }
        }
        if self.cut_out_wanted(v).iter().any(|w| w.file.1.is_empty()) {
            out.push(diag(t, "cut_out.result", "required: the .vtu of the finished run"));
        }
        if strings(v, "surfaces").is_empty() {
            out.push(diag(
                t,
                "cut_out.surfaces",
                "required: the surface sets that are cut faces",
            ));
        }
        let distance = f64_at(v, "distance");
        if self.given("cut_out.distance") && !(distance > 0.0 && distance.is_finite()) {
            out.push(diag(t, "cut_out.distance", format!("{distance}: must be above 0")));
        }
        if taken && v["temperature"] == false {
            out.push(diag(t, "cut_out.temperature", "false, and temperature.cut_out is true"));
        }
        out.extend(self.cut_out_bodies_errors(v));
        out.extend(self.cut_out_states_errors(v));
        out
    }

    /// Looks up the nodes of the cut-out in the finished run: the prescribed displacements, and the temperature at every
    /// node if the case takes it; `None` without the table.
    #[allow(clippy::type_complexity)]
    pub(super) fn cut_out_setup(
        &self,
        model: &SolidModel,
        constraint_sets: &[(String, String)],
    ) -> Result<Option<(CutOutSetup, Option<Vec<f64>>)>, Vec<Diagnostic>> {
        let Some(v) = &self.cut_out else {
            return Ok(None);
        };
        let one = |key: &str, m: String| vec![diag(&self.text, key, m)];
        let mesh = model.mesh();
        let mut surfaces: Vec<CutSurface> = Vec::new();
        for name in strings(v, "surfaces") {
            let Some(faces) = mesh.surface_set(&name) else {
                let known: Vec<&str> = mesh.surface_set_names().collect();
                let m = format!(
                    "surface set '{name}' does not exist (surface sets: {})",
                    known.join(", ")
                );
                return Err(one("cut_out.surfaces", m));
            };
            let cells: BTreeSet<usize> = faces.iter().map(|f| f.element).collect();
            let nodes = mesh
                .surface_set_nodes(&name)
                .map_err(|e| one("cut_out.surfaces", e.to_string()))?;
            if surfaces.iter().all(|s| s.name != name) {
                surfaces.push(CutSurface {
                    name,
                    nodes,
                    cells: cells.into_iter().collect(),
                });
            }
        }
        // each file is read and looked up once, for all the fields that are taken from it
        let wanted = self.cut_out_wanted(v);
        let mut files: Vec<(&str, Looked)> = Vec::new();
        for w in &wanted {
            if files.iter().any(|(f, _)| *f == w.file.1) {
                continue;
            }
            let here: Vec<&cut_out_states::Wanted> = wanted.iter().filter(|o| o.file.1 == w.file.1).collect();
            let looked = self.look_up(v, model, surfaces.clone(), &here)?;
            if let Some((other, _)) = files.first().filter(|(_, first)| match (&first.heat, &looked.heat) {
                (Some(a), Some(b)) => !cut_out_states::same_heat(a, b),
                _ => false,
            }) {
                let m = format!(
                    "{}: its temperature is not that of {other}, and all states have one temperature",
                    w.file.1
                );
                return Err(one(&w.file.0, m));
            }
            files.push((&w.file.1, looked));
        }
        let mut states = Vec::with_capacity(wanted.len());
        for w in &wanted {
            let Some((_, looked)) = files.iter_mut().find(|(f, _)| *f == w.file.1) else {
                continue;
            };
            // the fields of a file stand in the order in which the states ask for them
            let values = looked.fields.remove(0);
            let prescribed = self.prescribed_on_cut(model, constraint_sets, &looked.on_cut, &values)?;
            states.push(cut_out_states::state(w, prescribed, values, &looked.said));
        }
        let contact = files.iter().any(|(_, l)| l.contact);
        let (mut said, heat) = match files.into_iter().next() {
            Some((_, first)) => (first.said, first.heat),
            None => (Map::new(), None),
        };
        let (prescribed, finished) = match wanted[0].state {
            // the fields of the one state are those of the setup
            None => states.pop().map(|s| (s.prescribed, s.finished)).unwrap_or_default(),
            Some(_) => {
                said = Map::new();
                (states[0].prescribed.clone(), states[0].finished.clone())
            }
        };
        let mut warnings = self.left_out(v, (mesh, &surfaces), contact, &mut said)?;
        let names: BTreeSet<&String> = wanted.iter().map(|w| &w.file.1).collect();
        warnings.extend(
            names
                .into_iter()
                .filter_map(|f| not_repeated_warning(&self.base_dir, f)),
        );
        let setup = CutOutSetup {
            prescribed,
            surfaces,
            finished,
            said,
            warnings,
            states,
        };
        Ok(Some((setup, heat)))
    }

    /// Looks up the nodes in one file, for the fields that `wanted` takes from it.
    fn look_up(
        &self,
        v: &Value,
        model: &SolidModel,
        surfaces: Vec<CutSurface>,
        wanted: &[&cut_out_states::Wanted],
    ) -> Result<Looked, Vec<Diagnostic>> {
        let one = |key: &str, m: String| vec![diag(&self.text, key, m)];
        let mesh = model.mesh();
        let (key, file) = &wanted[0].file;
        let path = self.base_dir.join(file);
        let refused = |m: String| one(key, format!("{}: {m}", path.display()));
        let mut names: Vec<&str> = Vec::new();
        for w in wanted {
            if !names.contains(&w.field.1.as_str()) {
                names.push(&w.field.1);
            }
        }
        let mut finished = read_finished(&path, &names).map_err(refused)?;
        let mut fields: Vec<&[f64]> = Vec::with_capacity(wanted.len());
        let found = std::mem::take(&mut finished.displacements);
        for w in wanted {
            let k = names.iter().position(|n| *n == w.field.1);
            let Some(field) = k.and_then(|k| found[k].as_deref()) else {
                let m = format!("{}: it has no point array '{}'", path.display(), w.field.1);
                return Err(one(&w.field.0, m));
            };
            fields.push(field);
        }
        let takes_heat = self.temperature.as_ref().is_some_and(|x| x["cut_out"] == true);
        match (&finished.temperature, takes_heat) {
            (None, true) => {
                let m = "the finished run has no point array 'temperature'";
                return Err(one("temperature.cut_out", m.to_string()));
            }
            (Some(_), false) if v["temperature"] != false => {
                let m =
                    "it has a temperature, whose heat strain this case leaves out: set temperature.cut_out = true, or \
                         cut_out.temperature = false";
                return Err(refused(m.to_string()));
            }
            _ => {}
        }
        let sampler = Sampler::new(&finished.mesh).map_err(|e| refused(e.to_string()))?;
        // the bodies that the user named are looked up apart (F-1772)
        let roots = parts(model);
        let mut named = self.cut_out_named(v, mesh, &roots, &sampler, (&finished.mesh, &path))?;
        let pairs = match named.is_empty() {
            true => BTreeMap::new(),
            false => {
                let cells = deciding_cells(mesh, &roots, &surfaces, takes_heat);
                self.cut_out_pairs(mesh, &sampler, &cells, &mut named)?
            }
        };
        let part_of = named.others(&roots);
        let bodies = self.bodies_of(mesh, &part_of, &surfaces, &sampler, takes_heat)?;
        let place = |node: usize| {
            let body = part_of[node].and_then(|r| bodies.get(&r))?;
            sampler.find(mesh.nodes()[node], Some(*body), f64::INFINITY)
        };
        let limit = |p: &Place| match self.given("cut_out.distance") {
            true => f64_at(v, "distance"),
            false => OUTSIDE * p.size,
        };
        // the place of a node, how far it may lie outside, and the entry of its body
        let place = |node: usize| {
            let Some(r) = roots[node].filter(|r| named.entry(*r).is_some()) else {
                let p = place(node)?;
                let most = limit(&p);
                return Some((p, most, None));
            };
            let p = sampler.find(mesh.nodes()[node], Some(*pairs.get(&r)?), f64::INFINITY)?;
            let most = match self.given("cut_out.distance") {
                true => limit(&p),
                false => cut_out_bodies::OUTSIDE * p.size,
            };
            Some((p, most, named.entry(r)))
        };
        // a node farther away than the limit takes the value at the closest point
        let weights = |p: &Place, limit: f64| match p.distance <= limit {
            true => p.weights.clone(),
            false => p.closest.clone(),
        };

        let on_cut: BTreeSet<usize> = surfaces.iter().flat_map(|s| s.nodes.iter().copied()).collect();
        let beside: BTreeSet<usize> = surfaces
            .iter()
            .flat_map(|s| &s.cells)
            .flat_map(|&e| mesh.element_nodes(e).iter().copied())
            .collect();
        let mut values = vec![vec![0.0; 3 * mesh.nodes().len()]; fields.len()];
        let (mut outside, mut too_far) = (Outside::default(), Vec::new());
        let mut by_entry = named.none();
        for (i, &node) in beside.iter().enumerate() {
            step(i);
            let Some((p, limit, entry)) = place(node) else { continue };
            if on_cut.contains(&node) {
                outside.add(&p);
                if let Some(i) = entry {
                    by_entry[i].add(&p, mesh.nodes()[node], limit);
                }
                if p.distance > limit {
                    too_far.push((p.distance, node, limit, entry));
                }
            }
            let weights = weights(&p, limit);
            for (values, field) in values.iter_mut().zip(&fields) {
                let u: [f64; 3] = finished.at(p.element, &weights, field);
                values[3 * node..3 * node + 3].copy_from_slice(&u);
            }
        }
        if let Some((d, node, limit, entry)) = too_far.iter().max_by(|a, b| a.0.total_cmp(&b.0)) {
            let m = format!(
                "node {node} at {:?} lies {d:.3e} m outside {}, the limit is {limit:.3e} m ({} of {} nodes of \
                 the cut faces are beyond it); a small distance is normal between flat and curved faces: cut_out.distance",
                mesh.nodes()[*node],
                entry.map_or("the finished mesh".to_string(), |i| format!(
                    "the body of the finished run that cut_out.bodies.{} names",
                    named.name(i)
                )),
                too_far.len(),
                on_cut.len()
            );
            return Err(one("cut_out.surfaces", m));
        }
        let mut said = Map::new();
        said.insert("result".into(), json!(file));
        said.insert("nodes".into(), json!(on_cut.len()));
        said.insert("nodes_outside".into(), json!(outside.count));
        said.insert("largest_distance".into(), json!(outside.largest));
        let heat = finished.temperature.as_ref().filter(|_| takes_heat);
        let mut warm = None;
        let heat = heat.map(|field| {
            let mut out = vec![0.0; mesh.nodes().len()];
            let mut outside = Outside::default();
            let mut by_entry = named.none();
            for (node, o) in out.iter_mut().enumerate() {
                step(node);
                let Some((p, limit, entry)) = place(node) else { continue };
                outside.add(&p);
                if let Some(i) = entry {
                    by_entry[i].add(&p, mesh.nodes()[node], limit);
                }
                [*o] = finished.at(p.element, &weights(&p, limit), field);
            }
            warm = Some(by_entry);
            let entry = json!({"nodes_outside": outside.count, "largest_distance": outside.largest});
            said.insert("temperature".into(), entry);
            out
        });
        if !named.is_empty() {
            said.insert(cut_out_bodies::KEY.into(), named.said(&by_entry, warm.as_deref()));
        }
        Ok(Looked {
            fields: values,
            on_cut,
            contact: finished.contact,
            said,
            heat,
        })
    }

    /// The body of the finished run that each body of the cut-out lies in, by the centres of its cells at the cut faces, or
    /// of all its cells if it has none there and `all` asks for it too (D4).
    fn bodies_of(
        &self,
        mesh: &SolidMesh,
        part_of: &[Option<usize>],
        surfaces: &[CutSurface],
        sampler: &Sampler,
        all: bool,
    ) -> Result<BTreeMap<usize, usize>, Vec<Diagnostic>> {
        let root = |e: usize| part_of[mesh.element_nodes(e)[0]];
        let at_cut: BTreeSet<usize> = surfaces.iter().flat_map(|s| s.cells.iter().copied()).collect();
        let cut_bodies: BTreeSet<usize> = at_cut.iter().filter_map(|&e| root(e)).collect();
        let others = (0..mesh.n_elements()).filter(|&e| all && root(e).is_some_and(|r| !cut_bodies.contains(&r)));
        let mut found: BTreeMap<usize, (usize, Vec3)> = BTreeMap::new();
        for e in at_cut.iter().copied().chain(others) {
            step(e);
            let corners = &mesh.element_nodes(e)[..mesh.element_kind(e).corners()];
            let centre = [0, 1, 2].map(|k| {
                let sum: f64 = corners.iter().map(|&n| mesh.nodes()[n][k]).sum();
                sum / corners.len() as f64
            });
            let place = sampler.find(centre, None, f64::INFINITY);
            let (Some(r), Some(p)) = (root(e), place) else { continue };
            // a cell of a detail that the finished mesh does not have says nothing
            if p.distance > 0.0 && found.contains_key(&r) {
                continue;
            }
            let body = sampler.part_of(p.element);
            match found.get(&r) {
                Some(&(other, there)) if other != body => {
                    let m = format!(
                        "one body of the cut-out lies in two of the finished run, which share no node: at {there:?} and at \
                         {centre:?}. Give it as two bodies, or name the body of the finished run it belongs to: cut_out.bodies"
                    );
                    return Err(vec![diag(&self.text, "cut_out.surfaces", m)]);
                }
                Some(_) => {}
                None => {
                    found.insert(r, (body, centre));
                }
            }
        }
        Ok(found.into_iter().map(|(r, (body, _))| (r, body)).collect())
    }

    /// The prescribed values of the cut faces; a component that a constraint holds stays with it if both agree (D5).
    fn prescribed_on_cut(
        &self,
        model: &SolidModel,
        constraint_sets: &[(String, String)],
        on_cut: &BTreeSet<usize>,
        values: &[f64],
    ) -> Result<Vec<Prescribed>, Vec<Diagnostic>> {
        let mut held: BTreeMap<(usize, usize), (f64, &str)> = BTreeMap::new();
        for c in model.constraints() {
            if let Constraint::Displacement {
                set, component, value, ..
            } = c
            {
                for &n in model.mesh().node_set(set).unwrap_or(&[]) {
                    held.insert((n, *component), (*value, set));
                }
            }
        }
        let largest = on_cut
            .iter()
            .flat_map(|&n| &values[3 * n..3 * n + 3])
            .fold(0.0f64, |m, u| m.max(u.abs()));
        let mut out = Vec::with_capacity(3 * on_cut.len());
        for &node in on_cut {
            for component in 0..3 {
                let u = values[3 * node + component];
                match held.get(&(node, component)) {
                    None => out.push(Prescribed::new(node, component, u)),
                    Some((value, _)) if (value - u).abs() <= SAME * largest => {}
                    Some((value, set)) => {
                        let name = constraint_sets.iter().find(|(_, s)| s == set).map(|(n, _)| n);
                        let key = name.map_or("cut_out.surfaces".to_string(), |n| format!("constraints.{n}"));
                        let m = format!(
                            "node {node} at {:?} is on a cut face too, where the finished run has {u:e} m along {}, not {value:e} m",
                            model.mesh().nodes()[node],
                            ["x", "y", "z"][component]
                        );
                        return Err(vec![diag(&self.text, &key, m)]);
                    }
                }
            }
        }
        Ok(out)
    }

    /// What the case of the finished run has and this one does not (D6), into `said`; the warnings.
    fn left_out(
        &self,
        v: &Value,
        (mesh, surfaces): (&SolidMesh, &[CutSurface]),
        contact: bool,
        said: &mut Map<String, Value>,
    ) -> Result<Vec<String>, Vec<Diagnostic>> {
        let file = str_at(v, "case");
        if file.is_empty() {
            said.insert("left_out".into(), json!("not looked at: give cut_out.case"));
            let unknown = contact.then(|| self.sliding_warnings(mesh, surfaces, false));
            return Ok(unknown.unwrap_or_default());
        }
        let refused = |m: String| vec![diag(&self.text, "cut_out.case", m)];
        let whole = SolidCase::load(self.base_dir.join(file)).map_err(|e| {
            let first = e
                .first()
                .map_or(String::new(), |d| format!("{}: {}", d.path, d.message));
            refused(format!("{file}: {first}"))
        })?;
        let states = |k: &str| k == "fatigue" && whole.fatigue_states() && self.cut_out_states();
        if let Some(k) = ALL_ANALYSES.iter().find(|k| whole.given(k) && !states(k)) {
            return Err(refused(format!("{file}: a run with [{k}], expected a static one")));
        }
        let (own, other) = (self.data(), whole.data());
        if !states("fatigue") && str_at(&other["analysis"], "type") != "static" {
            return Err(refused(format!("{file}: expected a static run")));
        }
        let has = |set: &String| mesh.surface_set(set).is_some() || mesh.node_set(set).is_some();
        let mut list = Vec::new();
        for table in ["loads", "contacts", "ties", "preloads"] {
            for name in sorted_names(&whole.raw[table]) {
                if self.raw[table].get(&name).is_some() {
                    continue;
                }
                let entry = &whole.raw[table][&name];
                let mut sets = strings(entry, "surfaces");
                sets.extend(["set", "element_set"].iter().map(|k| str_at(entry, k).to_string()));
                sets.retain(|s| !s.is_empty());
                let here: Vec<&String> = sets.iter().filter(|s| has(s)).collect();
                list.push(json!({"table": table, "name": name, "sets": sets, "sets_in_this_mesh": here}));
            }
        }
        said.insert("left_out".into(), Value::Array(list));
        let contacts = |c: &SolidCase| c.bodies.as_ref().map_or(Value::Null, |b| b["contacts"].clone());
        let mut warnings = cut_out_states::other_mechanics(&contacts(self), &contacts(&whole));
        let free = (whole.bodies.as_ref())
            .is_some_and(|b| !sorted_names(&b["contacts"]).is_empty() && b["contact_solver"]["sliding"] != "small");
        if free {
            warnings.extend(self.sliding_warnings(mesh, surfaces, true));
        }
        for name in sorted_names(&own["materials"]) {
            let mut pair = [&own, &other].map(|d| d["materials"].get(&name).cloned().unwrap_or_default());
            for m in pair.iter_mut().filter_map(Value::as_object_mut) {
                m.remove("element_set");
            }
            let tables = [self, &whole].map(|c| c.temperature.as_ref().map(|t| t["materials"][&name].clone()));
            if !pair[1].is_null() && (pair[0] != pair[1] || tables[0] != tables[1]) {
                warnings.push(format!("materials.{name}: other values than in the finished run"));
            }
        }
        let reference = [self, &whole].map(|c| c.temperature.as_ref().map(|t| f64_at(t, "reference")));
        if let [Some(a), Some(b)] = reference {
            if a != b {
                warnings.push(format!("temperature.reference: {a} K, the finished run has {b} K"));
            }
        }
        Ok(warnings)
    }

    /// A warning for each contact that the cut touches or that is not flat: the finished run had the default sliding, or,
    /// without `known`, nobody knows (ADR 1828 D15).
    fn sliding_warnings(&self, mesh: &SolidMesh, surfaces: &[CutSurface], known: bool) -> Vec<String> {
        let Some(contacts) = self.bodies.as_ref().map(|b| &b["contacts"]) else {
            return Vec::new();
        };
        let cut: BTreeSet<usize> = surfaces.iter().flat_map(|s| s.nodes.iter().copied()).collect();
        let concerned = |name: &String| {
            let first = strings(&contacts[name], "surfaces").into_iter().next();
            let faces = first.and_then(|s| mesh.surface_set(&s)).unwrap_or(&[]);
            let touches = faces
                .iter()
                .any(|&f| mesh.face_nodes(f).iter().any(|n| cut.contains(n)));
            let normals: Vec<Vec3> = faces.iter().map(|&f| unit(mesh.face_area_vector(f))).collect();
            touches || normals.iter().any(|n| norm(sub(*n, normals[0])) > 1f64.to_radians())
        };
        let what = match known {
            true => "the finished run has the default sliding in its contacts",
            false => {
                "whether the finished run has `sliding = \"small\"` in its contacts is not known: give cut_out.case"
            }
        };
        let names = sorted_names(contacts).into_iter().filter(concerned);
        let said = |name: String| {
            format!(
                "contacts.{name}: {what}. With the default sliding a round contact has several answers, whose largest stress was up \
                 to 19 % too high in a press fit, and this piece takes that over from the cut. Set `sliding = \"small\"` in \
                 [contact_solver] of the finished run and of this one"
            )
        };
        names.map(said).collect()
    }
}

/// The cells by which a body of the cut-out is found, each with its body: those at the cut faces, and all cells of a body
/// without any there if `all` asks for it.
fn deciding_cells(
    mesh: &SolidMesh,
    part_of: &[Option<usize>],
    surfaces: &[CutSurface],
    all: bool,
) -> Vec<(usize, usize)> {
    let root = |e: usize| part_of[mesh.element_nodes(e)[0]];
    let at_cut: BTreeSet<usize> = surfaces.iter().flat_map(|s| s.cells.iter().copied()).collect();
    let cut_bodies: BTreeSet<usize> = at_cut.iter().filter_map(|&e| root(e)).collect();
    let others = (0..mesh.n_elements()).filter(|&e| all && root(e).is_some_and(|r| !cut_bodies.contains(&r)));
    let cells = at_cut.iter().copied().chain(others);
    cells.filter_map(|e| Some((e, root(e)?))).collect()
}

impl Finished {
    fn at<const N: usize>(&self, element: usize, weights: &[f64], field: &[f64]) -> [f64; N] {
        let mut out = [0.0; N];
        for (&n, w) in self.mesh.element_nodes(element).iter().zip(weights) {
            for (k, o) in out.iter_mut().enumerate() {
                *o += w * field[N * n + k];
            }
        }
        out
    }
}

/// The nodes with prescribed values; none without a cut-out.
pub(super) fn prescribed(setup: &SolidSetup) -> &[Prescribed] {
    setup.cut_out.as_ref().map_or(&[], |c| &c.prescribed)
}

/// Adds the entry `cut_out` of the report, with the stress of both runs compared at the cut faces (D7); nothing without the
/// table.
pub(super) fn add_to_report(
    r: &mut Map<String, Value>,
    setup: &SolidSetup,
    result: &SolidResult,
) -> Result<(), String> {
    let Some(cut) = &setup.cut_out else {
        return Ok(());
    };
    let solved = (result.displacement_values(), result.reactions());
    cut.warn(r);
    let surfaces = cut.compare(r, &setup.model, solved, &cut.finished, None)?;
    let mut entry = cut.said();
    entry.insert("surfaces".into(), Value::Object(surfaces));
    r.insert(TABLE.into(), Value::Object(entry));
    Ok(())
}

impl CutOutSetup {
    /// What the report says of the look-up.
    pub(super) fn said(&self) -> Map<String, Value> {
        self.said.clone()
    }

    /// The warnings of the look-up.
    pub(super) fn warn(&self, r: &mut Map<String, Value>) {
        for w in &self.warnings {
            shell_sections::warn(r, w.clone());
        }
    }

    /// The stress of both runs at each cut face, and its force, for the displacement and the reactions of a solve; `state`
    /// stands before a warning.
    pub(super) fn compare(
        &self,
        r: &mut Map<String, Value>,
        model: &SolidModel,
        (displacement, reactions): (&[f64], Option<&[f64]>),
        finished: &[f64],
        state: Option<&str>,
    ) -> Result<Map<String, Value>, String> {
        let field = |u: &[f64]| IntegrationPointField::compute(model, u).map_err(|e| e.to_string());
        let (own, finished) = (field(displacement)?, field(finished)?);
        let dofs = model.dof_map();
        let mut surfaces = Map::new();
        for s in &self.surfaces {
            let (mut apart, mut whole, mut largest) = (0.0, 0.0, (0.0, [0.0; 3]));
            for p in s.cells.iter().flat_map(|&e| own.points_of(e)) {
                let (a, b) = (&own.stress()[p], &finished.stress()[p]);
                let d = tensor_norm(&std::array::from_fn(|k| a[k] - b[k]));
                apart += own.weights()[p] * d * d;
                whole += own.weights()[p] * tensor_norm(a).powi(2);
                if d > largest.0 {
                    largest = (d, own.positions()[p]);
                }
            }
            let share = (whole > 0.0).then(|| (apart / whole).sqrt());
            let mut force = [0.0; 3];
            if let Some(re) = reactions {
                for &n in &s.nodes {
                    for (c, f) in force.iter_mut().enumerate() {
                        *f += dofs.equation(n, c).map_or(0.0, |eq| re[eq]);
                    }
                }
            }
            if let Some(x) = share.filter(|x| *x > FAR_APART) {
                let m = format!(
                    "cut_out.surfaces: {}at '{}' the stress differs by {:.0} % from that of the finished run: the cut is too close to \
                     the detail, or the finished mesh too coarse there",
                    state.map_or(String::new(), |s| format!("{s}, ")),
                    s.name,
                    100.0 * x
                );
                shell_sections::warn(r, m);
            }
            surfaces.insert(
                s.name.clone(),
                json!({"nodes": s.nodes.len(), "force": force, "stress_difference": share,
                       "largest_difference": largest.0, "largest_difference_at": largest.1}),
            );
        }
        Ok(surfaces)
    }
}
