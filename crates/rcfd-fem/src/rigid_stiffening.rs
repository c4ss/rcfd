//! The stress stiffening of a rigid set (F-1254, ADR 1352): the second-order term of the forces that act on it.
//!
//! A node at `r_a` from the reference point of a rigid set moves by `t + w x r_a + 1/2 w x (w x r_a)` to second order in the
//! rotation `w`. The transformation of [`crate::mpc`] holds the first two terms; the third does work with the force `f_a` on
//! the node from everything but the set itself (loads, element forces, springs, reactions) and gives the stiffness
//!
//! `H = sum_a [(f_a . r_a) I - 1/2 (f_a r_a^T + r_a f_a^T)]`
//!
//! of the rotation, the limit of the geometric stiffness of an elastic region as its modulus grows. The loads are dead: a
//! pressure enters with its nodal forces of the reference state.
//!
//! Opt-in: [`crate::geometric::Prestress::with_rigid_sets`] and
//! [`crate::rotating::RotatingOptions::rigid_set_stiffening`].

use crate::constraint::prescribed_equations;
use crate::error::{FemError, Result, SetKind};
use crate::model::{Constraint, SolidModel, SolidResult};
use crate::mpc::Transformation;
use rcfd_core::vec3::{cross, dot, norm, Vec3};
use std::collections::BTreeSet;

type Mat3 = [[f64; 3]; 3];

/// Relative threshold of a pivot of the balance equations and of a rotation the constraints admit.
const RANK_TOLERANCE: f64 = 1e-10;

/// The forces on a set are in balance when their resultant is below this share of the sum of their magnitudes.
const BALANCE_TOLERANCE: f64 = 1e-6;

/// Below this share of the length of the set its nodes lie on one line.
const LINE_TOLERANCE: f64 = 1e-9;

fn invalid(key: &'static str, reason: String) -> FemError {
    FemError::InvalidValue { key, reason }
}

/// Adds the term of the force `f` at `r` to `h`.
fn add_force(h: &mut Mat3, f: Vec3, r: Vec3) {
    let fr = dot(f, r);
    for i in 0..3 {
        for j in 0..3 {
            let unit = if i == j { fr } else { 0.0 };
            h[i][j] += unit - 0.5 * (f[i] * r[j] + r[i] * f[j]);
        }
    }
}

fn quadratic(h: &Mat3, a: Vec3, b: Vec3) -> f64 {
    (0..3).map(|i| a[i] * dot(h[i], b)).sum()
}

/// An orthonormal basis of the rotations of a reference point that the constraints admit: the range of the rows of `T` for
/// the unknowns `w0..w0 + 3`.
fn admitted_rotations(tr: &Transformation, w0: usize) -> Result<Vec<Vec3>> {
    let t = tr.t();
    let row = |i: usize| (t.row_ptr[w0 + i]..t.row_ptr[w0 + i + 1]).map(|k| (t.col[k], t.val[k]));
    let mut gram = [0.0; 9];
    for i in 0..3 {
        for j in 0..3 {
            gram[3 * i + j] = row(i)
                .flat_map(|(c, v)| row(j).filter(move |&(d, _)| d == c).map(move |(_, u)| v * u))
                .sum();
        }
    }
    if gram.iter().all(|&g| g == 0.0) {
        return Ok(Vec::new());
    }
    let eig = rcfd_linalg::eigen::symmetric_eigen(&gram, 3).map_err(|e| FemError::Solver {
        solver: "symmetric_eigen",
        reason: e.to_string(),
    })?;
    let top = eig.values[2];
    Ok((0..3)
        .filter(|&k| eig.values[k] > RANK_TOLERANCE * top)
        .map(|k| [eig.vectors[k][0], eig.vectors[k][1], eig.vectors[k][2]])
        .collect())
}

/// The balance equations `A c = b` of the reactions `c` in reduced form.
struct Balance {
    /// Six rows, one column per reaction.
    a: Vec<Vec<f64>>,
    b: [f64; 6],
    /// `(row, column)` of each pivot.
    pivots: Vec<(usize, usize)>,
}

