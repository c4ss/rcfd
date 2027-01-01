//! Moving-mesh step of the variable-density solver (F-1504, ADR 1663).
//!
//! The mesh moves between two time levels without a change of its topology. During the step `phi` is the mass flux through
//! the moving faces, `rho_f (u_f . S_f - m_f)` with the mesh flux `m_f = W_f/dt` of the swept volumes, and the old level
//! enters with the old volumes:
//!
//! ```text
//! (rho1 V1 - rho0 V0)/dt + sum_f phi_f = 0
//! energy: d(rho h0 V)/dt + sum_f phi_f h0_f = V0 (p1 - p0)/dt - sum_f (p_f - p_c) m_f + div(k grad T)
//! ```
//!
//! The old volumes come in by the old density scaled with `V0/V1`; the pressure term of the energy equation alone names
//! them. Without a moving step nothing here is entered.

use super::{mismatch, DensityMode, StepInfo, VarDensitySolver};
use crate::ale::MeshStep;
use crate::bc::FaceCoeffs;
use crate::convection::face_flux;
use crate::ddt::TimeScheme;
use crate::fvmatrix::FvMatrix;
use crate::geometry::FvGeometry;
use crate::pressure::{boundary_values_pbc, face_interpolate, impermeable, PressureBc, PressureControls};
use crate::uneven::{self, FalsePart, Shift, UnevenSteps};
use rcfd_core::vec3;
use rcfd_core::Result;
use std::sync::PoisonError;

/// Swept flux through a fixed face above which the mesh is said to push through it, over its area times the largest mesh speed.
const LEAK: f64 = 1e-6;

/// Data of the moving step in progress.
pub(super) struct MovingStep {
    /// Mesh flux of every face (positive out of the owner, zero on empty faces).
    pub(super) mesh_flux: Vec<f64>,
    /// Cell volumes at the start of the step.
    pub(super) vol_old: Vec<f64>,
    /// Old-level Rhie-Chow defect of the internal faces, scaled by `V0/V1`.
    pub(super) defect: Vec<f64>,
    /// `-n . a` of the walls that follow the mesh (index `f - n_internal`), `NaN` elsewhere.
    wall_dpdn: Vec<f64>,
    /// Boundary faces nothing goes through: the following walls, the slip planes and the walls at rest.
    sealed: Vec<bool>,
    /// The change of the old momentum in a step of another length (F-1655, ADR 1736); its defect is in `defect`.
    pub(super) shift: Option<Shift>,
}

impl MovingStep {
    /// Volume flux through the prescribed-velocity boundary face `i` (mesh face `f`) whose velocity gives `u . S = us`.
    pub(super) fn fixed_flux(&self, i: usize, f: usize, us: f64) -> f64 {
        let m = self.mesh_flux[f];
        if self.sealed[i] && m != 0.0 {
            0.0
        } else {
            us - m
        }
    }
}

