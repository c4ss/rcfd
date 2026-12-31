//! Moving-mesh (ALE) step of the transient solver (F-063, ADR 0033 D2/D3).
//!
//! The mesh moves between two steps; the solver then advances one Euler step on the new geometry with the
//! mesh flux `m_f = W_f/dt` of the swept volumes (see `rcfd_mesh::motion`):
//!
//! ```text
//! (V1 u1 - V0 u0)/dt + sum_f (phi_f - m_f) u_f - diffusion = -V1 grad p,     sum_f phi_f = 0
//! ```
//!
//! The convection operator is assembled in conservative form, so the relative flux `phi - m` is simply handed to it;
//! the right-hand side of the transient term carries the old volume. Child module of `pimple`: it reads the private
//! solver history. Between two steps `replace_mesh` installs a mesh of another topology (a layer event, F-257, ADR 0213);
//! `step_sliding` takes a step onto a mesh with the same cells and other faces (a sliding interface, F-250, ADR 0216).

use super::{OuterHook, PimpleSolver, StepInfo};
use crate::convection::face_flux;
use crate::ddt::{History, TimeScheme};
use crate::fvmatrix::FvMatrix;
use crate::geometry::FvGeometry;
use crate::motion_mesh::restart::{array, find};
use crate::pressure::{boundary_hby_a, pressure_bc_with, PressureControls};
use crate::uneven::{self, FalsePart, Shift, UnevenSteps};
use rcfd_core::vec3::{self, Vec3};
use std::sync::Arc;

/// Data of one moving-mesh step, consumed by `PimpleSolver::step` while it is set.
#[derive(Debug, Clone)]
pub struct AleStep {
    /// Mesh flux `W_f/dt` of every face (positive out of the owner, zero on empty faces).
    pub mesh_flux: Vec<f64>,
    /// Cell volumes of the old mesh.
    pub vol_old: Vec<f64>,
    /// Old-level Rhie-Chow defect of the internal faces (computed with the old face areas, scaled by `V0/V1`).
    pub defect: Vec<f64>,
    /// Outward-normal pressure gradient prescribed on moving-wall faces (index `f - n_internal`, `NaN` = none): the
    /// fixed-flux condition `dp/dn = -n . a_wall`.
    pub wall_dpdn: Vec<f64>,
    /// Cell volumes at the old-old time of a three-level (BDF2) moving step (F-345, ADR 0379 D2); `None` on a two-level
    /// step, which takes [`fix_ddt`](Self::fix_ddt).
    pub vol_older: Option<Vec<f64>>,
    /// The change of the old momentum in a step of another length (F-1655, ADR 1736); its defect is in `defect`.
    pub(crate) shift: Option<Shift>,
}

/// What the next BDF2 moving step needs of the last one (F-345, ADR 0379 D5).
#[derive(Debug, Clone)]
pub(crate) struct AleHistory {
    /// Cell volumes at the start of the last step.
    vol: Vec<f64>,
    /// Mesh flux `W_f/dt` of the last step (as `move_mesh` gave it, empty faces zero).
    mesh_flux: Vec<f64>,
    /// Rhie-Chow defect `phi - (u)_f . S` of the internal faces at the start of the last step, on its geometry.
    defect: Vec<f64>,
    /// Size of the last step.
    dt: f64,
    /// Step count after the last step (the history is valid only for the step right after it).
    step_no: usize,
}

/// The old Rhie-Chow defects of the coupled faces that keep their place in a sliding step, the side seams of a sector (F-1284, ADR
/// 1350, `PimpleSettings::sliding_seam_ddt`).
#[derive(Debug, Clone, Default)]
pub(super) struct SeamDefect {
    /// Per start of a step (the solver's step count there) the defect of every seam face, patch by patch: that of the step in
    /// progress and that of the one before, so that a step may be taken again from the same start.
    levels: Vec<(usize, Vec<f64>)>,
    /// Of the step in progress: the faces and `c1 d0 - c2 d00`; empty between two steps.
    faces: Vec<(usize, f64)>,
}

impl SeamDefect {
    /// `(f, gamma_f D_f)` of every seam face of the step in progress; `None` when there is none.
    pub(super) fn term(&self, gamma: impl Fn() -> Vec<f64>) -> Option<Vec<(usize, f64)>> {
        (!self.faces.is_empty()).then(|| {
            let gamma = gamma();
            self.faces.iter().map(|&(f, d)| (f, gamma[f] * d)).collect()
        })
    }
}

impl AleStep {
    /// Relative flux `phi - m`.
    pub fn relative_flux(&self, phi: &[f64]) -> Vec<f64> {
        phi.iter().zip(&self.mesh_flux).map(|(p, m)| p - m).collect()
    }

