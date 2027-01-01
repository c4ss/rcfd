//! F-1666 (ADR 1748): `[flat_faces.<name>]`, a node set that shares one unknown displacement along a direction, free or under
//! a total force, while its nodes move freely across it. The end of a slice out of a long part or a row is such a face.
//!
//! The table is taken out of the parsed file before the others and checked by a schema of its own ([`flat_faces_schema`]).
//! `build` adds one linear row for each node but the first; the force acts on that one alone, since all of them share the
//! motion that it works on.

use super::bodies::{at_table, body_name};
use super::*;
use rcfd_fem::constraint::parts;
use rcfd_fem::mpc::transformation;
use std::collections::{BTreeMap, BTreeSet};

pub(super) const TABLE: &str = "flat_faces";
/// The tables it does not go with, beside those that a temperature does not.
const REFUSED: [&str; 1] = ["rigid_sets"];
/// The longest row of nodes that follow one another that `add_oblique` puts in order.
const LONGEST: usize = 20;
/// Below this length what the other constraints leave of a direction is nothing.
const HELD: f64 = 1.0e-9;

/// A flat face of a built case.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatFace {
    /// The name.
    pub name: String,
    /// The direction, of length 1.
    pub direction: Vec3,
    /// The total force along the direction, N.
    pub force: f64,
    /// The nodes; the first in the order of the set.
    pub nodes: Vec<usize>,
    /// The node the others follow, which takes the force.
    pub first: usize,
    /// A motion of 1 along the direction at the nodes of the face on which no other constraint does work, by node; `None`
    /// where there is none (D10).
    motion: Option<BTreeMap<usize, Vec3>>,
    /// The names of the bodies with nodes on the face (ADR 1799 D5).
    pub bodies: Vec<String>,
    /// The later faces on the same plane that share a body with this one: their place in the list, and the names of the
    /// bodies (ADR 1799 D2).
    beside: Vec<(usize, Vec<String>)>,
}

/// The schema of `[flat_faces]`, as the table `flat_faces` of an object.
pub fn flat_faces_schema() -> Schema {
    let face = Schema::object()
        .doc("A node set that stays flat: its nodes share one displacement along a direction and move freely across it")
        .field("set", Schema::string("").doc("The node set (required)"))
        .field(
            "direction",
            Schema::list(Schema::float(0.0)).doc("The direction, 3 numbers of any length above 0 (required)"),
        )
        .field(
            "force",
            Schema::float(0.0)
                .dim(Dimension::FORCE)
                .doc("The total force along the direction; 0 = free"),
        );
    Schema::object()
        .doc("The flat faces of a solid case file (F-1666, ADR 1748)")
        .field(TABLE, Schema::named(face).doc("Faces that stay flat and move freely"))
}

/// The parsed file without `[flat_faces]`, and the table alone; `(None, None)` without it.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let mut main = raw.clone();
    match main.as_object_mut().and_then(|m| m.remove(TABLE)) {
        Some(v) => (Some(main), Some(json!({ TABLE: v }))),
        None => (None, None),
    }
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `a` less its part along each of `rows`, which are of length 1 and at right angles.
fn across(mut a: Vec3, rows: &[Vec3]) -> Vec3 {
    for q in rows {
        let along = dot(a, *q);
        a = std::array::from_fn(|c| a[c] - along * q[c]);
    }
    a
}

/// Adds the direction of `a` to `rows`, if they do not hold it yet.
fn hold(rows: &mut Vec<Vec3>, a: Vec3) {
    let size = dot(a, a).sqrt();
    // twice, for a row that is nearly one of the others
    let left = across(across(a, rows), rows);
    let length = dot(left, left).sqrt();
    if length > HELD * size {
        rows.push(left.map(|c| c / length));
    }
}

