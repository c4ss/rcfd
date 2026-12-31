//! F-1687 (ADR 1771): which material and which body a cell of a solid result has, as numbers with names in the `.vtu` and in
//! the report, and the largest stress and the smallest safeties of each material and body alone. A case with one material
//! and without `[bodies]`, and one with `[shell_sections]`, is left as it was (D1).

use super::places::Places;
use super::strength::Hot;
use super::*;
use rcfd_fem::fatigue::PointFatigue;
use rcfd_fem::mode_stress::ModeStress;
use rcfd_fem::random::RandomStress;
use rcfd_fem::recover::{nodal_average, nodal_average_per_material};
use rcfd_io::vtk::{with_cell_labels, CellLabels};

/// The tables that give an element its material, in the order in which the model has them.
const TABLES: [&str; 4] = [
    "materials",
    "orthotropic_materials",
    "viscoelastic_materials",
    "creep_materials",
];

/// The names of a built case that its model does not have.
#[derive(Debug, Clone, Default)]
pub struct Names {
    /// The element set and the name of each material; empty for a case that gets no additions (D1).
    materials: Vec<(String, String)>,
    bodies: Vec<String>,
}

impl SolidCase {
    /// The names of the materials and the bodies.
    pub(super) fn result_names(&self) -> Names {
        if self.shell_sections.is_some() {
            return Names::default();
        }
        let (d, x) = (self.data(), self.ext());
        let of = |t: &str| if t == TABLES[0] { &d[t] } else { &x[t] };
        let twice = |n: &String| TABLES.iter().filter(|t| of(t).get(n).is_some()).count() > 1;
        let mut materials = Vec::new();
        for t in TABLES {
            for n in sorted_names(of(t)) {
                let set = str_at(&of(t)[&n], "element_set").to_string();
                materials.push((set, if twice(&n) { format!("{t}.{n}") } else { n }));
            }
        }
        Names {
            materials,
            bodies: self.body_names(),
        }
    }
}

/// A material of the model.
struct Entry {
    name: String,
    set: String,
    elements: usize,
}

/// The numbers of the cells of a model. Indices count from 0; the files and the report count from 1.
struct Numbers {
    materials: Vec<Entry>,
    of_element: Vec<usize>,
    /// The first entry of the model with the data of each one: those with the same count as one at a shared node.
    first: Vec<usize>,
    bodies: Vec<String>,
    /// The body of each element; empty without bodies.
    body_of: Vec<usize>,
}

/// The element sets of a model (D3).
struct Sets {
    /// Those with a number, by name.
    numbered: Vec<String>,
    /// The number of each element from 1, 0 without one.
    of_element: Vec<i32>,
    /// Those that meet a smaller one, each with its elements.
    own: Vec<(String, Vec<i32>)>,
}

fn body_set(body: &str) -> String {
    format!("{body}.all")
}

impl Numbers {
    /// `None` for a case that gets no additions (D1).
    fn of(setup: &SolidSetup) -> Option<Numbers> {
        let (names, model) = (&setup.names, &setup.model);
        let entries = model.materials();
        if names.materials.is_empty() || (entries.len() < 2 && names.bodies.is_empty()) {
            return None;
        }
        let mesh = model.mesh();
        let of_element = model.material_indices().ok()?;
        let name = |set: &String| names.materials.iter().find(|(s, _)| s == set).map(|(_, n)| n.clone());
        let materials = entries
            .iter()
            .map(|(set, _)| Entry {
                name: name(set).unwrap_or_else(|| set.clone()),
                set: set.clone(),
                elements: mesh.element_set(set).map_or(0, <[usize]>::len),
            })
            .collect();
        let same = |m: &Material| entries.iter().position(|(_, o)| o == m);
        let first = entries
            .iter()
            .enumerate()
            .map(|(k, (_, m))| same(m).unwrap_or(k))
            .collect();
        let mut body_of = Vec::new();
        if !names.bodies.is_empty() {
            body_of = vec![0; mesh.n_elements()];
            for (b, body) in names.bodies.iter().enumerate() {
                for &e in mesh.element_set(&body_set(body)).unwrap_or_default() {
                    body_of[e] = b;
                }
            }
        }
        Some(Numbers {
            materials,
            of_element,
            first,
            bodies: names.bodies.clone(),
            body_of,
        })
    }

