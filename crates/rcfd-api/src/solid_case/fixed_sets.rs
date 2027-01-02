//! F-1823 (ADR 1879, part 1): what each `[constraints.<name>]` bears at the end of each load step and in each state, and a
//! warning where a set of a few nodes drags a body against the friction of its contacts.

use super::bodies::BodiesSetup;
use super::*;
use rcfd_fem::constraint::parts;
use rcfd_fem::contact::{ContactPair, ContactResult, Target};
use rcfd_fem::model::DofMap;
use std::collections::BTreeSet;

/// A set of at most this many nodes is looked at: one face of a quadratic brick (D2).
const FEW: usize = 8;
/// The share of what friction can bear above which such a set gets a warning (D2).
const SHARE: f64 = 0.01;

/// The pass of a cycle that the report is of.
fn pass(r: &Map<String, Value>) -> Option<u64> {
    r.get("passes")?["number"].as_u64()
}

/// A constraint by its name and the nodes of its set.
pub(super) type FixedSet = (String, Vec<usize>);

/// The directions that each constraint holds itself, in the order of `held`, from the table `[constraints]`. What another
/// constraint bears at a shared node in its own direction drags nothing by this one.
pub(super) fn directions(held: &[FixedSet], constraints: &Value) -> Vec<[bool; 3]> {
    let of = |(name, _): &FixedSet| {
        let own = constraints[name]["components"].as_array();
        ["x", "y", "z"].map(|c| own.into_iter().flatten().any(|v| v.as_str() == Some(c)))
    };
    held.iter().map(of).collect()
}

/// The sets of the constraints.
pub(super) fn of_model(model: &SolidModel, constraint_sets: &[(String, String)]) -> Vec<FixedSet> {
    let nodes = |set: &String| model.mesh().node_set(set).unwrap_or(&[]).to_vec();
    constraint_sets.iter().map(|(n, set)| (n.clone(), nodes(set))).collect()
}

fn sum(nodes: &[usize], dofs: &DofMap, reactions: &[f64]) -> [f64; 3] {
    let of = |c: usize| {
        nodes
            .iter()
            .filter_map(|&n| dofs.equation(n, c))
            .map(|eq| reactions[eq])
            .sum()
    };
    std::array::from_fn(of)
}

/// The force of each set, N.
fn told(sets: &[FixedSet], dofs: &DofMap, reactions: &[f64]) -> Value {
    let one = |(name, nodes): &FixedSet| (name.clone(), json!(sum(nodes, dofs, reactions)));
    Value::Object(sets.iter().map(one).collect())
}

/// What a set of a few nodes bears where that is most of what friction can.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Drag {
    name: String,
    nodes: usize,
    force: f64,
    share: f64,
    /// The load step, counted from 1.
    step: usize,
}

/// Adds `reactions` to the entries `steps` of the load steps of `solved`, and gives the sets that drag a body.
pub(super) fn add_to_steps(
    steps: &mut [Value],
    model: &SolidModel,
    bodies: &BodiesSetup,
    pairs: &[ContactPair],
    solved: &ContactResult,
) -> Vec<Drag> {
    let dofs = model.dof_map();
    for (said, step) in steps.iter_mut().zip(&solved.steps) {
        said["reactions"] = told(&bodies.held, &dofs, &step.reactions);
    }
    let few: Vec<(&FixedSet, &[bool; 3])> = bodies
        .held
        .iter()
        .zip(&bodies.held_directions)
        .filter(|((_, n), _)| (1..=FEW).contains(&n.len()))
        .collect();
    if few.is_empty() || pairs.iter().all(|p| p.friction == 0.0) {
        return Vec::new();
    }
    let part_of = parts(model);
    let mesh = model.mesh();
    let on = |surface: &str| -> BTreeSet<usize> {
        let faces = mesh.surface_set(surface).unwrap_or(&[]).iter();
        faces
            .flat_map(|&f| mesh.face_nodes(f))
            .filter_map(|n| part_of[n])
            .collect()
    };
    let touched = |p: &ContactPair| {
        let mut bodies = on(&p.contactor);
        if let Target::Surface(s) = &p.target {
            bodies.extend(on(s));
        }
        bodies
    };
    let touched: Vec<BTreeSet<usize>> = pairs.iter().map(touched).collect();
    let mut out = Vec::new();
    for ((name, nodes), own_directions) in few {
        let own: BTreeSet<usize> = nodes.iter().filter_map(|&n| part_of[n]).collect();
        let mut worst: Option<Drag> = None;
        for (k, step) in solved.steps.iter().enumerate() {
            let limits = step.friction.iter().filter(|f| !touched[f.pair].is_disjoint(&own));
            let limit: f64 = limits.map(|f| f.limit).sum();
            let force = sum(nodes, &dofs, &step.reactions)
                .iter()
                .zip(own_directions)
                .map(|(f, &own)| if own { f * f } else { 0.0 })
                .sum::<f64>()
                .sqrt();
            let share = if limit > 0.0 { force / limit } else { 0.0 };
            if share > worst.as_ref().map_or(SHARE, |w| w.share) {
                worst = Some(Drag {
                    name: name.clone(),
                    nodes: nodes.len(),
                    force,
                    share,
                    step: k + 1,
                });
            }
        }
        out.extend(worst);
    }
    out
}

/// Warns of the sets that drag a body, each where it does so most; `found`: the name of the state, if any, and its sets.
pub(super) fn warn(r: &mut Map<String, Value>, found: &[(Option<&str>, &[Drag])]) {
    let of_pass = pass(r).map_or(String::new(), |n| format!(" in pass {n}"));
    let all = || {
        found
            .iter()
            .flat_map(|(state, drags)| drags.iter().map(move |d| (*state, d)))
    };
    let names: BTreeSet<&String> = all().map(|(_, d)| &d.name).collect();
    for name in names {
        let own = all().filter(|(_, d)| d.name == *name);
        let Some((state, d)) = own.max_by(|a, b| a.1.share.total_cmp(&b.1.share)) else {
            continue;
        };
        let state = state.map_or(String::new(), |s| format!(" of the state {s}{of_pass}"));
        let nodes = if d.nodes == 1 {
            "node bears".to_string()
        } else {
            format!("{} nodes bear", d.nodes)
        };
        shell_sections::warn(
            r,
            format!(
                "constraints.{name}: its {nodes} {:.3e} N in load step {}{state}, {:.1} % of what the friction of the \
                 contacts on that body can bear. A set of so few nodes drags the body when it or the body around it grows or \
                 moves, and that loads the contacts. Look whether it should bear a load at all",
                d.force,
                d.step,
                100.0 * d.share
            ),
        );
    }
}

/// Adds `reactions` to the entries `states` of the report, in a cycle with the pass that they belong to.
pub(super) fn add_to_states(r: &mut Map<String, Value>, setup: &SolidSetup, states: &[SolvedState]) {
    let sets = of_model(&setup.model, &setup.constraint_sets);
    let dofs = setup.model.dof_map();
    let pass = pass(r);
    let entries = r.get_mut("states").and_then(Value::as_array_mut);
    for (entry, s) in entries.into_iter().flatten().zip(states) {
        if let Some(re) = s.reactions.as_deref().filter(|re| re.len() == dofs.n_equations()) {
            entry["reactions"] = told(&sets, &dofs, re);
            if let Some(n) = pass {
                entry["reactions_pass"] = json!(n);
            }
        }
    }
}
