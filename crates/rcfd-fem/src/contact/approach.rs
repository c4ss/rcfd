//! A body that touches nothing at the start is brought to touch by its load (F-1660, ADR 1742). Weak springs hold it at the
//! place where it is, the case is solved, the springs are fixed anew to the place reached, and so on (the proximal point
//! method). Once they carry nothing they are taken away and the case is solved once more: that solve is the result.

use super::fields::loose_at;
use super::friction::{ContactState, Stage};
use super::*;
use crate::constraint::parts;

/// The springs carry at most this share of the load when they are taken away (D8).
const CARRIED: f64 = 1e-6;
/// The most solves of an approach (D9).
const SOLVES: usize = 60;
/// The most that one solve moves a body, over the size of a face (D7).
const REACH: f64 = 0.25;

/// Springs to a place, one per unknown.
#[derive(Debug, Clone)]
pub(super) struct Hold {
    springs: Vec<(usize, f64)>,
    place: Vec<f64>,
}

impl Hold {
    pub(super) fn stiffness(&self) -> Vec<(usize, usize, f64)> {
        self.springs.iter().map(|&(e, k)| (e, e, k)).collect()
    }

    pub(super) fn add_loads(&self, f: &mut [f64]) {
        for &(e, k) in &self.springs {
            f[e] += k * self.place[e];
        }
    }
}

/// How a body came to touch.
#[derive(Debug, Clone, PartialEq)]
pub struct Moved {
    /// The smallest node of the body.
    pub body: usize,
    /// The mean displacement of its nodes at the end of the approach, m.
    pub by: Vec3,
}

/// What [`solve`] did before its result; no body in it for a case whose bodies are all held at the start.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Approach {
    /// The bodies that nothing held at the start.
    pub bodies: Vec<Moved>,
    /// The solves with springs.
    pub solves: usize,
    /// What the springs carried in the last of them, over the load on the bodies.
    pub share: f64,
    /// Whether the springs are in the result ([`Until::Held`] alone).
    pub held: bool,
}

/// When an approach ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Until {
    /// Every body is held without the springs; else it is refused.
    Touching,
    /// After one solve if a body is still free then: the springs, as stiff as for this load (N) on the body, stay in the
    /// result. For the tightening of a preload, in which the loads of the case do not act.
    Held(f64),
}

/// The bodies of a model by their smallest nodes, and the nodes of those in question.
struct Bodies {
    part_of: Vec<Option<usize>>,
    roots: Vec<usize>,
}

impl Bodies {
    fn nodes(&self, root: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.part_of.len()).filter(move |&n| self.part_of[n] == Some(root))
    }
}

/// The largest load on one of `bodies`, N: the larger of its force and of its moment about the middle of the body over the
/// distance of the farthest node.
fn largest_load(model: &SolidModel, bodies: &Bodies, f: &[f64]) -> f64 {
    let dofs = model.dof_map();
    let x = model.mesh().nodes();
    let at = |n: usize| dofs.equation(n, 0).map_or([0.0; 3], |e| [f[e], f[e + 1], f[e + 2]]);
    let of = |&root: &usize| {
        let count = bodies.nodes(root).count().max(1) as f64;
        let middle = bodies
            .nodes(root)
            .fold([0.0; 3], |s, n| add(s, x[n]))
            .map(|v| v / count);
        let (mut force, mut moment, mut radius) = ([0.0; 3], [0.0; 3], 0.0f64);
        for n in bodies.nodes(root) {
            let arm = sub(x[n], middle);
            force = add(force, at(n));
            moment = add(moment, cross(arm, at(n)));
            radius = radius.max(norm(arm));
        }
        norm(force).max(if radius > 0.0 { norm(moment) / radius } else { 0.0 })
    };
    bodies.roots.iter().map(of).fold(0.0, f64::max)
}

fn bodies_of(model: &SolidModel, roots: Vec<usize>) -> Bodies {
    Bodies {
        part_of: parts(model),
        roots,
    }
}