/// The directions that the constraints of one node alone fix, per node.
fn held_directions(model: &SolidModel) -> BTreeMap<usize, Vec<Vec3>> {
    let mut held: BTreeMap<usize, Vec<Vec3>> = BTreeMap::new();
    for c in model.constraints() {
        match c {
            Constraint::Displacement { set, component, .. } if *component < 3 => {
                for &n in model.mesh().node_set(set).unwrap_or(&[]) {
                    let mut a = [0.0; 3];
                    a[*component] = 1.0;
                    hold(held.entry(n).or_default(), a);
                }
            }
            Constraint::Linear { terms, .. } => {
                let Some(node) = terms.first().map(|t| t.node) else {
                    continue;
                };
                if terms.iter().all(|t| t.node == node && t.component < 3) {
                    let mut a = [0.0; 3];
                    for t in terms {
                        a[t.component] += t.coefficient;
                    }
                    hold(held.entry(node).or_default(), a);
                }
            }
            _ => {}
        }
    }
    held
}

/// The row `d . u_n - d . u_first = 0`, with the component first for which it is solved (D3).
fn row(d: Vec3, node: usize, first: usize) -> Constraint {
    let largest = d.iter().fold(0.0f64, |a, c| a.max(c.abs()));
    let lead = (0..3).find(|&c| d[c].abs() >= 0.1 * largest).unwrap_or(0);
    let order = [lead, (lead + 1) % 3, (lead + 2) % 3];
    let of = |n: usize, sign: f64| {
        let own = order.into_iter().filter(|&c| d[c] != 0.0);
        own.map(move |c| LinearTerm::new(n, c, sign * d[c]))
    };
    Constraint::linear(of(node, 1.0).chain(of(first, -1.0)).collect(), 0.0)
}

impl SolidCase {
    /// The refusals of D7 and of the values.
    pub(super) fn flat_faces_errors(&self) -> Vec<Diagnostic> {
        let Some(v) = &self.flat_faces else {
            return Vec::new();
        };
        let t = &self.text;
        let mut out = Vec::new();
        let mut table = |m: String| out.push(at_table(t, TABLE, m));
        let d = self.data();
        let kind = str_at(&d["analysis"], "type");
        let taken = |k: &str| k == "fatigue" && self.fatigue_states();
        let refused = ALL_ANALYSES.iter().chain(&temperature::REFUSED_TABLES).chain(&REFUSED);
        for k in refused.filter(|k| self.given(k) && !taken(k)) {
            table(format!("does not apply with [{k}]"));
        }
        if self.given("mesh.excluded_sets") {
            table("does not apply with mesh.excluded_sets".into());
        }
        let names = sorted_names(v);
        if names.is_empty() {
            table("required: at least one [flat_faces.<name>]".into());
        }
        for name in names {
            let at = |k: &str| format!("{TABLE}.{name}.{k}");
            if str_at(&v[&name], "set").is_empty() {
                out.push(diag(t, &at("set"), "required: a node set"));
            }
            if !direction_ok(&floats(&v[&name], "direction")) {
                let m = "required: 3 finite numbers, not all 0";
                out.push(diag(t, &at("direction"), m));
            }
            let force = f64_at(&v[&name], "force");
            if !force.is_finite() {
                out.push(diag(t, &at("force"), "must be finite"));
            } else if force != 0.0 && kind == "modal" {
                let m = "does not apply to [analysis] type = \"modal\": free vibration has no load";
                out.push(diag(t, &at("force"), m));
            }
        }
        out
    }

