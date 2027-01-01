//! What a contact solve says of its surfaces and bodies (F-1576, ADR 1677): the pressure at the nodes of the contactor
//! surfaces, the force of each pair, and the bodies that neither a constraint, a tie nor a closed contact holds.

use super::*;
use crate::constraint::{parts, rigid_row, RIGID_TOLERANCE};
use rcfd_linalg::eigen::symmetric_eigen;

impl ContactSet {
    /// The pressure at each of `nodes` ([`ContactResult::nodes`]). A node contactor, and a Gauss point: its force over its
    /// area. A mortar pair, whose multipliers are not nodal pressures (ADR 0551): `int Phi_a t dA / int Phi_a dA` of the
    /// recovered traction `t` ([`ContactSet::recovered_tractions`]), an average over the faces of the node, exact for a
    /// uniform pressure. A pair that cuts its faces (F-1699, ADR 1784) likewise, by its shape functions; there a node inside
    /// takes nothing from the nodes at the edge of the contact.
    pub fn nodal_pressures(&self, nodes: &[ContactNode]) -> Result<Vec<f64>> {
        self.check_nodes(nodes)?;
        let recovered = self.recovered_tractions(nodes)?;
        let mut out: Vec<f64> = nodes.iter().map(|n| n.pressure).collect();
        let (mut entry, mut point) = (0, 0);
        for p in &self.pairs {
            if let (Some(coefficients), Some(points)) = (&p.mortar, &p.points) {
                for (value, list) in out[entry..].iter_mut().zip(coefficients) {
                    *value = list.iter().map(|&(g, c)| c * recovered[point + g].pressure).sum();
                }
                if let Some(c) = &p.cover {
                    let own = entry..entry + p.nodes.len();
                    let bearing: Vec<f64> = nodes[own.clone()].iter().map(|n| n.pressure).collect();
                    out[own].copy_from_slice(&c.told(&bearing));
                }
                point += points.len();
            }
            entry += p.nodes.len();
        }
        Ok(out)
    }

    /// The force of each pair on its contactor surface at the displacement `u`, N, with the forces of `nodes`
    /// ([`ContactResult::nodes`]); the target bears the opposite one.
    pub fn resultants(&self, u: &[f64], nodes: &[ContactNode]) -> Result<Vec<Vec3>> {
        self.check_nodes(nodes)?;
        let mut out = Vec::with_capacity(self.pairs.len());
        let mut entries = nodes.iter();
        for (p, states) in self.pairs.iter().zip(self.evaluate_all(u)?) {
            let mut own: Vec<usize> = match &p.points {
                Some(points) => points.iter().flat_map(|g| g.nodes.iter().copied()).collect(),
                None => p.nodes.clone(),
            };
            own.sort_unstable();
            own.dedup();
            let mut sum = [0.0; 3];
            // the states first: `zip` takes one more from the first when the second has ended
            for (state, node) in states.into_iter().zip(entries.by_ref()) {
                let Some(kin) = state.kin.filter(|_| node.force > 0.0) else {
                    continue;
                };
                for (a, v) in kin.nodes.iter().enumerate() {
                    if own.binary_search(v).is_ok() {
                        for (k, s) in sum.iter_mut().enumerate() {
                            *s += node.force * kin.grad[3 * a + k];
                        }
                    }
                }
            }
            out.push(sum);
        }
        Ok(out)
    }

    fn check_nodes(&self, nodes: &[ContactNode]) -> Result<()> {
        let own = self.pairs.iter().flat_map(|p| &p.nodes);
        if nodes.iter().map(|n| &n.node).eq(own) {
            return Ok(());
        }
        Err(FemError::InvalidValue {
            key: "contact nodes",
            reason: "the node states are not those of this contact set".to_string(),
        })
    }
}