/// The largest load of `model` on a body that nothing holds at the start, N; 0 without such a body.
pub fn load_on_loose(model: &SolidModel, pairs: &[ContactPair], options: &ContactOptions) -> Result<f64> {
    let bodies = bodies_of(model, loose_at(model, pairs, options, None)?);
    if bodies.roots.is_empty() {
        return Ok(0.0);
    }
    Ok(largest_load(model, &bodies, &nodal_load_vector(model, &[])?))
}

/// The bodies of `model` that nothing holds at the start and that have no node on a surface of a pair: no load can bring
/// them to touch.
pub fn out_of_contact(model: &SolidModel, pairs: &[ContactPair], options: &ContactOptions) -> Result<Vec<usize>> {
    let part_of = parts(model);
    let mut on = BTreeMap::new();
    for p in pairs {
        let target = match &p.target {
            Target::Surface(set) => Some(set),
            _ => None,
        };
        for set in std::iter::once(&p.contactor).chain(target) {
            for f in surface_faces(model, set)? {
                on.extend(f.nodes.iter().map(|&n| (part_of[n], ())));
            }
        }
    }
    let mut loose = loose_at(model, pairs, options, None)?;
    loose.retain(|&r| !on.contains_key(&Some(r)));
    Ok(loose)
}

fn refused(root: usize, reason: impl std::fmt::Display) -> FemError {
    FemError::InvalidValue {
        key: "open start",
        reason: format!("the body of node {root}: {reason}"),
    }
}

/// What the pairs say of a body in a state.
struct Seen {
    /// A point of a surface of the body bears a force.
    touches: bool,
    /// The smallest gap at a point of its surfaces; `None` when no opposite face is in reach.
    gap: Option<f64>,
}

fn look(set: &ContactSet, bodies: &Bodies, state: Option<&ContactState>) -> Result<Vec<Seen>> {
    let all = match state {
        Some(s) => {
            set.resume(s)?;
            set.evaluate_all(&s.displacement)?
        }
        None => set.evaluate_all(&vec![0.0; set.dofs.n_equations()])?,
    };
    let of = |&root: &usize| {
        let mut seen = Seen {
            touches: false,
            gap: None,
        };
        for e in all.iter().flatten() {
            let Some(kin) = &e.kin else { continue };
            if kin.nodes.iter().any(|&n| bodies.part_of[n] == Some(root)) {
                seen.touches |= e.force > 0.0;
                seen.gap = Some(seen.gap.map_or(e.gap, |g: f64| g.min(e.gap)));
            }
        }
        seen
    };
    Ok(bodies.roots.iter().map(of).collect())
}

