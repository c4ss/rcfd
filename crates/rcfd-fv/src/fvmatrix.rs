//! Finite-volume matrix: an LDU matrix plus right-hand side, representing
//! the discretised system `A phi = b`.

use crate::geometry::FvGeometry;
use rcfd_linalg::vecops::each_entry;
use rcfd_linalg::{bicgstab, cg, Amg, AmgSettings, Ic0, Ilu0, LduMatrix, SolveControl, SolveStats};

/// Discretised linear system for one cell-centred unknown.
#[derive(Debug, Clone)]
pub struct FvMatrix {
    /// Coefficient matrix.
    pub a: LduMatrix,
    /// Right-hand side.
    pub b: Vec<f64>,
}

impl FvMatrix {
    /// Zero system on the mesh addressing.
    pub fn zeros(geom: &FvGeometry) -> Self {
        FvMatrix {
            a: LduMatrix::zeros(geom.addressing.clone()),
            b: vec![0.0; geom.n_cells()],
        }
    }

    /// Add another system on the same addressing.
    pub fn add(&mut self, other: &FvMatrix) {
        each_entry(&mut self.a.diag, |i, x| *x += other.a.diag[i]);
        each_entry(&mut self.a.lower, |f, x| *x += other.a.lower[f]);
        each_entry(&mut self.a.upper, |f, x| *x += other.a.upper[f]);
        each_entry(&mut self.b, |i, x| *x += other.b[i]);
    }

    /// Multiply the whole system by a constant.
    pub fn scale(&mut self, s: f64) {
        self.a.diag.iter_mut().for_each(|x| *x *= s);
        self.a.lower.iter_mut().for_each(|x| *x *= s);
        self.a.upper.iter_mut().for_each(|x| *x *= s);
        self.b.iter_mut().for_each(|x| *x *= s);
    }

    /// Implicit under-relaxation with factor `alpha` about `x_old`.
    pub fn relax(&mut self, alpha: f64, x_old: &[f64]) {
        self.a.relax(alpha, x_old, &mut self.b);
    }

    /// Residual vector `b - A x`.
    pub fn residual(&self, x: &[f64]) -> Vec<f64> {
        let mut r = vec![0.0; x.len()];
        self.a.matvec(x, &mut r);
        each_entry(&mut r, |i, r| *r = self.b[i] - *r);
        r
    }

    /// Solve in place. Symmetric systems use CG with DIC; others BiCGStab
    /// with ILU(0).
    #[track_caller]
    pub fn solve(&self, x: &mut [f64], ctl: &SolveControl) -> SolveStats {
        let t = std::time::Instant::now();
        if self.a.is_symmetric() {
            let p = Ic0::new(&self.a);
            eprintln!("T13 setup ic0 {:.5}", t.elapsed().as_secs_f64());
            cg(&self.a, &self.b, x, &p, ctl)
        } else {
            let csr = self.a.to_csr();
            let p = Ilu0::new(&csr);
            eprintln!("T13 setup ilu0 {:.5}", t.elapsed().as_secs_f64());
            bicgstab(&csr, &self.b, x, &p, ctl)
        }
    }

    /// Solve a symmetric positive definite system with CG preconditioned by
    /// one aggregation-AMG V-cycle (built from the current coefficients).
    pub fn solve_amg(&self, x: &mut [f64], ctl: &SolveControl) -> SolveStats {
        self.solve_amg_with(x, ctl, AmgSettings::default())
    }

    /// [`FvMatrix::solve_amg`] with the given AMG settings (ADR 0743: the pressure solve passes
    /// `LinearOptions::amg_settings`, which can ask for the coarsest-solve order of before that ADR).
    pub fn solve_amg_with(&self, x: &mut [f64], ctl: &SolveControl, settings: AmgSettings) -> SolveStats {
        let amg = Amg::new(&self.a.to_csr(), settings);
        cg(&self.a, &self.b, x, &amg, ctl)
    }
}