    fn sets(&self, mesh: &SolidMesh) -> Sets {
        let whole: Vec<String> = self.bodies.iter().map(|b| body_set(b)).collect();
        let known = mesh.element_set_names().filter(|n| *n != "all");
        let mut all: Vec<(&str, &[usize])> = known
            .filter(|n| !whole.iter().any(|w| w == n))
            .map(|n| (n, mesh.element_set(n).unwrap_or_default()))
            .filter(|(_, e)| !e.is_empty())
            .collect();
        all.sort_by_key(|(n, e)| (e.len(), *n));
        let mut taken = vec![false; mesh.n_elements()];
        let (mut numbered, mut own) = (Vec::new(), Vec::new());
        for (name, elements) in all {
            if elements.iter().any(|&e| taken[e]) {
                let mut inside = vec![0; mesh.n_elements()];
                elements.iter().for_each(|&e| inside[e] = 1);
                own.push((name.to_string(), inside));
            } else {
                elements.iter().for_each(|&e| taken[e] = true);
                numbered.push(name.to_string());
            }
        }
        numbered.sort_unstable();
        own.sort_by(|a, b| a.0.cmp(&b.0));
        let mut of_element = vec![0; mesh.n_elements()];
        for (k, name) in numbered.iter().enumerate() {
            for &e in mesh.element_set(name).unwrap_or_default() {
                of_element[e] = k as i32 + 1;
            }
        }
        Sets {
            numbered,
            of_element,
            own,
        }
    }

    /// `here` (entries that meet at a node) by the material they count as, in the order of [`nodal_average_per_material`].
    fn grouped(&self, here: &[usize]) -> Vec<Vec<usize>> {
        let mut groups: Vec<usize> = here.iter().map(|&m| self.first[m]).collect();
        groups.sort_unstable();
        groups.dedup();
        let of = |g: usize| here.iter().copied().filter(|&m| self.first[m] == g).collect();
        groups.into_iter().map(of).collect()
    }

    /// The entries that meet at `node`, ascending.
    fn at_node(&self, mesh: &SolidMesh, node: usize) -> Vec<usize> {
        let touches = |e: usize| mesh.element_nodes(e).contains(&node);
        let mut here: Vec<usize> = (0..mesh.n_elements())
            .filter(|&e| touches(e))
            .map(|e| self.of_element[e])
            .collect();
        here.sort_unstable();
        here.dedup();
        here
    }

    fn join(&self, entries: &[usize]) -> String {
        let names: Vec<&str> = entries.iter().map(|&m| self.materials[m].name.as_str()).collect();
        names.join(" and ")
    }

    /// The names of all materials at a node whose value is made of all of them (D6).
    fn name_at(&self, mesh: &SolidMesh, node: usize) -> String {
        self.join(&self.at_node(mesh, node))
    }

    /// The body of each node; empty without bodies. Bodies share no node.
    fn body_of_nodes(&self, mesh: &SolidMesh) -> Vec<usize> {
        if self.body_of.is_empty() {
            return Vec::new();
        }
        let mut out = vec![usize::MAX; mesh.nodes().len()];
        for (e, &b) in self.body_of.iter().enumerate() {
            mesh.element_nodes(e).iter().for_each(|&n| out[n] = b);
        }
        out
    }

    /// Adds to each entry of `materials` and `bodies` of the report what `of` finds among the places it is given: those of
    /// that material or that body.
    fn fill(&self, r: &mut Map<String, Value>, of: impl Fn(&dyn Fn(usize, Option<usize>) -> bool) -> Value) {
        let groups = [("materials", self.materials.len()), ("bodies", self.bodies.len())];
        for (key, n) in groups {
            for k in 0..n {
                let keep = |m: usize, b: Option<usize>| if key == "materials" { m == k } else { b == Some(k) };
                let found = of(&keep);
                let Some(entry) = r.get_mut(key).and_then(|v| v.get_mut(k)) else {
                    continue;
                };
                for (name, v) in found.as_object().into_iter().flatten().filter(|(_, v)| !v.is_null()) {
                    entry[name] = v.clone();
                }
            }
        }
    }
}

