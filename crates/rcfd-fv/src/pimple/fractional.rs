//! Non-iterative fractional-step (projection) time advance for the transient solver (F-210, ADR 0037 D3).
//!
//! One momentum predictor and ONE pressure Poisson solve per step; no outer or corrector iterations.
//!
//! * `incremental = true` (pressure-correction form): the predictor carries `grad p^n`, the Poisson problem is for the
//!   increment `q` with homogeneous boundary conditions, `p^{n+1} = p^n + q`.
//! * `incremental = false` (Chorin form): the predictor carries no pressure, the Poisson problem is for `p^{n+1}` itself.
//! * `kim_moin = true`: the velocity condition of the intermediate field is `u_b + dt (grad q)_tangential` with the
//!   unknown `q` lagged by one step (incremental: the previous increment; Chorin: `p^n`), after Kim and Moin (1985).
//!
//! The face flux of the intermediate field is the collocated form `interp(u*).S + dt (interp(grad p^n).S - snGrad(p^n)|S|)`
//! (the pressure force carried by the cell velocity is replaced by the compact face gradient; incremental form only).
//! Its steady face defect is `dt R(p)`, so a steady state depends on the step; with the opt-in
//! `PimpleSettings::fractional_step_consistent` (ADR 0356) the internal faces take `Gamma R(p^n) + (Gamma / dt) K` with the
//! harmonic face value `Gamma` of `V / a_P` and the carried old defects `K`, and a steady state does not depend on the step.
//! With `PimpleSettings::coupled_ddt_correction` as well (F-757, ADR 0687) the coupled faces take the same form with the
//! partner cell in the place of the neighbour; `PimpleSettings::fractional_periodic_implicit` makes the periodic partner of
//! the predictor implicit (ADR 0046 D1).
//!
//! With `PimpleSettings::fractional_body_force` (F-771, ADR 0691; incremental form only) the step reads
//! `PimpleSolver::body_force` as the PISO step does: the walls' pressure gradient that balances it, the predictor's cell
//! term, and the balanced-force face term `c_f (b_f . S - B_f . S)` next to each face's pressure term (same coefficient
//! `c_f`, `B_f` the cell values interpolated as the pressure gradient is), so that a discrete potential force with
//! `p = Phi` gives a zero intermediate flux.
//! Child module of `pimple`: it reads the private history of the solver.

use super::{coupled_ddt_defect, ddt_history_weights, PeriodicLinks, PimpleSolver, StepInfo};
use crate::convection::{convection, face_flux};
use crate::ddt::{add_ddt, max_courant};
use crate::diffusion::{laplacian, uniform_gamma};
use crate::gradient::{green_gauss, least_squares};
use crate::pressure::{
    apply_body_force_wall_gradient, boundary_hby_a, boundary_values_pbc, corrected_flux, divergence, pressure_bc,
    solve_pressure, PressureBc, PressureControls,
};
use crate::simple::{normalised_residual, BodyForce};
use crate::FvGeometry;
use rcfd_core::vec3::{self, Vec3};

/// Options of the fractional-step advance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FractionalSettings {
    /// Pressure-increment form (true) or Chorin's form with the full pressure in the projection (false).
    pub incremental: bool,
    /// Kim-Moin boundary treatment of the intermediate velocity (false: plain physical velocity).
    pub kim_moin: bool,
}

impl Default for FractionalSettings {
    fn default() -> Self {
        FractionalSettings {
            incremental: true,
            kim_moin: true,
        }
    }
}

/// F-757 (ADR 0687): the pair-harmonic face value `1 / (w / gamma_r + (1 - w) / gamma_c)` on the coupled faces
/// (`w = dn_g / (dn_f + dn_g)`, `gamma` the boundary faces' owner values of `harmonic_face`), the internal faces' value with
/// the partner cell in the place of the neighbour.
fn coupled_harmonic(geom: &FvGeometry, bc: &PressureBc, gamma: &[f64]) -> Vec<f64> {
    let mut out = gamma.to_vec();
    for (i, cp) in bc.coupled.iter().enumerate() {
        if let Some(g) = *cp {
            let f = geom.n_internal + i;
            let (dp, dq) = (geom.dn[i], geom.dn[g - geom.n_internal]);
            let w = dq / (dp + dq);
            out[f] = 1.0 / (w / gamma[f] + (1.0 - w) / gamma[g]);
        }
    }
    out
}

