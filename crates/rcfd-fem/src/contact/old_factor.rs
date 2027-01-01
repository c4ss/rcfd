//! F-1771 (ADR 1827, amendment 7): the last factor as the preconditioner of conjugate gradients for a matrix that changed.

use super::{condense, FactorCache};
use rcfd_linalg::CsrMatrix;

/// How long the last factor is used for matrices that differ from the factored one (ADR 1827 D13).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeepFactor {
    /// The share of the residual of an iteration that its correction may leave; a hundredth of it near the end of a solve.
    pub share: f64,
    /// Steps of conjugate gradients after which a new factor is made.
    pub most_steps: usize,
}

impl Default for KeepFactor {
    fn default() -> KeepFactor {
        KeepFactor {
            share: 0.03,
            most_steps: 60,
        }
    }
}

/// The residual over its first value below which a solve counts as near its end.
const NEAR: f64 = 1e-6;

/// `a x = b` for a symmetric `a` by the factor in `cache`; `outer` is the residual of the iteration over its first value.
/// `None` when there is no such factor, when `a` is the factored matrix, and when the steps do not get there (D14).
pub(super) fn solve(a: &CsrMatrix, b: &[f64], cache: &FactorCache, outer: f64, o: KeepFactor) -> Option<Vec<f64>> {
    let (_, l) = cache.last.as_ref().filter(|(c, _)| c.n == a.n)?;
    if cache.holds(a) {
        return None;
    }
    let dot = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(p, q)| p * q).sum::<f64>();
    let share = if outer < NEAR { 1e-2 * o.share } else { o.share };
    let end = share * dot(b, b).sqrt();
    let (mut x, mut r) = (vec![0.0; a.n], b.to_vec());
    let mut z = l.solve(&r);
    let mut p = z.clone();
    let mut rz = dot(&r, &z);
    let mut q = vec![0.0; a.n];
    for step in 1..=o.most_steps {
        a.matvec(&p, &mut q);
        let energy = dot(&p, &q);
        // also when it is not a number
        if energy.is_nan() || energy <= 0.0 {
            break;
        }
        let alpha = rz / energy;
        for i in 0..a.n {
            x[i] += alpha * p[i];
            r[i] -= alpha * q[i];
        }
        if dot(&r, &r).sqrt() <= end {
            condense::count(|w| {
                w.old_factor[0] += 1;
                w.old_factor[1] += step;
            });
            return Some(x);
        }
        z = l.solve(&r);
        let next = dot(&r, &z);
        for (p, z) in p.iter_mut().zip(&z) {
            *p = z + next / rz * *p;
        }
        rz = next;
    }
    condense::count(|w| w.old_factor[2] += 1);
    None
}
