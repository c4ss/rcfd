//! Conditions that no force can meet (F-1772, ADR 1828 amendment 4). Where the unknowns on both sides of a contact are
//! prescribed, as on a cut through both bodies, the gap is given. If it misses the tolerance, its force would grow with each
//! augmentation and change nothing but the reactions. Such a condition is left out; the free unknowns do not notice.

use super::*;

/// The part of the gradient of a gap at free unknowns, over its largest value, up to which the gap counts as given. A mesh in
/// single precision misses a plane by about 1e-7.
const FREE: f64 = 1e-6;

impl ContactSet {
    /// Leaves out from here on the closed conditions of `all` whose gap misses `tolerance` and depends on the prescribed
    /// unknowns `fixed` alone; whether there were any.
    pub(super) fn leave_out_given(&self, all: &[Vec<Eval>], fixed: &[(usize, f64)], tolerance: f64) -> bool {
        let misses = |e: &Eval| e.active && e.gap.abs() > tolerance;
        if !all.iter().flatten().any(misses) {
            return false;
        }
        let mut free = vec![true; self.dofs.n_equations()];
        fixed.iter().for_each(|&(eq, _)| free[eq] = false);
        let given = |kin: &Kin| {
            let (mut largest, mut at_free) = (0.0f64, 0.0f64);
            for (&v, g) in kin.nodes.iter().zip(kin.grad.chunks_exact(3)) {
                for (c, x) in g.iter().enumerate() {
                    largest = largest.max(x.abs());
                    if self.dofs.equation(v, c).is_some_and(|eq| free[eq]) {
                        at_free = at_free.max(x.abs());
                    }
                }
            }
            at_free <= FREE * largest
        };
        let mut marks = self.given.borrow_mut();
        let mut found = false;
        for (k, entries) in all.iter().enumerate() {
            for (i, e) in entries.iter().enumerate().filter(|(_, e)| misses(e)) {
                if e.kin.as_ref().is_some_and(given) {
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
}