/// The cell arrays of a result of `setup`: `material`, `body`, `element_set` and one for each set that meets a smaller one
/// (ADR 1771 D2, D3); empty for a case without additions (D1).
pub fn cell_labels(setup: &SolidSetup) -> Vec<CellLabels> {
    let Some(n) = Numbers::of(setup) else {
        return Vec::new();
    };
    let array = |name: &str, values: Vec<i32>, names: Vec<&str>| CellLabels {
        name: name.to_string(),
        values,
        names: names.iter().map(|n| n.to_string()).zip(1..).collect(),
    };
    let from_1 = |v: &[usize]| v.iter().map(|&k| k as i32 + 1).collect();
    let names = n.materials.iter().map(|m| m.name.as_str()).collect();
    let mut out = vec![array("material", from_1(&n.of_element), names)];
    if !n.bodies.is_empty() {
        let names = n.bodies.iter().map(String::as_str).collect();
        out.push(array("body", from_1(&n.body_of), names));
    }
    let sets = n.sets(setup.model.mesh());
    if !sets.numbered.is_empty() {
        let names = sets.numbered.iter().map(String::as_str).collect();
        out.push(array("element_set", sets.of_element, names));
    }
    let own = sets.own.into_iter();
    out.extend(own.map(|(name, inside)| array(&format!("element_set:{name}"), inside, Vec::new())));
    out
}

/// The `.vtu` text of a result of `setup` with the arrays of [`cell_labels`] and their names; `text` itself for a case
/// without them.
pub fn with_labels(setup: &SolidSetup, text: String) -> rcfd_core::Result<String> {
    let labels = cell_labels(setup);
    if labels.is_empty() {
        return Ok(text);
    }
    with_cell_labels(&text, &labels)
}

/// Adds the lists `materials`, `bodies` and `element_sets` (D5).
pub(super) fn add_to_report(r: &mut Map<String, Value>, setup: &SolidSetup) {
    let Some(n) = Numbers::of(setup) else { return };
    let materials: Vec<Value> = n
        .materials
        .iter()
        .zip(1..)
        .map(|(m, k)| json!({"number": k, "name": m.name, "element_set": m.set, "elements": m.elements}))
        .collect();
    r.insert("materials".into(), json!(materials));
    if !n.bodies.is_empty() {
        let mut inside = vec![vec![0usize; n.materials.len()]; n.bodies.len()];
        for (&b, &m) in n.body_of.iter().zip(&n.of_element) {
            inside[b][m] += 1;
        }
        let body = |((name, count), k): ((&String, &Vec<usize>), i32)| {
            let has = (0..count.len()).filter(|&m| count[m] > 0);
            let names: Vec<&str> = has.map(|m| n.materials[m].name.as_str()).collect();
            json!({"number": k, "name": name, "elements": count.iter().sum::<usize>(), "materials": names})
        };
        let list: Vec<Value> = n.bodies.iter().zip(&inside).zip(1..).map(body).collect();
        r.insert("bodies".into(), json!(list));
    }
    let sets = n.sets(setup.model.mesh());
    if !(sets.numbered.is_empty() && sets.own.is_empty()) {
        let numbers: Map<String, Value> = sets.numbered.into_iter().zip((1..).map(|k: i32| json!(k))).collect();
        let own: Vec<String> = sets.own.into_iter().map(|s| s.0).collect();
        r.insert("element_sets".into(), json!({"numbers": numbers, "own_arrays": own}));
    }
}

/// A node with one of the materials that meet there.
struct Place {
    material: usize,
    node: usize,
    body: Option<usize>,
}

