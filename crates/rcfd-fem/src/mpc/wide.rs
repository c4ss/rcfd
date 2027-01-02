//! The preconditioned conjugate gradients on the transformation `u = T q + g` (F-1674, ADR 1756).
//!
//! An unknown that many others follow, as the shared displacement of a flat face, has an entry at every node near them. An
//! incomplete factor joins all these nodes to each other. So the entries between such a wide unknown and the ordinary ones
//! are kept beside the matrix ([`Border`]): the product has them, the preconditioner does not.

use super::{
    add_supports, check_transformation_model, support_triplets, transformation, Transformation, REFERENCE_UNKNOWNS,
};
use crate::constraint::{centre_and_radius, parts, prescribed_rows, reactions, rigid_row, Prescribed, RIGID_TOLERANCE};
use crate::error::{FemError, Result};
use crate::loads::{nodal_load_vector, NodalForceAt};
use crate::model::{Constraint, SolidModel, SolidResult, SolverStats};
use crate::solve::{preconditioned_cg, solver_name, Rows, SolveReport, StaticOptions, StaticSolver, System};
use rcfd_core::vec3::{norm, sub, Vec3};
use rcfd_linalg::eigen::symmetric_eigen;
use rcfd_linalg::CsrMatrix;
use std::collections::BTreeMap;

/// An unknown is wide when more than this many others follow it (D1).
pub const WIDE: usize = 100;
/// More rigid motions than this are not looked at (D6).
const MOST_MOTIONS: usize = 1200;

/// The entries of a symmetric matrix between its wide unknowns and the ordinary ones (D2).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Border {
    rows: Vec<(usize, Vec<(usize, f64)>)>,
}

impl Border {
    /// Takes the border of the unknowns `wide`, ascending, out of `a`.
    pub fn take(a: &mut CsrMatrix, wide: &[usize]) -> Border {
        if wide.is_empty() {
            return Border::default();
        }
        let mut is = vec![false; a.n];
        wide.iter().for_each(|&w| is[w] = true);
        let mut rows = Vec::with_capacity(wide.len());
        let (mut to, mut from) = (0, 0);
        for i in 0..a.n {
            let end = a.row_ptr[i + 1];
            let mut own = Vec::new();
            for k in from..end {
                let (j, v) = (a.col[k], a.val[k]);
                if is[i] == is[j] {
                    (a.col[to], a.val[to]) = (j, v);
                    to += 1;
                } else if is[i] {
                    own.push((j, v));
                }
            }
            if is[i] {
                rows.push((i, own));
            }
            from = end;
            a.row_ptr[i + 1] = to;
        }
        a.col.truncate(to);
        a.val.truncate(to);
        Border { rows }
    }

    /// Its entries, once each.
    pub fn entries(&self) -> usize {
        self.rows.iter().map(|r| r.1.len()).sum()
    }

    /// Adds its product with `x` to `y`.
    pub fn add_product(&self, x: &[f64], y: &mut [f64]) {
        for (w, row) in &self.rows {
            let mut sum = 0.0;
            for &(j, v) in row {
                sum += v * x[j];
                y[j] += v * x[*w];
            }
            y[*w] += sum;
        }
    }
}

/// The wide unknowns of a transformation, ascending (D1).
pub fn wide_unknowns(tr: &Transformation) -> Vec<usize> {
    let mut followers = vec![0usize; tr.t().ncols];
    tr.t().col.iter().for_each(|&j| followers[j] += 1);
    // one of the entries is that of the unknown itself
    (0..followers.len()).filter(|&j| followers[j] > WIDE + 1).collect()
}

/// Where the blocks of the rows of `a` start and end (D4): the consecutive rows of one node with the same pattern, and the
/// six rows of a reference point.
pub fn row_blocks(a: &CsrMatrix, tr: &Transformation, model: &SolidModel) -> Vec<usize> {
    let dofs = model.dof_map();
    let n = tr.n_mesh();
    let of = |r: usize| {
        let i = tr.independent()[r];
        match i < n {
            true => (0, dofs.node_component(i).map_or(i, |(node, _)| node)),
            false => (1, (i - n) / REFERENCE_UNKNOWNS),
        }
    };
    let pattern = |r: usize| &a.col[a.row_ptr[r]..a.row_ptr[r + 1]];
    let mut ptr = vec![0];
    ptr.extend((1..a.n).filter(|&r| of(r) != of(r - 1) || pattern(r) != pattern(r - 1)));
    if a.n > 0 {
        ptr.push(a.n);
    }
    ptr
}