    /// Adds the rows of the faces to `model` (D2, D3); none without the table.
    pub(super) fn flat_faces_setup(&self, model: &mut SolidModel) -> Result<Vec<FlatFace>, Vec<Diagnostic>> {
        let Some(v) = &self.flat_faces else {
            return Ok(Vec::new());
        };
        let t = &self.text;
        let mut errs = Vec::new();
        let mut faces = Vec::new();
        for name in sorted_names(v) {
            let set = str_at(&v[&name], "set");
            let Some(nodes) = model.mesh().node_set(set).filter(|n| !n.is_empty()) else {
                let known: Vec<&str> = model.mesh().node_set_names().collect();
                let m = format!("node set '{set}' does not exist (node sets: {})", known.join(", "));
                errs.push(diag(t, &format!("{TABLE}.{name}.set"), m));
                continue;
            };
            let d = floats(&v[&name], "direction");
            // the largest component first, so that no square runs over
            let largest = d.iter().fold(0.0f64, |a, c| a.max(c.abs()));
            let d: Vec3 = std::array::from_fn(|c| d[c] / largest);
            let length = dot(d, d).sqrt();
            faces.push(FlatFace {
                name: name.clone(),
                direction: d.map(|c| c / length),
                force: f64_at(&v[&name], "force"),
                nodes: nodes.to_vec(),
                first: nodes[0],
                motion: None,
                bodies: Vec::new(),
                beside: Vec::new(),
            });
        }
        if !errs.is_empty() {
            return Err(errs);
        }
        let mut tied = BTreeSet::new();
        if let Some(b) = &self.bodies {
            for name in sorted_names(&b["ties"]) {
                for s in strings(&b["ties"][&name], "surfaces") {
                    tied.extend(model.mesh().surface_set_nodes(&s).unwrap_or_default());
                }
            }
        }
        // ADR 1777 D3: a section takes no node with a force. What is wrong with a section `bodies_setup` says.
        let preloads = self.bodies.as_ref().map(|b| &b["preloads"]).filter(|p| p.is_object());
        let sections = preloads.and_then(|p| self.preload_sections(p, model.mesh()).ok());
        let nodes = sections.iter().flatten().flat_map(|p| p.preload.section.nodes());
        let cut: BTreeSet<usize> = nodes.copied().collect();
        let held = held_directions(model);
        let on: Vec<BTreeSet<usize>> = faces.iter().map(|f| f.nodes.iter().copied().collect()).collect();
        let directions: Vec<Vec3> = faces.iter().map(|f| f.direction).collect();
        for (i, f) in faces.iter_mut().enumerate() {
            let others = |n: &usize| {
                (0..on.len())
                    .filter(|&j| j != i && on[j].contains(n))
                    .collect::<Vec<_>>()
            };
            let alone = |n: &&usize| !tied.contains(*n) && !cut.contains(*n) && others(n).is_empty();
            f.first = f.nodes.iter().find(alone).copied().unwrap_or(f.nodes[0]);
            let mut motion = BTreeMap::new();
            for n in &f.nodes {
                let mut rows = held.get(n).cloned().unwrap_or_default();
                for j in others(n) {
                    hold(&mut rows, directions[j]);
                }
                let free = across(f.direction, &rows);
                let along = dot(free, f.direction);
                if along <= HELD {
                    let m = format!(
                        "node {n} at {:?} is held along the direction by the constraints or the other flat faces there, so \
                         the face can not move",
                        model.mesh().nodes()[*n]
                    );
                    errs.push(diag(t, &format!("{TABLE}.{}.set", f.name), m));
                    break;
                }
                motion.insert(*n, free.map(|c| c / along));
            }
            f.motion = Some(motion);
        }
        // the rows of the oblique ones wait for those of the ties: `add_oblique`
        let (later, mut faces): (Vec<_>, Vec<_>) = faces.into_iter().partition(oblique);
        if !errs.is_empty() {
            return Err(errs);
        }
        for f in &faces {
            for &n in f.nodes.iter().filter(|&&n| n != f.first) {
                model
                    .add_constraint(row(f.direction, n, f.first))
                    .map_err(|e| vec![diag(t, &format!("{TABLE}.{}", f.name), e.to_string())])?;
            }
        }
        faces.extend(later);
        Ok(faces)
    }
}

/// Whether the direction of a face has more than one component.
fn oblique(f: &FlatFace) -> bool {
    f.direction.iter().filter(|c| **c != 0.0).count() > 1
}

