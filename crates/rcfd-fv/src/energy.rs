//! Energy (temperature) transport and Boussinesq buoyancy for steady
//! incompressible flow (F-050).
//!
//! The temperature equation `div(phi T) - div(alpha grad T) = S` is discretised
//! with the same convection and diffusion operators as momentum. Buoyancy uses
//! the Boussinesq approximation: after removing the hydrostatic part the
//! momentum equation receives the body acceleration
//! `a = -beta (T - T_ref) g`, applied with the balanced-force treatment of
//! [`BodyForce`] so that a fluid at rest in a stratified field produces no
//! spurious flow from the pressure/buoyancy imbalance.

use crate::convection::ConvScheme;
use crate::ddt::{History, TimeScheme};
use crate::diffusion::uniform_gamma;
use crate::field::ScalarField;
use crate::geometry::FvGeometry;
use crate::pimple::{PimpleSolver, StepInfo};
use crate::scalar::{self, SweepExtras, SweepInputs};
use crate::simple::{BodyForce, IterationInfo, SimpleSolver};
use rcfd_core::vec3::{self, Vec3};
use rcfd_linalg::SolveControl;
use std::sync::Arc;

/// Steady temperature transport on a given flux field.
pub struct EnergySolver {
    /// Geometry.
    pub geom: Arc<FvGeometry>,
    /// Temperature with its boundary conditions.
    pub t: ScalarField,
    /// Thermal diffusivity `k / (rho cp)` (m^2/s).
    pub alpha: f64,
    /// Thermal diffusivity at every face (laminar plus turbulent); `None` uses `alpha`.
    pub alpha_face: Option<Vec<f64>>,
    /// Convection scheme.
    pub convection: ConvScheme,
    /// Implicit under-relaxation factor.
    pub relax: f64,
    /// Volumetric heat source per unit `rho cp` (K/s) per cell.
    pub source: Option<Vec<f64>>,
    /// Linear solver controls.
    pub solver: SolveControl,
    /// Old time levels of `T` for transient runs ([`EnergySolver::advance`]).
    pub history: History,
    /// Implicit linear sink coefficient per cell (1/s), see [`SweepExtras`].
    pub sink: Option<Vec<f64>>,
    /// Cells held at a temperature, see [`SweepExtras`].
    pub fixed: Option<Vec<Option<f64>>>,
    /// Capacity weight `(rho cp)_c / (rho cp)_ref` per cell of the time derivative (conjugate heat transfer), see
    /// [`SweepExtras::ddt_weight`]; `None` for a single material.
    pub ddt_weight: Option<Vec<f64>>,
    /// Gradient options of the diffusion term (ADR 0190 K3), see [`SweepExtras::gradient`]; `None` from
    /// [`EnergySolver::new`] assembles the plain Laplacian.
    pub gradient: Option<crate::diffusion::GradientOptions>,
    /// Periodic faces as internal ones, see [`SweepExtras::coupled`]; `false` from [`EnergySolver::new`].
    pub coupled: bool,
    /// Limiter of the linear-upwind gradient, see [`SweepExtras::limiter`]; `None` from [`EnergySolver::new`].
    pub limiter: Option<crate::gradient::Limiter>,
    /// Without the mass error of the flow, see [`SweepExtras::advective`]; `false` from [`EnergySolver::new`].
    pub advective: bool,
}

impl EnergySolver {
    /// New solver with an initial uniform temperature field supplied by the caller.
    pub fn new(geom: Arc<FvGeometry>, t: ScalarField, alpha: f64) -> Self {
        let history = History::new(t.values.clone());
        EnergySolver {
            geom,
            t,
            alpha,
            alpha_face: None,
            convection: ConvScheme::LinearUpwind,
            relax: 0.9,
            source: None,
            solver: SolveControl {
                tol_abs: 1e-14,
                tol_rel: 1e-4,
                max_iter: 500,
            },
            history,
            sink: None,
            fixed: None,
            ddt_weight: None,
            gradient: None,
            coupled: false,
            limiter: None,
            advective: false,
        }
    }