impl VarDensitySolver {
    /// Advance one implicit Euler step of size `dt` while the mesh moves to `step` ([`crate::ale::move_mesh`] of the present
    /// geometry over the same `dt`). The velocity conditions of the walls that follow the mesh are set beforehand by
    /// [`crate::ale::set_follow_conditions`], whose result is `wall_dpdn` (empty = no such wall). Without gravity.
    /// On an error of the arguments the state is unchanged.
    pub fn advance_moving(&mut self, dt: f64, step: MeshStep, wall_dpdn: Vec<f64>) -> Result<StepInfo> {
        let refuse = |reason: &str| Err(mismatch("dynamic_mesh.enabled", reason));
        match &self.settings.transient {
            Some(tr) if tr.scheme == TimeScheme::ImplicitEuler => {}
            _ => return refuse("the variable-density solver moves its mesh with the implicit Euler time scheme only"),
        }
        if vec3::norm(self.settings.gravity) > 0.0 {
            return refuse("the variable-density solver has no gravity on a moving mesh");
        }
        if !(dt > 0.0 && dt.is_finite()) {
            return Err(mismatch("solver.dt", "the time step must be positive"));
        }
        let old = self.geom.clone();
        let new = step.geom;
        let mut mesh_flux = step.mesh_flux;
        let n_int = old.n_internal;
        let nb = old.mesh.n_boundary_faces();
        if new.n_cells() != old.n_cells()
            || new.n_internal != n_int
            || new.mesh.n_faces() != old.mesh.n_faces()
            || mesh_flux.len() != old.mesh.n_faces()
            || !(wall_dpdn.is_empty() || wall_dpdn.len() == nb)
        {
            return refuse("the moved mesh does not have the cells and faces of the present one");
        }
        for (f, m) in mesh_flux.iter_mut().enumerate() {
            if old.empty[f] {
                *m = 0.0;
            }
        }
        let mut wall_dpdn = if wall_dpdn.is_empty() {
            vec![f64::NAN; nb]
        } else {
            wall_dpdn
        };
        let sealed = self.sealed_faces(&new, &mesh_flux, &wall_dpdn)?;
        if let Some(closure) = &self.closure {
            let mut model = closure.lock().unwrap_or_else(PoisonError::into_inner);
            model.mesh_moves(&new, &mesh_flux)?;
        }

        if self.levels.is_empty() {
            let snap = self.snapshot();
            self.levels.push(snap);
        }
        let vol_old = old.mesh.cell_volumes().to_vec();
        let ratio: Vec<f64> = vol_old
            .iter()
            .zip(new.mesh.cell_volumes())
            .map(|(a, b)| a / b)
            .collect();
        // the part of the old mass flux that the interpolated old velocity does not give, relative like the flux itself
        let l = &self.levels[0];
        let fo = face_flux(&old, &l.u, &vec![[0.0; 3]; nb]);
        let rf = face_interpolate(&old, &l.rho);
        let (own, nei) = (new.mesh.owner(), new.mesh.neighbour());
        let mut defect: Vec<f64> = (0..n_int)
            .map(|f| {
                let w = new.weights[f];
                let m_old = self.mesh_flux.get(f).copied().unwrap_or(0.0);
                (w * ratio[own[f]] + (1.0 - w) * ratio[nei[f]]) * (l.phi[f] - rf[f] * (fo[f] - m_old))
            })
            .collect();
        let shift = self.retime(dt, &new, &mesh_flux, &mut wall_dpdn);
        if let Some(q) = &shift {
            for (d, q) in defect.iter_mut().zip(&q.defect) {
                *d += q;
            }
        }
        // every other term of the old level holds `V1 rho_old`: this makes it `V0 rho_old`
        for (r, v) in self.levels[0].rho.iter_mut().zip(&ratio) {
            *r *= v;
        }
        for s in self.without_level(&self.effective_pbc()) {
            // first guess: the same mass in the new volume at the old temperature
            let mine: Vec<bool> = (0..old.n_cells()).map(|c| self.space_of(c) == s).collect();
            let total = |v: &[f64]| v.iter().zip(&mine).filter(|(_, m)| **m).map(|(v, _)| v).sum::<f64>();
            let r = total(&vol_old) / total(new.mesh.cell_volumes());
            self.set_level(s, self.level(s) * r);
            let scale = |q: &mut [f64]| {
                let q = q.iter_mut().zip(&mine).filter(|(_, m)| **m);
                q.for_each(|(x, _)| *x *= r);
            };
            scale(&mut self.rho);
            if self.settings.mode == DensityMode::Compressible {
                scale(&mut self.p.values);
            }
        }
        if self.closure.is_some() {
            // ADR 1774 amendment 5: the closure takes its first pass with this flux, which was relative to the old motion of the faces
            let rb = self.boundary_density(&self.effective_pbc(), &self.p.values);
            let rho_f = self.face_values(&self.rho, &rb);
            for (f, m) in mesh_flux.iter().enumerate() {
                let shift = self.mesh_flux.get(f).copied().unwrap_or(0.0) - m;
                if shift == 0.0 {
                    continue;
                }
                if f >= n_int && sealed[f - n_int] {
                    (self.phi[f], self.vflux[f]) = (0.0, 0.0);
                } else {
                    self.phi[f] += rho_f[f] * shift;
                    self.vflux[f] += shift;
                }
            }
        }
        self.geom = new;
        self.rec_inv = self.build_reconstruction();
        self.moving = Some(MovingStep {
            mesh_flux,
            vol_old,
            defect,
            wall_dpdn,
            sealed,
            shift,
        });
        let info = self.advance(dt);
        if let Some(closure) = &self.closure {
            closure.lock().unwrap_or_else(PoisonError::into_inner).mesh_stands();
        }
        self.wall_work = dt * self.wall_power();
        self.mesh_flux = self.moving.take().map(|m| m.mesh_flux).unwrap_or_default();
        info
    }

    /// What a moving step of another length than the one before does (F-1655, ADR 1736); [`UnevenSteps::Plain`] for a new solver.
    pub fn set_uneven_steps(&mut self, mode: UnevenSteps) {
        self.uneven.mode = mode;
    }

    /// The first step whose pressure at an accelerating wall has a false part above 1 percent, once ([`UnevenSteps::Plain`]).
    pub fn take_false_part(&mut self) -> Option<FalsePart> {
        self.uneven.told.take()
    }

    /// The change of the old momentum of the step `dt` onto `new`, with `wall_dpdn` changed to fit.
    fn retime(&mut self, dt: f64, new: &FvGeometry, mesh_flux: &[f64], wall_dpdn: &mut [f64]) -> Option<Shift> {
        let jump = self.uneven.begin(self.time, dt, new, mesh_flux, wall_dpdn)?;
        let pbc = self.effective_pbc();
        // where the pressure moves the density: `1/(rho c^2)` over the square of the step
        let stiff: Option<Vec<f64>> = (self.settings.mode == DensityMode::Compressible).then(|| {
            let cells = self.p.values.iter().zip(&self.t.values).zip(&self.rho);
            cells
                .map(|((&p, &t), rho)| 1.0 / (rho * (self.sound_speed_eos(p, t) * dt).powi(2)))
                .collect()
        });
        let ctl = PressureControls {
            p_ref: self.settings.p_ref,
            non_orth_correctors: 0,
            solver: self.settings.pressure_solver,
            amg: new.n_cells() > 2000,
            linear: Default::default(),
        };
        Some(uneven::solve(
            new,
            &pbc,
            &jump,
            Some((&self.rho, stiff.as_deref())),
            &ctl,
        ))
    }