/// Adds the rows of the oblique faces behind those of the ties, which are the constraints from `own` on (ADR 1756
/// amendment 2): first those of the nodes that follow no other, and each further node after the nodes of the face that it
/// follows. The row of a node that follows nodes of the face says nothing new by then and is dropped. The other way round it
/// could be solved for a component of a node that leads, whose own row would then close a chain.
pub(super) fn add_oblique(faces: &mut [FlatFace], model: &mut SolidModel, own: usize) -> rcfd_fem::Result<()> {
    let mut leads: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for c in &model.constraints()[own..] {
        let Constraint::Linear { terms, .. } = c else {
            continue;
        };
        if let Some((node, others)) = terms.split_first() {
            let real = others
                .iter()
                .filter(|t| t.node != node.node && t.coefficient.abs() > HELD);
            leads.entry(node.node).or_default().extend(real.map(|t| t.node));
        }
    }
    for f in faces.iter_mut().filter(|f| oblique(f)) {
        // how many nodes stand one behind the other before a node, 0 for one that follows none
        let follows = f.nodes.iter().filter(|n| leads.contains_key(n));
        let mut depth: BTreeMap<usize, usize> = follows.map(|&n| (n, 1)).collect();
        // every pass settles one more step; nodes that follow each other in a ring would never end
        for _ in 0..LONGEST {
            let next = depth.keys().map(|n| {
                let before = leads[n].iter().filter_map(|m| depth.get(m)).max();
                (*n, 1 + before.unwrap_or(&0))
            });
            let next = next.collect();
            if depth == next {
                break;
            }
            depth = next;
        }
        let at = |n: &usize| depth.get(n).copied().unwrap_or(0);
        let mut order = f.nodes.clone();
        order.sort_by_key(at);
        if at(&f.first) > 0 {
            f.first = order[0];
        }
        for &n in order.iter().filter(|&&n| n != f.first) {
            model.add_constraint(row(f.direction, n, f.first))?;
        }
    }
    Ok(())
}

/// Carries the motion of each face on across the ties of `model`, and drops one that a constraint does not allow (D10).
pub(super) fn carry_motions(faces: &mut [FlatFace], model: &SolidModel) {
    for f in faces {
        f.motion = f.motion.take().and_then(|m| carried(m, model));
    }
}

/// `motion` with the nodes off the face that a linear row makes follow it; `None` if a constraint still works on it.
fn carried(motion: BTreeMap<usize, Vec3>, model: &SolidModel) -> Option<BTreeMap<usize, Vec3>> {
    let mut all = motion.clone();
    let rows = || {
        model.constraints().iter().filter_map(|c| match c {
            Constraint::Linear { terms, .. } => Some(terms),
            _ => None,
        })
    };
    let part = |all: &BTreeMap<usize, Vec3>, t: &LinearTerm| {
        let at = all.get(&t.node).filter(|_| t.component < 3);
        t.coefficient * at.map_or(0.0, |v| v[t.component])
    };
    // the first term of a row of a tie is the one that follows the others
    for terms in rows() {
        let Some((first, others)) = terms.split_first() else {
            continue;
        };
        if motion.contains_key(&first.node) || first.component > 2 || first.coefficient == 0.0 {
            continue;
        }
        let sum: f64 = others.iter().map(|t| part(&all, t)).sum();
        if sum != 0.0 {
            all.entry(first.node).or_default()[first.component] = -sum / first.coefficient;
        }
    }
    let still = |sum: f64, size: f64| sum.abs() <= 1.0e-10 * size;
    let kept = rows().all(|terms| {
        let parts = || terms.iter().map(|t| part(&all, t));
        still(parts().sum(), parts().map(f64::abs).sum())
    });
    let held = model.constraints().iter().all(|c| match c {
        Constraint::Displacement { set, component, .. } if *component < 3 => {
            let nodes = model.mesh().node_set(set).unwrap_or(&[]);
            let at = |n: &usize| all.get(n).map_or(0.0, |v| v[*component]);
            nodes.iter().all(|n| still(at(n), 1.0))
        }
        _ => true,
    });
    (kept && held).then_some(all)
}

