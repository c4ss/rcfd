//! F-1823 (ADR 1879, part 2): `[holds.<name>]` holds a body by the mean displacement or rotation of a set, in space or
//! relative to another body, in the place of a node that would drag it.

use super::bodies::BodiesSetup;
use super::*;
use rcfd_fem::constraint::parts;
use rcfd_fem::contact::holds::{HoldOf, HoldSet, MeanHold};
use rcfd_fem::contact::{ContactPair, ContactResult, Target};
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::model::Load;
use std::collections::BTreeSet;

pub(super) const TABLE: &str = "holds";
const SETS: [&str; 2] = ["surface", "element_set"];
const TO: [&str; 2] = ["to_surface", "to_element_set"];
const WAYS: [&str; 2] = ["direction", "axis"];

/// The share of what acts on the body above which a hold bears load (D10).
const SHARE: f64 = 1e-3;

/// A hold by its name.
pub(super) type NamedHold = (String, MeanHold);

pub(super) fn hold_schema() -> Schema {
    let three = || Schema::list(Schema::float(0.0));
    Schema::object()
        .doc("A body held by the mean motion of a set, for small rotations")
        .field(
            "surface",
            Schema::string("").doc("The surface set of which the mean is taken, by its area"),
        )
        .field(
            "element_set",
            Schema::string("").doc("In its place the element set, by its volume; <body>.all is a whole body"),
        )
        .field(
            "to_surface",
            Schema::string("")
                .doc("The surface set of another body whose mean is the same; absent = the mean is 0 in space"),
        )
        .field(
            "to_element_set",
            Schema::string("").doc("In its place an element set of another body"),
        )
        .field(
            "direction",
            three().doc("Holds the mean displacement along this direction (3 numbers)"),
        )
        .field(
            "axis",
            three().doc("Holds the mean rotation about this direction (3 numbers); no point of the axis is needed"),
        )
}

/// The one of `keys` that `name` has.
fn one_of<'a>(case: &SolidCase, name: &str, keys: [&'a str; 2]) -> Vec<&'a str> {
    let given = |k: &&str| case.given(&format!("{TABLE}.{name}.{k}"));
    keys.into_iter().filter(given).collect()
}

impl SolidCase {
    /// The refusals of the keys.
    pub(super) fn hold_errors(&self, v: &Value) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        for name in sorted_names(v) {
            let mut refuse = |k: &str, m: String| out.push(diag(t, &format!("{TABLE}.{name}{k}"), m));
            for (keys, needed) in [(SETS, true), (WAYS, true), (TO, false)] {
                let given = one_of(self, &name, keys);
                if given.len() > 1 || (needed && given.is_empty()) {
                    let what = if needed { "required: one of" } else { "at most one of" };
                    refuse("", format!("{what} {}, {}", keys[0], keys[1]));
                }
            }
            for k in WAYS.into_iter().filter(|k| self.given(&format!("{TABLE}.{name}.{k}"))) {
                let d = floats(&v[&name], k);
                if d.len() != 3 || !d.iter().all(|x| x.is_finite()) || d.iter().all(|x| *x == 0.0) {
                    refuse(&format!(".{k}"), "required: 3 numbers, not all 0".to_string());
                }
            }
        }
        out
    }

    /// The holds, each tried on `model`.
    pub(super) fn holds(&self, v: &Value, model: &SolidModel) -> Result<Vec<NamedHold>, Vec<Diagnostic>> {
        let t = &self.text;
        let mut out = Vec::new();
        for name in sorted_names(v) {
            let set = |k: &str| {
                let set = str_at(&v[&name], k).to_string();
                let (there, kind, known): (bool, _, Vec<&str>) = if k.ends_with("surface") {
                    let known = model.mesh().surface_set_names().collect();
                    (model.mesh().surface_set(&set).is_some(), "surface", known)
                } else {
                    let known = model.mesh().element_set_names().collect();
                    (model.mesh().element_set(&set).is_some(), "element", known)
                };
                if !there {
                    let m = format!("{kind} set '{set}' does not exist ({kind} sets: {})", known.join(", "));
                    return Err(vec![diag(t, &format!("{TABLE}.{name}.{k}"), m)]);
                }
                Ok(if kind == "surface" {
                    HoldSet::Surface(set)
                } else {
                    HoldSet::Elements(set)
                })
            };
            let way = one_of(self, &name, WAYS)[0];
            let d = floats(&v[&name], way);
            let d = [d[0], d[1], d[2]];
            let of = if way == "axis" {
                HoldOf::Rotation(d)
            } else {
                HoldOf::Displacement(d)
            };
            let mut hold = MeanHold::new(of, set(one_of(self, &name, SETS)[0])?);
            if let Some(k) = one_of(self, &name, TO).first() {
                hold = hold.relative_to(set(k)?);
            }
            hold.row(model)
                .map_err(|e| vec![diag(t, &format!("{TABLE}.{name}"), e.to_string())])?;
            out.push((name, hold));
        }
        Ok(out)
    }
}

/// The bodies, by their smallest nodes, of the nodes.
fn bodies_at(part_of: &[Option<usize>], nodes: impl Iterator<Item = usize>) -> BTreeSet<usize> {
    nodes.filter_map(|n| part_of[n]).collect()
}

fn surface_nodes<'a>(mesh: &'a SolidMesh, set: &str) -> impl Iterator<Item = usize> + 'a {
    let faces = mesh.surface_set(set).unwrap_or(&[]).iter();
    faces.flat_map(|&f| mesh.face_nodes(f))
}

