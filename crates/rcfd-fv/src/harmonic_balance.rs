//! Harmonic balance (time-spectral) operators, the phase shift between blade passages and a Fourier phase-lag store
//! (F-138, ADR 1112). Nothing in the crate calls this module: it is reached only by a call of its public items.
//!
//! A flow periodic in time with the angular frequency `omega` is held at `N = 2K + 1` equally spaced time levels of one
//! period, `K` the number of harmonics (Gopinath and Jameson, AIAA Paper 2005-1220, Eq. (4)). The time derivative at the
//! levels is the matrix `D` of [`HarmonicBalance::derivative_matrix`], the signal advanced in phase is the matrix `S` of
//! [`HarmonicBalance::shift_matrix`]; both are derived in ADR 1112 (D2, D3). [`FourierPhaseLag`] is the same phase shift
//! for a march in time: the Fourier coefficients of a passage boundary are stored and the boundary values regenerated
//! from them with the lag of the interblade phase angle (the shape-correction method of He, as described by Srivastava
//! et al., ASME Paper 99-GT-19; ADR 1112 D5).

use std::f64::consts::PI;

/// The time levels of one period and the operators on them.
#[derive(Debug, Clone, PartialEq)]
pub struct HarmonicBalance {
    harmonics: usize,
    omega: f64,
}

/// What [`HarmonicBalance::solve_pseudo_time`] returns.
#[derive(Debug, Clone, PartialEq)]
pub struct HbSolution {
    /// The unknowns at each time level.
    pub levels: Vec<Vec<f64>>,
    /// Pseudo-time steps taken.
    pub iterations: usize,
    /// Largest absolute entry of `D U + R(U)` at the end.
    pub residual: f64,
}

/// Fourier coefficients of one periodic signal: `a[0]` the mean, `a[k]` and `b[k]` the cosine and sine parts of
/// harmonic `k` (`b[0]` is zero).
#[derive(Debug, Clone, PartialEq)]
pub struct Coefficients {
    /// The mean and the cosine parts.
    pub a: Vec<f64>,
    /// The sine parts; `b[0]` is zero.
    pub b: Vec<f64>,
}

impl HarmonicBalance {
    /// `harmonics >= 1` harmonics of the angular frequency `omega > 0`.
    pub fn new(harmonics: usize, omega: f64) -> Result<Self, String> {
        if harmonics == 0 {
            return Err("harmonic balance: at least one harmonic is needed".into());
        }
        if !(omega.is_finite() && omega > 0.0) {
            return Err(format!(
                "harmonic balance: the angular frequency must be positive and finite, got {omega}"
            ));
        }
        Ok(Self { harmonics, omega })
    }

    /// The number of harmonics `K`.
    pub fn harmonics(&self) -> usize {
        self.harmonics
    }

    /// The angular frequency.
    pub fn omega(&self) -> f64 {
        self.omega
    }

    /// The period `2 pi / omega`.
    pub fn period(&self) -> f64 {
        2.0 * PI / self.omega
    }

    /// The number of time levels, `2 harmonics + 1`.
    pub fn levels(&self) -> usize {
        2 * self.harmonics + 1
    }

    /// The level times `t_n = n T / N`.
    pub fn times(&self) -> Vec<f64> {
        let n = self.levels();
        (0..n).map(|i| i as f64 * self.period() / n as f64).collect()
    }

    /// `D[n][j] = -(2 omega / N) sum_k k sin(2 pi k (n - j) / N)`: the time derivative at level `n` of the signal with
    /// the values `w[j]` at the levels, exact for harmonics up to `K`.
    pub fn derivative_matrix(&self) -> Vec<Vec<f64>> {
        let n = self.levels();
        let mut d = vec![vec![0.0; n]; n];
        for (i, row) in d.iter_mut().enumerate() {
            for (j, v) in row.iter_mut().enumerate() {
                let theta = 2.0 * PI * (i as f64 - j as f64) / n as f64;
                let sum: f64 = (1..=self.harmonics).map(|k| k as f64 * (k as f64 * theta).sin()).sum();
                *v = -2.0 * self.omega / n as f64 * sum;
            }
        }
        d
    }

