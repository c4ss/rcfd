//! Finite-volume matrix: an LDU matrix plus right-hand side, representing
//! the discretised system `A phi = b`.

use crate::geometry::FvGeometry;
use rcfd_linalg::vecops::each_entry;
use rcfd_linalg::{bicgstab, cg, Amg, AmgSettings, CsrMatrix, Ic0, Ilu0, LduMatrix, SolveControl, SolveStats};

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
    pub fn solve(&self, x: &mut [f64], ctl: &SolveControl) -> SolveStats {
        if self.a.is_symmetric() {
            cg(&self.a, &self.b, x, &Ic0::new(&self.a), ctl)
        } else {
            let csr = self.a.to_csr();
            bicgstab(&csr, &self.b, x, &Ilu0::new(&csr), ctl)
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
        let amg = hierarchy(&self.a.to_csr(), settings);
        cg(&self.a, &self.b, x, &amg, ctl)
    }
}

/// The multigrid of `a`. Unit tests can switch it to the one that also stores exact zeros, as before F-1813 (ADR 1869).
pub(crate) fn hierarchy(a: &CsrMatrix, settings: AmgSettings) -> Amg {
    #[cfg(not(test))]
    let build = Amg::new;
    #[cfg(test)]
    let build = twin::hierarchy;
    build(a, settings)
}

#[cfg(test)]
pub(crate) mod twin {
    use super::*;
    use std::cell::Cell;

    thread_local! {
        static WITH_ZEROS: Cell<bool> = const { Cell::new(false) };
        /// Operator complexity of the hierarchy built last, zero before the first.
        static COMPLEXITY: Cell<f64> = const { Cell::new(0.0) };
    }

    pub(super) fn hierarchy(a: &CsrMatrix, settings: AmgSettings) -> Amg {
        let amg = match WITH_ZEROS.get() {
            true => Amg::with_stored_zeros(a, settings),
            false => Amg::new(a, settings),
        };
        COMPLEXITY.set(amg.operator_complexity());
        amg
    }

    /// `run` without and with the stored zeros, which must fill the hierarchy for the comparison to mean something.
    pub(crate) fn both<T>(name: &str, run: impl Fn() -> T) -> [T; 2] {
        let one = |zeros: bool| {
            WITH_ZEROS.set(zeros);
            COMPLEXITY.set(0.0);
            let out = run();
            WITH_ZEROS.set(false);
            (out, COMPLEXITY.get())
        };
        let ((now, c_now), (before, c_before)) = (one(false), one(true));
        println!("{name} operator complexity {c_now:.2}, with the zeros {c_before:.2}");
        assert!(c_now > 0.0, "{name}: no multigrid was built");
        assert!(c_before >= 1.2 * c_now, "{name}: the case has no zeros to leave out");
        [now, before]
    }

    /// Coordinates of `n` cells from 0 to 1 that grow by `growth` from both ends.
    pub(crate) fn layers(n: i32, growth: f64) -> Vec<f64> {
        let mut y = vec![0.0];
        for j in 0..n {
            y.push(y[j as usize] + growth.powi(j.min(n - 1 - j)));
        }
        let height = y[n as usize];
        y.iter().map(|y| y / height).collect()
    }
}