/// The nodal averages of `values` over the elements of each material alone, material by material.
fn averages(
    model: &SolidModel,
    field: &IntegrationPointField,
    values: &[[f64; 6]],
) -> Result<Vec<(usize, usize, [f64; 6])>, FemError> {
    let mut out = Vec::new();
    for (m, (set, _)) in model.materials().iter().enumerate() {
        let nodal = nodal_average(model, field, values, Some(set))?;
        out.extend(nodal.into_iter().enumerate().filter_map(|(n, s)| Some((m, n, s?))));
    }
    Ok(out)
}

fn places(n: &Numbers, mesh: &SolidMesh, found: &[(usize, usize, [f64; 6])]) -> Vec<Place> {
    let bodies = n.body_of_nodes(mesh);
    let place = |&(material, node, _): &(usize, usize, [f64; 6])| Place {
        material,
        node,
        body: bodies.get(node).copied(),
    };
    found.iter().map(place).collect()
}

/// The first of the largest of `value` among the finite ones of `0..n` that `keep` takes.
fn largest(n: usize, keep: impl Fn(usize) -> bool, value: impl Fn(usize) -> f64) -> Option<(usize, f64)> {
    let (v, k) = max_by_index((0..n).map(|k| if keep(k) { value(k) } else { f64::NAN }));
    k.map(|k| (k, v))
}

/// The largest mean stress of the elements that `keep` takes.
fn largest_element(n: &Numbers, vm: &[f64], keep: &dyn Fn(usize, Option<usize>) -> bool) -> Value {
    let take = |e: usize| keep(n.of_element[e], n.body_of.get(e).copied());
    let found = largest(vm.len(), take, |e| vm[e]);
    found.map_or(Value::Null, |(e, v)| json!({"value": v, "element": e}))
}

/// The name of the material whose average is shown at `node`: that with the largest of `values`, the first of equals.
fn governing(n: &Numbers, mesh: &SolidMesh, node: usize, values: impl Iterator<Item = f64>) -> String {
    let groups = n.grouped(&n.at_node(mesh, node));
    let best = max_by_index(values).1.unwrap_or(0);
    groups.get(best).map_or_else(String::new, |g| n.join(g))
}

/// Adds the largest stress of each material and body of a static result, and the name of the material of `stress`.
pub(super) fn static_stress(
    r: &mut Map<String, Value>,
    setup: &SolidSetup,
    result: &SolidResult,
) -> Result<(), String> {
    let Some(n) = Numbers::of(setup) else { return Ok(()) };
    let (model, mesh) = (&setup.model, setup.model.mesh());
    let said = |e: FemError| e.to_string();
    let field = IntegrationPointField::from_result(model, result).map_err(said)?;
    let found = averages(model, &field, field.stress()).map_err(said)?;
    let at = places(&n, mesh, &found);
    let elements = field.element_means(field.stress()).map_err(said)?;
    let elements: Vec<f64> = elements.iter().map(von_mises).collect();
    n.fill(r, |keep| {
        let node = largest(
            at.len(),
            |p| keep(at[p].material, at[p].body),
            |p| von_mises(&found[p].2),
        );
        let node = node.map(|(p, v)| json!({"value": v, "node": at[p].node, "position": mesh.nodes()[at[p].node]}));
        json!({"von_mises_max": node, "element_von_mises_max": largest_element(&n, &elements, keep)})
    });
    let mut material = None;
    if let Some(node) = r["stress"]["von_mises_max_node"].as_u64().map(|k| k as usize) {
        let all = nodal_average_per_material(model, &field, field.stress()).map_err(said)?;
        material = Some(governing(&n, mesh, node, all[node].iter().map(von_mises)));
    }
    name_the_stress(&mut r["stress"], &n, material);
    Ok(())
}

/// Puts the names of the materials beside the largest stresses of `entry`; `material`: that of the largest nodal one.
fn name_the_stress(entry: &mut Value, n: &Numbers, material: Option<String>) {
    if let Some(name) = material {
        entry["von_mises_max_material"] = json!(name);
    }
    if let Some(e) = entry["element_von_mises_max_element"].as_u64() {
        entry["element_von_mises_max_material"] = json!(n.materials[n.of_element[e as usize]].name);
    }
}

