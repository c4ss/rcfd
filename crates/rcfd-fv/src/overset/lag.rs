//! The pressure-lag estimate of ADR 0073 on the overset rows (F-1273, ADR 1316): the linearised step of
//! `OversetSolver::piso` with one pressure corrector on the frozen matrices of its last outer iteration, the errors of the
//! fringe cells interpolated from their donors and those of the hole cells zero.

use super::*;
use crate::pimple::LagWarning;

/// What the estimate needs of a step.
pub(super) struct Frozen {
    /// The momentum matrices of the last outer iteration, before the overset rows.
    pub(super) mats: Vec<Option<FvMatrix>>,
    pub(super) pbc: PressureBc,
    /// Lag number of every cell, zero where no equation is solved.
    pub(super) number: Vec<f64>,
    /// Not the estimate of `LagCheck::start`.
    pub(super) repeated: bool,
}

impl OversetSolver {
    /// Why the estimate cannot be made with the options that are on, if it cannot.
    pub(super) fn lag_refusal(&self) -> Option<&'static str> {
        self.settings.pressure_lag_check?;
        if self.corrections
            || self.fringe_flux != FringeFlux::PressureEquation
            || self.fixed_fringe_pressure.is_some()
            || self.settings.rhie_chow_step_consistent
        {
            return Some("overset: pressure_lag_check (ADR 1316) is not available with the geometry corrections, a prescribed fringe flux, the fixed fringe pressure or rhie_chow_step_consistent; switch pressure_lag_check off");
        }
        if self.settings.n_correctors != 1 {
            return Some("overset: pressure_lag_check (ADR 1316) looks at one pressure corrector only; switch pressure_lag_check off");
        }
        None
    }

    /// Whether step `step` makes an estimate, from the averaged momentum diagonal `a_p` of its last outer iteration: `None`, or
    /// the lag numbers and whether it is a repeated one.
    pub(super) fn lag_due(
        &mut self,
        step: usize,
        a_p: &[f64],
        vol: &[f64],
        dt_c0: f64,
        conn: &Connectivity,
    ) -> Option<(Vec<f64>, bool)> {
        let chk = self.settings.pressure_lag_check?;
        if !self.lag_warnings.is_empty() || step < chk.start.max(1) {
            return None;
        }
        let first = step == chk.start.max(1) || (chk.every > 0 && step % chk.every == 0);
        let follow = self.settings.lag_follow;
        if !first && follow.is_none() {
            return None;
        }
        let number: Vec<f64> = (0..vol.len())
            .map(|c| match conn.kind[c] {
                CellKind::Calculated => a_p[c] * dt_c0 / vol[c] - 1.0,
                _ => 0.0,
            })
            .collect();
        let n_outer = self.settings.n_outer;
        let again = !first && follow.is_some_and(|f| self.lag_follow.due(&f, step, &number, n_outer));
        (first || again).then_some((number, again))
    }

    /// The estimate of step `step` on `fr`; it is recorded in `lag_estimates` and, at 1 or more, in `lag_warnings`.
    pub(super) fn lag_estimate(&mut self, step: usize, dt: f64, fr: Frozen, conn: &Connectivity) {
        let chk = self.settings.pressure_lag_check.expect("asked for");
        let g = self.geom.clone();
        let (n, vol) = (g.n_cells(), g.mesh.cell_volumes());
        let mut pbc = fr.pbc;
        for c in pbc.coeffs.iter_mut() {
            c.b = 0.0;
            c.d = 0.0;
        }
        let mut s = self.settings.clone();
        s.p_ref.1 = 0.0;
        let mut iterations = chk.iterations.max(2);
        let mut start = None;
        if let (true, Some(f)) = (fr.repeated, s.lag_follow) {
            s.pressure_solver.tol_rel = f.tol_rel;
            s.pressure_solver.tol_abs = 0.0;
            start = self.lag_follow.start(n);
            if start.is_some() {
                iterations = f.iterations.max(2);
            }
        }
        let cc = g.mesh.cell_centres();
        let mut seed: u64 = 0x2545F4914F6CDD1D;
        let mut e = start.unwrap_or_else(|| {
            let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            for x in cc {
                for k in 0..3 {
                    (lo[k], hi[k]) = (lo[k].min(x[k]), hi[k].max(x[k]));
                }
            }
            let wave = |x: &Vec3| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let r = (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5;
                let smooth: f64 = (0..3)
                    .filter(|&k| g.active[k] && hi[k] > lo[k])
                    .map(|k| (std::f64::consts::PI * (x[k] - lo[k]) / (hi[k] - lo[k])).cos())
                    .product();
                smooth + 0.1 * r
            };
            cc.iter().map(wave).collect()
        });
        let calc: Vec<usize> = (0..n).filter(|&c| conn.kind[c] == CellKind::Calculated).collect();
        let normalise = |e: &mut [f64]| -> f64 {
            let nn = calc.iter().map(|&c| e[c] * e[c] * vol[c]).sum::<f64>().sqrt();
            if nn > 0.0 && nn.is_finite() {
                e.iter_mut().for_each(|x| *x /= nn);
            }
            nn
        };
        for (x, k) in e.iter_mut().zip(&conn.kind) {
            if *k == CellKind::Hole {
                *x = 0.0;
            }
        }
        normalise(&mut e);
        let gamma_b = self.hole_boundary(conn);
        // the pressure matrix of the relaxed outer iterations and that of the last one
        let mut systems: [Option<PressureSystem>; 2] = [None, None];
        let mut logs = Vec::with_capacity(iterations);
        for _ in 0..iterations {
            // a map that cannot be evaluated counts as growth without bound: the estimate never ends a run
            let nn = match self.lag_step(&g, &s, dt, &fr.mats, &pbc, conn, &gamma_b, &mut systems, &e) {
                Ok(next) => {
                    e = next;
                    normalise(&mut e)
                }
                Err(_) => f64::INFINITY,
            };
            logs.push(if nn.is_nan() { f64::INFINITY } else { nn.ln() });
            if !(nn.is_finite() && nn > 0.0) {
                break;
            }
        }
        let tail = &logs[logs.len() / 2..];
        let rho = (tail.iter().sum::<f64>() / tail.len() as f64).exp();
        let cell = (calc.iter().copied())
            .max_by(|&a, &b| e[a].abs().total_cmp(&e[b].abs()))
            .unwrap_or(0);
        self.lag_follow.keep(step, fr.number, rho, e, fr.repeated);
        let w = LagWarning { step, rho, cell };
        self.lag_estimates.push(w);
        if rho >= 1.0 {
            self.lag_warnings.push(w);
        }
    }

    /// The pressure error at the end of a step that starts with the pressure error `e` and no velocity error.
    #[allow(clippy::too_many_arguments)]
    fn lag_step(
        &self,
        g: &FvGeometry,
        s: &PimpleSettings,
        dt: f64,
        mats: &[Option<FvMatrix>],
        pbc: &PressureBc,
        conn: &Connectivity,
        gamma_b: &[(usize, f64)],
        systems: &mut [Option<PressureSystem>; 2],
        e: &[f64],
    ) -> Result<Vec<f64>, String> {
        let n = g.n_cells();
        let vol = g.mesh.cell_volumes();
        let n_active = g.active.iter().filter(|&&a| a).count() as f64;
        let zero_ub = vec![[0.0; 3]; g.mesh.n_boundary_faces()];
        let scale_u: Vec<f64> = vol.iter().map(|v| v / dt).collect();
        let zeros = vec![0.0; n];
        let mut p = e.to_vec();
        let mut u = vec![[0.0; 3]; n];
        for outer in 0..s.n_outer {
            let last = outer + 1 == s.n_outer;
            let (alpha_u, alpha_p) = if last { (1.0, 1.0) } else { (s.alpha_u, s.alpha_p) };
            let grad = green_gauss(g, &p, &boundary_values_pbc(g, pbc, &p), 0);
            let mut used: [Option<FvMatrix>; 3] = [None, None, None];
            let mut a_p = vec![0.0; n];
            for k in 0..3 {
                let Some(m0) = &mats[k] else { continue };
                let mut m = m0.clone();
                m.b.fill(0.0);
                let uk: Vec<f64> = u.iter().map(|v: &Vec3| v[k]).collect();
                if alpha_u < 1.0 {
                    m.relax(alpha_u, &uk);
                }
                let mut sys = m.clone();
                for c in 0..n {
                    sys.b[c] -= vol[c] * grad[c][k];
                }
                let (a, b) = overset_system(&sys, conn, &scale_u, &zeros);
                let mut x = uk;
                solve_csr(&a, &b, &mut x, &s.momentum_solver);
                for c in 0..n {
                    u[c][k] = x[c];
                    a_p[c] += m.a.diag[c] / n_active;
                }
                used[k] = Some(m);
            }
            let mut r_au: Vec<f64> = (0..n).map(|c| vol[c] / a_p[c]).collect();
            let diag_k = diagonals(&used);
            let split = crate::pimple::split_cells(s.component_diagonal, &diag_k, n);
            let mut hby_a = vec![[0.0; 3]; n];
            for (k, m) in used.iter().enumerate() {
                let Some(m) = m else { continue };
                let cells: Vec<f64> = u.iter().map(|v| v[k]).collect();
                let h = m.a.h_operator(&cells, &m.b);
                for c in 0..n {
                    hby_a[c][k] = if split[c] {
                        (h[c] + (a_p[c] - diag_k[k][c]) * cells[c]) / a_p[c]
                    } else {
                        h[c] / a_p[c]
                    };
                }
            }
            let calc = r_au.clone();
            for (c, st) in &conn.stencils {
                r_au[*c] = st.cells.iter().zip(&st.weights).map(|(&k, &w)| w * calc[k]).sum();
            }
            for c in 0..n {
                if conn.kind[c] == CellKind::Hole {
                    r_au[c] = dt;
                }
            }
            overset_vectors(conn, &mut hby_a);
            let gamma = face_interpolate(g, &r_au);
            let phi = face_flux(g, &hby_a, &boundary_hby_a(g, pbc, &zero_ub, &hby_a));
            let p_old = p.clone();
            let mut p_new = p.clone();
            self.overset_pressure(
                g,
                &gamma,
                pbc,
                &phi,
                &mut p_new,
                conn,
                gamma_b,
                &mut systems[usize::from(last)],
                s,
            )?;
            let grad = green_gauss(g, &p_new, &boundary_values_pbc(g, pbc, &p_new), 0);
            for c in 0..n {
                for k in 0..3 {
                    if g.active[k] {
                        u[c][k] = hby_a[c][k] - r_au[c] * grad[c][k];
                    }
                }
            }
            overset_vectors(conn, &mut u);
            for c in 0..n {
                p[c] = p_old[c] + alpha_p * (p_new[c] - p_old[c]);
            }
        }
        Ok(p)
    }
}

/// The fringe cells from their donors, zero in the hole cells.
fn overset_vectors(conn: &Connectivity, v: &mut [Vec3]) {
    let calc = v.to_vec();
    for (c, st) in &conn.stencils {
        v[*c] = [0, 1, 2].map(|d| st.cells.iter().zip(&st.weights).map(|(&k, &w)| w * calc[k][d]).sum());
    }
    for (x, k) in v.iter_mut().zip(&conn.kind) {
        if *k == CellKind::Hole {
            *x = [0.0; 3];
        }
    }
}