    /// The boundary faces nothing goes through; an error names the patch of a fixed face that the mesh pushes through.
    fn sealed_faces(&self, new: &FvGeometry, mesh_flux: &[f64], wall_dpdn: &[f64]) -> Result<Vec<bool>> {
        let n_int = new.n_internal;
        let sf = new.mesh.face_area_vectors();
        let speed = |f: usize| mesh_flux[f].abs() / vec3::norm(sf[f]).max(1e-300);
        let fastest = (0..mesh_flux.len())
            .filter(|&f| !new.empty[f])
            .map(speed)
            .fold(0.0, f64::max);
        let pbc = self.effective_pbc();
        let ub = self.u.boundary_values(new);
        // the velocity of a mass flow inlet is found in the step and is zero before the first one (ADR 1671 amendment 1)
        let given = self.set_flow_faces();
        let mut sealed: Vec<bool> = wall_dpdn.iter().map(|g| g.is_finite()).collect();
        for (pi, patch) in new.mesh.patches().iter().enumerate() {
            let slip = impermeable(self.u.bc(pi).type_name());
            let inlet = self.settings.inlets.iter().any(|i| i.patch == patch.name);
            for f in patch.faces() {
                let i = f - n_int;
                if new.empty[f] || sealed[i] || !(pbc.fixed_u[i] || inlet) {
                    continue;
                }
                if speed(f) > LEAK * fastest {
                    return Err(mismatch(
                        "dynamic_mesh.moving_patches",
                        format!(
                            "the mesh moves through patch '{}', whose velocity is prescribed: name the patch in moving_patches or \
                             follow_patches if it moves, in fixed_patches if it stays",
                            patch.name
                        ),
                    ));
                }
                let still = vec3::dot(ub[i], sf[f]) == 0.0 && given.get(i) != Some(&true);
                sealed[i] = pbc.fixed_u[i] && (slip || still);
            }
        }
        Ok(sealed)
    }

    /// Put the pressure gradient `-rho n . a` on the walls that follow the mesh.
    pub(super) fn add_wall_gradients(&self, pbc: &mut PressureBc) {
        let Some(mv) = &self.moving else { return };
        let g = &self.geom;
        for (i, a) in mv.wall_dpdn.iter().enumerate() {
            if a.is_finite() && pbc.fixed_u[i] && pbc.coupled[i].is_none() {
                let gradient = self.rho[g.mesh.owner()[g.n_internal + i]] * a;
                pbc.coeffs[i] = FaceCoeffs {
                    a: 1.0,
                    b: g.dn[i] * gradient,
                    c: 0.0,
                    d: gradient,
                };
            }
        }
    }

    /// Pressure of the boundary faces, with the gradient of the following walls.
    fn wall_pressure(&self) -> Vec<f64> {
        let mut pbc = self.effective_pbc();
        self.add_wall_gradients(&mut pbc);
        boundary_values_pbc(&self.geom, &pbc, &self.p.values)
    }

    /// `- sum_f (p_f - p_c) m_f` of the total-enthalpy equation: with `V0 dp/dt` this is `d(pV)/dt - sum_f p_f m_f`.
    pub(super) fn add_pressure_work(&self, m: &mut FvMatrix) {
        let Some(mv) = &self.moving else { return };
        let g = &self.geom;
        let p = &self.p.values;
        let pb = self.wall_pressure();
        let pf = face_interpolate(g, p);
        for f in 0..g.mesh.n_faces() {
            if g.empty[f] {
                continue;
            }
            let o = g.mesh.owner()[f];
            if f < g.n_internal {
                let n = g.mesh.neighbour()[f];
                m.b[o] -= (pf[f] - p[o]) * mv.mesh_flux[f];
                m.b[n] += (pf[f] - p[n]) * mv.mesh_flux[f];
            } else {
                m.b[o] -= (pb[f - g.n_internal] - p[o]) * mv.mesh_flux[f];
            }
        }
    }

    /// Power that the gas gives to the moving boundary, `sum_b p_b m_b` (W per unit depth of the mesh).
    fn wall_power(&self) -> f64 {
        let Some(mv) = &self.moving else { return 0.0 };
        let g = &self.geom;
        let pb: Vec<f64> = match self.settings.mode {
            DensityMode::Compressible => self.wall_pressure(),
            DensityMode::LowMach => {
                let own = &g.mesh.owner()[g.n_internal..];
                own.iter().map(|&c| self.level_at(c)).collect()
            }
        };
        pb.iter().zip(&mv.mesh_flux[g.n_internal..]).map(|(p, m)| p * m).sum()
    }
}