    /// Replace the pressure condition of the fixed-flux moving-wall faces by the prescribed gradient.
    pub fn apply_wall_gradients(&self, pbc: &mut crate::pressure::PressureBc, dn: &[f64]) {
        for (i, g) in self.wall_dpdn.iter().enumerate() {
            if g.is_finite() && pbc.fixed_u[i] && pbc.coupled[i].is_none() {
                pbc.coeffs[i] = crate::bc::FaceCoeffs {
                    a: 1.0,
                    b: dn[i] * g,
                    c: 0.0,
                    d: *g,
                };
            }
        }
    }

    /// Balanced-force counterpart of [`apply_wall_gradients`](Self::apply_wall_gradients): the flux of a fixed-flux
    /// face is prescribed, so the Neumann term of the pressure equation is cancelled by adding it to `phiHbyA`
    /// (as for the body-force condition of the steady solver).
    pub fn add_wall_flux(
        &self,
        g: &FvGeometry,
        pbc: &crate::pressure::PressureBc,
        gamma_p: &[f64],
        phi_hby_a: &mut [f64],
    ) {
        let sf = g.mesh.face_area_vectors();
        for (i, d) in self.wall_dpdn.iter().enumerate() {
            if d.is_finite() && pbc.fixed_u[i] && pbc.coupled[i].is_none() {
                let f = g.n_internal + i;
                phi_hby_a[f] += gamma_p[f] * rcfd_core::vec3::norm(sf[f]) * d;
            }
        }
    }

    /// `add_ddt` used the new volume for the old level too; put the old volume back:
    /// `b += (V0 - V1)/dt u0`.
    pub fn fix_ddt(&self, m: &mut FvMatrix, vol_new: &[f64], u_old: &[f64], dt: f64) {
        for c in 0..u_old.len() {
            m.b[c] += (self.vol_old[c] - vol_new[c]) / dt * u_old[c];
        }
    }

    /// The three-level counterpart of [`fix_ddt`](Self::fix_ddt) (F-345, ADR 0379 D2): `add_ddt(Bdf2)` used the new volume
    /// for both old levels; put the old and the old-old volume back,
    /// `b += [(V0 - V1) c1 u0 - (V00 - V1) c2 u00] / dt`. Without `vol_older` it is `fix_ddt`.
    #[allow(clippy::too_many_arguments)]
    pub fn fix_ddt_bdf2(
        &self,
        m: &mut FvMatrix,
        vol_new: &[f64],
        u_old: &[f64],
        u_older: &[f64],
        c1: f64,
        c2: f64,
        dt: f64,
    ) {
        let Some(vol_older) = &self.vol_older else {
            return self.fix_ddt(m, vol_new, u_old, dt);
        };
        for c in 0..u_old.len() {
            let old_part = (self.vol_old[c] - vol_new[c]) * (c1 * u_old[c]);
            let older_part = (vol_older[c] - vol_new[c]) * (c2 * u_older[c]);
            m.b[c] += (old_part - older_part) / dt;
        }
    }
}

impl PimpleSolver {
    /// Choose the time scheme of the moving-mesh step (F-345, ADR 0379 D1). `TimeScheme::Bdf2` sets `settings.time_scheme`
    /// and opts in to the three-level moving step of `step_ale` / `step_ale_with_walls`: the mesh flux
    /// `(c0 W^{n+1} - c2 W^n) / dt` of the swept volumes of the last two steps (the geometric conservation law of BDF2), the
    /// old and the old-old volume in the transient term and the three-level Rhie-Chow defect. A moving step without the
    /// history of the moving step just before it (the first one, the first after a step at rest, a `restore` or a
    /// `reinitialise`) is the implicit Euler moving step. `TimeScheme::ImplicitEuler` sets the scheme and returns to the
    /// solver that did not opt in (the history is dropped). Refused, leaving the solver unchanged: every other scheme.
    /// `step_sliding` and `replace_mesh` keep refusing BDF2. Pair it with `ale::set_follow_conditions_bdf2`.
    pub fn set_moving_mesh_time_scheme(&mut self, scheme: TimeScheme) -> Result<(), String> {
        match scheme {
            TimeScheme::Bdf2 => self.ale_bdf2_opt_in = true,
            TimeScheme::ImplicitEuler => {
                self.ale_bdf2_opt_in = false;
                self.ale_bdf2 = None;
            }
            _ => return Err("a moving mesh supports the implicit Euler or the BDF2 time scheme only".into()),
        }
        self.settings.time_scheme = scheme;
        Ok(())
    }

