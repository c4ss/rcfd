//! When the pressure-lag estimate of ADR 0073 is made again after its first step (F-1273, ADR 1316).
//!
//! With one pressure corrector a lagged pressure error is multiplied per outer iteration by at most the largest lag number
//! `D = lambda_d dt/c0` of a cell, `lambda_d` the momentum diagonal per volume without its time term (ADR 1311, ADR 1315). So
//! while no cell has `D` near 1 there is nothing to estimate, and after an estimate `rho` a new one is due when `D` of some
//! cell has grown by the factor that carries `rho` to about 1.2 (a little past 1: an error that grows by a fifth per step is
//! still small, and an estimate just short of 1 is spent for nothing). A repeated estimate starts from the last mode with a loose
//! tolerance of its pressure solves, and a budget bounds their number.

/// The settings of the repeated estimate (`PimpleSettings::lag_follow`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LagFollow {
    /// Cells with a smaller lag number ask for no estimate.
    pub threshold: f64,
    /// Smallest and largest growth of a cell's lag number since the last estimate that asks for the next one.
    pub growth: [f64; 2],
    /// Power iterations of a repeated estimate.
    pub iterations: usize,
    /// Relative tolerance of the pressure solves of a repeated estimate.
    pub tol_rel: f64,
    /// Repeated estimates allowed from the start.
    pub burst: usize,
    /// Steps after which one more is allowed.
    pub every: usize,
}

impl Default for LagFollow {
    /// The values registered in ADR 1316.
    fn default() -> Self {
        LagFollow {
            threshold: 0.8,
            growth: [1.1, 2.0],
            iterations: 6,
            tol_rel: 1e-3,
            burst: 5,
            every: 500,
        }
    }
}

/// What the last estimate of a run saw.
#[derive(Debug, Clone, Default)]
pub(crate) struct FollowState {
    /// Lag number of every cell at the last estimate (empty before the first).
    number: Vec<f64>,
    rho: f64,
    mode: Vec<f64>,
    step: usize,
    /// Step of the first look, and the repeated estimates since.
    first: usize,
    used: usize,
}

impl FollowState {
    /// Whether the step `step` with the lag numbers `d` and `n_outer` outer iterations needs a repeated estimate. A step taken
    /// again repeats its estimate, whose record went with the first try; a run set back to an earlier step starts afresh.
    pub(crate) fn due(&mut self, c: &LagFollow, step: usize, d: &[f64], n_outer: usize) -> bool {
        if step < self.step {
            *self = FollowState::default();
        }
        if self.first == 0 {
            self.first = step;
        }
        if step == self.step {
            return true;
        }
        if self.used >= c.burst + (step - self.first) / c.every.max(1) {
            return false;
        }
        if self.number.len() != d.len() {
            return d.iter().any(|&x| x >= c.threshold);
        }
        let f = (1.2 / self.rho.max(1e-12)).powf(1.0 / n_outer.max(1) as f64);
        let f = f.clamp(c.growth[0], c.growth[1]);
        d.iter()
            .zip(&self.number)
            .any(|(&x, &x0)| x >= c.threshold && x >= f * x0)
    }

    /// The start vector of a repeated estimate, the last mode; `None` before the first estimate.
    pub(crate) fn start(&self, n: usize) -> Option<Vec<f64>> {
        (n > 0 && self.mode.len() == n).then(|| self.mode.clone())
    }

    /// Keep an estimate; `repeated` counts it in the budget.
    pub(crate) fn keep(&mut self, step: usize, number: Vec<f64>, rho: f64, mode: Vec<f64>, repeated: bool) {
        if repeated && step > self.step {
            self.used += 1;
        }
        (self.step, self.number, self.rho, self.mode) = (step, number, rho, mode);
    }
}