/// The places in the stiffness that the contacts of `pairs` have when every point with a target face within the search
/// distance is closed: the most that a solve from the undeformed mesh meets (ADR 1713, amendment 5). Each place comes once,
/// by rows, with the value 1 (ADR 1788).
pub fn closed_entries(
    model: &SolidModel,
    pairs: &[ContactPair],
    options: &ContactOptions,
) -> Result<Vec<(usize, usize, f64)>> {
    let nodes = model.mesh().nodes();
    let size = |c: usize| {
        let of = nodes.iter().map(|x| x[c]);
        of.clone().fold(f64::MIN, f64::max) - of.fold(f64::MAX, f64::min)
    };
    // more overlap than any gap between two points of the mesh
    let overlap = 2.0 * (0..3).map(size).sum::<f64>();
    let closed: Vec<ContactPair> = pairs.iter().map(|p| p.clone().offset(-overlap)).collect();
    let set = ContactSet::new(model, &closed, options)?;
    let n = model.dof_map().n_equations();
    let mut rows = Rows::new(n);
    // the places of each point go into the rows at once: all points together have each place many times
    let (all, _) = set.evaluate_each(&vec![0.0; n], true, |eps, e| {
        let Some(kin) = e.kin.as_mut() else { return };
        let hess = kin.hess.take();
        if !e.active {
            return;
        }
        let first = |v: usize| set.dofs.equation(v, 0).expect("checked node");
        let eqs: Vec<usize> = kin
            .nodes
            .iter()
            .flat_map(|&v| [0, 1, 2].map(|j| first(v) + j))
            .collect();
        let m = eqs.len();
        for (r, &row) in eqs.iter().enumerate() {
            for (s, &column) in eqs.iter().enumerate() {
                // where the matrix of `force_and_tangent` has an entry
                let v = eps * kin.grad[r] * kin.grad[s];
                if v != 0.0 || hess.as_ref().is_some_and(|h| v - e.force * h[m * r + s] != 0.0) {
                    rows.add(row, column);
                }
            }
        }
    })?;
    let mut of_friction = Vec::new();
    set.friction_force(&all, &mut vec![0.0; n], Some(&mut of_friction));
    for (row, column, _) in of_friction {
        rows.add(row, column);
    }
    Ok(rows.entries())
}

/// The columns of the entries of each row, each kept once.
struct Rows {
    columns: Vec<Vec<u32>>,
    /// So many are sorted in each row, without a second one.
    sorted: Vec<u32>,
}

impl Rows {
    fn new(n: usize) -> Rows {
        assert!(u32::try_from(n).is_ok(), "fewer unknowns than 2^32");
        Rows {
            columns: vec![Vec::new(); n],
            sorted: vec![0; n],
        }
    }

    fn add(&mut self, row: usize, column: usize) {
        let list = &mut self.columns[row];
        list.push(column as u32);
        // sorted again only when twice as long, so that a row costs little more than its places
        if list.len() >= 64 + 2 * self.sorted[row] as usize {
            list.sort_unstable();
            list.dedup();
            self.sorted[row] = list.len() as u32;
        }
    }

    fn entries(self) -> Vec<(usize, usize, f64)> {
        let mut out = Vec::new();
        for (row, mut list) in self.columns.into_iter().enumerate() {
            list.sort_unstable();
            list.dedup();
            out.extend(list.into_iter().map(|c| (row, c as usize, 1.0)));
        }
        out
    }
}

/// The bodies (the parts of the mesh that elements join, each by its smallest node) that keep a rigid motion under the
/// prescribed displacements, the linear constraints (ties) and the contacts closed at the start (ADR 1677), which with
/// friction hold along the surface too (ADR 1698). A model with a
/// rigid set, a cyclic constraint, an elastic support or nodes that turn gives none: the solve judges it.
pub fn loose_bodies(model: &SolidModel, pairs: &[ContactPair], options: &ContactOptions) -> Result<Vec<usize>> {
    loose_at(model, pairs, options, None)
}

