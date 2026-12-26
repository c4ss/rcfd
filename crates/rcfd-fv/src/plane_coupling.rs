//! The cross terms of oblique symmetry and slip planes in the momentum equation, implicit (`PimpleSettings::implicit_symmetry`,
//! F-1249, ADR 1573).
//!
//! Such a plane acts on the cell beside it with `-S n (n . u)`. The boundary condition puts the diagonal of `S n n^T` into the
//! matrix and takes the rest `C` from the iterate `u_m`. Here `-(C / alpha) (u - u_m)` is added wherever the matrix meets a newer
//! velocity `u` (`alpha`: the relaxation factor of the matrices). Then the whole block `S n n^T` is implicit, and a step does not
//! depend on the frame.

use crate::field::VectorField;
use crate::geometry::FvGeometry;
use rcfd_core::vec3::Vec3;
use rcfd_linalg::{CsrMatrix, SolveControl};

type Block = [[f64; 3]; 3];

/// `C` of the cells beside oblique planes; empty without such a plane.
#[derive(Debug, Clone, Default)]
pub(crate) struct PlaneCoupling(Vec<(usize, Block)>);

impl PlaneCoupling {
    /// `gamma`: the face viscosity of the momentum equation. Products `n_p n_q` that are only rounding do not count.
    pub(crate) fn build(geom: &FvGeometry, u: &VectorField, gamma: &[f64]) -> Self {
        let cells = crate::vof::plane_cross(geom, u, gamma).into_iter().enumerate();
        let faces = geom.n_internal..geom.mesh.n_faces();
        let largest = faces.fold(0.0f64, |m, f| m.max(gamma[f] * geom.lap_coeff[f]));
        PlaneCoupling(
            cells
                .filter(|(_, b)| b.iter().flatten().any(|x| x.abs() > 1e-12 * largest))
                .collect(),
        )
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// `C / alpha`.
    pub(crate) fn relaxed(&self, alpha: f64) -> Self {
        let by = |b: &Block| b.map(|r| r.map(|x| x / alpha));
        PlaneCoupling(self.0.iter().map(|(c, b)| (*c, by(b))).collect())
    }

    /// Subtract component `k` of `C (u - from)` from `h`.
    pub(crate) fn shift(&self, h: &mut [f64], k: usize, u: &[Vec3], from: &[Vec3]) {
        for (c, b) in &self.0 {
            h[*c] -= (0..3).map(|j| b[k][j] * (u[*c][j] - from[*c][j])).sum::<f64>();
        }
    }

    /// [`shift`](Self::shift) of the velocity `H / a_P` that was formed without these terms.
    pub(crate) fn correct(&self, hby_a: &mut [Vec3], a_p: &[f64], u: &[Vec3], from: &[Vec3]) {
        for (c, b) in &self.0 {
            for k in 0..3 {
                hby_a[*c][k] -= (0..3).map(|j| b[k][j] * (u[*c][j] - from[*c][j])).sum::<f64>() / a_p[*c];
            }
        }
    }

    /// Solve the systems `sys` of the components (with their periodic links in the matrices) together with these terms, whose
    /// lagged part in the right-hand sides was formed with `from`. `u` holds the start and takes the solution. Returns the
    /// normalised initial residual.
    pub(crate) fn solve(
        &self,
        sys: &[Option<(CsrMatrix, Vec<f64>)>; 3],
        from: &[Vec3],
        u: &mut [Vec3],
        ctl: &SolveControl,
    ) -> f64 {
        let n = u.len();
        let block: Vec<usize> = (0..3).filter(|&k| sys[k].is_some()).collect();
        let (mut tr, mut b, mut x) = (Vec::new(), Vec::new(), Vec::new());
        for (bk, &k) in block.iter().enumerate() {
            let Some((a, rhs)) = &sys[k] else { continue };
            for r in 0..n {
                tr.extend((a.row_ptr[r]..a.row_ptr[r + 1]).map(|e| (bk * n + r, bk * n + a.col[e], a.val[e])));
            }
            let mut rhs = rhs.clone();
            self.shift(&mut rhs, k, &vec![[0.0; 3]; n], from);
            b.extend(rhs);
            x.extend(u.iter().map(|v| v[k]));
            for (c, m) in &self.0 {
                tr.extend(
                    block
                        .iter()
                        .enumerate()
                        .filter(|(_, &j)| j != k)
                        .map(|(bj, &j)| (bk * n + c, bj * n + c, m[k][j])),
                );
            }
        }
        let a = CsrMatrix::from_triplets(block.len() * n, tr);
        let residual = crate::simple::normalised_residual_csr(&a, &b, &x);
        rcfd_linalg::bicgstab(&a, &b, &mut x, &rcfd_linalg::Ilu0::new(&a), ctl);
        for (bk, &k) in block.iter().enumerate() {
            for (c, v) in u.iter_mut().enumerate() {
                v[k] = x[bk * n + c];
            }
        }
        residual
    }
}