/// The forces of the faces as a load; `None` without one.
fn forces(faces: &[FlatFace]) -> Option<Load> {
    let own = faces.iter().filter(|f| f.force != 0.0);
    let values: Vec<(usize, Vec3)> = own.map(|f| (f.first, f.direction.map(|c| c * f.force))).collect();
    (!values.is_empty()).then(|| Load::nodal_forces(values))
}

/// Adds the forces to the loads of the case: after the field of a heat solution, since the stages of a contact find their
/// loads by their place, and what stands behind them always acts.
pub(super) fn add_forces(setup: &mut SolidSetup) -> Result<(), Vec<Diagnostic>> {
    let Some(load) = forces(&setup.flat_faces) else {
        return Ok(());
    };
    let added = setup.model.add_load(load);
    added.map_err(|e| vec![at_table(&setup.text, TABLE, e.to_string())])
}

/// Gives the states of `[fatigue.states]` the forces, and the solver of [`analysis`].
pub(super) fn prepare(analysis: &mut Option<Part2Analysis>, faces: &[FlatFace]) -> rcfd_fem::Result<()> {
    let Some(Part2Analysis::FatigueStates { states, solver, .. }) = analysis else {
        return Ok(());
    };
    if let SolidAnalysis::Static(o) = self::analysis(SolidAnalysis::Static(solver.clone()), faces) {
        *solver = o;
    }
    if let Some(load) = forces(faces) {
        for state in states {
            state.model.add_load(load.clone())?;
        }
    }
    Ok(())
}

/// The analysis of a case with a flat face takes the supernodal factor in the place of the envelope, as one with ties (D8).
pub(super) fn analysis(analysis: SolidAnalysis, faces: &[FlatFace]) -> SolidAnalysis {
    match analysis {
        SolidAnalysis::Static(mut o) if !faces.is_empty() && o.solver == StaticSolver::Direct => {
            o.solver = StaticSolver::SupernodalDirect;
            SolidAnalysis::Static(o)
        }
        other => other,
    }
}

/// The solved model, and at each of its unknowns the displacement and the force of the constraints.
pub(super) type Solved<'a> = (&'a SolidModel, &'a [f64], Option<&'a [f64]>);

/// Why the force of a face is not told apart (ADR 1777 D5).
const WITH_TIES: &str =
    "a tie makes nodes of the face follow nodes off it, so the force on the face can not be told from what \
                         the tie hands over; force_with_ties has both";
const NO_MOTION: &str = "the constraints together leave the face no motion along its direction";
const NO_FORCES: &str = "the solve gives no forces of the constraints";

/// A motion of 1 along the direction of `f` that all constraints of `model` allow; `None` without one.
fn allowed(f: &FlatFace, model: &SolidModel) -> Option<Vec<f64>> {
    let t = transformation(model, &[]).ok()?;
    let (rows, dofs) = (t.t(), model.dof_map());
    let first = |c: usize| dofs.equation(f.first, c);
    let of = (0..3).filter(|&c| f.direction[c] != 0.0).filter_map(first);
    let mut free: Vec<usize> = of
        .flat_map(|e| &rows.col[rows.row_ptr[e]..rows.row_ptr[e + 1]])
        .copied()
        .collect();
    free.sort_unstable();
    free.dedup();
    free.into_iter().find_map(|j| {
        let mut q = vec![0.0; t.independent().len()];
        q[j] = 1.0;
        let mut v = vec![0.0; t.n_unknowns()];
        rows.matvec(&q, &mut v);
        let along = (0..3)
            .map(|c| first(c).map_or(0.0, |e| f.direction[c] * v[e]))
            .sum::<f64>();
        (along.abs() > HELD).then(|| v.iter().map(|x| x / along).collect())
    })
}