/// Pressure conditions of the increment: the real ones with the explicit parts removed (homogeneous Dirichlet where the
/// pressure is fixed, zero gradient where the normal velocity is prescribed); coupled faces unchanged.
fn homogeneous(bc: &PressureBc) -> PressureBc {
    let mut out = bc.clone();
    for (c, cp) in out.coeffs.iter_mut().zip(&bc.coupled) {
        if cp.is_none() {
            c.b = 0.0;
            c.d = 0.0;
        }
    }
    out
}

impl PimpleSolver {
    /// The carried old-level face defects `c1 (phi^n - interp(u^n) . S) - c2 (phi^{n-1} - interp(u^{n-1}) . S)` of the internal
    /// faces (ADR 0356 D2; the same expression as the transient Rhie-Chow carry-over of the PISO step).
    fn carried_defect(&self, c1: f64, c2: f64) -> Vec<f64> {
        let g = &self.geom;
        let (n, n_int) = (g.n_cells(), g.n_internal);
        let zero_b = vec![[0.0; 3]; g.mesh.n_boundary_faces()];
        let uold: Vec<Vec3> = (0..n).map(|c| [0, 1, 2].map(|k| self.hist_u[k].old[c])).collect();
        let fo = face_flux(g, &uold, &zero_b);
        let mut d: Vec<f64> = (0..n_int).map(|f| c1 * (self.phi_hist.old[f] - fo[f])).collect();
        if c2 != 0.0 {
            let older: Vec<Vec3> = (0..n)
                .map(|c| [0, 1, 2].map(|k| self.hist_u[k].older.as_ref().map_or(self.hist_u[k].old[c], |o| o[c])))
                .collect();
            let fol = face_flux(g, &older, &zero_b);
            let phi_older = self.phi_hist.older.as_ref().unwrap_or(&self.phi_hist.old);
            for f in 0..n_int {
                d[f] -= c2 * (phi_older[f] - fol[f]);
            }
        }
        d
    }