/// The same for `[nonlinear]`, from the Cauchy stresses of its report: a node between different materials has none.
pub(super) fn cauchy_stress(r: &mut Map<String, Value>, setup: &SolidSetup, nodes: &[f64], elements: &[f64]) {
    let Some(n) = Numbers::of(setup) else { return };
    let mesh = setup.model.mesh();
    let mut at: Vec<Place> = Vec::new();
    let bodies = n.body_of_nodes(mesh);
    for material in 0..n.materials.len() {
        let mut seen = vec![false; mesh.nodes().len()];
        for e in (0..mesh.n_elements()).filter(|&e| n.of_element[e] == material) {
            mesh.element_nodes(e).iter().for_each(|&k| seen[k] = true);
        }
        at.extend((0..seen.len()).filter(|&k| seen[k]).map(|node| Place {
            material,
            node,
            body: bodies.get(node).copied(),
        }));
    }
    n.fill(r, |keep| {
        let node = largest(at.len(), |p| keep(at[p].material, at[p].body), |p| nodes[at[p].node]);
        let node = node.map(|(p, v)| json!({"value": v, "node": at[p].node, "position": mesh.nodes()[at[p].node]}));
        json!({"von_mises_max": node, "element_von_mises_max": largest_element(&n, elements, keep)})
    });
    // all tables at a node with a value count as one material
    let node = r["cauchy_stress"]["von_mises_max_node"].as_u64();
    let material = node.map(|k| n.name_at(mesh, k as usize));
    name_the_stress(&mut r["cauchy_stress"], &n, material);
}

/// Adds to the entry of `[mode_stress]` the largest alternating stress of each material.
pub(super) fn mode_stress(entry: &mut Value, setup: &SolidSetup, result: &ModeStress) -> Result<(), FemError> {
    let Some(n) = Numbers::of(setup) else { return Ok(()) };
    let mesh = setup.model.mesh();
    let all = result.nodal_per_material(&setup.model)?;
    let count = n.materials.len();
    let mut on = vec![vec![false; all.len()]; count];
    for (e, &m) in n.of_element.iter().enumerate() {
        mesh.element_nodes(e).iter().for_each(|&k| on[m][k] = true);
    }
    let list: Vec<Value> = (0..count)
        .map(|m| {
            let value = |k: usize| {
                let here: Vec<usize> = (0..count).filter(|&x| on[x][k]).collect();
                let group = n.grouped(&here).iter().position(|g| g.contains(&m));
                let found = group.and_then(|g| all[k].get(g));
                found.map_or(f64::NAN, |s| s.alternating_von_mises)
            };
            let found = largest(all.len(), |k| on[m][k], value);
            let found = found.map(|(k, v)| json!({"value": v, "node": k, "position": mesh.nodes()[k]}));
            json!({"name": n.materials[m].name, "alternating_von_mises_max": found})
        })
        .collect();
    entry["materials"] = json!(list);
    let top = &mut entry["alternating"]["von_mises_max"];
    if let Some(node) = top["node"].as_u64().map(|k| k as usize) {
        let values = all[node].iter().map(|s| s.alternating_von_mises);
        top["material"] = json!(governing(&n, mesh, node, values));
    }
    Ok(())
}