impl Balance {
    fn solve(mut a: Vec<Vec<f64>>, mut b: [f64; 6]) -> Balance {
        let largest = a.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
        let mut pivots: Vec<(usize, usize)> = Vec::new();
        loop {
            let mut best = (0, 0, RANK_TOLERANCE * largest);
            for (i, row) in a.iter().enumerate() {
                if pivots.iter().any(|p| p.0 == i) {
                    continue;
                }
                for (j, v) in row.iter().enumerate() {
                    if v.abs() > best.2 {
                        best = (i, j, v.abs());
                    }
                }
            }
            let (p, q, size) = best;
            if size <= RANK_TOLERANCE * largest {
                break;
            }
            let d = a[p][q];
            a[p].iter_mut().for_each(|v| *v /= d);
            b[p] /= d;
            let pivot = a[p].clone();
            for i in (0..6).filter(|&i| i != p) {
                let f = a[i][q];
                if f != 0.0 {
                    for (x, p) in a[i].iter_mut().zip(&pivot) {
                        *x -= f * p;
                    }
                    a[i][q] = 0.0;
                    b[i] -= f * b[p];
                }
            }
            pivots.push((p, q));
        }
        Balance { a, b, pivots }
    }

    /// The largest value left in the rows without a pivot.
    fn residual(&self) -> f64 {
        (0..6)
            .filter(|i| self.pivots.iter().all(|p| p.0 != *i))
            .fold(0.0, |m, i| m.max(self.b[i].abs()))
    }

    /// The combination of reactions in balance by itself that has the free column `j` at 1.
    fn open(&self, j: usize) -> Vec<(usize, f64)> {
        let mut n = vec![(j, 1.0)];
        n.extend(self.pivots.iter().map(|&(p, q)| (q, -self.a[p][j])));
        n
    }
}

/// `H` of the rigid set `constraint` at the static result with the constraint forces `rho = K u - f`; `None` when the
/// constraints admit no rotation of the set.
fn rotation_stiffness(
    model: &SolidModel,
    constraint: usize,
    nodes: &[usize],
    reference: Vec3,
    rho: &[f64],
    prescribed: &BTreeSet<usize>,
    tr: &Transformation,
) -> Result<Option<Mat3>> {
    let w0 = tr.reference_offset(constraint).expect("a rigid set has its reference") + 3;
    let rotations = admitted_rotations(tr, w0)?;
    if rotations.is_empty() {
        return Ok(None);
    }
    let dofs = model.dof_map();
    let arm = |node: usize| {
        let x = model.mesh().nodes()[node];
        [x[0] - reference[0], x[1] - reference[1], x[2] - reference[2]]
    };
    let far = nodes.iter().fold(0.0f64, |m, &n| m.max(norm(arm(n))));
    let length = if far > 0.0 { far } else { 1.0 };
    let mut h: Mat3 = [[0.0; 3]; 3];
    // The resultant of the known forces, the moments over `length`, and the reactions: (node arm, component).
    let mut b = [0.0; 6];
    let mut size = 0.0;
    let mut reactions: Vec<(Vec3, usize)> = Vec::new();
    for &node in nodes {
        let r = arm(node);
        let mut f = [0.0; 6];
        for (c, value) in f.iter_mut().enumerate().take(dofs.components(node)) {
            let eq = dofs.equation(node, c).expect("an unknown of the node");
            *value = -rho[eq];
            if prescribed.contains(&eq) {
                reactions.push((r, c));
            }
        }
        let force = [f[0], f[1], f[2]];
        add_force(&mut h, force, r);
        let m = cross(r, force);
        for i in 0..3 {
            b[i] -= force[i];
            b[3 + i] -= (m[i] + f[3 + i]) / length;
        }
        size += norm(force) + norm([f[3], f[4], f[5]]) / length;
    }
    let mut a = vec![vec![0.0; reactions.len()]; 6];
    for (j, &(r, c)) in reactions.iter().enumerate() {
        if c < 3 {
            let mut e = [0.0; 3];
            e[c] = 1.0;
            let m = cross(r, e);
            a[c][j] = 1.0;
            for i in 0..3 {
                a[3 + i][j] = m[i] / length;
            }
        } else {
            a[c][j] = 1.0 / length;
        }
    }
    let balance = Balance::solve(a, b);
    let add = |h: &mut Mat3, j: usize, value: f64| {
        let (r, c) = reactions[j];
        // A moment adds nothing: the rotation unknown of the node is w itself.
        if c < 3 {
            let mut f = [0.0; 3];
            f[c] = value;
            add_force(h, f, r);
        }
    };
    for j in (0..reactions.len()).filter(|j| balance.pivots.iter().all(|p| p.1 != *j)) {
        let mut open: Mat3 = [[0.0; 3]; 3];
        let n = balance.open(j);
        for &(q, value) in &n {
            add(&mut open, q, value);
        }
        let limit = BALANCE_TOLERANCE * length * n.iter().map(|v| v.1.abs()).sum::<f64>();
        if rotations
            .iter()
            .any(|&x| rotations.iter().any(|&y| quadratic(&open, x, y).abs() > limit))
        {
            return Err(invalid(
                "rigid set",
                format!(
                    "constraint {constraint} (RigidSet): the prescribed displacements of its nodes leave their reactions \
                     undetermined, and its stress stiffening depends on them: hold fewer unknowns of the set, or its \
                     rotation (ADR 1352)"
                ),
            ));
        }
    }
    if balance.residual() > BALANCE_TOLERANCE * size {
        return Err(invalid(
            "rigid set",
            format!(
                "constraint {constraint} (RigidSet): the forces on its nodes are not in balance (resultant {:e}, sum of \
                 magnitudes {size:e}): the result is not a static result of this model without loads at a reference point \
                 (ADR 1352)",
                balance.residual()
            ),
        ));
    }
    for &(p, q) in &balance.pivots {
        add(&mut h, q, balance.b[p]);
    }
    Ok(Some(h))
}