    /// One implicit sweep of the temperature equation with face flux `phi`;
    /// returns the normalised residual before the solve. The sweep is the shared scalar-transport
    /// routine of [`crate::scalar`].
    pub fn iterate(&mut self, phi: &[f64]) -> f64 {
        let g = self.geom.clone();
        let gamma = match &self.alpha_face {
            Some(a) => a.clone(),
            None => uniform_gamma(&g, self.alpha),
        };
        scalar::sweep_ext(
            &g,
            &mut self.t,
            &SweepInputs {
                phi,
                gamma: &gamma,
                scheme: self.convection,
                relax: self.relax,
                source: self.source.as_deref(),
                solver: &self.solver,
                ddt: None,
            },
            &SweepExtras {
                sink: self.sink.as_deref(),
                fixed: self.fixed.as_deref(),
                ddt_weight: self.ddt_weight.as_deref(),
                gradient: self.gradient,
                coupled: self.coupled,
                limiter: self.limiter,
                advective: self.advective,
            },
        )
    }

    /// One transient step of size `dt` on the face flux `phi` (the flux of the new time level): implicit Euler or BDF2
    /// in time, no relaxation, one linear solve (the equation is linear for a frozen flux). Returns the normalised
    /// residual before the solve and pushes the new level into [`EnergySolver::history`].
    pub fn advance(&mut self, phi: &[f64], dt: f64, scheme: TimeScheme) -> f64 {
        let g = self.geom.clone();
        let gamma = match &self.alpha_face {
            Some(a) => a.clone(),
            None => uniform_gamma(&g, self.alpha),
        };
        let res = scalar::sweep_ext(
            &g,
            &mut self.t,
            &SweepInputs {
                phi,
                gamma: &gamma,
                scheme: self.convection,
                relax: 1.0,
                source: self.source.as_deref(),
                solver: &self.solver,
                ddt: Some((scheme, dt, &self.history)),
            },
            &SweepExtras {
                sink: self.sink.as_deref(),
                fixed: self.fixed.as_deref(),
                ddt_weight: self.ddt_weight.as_deref(),
                gradient: self.gradient,
                coupled: self.coupled,
                limiter: self.limiter,
                advective: self.advective,
            },
        );
        self.history.push(self.t.values.clone(), dt);
        res
    }

    /// Outward-normal temperature gradient at the faces of `patch` (one value per patch face).
    pub fn wall_gradient(&self, patch: &str) -> Vec<f64> {
        let g = &self.geom;
        let p = g.mesh.patch(patch).expect("known patch");
        let coeffs = self.t.boundary_coeffs(g);
        let own = g.mesh.owner();
        p.faces()
            .map(|f| coeffs[f - g.n_internal].gradient(self.t.values[own[f]]))
            .collect()
    }

    /// Conductive heat flow out of the domain through `patch` with a temperature-dependent
    /// conductivity `k(T_b)` evaluated at the boundary face value: `-sum k(T_b) dT/dn |S|`.
    pub fn heat_flow_out_var(&self, patch: &str, k_of_t: &dyn Fn(f64) -> f64) -> f64 {
        let g = &self.geom;
        let p = g.mesh.patch(patch).expect("known patch");
        let coeffs = self.t.boundary_coeffs(g);
        let own = g.mesh.owner();
        -p.faces()
            .map(|f| {
                let c = &coeffs[f - g.n_internal];
                let tc = self.t.values[own[f]];
                k_of_t(c.value(tc)) * c.gradient(tc) * vec3::norm(g.mesh.face_area_vectors()[f])
            })
            .sum::<f64>()
    }

    /// Conductive heat flow out of the domain through `patch` for conductivity `k`:
    /// `-k * sum(dT/dn * |S|)`.
    pub fn heat_flow_out(&self, patch: &str, k: f64) -> f64 {
        let g = &self.geom;
        let p = g.mesh.patch(patch).expect("known patch");
        let grad = self.wall_gradient(patch);
        -k * p
            .faces()
            .zip(&grad)
            .map(|(f, gr)| gr * vec3::norm(g.mesh.face_area_vectors()[f]))
            .sum::<f64>()
    }

    /// Conductive heat flow out of the domain through `patch` as the equation has it: [`EnergySolver::heat_flow_out_var`] plus the
    /// part of the conduction along slanted faces of a given temperature, where the scheme has a gradient (F-1806, ADR 1862).
    pub fn solved_heat_flow_out(&self, patch: &str, k_of_t: &dyn Fn(f64) -> f64) -> f64 {
        self.with_part_along(self.heat_flow_out_var(patch, k_of_t), patch, k_of_t)
    }