    /// `S[n][j] = (1/N) (1 + 2 sum_k cos(k (2 pi (n - j) / N + sigma)))`: level `n` of the signal with each harmonic `k`
    /// advanced in phase by `k sigma`, which is the signal at `t_n + sigma / omega`.
    pub fn shift_matrix(&self, sigma: f64) -> Vec<Vec<f64>> {
        let n = self.levels();
        let mut s = vec![vec![0.0; n]; n];
        for (i, row) in s.iter_mut().enumerate() {
            for (j, v) in row.iter_mut().enumerate() {
                let theta = 2.0 * PI * (i as f64 - j as f64) / n as f64;
                let sum: f64 = (1..=self.harmonics).map(|k| (k as f64 * (theta + sigma)).cos()).sum();
                *v = (1.0 + 2.0 * sum) / n as f64;
            }
        }
        s
    }

    /// The Fourier coefficients of the signal with the values `w` at the levels.
    pub fn coefficients(&self, w: &[f64]) -> Result<Coefficients, String> {
        let n = self.levels();
        if w.len() != n {
            return Err(format!(
                "harmonic balance: {} values given for {n} time levels",
                w.len()
            ));
        }
        let times = self.times();
        let mut a = vec![0.0; self.harmonics + 1];
        let mut b = vec![0.0; self.harmonics + 1];
        a[0] = w.iter().sum::<f64>() / n as f64;
        for k in 1..=self.harmonics {
            let phase = |t: f64| k as f64 * self.omega * t;
            a[k] = 2.0 / n as f64 * w.iter().zip(&times).map(|(v, &t)| v * phase(t).cos()).sum::<f64>();
            b[k] = 2.0 / n as f64 * w.iter().zip(&times).map(|(v, &t)| v * phase(t).sin()).sum::<f64>();
        }
        Ok(Coefficients { a, b })
    }

    /// The signal of the coefficients `c` at the time `t`.
    pub fn evaluate(&self, c: &Coefficients, t: f64) -> f64 {
        fourier_sum(&c.a, &c.b, self.omega * t)
    }

    /// Marches `dU/dtau = -(D U + R(U))` in pseudo-time by classical Runge-Kutta with the fixed step `dtau` until the
    /// largest absolute entry of `D U + R(U)` is at most `tolerance`. `u0` holds one vector of unknowns per time level;
    /// `residual` returns `R` for all levels at once, so a boundary value may depend on every level.
    pub fn solve_pseudo_time<F>(
        &self,
        residual: F,
        u0: Vec<Vec<f64>>,
        dtau: f64,
        tolerance: f64,
        max_iterations: usize,
    ) -> Result<HbSolution, String>
    where
        F: Fn(&[Vec<f64>]) -> Vec<Vec<f64>>,
    {
        let n = self.levels();
        if u0.len() != n {
            return Err(format!("harmonic balance: {} levels given, {n} needed", u0.len()));
        }
        let m = u0[0].len();
        if u0.iter().any(|l| l.len() != m) {
            return Err("harmonic balance: the levels differ in length".into());
        }
        let d = self.derivative_matrix();
        // D U + R(U), the residual of the harmonic balance equations
        let total = |u: &[Vec<f64>]| -> Vec<Vec<f64>> {
            let mut r = residual(u);
            for (i, ri) in r.iter_mut().enumerate() {
                for (j, uj) in u.iter().enumerate() {
                    let dij = d[i][j];
                    for (rv, uv) in ri.iter_mut().zip(uj) {
                        *rv += dij * uv;
                    }
                }
            }
            r
        };
        let advanced = |u: &[Vec<f64>], k: &[Vec<f64>], h: f64| -> Vec<Vec<f64>> {
            u.iter()
                .zip(k)
                .map(|(ul, kl)| ul.iter().zip(kl).map(|(a, b)| a - h * b).collect())
                .collect()
        };
        let mut u = u0;
        for iteration in 0..=max_iterations {
            let k1 = total(&u);
            let norm = k1.iter().flatten().fold(0.0_f64, |a, v| a.max(v.abs()));
            if !norm.is_finite() {
                return Err(format!(
                    "harmonic balance: the residual is not finite after {iteration} pseudo-time steps"
                ));
            }
            if norm <= tolerance {
                return Ok(HbSolution {
                    levels: u,
                    iterations: iteration,
                    residual: norm,
                });
            }
            if iteration == max_iterations {
                break;
            }
            let k2 = total(&advanced(&u, &k1, 0.5 * dtau));
            let k3 = total(&advanced(&u, &k2, 0.5 * dtau));
            let k4 = total(&advanced(&u, &k3, dtau));
            for (l, ul) in u.iter_mut().enumerate() {
                for (i, v) in ul.iter_mut().enumerate() {
                    *v -= dtau / 6.0 * (k1[l][i] + 2.0 * k2[l][i] + 2.0 * k3[l][i] + k4[l][i]);
                }
            }
        }
        Err(format!(
            "harmonic balance: not converged to {tolerance:e} in {max_iterations} pseudo-time steps"
        ))
    }
}