/// Adds the largest root-mean-square stress of each material and body of `[random_vibration]`, and with `points` the largest
/// damage.
pub(super) fn random_stress(
    r: &mut Map<String, Value>,
    setup: &SolidSetup,
    stress: &RandomStress,
    points: Option<&[SpectralPoint]>,
) -> Result<(), FemError> {
    let Some(n) = Numbers::of(setup) else { return Ok(()) };
    let zero = vec![0.0; setup.model.dof_map().n_equations()];
    let field = IntegrationPointField::compute(&setup.model, &zero)?;
    let mut element = vec![0; stress.covariance.len()];
    for e in 0..n.of_element.len() {
        for p in field.points_of(e) {
            if let Some(x) = element.get_mut(p) {
                *x = e;
            }
        }
    }
    n.fill(r, |keep| {
        let take = |p: usize| keep(n.of_element[element[p]], n.body_of.get(element[p]).copied());
        let rms = largest(element.len(), take, |p| stress.rms_von_mises(p));
        let rms = rms.map(|(p, v)| json!({"value": v, "point": p, "position": stress.positions.get(p)}));
        let worst = points.and_then(|x| Some((x, largest(x.len(), take, |p| x[p].damage_rate)?.0)));
        let worst = worst.filter(|(x, p)| x[*p].damage_rate > 0.0).map(|(x, p)| {
            json!({"point": p, "position": x[p].position, "rms": x[p].rms, "damage_rate": x[p].damage_rate,
                   "life": x[p].life})
        });
        json!({"rms_von_mises_max": rms, "largest_damage": worst})
    });
    for path in ["/stress", "/fatigue/largest_damage"] {
        let (top, rest) = path[1..].split_once('/').unwrap_or((&path[1..], ""));
        let Some(v) = r.get_mut(top) else { continue };
        let entry = if rest.is_empty() { Some(v) } else { v.get_mut(rest) };
        let Some(entry) = entry else { continue };
        if let Some(e) = entry["point"].as_u64().and_then(|p| element.get(p as usize)) {
            entry["material"] = json!(n.materials[n.of_element[*e]].name);
        }
    }
    Ok(())
}

/// What `[fatigue]` finds at a place: the result, the states of its life and those of its safety factor.
type Judged = (PointFatigue, [usize; 2], [usize; 2]);

/// Adds to an entry the strengths at a place for a pair of states.
type AddStrengths<'a> = dyn Fn(&mut Value, usize, [usize; 2], bool) + 'a;
/// The yield strength at a place in a state and the temperature it holds at.
type YieldStrength<'a> = dyn Fn(usize, usize) -> Option<(f64, f64)> + 'a;

/// The materials of a `[fatigue]` run, each judged alone.
struct Fatigue<'a> {
    numbers: Numbers,
    at: Vec<Place>,
    /// The names of the states and the stress of each at the places.
    states: Vec<(&'a str, Vec<[f64; 6]>)>,
    judged: Vec<Option<Judged>>,
    /// The smallest safety against yield with its state.
    yielding: Vec<Option<(f64, usize)>>,
    /// Why a material has no result.
    refused: Vec<Option<String>>,
    frequency_hz: f64,
}

