//! Iterative refinement of the direct static solve with a compensated residual, and residual statistics.
//!
//! The residual `b - A x` of a refinement step is evaluated as if in twice the working precision by error-free
//! transformations: Knuth's TwoSum, the product with its exact error by a fused multiply-add, and the dot product Dot2
//! of Ogita, Rump and Oishi (SIAM J. Sci. Comput. 26 (2005) 1955), `|dot2 - x.y| <= u |x.y| + gamma_n^2 sum |x_i y_i|`.
//! The correction is solved with the existing `L D L^T` factor and added in double precision (classical iterative
//! refinement).
//!
//! In double precision a relative residual `|b - A x| / |b|` cannot be made smaller than about the representability
//! floor `phi_rep` of [`ResidualStatistics`], and, evaluated in working precision, not smaller than the evaluation
//! floor `phi_w` (ADR 0397 arithmetic 1 and 2). One refinement step reaches the first; the backward-error statistic
//! `omega` and the energy defect [`energy_defect`] show what the step achieves.

use rcfd_linalg::skyline::SkylineLdlt;
use rcfd_linalg::CsrMatrix;

/// `(s, e)` with `s = fl(a + b)` and `a + b = s + e` exactly (Knuth's TwoSum).
#[inline]
pub fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    let e = (a - (s - bb)) + (b - bb);
    (s, e)
}

/// `(p, e)` with `p = fl(a b)` and `a b = p + e` exactly (the error by one fused multiply-add).
#[inline]
pub fn two_product(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    let e = a.mul_add(b, -p);
    (p, e)
}

/// The dot product `x . y` as if computed in twice the working precision and rounded once (Dot2 of Ogita, Rump and Oishi).
/// Sequential, in index order. Empty vectors give 0.
pub fn dot2(x: &[f64], y: &[f64]) -> f64 {
    assert_eq!(x.len(), y.len(), "dot2: lengths");
    if x.is_empty() {
        return 0.0;
    }
    let (mut p, mut s) = two_product(x[0], y[0]);
    for (&a, &b) in x.iter().zip(y).skip(1) {
        let (h, r) = two_product(a, b);
        let (pn, q) = two_sum(p, h);
        p = pn;
        s += q + r;
    }
    p + s
}

/// `r = b - A x`, each row as the compensated dot product of `(b_i, -a_i1,..., -a_in)` with `(1, x_1,..., x_n)`; rows
/// in order, no threads.
pub fn residual_compensated(a: &CsrMatrix, b: &[f64], x: &[f64]) -> Vec<f64> {
    assert_eq!(b.len(), a.n, "residual_compensated: right-hand side length");
    assert_eq!(x.len(), a.ncols, "residual_compensated: solution length");
    let mut r = vec![0.0; a.n];
    for (i, ri) in r.iter_mut().enumerate() {
        let mut p = b[i];
        let mut s = 0.0;
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            let (h, e) = two_product(a.val[k], x[a.col[k]]);
            let (pn, q) = two_sum(p, -h);
            p = pn;
            s += q - e;
        }
        *ri = p + s;
    }
    r
}

/// One step of iterative refinement in place: `x += solve(residual_compensated(A, b, x))` with the given factor of `A`.
/// Returns the 2-norm of the correction.
pub fn refine_step(a: &CsrMatrix, b: &[f64], factor: &SkylineLdlt, x: &mut [f64]) -> f64 {
    let r = residual_compensated(a, b, x);
    let d = factor.solve(&r);
    for (xi, di) in x.iter_mut().zip(&d) {
        *xi += di;
    }
    norm2(&d)
}

fn norm2(v: &[f64]) -> f64 {
    v.iter().map(|t| t * t).sum::<f64>().sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_cases() {
        assert_eq!(dot2(&[1e16, 1.0, -1e16], &[1.0, 1.0, 1.0]), 1.0);
        let t = 1.0 + 2f64.powi(-30);
        assert_eq!(dot2(&[t, -1.0], &[t, 1.0]), 2f64.powi(-29) + 2f64.powi(-60));
        assert_eq!(two_sum(1.0, 1e-20), (1.0, 1e-20));
    }
}