    /// Advance one Euler step of size `dt` on the moved mesh described by `new_geom`, with the mesh flux `mesh_flux`
    /// (`W_f/dt`, face count of the mesh). The topology of `new_geom` must equal that of the current geometry.
    /// Fails (leaving the solver unchanged) for time schemes other than `ImplicitEuler` and for a size mismatch.
    pub fn step_ale(&mut self, dt: f64, new_geom: Arc<FvGeometry>, mesh_flux: Vec<f64>) -> Result<StepInfo, String> {
        self.step_ale_with_walls(dt, new_geom, mesh_flux, Vec::new())
    }

    /// [`step_ale`](Self::step_ale) with the fixed-flux pressure gradient of the moving walls (from
    /// `ale::set_follow_conditions`; empty = zero normal gradient everywhere, which is wrong for accelerating walls).
    pub fn step_ale_with_walls(
        &mut self,
        dt: f64,
        new_geom: Arc<FvGeometry>,
        mesh_flux: Vec<f64>,
        wall_dpdn: Vec<f64>,
    ) -> Result<StepInfo, String> {
        self.step_ale_hooked(dt, new_geom, mesh_flux, wall_dpdn, None)
    }

    /// [`step_ale_with_walls`](Self::step_ale_with_walls) with the hook of [`step_with`](Self::step_with) at the start of
    /// every outer iteration (F-1440, ADR 1575 D2). The body force of a face whose gradient is in `wall_dpdn` must be 0: that
    /// gradient holds it. Implicit Euler without a turbulence closure only.
    pub fn step_ale_with_source(
        &mut self,
        dt: f64,
        new_geom: Arc<FvGeometry>,
        mesh_flux: Vec<f64>,
        wall_dpdn: Vec<f64>,
        hook: &mut OuterHook,
    ) -> Result<StepInfo, String> {
        if self.ale_bdf2_opt_in || self.closure.is_some() {
            return Err(
                "moving-mesh step with a source: the implicit Euler step without a turbulence model only".into(),
            );
        }
        self.step_ale_hooked(dt, new_geom, mesh_flux, wall_dpdn, Some(hook))
    }

    /// What an implicit Euler moving step of another length than the one before does (F-1655, ADR 1736); [`UnevenSteps::Plain`]
    /// for a new solver. BDF2 and the sliding steps do not read it.
    pub fn set_uneven_steps(&mut self, mode: UnevenSteps) {
        self.uneven.mode = mode;
    }

    /// The first step whose pressure at an accelerating wall has a false part above 1 percent, once ([`UnevenSteps::Plain`]).
    pub fn take_false_part(&mut self) -> Option<FalsePart> {
        self.uneven.told.take()
    }

    /// The wall gradients that the last moving step used, where it changed those it was given ([`UnevenSteps::Corrected`]). A
    /// load of that step takes these.
    pub fn retimed_walls(&self) -> Option<&[f64]> {
        self.uneven.walls.as_deref()
    }

    /// The change of the old momentum of the Euler step `dt` onto `new`, with `wall_dpdn` changed to fit.
    fn retime(&mut self, dt: f64, new: &FvGeometry, mesh_flux: &[f64], wall_dpdn: &mut [f64]) -> Option<Shift> {
        let jump = self.uneven.begin(self.time, dt, new, mesh_flux, wall_dpdn)?;
        let s = &self.settings;
        let pbc = pressure_bc_with(new, &self.u, &self.p, s.implicit_symmetry);
        let ctl = PressureControls {
            p_ref: s.p_ref,
            non_orth_correctors: s.non_orth_correctors,
            solver: s.pressure_solver,
            amg: s.amg_pressure,
            linear: s.linear,
        };
        Some(uneven::solve(new, &pbc, &jump, None, &ctl))
    }