/// The contact solve [`super::solve`] of a model of which bodies may touch nothing at the start: their loads bring them to
/// touch. Without friction, for the linear body. Refuses a body that its load does not bring to touch, and one that touches
/// and can still move as a whole.
pub fn solve(
    model: &SolidModel,
    forces: &[NodalForceAt],
    pairs: &[ContactPair],
    options: &ContactOptions,
    until: Until,
) -> Result<(ContactResult, Approach)> {
    model.validate()?;
    if options.kinematics != Kinematics::Linear || pairs.iter().any(|p| p.friction > 0.0) {
        return Err(FemError::InvalidValue {
            key: "open start",
            reason: "needs the linear body and contacts without friction (ADR 1742 D10)".to_string(),
        });
    }
    let bodies = bodies_of(model, loose_at(model, pairs, options, None)?);
    if bodies.roots.is_empty() {
        let r = super::solve(model, &[], forces, pairs, options)?;
        return Ok((r, Approach::default()));
    }
    let dofs = model.dof_map();
    let set = ContactSet::new(model, pairs, options)?;
    let f = nodal_load_vector(model, forces)?;
    let load = match until {
        Until::Touching => largest_load(model, &bodies, &f),
        Until::Held(load) => load,
    };

    // D7: the most a solve may move a body, and what the first one shall
    let mut most = f64::INFINITY;
    for p in pairs {
        let faces = model.mesh().surface_set(&p.contactor).unwrap_or(&[]);
        let area: f64 = faces.iter().map(|&f| model.mesh().face_area(f)).sum();
        most = most.min(REACH * (area / faces.len().max(1) as f64).sqrt());
    }
    let gaps = look(&set, &bodies, None)?;
    let first = gaps.iter().filter_map(|s| s.gap).fold(0.0, f64::max);
    let mut step = if first > 0.0 { first.min(most) } else { most };
    let counts: Vec<f64> = bodies.roots.iter().map(|&r| bodies.nodes(r).count() as f64).collect();
    // without a load of its own a body may still be pushed by another one, or grow by heat
    let force = if load > 0.0 {
        load
    } else {
        let pull = f.iter().map(|v| v.abs()).fold(0.0, f64::max);
        if pull > 0.0 {
            pull
        } else {
            1e-6 * pairs.iter().map(|p| p.penalty).fold(0.0, f64::max) * most * most * step
        }
    };
    let mut softer = 1.0;
    let mut state: Option<ContactState> = None;
    let mut out = Approach::default();
    loop {
        let place = match &state {
            Some(s) => s.displacement.clone(),
            None => vec![0.0; dofs.n_equations()],
        };
        let mut springs = Vec::new();
        for (&root, count) in bodies.roots.iter().zip(&counts) {
            let k = softer * force / step / count;
            let own = bodies.nodes(root).filter_map(|n| dofs.equation(n, 0));
            springs.extend(own.flat_map(|e| (e..e + 3).map(move |e| (e, k))));
        }
        let hold = Hold { springs, place };
        let mut stage = Stage::new(model, 1).forces(forces.to_vec());
        stage.hold = Some(hold.clone());
        let r = drive(&[stage], pairs, options, state.as_ref(), &[])?;
        out.solves += 1;
        let u = r.result.displacement_values();
        // D8: the sum of the forces of the springs of a body, without sign
        let carried = |root: usize| -> f64 {
            let own = bodies.nodes(root).filter_map(|n| dofs.equation(n, 0));
            let k = hold
                .springs
                .iter()
                .find(|(e, _)| dofs.equation(root, 0) == Some(*e))
                .map_or(0.0, |s| s.1);
            own.map(|e| k * norm([0, 1, 2].map(|c| u[e + c] - hold.place[e + c])))
                .sum()
        };
        let most_carried = bodies.roots.iter().map(|&r| carried(r)).fold(0.0, f64::max);
        out.share = most_carried / force;
        out.bodies = bodies
            .roots
            .iter()
            .zip(&counts)
            .map(|(&body, count)| {
                let own = bodies.nodes(body).filter_map(|n| dofs.equation(n, 0));
                let sum = own.fold([0.0; 3], |s, e| add(s, [u[e], u[e + 1], u[e + 2]]));
                Moved {
                    body,
                    by: sum.map(|v| v / count),
                }
            })
            .collect();
        let loose = loose_at(model, pairs, options, Some(&r.end))?;
        let seen = look(&set, &bodies, Some(&r.end))?;
        if matches!(until, Until::Held(_)) && !loose.is_empty() {
            out.held = true;
            return Ok((r, out));
        }
        let open = seen.iter().position(|s| !s.touches);
        if let Some(b) = open {
            let root = bodies.roots[b];
            if out.share <= CARRIED {
                return Err(refused(root, "it touches nothing at the start and no load moves it"));
            }
            if seen[b].gap.is_none() && gaps[b].gap.is_some() {
                return Err(refused(root, "its load moves it away from every contact"));
            }
        } else if out.share <= CARRIED {
            if let Some(&root) = loose.first() {
                let m =
                    "its load has brought it to touch, but it can still move as a whole, which no constraint, tie or \
                         closed contact prevents";
                return Err(refused(root, m));
            }
            state = Some(r.end);
            break;
        }
        if out.solves == SOLVES {
            let root = bodies.roots[open.unwrap_or(0)];
            let m = match open {
                Some(_) => "it touches nothing",
                None => "it touches, but its load still moves it",
            };
            return Err(refused(root, format!("{m} after {SOLVES} solves of its approach")));
        }
        if open.is_some() {
            step = most.min(2.0 * step);
        } else if out.share < 0.1 {
            softer *= 0.1;
        }
        state = Some(r.end);
    }
    let stage = Stage::new(model, 1).forces(forces.to_vec());
    let r = drive(&[stage], pairs, options, state.as_ref(), &[])?;
    Ok((r, out))
}
