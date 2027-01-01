//! Conditions that no fair force can meet (F-1772, ADR 1828 amendments 4 and 6). Where the unknowns on both sides of a
//! contact are prescribed, as on a cut through both bodies, the gap is given for the greater part. If it misses the
//! tolerance, the contact closes it with the small free part at a very large force, or never. Such a condition is left out.

use super::*;
use std::collections::BTreeSet;

/// The free part of a gap is the sum of the sizes of its gradient at free unknowns over that at all unknowns. Up to this one
/// the gap counts as given. A mesh in single precision misses a plane by about 1e-7.
const FREE: f64 = 1e-6;
/// The same for linear cells, where the node of the condition is alone on its side and has half of the gradient: it is held,
/// and so is at least a tenth of the place opposite. With quadratic cells the condition is a mean that takes in free nodes of
/// its own body and closes at a fair force.
const FREE_LINEAR: f64 = 0.45;

impl ContactSet {
    /// Leaves out from here on the closed conditions of `all` whose gap misses `tolerance` and that the prescribed
    /// unknowns `fixed` give, wholly or for the greater part; with friction also those within it. Whether there were any.
    pub(super) fn leave_out_given(&self, all: &[Vec<Eval>], fixed: &[(usize, f64)], tolerance: f64) -> bool {
        // a given slip pulls as a given gap presses, so with friction it is enough that the condition bears (ADR 1846 D10)
        let rough = self.friction.is_some();
        let misses = |e: &Eval| e.active && (rough || e.gap.abs() > tolerance);
        if !all.iter().flatten().any(misses) {
            return false;
        }
        let mut free = vec![true; self.dofs.n_equations()];
        fixed.iter().for_each(|&(eq, _)| free[eq] = false);
        let given = |kin: &Kin, most: f64| {
            let (mut every, mut at_free) = (0.0f64, 0.0f64);
            for (&v, g) in kin.nodes.iter().zip(kin.grad.chunks_exact(3)) {
                for (c, x) in g.iter().enumerate() {
                    every += x.abs();
                    if self.dofs.equation(v, c).is_some_and(|eq| free[eq]) {
                        at_free += x.abs();
                    }
                }
            }
            at_free <= most * every
        };
        let mut marks = self.given.borrow_mut();
        let mut found = false;
        for (k, (p, entries)) in self.pairs.iter().zip(all).enumerate() {
            // the faces of linear cells have points only where the covered part of them counts
            let linear = p.points.is_none() || p.cover.is_some();
            let most = if linear { FREE_LINEAR } else { FREE };
            for (i, e) in entries.iter().enumerate().filter(|(_, e)| misses(e)) {
                if e.kin.as_ref().is_some_and(|kin| given(kin, most)) {
                    if marks.is_empty() {
                        *marks = all.iter().map(|v| vec![false; v.len()]).collect();
                    }
                    marks[k][i] = true;
                    self.multipliers.borrow_mut()[k][i] = 0.0;
                    self.without_friction(k, i);
                    found = true;
                }
            }
        }
        found
    }

    /// The entries of `nodes` that were left out at `u`: those without a gap that have one in the contact as it is given,
    /// each with it.
    pub(super) fn given_among(&self, u: &[f64], nodes: &[ContactNode]) -> Result<Vec<(usize, f64)>> {
        if nodes.iter().all(|n| n.gap.is_some()) {
            return Ok(Vec::new());
        }
        let marks = self.given.take();
        let whole = self.evaluate(u);
        self.given.replace(marks);
        let both = nodes.iter().zip(whole?).enumerate();
        Ok(both
            .filter(|(_, (n, _))| n.gap.is_none())
            .filter_map(|(i, (_, w))| Some((i, w.gap?)))
            .collect())
    }

    /// The nodes of `nodes` whose three unknowns are all among `fixed`, ascending.
    pub(super) fn held_among(&self, fixed: &[(usize, f64)], nodes: &[ContactNode]) -> Vec<usize> {
        let fixed: BTreeSet<usize> = fixed.iter().map(|e| e.0).collect();
        let is = |v: usize, c: usize| self.dofs.equation(v, c).is_some_and(|eq| fixed.contains(&eq));
        let all = nodes.iter().map(|n| n.node).filter(|&v| (0..3).all(|c| is(v, c)));
        all.collect::<BTreeSet<usize>>().into_iter().collect()
    }
}

/// What a node of a contact surface bears.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bears {
    /// Its area, m^2.
    pub area: f64,
    /// Its pressure, Pa.
    pub pressure: f64,
    /// Whether a force of its own acts there.
    pub closed: bool,
}

/// The mean pressure at the nodes of `held` that bear, and at the second row of nodes beside them (ADR 1828, D14): the first
/// row is the other nodes of the `faces` with a held node, the second the other nodes of the faces that touch the first. The
/// first row where there is no second; `None` where no held node bears or nothing is beside them.
pub fn beside_held(faces: &[Vec<usize>], held: &[usize], nodes: &BTreeMap<usize, Bears>) -> Option<[f64; 2]> {
    let held: BTreeSet<usize> = held.iter().copied().collect();
    let next = |to: &BTreeSet<usize>, without: &BTreeSet<usize>| -> BTreeSet<usize> {
        let touch = faces.iter().filter(|f| f.iter().any(|v| to.contains(v)));
        touch.flatten().copied().filter(|v| !without.contains(v)).collect()
    };
    let mean = |of: &BTreeSet<usize>, closed: bool| {
        let all = of.iter().filter_map(|v| nodes.get(v)).filter(|b| b.closed || !closed);
        let (force, area) = all.fold((0.0, 0.0), |(f, a), b| (f + b.pressure * b.area, a + b.area));
        (area > 0.0).then(|| force / area)
    };
    let first = next(&held, &held);
    let second = next(&first, &held.union(&first).copied().collect());
    Some([
        mean(&held, true)?,
        mean(&second, false).or_else(|| mean(&first, false))?,
    ])
}