    fn step_ale_hooked(
        &mut self,
        dt: f64,
        new_geom: Arc<FvGeometry>,
        mut mesh_flux: Vec<f64>,
        mut wall_dpdn: Vec<f64>,
        hook: Option<&mut OuterHook>,
    ) -> Result<StepInfo, String> {
        self.uneven.walls = None;
        // ADR 0379 D1: BDF2 only with the opt-in
        let bdf2_on = self.ale_bdf2_opt_in && self.settings.time_scheme == TimeScheme::Bdf2;
        if self.settings.time_scheme != TimeScheme::ImplicitEuler && !bdf2_on {
            return Err("a moving mesh supports the implicit Euler time scheme only".into());
        }
        if self.immersed.is_some() {
            return Err(
                "moving-mesh step: the immersed-solid forcing (ADR 0218) is not defined on a moving mesh".into(),
            );
        }
        // F-1048, ADR 1295 D5
        if bdf2_on && self.closure.is_some() {
            return Err("moving-mesh step: BDF2 is not available with a turbulence model".into());
        }
        let old = self.geom.clone();
        if new_geom.n_cells() != old.n_cells()
            || new_geom.mesh.n_faces() != old.mesh.n_faces()
            || mesh_flux.len() != old.mesh.n_faces()
        {
            return Err("moving-mesh step: the new mesh does not have the topology of the current one".into());
        }
        old.same_fit(&new_geom)?;
        for (f, m) in mesh_flux.iter_mut().enumerate() {
            if old.empty[f] {
                *m = 0.0;
            }
        }
        let vol_old = old.mesh.cell_volumes().to_vec();
        let vol_new = new_geom.mesh.cell_volumes();
        let n_int = old.n_internal;
        // ADR 0379 D3: the raw defect of this step, kept for the next one (BDF2 only)
        let mut raw_defect: Vec<f64> = Vec::new();
        let mut defect = if self.settings.ddt_correction {
            let zero_b = vec![[0.0; 3]; old.mesh.n_boundary_faces()];
            let uold: Vec<Vec3> = self.u.values.clone();
            let fo = face_flux(&old, &uold, &zero_b);
            if bdf2_on {
                raw_defect = (0..n_int).map(|f| self.phi[f] - fo[f]).collect();
            }
            let (own, nei) = (new_geom.mesh.owner(), new_geom.mesh.neighbour());
            (0..n_int)
                .map(|f| {
                    let (o, n) = (own[f], nei[f]);
                    let w = new_geom.weights[f];
                    let r = w * vol_old[o] / vol_new[o] + (1.0 - w) * vol_old[n] / vol_new[n];
                    r * (self.phi[f] - fo[f])
                })
                .collect()
        } else {
            vec![0.0; n_int]
        };
        if !bdf2_on {
            self.ale_bdf2 = None;
            let shift = self.retime(dt, &new_geom, &mesh_flux, &mut wall_dpdn);
            if let Some(q) = shift.as_ref().filter(|_| self.settings.ddt_correction) {
                for (d, q) in defect.iter_mut().zip(&q.defect) {
                    *d += q;
                }
            }
            self.geom = new_geom;
            self.ale = Some(AleStep {
                mesh_flux,
                vol_old,
                defect,
                wall_dpdn,
                vol_older: None,
                shift,
            });
            // F-1048, ADR 1295 D1: with a turbulence closure when one is lent, else `step`
            let info = match hook {
                Some(h) => Ok(self.step_with(dt, Some(h))),
                None => self.step_moving(dt, &[]),
            };
            self.ale = None;
            return info;
        }
        // ADR 0379 D2, D3, D5: the three-level data, when the step just before was a moving step with the opt-in
        let hist = self.ale_bdf2.take().filter(|h| {
            h.step_no == self.step_no && h.vol.len() == vol_old.len() && h.mesh_flux.len() == mesh_flux.len()
        });
        let step_flux = mesh_flux.clone();
        let mut vol_older = None;
        if let Some(h) = hist {
            let r = dt / h.dt;
            let (c0, c1, c2) = ((1.0 + 2.0 * r) / (1.0 + r), 1.0 + r, r * r / (1.0 + r));
            for (m1, m0) in mesh_flux.iter_mut().zip(&h.mesh_flux) {
                *m1 = c0 * *m1 - c2 / r * m0;
            }
            if self.settings.ddt_correction && h.defect.len() == n_int {
                let (own, nei) = (new_geom.mesh.owner(), new_geom.mesh.neighbour());
                for f in 0..n_int {
                    let (o, nn) = (own[f], nei[f]);
                    let w = new_geom.weights[f];
                    let r00 = w * h.vol[o] / vol_new[o] + (1.0 - w) * h.vol[nn] / vol_new[nn];
                    let mut d = c1 * defect[f];
                    d -= c2 * (r00 * h.defect[f]);
                    defect[f] = d;
                }
            }
            vol_older = Some(h.vol);
        }
        let three_level = vol_older.is_some();
        self.geom = new_geom;
        self.ale = Some(AleStep {
            mesh_flux,
            vol_old,
            defect,
            wall_dpdn,
            vol_older,
            shift: None,
        });
        // without a history the step is the implicit Euler moving step (ADR 0379 D5)
        if !three_level {
            self.settings.time_scheme = TimeScheme::ImplicitEuler;
        }
        let info = self.step(dt);
        self.settings.time_scheme = TimeScheme::Bdf2;
        let a = self.ale.take().expect("the moving-mesh data of this step");
        self.ale_bdf2 = Some(AleHistory {
            vol: a.vol_old,
            mesh_flux: step_flux,
            defect: raw_defect,
            dt,
            step_no: self.step_no,
        });
        Ok(info)
    }