/// The entry `flat_faces` of the report (D9) for a solved model, or for modes
/// without it; `None` without a face.
pub(super) fn report(faces: &[FlatFace], solved: Option<Solved>) -> Option<Value> {
    if faces.is_empty() {
        return None;
    }
    let of = |f: &FlatFace| {
        let mut v = json!({"direction": f.direction, "nodes": f.nodes.len()});
        if let Some(note) = note(f) {
            v["bodies"] = json!(f.bodies);
            v["note"] = json!(note);
        }
        if let Some((model, u, reactions)) = solved {
            let dofs = model.dof_map();
            let at = |values: &[f64], n: usize| -> Vec3 {
                std::array::from_fn(|c| dofs.equation(n, c).map_or(0.0, |e| values[e]))
            };
            // ADR 1777 D4: the second nodes of a section follow the first ones
            let motion = f.motion.clone().and_then(|m| carried(m, model));
            let found = motion.as_ref().zip(reactions).map(|(motion, r)| {
                let work = motion.iter().map(|(&n, m)| dot(at(r, n), *m));
                f.force + work.sum::<f64>()
            });
            v["displacement"] = json!(dot(at(u, f.first), f.direction));
            v["given_force"] = json!(f.force);
            v["force"] = json!(found);
            if found.is_none() {
                let all = reactions.map(|r| {
                    let work = |m: Vec<f64>| r.iter().zip(&m).map(|(a, b)| a * b).sum::<f64>();
                    allowed(f, model).map(|m| f.force + work(m))
                });
                v["force_with_ties"] = json!(all.flatten());
                v["force_why"] = json!(match all {
                    None => NO_FORCES,
                    Some(None) => NO_MOTION,
                    Some(Some(_)) => WITH_TIES,
                });
            }
        }
        (f.name.clone(), v)
    };
    Some(Value::Object(faces.iter().map(of).collect()))
}

/// How near the places of two faces must be to lie on one plane, of the size of the mesh (ADR 1799 D2).
const ONE_PLANE: f64 = 1.0e-6;
/// The part of the displacement below which the distance between two faces is none (ADR 1799 D3).
const NO_STEP: f64 = 1.0e-6;

/// Finds the bodies on each face, and the faces on one plane that share a body (ADR 1799 D2, D5).
pub(super) fn neighbours(faces: &mut [FlatFace], model: &SolidModel) {
    if faces.is_empty() {
        return;
    }
    let mesh = model.mesh();
    let part_of = parts(model);
    let on: Vec<BTreeSet<usize>> = faces
        .iter()
        .map(|f| f.nodes.iter().filter_map(|&n| part_of[n]).collect())
        .collect();
    let one = part_of.iter().flatten().collect::<BTreeSet<_>>().len() == 1;
    let mut names = BTreeMap::new();
    for &root in on.iter().flatten() {
        let name = || {
            body_name(mesh, &part_of, root).unwrap_or_else(|| match one {
                true => "the only body".into(),
                false => format!("the body of node {root}"),
            })
        };
        names.entry(root).or_insert_with(name);
    }
    let named = |roots: &mut dyn Iterator<Item = &usize>| roots.map(|r| names[r].clone()).collect::<Vec<_>>();
    // the least and the greatest place of `nodes` along `d`
    let span = |nodes: &mut dyn Iterator<Item = usize>, d: Vec3| {
        nodes.fold([f64::INFINITY, f64::NEG_INFINITY], |[lo, hi], n| {
            let at = dot(mesh.nodes()[n], d);
            [lo.min(at), hi.max(at)]
        })
    };
    let size = (0..3).fold(0.0f64, |a, c| {
        let mut axis = [0.0; 3];
        axis[c] = 1.0;
        let [lo, hi] = span(&mut (0..mesh.nodes().len()), axis);
        a.max(hi - lo)
    });
    for i in 0..faces.len() {
        faces[i].bodies = named(&mut on[i].iter());
        let d = faces[i].direction;
        let [lo, hi] = span(&mut faces[i].nodes.iter().copied(), d);
        for j in i + 1..faces.len() {
            let left = across(faces[j].direction, &[d]);
            let [low, high] = span(&mut faces[j].nodes.iter().copied(), d);
            let near = low <= hi + ONE_PLANE * size && lo <= high + ONE_PLANE * size;
            let shared = named(&mut on[i].intersection(&on[j]));
            if dot(left, left).sqrt() <= HELD && near && !shared.is_empty() {
                faces[i].beside.push((j, shared));
            }
        }
    }
}