    /// One non-iterative fractional step of size `dt` (see the module documentation).
    pub(crate) fn step_fractional(&mut self, dt: f64) -> StepInfo {
        let fs = self.settings.fractional.unwrap_or_default();
        let g = self.geom.clone();
        let mesh = &g.mesh;
        let n = g.n_cells();
        let n_int = g.n_internal;
        let vol = mesh.cell_volumes().to_vec();
        let sf = mesh.face_area_vectors();
        let s = self.settings.clone();
        self.step_no += 1;
        if self.fs_q.len() != n {
            self.fs_q = vec![0.0; n];
        }
        let gamma_nu = match &self.nu_face {
            Some(v) => v.clone(),
            None => uniform_gamma(&g, s.nu),
        };
        let (c1, c2) = ddt_history_weights(&s.time_scheme, &self.hist_u[0], dt);
        // the pressure acts over the effective step dt/c0 (c0 = 1 for Euler, 3/2 for constant-step BDF2)
        let dte = dt / (c1 - c2);

        // F-771 (ADR 0691, opt-in): the body force of the step
        if s.fractional_body_force {
            assert!(fs.incremental, "fractional_body_force: incremental form only");
        }
        let body: Option<BodyForce> = if s.fractional_body_force {
            self.body_force.clone()
        } else {
            None
        };

        // pressure at the old level
        let mut pbc = pressure_bc(&g, &self.u, &self.p);
        if let Some(bf) = &body {
            // the walls' pressure gradient that balances the body force (as the PISO step)
            apply_body_force_wall_gradient(&g, bf, &mut pbc);
        }
        let pbc_h = homogeneous(&pbc);
        let bvals_p = boundary_values_pbc(&g, &pbc, &self.p.values);
        let grad_p = green_gauss(&g, &self.p.values, &bvals_p, 0);
        // gradient of the lagged unknown for the boundary treatment
        let grad_shift: Vec<Vec3> = if fs.incremental {
            let bq = boundary_values_pbc(&g, &pbc_h, &self.fs_q);
            green_gauss(&g, &self.fs_q, &bq, 0)
        } else {
            grad_p.clone()
        };
        let own = mesh.owner();
        // ADR 0356 (opt-in, incremental form only): the intermediate flux with the carried face defect
        let sc = s.fractional_step_consistent && fs.incremental;
        let mut a_p = if sc { vec![0.0; n] } else { Vec::new() };

        // ---- momentum predictor -------------------------------------------
        let u_old: Vec<Vec3> = self.u.values.clone();
        let extrap = if c2 != 0.0 { Some(c1 - 1.0) } else { None };
        let phi_conv: Vec<f64> = match (extrap, &self.phi_hist.older) {
            (Some(r), Some(older)) => (0..self.phi.len())
                .map(|f| (1.0 + r) * self.phi_hist.old[f] - r * older[f])
                .collect(),
            _ => self.phi.clone(),
        };
        let ub_phys = self.u.boundary_values(&g);
        // boundary coefficients with the extrapolated cell velocity (only the coupled faces use them)
        let bc_extrapolated: Vec<Vec<crate::bc::FaceCoeffs>> = match extrap {
            Some(r) if g.coupled_face.iter().any(|&c| c) => {
                let mut ue = self.u.clone();
                for c in 0..n {
                    for j in 0..3 {
                        let older = self.hist_u[j].older.as_ref().map_or(self.hist_u[j].old[c], |v| v[c]);
                        ue.values[c][j] = (1.0 + r) * self.hist_u[j].old[c] - r * older;
                    }
                }
                (0..3).map(|k| ue.boundary_coeffs(&g, k)).collect()
            }
            _ => Vec::new(),
        };
        // F-1380 (ADR 1471, opt-in): the central correction in the matrix
        let share = s.central_share();
        let linked = match (share != 0.0, s.fractional_periodic_implicit) {
            (true, true) => self.linked_faces(false),
            (true, false) => vec![false; mesh.n_boundary_faces()],
            _ => Vec::new(),
        };
        let mut res_u: f64 = 0.0;
        for k in 0..3 {
            if !g.active[k] {
                continue;
            }
            let cells: Vec<f64> = u_old.iter().map(|v| v[k]).collect();
            let mut bc = self.u.boundary_coeffs(&g, k);
            if s.rounded_symmetry {
                crate::bc::round_fixed_values(&mut bc);
            }
            if extrap.is_some() && !bc_extrapolated.is_empty() {
                // BDF2: the partner value of the periodic faces is extrapolated like the convected velocity (ADR 0043 D1),
                // otherwise the explicit coupling across the periodic faces is only first order in time
                for (i, c) in bc.iter_mut().enumerate() {
                    if g.coupled_face[i] {
                        c.b = bc_extrapolated[k][i].b;
                        c.d = bc_extrapolated[k][i].d;
                    }
                }
            }
            if fs.kim_moin {
                for (i, c) in bc.iter_mut().enumerate() {
                    let f = n_int + i;
                    if c.a.abs() < 1e-12 && pbc.coupled[i].is_none() && !g.empty[f] {
                        let nrm = g.normal(f);
                        let gr = grad_shift[own[f]];
                        let gn = vec3::dot(gr, nrm);
                        let tang = gr[k] - gn * nrm[k];
                        c.b += dte * tang;
                        c.d += dte * tang / g.dn[i];
                    }
                }
            }
            let bv: Vec<f64> = ub_phys.iter().map(|v| v[k]).collect();
            let conv_cells: Vec<f64> = match (extrap, &self.hist_u[k].older) {
                (Some(r), Some(older)) => (0..n)
                    .map(|c| (1.0 + r) * self.hist_u[k].old[c] - r * older[c])
                    .collect(),
                _ => cells.clone(),
            };
            let grad = if s.convection.needs_gradient() || s.non_orth_correctors > 0 {
                Some(least_squares(&g, &conv_cells, &bv))
            } else {
                None
            };
            // F-1777: the same for the whole vector, which a turned periodic side mixes
            let convected = |c: usize| match (extrap, &self.hist_u[k].older) {
                (Some(r), Some(_)) => [0, 1, 2].map(|j| {
                    let h = &self.hist_u[j];
                    (1.0 + r) * h.old[c] - r * h.older.as_ref().map_or(h.old[c], |o| o[c])
                }),
                _ => u_old[c],
            };
            let turned = crate::gradient::turned_component(&g, convected, k);
            let wide = crate::gradient::point_neighbour_gradient(&g, s.convection, &conv_cells, &bv, &turned);
            let mut m = convection(
                &g,
                &phi_conv,
                &conv_cells,
                &bc,
                s.convection,
                wide.as_deref().or(grad.as_deref()),
            );
            if share != 0.0 {
                crate::convection::central_into_matrix(&g, &phi_conv, &conv_cells, &bc, share, &linked, &mut m);
            }
            m.add(&laplacian(&g, &gamma_nu, &bc, grad.as_deref()));
            if s.wall_cell_offset && grad.is_none() {
                crate::wall_offset::add_to_rhs(&g, &gamma_nu, &bc, &conv_cells, &bv, &mut m.b);
            }
            // F-757 (ADR 0687, opt-in): the periodic partner implicit (ADR 0046 D1); the lagged partner values the assembly
            // used are `conv_cells` (the extrapolated ones under BDF2, `bc_extrapolated`)
            let lk = s
                .fractional_periodic_implicit
                .then(|| PeriodicLinks::build(&g, &self.u, &phi_conv, &gamma_nu, &bc, share));
            if let Some(lk) = &lk {
                lk.fix_rhs(&mut m, &conv_cells);
            }
            let m = add_ddt(s.time_scheme, m, &vol, dt, &self.hist_u[k]);
            let mut sys = m;
            if fs.incremental {
                for c in 0..n {
                    sys.b[c] -= vol[c] * grad_p[c][k];
                }
            }
            if let Some(bf) = &body {
                // F-771 (ADR 0691): the predictor's cell term
                for c in 0..n {
                    sys.b[c] += vol[c] * bf.cell[c][k];
                }
            }
            if sc {
                for (a, d) in a_p.iter_mut().zip(&sys.a.diag) {
                    *a += d;
                }
            }
            let mut x = cells;
            match &lk {
                Some(lk) => {
                    if let Some(r) = lk.solve(&sys, &mut x, &s.momentum_solver, true) {
                        res_u = res_u.max(r);
                    }
                }
                None => {
                    res_u = res_u.max(normalised_residual(&sys, &x));
                    sys.solve(&mut x, &s.momentum_solver);
                }
            }
            for c in 0..n {
                self.u.values[c][k] = x[c];
            }
        }

        // ---- intermediate flux ---------------------------------------------
        let ustar = self.u.values.clone();
        let hb = boundary_hby_a(&g, &pbc, &ub_phys, &ustar);
        let mut phi_star = face_flux(&g, &ustar, &hb);
        // ADR 0356 D2: Gamma = harmonic face value of V / a_P, K = c1 d^n - c2 d^{n-1} on internal faces
        let (gamma_sc, carried) = if sc {
            let n_active = g.active.iter().filter(|&&a| a).count() as f64;
            let r_au: Vec<f64> = (0..n).map(|c| vol[c] / (a_p[c] / n_active)).collect();
            (
                super::face_consistent::harmonic_face(&g, &r_au),
                self.carried_defect(c1, c2),
            )
        } else {
            (Vec::new(), Vec::new())
        };
        // F-757 (ADR 0687, opt-in): the coupled faces' pair-harmonic Gamma and old-level defect D (index f - n_int)
        let coupled_sc: Option<(Vec<f64>, Vec<f64>)> = (sc && s.coupled_ddt_correction).then(|| {
            let mut d = vec![0.0; mesh.n_boundary_faces()];
            for (f, v) in coupled_ddt_defect(&g, &pbc, &self.hist_u, &self.phi_hist, c1, c2) {
                d[f - n_int] = v;
            }
            (coupled_harmonic(&g, &pbc, &gamma_sc), d)
        });
        if fs.incremental {
            let p = &self.p.values;
            let nei = mesh.neighbour();
            // F-771 (ADR 0691): the balanced-force face term `b_f . S - B_f . S` (zero without the opt-in or a body force),
            // `B_f = w b_o + (1 - w) b_x` the cell values interpolated with the weight `w` of the face's pressure gradient
            let body_face = |f: usize, w: f64, x: usize| -> f64 {
                match &body {
                    Some(bf) => {
                        let bfc = [0, 1, 2].map(|i| w * bf.cell[own[f]][i] + (1.0 - w) * bf.cell[x][i]);
                        bf.face[f] - vec3::dot(bfc, sf[f])
                    }
                    None => 0.0,
                }
            };
            for f in 0..mesh.n_faces() {
                if g.empty[f] {
                    continue;
                }
                if f < n_int {
                    let w = g.weights[f];
                    let gf = [0, 1, 2].map(|i| w * grad_p[own[f]][i] + (1.0 - w) * grad_p[nei[f]][i]);
                    if sc {
                        phi_star[f] += gamma_sc[f] * (vec3::dot(gf, sf[f]) - g.lap_coeff[f] * (p[nei[f]] - p[own[f]]))
                            + gamma_sc[f] / dt * carried[f];
                    } else {
                        phi_star[f] += dte * (vec3::dot(gf, sf[f]) - g.lap_coeff[f] * (p[nei[f]] - p[own[f]]));
                    }
                    if body.is_some() {
                        phi_star[f] += if sc { gamma_sc[f] } else { dte } * body_face(f, w, nei[f]);
                    }
                } else {
                    let i = f - n_int;
                    if let Some(gp) = pbc.coupled[i] {
                        let a = pbc.coeffs[i].a;
                        let gf = [0, 1, 2].map(|k| a * grad_p[own[f]][k] + (1.0 - a) * grad_p[own[gp]][k]);
                        let span = g.dn[i] + g.dn[gp - n_int];
                        let r = vec3::dot(gf, sf[f]) - vec3::norm(sf[f]) * (p[own[gp]] - p[own[f]]) / span;
                        match &coupled_sc {
                            Some((gc, d)) => phi_star[f] += gc[f] * r + gc[f] / dt * d[i],
                            None => phi_star[f] += dte * r,
                        }
                        if body.is_some() {
                            let cf = coupled_sc.as_ref().map_or(dte, |(gc, _)| gc[f]);
                            phi_star[f] += cf * body_face(f, a, own[gp]);
                        }
                    } else if !pbc.fixed_u[i] {
                        let co = &pbc.coeffs[i];
                        phi_star[f] +=
                            dte * (vec3::dot(grad_p[own[f]], sf[f]) - vec3::norm(sf[f]) * co.gradient(p[own[f]]));
                        if body.is_some() {
                            phi_star[f] += dte * body_face(f, 1.0, own[f]);
                        }
                    }
                }
            }
        }

        // ---- the one Poisson solve and the projection ------------------------
        let gamma_p = vec![dte; mesh.n_faces()];
        let (bc_q, p_ref) = if fs.incremental {
            (&pbc_h, (s.p_ref.0, 0.0))
        } else {
            (&pbc, s.p_ref)
        };
        let controls = PressureControls {
            p_ref,
            non_orth_correctors: s.non_orth_correctors,
            solver: s.pressure_solver,
            amg: s.amg_pressure,
            linear: s.linear,
        };
        let mut q = if fs.incremental {
            vec![0.0; n]
        } else {
            self.p.values.clone()
        };
        let (res_p, p_iters) = solve_pressure(&g, &gamma_p, bc_q, &phi_star, &mut q, &controls);
        self.pressure_ends = crate::pressure::last_end().into_iter().collect();
        self.phi = corrected_flux(&g, &gamma_p, bc_q, &phi_star, &q, &ub_phys, s.non_orth_correctors > 0);
        let bq = boundary_values_pbc(&g, bc_q, &q);
        let grad_q = green_gauss(&g, &q, &bq, 0);
        for c in 0..n {
            for k in 0..3 {
                if g.active[k] {
                    self.u.values[c][k] = ustar[c][k] - dte * grad_q[c][k];
                }
            }
        }
        if fs.incremental {
            for c in 0..n {
                self.p.values[c] += q[c];
            }
            self.fs_q = q;
        } else {
            self.p.values = q.clone();
            self.fs_q = q;
        }

        // ---- finish the step -------------------------------------------------
        let courant = max_courant(&g, &self.phi, dt);
        if let Some(info) = self.guard_end(dt, courant, (res_u, res_p, p_iters)) {
            return info;
        }
        for k in 0..3 {
            let new: Vec<f64> = self.u.values.iter().map(|v| v[k]).collect();
            self.hist_u[k].push(new, dt);
        }
        self.phi_hist.push(self.phi.clone(), dt);
        self.time += dt;
        let cont = divergence(&g, &self.phi).iter().fold(0.0f64, |a, &b| a.max(b.abs()));
        let area_scale = sf.iter().map(|s| vec3::norm(*s)).fold(0.0, f64::max);
        let info = StepInfo {
            step: self.step_no,
            time: self.time,
            dt,
            courant,
            continuity: cont / area_scale.max(1e-300),
            res_u,
            res_p,
            p_iters,
        };
        self.history.push(info);
        info
    }
}
