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
    closed_entries_and_parts(model, pairs, options).map(|(all, _)| all)
}

/// Entries of a matrix by row and column, and the number of parts that they are added up from.
pub type EntriesAndParts = (Vec<(usize, usize, f64)>, usize);

/// [`closed_entries`], and of how many parts an iteration adds them up: those of every contactor point for itself.
pub fn closed_entries_and_parts(
    model: &SolidModel,
    pairs: &[ContactPair],
    options: &ContactOptions,
) -> Result<EntriesAndParts> {
    let mut parts = 0;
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
        parts += m * m;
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
    Ok((rows.entries(), parts))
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

/// The part of the stiffest hold of the bodies below which a rigid motion is held by nothing but normals that lean by chance
/// (F-1763, ADR 1819): that of one point among 1e5, or of a surface whose normals lean by 0.3 %.
const BY_CHANCE: f64 = 1e-5;

/// The body that went the farthest in `state` by rigid motions that nothing holds, and that way, m; a motion that only
/// normals which lean by chance resist counts as free, one that a constraint, a tie or friction resists does not.
pub(super) fn drifted(
    model: &SolidModel,
    pairs: &[ContactPair],
    options: &ContactOptions,
    state: &friction::ContactState,
) -> Result<Option<(usize, f64)>> {
    let Some(free) = free_motions(model, pairs, options, Some(state), BY_CHANCE)? else {
        return Ok(None);
    };
    let (u, dofs, nodes) = (&state.displacement, model.dof_map(), model.mesh().nodes());
    // the rigid motion of each body nearest to its displacements, in the unknowns of the motions
    let mut motion = vec![0.0; free.scale.len()];
    for (b, &(centre, radius, count)) in free.frames.iter().enumerate() {
        let own = || (0..nodes.len()).filter(|&v| free.body_of[v] == Some(b));
        let (mut shift, mut turn, mut inertia) = ([0.0; 3], [0.0; 3], [[0.0; 3]; 3]);
        for v in own() {
            let Some(e) = dofs.equation(v, 0) else { continue };
            let moved = [u[e], u[e + 1], u[e + 2]];
            let y = sub(nodes[v], centre).map(|d| d / radius);
            shift = add(shift, moved.map(|m| m / count as f64));
            turn = add(turn, cross(y, moved));
            for i in 0..3 {
                for j in 0..3 {
                    inertia[i][j] += if i == j { dot(y, y) } else { 0.0 } - y[i] * y[j];
                }
            }
        }
        let [x, y, z] = inertia;
        let volume = dot(x, cross(y, z));
        if volume > 0.0 {
            // the inertia is symmetric, so its inverse has the cross products of its rows as rows
            turn = [cross(y, z), cross(z, x), cross(x, y)].map(|row| dot(row, turn) / volume);
        }
        motion[6 * b..6 * b + 3].copy_from_slice(&shift);
        motion[6 * b + 3..6 * b + 6].copy_from_slice(&turn);
    }
    let mut along = vec![0.0; motion.len()];
    for v in &free.vectors {
        let share: f64 = v
            .iter()
            .zip(&motion)
            .zip(&free.scale)
            .map(|((v, q), s)| v * q / s)
            .sum();
        for ((a, v), s) in along.iter_mut().zip(v).zip(&free.scale) {
            *a += share * v * s;
        }
    }
    let way = |b: usize| {
        let q = &along[6 * b..6 * b + 6];
        norm([q[0], q[1], q[2]]).max(norm([q[3], q[4], q[5]]))
    };
    let ways = (0..free.roots.len()).map(|b| (free.roots[b], way(b)));
    Ok(ways.max_by(|a, b| a.1.total_cmp(&b.1)))
}

/// [`loose_bodies`] with the contacts that are closed in `state` in the place of those closed at the start.
pub(super) fn loose_at(
    model: &SolidModel,
    pairs: &[ContactPair],
    options: &ContactOptions,
    state: Option<&friction::ContactState>,
) -> Result<Vec<usize>> {
    let Some(free) = free_motions(model, pairs, options, state, RIGID_TOLERANCE)? else {
        return Ok(Vec::new());
    };
    let moves = |b: usize| {
        let share = |v: &[f64]| v[6 * b..6 * b + 6].iter().map(|x| x * x).sum::<f64>();
        free.vectors.iter().any(|v| share(v) > 1e-6)
    };
    Ok((0..free.roots.len())
        .filter(|&b| moves(b))
        .map(|b| free.roots[b])
        .collect())
}

/// The rigid motions of the bodies that nothing holds.
struct FreeMotions {
    /// The smallest node of each body.
    roots: Vec<usize>,
    /// The body of each node.
    body_of: Vec<Option<usize>>,
    /// The centre, the radius and the number of nodes of each body.
    frames: Vec<(Vec3, f64, usize)>,
    /// The motions, six unknowns per body, each over `scale`: three shifts, and three turns times the radius.
    vectors: Vec<Vec<f64>>,
    scale: Vec<f64>,
}

fn inner(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// A rigid motion is free when its hold is at most `tolerance` of the largest, and that by anything but the normals of a
/// contact at most [`RIGID_TOLERANCE`]. `None` for a model that is not judged.
fn free_motions(
    model: &SolidModel,
    pairs: &[ContactPair],
    options: &ContactOptions,
    state: Option<&friction::ContactState>,
    tolerance: f64,
) -> Result<Option<FreeMotions>> {
    let nodes = model.mesh().nodes();
    let dofs = model.dof_map();
    let judged = |c: &Constraint| matches!(c, Constraint::Displacement { .. } | Constraint::Linear { .. });
    if !model.supports().is_empty()
        || !model.constraints().iter().all(judged)
        || (0..nodes.len()).any(|n| dofs.components(n) != 3)
    {
        return Ok(None);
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
    // the part of `g` that is not by the normals of a contact
    let mut firm = vec![0.0; n * n];
    // The row `sum c_k u_k` in the rigid motions of the bodies, of unit length in the unknowns.
    let mut hold = |row: &[(usize, f64)], by_normal: bool| {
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
                if !by_normal {
                    firm[i * n + j] += a * b;
                }
            }
        }
    };
    for (equation, _) in prescribed_equations(model, &[])? {
        hold(&[(equation, 1.0)], false);
    }
    for c in model.constraints() {
        if let Constraint::Linear { terms, .. } = c {
            let row: Vec<(usize, f64)> = terms
                .iter()
                .filter_map(|t| Some((dofs.equation(t.node, t.component)?, t.coefficient)))
                .collect();
            hold(&row, false);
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
            hold(&row, true);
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
                hold(&row, false);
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
            firm[i * n + j] *= scale[i] * scale[j];
        }
    }
    let eigen_of = |g: &[f64], n: usize| {
        symmetric_eigen(g, n).map_err(|e| FemError::Solver {
            solver: "symmetric_eigen",
            reason: e.to_string(),
        })
    };
    let held_least = |g: &[f64], n: usize, most: f64| -> Result<Vec<Vec<f64>>> {
        let eigen = eigen_of(g, n)?;
        let all = eigen.values.into_iter().zip(eigen.vectors);
        Ok(all.filter(|(hold, _)| *hold <= most).map(|(_, v)| v).collect())
    };
    let largest = eigen_of(&g, n)?.values.last().copied().unwrap_or(0.0).max(0.0);
    let vectors = if tolerance > RIGID_TOLERANCE {
        // first the motions that only the normals of contacts resist, then of these the ones they hardly do: by the slope of
        // the normals such a motion is mixed with others that are held well
        let open = held_least(&firm, n, RIGID_TOLERANCE * largest)?;
        let m = open.len();
        let times = |v: &[f64]| -> Vec<f64> { (0..n).map(|i| inner(&g[i * n..(i + 1) * n], v)).collect() };
        let images: Vec<Vec<f64>> = open.iter().map(|v| times(v)).collect();
        let normals: Vec<f64> = (0..m * m).map(|k| inner(&open[k / m], &images[k % m])).collect();
        let free = match m {
            0 => Vec::new(),
            _ => held_least(&normals, m, tolerance * largest)?,
        };
        let sum = |c: &Vec<f64>| {
            (0..n)
                .map(|i| open.iter().zip(c).map(|(v, c)| c * v[i]).sum())
                .collect()
        };
        free.iter().map(sum).collect()
    } else {
        held_least(&g, n, RIGID_TOLERANCE * largest)?
    };
    Ok(Some(FreeMotions {
        vectors,
        body_of: (0..nodes.len()).map(index).collect(),
        roots,
        frames,
        scale,
    }))
}

#[cfg(test)]
mod tests {
    //! F-1763 (ADR 1819), U: how far a body went by motions that nothing holds.
    use super::*;
    use crate::builders::hex_box;
    use crate::tie::assemble_parts;

    /// The way told of a block on a plate that is held along `x` at the nodes of its set `held`, and moved as `way` says.
    fn told(held: &str, friction: f64, way: impl Fn(Vec3) -> Vec3) -> Option<(usize, f64)> {
        let plate = hex_box([-0.05, -0.05, -0.01], [0.1, 0.1, 0.01], [5, 5, 1]).unwrap();
        let mut block = hex_box([-0.01, -0.01, 0.0], [0.02, 0.02, 0.01], [2, 2, 1]).unwrap();
        let line = |x: &Vec3| x[0].abs() < 1e-9 && x[1].abs() < 1e-9;
        let middle = (0..block.nodes().len()).filter(|&v| line(&block.nodes()[v])).collect();
        block.add_node_set("middle", middle).unwrap();
        let first = plate.nodes().len();
        let mut model = SolidModel::new(assemble_parts(&[("plate", &plate), ("block", &block)]).unwrap());
        let steel = Material::isotropic_elastic(2e11, 0.3, 0.0, 0.0).unwrap();
        for part in ["plate.all", "block.all"] {
            model.add_material(part, steel.clone()).unwrap();
        }
        for c in 0..3 {
            model
                .add_constraint(Constraint::displacement("plate.zmin", c, 0.0))
                .unwrap();
        }
        model.add_constraint(Constraint::displacement(held, 0, 0.0)).unwrap();
        let mut pair = ContactPair::new("block.zmin", Target::Surface("plate.zmax".into()), 1e12);
        pair.friction = friction;
        let options = ContactOptions::new(1, 1e-8).small_sliding(true);
        let (dofs, pairs) = (model.dof_map(), [pair]);
        let mut u = vec![0.0; dofs.n_equations()];
        for v in first..model.mesh().nodes().len() {
            let moved = way(model.mesh().nodes()[v]);
            let e = dofs.equation(v, 0).unwrap();
            // and pressed a little into the plate
            u[e..e + 3].copy_from_slice(&add(moved, [0.0, 0.0, -1e-7]));
        }
        let set = ContactSet::new(&model, &pairs, &options).unwrap();
        let loads = vec![0.0; u.len()];
        let out = drifted(&model, &pairs, &options, &set.state(u, loads)).unwrap();
        println!("U {held}, friction {friction}: {out:?}");
        assert!(out.iter().all(|(_, way)| *way < 1e-9) || out.unwrap().0 == first);
        out
    }

    #[test]
    fn u_only_the_way_that_nothing_holds_counts() {
        let way = |held, friction, d: Vec3| told(held, friction, |_| d).map_or(0.0, |(_, way)| way);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        // the whole block held along x, moved along x and y: only y is free
        assert!(near(way("block.all", 0.0, [0.03, 0.0, 0.0]), 0.0), "on purpose");
        assert!(near(way("block.all", 0.0, [0.03, 0.02, 0.0]), 0.02), "loose");
        // with friction nothing is free
        assert!(near(way("block.all", 0.2, [0.03, 0.02, 0.0]), 0.0), "friction");
        // held on its middle line it can turn, and a turn on purpose along x is not one
        assert!(
            near(way("block.middle", 0.0, [0.03, 0.0, 0.0]), 0.0),
            "on purpose, free to turn"
        );
        let turn = told("block.middle", 0.0, |x| [-0.5 * x[1], 0.5 * x[0], 0.0]).unwrap().1;
        // the radius of the block about its centre
        assert!(near(turn, 0.5 * 0.015), "turns by {turn}");
    }

    /// Two planes hold a block along x and y, as symmetry does; the wall it touches leans by 0.1 %. Along z it is free, though
    /// the lean mixes that motion with the two that are held.
    #[test]
    fn u2_two_held_directions_do_not_hold_the_third() {
        let wall = hex_box([0.0, -0.05, -0.05], [0.01, 0.1, 0.1], [1, 5, 5]).unwrap();
        let places = wall.nodes().iter().map(|x| [x[0] + 1e-3 * x[2], x[1], x[2]]);
        let wall = wall.with_nodes(places.collect()).unwrap();
        let block = hex_box([-0.02, -0.01, -0.01], [0.02, 0.02, 0.02], [2, 2, 2]).unwrap();
        let first = wall.nodes().len();
        let mut model = SolidModel::new(assemble_parts(&[("wall", &wall), ("block", &block)]).unwrap());
        let steel = Material::isotropic_elastic(2e11, 0.3, 0.0, 0.0).unwrap();
        for part in ["wall.all", "block.all"] {
            model.add_material(part, steel.clone()).unwrap();
        }
        let held = [
            ("wall.xmax", 0),
            ("wall.xmax", 1),
            ("wall.xmax", 2),
            ("block.xmin", 0),
            ("block.ymin", 1),
        ];
        for (set, c) in held {
            model.add_constraint(Constraint::displacement(set, c, 0.0)).unwrap();
        }
        let pair = [ContactPair::new(
            "block.xmax",
            Target::Surface("wall.xmin".into()),
            1e12,
        )];
        let options = ContactOptions::new(1, 1e-8).small_sliding(true);
        let dofs = model.dof_map();
        let mut u = vec![0.0; dofs.n_equations()];
        for v in first..model.mesh().nodes().len() {
            let e = dofs.equation(v, 0).unwrap();
            u[e..e + 3].copy_from_slice(&[1e-4, 0.0, 0.03]);
        }
        let set = ContactSet::new(&model, &pair, &options).unwrap();
        let loads = vec![0.0; u.len()];
        let out = drifted(&model, &pair, &options, &set.state(u, loads)).unwrap();
        println!("U2: {out:?}");
        let (root, way) = out.unwrap();
        assert!(root == first && (way - 0.03).abs() < 1e-6, "U2: {way}");
    }
}