fn fourier_sum(a: &[f64], b: &[f64], phase: f64) -> f64 {
    let mut v = a[0];
    for k in 1..a.len() {
        v += a[k] * (k as f64 * phase).cos() + b[k] * (k as f64 * phase).sin();
    }
    v
}

/// The Fourier coefficients of the values on a passage boundary over one period, for a march in time: accumulated step
/// by step, put in use once per period, and read back at a time shifted by the interblade phase angle.
#[derive(Debug, Clone, PartialEq)]
pub struct FourierPhaseLag {
    harmonics: usize,
    omega: f64,
    /// per boundary value: the coefficients in use
    stored: Vec<Coefficients>,
    /// per boundary value: the sums of the period in progress
    sums: Vec<Coefficients>,
}

impl FourierPhaseLag {
    /// A store of `values` boundary values with `harmonics >= 1` harmonics of `omega > 0`; the coefficients start at zero.
    pub fn new(harmonics: usize, omega: f64, values: usize) -> Result<Self, String> {
        let hb = HarmonicBalance::new(harmonics, omega)?;
        let zero = Coefficients {
            a: vec![0.0; hb.harmonics + 1],
            b: vec![0.0; hb.harmonics + 1],
        };
        Ok(Self {
            harmonics,
            omega,
            stored: vec![zero.clone(); values],
            sums: vec![zero; values],
        })
    }

    /// Adds the boundary values `values` at the time `t`, which stand for the step `dt`, to the sums of the period.
    pub fn accumulate(&mut self, t: f64, dt: f64, values: &[f64]) -> Result<(), String> {
        if values.len() != self.sums.len() {
            return Err(format!(
                "phase-lag store: {} values given, {} held",
                values.len(),
                self.sums.len()
            ));
        }
        for (s, v) in self.sums.iter_mut().zip(values) {
            s.a[0] += v * dt;
            for k in 1..=self.harmonics {
                let phase = k as f64 * self.omega * t;
                s.a[k] += v * phase.cos() * dt;
                s.b[k] += v * phase.sin() * dt;
            }
        }
        Ok(())
    }

    /// Ends a period: the sums become the coefficients in use and are cleared.
    pub fn finish_period(&mut self) {
        let period = 2.0 * PI / self.omega;
        for (c, s) in self.stored.iter_mut().zip(self.sums.iter_mut()) {
            c.a[0] = s.a[0] / period;
            for k in 1..=self.harmonics {
                c.a[k] = 2.0 * s.a[k] / period;
                c.b[k] = 2.0 * s.b[k] / period;
            }
            s.a.fill(0.0);
            s.b.fill(0.0);
        }
    }

    /// Boundary value `i` of the stored signal at `t + sigma / omega`: each harmonic `k` advanced in phase by `k sigma`.
    pub fn value(&self, i: usize, t: f64, sigma: f64) -> f64 {
        fourier_sum(&self.stored[i].a, &self.stored[i].b, self.omega * t + sigma)
    }
}