/// The reference point of each rigid set, the largest distance of its nodes from it, and one of them, by the first unknown.
fn reference_points(model: &SolidModel, tr: &Transformation) -> BTreeMap<usize, (Vec3, f64, usize)> {
    let of = |&(c, first): &(usize, usize)| {
        let Constraint::RigidSet { set, reference } = &model.constraints()[c] else {
            return None;
        };
        let nodes = model.mesh().node_set(set).unwrap_or(&[]);
        let far = nodes.iter().fold(0.0f64, |far, &v| {
            far.max(norm(sub(model.mesh().nodes()[v], *reference)))
        });
        let node = nodes.first().copied().unwrap_or(0);
        Some((first, (*reference, if far > 0.0 { far } else { 1.0 }, node)))
    };
    tr.references().iter().filter_map(of).collect()
}

/// Refuses equations and springs that let the parts of the mesh and the reference points move as rigid bodies (D6). Each
/// unknown is written by the motions of what it belongs to; a motion is free if no equation and no spring does work on it.
fn check_free_motions(model: &SolidModel, tr: &Transformation) -> Result<()> {
    let dofs = model.dof_map();
    let nodes = model.mesh().nodes();
    let part_of = parts(model);
    let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (node, part) in part_of.iter().enumerate() {
        if let Some(p) = part {
            members.entry(*p).or_default().push(node);
        }
    }
    // the first motion, the centre and the length of each part
    let parts: BTreeMap<usize, (usize, Vec3, f64)> = members
        .iter()
        .enumerate()
        .map(|(k, (&p, m))| {
            let (c, l) = centre_and_radius(nodes, m);
            (p, (6 * k, c, l))
        })
        .collect();
    let references = reference_points(model, tr);
    let firsts: Vec<usize> = references.keys().copied().collect();
    let mut motions = 6 * (parts.len() + firsts.len());
    // a node of no element moves by itself where an equation has it
    let mut own: BTreeMap<usize, usize> = BTreeMap::new();
    for i in (0..tr.n_mesh()).filter(|&i| tr.is_constrained(i)) {
        let node = dofs.node_component(i).map(|(node, _)| node);
        if node.is_some_and(|v| part_of[v].is_none()) {
            own.insert(i, motions);
            motions += 1;
        }
    }
    if motions > MOST_MOTIONS {
        return Ok(());
    }
    // the unknown `i` by the motions, and the length that makes a rotation a displacement
    let by_motions = |i: usize| -> (Vec<(usize, f64)>, f64) {
        if i >= tr.n_mesh() {
            let k = firsts.partition_point(|&f| f <= i) - 1;
            let (c, l) = (i - firsts[k], references[&firsts[k]].1);
            let column = 6 * (parts.len() + k) + c;
            return if c < 3 {
                (vec![(column, 1.0)], 1.0)
            } else {
                (vec![(column, 1.0 / l)], l)
            };
        }
        let (node, c) = dofs.node_component(i).expect("mesh unknown");
        match part_of[node] {
            Some(p) => {
                let (first, centre, l) = parts[&p];
                let row = rigid_row(c, sub(nodes[node], centre).map(|d| d / l));
                let size = if c < 3 { 1.0 } else { l };
                let entries = (0..6).filter(|&k| row[k] != 0.0);
                (entries.map(|k| (first + k, row[k] / size)).collect(), size)
            }
            None => (own.get(&i).map(|&k| (k, 1.0)).into_iter().collect(), 1.0),
        }
    };
    let mut gram = vec![0.0; motions * motions];
    let mut add = |a: &[(usize, f64)], b: &[(usize, f64)], v: f64| {
        for &(r, x) in a {
            for &(s, y) in b {
                gram[r * motions + s] += v * x * y;
            }
        }
    };
    let t = tr.t();
    let mut independent = vec![false; tr.n_unknowns()];
    tr.independent().iter().for_each(|&i| independent[i] = true);
    for i in (0..tr.n_unknowns()).filter(|&i| !independent[i]) {
        let (own, size) = by_motions(i);
        let mut work: BTreeMap<usize, f64> = own.into_iter().collect();
        for k in t.row_ptr[i]..t.row_ptr[i + 1] {
            for (m, v) in by_motions(tr.independent()[t.col[k]]).0 {
                *work.entry(m).or_default() -= t.val[k] * v;
            }
        }
        let work: Vec<(usize, f64)> = work.into_iter().map(|(m, v)| (m, v * size)).collect();
        add(&work, &work, 1.0);
    }
    let springs = support_triplets(model)?;
    let stiffest = springs.iter().fold(0.0f64, |a, s| a.max(s.2.abs()));
    for &(i, j, v) in springs.iter().filter(|_| stiffest > 0.0) {
        add(&by_motions(i).0, &by_motions(j).0, v / stiffest);
    }
    let eig = symmetric_eigen(&gram, motions).map_err(|e| FemError::Solver {
        solver: "symmetric_eigen",
        reason: e.to_string(),
    })?;
    let largest = eig.values.last().copied().unwrap_or(0.0);
    let free = |v: &&f64| largest <= 0.0 || **v <= RIGID_TOLERANCE * largest;
    let count = eig.values.iter().filter(free).count();
    if count == 0 {
        return Ok(());
    }
    let q = &eig.vectors[0];
    let size = |first: usize| q[first..first + 6].iter().map(|v| v * v).sum::<f64>();
    let moving = parts.iter().max_by(|a, b| size(a.1 .0).total_cmp(&size(b.1 .0)));
    let Some((&part, &(first, c, l))) = moving else {
        return Ok(());
    };
    let m = &q[first..first + 6];
    Err(FemError::RigidBodyMotionFree {
        part_node: part,
        part_nodes: members[&part].len(),
        count,
        motion: format!(
            "translation ({:.3}, {:.3}, {:.3}) with rotation ({:.3}, {:.3}, {:.3})/m about ({:.6e}, {:.6e}, {:.6e})",
            m[0],
            m[1],
            m[2],
            m[3] / l,
            m[4] / l,
            m[5] / l,
            c[0],
            c[1],
            c[2]
        ),
    })
}