impl Fatigue<'_> {
    /// Adds the entries of D5 and D6; `strengths` adds to an entry those of a material at a node for a pair of states.
    fn add_to_report(
        &self,
        r: &mut Map<String, Value>,
        mesh: &SolidMesh,
        named_pairs: bool,
        strengths: &AddStrengths,
        yield_strength: &YieldStrength,
    ) {
        let place = |p: usize| (self.at[p].node, mesh.nodes()[self.at[p].node]);
        let names = |pair: [usize; 2]| pair.map(|k| self.states[k].0);
        self.numbers.fill(r, |keep| {
            let take = |p: usize| keep(self.at[p].material, self.at[p].body);
            let mut stress: Option<(usize, f64, usize)> = None;
            for (k, (_, s)) in self.states.iter().enumerate() {
                if let Some((p, v)) = largest(s.len(), take, |p| von_mises(&s[p])) {
                    if !stress.is_some_and(|b| v <= b.1) {
                        stress = Some((p, v, k));
                    }
                }
            }
            let stress = stress.map(|(p, v, k)| {
                let (node, position) = place(p);
                json!({"value": v, "node": node, "position": position, "state": self.states[k].0})
            });
            let of = |p: usize| self.judged[p].as_ref();
            let worst = largest(self.at.len(), take, |p| {
                of(p).map_or(f64::NAN, |j| j.0.damage_per_cycle)
            });
            let worst = worst.and_then(|(p, _)| Some((p, of(p)?))).map(|(p, j)| {
                let field = FatigueField {
                    frequency_hz: self.frequency_hz,
                    points: vec![j.0],
                };
                let mut v = damage_entry(mesh, &field, 0);
                let (node, position) = place(p);
                v["node"] = json!(node);
                v["position"] = json!(position);
                if named_pairs {
                    v["states"] = json!(names(j.1));
                }
                strengths(&mut v, p, j.1, false);
                v
            });
            let factor = |p: usize| of(p).and_then(|j| j.0.safety_factor).map_or(f64::NAN, |f| -f);
            let least = largest(self.at.len(), take, factor);
            let least = least.and_then(|(p, f)| Some((p, -f, of(p)?))).map(|(p, f, j)| {
                let (node, position) = place(p);
                let mut v = json!({"node": node, "position": position, "safety_factor": f});
                if named_pairs {
                    v["states"] = json!(names(j.2));
                }
                strengths(&mut v, p, j.2, true);
                v
            });
            let yields = |p: usize| self.yielding[p].map_or(f64::NAN, |y| -y.0);
            let yielding = largest(self.at.len(), take, yields).and_then(|(p, _)| {
                let (f, k) = self.yielding[p]?;
                let (node, position) = place(p);
                let (strength, temperature) = yield_strength(p, k)?;
                Some(
                    json!({"node": node, "position": position, "safety_factor": f, "state": self.states[k].0,
                            "temperature": temperature, "yield_strength": strength,
                            "von_mises": von_mises(&self.states[k].1[p])}),
                )
            });
            let refused = (0..self.refused.len()).find_map(|m| {
                let here = (0..self.at.len()).any(|p| self.at[p].material == m && take(p));
                self.refused[m].as_ref().filter(|_| here)
            });
            json!({"von_mises_max": stress, "largest_damage": worst, "smallest_safety_factor": least,
                   "smallest_yield_safety_factor": yielding, "not_judged": refused})
        });
        for key in [
            "largest_damage",
            "smallest_safety_factor",
            "smallest_yield_safety_factor",
        ] {
            let Some(entry) = r.get_mut(key) else { continue };
            // where different materials meet the place that decides has named its own (ADR 1747 D6)
            if let (Some(node), true) = (entry["node"].as_u64(), entry["material"].is_null()) {
                entry["material"] = json!(self.numbers.name_at(mesh, node as usize));
            }
        }
    }
}

/// Adds the results of each material of `[fatigue]` with mean and alternating loads: `values` are the stresses at the
/// integration points `field`, of the mean loads and the two parts of the alternating ones.
pub(super) fn harmonic_fatigue(
    r: &mut Map<String, Value>,
    setup: &SolidSetup,
    model: &SolidModel,
    field: &IntegrationPointField,
    values: [&[[f64; 6]]; 3],
    (spec, frequency_hz): (&FatigueSpec, f64),
) -> Result<(), FemError> {
    let Some(numbers) = Numbers::of(setup) else {
        return Ok(());
    };
    let [mean, re, im] = values.map(|v| averages(model, field, v));
    let (mean, re, im) = (mean?, re?, im?);
    let at = places(&numbers, model.mesh(), &mean);
    let mut refused = vec![None; numbers.materials.len()];
    let mut judged = Vec::with_capacity(at.len());
    for (p, place) in at.iter().enumerate() {
        judged.push(match spec.evaluate_harmonic(&mean[p].2, &re[p].2, &im[p].2) {
            Ok(x) => Some((x, [0, 0], [0, 0])),
            Err(e) => {
                refused[place.material].get_or_insert(format!("node {}: {e}", place.node));
                None
            }
        });
    }
    drop_refused(&at, &mut judged, &refused);
    let stress = mean.into_iter().map(|x| x.2).collect();
    let found = Fatigue {
        yielding: vec![None; at.len()],
        states: vec![("mean_loads", stress)],
        numbers,
        at,
        judged,
        refused,
        frequency_hz,
    };
    found.add_to_report(r, model.mesh(), false, &|_, _, _, _| {}, &|_, _| None);
    Ok(())
}

/// A material that is refused somewhere has no result at its other places either.
fn drop_refused(at: &[Place], judged: &mut [Option<Judged>], refused: &[Option<String>]) {
    for (place, j) in at.iter().zip(judged) {
        if refused[place.material].is_some() {
            *j = None;
        }
    }
}