/// The rotation of a rigid set from the unknowns of a few of its nodes, `w = sum_k b_k u_k`, exact for a rigid motion: the
/// rotation unknowns of a node that has them, else the displacements of three nodes (two when all lie on one line: the
/// rotation about the line is left out). `None` when all nodes are at one point.
fn rotation_map(model: &SolidModel, nodes: &[usize]) -> Option<Vec<(usize, Vec3)>> {
    let dofs = model.dof_map();
    let eq = |node: usize, c: usize| dofs.equation(node, c).expect("an unknown of the node");
    let unit = |c: usize| {
        let mut e = [0.0; 3];
        e[c] = 1.0;
        e
    };
    if let Some(&node) = nodes.iter().find(|&&n| dofs.components(n) == 6) {
        return Some((0..3).map(|c| (eq(node, 3 + c), unit(c))).collect());
    }
    let x = model.mesh().nodes();
    let from = |p: usize, q: usize| [x[q][0] - x[p][0], x[q][1] - x[p][1], x[q][2] - x[p][2]];
    let farthest = |distance: &dyn Fn(usize) -> f64| {
        nodes.iter().fold((0usize, 0.0f64), |best, &n| {
            let d = distance(n);
            if d > best.1 {
                (n, d)
            } else {
                best
            }
        })
    };
    let a = *nodes.first()?;
    let (b, length) = farthest(&|n| norm(from(a, n)));
    if length == 0.0 {
        return None;
    }
    let along = from(a, b);
    let (c, aside) = farthest(&|n| norm(cross(along, from(a, n))) / length);
    let mut out = Vec::new();
    if aside <= LINE_TOLERANCE * length {
        for k in 0..3 {
            let col = cross(along, unit(k)).map(|v| v / (length * length));
            out.push((eq(b, k), col));
            out.push((eq(a, k), col.map(|v| -v)));
        }
        return Some(out);
    }
    let others = [(b, along), (c, from(a, c))];
    let mut j: Mat3 = [[0.0; 3]; 3];
    for (_, v) in others {
        for p in 0..3 {
            for q in 0..3 {
                j[p][q] += if p == q { dot(v, v) } else { 0.0 } - v[p] * v[q];
            }
        }
    }
    // J is symmetric and positive definite: its inverse from the cofactors.
    let rows = [cross(j[1], j[2]), cross(j[2], j[0]), cross(j[0], j[1])];
    let det = dot(j[0], rows[0]);
    let solve = |v: Vec3| [dot(rows[0], v) / det, dot(rows[1], v) / det, dot(rows[2], v) / det];
    for k in 0..3 {
        let mut at_a = [0.0; 3];
        for (node, v) in others {
            let col = solve(cross(v, unit(k)));
            for i in 0..3 {
                at_a[i] -= col[i];
            }
            out.push((eq(node, k), col));
        }
        out.push((eq(a, k), at_a));
    }
    Some(out)
}