/// The static solve of a model on the transformation with [`StaticSolver::PreconditionedCg`].
pub(crate) fn static_cg(
    model: &SolidModel,
    prescribed: &[Prescribed],
    forces: &[NodalForceAt],
    options: &StaticOptions,
) -> Result<(SolidResult, SolveReport)> {
    let StaticSolver::PreconditionedCg {
        preconditioner,
        tolerance,
        max_iterations,
    } = &options.solver
    else {
        unreachable!("asked for this solver only")
    };
    check_transformation_model(model)?;
    let dofs = model.dof_map();
    let tr = transformation(model, prescribed)?;
    check_free_motions(model, &tr)?;
    let n = tr.n_mesh();
    let mut f = nodal_load_vector(model, forces)?;
    f.resize(tr.n_unknowns(), 0.0);
    let mut k = crate::assemble::stiffness_with_materials(model, options.threads)?;
    add_supports(&mut k, model)?;
    let (mut a, b) = tr.reduce(&k, &f)?;
    // of the whole matrix the reactions need these rows only (D5)
    let constrained: Vec<(usize, f64)> = (0..n).filter(|&i| tr.is_constrained(i)).map(|i| (i, 0.0)).collect();
    k = prescribed_rows(&k, &constrained);
    let border = Border::take(&mut a, &wide_unknowns(&tr));
    let references = reference_points(model, &tr);
    let reference = |i: usize| references.range(..=i).next_back().expect("a reference point");
    let at = |r: usize| {
        let i = tr.independent()[r];
        dofs.node_component(i).filter(|_| i < n).unwrap_or_else(|| {
            let (first, (.., node)) = reference(i);
            (*node, i - first)
        })
    };
    let place = |r: usize| {
        let i = tr.independent()[r];
        match i < n {
            true => model.mesh().nodes()[at(r).0],
            false => reference(i).1 .0,
        }
    };
    let mut report = SolveReport {
        solver: solver_name(&options.solver).to_string(),
        iterations: 0,
        restarts: 0,
        relative_residual: 0.0,
        shift: None,
        breakdowns: Vec::new(),
        factor: None,
    };
    let mut q = Vec::new();
    if a.n > 0 {
        let rows = Rows {
            at: &at,
            place: &place,
            blocks: &|| row_blocks(&a, &tr, model),
            rotations: true,
        };
        let system = System {
            matrix: &a,
            border: Some(&border),
        };
        (q, report.iterations) = preconditioned_cg(
            &system,
            &b,
            &rows,
            preconditioner,
            *tolerance,
            *max_iterations,
            &mut report,
        )?;
        report.relative_residual = system.relative_residual(&b, &q);
    }
    let mut u = tr.expand(&q);
    u.truncate(n);
    let reactions = reactions(&k, &u, &f[..n], &constrained);
    let stats = SolverStats::new(&report.solver, a.n, report.iterations, report.relative_residual);
    let result = SolidResult::new(dofs, u)?.with_reactions(reactions)?.with_stats(stats);
    Ok((result, report))
}