/// Adds the results of each material of `[fatigue.states]`, from the displacements of the solved states: each material is
/// judged as a part of its own.
pub(super) fn states_fatigue(
    r: &mut Map<String, Value>,
    setup: &SolidSetup,
    analysis: &Part2Analysis,
    solved: &[SolvedState],
) -> Result<(), FemError> {
    let (Some(numbers), Part2Analysis::FatigueStates { spec, frequency, .. }) = (Numbers::of(setup), analysis) else {
        return Ok(());
    };
    let (model, mesh) = (&setup.model, setup.model.mesh());
    let heats = damage::heats(solved.iter().map(|s| (&s.loads[..], s.field.as_ref())));
    let own: Vec<Places> = (0..numbers.materials.len()).map(|m| Places::alone(model, m)).collect();
    let hots = own.iter().map(|p| analysis.hot(model, p, heats.clone()));
    let hots: Vec<Option<Hot>> = hots.collect::<Result<_, _>>()?;
    let mut at = Vec::new();
    let mut states: Vec<(&str, Vec<[f64; 6]>)> = Vec::with_capacity(solved.len());
    for (k, state) in solved.iter().enumerate() {
        // a stress needs the displacement and the heat of the state, not its other loads
        let mut heated = model.without_loads();
        if let Some(Some(h)) = hots.first() {
            heated.add_load(h.load(k))?;
        }
        let field = IntegrationPointField::compute(&heated, &state.displacement)?;
        let found = averages(&heated, &field, field.stress())?;
        if k == 0 {
            at = places(&numbers, mesh, &found);
        }
        states.push((&state.name, found.into_iter().map(|x| x.2).collect()));
    }
    let mut refused = vec![None; own.len()];
    let mut judged = vec![None; at.len()];
    let mut yielding = vec![None; at.len()];
    let mut parts: Vec<(usize, Vec<SolvedState>)> = Vec::with_capacity(own.len());
    let mut from = 0;
    for (m, (alone, hot)) in own.iter().zip(&hots).enumerate() {
        let to = from + alone.len();
        let of = |(s, (_, stress)): (&SolvedState, &(&str, Vec<[f64; 6]>))| SolvedState {
            name: s.name.clone(),
            loads: s.loads.clone(),
            displacement: Vec::new(),
            reactions: None,
            stress: stress[from..to].to_vec(),
            stats: None,
            field: None,
        };
        let part: Vec<SolvedState> = solved.iter().zip(&states).map(of).collect();
        let found = fatigue_states::judge((part, Vec::new()), None, *frequency, spec, hot.as_ref(), alone);
        parts.push(match found {
            Ok(Part2Outcome::FatigueStates {
                states: part,
                result,
                yield_safety,
                ..
            }) => {
                for (p, point) in result.field.points.iter().enumerate() {
                    let safety = result.safety_pairs.get(p).copied().unwrap_or([0, 0]);
                    judged[from + p] = Some((*point, result.pairs[p], safety));
                    yielding[from + p] = yield_safety.get(p).copied();
                }
                (from, part)
            }
            Ok(_) => (from, Vec::new()),
            Err((_, why)) => {
                refused[m] = Some(format!("{why} (points: the nodes of this material in turn)"));
                (from, Vec::new())
            }
        });
        from = to;
    }
    let of_place: Vec<usize> = at.iter().map(|p| p.material).collect();
    let found = Fatigue {
        numbers,
        at,
        states,
        judged,
        yielding,
        refused,
        frequency_hz: frequency / (2.0 * std::f64::consts::PI),
    };
    let strengths = |v: &mut Value, p: usize, pair: [usize; 2], safety: bool| {
        let (from, part) = &parts[of_place[p]];
        if let Some(h) = &hots[of_place[p]] {
            h.add_strengths(v, spec, part, (p - from, pair), safety);
        }
    };
    let yields = |p: usize, k: usize| {
        let h = hots[of_place[p]].as_ref()?;
        h.yield_strength(p - parts[of_place[p]].0, k).ok()?
    };
    found.add_to_report(r, mesh, true, &strengths, &yields);
    Ok(())
}