    /// Advance one Euler step of size `dt` across a sliding interface (F-250, ADR 0216 S3): `step` (from
    /// `sliding::sliding_step`) holds the new joined mesh, which has the cells of the current one but other faces, its mesh
    /// flux, the old volumes, the old-level face flux remapped onto the new faces and the old-level Rhie-Chow defect. The
    /// remapped flux becomes the solver's flux (and the start of its flux history, as `replace_mesh`), the defect is scaled
    /// by `w V0_o/V1_o + (1 - w) V0_n/V1_n` as in `step_ale_with_walls`, `wall_dpdn` is the fixed-flux gradient of the moving
    /// walls (from `sliding::rotating_wall_conditions`; empty = none), and the step is taken.
    ///
    /// Fails, leaving the solver unchanged, for a time scheme other than implicit Euler, another number of cells, data that do
    /// not fit the step's mesh, a patch list that differs in number, names, kinds or sizes, and a set face viscosity, body
    /// force, source force, sink or face jump (their data are sized to the current mesh).
    pub fn step_sliding(
        &mut self,
        dt: f64,
        step: crate::sliding::SlidingStep,
        wall_dpdn: Vec<f64>,
    ) -> Result<StepInfo, String> {
        self.sliding_advance(
            "step_sliding",
            dt,
            step.geom,
            step.mesh_flux,
            step.vol_old,
            step.phi_old,
            step.old_defect,
            wall_dpdn,
            &[],
            None,
            None,
        )
    }

    /// [`step_sliding`](Self::step_sliding) for a planar or sector sliding interface with periodic seams (F-304, ADR 0629
    /// S3): `step` (from `sliding_periodic::periodic_sliding_step`) holds the new joined mesh, whose two wrap patches
    /// (`sliding_periodic::PeriodicSlidingStep::wrap_patches`) may have other sizes than the current ones and must be
    /// cyclic in both; every other patch must be as in `step_sliding`. The refusals of `step_sliding` apply, leaving the
    /// solver unchanged.
    ///
    /// On a re-imaging step (`step.reimage` set, F-704, ADR 0634 R2) the velocity of the rotor cells and every stored level
    /// of its history are turned by `step.reimage.rotation` before the step (the rotor is represented one period back); a
    /// rotor cell count above the cell count is refused, leaving the solver unchanged.
    pub fn step_sliding_periodic(
        &mut self,
        dt: f64,
        step: crate::sliding_periodic::PeriodicSlidingStep,
        wall_dpdn: Vec<f64>,
    ) -> Result<StepInfo, String> {
        self.sliding_advance(
            "step_sliding_periodic",
            dt,
            step.geom,
            step.mesh_flux,
            step.vol_old,
            step.phi_old,
            step.old_defect,
            wall_dpdn,
            &crate::sliding_periodic::PeriodicSlidingStep::wrap_patches(),
            step.reimage.as_ref(),
            None,
        )
    }