    /// [`EnergySolver::solved_heat_flow_out`] for one conductivity `k`: [`EnergySolver::heat_flow_out`] plus the part along the faces,
    /// so that cells square on the wall keep every bit of it (ADR 1862 D6).
    pub fn solved_heat_flow_out_k(&self, patch: &str, k: f64) -> f64 {
        self.with_part_along(self.heat_flow_out(patch, k), patch, &|_| k)
    }

    /// `straight` plus the part of the conduction along the faces of `patch`.
    fn with_part_along(&self, straight: f64, patch: &str, k_of_t: &dyn Fn(f64) -> f64) -> f64 {
        if !self.convection.needs_gradient() {
            return straight;
        }
        let g = &self.geom;
        let along = scalar::slanted_boundary_slopes(g, &self.t, self.gradient, self.coupled);
        let wall = self.t.boundary_values(g);
        let faces = g.mesh.patch(patch).expect("known patch").faces();
        faces
            .map(|f| f - g.n_internal)
            .fold(straight, |q, i| q - k_of_t(wall[i]) * along[i])
    }
}

/// Boussinesq body acceleration `-beta (T - t_ref) g` of a temperature field, with the
/// balanced-force face values (see [`BodyForce`]).
pub fn boussinesq_force(geom: &FvGeometry, t: &ScalarField, beta: f64, gravity: Vec3, t_ref: f64) -> BodyForce {
    let dt: Vec<f64> = t.values.iter().map(|v| v - t_ref).collect();
    let bt: Vec<f64> = t.boundary_values(geom).iter().map(|v| v - t_ref).collect();
    BodyForce::from_scalar(geom, &dt, &bt, vec3::scale(gravity, -beta))
}

/// Buoyancy-coupled steady flow: SIMPLE/SIMPLEC momentum with Boussinesq body
/// force plus the energy equation, iterated together.
pub struct BuoyantSimple {
    /// Flow solver.
    pub flow: SimpleSolver,
    /// Temperature solver.
    pub energy: EnergySolver,
    /// Volumetric thermal expansion coefficient (1/K).
    pub beta: f64,
    /// Gravity vector (m/s^2).
    pub gravity: Vec3,
    /// Reference temperature of the Boussinesq model (K).
    pub t_ref: f64,
}

/// Diagnostics of one coupled iteration.
#[derive(Debug, Clone, Copy)]
pub struct BuoyantInfo {
    /// Flow diagnostics.
    pub flow: IterationInfo,
    /// Normalised temperature residual.
    pub res_t: f64,
}

impl BuoyantSimple {
    /// Boussinesq body acceleration for the current temperature field.
    pub fn buoyancy(&self) -> BodyForce {
        boussinesq_force(&self.flow.geom, &self.energy.t, self.beta, self.gravity, self.t_ref)
    }

    /// One coupled iteration: buoyancy update, momentum/pressure, temperature.
    pub fn iterate(&mut self) -> BuoyantInfo {
        self.flow.body_force = Some(self.buoyancy());
        let flow = self.flow.iterate();
        let res_t = self.energy.iterate(&self.flow.phi);
        BuoyantInfo { flow, res_t }
    }
}

/// Buoyancy-coupled transient flow: PISO/PIMPLE with the Boussinesq body force and the transient energy equation.
///
/// Each step advances the temperature first, on the flux of the previous step, and then the flow with the buoyancy of
/// the new temperature; the coupling error is first order in the time step (a steady state, where nothing changes
/// between levels, is independent of it).
pub struct BuoyantPimple {
    /// Flow solver.
    pub flow: PimpleSolver,
    /// Temperature solver.
    pub energy: EnergySolver,
    /// Volumetric thermal expansion coefficient (1/K).
    pub beta: f64,
    /// Gravity vector (m/s^2).
    pub gravity: Vec3,
    /// Reference temperature of the Boussinesq model (K).
    pub t_ref: f64,
}

impl BuoyantPimple {
    /// Advance by `dt`; returns the flow diagnostics and the normalised temperature residual.
    pub fn step(&mut self, dt: f64) -> (StepInfo, f64) {
        let scheme = self.flow.settings.time_scheme;
        let res_t = self.energy.advance(&self.flow.phi, dt, scheme);
        self.flow.body_force = Some(boussinesq_force(
            &self.flow.geom,
            &self.energy.t,
            self.beta,
            self.gravity,
            self.t_ref,
        ));
        (self.flow.step(dt), res_t)
    }
}