/// [`loose_bodies`] with the contacts that are closed in `state` in the place of those closed at the start.
pub(super) fn loose_at(
    model: &SolidModel,
    pairs: &[ContactPair],
    options: &ContactOptions,
    state: Option<&friction::ContactState>,
) -> Result<Vec<usize>> {
    let nodes = model.mesh().nodes();
    let dofs = model.dof_map();
    let judged = |c: &Constraint| matches!(c, Constraint::Displacement { .. } | Constraint::Linear { .. });
    if !model.supports().is_empty()
        || !model.constraints().iter().all(judged)
        || (0..nodes.len()).any(|n| dofs.components(n) != 3)
    {
        return Ok(Vec::new());
    }
    let part_of = parts(model);
    let mut roots: Vec<usize> = part_of.iter().flatten().copied().collect();
    roots.sort_unstable();
    roots.dedup();
    let n = 6 * roots.len();
    let index = |node: usize| part_of[node].and_then(|r| roots.binary_search(&r).ok());
    let mut frames = vec![([0.0; 3], 0.0f64, 0usize); roots.len()];
    for (node, x) in nodes.iter().enumerate() {
        if let Some(b) = index(node) {
            frames[b].0 = add(frames[b].0, *x);
            frames[b].2 += 1;
        }
    }
    for f in &mut frames {
        f.0 = f.0.map(|c| c / f.2 as f64);
    }
    for (node, x) in nodes.iter().enumerate() {
        if let Some(b) = index(node) {
            frames[b].1 = frames[b].1.max(norm(sub(*x, frames[b].0)));
        }
    }

    let mut g = vec![0.0; n * n];
    // The row `sum c_k u_k` in the rigid motions of the bodies, of unit length in the unknowns.
    let mut hold = |row: &[(usize, f64)]| {
        let length = row.iter().map(|(_, c)| c * c).sum::<f64>().sqrt();
        let mut r: BTreeMap<usize, f64> = BTreeMap::new();
        for &(equation, c) in row {
            let Some((node, component)) = dofs.node_component(equation) else {
                continue;
            };
            let Some(b) = index(node) else { continue };
            let (centre, radius, _) = frames[b];
            let y = sub(nodes[node], centre).map(|d| d / radius);
            for (k, v) in rigid_row(component, y).into_iter().enumerate() {
                *r.entry(6 * b + k).or_insert(0.0) += c / length * v;
            }
        }
        for (&i, a) in &r {
            for (&j, b) in &r {
                g[i * n + j] += a * b;
            }
        }
    };
    for (equation, _) in prescribed_equations(model, &[])? {
        hold(&[(equation, 1.0)]);
    }
    for c in model.constraints() {
        if let Constraint::Linear { terms, .. } = c {
            let row: Vec<(usize, f64)> = terms
                .iter()
                .filter_map(|t| Some((dofs.equation(t.node, t.component)?, t.coefficient)))
                .collect();
            hold(&row);
        }
    }
    if !pairs.is_empty() {
        let set = ContactSet::new(model, pairs, options)?;
        let states = match state {
            None => set.evaluate_all(&vec![0.0; dofs.n_equations()])?,
            Some(s) => {
                set.resume(s)?;
                set.evaluate_all(&s.displacement)?
            }
        };
        let of_pairs = states
            .iter()
            .zip(pairs)
            .flat_map(|(s, p)| s.iter().map(|s| (s, p.friction > 0.0)));
        for (state, rough) in of_pairs {
            let Some(kin) = state.kin.as_ref().filter(|_| state.active) else {
                continue;
            };
            let equations = kin.nodes.iter().flat_map(|&v| (0..3).map(move |k| (v, k)));
            let row: Vec<(usize, f64)> = equations
                .zip(&kin.grad)
                .filter_map(|((v, k), c)| Some((dofs.equation(v, k)?, *c)))
                .collect();
            hold(&row);
            if !rough {
                continue;
            }
            // F-1615: friction holds along the surface too; whether it suffices is for the solve to find
            let n = kin.normal;
            let axis = (1..3).fold(0, |a, c| if n[c].abs() < n[a].abs() { c } else { a });
            let mut e = [0.0; 3];
            e[axis] = 1.0;
            let first = cross(n, e);
            for t in [first, cross(n, first)] {
                let row: Vec<(usize, f64)> = friction::weights(kin)
                    .flat_map(|(v, w)| (0..3).map(move |k| (v, k, w * t[k])))
                    .filter_map(|(v, k, c)| Some((dofs.equation(v, k)?, c)))
                    .collect();
                hold(&row);
            }
        }
    }

    let scale: Vec<f64> = (0..n)
        .map(|i| {
            let first = i / 6 * 6;
            let trace: f64 = (first..first + 6).map(|k| g[k * n + k]).sum();
            if trace > 0.0 {
                1.0 / trace.sqrt()
            } else {
                1.0
            }
        })
        .collect();
    for i in 0..n {
        for j in 0..n {
            g[i * n + j] *= scale[i] * scale[j];
        }
    }
    let eigen = symmetric_eigen(&g, n).map_err(|e| FemError::Solver {
        solver: "symmetric_eigen",
        reason: e.to_string(),
    })?;
    let largest = eigen.values.last().copied().unwrap_or(0.0);
    let free: Vec<&Vec<f64>> = eigen
        .values
        .iter()
        .zip(&eigen.vectors)
        .filter(|(v, _)| largest <= 0.0 || **v <= RIGID_TOLERANCE * largest)
        .map(|(_, vector)| vector)
        .collect();
    let moves = |b: usize| {
        let share = |v: &[f64]| v[6 * b..6 * b + 6].iter().map(|x| x * x).sum::<f64>();
        free.iter().any(|v| share(v) > 1e-6)
    };
    Ok((0..roots.len()).filter(|&b| moves(b)).map(|b| roots[b]).collect())
}