/// The nodes of a node set.
fn nodes_of<'a>(model: &'a SolidModel, set: &str) -> Result<&'a [usize]> {
    model.mesh().node_set(set).ok_or_else(|| FemError::UnknownSet {
        kind: SetKind::Node,
        name: set.to_string(),
    })
}

/// Refuses a rigid set whose nodes another constraint than a prescribed displacement takes, and a cyclic constraint.
fn check_constraints(model: &SolidModel) -> Result<()> {
    let constraints = model.constraints();
    for (i, c) in constraints.iter().enumerate() {
        let Constraint::RigidSet { set, .. } = c else {
            continue;
        };
        let nodes: BTreeSet<usize> = nodes_of(model, set)?.iter().copied().collect();
        for (j, other) in constraints.iter().enumerate() {
            let shared = match other {
                Constraint::Linear { terms, .. } => terms.iter().map(|t| t.node).find(|n| nodes.contains(n)),
                Constraint::RigidSet { set, .. } if i != j => {
                    nodes_of(model, set)?.iter().copied().find(|n| nodes.contains(n))
                }
                Constraint::Cyclic { .. } => {
                    return Err(invalid(
                        "rigid set",
                        format!(
                            "constraint {i} (RigidSet '{set}'): its stress stiffening is not offered with a cyclic \
                             constraint (constraint {j}; ADR 1352)"
                        ),
                    ))
                }
                _ => None,
            };
            if let Some(node) = shared {
                return Err(invalid(
                    "rigid set",
                    format!(
                        "constraint {i} (RigidSet '{set}'): its stress stiffening is not offered where another constraint \
                         takes a node of the set: constraint {j} ({}) takes node {node} (ADR 1352)",
                        other.name()
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// The second-order term of every rigid set of `model` at its static `result` (ADR 1352), as `(row, column, value)` on the
/// mesh unknowns, both triangles, symmetric bit for bit. A model without a rigid set gives none.
pub(crate) fn triplets(model: &SolidModel, result: &SolidResult) -> Result<Vec<(usize, usize, f64)>> {
    let mut out = Vec::new();
    if !model
        .constraints()
        .iter()
        .any(|c| matches!(c, Constraint::RigidSet { .. }))
    {
        return Ok(out);
    }
    check_constraints(model)?;
    let rho = result.reactions().ok_or_else(|| {
        invalid(
            "reactions",
            "the stress stiffening of a rigid set is computed from the reactions of the static result, which has none \
             (ADR 1352)"
                .to_string(),
        )
    })?;
    let n = model.dof_map().n_equations();
    if rho.len() != n {
        return Err(FemError::FieldLength {
            key: "reactions",
            expected: n,
            found: rho.len(),
        });
    }
    let prescribed: BTreeSet<usize> = prescribed_equations(model, &[])?.iter().map(|p| p.0).collect();
    let tr = crate::mpc::transformation(model, &[])?;
    for (i, c) in model.constraints().iter().enumerate() {
        let Constraint::RigidSet { set, reference } = c else {
            continue;
        };
        let nodes = nodes_of(model, set)?;
        let Some(h) = rotation_stiffness(model, i, nodes, *reference, rho, &prescribed, &tr)? else {
            continue;
        };
        let Some(map) = rotation_map(model, nodes) else {
            continue;
        };
        for (k, &(row, x)) in map.iter().enumerate() {
            for &(col, y) in &map[k..] {
                let v = quadratic(&h, x, y);
                if v == 0.0 {
                    continue;
                }
                out.push((row, col, v));
                if row != col {
                    out.push((col, row, v));
                }
            }
        }
    }
    Ok(out)
}