/// What a face says that holds several bodies (ADR 1799 D4).
fn note(f: &FlatFace) -> Option<String> {
    (f.bodies.len() > 1).then(|| {
        format!(
            "{TABLE}.{} holds nodes of several bodies ({}): they are forced to the same movement along its direction. If each \
             is to move by itself, give each a face of its own on a node set with `{}`",
            f.name,
            f.bodies.join(", "),
            node_set_body::KEY
        )
    })
}

/// The pairs of faces on one plane that share a body: both, and the names of the bodies.
fn pairs(faces: &[FlatFace]) -> impl Iterator<Item = (&FlatFace, &FlatFace, String)> {
    let of = move |f| -> Vec<_> {
        let f: &FlatFace = f;
        let pair = |(j, shared): &(usize, Vec<String>)| (f, &faces[*j], shared.join(", "));
        f.beside.iter().map(pair).collect()
    };
    faces.iter().flat_map(of)
}

impl SolidSetup {
    /// One line for each two flat faces between which a body can get a step (ADR 1799 D2); empty without one.
    pub fn flat_face_hints(&self) -> Vec<String> {
        let line = |(a, b, shared): (&FlatFace, &FlatFace, String)| {
            format!(
                "{TABLE}.{}: it lies on one plane with {TABLE}.{} and both hold nodes of {shared}: each face has a displacement \
                 of its own, so this body can get a step between them. One face for the whole body does not: a node set with \
                 `{}` takes the nodes of one body only",
                a.name,
                b.name,
                node_set_body::KEY
            )
        };
        pairs(&self.flat_faces).map(line).collect()
    }

    /// One line for each flat face that holds several bodies, which may be wanted (ADR 1799 D4); empty without one.
    pub fn flat_face_notes(&self) -> Vec<String> {
        self.flat_faces.iter().filter_map(note).collect()
    }
}

/// The name of a state, `None` for a static case; its model; and the displacement at each unknown.
pub(super) type Moved<'a> = (Option<&'a str>, &'a SolidModel, &'a [f64]);

/// Adds to the `warnings` of a report how far two faces that share a body have moved apart, in the state with the largest
/// distance (ADR 1799 D3).
pub(super) fn add_steps(report: &mut Map<String, Value>, faces: &[FlatFace], states: &[Moved]) {
    for (a, b, shared) in pairs(faces) {
        let step = |(k, &(_, model, u)): (usize, &Moved)| {
            let dofs = model.dof_map();
            let along = |f: &FlatFace| {
                let part = |c: usize| dofs.equation(f.first, c).map_or(0.0, |e| a.direction[c] * u[e]);
                (0..3).map(part).sum::<f64>()
            };
            let (x, y) = (along(a), along(b));
            let far = (x - y).abs();
            (far > NO_STEP * x.abs().max(y.abs())).then_some((far, k))
        };
        let Some((far, k)) = states
            .iter()
            .enumerate()
            .filter_map(step)
            .max_by(|x, y| x.0.total_cmp(&y.0))
        else {
            continue;
        };
        let state = states[k].0.map(|n| format!(" in the state {n}")).unwrap_or_default();
        let m = format!(
            "{TABLE}.{} and {TABLE}.{} lie on one plane and have moved {far:.3e} m apart{state}: {shared} has a step there, and the \
             stress near it is not that of a flat face",
            a.name, b.name
        );
        shell_sections::warn(report, m);
    }
}