    /// The step of [`step_sliding`](Self::step_sliding) and [`step_sliding_periodic`](Self::step_sliding_periodic):
    /// the patches named in `resizable` may change their size (they must be cyclic in both meshes); every other patch must
    /// keep its name, kind and size. `reimage` (ADR 0634 R2) turns the rotor cells' velocity and its history before the
    /// step; `None` leaves them as they are. `bdf2` is `None` for an Euler step and holds the oldest level, when there is one,
    /// for a BDF2 step, whose `step_mesh_flux` is then the three-level one (ADR 1286).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn sliding_advance(
        &mut self,
        who: &str,
        dt: f64,
        g: Arc<FvGeometry>,
        step_mesh_flux: Vec<f64>,
        vol_old: Vec<f64>,
        step_phi_old: Vec<f64>,
        old_defect: Vec<f64>,
        wall_dpdn: Vec<f64>,
        resizable: &[&str],
        reimage: Option<&crate::sliding_periodic::Reimage>,
        bdf2: Option<Option<super::sliding_bdf2::OlderLevel>>,
    ) -> Result<StepInfo, String> {
        match &bdf2 {
            None if self.settings.time_scheme != TimeScheme::ImplicitEuler => {
                return Err(format!(
                    "{who}: a moving mesh supports the implicit Euler time scheme only"
                ));
            }
            Some(_) if self.settings.time_scheme != TimeScheme::Bdf2 || self.settings.fractional.is_some() => {
                return Err(format!(
                    "{who}: set the time scheme BDF2 and no fractional-step advance"
                ));
            }
            _ => {}
        }
        if self.settings.sliding_seam_ddt && self.settings.fractional.is_some() {
            return Err(format!(
                "{who}: sliding_seam_ddt is not available with the fractional step"
            ));
        }
        if g.n_cells() != self.geom.n_cells() {
            return Err(format!(
                "{who}: the step's mesh has {} cells, the solver's {}",
                g.n_cells(),
                self.geom.n_cells()
            ));
        }
        let (nf, ni, nb) = (g.mesh.n_faces(), g.n_internal, g.mesh.n_boundary_faces());
        if step_mesh_flux.len() != nf
            || step_phi_old.len() != nf
            || vol_old.len() != g.n_cells()
            || old_defect.len() != ni
            || !(wall_dpdn.is_empty() || wall_dpdn.len() == nb)
        {
            return Err(format!("{who}: the step's data do not fit its mesh"));
        }
        if let Some(Some(o)) = &bdf2 {
            let two_levels = self.hist_u.iter().all(|h| h.older.is_some());
            if o.phi.len() != nf || o.vol.len() != g.n_cells() || o.defect.len() != ni || !two_levels {
                return Err(format!("{who}: the oldest level does not fit the step or the solver"));
            }
        }
        let same_patches = {
            let (a, b) = (self.geom.mesh.patches(), g.mesh.patches());
            a.len() == b.len()
                && a.iter().zip(b).all(|(x, y)| {
                    x.name == y.name
                        && x.kind == y.kind
                        && (x.size == y.size
                            || (resizable.contains(&x.name.as_str()) && x.kind == rcfd_mesh::PatchKind::Cyclic))
                })
        };
        if !same_patches {
            return Err(format!(
                "{who}: the step's mesh must have the patches of the current one"
            ));
        }
        if (self.nu_face.is_some() && !self.closure.is_some())
            || self.body_force.is_some()
            || self.source_force.is_some()
            || self.sink.is_some()
            || self.face_jump.is_some()
        {
            return Err(format!(
                "{who}: a face viscosity, body force, source force, sink or face jump is set (sized to the current mesh)"
            ));
        }
        // ADR 1350: the defects of the side seams on the old mesh, before the rotor is turned back
        if self.settings.sliding_seam_ddt && self.settings.ddt_correction {
            let (n, d0) = (self.step_no, self.seam_defects(resizable));
            self.seam_ddt.levels.retain(|l| l.0 + 1 == n);
            self.seam_ddt.levels.push((n, d0));
        } else {
            self.seam_ddt.levels.clear();
        }
        if let Some(ri) = reimage {
            if ri.n_rotor_cells > g.n_cells() {
                return Err(format!(
                    "{who}: the re-imaging names {} rotor cells of {}",
                    ri.n_rotor_cells,
                    g.n_cells()
                ));
            }
            let turn = |v: Vec3| rcfd_mesh::motion::mat_vec(&ri.rotation, v);
            for v in self.u.values.iter_mut().take(ri.n_rotor_cells) {
                *v = turn(*v);
            }
            for c in 0..ri.n_rotor_cells {
                let old = turn([0, 1, 2].map(|k| self.hist_u[k].old[c]));
                for (k, h) in self.hist_u.iter_mut().enumerate() {
                    h.old[c] = old[k];
                }
                if self.hist_u.iter().all(|h| h.older.is_some()) {
                    let v = turn([0, 1, 2].map(|k| self.hist_u[k].older.as_ref().map_or(0.0, |o| o[c])));
                    for (k, h) in self.hist_u.iter_mut().enumerate() {
                        if let Some(o) = h.older.as_mut() {
                            o[c] = v[k];
                        }
                    }
                }
                if self.hist_u.iter().all(|h| h.oldest.is_some()) {
                    let v = turn([0, 1, 2].map(|k| self.hist_u[k].oldest.as_ref().map_or(0.0, |o| o[c])));
                    for (k, h) in self.hist_u.iter_mut().enumerate() {
                        if let Some(o) = h.oldest.as_mut() {
                            o[c] = v[k];
                        }
                    }
                }
            }
        }
        let mut mesh_flux = step_mesh_flux;
        for (f, m) in mesh_flux.iter_mut().enumerate() {
            if g.empty[f] {
                *m = 0.0;
            }
        }
        let vol_new = g.mesh.cell_volumes();
        let mut defect = if self.settings.ddt_correction {
            let (own, nei) = (g.mesh.owner(), g.mesh.neighbour());
            (0..ni)
                .map(|f| {
                    let (o, n) = (own[f], nei[f]);
                    let w = g.weights[f];
                    let r = w * vol_old[o] / vol_new[o] + (1.0 - w) * vol_old[n] / vol_new[n];
                    r * old_defect[f]
                })
                .collect()
        } else {
            vec![0.0; ni]
        };
        if !self.seam_ddt.levels.is_empty() {
            let oldest = bdf2
                .as_ref()
                .and_then(|o| o.as_ref())
                .map(|o| (dt / o.dt_old, o.vol.as_slice()));
            self.seam_ddt.faces = self.seam_terms(&g, &vol_old, oldest, resizable);
        }
        self.phi_hist = History::new(step_phi_old.clone());
        // ADR 1286: the oldest level; without it a BDF2 step is an Euler step
        let start = matches!(&bdf2, Some(None));
        let mut vol_older = None;
        if let Some(o) = bdf2.flatten() {
            if self.settings.ddt_correction {
                let (own, nei) = (g.mesh.owner(), g.mesh.neighbour());
                let (_, c1, c2) = super::sliding_bdf2::weights(dt / o.dt_old);
                for (f, d) in defect.iter_mut().enumerate() {
                    let (a, b, w) = (own[f], nei[f], g.weights[f]);
                    let r00 = w * o.vol[a] / vol_new[a] + (1.0 - w) * o.vol[b] / vol_new[b];
                    *d = c1 * *d - c2 * r00 * o.defect[f];
                }
            }
            self.phi_hist.older = Some(o.phi);
            self.phi_hist.dt_old = Some(o.dt_old);
            vol_older = Some(o.vol);
        }
        self.phi = step_phi_old;
        self.fs_q = Vec::new();
        self.geom = g;
        self.ale = Some(AleStep {
            mesh_flux,
            vol_old,
            defect,
            wall_dpdn,
            vol_older,
            shift: None,
        });
        // ADR 0352 D2: the step-consistent face coefficient is not defined across a sliding interface; this step keeps the
        // default one
        let rc = std::mem::replace(&mut self.settings.rhie_chow_step_consistent, false);
        let scheme = self.settings.time_scheme;
        if start {
            self.settings.time_scheme = TimeScheme::ImplicitEuler;
        }
        let info = self.step_moving(dt, resizable);
        self.settings.time_scheme = scheme;
        self.settings.rhie_chow_step_consistent = rc;
        let relative = self.ale.take().map(|a| a.relative_flux(&self.phi));
        self.sliding_courant = relative.map(|f| super::max_courant(&self.geom, &f, dt));
        self.seam_ddt.faces.clear();
        info
    }

    /// The seam defects of the last step's start as named arrays for a restart file (F-1452, ADR 1591): the step count and the
    /// values. The level before it is not among them, since the next step drops it before it is read.
    pub(crate) fn put_seam_state(&self, out: &mut Vec<(String, Vec<f64>)>) {
        for (n, d) in self.seam_ddt.levels.iter().filter(|l| l.0 + 1 == self.step_no) {
            out.push(("seam.step".into(), vec![*n as f64]));
            out.push(("seam.defect".into(), d.clone()));
        }
    }

    /// The level of [`put_seam_state`](Self::put_seam_state); none for a run without them.
    pub(crate) fn seam_from_state(&self, state: &[(String, Vec<f64>)]) -> Result<Vec<(usize, Vec<f64>)>, String> {
        if !(self.settings.sliding_seam_ddt && self.settings.ddt_correction) {
            return Ok(Vec::new());
        }
        match find(state, "seam.defect") {
            None => Ok(Vec::new()),
            Some(d) => Ok(vec![(array(state, "seam.step", 1)?[0] as usize, d.to_vec())]),
        }
    }

    pub(crate) fn set_seam_state(&mut self, levels: Vec<(usize, Vec<f64>)>) {
        self.seam_ddt.levels = levels;
    }

    /// The largest Courant number of the last step as the momentum matrix sees it: of the flux relative to the mesh after a
    /// sliding step (F-1276, ADR 1455), else of the flux.
    pub fn lag_courant(&self) -> Option<f64> {
        self.sliding_courant.or_else(|| self.history.last().map(|h| h.courant))
    }

    /// The faces of the coupled patches of `g` that are not in `wrap` (ADR 1350), patch by patch, each with its partner.
    fn seams(&self, g: &FvGeometry, wrap: &[&str]) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for (pi, p) in g.mesh.patches().iter().enumerate() {
            if let (Some(partner), true, false) = (
                &g.periodic_partner[pi],
                self.u.bc(pi).is_coupled(),
                wrap.contains(&p.name.as_str()),
            ) {
                out.extend(p.faces().zip(partner.iter().copied()));
            }
        }
        out
    }

    /// The Rhie-Chow defect `phi - (u)_f . S` of every seam face of the mesh the solver holds.
    fn seam_defects(&self, wrap: &[&str]) -> Vec<f64> {
        let g = &self.geom;
        let zero = vec![vec3::ZERO; g.mesh.n_boundary_faces()];
        let pbc = pressure_bc_with(g, &self.u, &self.p, self.settings.implicit_symmetry);
        let ub = boundary_hby_a(g, &pbc, &zero, &self.u.values);
        let sf = g.mesh.face_area_vectors();
        (self.seams(g, wrap).iter())
            .map(|&(f, _)| self.phi[f] - vec3::dot(ub[f - g.n_internal], sf[f]))
            .collect()
    }

    /// `(f, c1 d0 - c2 d00)` of every seam face of the step's mesh `g`, the defects scaled by the volumes as those of the internal
    /// faces. `oldest`: the step ratio and the volumes of the oldest level of a BDF2 step; its defects are those kept at the
    /// start of the step before.
    fn seam_terms(
        &self,
        g: &FvGeometry,
        vol_old: &[f64],
        oldest: Option<(f64, &[f64])>,
        wrap: &[&str],
    ) -> Vec<(usize, f64)> {
        let faces = self.seams(g, wrap);
        let level = |n: Option<usize>| {
            let l = self.seam_ddt.levels.iter().find(|l| Some(l.0) == n);
            l.map(|l| l.1.as_slice()).filter(|d| d.len() == faces.len())
        };
        let Some(d0) = level(Some(self.step_no)) else {
            return Vec::new();
        };
        let (own, vol, ni) = (g.mesh.owner(), g.mesh.cell_volumes(), g.n_internal);
        let scaled = |k: usize, v: &[f64], d: &[f64]| {
            let (f, partner) = faces[k];
            let (a, b) = (own[f], own[partner]);
            let (da, db) = (g.dn[f - ni], g.dn[partner - ni]);
            let w = db / (da + db);
            (w * v[a] / vol[a] + (1.0 - w) * v[b] / vol[b]) * d[k]
        };
        let (c1, older) = match oldest {
            Some((r, v)) => {
                let (_, c1, c2) = super::sliding_bdf2::weights(r);
                (c1, level(self.step_no.checked_sub(1)).map(|d| (c2, v, d)))
            }
            None => (1.0, None),
        };
        (0..faces.len())
            .map(|k| {
                let d00 = older.map_or(0.0, |(c2, v, d)| c2 * scaled(k, v, d));
                (faces[k].0, c1 * scaled(k, vol_old, d0) - d00)
            })
            .collect()
    }

    /// Install a geometry of another topology between two steps, with one velocity and pressure per cell and one face
    /// flux per face of it (a layer event, F-257, ADR 0213 S2; the remapped state of `rcfd_mesh::layering`). The old time
    /// level of the next step becomes this state; the time, the step count, the history, the settings and the boundary
    /// conditions are kept. A condition with per-face data must be on a patch whose face count does not change.
    ///
    /// Fails, leaving the solver unchanged, for a time scheme other than implicit Euler, a patch list that differs in
    /// number, names or kinds, sizes that do not fit the new mesh, and a set face viscosity, body force, source force,
    /// sink, face jump or immersed-solid forcing (their data are sized to the current mesh).
    pub fn replace_mesh(
        &mut self,
        geom: Arc<FvGeometry>,
        u: Vec<Vec3>,
        p: Vec<f64>,
        phi: Vec<f64>,
    ) -> Result<(), String> {
        if self.settings.time_scheme != TimeScheme::ImplicitEuler {
            return Err("replace_mesh: a moving mesh supports the implicit Euler time scheme only".into());
        }
        let same_patches = {
            let (a, b) = (self.geom.mesh.patches(), geom.mesh.patches());
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.name == y.name && x.kind == y.kind)
        };
        if !same_patches {
            return Err("replace_mesh: the new mesh must have the patches of the current one".into());
        }
        self.geom.same_fit(&geom)?;
        if u.len() != geom.n_cells() || p.len() != geom.n_cells() || phi.len() != geom.mesh.n_faces() {
            return Err("replace_mesh: one velocity and pressure per cell and one flux per face are required".into());
        }
        if self.nu_face.is_some()
            || self.body_force.is_some()
            || self.source_force.is_some()
            || self.sink.is_some()
            || self.face_jump.is_some()
        {
            return Err(
                "replace_mesh: a face viscosity, body force, source force, sink or face jump is set (sized to the current mesh)"
                    .into(),
            );
        }
        if self.immersed.is_some() {
            return Err(
                "replace_mesh: the immersed-solid forcing (ADR 0218) is set (sized to the current mesh)".into(),
            );
        }
        self.hist_u = [0, 1, 2].map(|k| History::new(u.iter().map(|v| v[k]).collect()));
        self.phi_hist = History::new(phi.clone());
        self.uneven.faces_changed();
        self.geom = geom;
        self.u.values = u;
        self.p.values = p;
        self.phi = phi;
        self.fs_q = Vec::new();
        Ok(())
    }
}