/// Adds `holds` to the entries `steps` of the load steps of `solved`: what each hold bears, and its share of the forces of
/// the loads and the contacts on its bodies (D10).
pub(super) fn add_to_steps(
    steps: &mut [Value],
    model: &SolidModel,
    bodies: &BodiesSetup,
    pairs: &[ContactPair],
    solved: &ContactResult,
) -> rcfd_fem::Result<()> {
    if bodies.holds.is_empty() {
        return Ok(());
    }
    let (mesh, dofs, part_of) = (model.mesh(), model.dof_map(), parts(model));
    // a field of temperature is no force from outside
    let mut pushed = model.without_loads();
    for load in model.loads().iter().filter(|l| !matches!(l, Load::Temperature { .. })) {
        pushed.add_load(load.clone())?;
    }
    let loads = nodal_load_vector(&pushed, &[])?;
    let size = |v: [f64; 3]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let touched = |p: &ContactPair| {
        let mut all = bodies_at(&part_of, surface_nodes(mesh, &p.contactor));
        if let Target::Surface(s) = &p.target {
            all.extend(bodies_at(&part_of, surface_nodes(mesh, s)));
        }
        all
    };
    let touched: Vec<_> = pairs.iter().map(touched).collect();
    for (k, (name, hold)) in bodies.holds.iter().enumerate() {
        let own = bodies_at(&part_of, hold.row(model)?.into_iter().map(|(n, _)| n));
        let frame = hold.centroid(model)?;
        let arm = |n: usize| match hold.of {
            HoldOf::Displacement(_) => 1.0,
            HoldOf::Rotation(axis) => {
                let r: [f64; 3] = std::array::from_fn(|c| mesh.nodes()[n][c] - frame[c]);
                let c = [
                    axis[1] * r[2] - axis[2] * r[1],
                    axis[2] * r[0] - axis[0] * r[2],
                    axis[0] * r[1] - axis[1] * r[0],
                ];
                size(c) / size(axis)
            }
        };
        let on_body = (0..mesh.nodes().len()).filter(|&n| part_of[n].is_some_and(|b| own.contains(&b)));
        let of_loads: f64 = on_body
            .filter_map(|n| dofs.equation(n, 0).map(|e| (n, e)))
            .map(|(n, e)| size([loads[e], loads[e + 1], loads[e + 2]]) * arm(n))
            .sum();
        // a point between nodes stands at the first node of its face
        let place = |node: usize, face: Option<rcfd_fem::FaceRef>| match face {
            Some(f) if node >= mesh.nodes().len() => mesh.face_nodes(f)[0],
            _ => node,
        };
        for ((said, step), borne) in steps.iter_mut().zip(&solved.steps).zip(&solved.holds) {
            let faces: std::collections::BTreeMap<(usize, usize), usize> = step
                .nodes
                .iter()
                .map(|s| ((s.pair, s.node), place(s.node, s.point.map(|p| p.0))))
                .collect();
            let on = |pair: usize| !touched[pair].is_disjoint(&own);
            let normal = step.nodes.iter().filter(|s| on(s.pair));
            let normal: f64 = normal.map(|s| s.force * arm(faces[&(s.pair, s.node)])).sum();
            let along = step.friction.iter().filter(|f| on(f.pair));
            let along = along.filter_map(|f| Some(size(f.force) * arm(*faces.get(&(f.pair, f.node))?)));
            let acting = of_loads + normal + along.sum::<f64>();
            let what = match hold.of {
                HoldOf::Displacement(_) => "force",
                HoldOf::Rotation(_) => "moment",
            };
            let share = (acting > 0.0).then(|| borne[k].abs() / acting);
            said[TABLE][name] = json!({what: borne[k], "share": share});
        }
    }
    Ok(())
}

/// Adds `holds` with what they bear at the end of the run, and a warning for each that bears load at the end of a stage or
/// state; `of`: the load steps, each with the name of its state.
pub(super) fn add_to_report(r: &mut Map<String, Value>, of: &[(Option<&str>, &Value)]) {
    let steps = || {
        of.iter()
            .flat_map(|(state, steps)| steps.as_array().into_iter().flatten().map(move |s| (*state, s)))
    };
    let Some(last) = steps().last().and_then(|(_, s)| s.get(TABLE)) else {
        return;
    };
    if of.len() == 1 && of[0].0.is_none() {
        r.insert(TABLE.into(), last.clone());
    }
    let names: Vec<String> = last.as_object().into_iter().flat_map(|o| o.keys().cloned()).collect();
    for name in names {
        let shares =
            steps().filter_map(|(state, s)| Some((state, &s[TABLE][&name], s[TABLE][&name]["share"].as_f64()?)));
        let Some((state, entry, share)) = shares.max_by(|a, b| a.2.total_cmp(&b.2)).filter(|s| s.2 > SHARE) else {
            continue;
        };
        let (value, unit) = match entry["force"].as_f64() {
            Some(f) => (f, "N"),
            None => (f64_at(entry, "moment"), "N m"),
        };
        let state = state.map_or(String::new(), |s| format!(" in the state {s}"));
        shell_sections::warn(
            r,
            format!(
                "{TABLE}.{name}: it bears {value:.3e} {unit}{state}, {:.2} % of what the loads and contacts do on its bodies: it is \
                 a support there and not only a hold. Look for a load that nothing else bears, such as friction that is too small",
                100.0 * share
            ),
        );
    }
}
