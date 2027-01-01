//! A tie that takes an interference (F-1737, ADR 1793): the normals its two surfaces are pushed apart along, and the pressure
//! it then carries.

use super::{faces_of, tie_error, unit, Face};
use crate::error::{FemError, Result};
use crate::mesh::SolidMesh;
use crate::model::{Constraint, LinearTerm, SolidModel, SolidResult};
use rcfd_core::vec3::{cross, dot, norm, Vec3};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

/// The largest angle between the normal of a face and the direction of the interference at its node, degrees (ADR 1793 D2).
pub const NORMAL_ANGLE: f64 = 30.0;

/// The share of the largest magnitude of the pressure below which a pull counts as none (ADR 1793 D6).
pub const TENSION_NOISE: f64 = 0.01;

impl Face {
    /// The face coordinates of the node `a`.
    fn node_uv(&self, a: usize) -> [f64; 2] {
        let corners: &[[f64; 2]] = if self.is_triangle() {
            &[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]
        } else {
            &[[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
        };
        let nc = corners.len();
        if a < nc {
            return corners[a];
        }
        let (p, q) = (corners[a - nc], corners[(a + 1 - nc) % nc]);
        [0.5 * (p[0] + q[0]), 0.5 * (p[1] + q[1])]
    }

    /// The angle of the face at its node `a`; half a turn at a mid-edge node.
    fn angle(&self, a: usize) -> f64 {
        let nc = self.corners();
        if a >= nc {
            return PI;
        }
        let to = |b: usize| unit(super::sub(self.x[b % nc], self.x[a]));
        dot(to(a + 1), to(a + nc - 1)).clamp(-1.0, 1.0).acos()
    }
}

/// The outward direction of the surface set `slave` at each of its nodes (ADR 1793 D2): the mean of the normals of the faces,
/// weighted by their angle at the node, without the components of `prescribed`, of length 1.
pub(super) fn normals(
    mesh: &SolidMesh,
    slave: &str,
    prescribed: &BTreeSet<(usize, usize)>,
) -> Result<BTreeMap<usize, Vec3>> {
    let faces = faces_of(mesh, slave, &|x| x)?;
    let mut at_node: BTreeMap<usize, Vec<(Vec3, f64)>> = BTreeMap::new();
    for f in &faces {
        for (a, &node) in f.nodes.iter().enumerate() {
            let (_, xu, xv, _) = f.eval(f.node_uv(a))?;
            at_node.entry(node).or_default().push((unit(cross(xu, xv)), f.angle(a)));
        }
    }
    let least = NORMAL_ANGLE.to_radians().cos();
    let mut out = BTreeMap::new();
    for (node, list) in at_node {
        let mut sum = [0.0; 3];
        for (n, w) in &list {
            for c in 0..3 {
                if !prescribed.contains(&(node, c)) {
                    sum[c] += w * n[c];
                }
            }
        }
        let n = unit(sum);
        // also refuses a sum of length 0, whose direction is not a number
        if !list.iter().all(|(of_face, _)| dot(*of_face, n) >= least) {
            let x = mesh.nodes()[node];
            return Err(tie_error(format!(
                "an interference needs one direction at each node of '{slave}'; at node {node} ({:.6e}, {:.6e}, {:.6e}) the \
                 surface goes round an edge, or a constraint holds the node along the normal",
                x[0], x[1], x[2]
            )));
        }
        out.insert(node, n);
    }
    Ok(out)
}

/// What a tie with an interference carries (ADR 1793 D5, D6). A pressure is positive where the surfaces are pressed together.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TiePressure {
    /// The pressure at each node of the first surface, Pa, ascending in the node.
    pub nodes: Vec<(usize, f64)>,
    /// The integral of the pressure over the first surface, N.
    pub force: f64,
    /// The area of the first surface, m^2.
    pub area: f64,
    /// The share of that area where the pressure is below `-TENSION_NOISE` times its largest magnitude.
    pub tension_share: f64,
    /// The force that presses the surfaces together at each of `nodes`, N.
    pub forces: Vec<f64>,
    /// The area of each of `nodes`, an equal share of each of its faces, over the mean of that of the nodes it shares a face
    /// with. Where it is small the force of the node over almost no area is no pressure to go by (F-1759, ADR 1815).
    pub area_shares: Vec<f64>,
}

/// The pressure in the tie of the surface set `slave` with the [`normals`](super::TieReport::normals) of its report, from the
/// `reactions` of a static result of `model`, which holds the rows of the tie.
pub fn tie_pressure(
    model: &SolidModel,
    result: &SolidResult,
    slave: &str,
    normals: &BTreeMap<usize, Vec3>,
) -> Result<TiePressure> {
    let forces = row_forces(model, result)?;
    let faces = faces_of(model.mesh(), slave, &|x| x)?;
    let nodes: Vec<usize> = normals.keys().copied().collect();
    let index: BTreeMap<usize, usize> = nodes.iter().enumerate().map(|(i, &p)| (p, i)).collect();
    let (mut pressure, mut own_force) = (vec![0.0; nodes.len()], vec![0.0; nodes.len()]);
    let mut mass = Vec::with_capacity(faces.len());
    for f in &faces {
        let ids: Option<Vec<usize>> = f.nodes.iter().map(|p| index.get(p).copied()).collect();
        let ids = ids.ok_or_else(|| tie_error(format!("the normals given are not those of '{slave}'")))?;
        let nf = f.n();
        let mut m = vec![0.0; nf * nf];
        for (uv, w) in crate::loads::face_rule(nf)? {
            let (_, xu, xv, n) = f.eval(uv)?;
            let w = w * norm(cross(xu, xv));
            for a in 0..nf {
                for b in 0..nf {
                    m[a * nf + b] += w * n[a] * n[b];
                }
            }
        }
        mass.push((ids, m));
    }
    for c in 0..3 {
        let load: Vec<Option<f64>> = nodes.iter().map(|&p| forces.get(&(p, c)).copied()).collect();
        for (p, (t, node)) in pressure.iter_mut().zip(traction(&mass, &load)?.iter().zip(&nodes)) {
            *p -= t * normals[node][c];
        }
        for (own, (f, node)) in own_force.iter_mut().zip(load.iter().zip(&nodes)) {
            *own -= f.unwrap_or(0.0) * normals[node][c];
        }
    }
    let largest = pressure.iter().fold(0.0f64, |m, p| m.max(p.abs()));
    let (mut force, mut area, mut pulled) = (0.0, 0.0, 0.0);
    for (f, (ids, _)) in faces.iter().zip(&mass) {
        for (uv, w) in crate::loads::face_rule(f.n())? {
            let (_, xu, xv, n) = f.eval(uv)?;
            let w = w * norm(cross(xu, xv));
            let p: f64 = ids.iter().zip(&n).map(|(&i, n)| pressure[i] * n).sum();
            force += w * p;
            area += w;
            if p < -TENSION_NOISE * largest {
                pulled += w;
            }
        }
    }
    let area_shares = area_shares(&mass, nodes.len());
    Ok(TiePressure {
        forces: own_force,
        area_shares,
        nodes: nodes.into_iter().zip(pressure).collect(),
        force,
        area,
        tension_share: pulled / area,
    })
}

/// The area of each of `n` nodes over the mean of that of its neighbours, from the face matrices `mass`.
fn area_shares(mass: &[(Vec<usize>, Vec<f64>)], n: usize) -> Vec<f64> {
    let mut area = vec![0.0; n];
    let mut near = vec![BTreeSet::new(); n];
    for (ids, m) in mass {
        // the entries of a face matrix add up to its area
        let share = m.iter().sum::<f64>() / ids.len() as f64;
        for &i in ids {
            area[i] += share;
            near[i].extend(ids.iter().copied().filter(|&j| j != i));
        }
    }
    let over = |i: usize| area[i] * near[i].len() as f64 / near[i].iter().map(|&j| area[j]).sum::<f64>();
    (0..n).map(over).collect()
}

/// The force of each linear constraint of `model` on the unknown of its first term, whose coefficient is 1 in the rows of a
/// tie. The reactions are the sum over all rows, so a row whose first unknown is also in another row gives that share back.
fn row_forces(model: &SolidModel, result: &SolidResult) -> Result<BTreeMap<(usize, usize), f64>> {
    let reactions = result
        .reactions()
        .ok_or_else(|| tie_error("the result has no reactions".into()))?;
    let rows: Vec<&[LinearTerm]> = model
        .constraints()
        .iter()
        .filter_map(|c| match c {
            Constraint::Linear { terms, .. } => Some(terms.as_slice()),
            _ => None,
        })
        .filter(|t| !t.is_empty())
        .collect();
    let key = |t: &LinearTerm| (t.node, t.component);
    let mut own = BTreeMap::new();
    for t in &rows {
        let eq = result.dofs().equation(t[0].node, t[0].component);
        own.insert(key(&t[0]), eq.map_or(0.0, |eq| reactions[eq]));
    }
    let shared: Vec<(&LinearTerm, &LinearTerm)> = rows
        .iter()
        .flat_map(|t| t[1..].iter().map(move |other| (&t[0], other)))
        .filter(|(_, other)| own.contains_key(&key(other)))
        .collect();
    let mut forces = own.clone();
    for _ in 0..=rows.len() {
        let mut next = own.clone();
        for (first, other) in &shared {
            if let Some(x) = next.get_mut(&key(other)) {
                *x -= other.coefficient * forces[&key(first)];
            }
        }
        if next == forces {
            return Ok(forces);
        }
        forces = next;
    }
    Err(tie_error("the ties of the model form a ring".into()))
}

/// Solves `M t = load` over the nodes with a load by conjugate gradients with the diagonal; 0 at the others. `M` is the sum of
/// the face matrices `mass`.
fn traction(mass: &[(Vec<usize>, Vec<f64>)], load: &[Option<f64>]) -> Result<Vec<f64>> {
    let times = |x: &[f64]| {
        let mut y = vec![0.0; x.len()];
        for (ids, m) in mass {
            for (a, &i) in ids.iter().enumerate() {
                y[i] += ids.iter().zip(&m[a * ids.len()..]).map(|(&j, m)| m * x[j]).sum::<f64>();
            }
        }
        for (y, l) in y.iter_mut().zip(load) {
            if l.is_none() {
                *y = 0.0;
            }
        }
        y
    };
    let mut diagonal = vec![0.0; load.len()];
    for (ids, m) in mass {
        for (a, &i) in ids.iter().enumerate() {
            diagonal[i] += m[a * ids.len() + a];
        }
    }
    let over = |r: &[f64]| -> Vec<f64> { r.iter().zip(&diagonal).map(|(r, d)| r / d).collect() };
    let inner = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
    let mut r: Vec<f64> = load.iter().map(|l| l.unwrap_or(0.0)).collect();
    let mut t = vec![0.0; r.len()];
    let mut z = over(&r);
    let mut p = z.clone();
    let mut rz = inner(&r, &z);
    let end = 1e-28 * rz;
    for _ in 0..1000 {
        if rz <= end {
            return Ok(t);
        }
        let q = times(&p);
        let alpha = rz / inner(&p, &q);
        for i in 0..t.len() {
            t[i] += alpha * p[i];
            r[i] -= alpha * q[i];
        }
        z = over(&r);
        let next = inner(&r, &z);
        let beta = next / rz;
        rz = next;
        for (p, z) in p.iter_mut().zip(&z) {
            *p = z + beta * *p;
        }
    }
    Err(FemError::Solver {
        solver: "tie pressure",
        reason: "the traction of the surface did not converge in 1000 iterations".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builders::hex_box;
    use crate::model::DofMap;

    /// C2 of ADR 1793: a pull on 3 of 8 cells of a strip, pressed on the others, with 0 on the line between them.
    #[test]
    fn c2_the_share_of_the_area_under_tension() {
        let mesh = hex_box([0.0; 3], [8.0, 1.0, 1.0], [8, 1, 1]).unwrap();
        let faces = faces_of(&mesh, "zmax", &|x| x).unwrap();
        let normals: BTreeMap<usize, Vec3> = normals(&mesh, "zmax", &BTreeSet::new()).unwrap();
        assert!(normals.values().all(|n| *n == [0.0, 0.0, 1.0]));
        let pressure = |x: Vec3| x[0] - 3.0;
        let mut model = SolidModel::new(mesh.clone());
        let dofs: DofMap = model.dof_map().clone();
        let mut force = vec![0.0; dofs.n_equations()];
        for f in &faces {
            for (uv, w) in crate::loads::face_rule(f.n()).unwrap() {
                let (x, xu, xv, n) = f.eval(uv).unwrap();
                for (a, &p) in f.nodes.iter().enumerate() {
                    force[dofs.equation(p, 2).unwrap()] -= w * norm(cross(xu, xv)) * n[a] * pressure(x);
                }
            }
        }
        for &node in normals.keys() {
            let row = vec![LinearTerm::new(node, 2, 1.0)];
            model.add_constraint(Constraint::linear(row, 0.0)).unwrap();
        }
        let zero = vec![0.0; force.len()];
        let result = SolidResult::new(dofs, zero).unwrap().with_reactions(force).unwrap();
        let got = tie_pressure(&model, &result, "zmax", &normals).unwrap();
        println!(
            "share {:e}, force {:e}, area {:e}",
            got.tension_share, got.force, got.area
        );
        for (node, p) in &got.nodes {
            assert!((p - pressure(mesh.nodes()[*node])).abs() < 1e-12);
        }
        assert!((got.tension_share - 3.0 / 8.0).abs() < 1e-12);
        assert!((got.force - 8.0).abs() < 1e-11 && (got.area - 8.0).abs() < 1e-12);
    }
}
