//! Steady variable-density (ideal gas) SIMPLE/SIMPLEC on collocated meshes (ADR 0005).
//!
//! A separate solver next to the kinematic [`SimpleSolver`](crate::simple::SimpleSolver): absolute
//! pressure, dynamic viscosity, mass flux. The unknowns are the velocity, the pressure, the
//! temperature and the density `rho = P/(R T)`.
//!
//! * [`DensityMode::Compressible`]: `P = p` is the solved pressure; energy in total-enthalpy form;
//!   the pressure equation carries the upwinded `psi p` convective term (transonic formulation) so that
//!   it stays well posed up to and beyond Mach 1.
//! * [`DensityMode::LowMach`]: `P` is a spatially uniform thermodynamic pressure (fixed by the
//!   mass constraint in a closed domain), `p` is the dynamic pressure; energy in temperature form.
//!
//! Per iteration: properties and density from the equation of state, momentum predictor with the mass
//! flux (`div(m u) - Sp(div m) u - div(mu grad u) = -grad p + f`), pressure equation for the mass flux
//! (Rhie-Chow `HbyA` interpolation, density-weighted), velocity and flux correction, energy.

use crate::bc::{FaceCoeffs, FixedGradient, FixedValue, Profile};
use crate::convection::{convection, face_flux, lag_boundary_inflow, ConvScheme};
use crate::ddt::TimeScheme;
use crate::diffusion::laplacian;
use crate::field::{ScalarField, VectorField};
use crate::fvmatrix::FvMatrix;
use crate::geometry::FvGeometry;
use crate::gradient::{green_gauss, least_squares, point_neighbour_gradient, turned_component, Limiter};
use crate::pressure::{
    boundary_hby_a, boundary_values_pbc, divergence, face_interpolate, level_cells, pressure_bc, PressureBc,
};
use crate::realgas::RealGas;
use crate::seam::{limiter, Seam, SeamFace};
use crate::simple::{normalised_residual, Coupling};
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use rcfd_linalg::SolveControl;
use std::sync::{Arc, Mutex, PoisonError};

mod drive;
mod mesh_change;
mod moving;
mod spaces;

pub use drive::EnergyBalance;

/// Role of the pressure in the equation of state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DensityMode {
    /// `rho = p/(R T)` with the solved absolute pressure; total-enthalpy energy equation.
    Compressible,
    /// `rho = P_th/(R T)` with a uniform thermodynamic pressure; temperature energy equation.
    LowMach,
}

/// Interpolation of the density to the faces for the mass flux.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DensityScheme {
    /// Upwind cell value.
    Upwind,
    /// Linear interpolation.
    Central,
    /// Upwind value extrapolated with the upwind-cell gradient.
    LinearUpwind,
}

/// A transport property as a function of temperature.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Property {
    /// Constant value.
    Constant(f64),
    /// Sutherland's law `reference (T/t_ref)^1.5 (t_ref + s)/(T + s)`.
    Sutherland {
        /// Value at `t_ref`.
        reference: f64,
        /// Reference temperature (K).
        t_ref: f64,
        /// Sutherland constant (K).
        s: f64,
    },
}

impl Property {
    /// Value at temperature `t`.
    pub fn at(&self, t: f64) -> f64 {
        match *self {
            Property::Constant(v) => v,
            Property::Sutherland { reference, t_ref, s } => reference * (t / t_ref).powf(1.5) * (t_ref + s) / (t + s),
        }
    }
}

/// Calorically perfect gas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IdealGas {
    /// Specific gas constant (J/kg/K).
    pub r: f64,
    /// Specific heat at constant pressure (J/kg/K).
    pub cp: f64,
}

impl IdealGas {
    /// Ratio of specific heats.
    pub fn gamma(&self) -> f64 {
        self.cp / (self.cp - self.r)
    }
    /// Density from pressure and temperature.
    pub fn rho(&self, p: f64, t: f64) -> f64 {
        p / (self.r * t)
    }
    /// Compressibility `d rho/d p = 1/(R T)`.
    pub fn psi(&self, t: f64) -> f64 {
        1.0 / (self.r * t)
    }
    /// Speed of sound.
    pub fn sound_speed(&self, t: f64) -> f64 {
        (self.gamma() * self.r * t).sqrt()
    }
}

/// A stagnation (total pressure and temperature) inlet on a patch: zero-gradient velocity, static
/// pressure and temperature from the isentropic relations at the owner-cell speed.
#[derive(Debug, Clone, PartialEq)]
pub struct StagnationInlet {
    /// Patch name.
    pub patch: String,
    /// Total pressure (Pa).
    pub p0: f64,
    /// Total temperature (K).
    pub t0: f64,
}

/// Values of an inlet that change in time or over its faces ([`VarDensitySolver::set_inlet_values`]; F-1588, ADR 1671).
#[derive(Debug, Clone, PartialEq)]
pub enum InletValues {
    /// Total pressure (Pa) and total temperature (K) of every face of a [`StagnationInlet`], in place of its own.
    Stagnation(Vec<[f64; 2]>),
    /// Mass flux into the domain along the face normal [kg/(m^2 s)], `>= 0`. The velocity follows the density of the face; the
    /// static temperature is the fixed one of the patch.
    MassFlow(f64),
}

/// Time marching of the transient variable-density solver (ADR 0009).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransientSettings {
    /// Euler or variable-step BDF2 (Crank-Nicolson is not supported).
    pub scheme: TimeScheme,
    /// Maximum SIMPLE-inner iterations per time step.
    pub max_inner: usize,
    /// Inner stopping tolerance: the largest of `|dP|/max P`, `|dT|/max T`, `|du|/max a` between two inner iterations.
    pub tol: f64,
}

impl TransientSettings {
    /// BDF2 with 30 inner iterations and tolerance 1e-8.
    pub fn new(scheme: TimeScheme) -> Self {
        TransientSettings {
            scheme,
            max_inner: 30,
            tol: 1e-8,
        }
    }
}

/// Result of one time step.
#[derive(Debug, Clone, Copy)]
pub struct StepInfo {
    /// Time after the step (s).
    pub time: f64,
    /// Inner iterations used.
    pub inner: usize,
    /// Inner change measure of the last iteration (see [`TransientSettings::tol`]).
    pub change: f64,
    /// Whether `change < tol` was reached.
    pub converged: bool,
    /// Diagnostics of the last inner iteration.
    pub last: VdInfo,
    /// What the step left to do in a cell that [`VdSettings::keep_diagonal`] holds back; `None` when it caught up.
    pub held_back: Option<HeldBack>,
    /// What the inner iterations left of the velocity and of the temperature when the tolerance ended them; `None` for a step
    /// that ended at the cap and with [`VdSettings::keep_diagonal`], which has its own measure.
    pub rest: Option<[InnerRest; 2]>,
}

/// What a time step left of one quantity because its inner iterations stopped by the tolerance (F-1644, ADR 1725 D1).
#[derive(Debug, Clone, Copy)]
pub struct InnerRest {
    /// `velocity` or `temperature`.
    pub quantity: &'static str,
    /// Largest change of a cell over the step, m/s or K.
    pub step: f64,
    /// Estimate of the change still to come. The iterations shrink the change by a factor `q` each, so `q / (1 - q)` times the
    /// last change follows; after a single iteration nothing is known of `q` and the change itself counts. At most `step`: a
    /// quantity that comes back to where it was is not behind.
    pub left: f64,
    /// What `TransientSettings::tol` is relative to: the largest speed of sound or temperature.
    pub reference: f64,
}

/// The part of the change of a time step that [`VdSettings::keep_diagonal`] still holds back at its end (F-1623, ADR 1704
/// amendment 3). The setting adds `d` to the diagonal of a cell and `d` times the value before to the right side, so after an inner
/// iteration the equation without it has the residual `d (x_new - x_before)`. Over the time term `rho V c0` that bounds the change
/// still to come from above, as the rows of the rest sum to `rho V c0` at least (with off-diagonals of one sign).
#[derive(Debug, Clone, Copy)]
pub struct HeldBack {
    /// `temperature` or `velocity`.
    pub quantity: &'static str,
    /// The cell with the largest part left.
    pub cell: usize,
    /// That part, K or m/s.
    pub left: f64,
    /// The same over the reference of the inner change: the largest temperature or speed of sound.
    pub relative: f64,
}

impl HeldBack {
    /// The unit of [`HeldBack::left`].
    pub fn unit(&self) -> &'static str {
        if self.quantity == "velocity" {
            "m/s"
        } else {
            "K"
        }
    }
}

/// The change still to come after inner iterations with these `changes` ([`InnerRest::left`]).
fn rest_after(changes: impl Iterator<Item = f64>) -> f64 {
    let c: Vec<f64> = changes.collect();
    match c[..] {
        [] => 0.0,
        [d] => d,
        [first, .., last] => {
            let q = (last / first).powf(1.0 / (c.len() - 1) as f64);
            if last == 0.0 || first == 0.0 {
                0.0
            } else {
                last * q.min(0.99) / (1.0 - q.min(0.99))
            }
        }
    }
}

/// A step lags when the part left is above this share of the change of the quantity over the step, or of the tolerance if that is
/// larger (ADR 1704 D5a).
const LAG_SHARE: f64 = 0.01;

/// A converged time level.
#[derive(Debug, Clone)]
struct Level {
    rho: Vec<f64>,
    u: Vec<Vec3>,
    /// Energy variable (total enthalpy in compressible mode, temperature in low-Mach mode).
    e: Vec<f64>,
    /// Absolute pressure of the cells.
    p: Vec<f64>,
    /// Thermodynamic pressure (low-Mach mode).
    p_th: f64,
    /// The same of every space.
    p_levels: Vec<f64>,
    phi: Vec<f64>,
    /// Mass of every space.
    mass: Vec<f64>,
}

/// Solver settings.
#[derive(Debug, Clone)]
pub struct VdSettings {
    /// Pressure-velocity coupling.
    pub coupling: Coupling,
    /// Equation-of-state mode.
    pub mode: DensityMode,
    /// Gas.
    pub gas: IdealGas,
    /// Real-gas model (ADR 0007). When set it replaces the ideal-gas equation of state and enthalpy; `gas.cp` must
    /// equal its `cp0` (used for the energy diffusivity `k/cp`) and `gas.r` its `R_u/M`. Compressible mode only.
    pub real: Option<RealGas>,
    /// Dynamic viscosity (Pa s).
    pub mu: Property,
    /// Thermal conductivity (W/m/K).
    pub k: Property,
    /// Gravity (m/s^2).
    pub gravity: Vec3,
    /// Acceleration that drives the flow (m/s^2): a cell takes `rho` times it, in both modes (ADR 1887).
    pub body_force: Vec3,
    /// Thermodynamic pressure of the low-Mach mode at the start (Pa); also fixes the mass of a closed domain.
    pub reference_pressure: f64,
    /// Velocity under-relaxation.
    pub alpha_u: f64,
    /// Pressure under-relaxation.
    pub alpha_p: f64,
    /// Density under-relaxation.
    pub alpha_rho: f64,
    /// Energy under-relaxation.
    pub alpha_h: f64,
    /// Momentum convection scheme.
    pub convection: ConvScheme,
    /// Energy convection scheme.
    pub energy_convection: ConvScheme,
    /// Face-density scheme of the mass flux.
    pub density_scheme: DensityScheme,
    /// Limiter of the `linear_upwind` extrapolation in the convection of momentum and energy and in the density at the faces
    /// (ADR 1730); the laplacians keep the full gradient. Off by default (earlier results stay bit-identical).
    pub linear_upwind_limiter: Option<Limiter>,
    /// Reference cell and value when the pressure level is undetermined.
    pub p_ref: (usize, f64),
    /// H operator from the solved predictor.
    pub h_from_solution: bool,
    /// Component-consistent diagonal (ADR 0010): where the component diagonals differ (a symmetry plane puts its
    /// Dirichlet term on the normal component only) the H operator of component `k` gets `(a_P - a_k) u_k`, with `a_P`
    /// the mean of the component diagonals. Off by default (earlier results stay bit-identical).
    pub component_diag_correction: bool,
    /// Pressure coupling with each velocity component's own diagonal, `rAU_k = V / a_kk`, in place of the mean of the three
    /// (F-1228, ADR 1479; ADR 1196 for VOF). Needed where the diagonals differ much: a layer that is thin between two symmetry
    /// planes, such as a wedge, runs away without it. [`Self::component_diag_correction`] has no effect with it. Not available
    /// with gravity. Off by default (earlier results stay bit-identical).
    pub per_component_rau: bool,
    /// Keep the convective part of the momentum and energy diagonals (F-1623, ADR 1704): the inflow through zero-gradient
    /// boundary faces and `div(m)` of a cell with net outflow go to the right-hand side with the previous value. On the diagonal
    /// they cancel the outflow of the cell, and at the viscosity of a gas nothing is left to divide the pressure force by. Off by
    /// default (earlier results stay bit-identical).
    pub keep_diagonal: bool,
    /// Compressible mode: take the old upwind pressure of the linearised mass flux from the cell the matrix takes it from, by the
    /// sign of the previous flux (F-1624, ADR 1705). By the sign of the predicted flux, the default, the corrected flux of two
    /// cells does not close where the signs differ. Off by default (earlier results stay bit-identical).
    pub pressure_upwind_of_flux: bool,
    /// SIMPLEC: compensate the old-pressure part of `rAtU - rAU` also on the boundary faces whose flux the pressure sets
    /// (ADR 0102; here F-1623, ADR 1704 D4), so that the fixed point is that of SIMPLE with the same `alpha_u`. Off by default
    /// (earlier results stay bit-identical).
    pub boundary_compensation: bool,
    /// Steady runs without gravity: the cell velocity `HbyA - rAtU grad(p_old)` plus the change that the new pressure makes to the
    /// volume fluxes, reconstructed in the cell, in place of `HbyA - rAtU grad(p_new)` (ADR 0084; here F-1830, ADR 1886). Both are
    /// equal in a settled state. Off by default.
    pub reconstructed_correction: bool,
    /// Stagnation inlets.
    pub inlets: Vec<StagnationInlet>,
    /// Linear solver controls for momentum.
    pub momentum_solver: SolveControl,
    /// Linear solver controls for pressure.
    pub pressure_solver: SolveControl,
    /// Linear solver controls for energy.
    pub energy_solver: SolveControl,
    /// Uniform volumetric heat source (W/m^3).
    pub heat_source: f64,
    /// Viscous heating in the energy equation: the viscous work `div(tau . u)` (compressible mode) or the
    /// dissipation `tau : grad u` (low-Mach mode). Default off.
    pub viscous_heating: bool,
    /// Time marching for [`VarDensitySolver::advance`]; `None` keeps the steady kernel.
    pub transient: Option<TransientSettings>,
}

impl VdSettings {
    /// Defaults for a gas and coupling.
    pub fn new(gas: IdealGas, mu: Property, k: Property, coupling: Coupling) -> Self {
        let (alpha_u, alpha_p) = match coupling {
            Coupling::Simple => (0.7, 0.3),
            Coupling::Simplec => (0.9, 1.0),
        };
        VdSettings {
            coupling,
            mode: DensityMode::Compressible,
            gas,
            real: None,
            mu,
            k,
            gravity: [0.0; 3],
            body_force: [0.0; 3],
            reference_pressure: 101_325.0,
            alpha_u,
            alpha_p,
            alpha_rho: 1.0,
            alpha_h: 0.9,
            convection: ConvScheme::LinearUpwind,
            energy_convection: ConvScheme::LinearUpwind,
            density_scheme: DensityScheme::LinearUpwind,
            linear_upwind_limiter: None,
            p_ref: (0, 0.0),
            h_from_solution: true,
            component_diag_correction: false,
            per_component_rau: false,
            keep_diagonal: false,
            pressure_upwind_of_flux: false,
            boundary_compensation: false,
            reconstructed_correction: false,
            inlets: Vec::new(),
            momentum_solver: SolveControl {
                tol_abs: 1e-12,
                tol_rel: 1e-3,
                max_iter: 300,
            },
            pressure_solver: SolveControl {
                tol_abs: 1e-14,
                tol_rel: 1e-3,
                max_iter: 3000,
            },
            energy_solver: SolveControl {
                tol_abs: 1e-14,
                tol_rel: 1e-4,
                max_iter: 500,
            },
            heat_source: 0.0,
            viscous_heating: false,
            transient: None,
        }
    }
}

/// The state of the gas a turbulence model works on. Face arrays run over all faces, fluxes are positive out of the owner.
#[derive(Clone, Copy)]
pub struct GasState<'a> {
    /// Density of the cells (kg/m^3).
    pub rho: &'a [f64],
    /// Density of the faces.
    pub rho_face: &'a [f64],
    /// Laminar dynamic viscosity of the cells (Pa s).
    pub mu: &'a [f64],
    /// Laminar dynamic viscosity of the faces.
    pub mu_face: &'a [f64],
    /// Velocity.
    pub u: &'a VectorField,
    /// Mass flux of the faces (kg/s).
    pub mass_flux: &'a [f64],
}

/// An eddy-viscosity model that the solver asks at the start of every (inner) iteration (F-1503, ADR 1646).
pub trait EddyClosure: Send {
    /// A time step of size `dt` starts, at the density `rho`; the updates until the next call belong to it.
    fn begin_step(&mut self, dt: f64, scheme: TimeScheme, rho: &[f64]) -> Result<()>;
    /// One sweep of the model on the present state; returns its largest relative change.
    fn update(&mut self, gas: &GasState) -> f64;
    /// Dynamic eddy viscosity of the cells (Pa s).
    fn mu_t(&self) -> &[f64];
    /// Dynamic eddy viscosity of the faces, on a wall face the one that gives the wall shear.
    fn mu_t_faces(&self) -> Vec<f64>;
    /// What turbulence adds to the heat diffusivity `k/cp` of the faces (Pa s); `prandtl` is the laminar number of the faces.
    fn heat_faces(&self, prandtl: &[f64]) -> Vec<f64>;
}

/// What the closure gave for the iteration in progress.
struct Eddy {
    mu: Vec<f64>,
    heat_faces: Vec<f64>,
    change: f64,
}

/// Given sources of the momentum (N/m^3) and energy (W/m^3) equations of every cell, for manufactured solutions.
#[derive(Debug, Clone)]
pub struct CellSources {
    /// Force per volume.
    pub momentum: Vec<Vec3>,
    /// Heat per volume.
    pub energy: Vec<f64>,
}

/// Diagnostics of one iteration.
#[derive(Debug, Clone, Copy)]
pub struct VdInfo {
    /// Iteration number (1-based).
    pub iteration: usize,
    /// Largest velocity change.
    pub max_du: f64,
    /// Largest cell mass imbalance divided by `max(rho) * max|S|`.
    pub continuity: f64,
    /// Linear iterations on pressure.
    pub p_iters: usize,
    /// Normalised initial momentum residual.
    pub res_u: f64,
    /// Normalised initial pressure residual.
    pub res_p: f64,
    /// Normalised initial energy residual.
    pub res_h: f64,
}

/// Steady variable-density solver.
pub struct VarDensitySolver {
    /// Geometry.
    pub geom: Arc<FvGeometry>,
    /// Settings.
    pub settings: VdSettings,
    /// Velocity.
    pub u: VectorField,
    /// Pressure (absolute in compressible mode, dynamic in low-Mach mode).
    pub p: ScalarField,
    /// Temperature (carries the user's thermal boundary conditions).
    pub t: ScalarField,
    /// Cell density.
    pub rho: Vec<f64>,
    /// Mass flux (kg/s, positive out of the owner).
    pub phi: Vec<f64>,
    /// Thermodynamic pressure of the low-Mach mode; the mean by volume where the mesh has several spaces.
    pub p_th: f64,
    /// Mass of the closed domain (kg per unit depth of the mesh).
    pub mass: f64,
    /// Reference density removed from the body force (low-Mach mode).
    pub rho_ref: f64,
    /// Iteration diagnostics.
    pub history: Vec<VdInfo>,
    /// Turbulence model, shared with the caller; `None` (default) is laminar flow.
    pub closure: Option<Arc<Mutex<dyn EddyClosure>>>,
    /// Given sources; `None` by default.
    pub sources: Option<CellSources>,
    eddy: Option<Eddy>,
    h: ScalarField,
    iteration: usize,
    body_ratio: Vec<f64>,
    /// Volumetric flux of the previous iterate (deferred high-order density correction, transonic term).
    vflux: Vec<f64>,
    /// Inverse of `sum_f S S / |S|` per cell (face-to-cell vector reconstruction).
    rec_inv: Vec<[[f64; 3]; 3]>,
    /// The joined ends of a steady run (ADR 1887).
    seam: Option<Arc<Seam>>,
    /// Inlet values by patch ([`Self::set_inlet_values`]).
    inlet_values: Vec<(String, InletValues)>,
    /// Gas came in below the speed of sound through a boundary face with a zero-gradient velocity ([`Self::diagonal_hint`]).
    inflow_seen: bool,
    /// How the pressure solves of the present step or steady iteration ended, in their order (F-1646, ADR 1727 D1).
    pub pressure_ends: Vec<crate::pressure::PressureEnd>,
    /// What `keep_diagonal` added to the diagonal in the last inner iteration of a time step: velocity, then temperature.
    held: [Vec<f64>; 2],
    /// Simulation time of the transient run (s).
    pub time: f64,
    /// Converged time levels, newest first (at most two).
    levels: Vec<Level>,
    /// Step size of the last completed step (BDF2).
    dt_old: Option<f64>,
    /// Time-derivative coefficients `(c0, c1, c2)` of the step in progress.
    coef: Option<(f64, f64, f64)>,
    /// Data of the moving-mesh step in progress (F-1504, ADR 1663); `None` on a fixed mesh.
    moving: Option<moving::MovingStep>,
    /// Mesh flux of the last moving step; empty on a fixed mesh.
    mesh_flux: Vec<f64>,
    /// Work that the gas gave to the moving boundary in the last moving step (J per unit depth of the mesh, ADR 1663).
    pub wall_work: f64,
    /// Thermodynamic pressure of every space of a mesh with several ([`FvGeometry::spaces`]); empty with one.
    p_spaces: Vec<f64>,
    /// The last moving steps, for a step of another length (F-1655, ADR 1736).
    uneven: crate::uneven::StepWatch,
}

fn invert3(m: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let c = |i: usize, j: usize| {
        let (i1, i2, j1, j2) = ((i + 1) % 3, (i + 2) % 3, (j + 1) % 3, (j + 2) % 3);
        m[i1][j1] * m[i2][j2] - m[i1][j2] * m[i2][j1]
    };
    let det = m[0][0] * c(0, 0) + m[0][1] * c(0, 1) + m[0][2] * c(0, 2);
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = c(j, i) / det;
        }
    }
    r
}

fn mismatch(path: &str, reason: impl Into<String>) -> Error {
    Error::InvalidValue {
        path: path.into(),
        reason: reason.into(),
    }
}

impl VarDensitySolver {
    /// Create the solver; the initial density, the mass of the domain and the initial flux follow from the
    /// initial `p`, `T` and `u`.
    pub fn new(
        geom: Arc<FvGeometry>,
        u: VectorField,
        p: ScalarField,
        t: ScalarField,
        settings: VdSettings,
    ) -> Result<Self> {
        let n_spaces = geom.spaces.as_ref().map_or(1, |s| s.count());
        let p_th = vec![settings.reference_pressure; n_spaces];
        Self::with_levels(geom, u, p, t, settings, p_th)
    }

    /// [`Self::new`] with the thermodynamic pressure `p_th` of every space of the mesh.
    fn with_levels(
        geom: Arc<FvGeometry>,
        u: VectorField,
        p: ScalarField,
        t: ScalarField,
        settings: VdSettings,
        p_th: Vec<f64>,
    ) -> Result<Self> {
        let s = &settings;
        if !(s.gas.r > 0.0 && s.gas.cp > s.gas.r) {
            return Err(mismatch("gas", "needs R > 0 and cp > R"));
        }
        if s.per_component_rau && vec3::norm(s.gravity) > 0.0 {
            return Err(mismatch(
                "per_component_rau",
                "is not available with gravity (ADR 1479)",
            ));
        }
        if s.per_component_rau && vec3::norm(s.body_force) > 0.0 {
            return Err(mismatch("per_component_rau", "is not available with a body force"));
        }
        if let Some(rg) = &s.real {
            if s.mode != DensityMode::Compressible {
                return Err(mismatch("fluid.mode", "a real gas needs the compressible mode"));
            }
            if (rg.cp0 / s.gas.cp - 1.0).abs() > 1e-9 || (rg.r() / s.gas.r - 1.0).abs() > 1e-9 {
                return Err(mismatch(
                    "gas",
                    "the ideal-gas settings must carry cp0 and R_u/M of the real gas",
                ));
            }
        }
        if let Some(tr) = &s.transient {
            if tr.scheme == TimeScheme::CrankNicolson {
                return Err(mismatch(
                    "solver.time_scheme",
                    "Crank-Nicolson is not supported (euler or bdf2)",
                ));
            }
            if tr.max_inner < 1 {
                return Err(mismatch("fluid.inner_iterations", "needs at least one inner iteration"));
            }
        }
        if t.values.iter().any(|&x| x <= 0.0 || !x.is_finite()) {
            return Err(mismatch("temperature", "the temperature must be positive"));
        }
        let p_eos = |c: usize| match s.mode {
            DensityMode::Compressible => p.values[c],
            DensityMode::LowMach => p_th[geom.spaces.as_ref().map_or(0, |s| s.of[c])],
        };
        if (0..geom.n_cells()).any(|c| p_eos(c) <= 0.0 || !p_eos(c).is_finite()) {
            return Err(mismatch("pressure", "the absolute pressure must be positive"));
        }
        let rho: Vec<f64> = (0..geom.n_cells())
            .map(|c| match &s.real {
                Some(rg) => rg.rho(p_eos(c), t.values[c]),
                None => s.gas.rho(p_eos(c), t.values[c]),
            })
            .collect();
        let vol = geom.mesh.cell_volumes();
        let mass: f64 = rho.iter().zip(vol).map(|(r, v)| r * v).sum();
        let rho_ref = mass / vol.iter().sum::<f64>();
        let h = ScalarField::uniform("h0", &geom, 0.0);
        // a run in time keeps the plain lagged condition; `rcfd-api` refuses it
        let seam = match settings.transient {
            None => Seam::of(&geom).map_err(|e| mismatch("mesh", e))?,
            Some(_) => None,
        };
        if seam.is_some() && settings.per_component_rau {
            return Err(mismatch("per_component_rau", "is not available with joined ends"));
        }
        let mut sol = VarDensitySolver {
            geom,
            p_th: p_th[0],
            settings,
            u,
            p,
            t,
            rho,
            phi: Vec::new(),
            mass,
            rho_ref,
            history: Vec::new(),
            closure: None,
            sources: None,
            eddy: None,
            h,
            iteration: 0,
            body_ratio: Vec::new(),
            vflux: Vec::new(),
            rec_inv: Vec::new(),
            seam: seam.map(Arc::new),
            inlet_values: Vec::new(),
            inflow_seen: false,
            pressure_ends: Vec::new(),
            held: Default::default(),
            time: 0.0,
            levels: Vec::new(),
            dt_old: None,
            coef: None,
            moving: None,
            mesh_flux: Vec::new(),
            wall_work: 0.0,
            p_spaces: Vec::new(),
            uneven: Default::default(),
        };
        sol.set_levels(&p_th);
        sol.rec_inv = sol.build_reconstruction();
        sol.h.values = (0..sol.geom.n_cells())
            .map(|c| sol.h_static(sol.p.values[c], sol.t.values[c]) + 0.5 * vec3::dot(sol.u.values[c], sol.u.values[c]))
            .collect();
        for inl in &sol.settings.inlets {
            if sol.geom.mesh.patch(&inl.patch).is_none() {
                return Err(Error::PathNotFound(format!("patch {}", inl.patch)));
            }
        }
        let pbc = sol.effective_pbc();
        let rho_b = sol.boundary_density(&pbc, &sol.p.values.clone());
        sol.phi = sol.fixed_or_zero_flux(&pbc, &rho_b);
        // initial flux of the initial velocity field on the faces that are not prescribed
        let ub = sol.u.boundary_values(&sol.geom);
        let vol_flux = face_flux(&sol.geom, &sol.u.values, &ub);
        let rho_lin = sol.face_values(&sol.rho, &rho_b);
        sol.vflux = vec![0.0; sol.phi.len()];
        for f in 0..sol.phi.len() {
            let fixed = f >= sol.geom.n_internal && pbc.fixed_u[f - sol.geom.n_internal];
            if !sol.geom.empty[f] && !fixed {
                sol.vflux[f] = vol_flux[f];
                sol.phi[f] = rho_lin[f] * vol_flux[f];
            }
        }
        Ok(sol)
    }

    fn build_reconstruction(&self) -> Vec<[[f64; 3]; 3]> {
        let g = &self.geom;
        let mesh = &g.mesh;
        let sf = mesh.face_area_vectors();
        (0..g.n_cells())
            .map(|c| {
                let mut m = [[0.0; 3]; 3];
                for &f in mesh.cell_faces(c) {
                    if g.empty[f] {
                        continue;
                    }
                    let a = vec3::norm(sf[f]);
                    for i in 0..3 {
                        for j in 0..3 {
                            m[i][j] += sf[f][i] * sf[f][j] / a;
                        }
                    }
                }
                for k in 0..3 {
                    if !g.active[k] {
                        m[k][k] += 1.0;
                    }
                }
                invert3(m)
            })
            .collect()
    }

    /// Cell vector reconstructed from face quantities `ssf` (a force or velocity times area along `S`):
    /// `(sum S S/|S|)^-1 sum S/|S| ssf`. Exact for a uniform vector field and zero when every face quantity is zero.
    fn reconstruct(&self, ssf: &[f64]) -> Vec<Vec3> {
        let g = &self.geom;
        let mesh = &g.mesh;
        let sf = mesh.face_area_vectors();
        (0..g.n_cells())
            .map(|c| {
                let mut r = [0.0; 3];
                for &f in mesh.cell_faces(c) {
                    if g.empty[f] {
                        continue;
                    }
                    let a = vec3::norm(sf[f]);
                    for k in 0..3 {
                        r[k] += sf[f][k] / a * ssf[f];
                    }
                }
                let m = &self.rec_inv[c];
                [0, 1, 2].map(|i| m[i][0] * r[0] + m[i][1] * r[1] + m[i][2] * r[2])
            })
            .collect()
    }

    /// Initialise the pressure (and with it the density) to the hydrostatic state of the current temperature
    /// field: Picard iterations of `div(rho (f - grad p)) = 0` with the wall pressure gradients balancing the
    /// body force, the mass of the domain kept (compressible mode: the level follows from the mass; low-Mach mode:
    /// the dynamic pressure is pinned at the reference cell). The velocity is not changed.
    pub fn initialise_hydrostatic(&mut self, sweeps: usize) {
        let g = self.geom.clone();
        let mesh = &g.mesh;
        let n = g.n_cells();
        let vol = mesh.cell_volumes();
        let n_int = g.n_internal;
        if vec3::norm(self.settings.gravity) == 0.0 && vec3::norm(self.settings.body_force) == 0.0 {
            return;
        }
        let compressible = self.settings.mode == DensityMode::Compressible;
        for _ in 0..sweeps {
            let pbc = self.effective_pbc();
            let rho_b = self.boundary_density(&pbc, &self.p.values.clone());
            let Some(bf) = self.body(&rho_b) else { return };
            let rho_lin = self.face_values(&self.rho, &rho_b);
            let mut flux = vec![0.0; mesh.n_faces()];
            for f in 0..mesh.n_faces() {
                if !g.empty[f] && !(f >= n_int && pbc.fixed_u[f - n_int]) {
                    flux[f] = rho_lin[f] * bf.face[f];
                }
            }
            let div = divergence(&g, &flux);
            let mut pm: FvMatrix = laplacian(&g, &rho_lin, &pbc.coeffs, None);
            for (b, d) in pm.b.iter_mut().zip(&div) {
                *b -= d;
            }
            if !pbc.has_dirichlet() {
                let (cell, value) = self.settings.p_ref;
                let d = pm.a.diag[cell];
                pm.a.diag[cell] += d;
                pm.b[cell] += d * value;
            }
            let mut p = self.p.values.clone();
            let ctl = SolveControl {
                tol_abs: 1e-300,
                tol_rel: 1e-12,
                max_iter: 5000,
            };
            if pm.a.is_symmetric() && n > 2000 {
                pm.solve_amg(&mut p, &ctl);
            } else {
                pm.solve(&mut p, &ctl);
            }
            self.p.values = p;
            if compressible && !pbc.has_dirichlet() {
                let (mut num, mut den) = (0.0, 0.0);
                for c in 0..n {
                    let psi = self.psi_eos(self.p.values[c], self.t.values[c]);
                    num += vol[c] * psi * self.p.values[c];
                    den += vol[c] * psi;
                }
                let sh = (self.mass - num) / den;
                for pv in self.p.values.iter_mut() {
                    *pv += sh;
                }
            }
            if compressible {
                for c in 0..n {
                    self.rho[c] = self.rho_eos(self.p.values[c], self.t.values[c]);
                }
            }
        }
    }

    /// Density from the equation of state (ideal gas or the real-gas model).
    fn rho_eos(&self, p: f64, t: f64) -> f64 {
        match &self.settings.real {
            Some(rg) => rg.rho(p, t),
            None => self.settings.gas.rho(p, t),
        }
    }

    /// Compressibility `d rho/d p` at fixed temperature.
    fn psi_eos(&self, p: f64, t: f64) -> f64 {
        match &self.settings.real {
            Some(rg) => rg.psi(p, t),
            None => self.settings.gas.psi(t),
        }
    }

    /// Speed of sound.
    fn sound_speed_eos(&self, p: f64, t: f64) -> f64 {
        match &self.settings.real {
            Some(rg) => rg.sound_speed(p, t),
            None => self.settings.gas.sound_speed(t),
        }
    }

    /// Static specific enthalpy (J/kg): `cp T`, or `cp0 T` plus the departure for a real gas.
    fn h_static(&self, p: f64, t: f64) -> f64 {
        match &self.settings.real {
            Some(rg) => rg.h(p, t),
            None => self.settings.gas.cp * t,
        }
    }

    /// Temperature from the static enthalpy `h` at pressure `p` (`guess` for the real-gas Newton iteration).
    fn t_from_h_eos(&self, h: f64, p: f64, guess: f64) -> f64 {
        match &self.settings.real {
            Some(rg) => rg.t_from_h(h, p, guess).max(1.0),
            None => (h / self.settings.gas.cp).max(1.0),
        }
    }

    /// Whether no pressure boundary condition fixes the level.
    pub fn is_closed(&self) -> bool {
        !self.effective_pbc().has_dirichlet()
    }

    /// Mass flux through the faces of a patch (kg/s, positive out of the domain).
    pub fn mass_flow(&self, patch: &str) -> Result<f64> {
        let p = self
            .geom
            .mesh
            .patch(patch)
            .ok_or_else(|| Error::PathNotFound(format!("patch {patch}")))?;
        Ok(p.faces().map(|f| self.phi[f]).sum())
    }

    /// Largest relative change of the [`Self::closure`] in the last iteration; zero without one.
    pub fn closure_change(&self) -> f64 {
        self.eddy.as_ref().map_or(0.0, |e| e.change)
    }

    /// Ask the closure for the iteration in progress and add its eddy viscosity to the face viscosity `mu_f`.
    fn update_eddy(&mut self, t_face: &[f64], rho_b: &[f64], mu_f: &mut [f64]) {
        let Some(closure) = self.closure.clone() else { return };
        let s = &self.settings;
        let mu: Vec<f64> = self.t.values.iter().map(|&t| s.mu.at(t)).collect();
        let prandtl: Vec<f64> = t_face
            .iter()
            .zip(mu_f.iter())
            .map(|(&t, mu)| mu * s.gas.cp / s.k.at(t))
            .collect();
        let mut model = closure.lock().unwrap_or_else(PoisonError::into_inner);
        let change = model.update(&GasState {
            rho: &self.rho,
            rho_face: &self.face_values(&self.rho, rho_b),
            mu: &mu,
            mu_face: mu_f,
            u: &self.u,
            mass_flux: &self.phi,
        });
        for (mu, t) in mu_f.iter_mut().zip(model.mu_t_faces()) {
            *mu += t;
        }
        self.eddy = Some(Eddy {
            mu: model.mu_t().to_vec(),
            heat_faces: model.heat_faces(&prandtl),
            change,
        });
    }

    /// Conductive heat flow out of the domain through a patch (W per unit mesh depth): `-sum k(T_b) dT/dn |S|`
    /// with the boundary-face temperature `T_b`; with a [`Self::closure`] `k` has the turbulent part of the last iteration.
    pub fn heat_flow_out(&self, patch: &str) -> Result<f64> {
        let g = &self.geom;
        let p = g
            .mesh
            .patch(patch)
            .ok_or_else(|| Error::PathNotFound(format!("patch {patch}")))?;
        let coeffs = self.t.boundary_coeffs(g);
        let own = g.mesh.owner();
        let sf = g.mesh.face_area_vectors();
        // what the energy equation takes: with a closure the turbulent part too, for both parts of the flow
        let k_at = |f: usize, t: f64| {
            let mut k = self.settings.k.at(t);
            if let Some(e) = &self.eddy {
                k += self.settings.gas.cp * e.heat_faces[f];
            }
            k
        };
        let straight = -p
            .faces()
            .map(|f| {
                let c = &coeffs[f - g.n_internal];
                let tc = self.t.values[own[f]];
                k_at(f, c.value(tc)) * c.gradient(tc) * vec3::norm(sf[f])
            })
            .sum::<f64>();
        if !self.settings.energy_convection.needs_gradient() {
            return Ok(straight);
        }
        // F-1741, ADR 1797: the part along the wall that the slope from the cell centre holds on a slanted cell
        let grad = self.slope(&self.t.values, &self.t.boundary_values(g));
        let slanted = |f: usize| {
            let (c, tc, d) = (&coeffs[f - g.n_internal], self.t.values[own[f]], g.delta[f]);
            let s = vec3::sub(sf[f], vec3::scale(d, vec3::dot(sf[f], sf[f]) / vec3::dot(sf[f], d)));
            // the whole conductivity in this part too: the laminar one below times what the closure makes of it
            let whole = |t: f64| k_at(f, t) / self.settings.k.at(t);
            let s = self.eddy.as_ref().map_or(s, |_| vec3::scale(s, whole(c.value(tc))));
            let flat = vec3::norm(s) <= 1e-12 * vec3::norm(sf[f]);
            (c.a == 0.0 && !flat).then(|| self.settings.k.at(c.value(tc)) * vec3::dot(s, grad[own[f]]))
        };
        Ok(p.faces().filter_map(slanted).fold(straight, |q, s| q - s))
    }

    /// Mach number of every cell.
    pub fn mach(&self) -> Vec<f64> {
        (0..self.geom.n_cells())
            .map(|c| vec3::norm(self.u.values[c]) / self.sound_speed_eos(self.p.values[c], self.t.values[c]))
            .collect()
    }

    /// Total mass in the domain.
    pub fn total_mass(&self) -> f64 {
        self.rho
            .iter()
            .zip(self.geom.mesh.cell_volumes())
            .map(|(r, v)| r * v)
            .sum()
    }

    /// Absolute pressure of every cell (the thermodynamic pressure plus the dynamic one in low-Mach mode).
    pub fn absolute_pressure(&self) -> Vec<f64> {
        match self.settings.mode {
            DensityMode::Compressible => self.p.values.clone(),
            DensityMode::LowMach => {
                let of = |(c, d): (usize, &f64)| self.level_at(c) + d;
                self.p.values.iter().enumerate().map(of).collect()
            }
        }
    }

    /// Pressure conditions: the shared construction plus slip (symmetry) faces, which have a prescribed zero
    /// normal velocity also when the face is not axis-aligned.
    fn effective_pbc(&self) -> PressureBc {
        let g = &self.geom;
        let mut pbc = pressure_bc(g, &self.u, &self.p);
        for (pi, patch) in g.mesh.patches().iter().enumerate() {
            if self.u.bc(pi).type_name() == "symmetry" {
                for f in patch.faces() {
                    let i = f - g.n_internal;
                    pbc.fixed_u[i] = true;
                    pbc.coeffs[i] = FaceCoeffs {
                        a: 1.0,
                        b: 0.0,
                        c: 0.0,
                        d: 0.0,
                    };
                }
            }
        }
        pbc
    }

    /// Set the values of an inlet from the next iteration on (F-1588, ADR 1671). [`InletValues::Stagnation`] needs a
    /// [`StagnationInlet`] on the patch and one pair for each face, positive; [`InletValues::MassFlow`] a finite flux `>= 0`, and it takes
    /// the velocity (fixed) and the pressure (zero gradient) of the patch over.
    pub fn set_inlet_values(&mut self, patch: &str, values: InletValues) -> Result<()> {
        let g = self.geom.clone();
        let faces = g
            .mesh
            .patch(patch)
            .ok_or_else(|| Error::PathNotFound(format!("patch {patch}")))?
            .faces();
        let ok = match &values {
            InletValues::Stagnation(v) => {
                self.settings.inlets.iter().any(|i| i.patch == patch)
                    && v.len() == faces.len()
                    && v.iter().flatten().all(|x| x.is_finite() && *x > 0.0)
            }
            InletValues::MassFlow(m) => m.is_finite() && *m >= 0.0,
        };
        if !ok {
            return Err(Error::InvalidValue {
                path: format!("patch {patch}"),
                reason: "inlet values need a stagnation inlet with a positive pair for each face, or a mass flux >= 0"
                    .into(),
            });
        }
        let old = self.inlet_values.iter().position(|(p, _)| p == patch);
        if old.is_none() && matches!(values, InletValues::MassFlow(_)) {
            self.u.set_bc(&g, patch, Box::new(FixedValue::vector([0.0; 3])))?;
            self.p.set_bc(&g, patch, Box::new(crate::bc::ZeroGradient))?;
            if let (InletValues::MassFlow(m), None) = (&values, &self.settings.transient) {
                // the first iteration of a steady run has nothing but this inflow to hold the cells beside the inlet
                for f in faces {
                    self.phi[f] = -m * vec3::norm(g.mesh.face_area_vectors()[f]);
                }
            }
        }
        match old {
            Some(i) => self.inlet_values[i].1 = values,
            None => self.inlet_values.push((patch.into(), values)),
        }
        Ok(())
    }

    /// Total pressure and temperature of face `i` of a stagnation inlet.
    fn total_values(&self, inl: &StagnationInlet, i: usize) -> [f64; 2] {
        match self.inlet_values.iter().find(|(p, _)| *p == inl.patch) {
            Some((_, InletValues::Stagnation(v))) => v[i],
            _ => [inl.p0, inl.t0],
        }
    }

    /// The boundary faces with a given mass flux; empty without any.
    fn set_flow_faces(&self) -> Vec<bool> {
        let g = &self.geom;
        let mut out = Vec::new();
        for (patch, v) in &self.inlet_values {
            if let (InletValues::MassFlow(_), Some(p)) = (v, g.mesh.patch(patch)) {
                out.resize(g.mesh.n_boundary_faces(), false);
                p.faces().for_each(|f| out[f - g.n_internal] = true);
            }
        }
        out
    }

    /// Update the boundary conditions of stagnation inlets and mass flow inlets from the current owner-cell state.
    fn update_inlets(&mut self) {
        let g = self.geom.clone();
        let (cp, gamma) = (self.settings.gas.cp, self.settings.gas.gamma());
        let own = g.mesh.owner();
        for inl in self.settings.inlets.clone() {
            let patch = g.mesh.patch(&inl.patch).expect("checked in new");
            let (mut pv, mut tv) = (Vec::new(), Vec::new());
            for (i, f) in patch.faces().enumerate() {
                let uc = self.u.values[own[f]];
                let [p0, t0] = self.total_values(&inl, i);
                if let Some(rg) = &self.settings.real {
                    let (ps, ts) = rg.static_from_stagnation(p0, t0, 0.5 * vec3::dot(uc, uc));
                    tv.push([ts, 0.0, 0.0]);
                    pv.push([ps, 0.0, 0.0]);
                    continue;
                }
                let tb = (t0 - 0.5 * vec3::dot(uc, uc) / cp).max(0.05 * t0);
                tv.push([tb, 0.0, 0.0]);
                pv.push([p0 * (tb / t0).powf(gamma / (gamma - 1.0)), 0.0, 0.0]);
            }
            let _ = self
                .p
                .set_bc(&g, &inl.patch, Box::new(FixedValue(Profile::PerFace(pv))));
            let _ = self
                .t
                .set_bc(&g, &inl.patch, Box::new(FixedValue(Profile::PerFace(tv))));
        }
        for (name, v) in self.inlet_values.clone() {
            let (InletValues::MassFlow(flux), Some(patch)) = (v, g.mesh.patch(&name)) else {
                continue;
            };
            let rho_b = self.boundary_density(&self.effective_pbc(), &self.p.values);
            let uv = patch
                .faces()
                .map(|f| vec3::scale(g.normal(f), -flux / rho_b[f - g.n_internal]))
                .collect();
            let _ = self.u.set_bc(&g, &name, Box::new(FixedValue(Profile::PerFace(uv))));
        }
    }

    /// Boundary-face density from the boundary values of the pressure and temperature.
    fn boundary_density(&self, pbc: &PressureBc, p_cells: &[f64]) -> Vec<f64> {
        let g = &self.geom;
        let tb = self.t.boundary_values(g);
        let mut rho_b: Vec<f64> = match self.settings.mode {
            DensityMode::Compressible => {
                let pb = boundary_values_pbc(g, pbc, p_cells);
                (0..tb.len()).map(|i| self.rho_eos(pb[i], tb[i])).collect()
            }
            DensityMode::LowMach => {
                let own = &g.mesh.owner()[g.n_internal..];
                let of = |(&t, &c): (&f64, &usize)| self.settings.gas.rho(self.level_at(c), t);
                tb.iter().zip(own).map(of).collect()
            }
        };
        if let Some(seam) = &self.seam {
            seam.mean(&self.rho, g.n_internal, &mut rho_b);
        }
        rho_b
    }

    /// Cell values between the cells at the inner faces and the joined ends, the value of the cell at the other faces.
    fn between(&self, cells: &[f64]) -> Vec<f64> {
        let mut out = face_interpolate(&self.geom, cells);
        if let Some(seam) = &self.seam {
            seam.mean(cells, 0, &mut out);
        }
        out
    }

    /// The least-squares gradient, across the joined ends too.
    fn slope(&self, cells: &[f64], bvals: &[f64]) -> Vec<Vec3> {
        match &self.seam {
            Some(seam) => seam.gradient(&self.geom, cells, bvals),
            None => least_squares(&self.geom, cells, bvals),
        }
    }

    /// The joined face `f`, `None` for every other face.
    fn joined(&self, f: usize) -> Option<&SeamFace> {
        self.seam.as_ref()?.at(f.checked_sub(self.geom.n_internal)?)
    }

    /// Mass flux of the prescribed-velocity boundary faces (zero elsewhere).
    fn fixed_or_zero_flux(&self, pbc: &PressureBc, rho_b: &[f64]) -> Vec<f64> {
        let g = &self.geom;
        let mesh = &g.mesh;
        let sf = mesh.face_area_vectors();
        let ub = self.u.boundary_values(g);
        let vf = face_flux(g, &self.u.values, &ub);
        (0..mesh.n_faces())
            .map(|f| {
                if f < g.n_internal {
                    let w = g.weights[f];
                    let (o, n) = (mesh.owner()[f], mesh.neighbour()[f]);
                    (w * self.rho[o] + (1.0 - w) * self.rho[n]) * vf[f]
                } else if g.empty[f] {
                    0.0
                } else {
                    let i = f - g.n_internal;
                    let _ = pbc;
                    rho_b[i] * vec3::dot(ub[i], sf[f])
                }
            })
            .collect()
    }

    /// Face values (linear interpolation, boundary values given) of a cell field.
    fn face_values(&self, cells: &[f64], bvals: &[f64]) -> Vec<f64> {
        let g = &self.geom;
        let mut out = face_interpolate(g, cells);
        for (i, b) in bvals.iter().enumerate() {
            out[g.n_internal + i] = *b;
        }
        out
    }

    /// `grad` times its limiter factor in each cell where `linear_upwind` is limited, else `None` (ADR 1730).
    fn limited(&self, linear_upwind: bool, cells: &[f64], bvals: &[f64], grad: Option<&[Vec3]>) -> Option<Vec<Vec3>> {
        let kind = self.settings.linear_upwind_limiter.filter(|_| linear_upwind)?;
        let grad = grad?;
        let psi = limiter(&self.geom, cells, bvals, grad, kind);
        Some(grad.iter().zip(psi).map(|(g, k)| vec3::scale(*g, k)).collect())
    }

    /// Density at the faces for the explicit mass flux, upwinded with the sign of `q`.
    fn density_faces(&self, q: &[f64], rho_b: &[f64]) -> Vec<f64> {
        let least_squares = |_: &FvGeometry, cells: &[f64], bvals: &[f64]| self.slope(cells, bvals);
        let g = &self.geom;
        // ADR 1886: over the point neighbours where the geometry asks for it
        let least_squares = |g: &FvGeometry, cells: &[f64], bvals: &[f64]| {
            point_neighbour_gradient(g, ConvScheme::LinearUpwind, cells, bvals, &[])
                .unwrap_or_else(|| least_squares(g, cells, bvals))
        };
        let mesh = &g.mesh;
        let mut grad =
            (self.settings.density_scheme == DensityScheme::LinearUpwind).then(|| least_squares(g, &self.rho, rho_b));
        if let Some(limited) = self.limited(true, &self.rho, rho_b, grad.as_deref()) {
            grad = Some(limited);
        }
        (0..mesh.n_faces())
            .map(|f| {
                if let Some(e) = self.joined(f) {
                    return match (&self.settings.density_scheme, &grad) {
                        (DensityScheme::Upwind, _) => self.rho[e.upwind(q[f])],
                        (DensityScheme::LinearUpwind, Some(grad)) => e.upwind_value(e.out(q[f]), &self.rho, grad),
                        _ => rho_b[f - g.n_internal],
                    };
                }
                if f >= g.n_internal {
                    return rho_b[f - g.n_internal];
                }
                let (o, n) = (mesh.owner()[f], mesh.neighbour()[f]);
                let up = if q[f] >= 0.0 { o } else { n };
                match self.settings.density_scheme {
                    DensityScheme::Upwind => self.rho[up],
                    DensityScheme::Central => {
                        let w = g.weights[f];
                        w * self.rho[o] + (1.0 - w) * self.rho[n]
                    }
                    DensityScheme::LinearUpwind => {
                        let gr = grad.as_ref().expect("gradient")[up];
                        self.rho[up] + vec3::dot(gr, vec3::sub(mesh.face_centres()[f], mesh.cell_centres()[up]))
                    }
                }
            })
            .collect()
    }

    /// Thermodynamic-pressure and density update after pressure and energy changed.
    fn update_density(&mut self, first_relaxation: bool) {
        let n = self.geom.n_cells();
        let g = self.geom.clone();
        let vol = g.mesh.cell_volumes();
        let gas = self.settings.gas;
        let a = if first_relaxation { 1.0 } else { self.settings.alpha_rho };
        if self.settings.mode == DensityMode::LowMach {
            for s in self.without_level(&self.effective_pbc()) {
                let cells = (0..n).filter(|&c| self.space_of(c) == s);
                let inv_t: f64 = cells.map(|c| vol[c] / self.t.values[c]).sum();
                self.set_level(s, self.mass_target(s) * gas.r / inv_t);
            }
        }
        for c in 0..n {
            let pe = match self.settings.mode {
                DensityMode::Compressible => self.p.values[c],
                DensityMode::LowMach => self.level_at(c),
            };
            let target = self.rho_eos(pe, self.t.values[c]);
            self.rho[c] += a * (target - self.rho[c]);
        }
    }

    /// Set the energy-field boundary conditions from the thermal conditions on `t`.
    fn update_energy_bcs(&mut self) {
        let g = self.geom.clone();
        let cp = self.settings.gas.cp;
        let tc = self.t.boundary_coeffs(&g);
        let ub = self.u.boundary_values(&g);
        let own = g.mesh.owner();
        let pbv = self.p.boundary_values(&g);
        for patch in g.mesh.patches() {
            if patch.kind == rcfd_mesh::PatchKind::Empty || patch.kind == rcfd_mesh::PatchKind::Cyclic {
                continue;
            }
            let first = patch.faces().next();
            let Some(f0) = first else { continue };
            let stagnation = self.settings.inlets.iter().find(|i| i.patch == patch.name);
            if tc[f0 - g.n_internal].a == 0.0 {
                let vals = patch
                    .faces()
                    .enumerate()
                    .map(|(local, f)| {
                        let i = f - g.n_internal;
                        let kin = 0.5 * vec3::dot(ub[i], ub[i]);
                        let v = match stagnation {
                            Some(s) => {
                                let [p0, t0] = self.total_values(s, local);
                                self.h_static(p0, t0)
                            }
                            None => self.h_static(pbv[i], tc[i].value(self.t.values[own[f]])) + kin,
                        };
                        [v, 0.0, 0.0]
                    })
                    .collect();
                let _ = self
                    .h
                    .set_bc(&g, &patch.name, Box::new(FixedValue(Profile::PerFace(vals))));
            } else {
                // ADR 0009 section 5: the kinetic-energy diffusion is subtracted on every boundary face, so a
                // zero-conduction wall needs dh0/dn = cp dT/dn + (K_b - K_c)/dn. Transient / viscous-heating runs only.
                let k_fix = self.settings.transient.is_some()
                    || self.settings.viscous_heating
                    || vec3::norm(self.settings.body_force) > 0.0;
                let vals = patch
                    .faces()
                    .map(|f| {
                        let i = f - g.n_internal;
                        let mut grad = cp * tc[i].gradient(self.t.values[own[f]]);
                        if k_fix {
                            let uc = self.u.values[own[f]];
                            grad += (0.5 * vec3::dot(ub[i], ub[i]) - 0.5 * vec3::dot(uc, uc)) / g.dn[i];
                        }
                        [grad, 0.0, 0.0]
                    })
                    .collect();
                let _ = self
                    .h
                    .set_bc(&g, &patch.name, Box::new(FixedGradient(Profile::PerFace(vals))));
            }
        }
    }

    /// Viscous heating as an integrated cell source (W per unit mesh depth): the viscous work `div(tau . u)` of the
    /// total-enthalpy equation (`compressible`) or the dissipation `tau : grad u` of the temperature equation.
    fn viscous_source(&self, compressible: bool) -> Vec<f64> {
        let g = &self.geom;
        let mesh = &g.mesh;
        let n = g.n_cells();
        let vol = mesh.cell_volumes();
        let sf = mesh.face_area_vectors();
        let ub = self.u.boundary_values(g);
        let grad: Vec<Vec<Vec3>> = (0..3)
            .map(|k| {
                let cells: Vec<f64> = self.u.values.iter().map(|v| v[k]).collect();
                let bv: Vec<f64> = ub.iter().map(|v| v[k]).collect();
                green_gauss(g, &cells, &bv, 0)
            })
            .collect();
        // tau_ij = mu (d_i u_j + d_j u_i) - 2/3 mu div(u) delta_ij, with d_i u_j = grad[j][c][i]
        let tau: Vec<[[f64; 3]; 3]> = (0..n)
            .map(|c| {
                let mut mu = self.settings.mu.at(self.t.values[c]);
                if let Some(e) = &self.eddy {
                    mu += e.mu[c];
                }
                let div = grad[0][c][0] + grad[1][c][1] + grad[2][c][2];
                let mut t = [[0.0; 3]; 3];
                for i in 0..3 {
                    for j in 0..3 {
                        t[i][j] = mu * (grad[j][c][i] + grad[i][c][j]);
                    }
                    t[i][i] -= 2.0 / 3.0 * mu * div;
                }
                t
            })
            .collect();
        let mut src = vec![0.0; n];
        if !compressible {
            for c in 0..n {
                let mut phi = 0.0;
                for i in 0..3 {
                    for j in 0..3 {
                        phi += tau[c][i][j] * grad[j][c][i];
                    }
                }
                src[c] = phi * vol[c];
            }
            return src;
        }
        let work = |t: &[[f64; 3]; 3], u: Vec3| [0, 1, 2].map(|i| t[i][0] * u[0] + t[i][1] * u[1] + t[i][2] * u[2]);
        let w: Vec<Vec3> = (0..n).map(|c| work(&tau[c], self.u.values[c])).collect();
        for f in 0..mesh.n_faces() {
            if g.empty[f] {
                continue;
            }
            let o = mesh.owner()[f];
            if f < g.n_internal {
                let nb = mesh.neighbour()[f];
                let wt = g.weights[f];
                let wf = [0, 1, 2].map(|k| wt * w[o][k] + (1.0 - wt) * w[nb][k]);
                let flux = vec3::dot(wf, sf[f]);
                src[o] += flux;
                src[nb] -= flux;
            } else {
                let wb = match self.joined(f) {
                    Some(e) => [0, 1, 2].map(|k| e.w * w[o][k] + (1.0 - e.w) * w[e.other][k]),
                    None => work(&tau[o], ub[f - g.n_internal]),
                };
                src[o] += vec3::dot(wb, sf[f]);
            }
        }
        src
    }

    /// Transient accumulation, pressure work, heat source and viscous heating of the energy equation (ADR 0009).
    /// `m` is the matrix of the energy variable (`h0` in compressible mode, `T` in low-Mach mode, the latter divided by
    /// `cp`).
    fn add_energy_terms(&self, m: &mut FvMatrix, compressible: bool) {
        let g = &self.geom;
        let n = g.n_cells();
        let vol = g.mesh.cell_volumes();
        let s = &self.settings;
        let cp = s.gas.cp;
        let scale = if compressible { 1.0 } else { 1.0 / cp };
        if let Some((c0, c1, c2)) = self.coef {
            let l1 = &self.levels[0];
            let l2 = (c2 != 0.0).then(|| &self.levels[1]);
            // with several spaces the rise of the level of each, 0 where a pressure is given
            let rises = (self.geom.spaces.is_some() && !compressible).then(|| {
                let mut rises = vec![0.0; l1.p_levels.len()];
                for s in self.without_level(&self.effective_pbc()) {
                    let older = l2.map_or(0.0, |l| c2 * l.p_levels[s]);
                    rises[s] = c0 * self.level(s) + c1 * l1.p_levels[s] + older;
                }
                rises
            });
            let d_pth = c0 * self.p_th + c1 * l1.p_th + l2.map_or(0.0, |l| c2 * l.p_th);
            let closed_lowmach = !compressible && self.is_closed();
            // ADR 1663: the pressure term of a moving cell takes its old volume
            let vol_p = self.moving.as_ref().map_or(vol, |m| &m.vol_old);
            for c in 0..n {
                let (r2, e2, p2) = l2.map_or((0.0, 0.0, 0.0), |l| (l.rho[c], l.e[c], l.p[c]));
                m.a.diag[c] -= vol[c] * (c1 * l1.rho[c] + c2 * r2);
                m.b[c] -= vol[c] * (c1 * l1.rho[c] * l1.e[c] + c2 * r2 * e2);
                if compressible {
                    m.b[c] += vol_p[c] * (c0 * self.p.values[c] + c1 * l1.p[c] + c2 * p2);
                } else if let Some(rises) = &rises {
                    m.b[c] += vol_p[c] * rises[self.space_of(c)] * scale;
                } else if closed_lowmach {
                    m.b[c] += vol_p[c] * d_pth * scale;
                }
            }
        }
        if compressible {
            self.add_pressure_work(m);
        }
        if s.heat_source != 0.0 {
            for c in 0..n {
                m.b[c] += vol[c] * s.heat_source * scale;
            }
        }
        if s.viscous_heating {
            let v = self.viscous_source(compressible);
            for c in 0..n {
                m.b[c] += v[c] * scale;
            }
            if compressible && vec3::norm(s.body_force) > 0.0 {
                for c in 0..n {
                    m.b[c] += vol[c] * self.drive_power(c);
                }
            }
        }
    }

    /// Take the convective terms that weaken the diagonal of `m` as [`VdSettings::keep_diagonal`] says, for the variable with
    /// the values `cells` and the conditions `bc`; `div` is the net outflow `div(m)` of each cell. Returns what a time step holds
    /// back with it, per cell; empty otherwise.
    fn balance_diagonal(&self, m: &mut FvMatrix, cells: &[f64], bc: &[FaceCoeffs], div: &[f64]) -> Vec<f64> {
        let keep = self.settings.keep_diagonal;
        let mut held = if keep && self.coef.is_some() {
            m.a.diag.clone()
        } else {
            Vec::new()
        };
        if keep {
            lag_boundary_inflow(&self.geom, &self.phi, cells, bc, m);
        }
        for c in 0..div.len() {
            if keep && div[c] > 0.0 {
                m.b[c] += div[c] * cells[c];
            } else {
                m.a.diag[c] -= div[c];
            }
        }
        for (c, h) in held.iter_mut().enumerate() {
            *h = m.a.diag[c] - (*h - div[c]);
        }
        held
    }

    /// The largest part of a change `step[c]` that the diagonal `held` still holds back, as (cell, part).
    fn left_of(&self, held: &[f64], step: impl Fn(usize) -> f64) -> (usize, f64) {
        let c0 = self.coef.map_or(1.0, |c| c.0);
        let vol = self.geom.mesh.cell_volumes();
        held.iter()
            .enumerate()
            .map(|(c, d)| (c, d.max(0.0) * step(c) / (self.rho[c] * vol[c] * c0)))
            .fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a })
    }

    /// Note an inflow through a boundary face whose velocity follows the cell (`bc`), while the state is still a sane one.
    fn note_inflow(&mut self, bc: &[FaceCoeffs], rho_b: &[f64]) {
        if self.inflow_seen || self.settings.keep_diagonal {
            return;
        }
        let g = &self.geom;
        self.inflow_seen = bc.iter().enumerate().any(|(i, co)| {
            let f = g.n_internal + i;
            if g.empty[f] || g.coupled_face[i] || co.a == 0.0 || self.phi[f] >= 0.0 {
                return false;
            }
            let c = g.mesh.owner()[f];
            let speed = -self.phi[f] / (rho_b[i] * vec3::norm(g.mesh.face_area_vectors()[f]));
            speed < self.sound_speed_eos(self.p.values[c], self.t.values[c])
        });
    }

    /// A steady SIMPLEC solver without [`VdSettings::boundary_compensation`] whose boundary sets the pressure somewhere.
    pub fn uncompensated_outlet(&self) -> bool {
        let s = &self.settings;
        if s.coupling != Coupling::Simplec || s.boundary_compensation || s.transient.is_some() {
            return false;
        }
        let pbc = pressure_bc(&self.geom, &self.u, &self.p);
        (0..pbc.coeffs.len())
            .filter(|&i| !self.geom.empty[self.geom.n_internal + i] && pbc.coupled[i].is_none())
            .any(|i| !pbc.fixed_u[i] && pbc.coeffs[i].c != 0.0)
    }

    /// Why [`VdSettings::keep_diagonal`] may help a run that diverged without it: gas came in through a boundary with a
    /// zero-gradient velocity, or the convection scheme is above first order. `None` otherwise, and with the setting on.
    pub fn diagonal_hint(&self) -> Option<&'static str> {
        if self.settings.keep_diagonal {
            None
        } else if self.inflow_seen {
            Some("gas came in through a boundary with zero-gradient velocity")
        } else if self.settings.convection != ConvScheme::Upwind {
            Some("the convection scheme is above first order and the start may not balance the mass of each cell")
        } else {
            None
        }
    }

    /// Mass the closed space `s` must hold after the iteration in progress: the initial mass for the steady kernel, the
    /// discrete balance `(-sum_boundary m_f - c1 M^n - c2 M^(n-1))/c0` of the cell equations in a transient step.
    fn mass_target(&self, s: usize) -> f64 {
        let Some((c0, c1, c2)) = self.coef else {
            return if self.geom.spaces.is_some() {
                self.masses()[s]
            } else {
                self.mass
            };
        };
        let g = &self.geom;
        let mb: f64 = (g.n_internal..g.mesh.n_faces())
            .filter(|&f| !g.empty[f] && self.space_of(g.mesh.owner()[f]) == s)
            .map(|f| self.phi[f])
            .sum();
        let m2 = if c2 != 0.0 { self.levels[1].mass[s] } else { 0.0 };
        (-mb - c1 * self.levels[0].mass[s] - c2 * m2) / c0
    }

    fn snapshot(&self) -> Level {
        Level {
            rho: self.rho.clone(),
            u: self.u.values.clone(),
            e: if self.settings.mode == DensityMode::Compressible {
                self.h.values.clone()
            } else {
                self.t.values.clone()
            },
            p: self.absolute_pressure(),
            p_th: self.p_th,
            p_levels: self.p_levels(),
            phi: self.phi.clone(),
            mass: self.masses(),
        }
    }

    /// Advance one time step of size `dt` (ADR 0009): SIMPLE-inner iterations at the new time level until the
    /// iterate stops changing (`TransientSettings::tol`) or `max_inner` is reached.
    pub fn advance(&mut self, dt: f64) -> Result<StepInfo> {
        let tr = self
            .settings
            .transient
            .ok_or_else(|| mismatch("solver.algorithm", "advance needs VdSettings::transient"))?;
        if !(dt > 0.0 && dt.is_finite()) {
            return Err(mismatch("solver.dt", "the time step must be positive"));
        }
        if self.moving.is_none() && !self.mesh_flux.is_empty() {
            return Err(mismatch(
                "dynamic_mesh.enabled",
                "the mesh of this solver moves: take every step with advance_moving",
            ));
        }
        if let Some(closure) = &self.closure {
            let mut model = closure.lock().unwrap_or_else(PoisonError::into_inner);
            model.begin_step(dt, tr.scheme, &self.rho)?;
        }
        if self.levels.is_empty() {
            let snap = self.snapshot();
            self.levels.push(snap);
        }
        self.coef = Some(match (tr.scheme, self.levels.len(), self.dt_old) {
            (TimeScheme::Bdf2, 2.., Some(dt_old)) => {
                let r = dt / dt_old;
                (
                    (1.0 + 2.0 * r) / ((1.0 + r) * dt),
                    -(1.0 + r) / dt,
                    r * r / ((1.0 + r) * dt),
                )
            }
            _ => (1.0 / dt, -1.0 / dt, 0.0),
        });
        let max_of = |v: &[f64]| v.iter().cloned().fold(0.0, f64::max);
        self.pressure_ends.clear();
        let mut inner = 0;
        let mut change = f64::INFINITY;
        let mut last = None;
        let keep = self.settings.keep_diagonal;
        let start = (self.u.values.clone(), self.t.values.clone());
        let mut changes: Vec<[f64; 2]> = Vec::new();
        let mut reference = [0.0; 2];
        let mut held_back = None;
        while inner < tr.max_inner {
            let (pa0, t0, u0) = (self.absolute_pressure(), self.t.values.clone(), self.u.values.clone());
            let info = self.iterate();
            inner += 1;
            let pa = self.absolute_pressure();
            let a_max = (0..self.geom.n_cells())
                .map(|c| self.sound_speed_eos(self.p.values[c], self.t.values[c]))
                .fold(0.0, f64::max);
            let dp = pa.iter().zip(&pa0).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max) / max_of(&pa);
            let dtemp = self
                .t
                .values
                .iter()
                .zip(&t0)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f64::max)
                / max_of(&self.t.values);
            let du = self
                .u
                .values
                .iter()
                .zip(&u0)
                .map(|(a, b)| vec3::norm(vec3::sub(*a, *b)))
                .fold(0.0, f64::max)
                / a_max;
            change = dp.max(dtemp).max(du);
            changes.push([du * a_max, dtemp * max_of(&self.t.values)]);
            reference = [a_max, max_of(&self.t.values)];
            if keep {
                let (us, ts) = &start;
                // ADR 1704 D5a, D6a: the change of one iteration does not show what is held back
                let (u, t) = (&self.u.values, &self.t.values);
                let apart = |a: &[Vec3], b: &[Vec3], c: usize| vec3::norm(vec3::sub(a[c], b[c]));
                let ref_t = max_of(t);
                let (cu, lu) = self.left_of(&self.held[0], |c| apart(u, &u0, c));
                let (ct, lt) = self.left_of(&self.held[1], |c| (t[c] - t0[c]).abs());
                let step_u = (0..u.len()).map(|c| apart(u, us, c)).fold(0.0, f64::max);
                let step_t = t.iter().zip(ts).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
                held_back = [
                    ("velocity", cu, lu, a_max, step_u),
                    ("temperature", ct, lt, ref_t, step_t),
                ]
                .into_iter()
                .filter(|&(_, _, left, by, step)| left > LAG_SHARE * step.max(tr.tol * by))
                .map(|(quantity, cell, left, by, _)| HeldBack {
                    quantity,
                    cell,
                    left,
                    relative: left / by,
                })
                .max_by(|a, b| a.relative.total_cmp(&b.relative));
                change = change.max(lu / a_max).max(lt / ref_t);
            }
            if self.closure.is_some() {
                // the sweeps of the closure hold nothing back in the sense of D5a: they take the whole mass balance out
                change = change.max(self.closure_change());
            }
            last = Some(info);
            if !change.is_finite() || (change < tr.tol && held_back.is_none()) {
                break;
            }
        }
        let rest = (!keep && change < tr.tol).then(|| {
            let (us, ts) = &start;
            let (u, t) = (&self.u.values, &self.t.values);
            let step_u = u.iter().zip(us).map(|(a, b)| vec3::norm(vec3::sub(*a, *b)));
            let step_t = t.iter().zip(ts).map(|(a, b)| (a - b).abs());
            let step = [step_u.fold(0.0, f64::max), step_t.fold(0.0, f64::max)];
            [0, 1].map(|i| InnerRest {
                quantity: ["velocity", "temperature"][i],
                step: step[i],
                left: rest_after(changes.iter().map(|c| c[i])).min(step[i]),
                reference: reference[i],
            })
        });
        let snap = self.snapshot();
        self.levels.insert(0, snap);
        self.levels.truncate(2);
        self.dt_old = Some(dt);
        self.coef = None;
        self.time += dt;
        Ok(StepInfo {
            time: self.time,
            inner,
            change,
            converged: change < tr.tol && held_back.is_none(),
            last: last.expect("max_inner >= 1"),
            held_back,
            rest,
        })
    }

    /// One energy sweep (total enthalpy or temperature); returns the normalised residual.
    fn solve_energy(&mut self) -> f64 {
        let g = self.geom.clone();
        let mesh = &g.mesh;
        let n = g.n_cells();
        let s = self.settings.clone();
        let compressible = s.mode == DensityMode::Compressible;
        if compressible {
            self.update_energy_bcs();
        }
        let (field_bc, cells): (Vec<FaceCoeffs>, Vec<f64>) = if compressible {
            (self.h.boundary_coeffs(&g), self.h.values.clone())
        } else {
            (self.t.boundary_coeffs(&g), self.t.values.clone())
        };
        let bvals: Vec<f64> = (0..field_bc.len())
            .map(|i| field_bc[i].value(cells[mesh.owner()[g.n_internal + i]]))
            .collect();
        let least_squares = |_: &FvGeometry, cells: &[f64], bvals: &[f64]| self.slope(cells, bvals);
        let mut grad = s
            .energy_convection
            .needs_gradient()
            .then(|| least_squares(&g, &cells, &bvals));
        // ADR 1886: over the point neighbours where the geometry asks for it; the diffusion keeps the one over the faces
        let near = point_neighbour_gradient(&g, s.energy_convection, &cells, &bvals, &[]).and_then(|w| grad.replace(w));
        // diffusivity k/cp at faces
        let tb = self.t.boundary_values(&g);
        let tf = self.face_values(&self.t.values, &tb);
        let gamma: Vec<f64> = tf.iter().map(|&t| s.k.at(t) / s.gas.cp).collect();
        let limited = self.limited(
            s.energy_convection == ConvScheme::LinearUpwind,
            &cells,
            &bvals,
            grad.as_deref(),
        );
        // the eddy part of the heat diffusivity
        let mut gamma = gamma;
        if let Some(e) = &self.eddy {
            for (g, t) in gamma.iter_mut().zip(&e.heat_faces) {
                *g += t;
            }
        }
        let mut m = convection(
            &g,
            &self.phi,
            &cells,
            &field_bc,
            s.energy_convection,
            limited.as_deref().or(grad.as_deref()),
        );
        m.add(&laplacian(&g, &gamma, &field_bc, near.as_deref().or(grad.as_deref())));
        if let Some(seam) = &self.seam {
            seam.add_explicit(
                &mut m.b,
                &self.phi,
                &gamma,
                &cells,
                s.energy_convection,
                limited.as_deref().or(grad.as_deref()),
                near.as_deref().or(grad.as_deref()),
            );
        }
        let div = divergence(&g, &self.phi);
        self.held[1] = self.balance_diagonal(&mut m, &cells, &field_bc, &div);
        if compressible {
            // diffusion of the kinetic energy: -div(Gamma grad K) on the right-hand side
            let kin: Vec<f64> = self.u.values.iter().map(|v| 0.5 * vec3::dot(*v, *v)).collect();
            let ub = self.u.boundary_values(&g);
            let sf = mesh.face_area_vectors();
            for f in 0..mesh.n_faces() {
                if g.empty[f] {
                    continue;
                }
                if f < g.n_internal {
                    let (o, nb) = (mesh.owner()[f], mesh.neighbour()[f]);
                    let flux = gamma[f] * g.lap_coeff[f] * (kin[nb] - kin[o]);
                    m.b[o] -= flux;
                    m.b[nb] += flux;
                } else {
                    let i = f - g.n_internal;
                    let o = mesh.owner()[f];
                    if let Some(e) = self.joined(f) {
                        m.b[o] -= gamma[f] * e.lap * (kin[e.other] - kin[o]);
                        continue;
                    }
                    let kb = 0.5 * vec3::dot(ub[i], ub[i]);
                    m.b[o] -= gamma[f] * vec3::norm(sf[f]) * (kb - kin[o]) / g.dn[i];
                }
            }
        }
        if self.coef.is_some() || s.heat_source != 0.0 || s.viscous_heating {
            self.add_energy_terms(&mut m, compressible);
        }
        if let Some(src) = &self.sources {
            let scale = if compressible { 1.0 } else { 1.0 / s.gas.cp };
            for (b, (q, v)) in m.b.iter_mut().zip(src.energy.iter().zip(mesh.cell_volumes())) {
                *b += q * v * scale;
            }
        }
        let seam = self.seam.as_ref().map(|seam| (seam, seam.links(&self.phi, &gamma)));
        let res = match &seam {
            Some((seam, links)) => {
                let res = seam.residual(&m, links, &cells);
                seam.dominate(&mut m, &cells, links);
                res
            }
            None => normalised_residual(&m, &cells),
        };
        m.relax(s.alpha_h, &cells);
        let mut x = cells;
        match &seam {
            Some((seam, links)) => seam.solve(&m, links, &mut x, &s.energy_solver),
            None => m.solve(&mut x, &s.energy_solver),
        };
        if compressible {
            self.h.values = x;
            for c in 0..n {
                let kin = 0.5 * vec3::dot(self.u.values[c], self.u.values[c]);
                self.t.values[c] = self.t_from_h_eos(self.h.values[c] - kin, self.p.values[c], self.t.values[c]);
            }
        } else {
            self.t.values = x.iter().map(|&v| v.max(1.0)).collect();
        }
        res
    }

    /// Run one iteration.
    pub fn iterate(&mut self) -> VdInfo {
        let g = self.geom.clone();
        let mesh = &g.mesh;
        let n = g.n_cells();
        let vol = mesh.cell_volumes();
        let sf = mesh.face_area_vectors();
        let n_int = g.n_internal;
        let s = self.settings.clone();
        let compressible = s.mode == DensityMode::Compressible;
        self.iteration += 1;
        let u_old = self.u.values.clone();
        let p_old = self.p.values.clone();
        // transient step in progress: time-derivative coefficients and the converged old levels (ADR 0009)
        let coef = self.coef;
        let levels: Vec<Level> = if coef.is_some() {
            self.levels.clone()
        } else {
            Vec::new()
        };

        self.update_inlets();
        let mut pbc = self.effective_pbc();
        let rho_b = self.boundary_density(&pbc, &p_old);
        let tb = self.t.boundary_values(&g);
        let t_face = self.face_values(&self.t.values, &tb);
        let mut mu_f: Vec<f64> = t_face.iter().map(|&t| s.mu.at(t)).collect();
        self.update_eddy(&t_face, &rho_b, &mut mu_f);

        // body force per unit volume
        let body = self.body(&rho_b);
        // matrix coefficients: prescribed-velocity faces carry a fixed flux, so no pressure-gradient flux there
        let pbc_mat = pbc.clone();
        if let Some(bf) = &body {
            for i in 0..pbc.coeffs.len() {
                if pbc.fixed_u[i] && pbc.coupled[i].is_none() {
                    let f = n_int + i;
                    let ratio = self.body_ratio.get(mesh.owner()[f]).copied().unwrap_or(1.0);
                    let gradient = ratio * bf.face[f] / vec3::norm(sf[f]).max(1e-300);
                    pbc.coeffs[i] = FaceCoeffs {
                        a: 1.0,
                        b: g.dn[i] * gradient,
                        c: 0.0,
                        d: gradient,
                    };
                }
            }
        }
        self.add_wall_gradients(&mut pbc);

        // ---- momentum predictor ----------------------------------------------------------
        let p_bvals = boundary_values_pbc(&g, &pbc, &p_old);
        let grad_p = green_gauss(&g, &p_old, &p_bvals, 0);
        // With a body force the pressure gradient and the force enter the momentum source as one face-based
        // (balanced) quantity, reconstructed to the cell: a hydrostatic state then has exactly zero source.
        let balanced: Option<Vec<Vec3>> = body.as_ref().map(|bf| {
            let mut ssf = vec![0.0; mesh.n_faces()];
            for f in 0..mesh.n_faces() {
                if g.empty[f] {
                    continue;
                }
                ssf[f] = if f < n_int {
                    bf.face[f] - g.lap_coeff[f] * (p_old[mesh.neighbour()[f]] - p_old[mesh.owner()[f]])
                } else if pbc.fixed_u[f - n_int] {
                    0.0
                } else {
                    bf.face[f] - vec3::norm(sf[f]) * pbc.coeffs[f - n_int].gradient(p_old[mesh.owner()[f]])
                };
            }
            self.reconstruct(&ssf)
        });
        let div_phi = divergence(&g, &self.phi);
        let seam = self.seam.clone();
        let links = seam.as_ref().map_or(Vec::new(), |seam| seam.links(&self.phi, &mu_f));
        let mut inlet_u: Vec<(usize, Vec3)> = Vec::new();
        for inl in &s.inlets {
            if let Some(patch) = mesh.patch(&inl.patch) {
                for f in patch.faces() {
                    let i = f - n_int;
                    let speed = self.phi[f] / (rho_b[i] * vec3::norm(sf[f])).max(1e-300);
                    let nhat = vec3::scale(sf[f], 1.0 / vec3::norm(sf[f]));
                    inlet_u.push((i, vec3::scale(nhat, speed)));
                }
            }
        }
        let mut a_p = vec![0.0; n];
        let mut h = vec![[0.0; 3]; n];
        let mut h1 = vec![0.0; n];
        let mut n_active = 0.0;
        let mut res_u: f64 = 0.0;
        let mut comp_diag: Vec<Vec<f64>> = vec![Vec::new(); 3];
        let mut comp_x: Vec<Vec<f64>> = vec![Vec::new(); 3];
        // ADR 1479: rAU_k and rAtU_k of each component, zero for an inactive one
        let mut own_rau = s.per_component_rau.then(|| [vec![[0.0; 3]; n], vec![[0.0; 3]; n]]);
        let ub = self.u.boundary_values(&g);
        for k in 0..3 {
            if !g.active[k] {
                continue;
            }
            n_active += 1.0;
            let cells: Vec<f64> = u_old.iter().map(|v| v[k]).collect();
            let mut bc = self.u.boundary_coeffs(&g, k);
            let mut bvals: Vec<f64> = ub.iter().map(|v| v[k]).collect();
            // stagnation inlets: the inflow velocity follows the mass flux (explicit, like OpenFOAM's
            // pressureInletVelocity); an implicit zero-gradient inflow would remove the convective diagonal
            for &(i, v) in &inlet_u {
                bc[i] = FaceCoeffs::from_value(0.0, v[k], g.dn[i]);
                bvals[i] = v[k];
            }
            self.note_inflow(&bc, &rho_b);
            let mut grad = s.convection.needs_gradient().then(|| self.slope(&cells, &bvals));
            // ADR 1886: as in the energy equation
            let turned = turned_component(&g, |c| u_old[c], k);
            let near =
                point_neighbour_gradient(&g, s.convection, &cells, &bvals, &turned).and_then(|w| grad.replace(w));
            let limited = self.limited(
                s.convection == ConvScheme::LinearUpwind,
                &cells,
                &bvals,
                grad.as_deref(),
            );
            let mut m = convection(
                &g,
                &self.phi,
                &cells,
                &bc,
                s.convection,
                limited.as_deref().or(grad.as_deref()),
            );
            m.add(&laplacian(&g, &mu_f, &bc, near.as_deref().or(grad.as_deref())));
            if let Some(seam) = &seam {
                seam.add_explicit(
                    &mut m.b,
                    &self.phi,
                    &mu_f,
                    &cells,
                    s.convection,
                    limited.as_deref().or(grad.as_deref()),
                    near.as_deref().or(grad.as_deref()),
                );
            }
            let held = self.balance_diagonal(&mut m, &cells, &bc, &div_phi);
            if n_active == 1.0 {
                self.held[0] = held;
            } else {
                self.held[0].iter_mut().zip(&held).for_each(|(a, b)| *a = a.max(*b));
            }
            if let Some(src) = &self.sources {
                for (b, (q, v)) in m.b.iter_mut().zip(src.momentum.iter().zip(vol)) {
                    *b += q[k] * v;
                }
            }
            if let Some(seam) = &seam {
                seam.dominate(&mut m, &cells, &links);
            }
            if let Some((_c0, c1, c2)) = coef {
                // V [c1 rho^n (u^n - u) + c2 rho^(n-1) (u^(n-1) - u)]: the accumulation with the continuity error removed
                let l1 = &levels[0];
                let l2 = (c2 != 0.0).then(|| &levels[1]);
                for c in 0..n {
                    let (r2, u2) = l2.map_or((0.0, 0.0), |l| (l.rho[c], l.u[c][k]));
                    m.a.diag[c] -= vol[c] * (c1 * l1.rho[c] + c2 * r2);
                    m.b[c] -= vol[c] * (c1 * l1.rho[c] * l1.u[c][k] + c2 * r2 * u2);
                }
                if let Some(q) = self.moving.as_ref().and_then(|mv| mv.shift.as_ref()) {
                    // `c1` is `-1/dt`: the moving step is implicit Euler
                    q.add_to(&mut m, vol, k, -1.0 / c1);
                }
            }
            m.relax(s.alpha_u, &cells);
            if s.component_diag_correction {
                comp_diag[k] = m.a.diag.clone();
            }
            let mut hk = m.a.h_operator(&cells, &m.b);
            let mut off = m.a.off_diag_abs_sum();
            if let Some(seam) = &seam {
                seam.add_off(&mut off, &links);
            }
            if let Some([au, atu]) = &mut own_rau {
                for c in 0..n {
                    let a = m.a.diag[c];
                    au[c][k] = vol[c] / a;
                    atu[c][k] = match s.coupling {
                        Coupling::Simple => au[c][k],
                        Coupling::Simplec => vol[c] / (a - off[c]).max(1e-3 * a),
                    };
                }
            }
            for c in 0..n {
                a_p[c] += m.a.diag[c];
                h1[c] += off[c];
            }
            let mut sys = m.clone();
            for c in 0..n {
                match &balanced {
                    Some(bal) => sys.b[c] += vol[c] * bal[c][k],
                    None => sys.b[c] -= vol[c] * grad_p[c][k],
                }
            }
            res_u = res_u.max(match &seam {
                Some(seam) => seam.residual(&sys, &links, &cells),
                None => normalised_residual(&sys, &cells),
            });
            let mut x = cells;
            match &seam {
                Some(seam) => seam.solve(&sys, &links, &mut x, &s.momentum_solver),
                None => sys.solve(&mut x, &s.momentum_solver),
            };
            if s.h_from_solution {
                hk = m.a.h_operator(&x, &m.b);
                for (e, l) in seam.iter().flat_map(|seam| &seam.faces).zip(&links) {
                    // `m.b` holds the partner's speed before the solve
                    hk[e.own] -= l * (x[e.other] - u_old[e.other][k]);
                }
            }
            if s.component_diag_correction {
                comp_x[k] = if s.h_from_solution {
                    x.clone()
                } else {
                    u_old.iter().map(|v| v[k]).collect()
                };
            }
            for c in 0..n {
                h[c][k] = hk[c];
                self.u.values[c][k] = x[c];
            }
        }
        for c in 0..n {
            a_p[c] /= n_active;
            h1[c] /= n_active;
        }
        if s.component_diag_correction && own_rau.is_none() {
            // ADR 0010: make H consistent with the component-averaged diagonal a_P
            let ks: Vec<usize> = (0..3).filter(|&k| g.active[k]).collect();
            for c in 0..n {
                if ks
                    .iter()
                    .any(|&k| comp_diag[k][c].to_bits() != comp_diag[ks[0]][c].to_bits())
                {
                    for &k in &ks {
                        h[c][k] += (a_p[c] - comp_diag[k][c]) * comp_x[k][c];
                    }
                }
            }
        }

        // ---- pressure equation -------------------------------------------------------------
        let r_au: Vec<f64> = (0..n).map(|c| vol[c] / a_p[c]).collect();
        let r_atu: Vec<f64> = match s.coupling {
            Coupling::Simple => r_au.clone(),
            Coupling::Simplec => (0..n).map(|c| vol[c] / (a_p[c] - h1[c]).max(1e-3 * a_p[c])).collect(),
        };
        self.body_ratio = (0..n).map(|c| r_au[c] / r_atu[c]).collect();
        let hby_a0: Vec<Vec3> = (0..n)
            .map(|c| {
                let mut v = [0.0; 3];
                for k in 0..3 {
                    if g.active[k] {
                        v[k] = match &own_rau {
                            Some([au, _]) => h[c][k] * au[c][k] / vol[c],
                            None => h[c][k] / a_p[c],
                        };
                    }
                }
                v
            })
            .collect();
        let mut hby_a = hby_a0.clone();
        if let Some(bf) = &body {
            for c in 0..n {
                for k in 0..3 {
                    if g.active[k] {
                        hby_a[c][k] += r_au[c] * bf.cell[c][k];
                    }
                }
            }
        }
        if s.coupling == Coupling::Simplec {
            for c in 0..n {
                for k in 0..3 {
                    let dr = own_rau
                        .as_ref()
                        .map_or(r_au[c] - r_atu[c], |[au, atu]| au[c][k] - atu[c][k]);
                    hby_a[c][k] -= dr * grad_p[c][k];
                }
            }
        }
        // ADR 1479: their face coefficients `sum_k n_k^2 interp(rAU_k)`, the momentum equations projected on the face normal
        let own_faces = own_rau
            .as_ref()
            .map(|r| [&r[0], &r[1]].map(|r| crate::own_rau::on_faces(&g, r)));
        // volumetric flux of HbyA (prescribed-velocity boundary faces carry their own flux)
        let hb = boundary_hby_a(&g, &pbc, &ub, &hby_a0);
        let mut q = face_flux(&g, &hby_a0, &hb);
        if let Some(bf) = &body {
            let r_au_f = self.between(&r_au);
            for f in 0..mesh.n_faces() {
                if !g.empty[f] {
                    q[f] += r_au_f[f] * bf.face[f];
                }
            }
        }
        if s.coupling == Coupling::Simplec {
            for f in 0..n_int {
                let w = g.weights[f];
                let (o, nb) = (mesh.owner()[f], mesh.neighbour()[f]);
                let dr = match &own_faces {
                    Some([au, atu]) => atu[f] - au[f],
                    None => w * (r_atu[o] - r_au[o]) + (1.0 - w) * (r_atu[nb] - r_au[nb]),
                };
                q[f] += dr * g.lap_coeff[f] * (p_old[nb] - p_old[o]);
            }
            for e in seam.iter().flat_map(|seam| &seam.faces) {
                let (o, nb) = (e.own, e.other);
                let dr = e.w * (r_atu[o] - r_au[o]) + (1.0 - e.w) * (r_atu[nb] - r_au[nb]);
                q[e.f] += dr * e.lap * (p_old[nb] - p_old[o]);
            }
        }
        // ADR 1704 D4: the same on the boundary faces whose flux the pressure sets, zero elsewhere
        let open_part: Option<Vec<f64>> = (s.boundary_compensation && s.coupling == Coupling::Simplec).then(|| {
            (n_int..mesh.n_faces())
                .map(|f| {
                    if g.empty[f] || pbc.fixed_u[f - n_int] {
                        return 0.0;
                    }
                    if self.joined(f).is_some() {
                        return 0.0;
                    }
                    let o = mesh.owner()[f];
                    let dr = match &own_faces {
                        Some([au, atu]) => atu[f] - au[f],
                        None => r_atu[o] - r_au[o],
                    };
                    dr * vec3::norm(sf[f]) * pbc.coeffs[f - n_int].gradient(p_old[o])
                })
                .collect()
        });
        if let Some(part) = &open_part {
            for (q, d) in q[n_int..].iter_mut().zip(part) {
                *q += d;
            }
        }
        if let Some((_c0, c1, c2)) = coef {
            // transient Rhie-Chow: the old-level mass flux replaces the interpolated old momentum (rAU_f times the defects)
            let r_au_f = match &own_faces {
                Some([au, _]) => au.clone(),
                None => face_interpolate(&g, &r_au),
            };
            let zero_b = vec![[0.0; 3]; mesh.n_boundary_faces()];
            let defect = |lv: &Level| -> Vec<f64> {
                let fo = face_flux(&g, &lv.u, &zero_b);
                let rf = face_interpolate(&g, &lv.rho);
                (0..n_int).map(|f| lv.phi[f] - rf[f] * fo[f]).collect()
            };
            let d1 = match &self.moving {
                Some(mv) => mv.defect.clone(),
                None => defect(&levels[0]),
            };
            let d2 = (c2 != 0.0).then(|| defect(&levels[1]));
            for f in 0..n_int {
                q[f] += r_au_f[f] * (-c1 * d1[f] - d2.as_ref().map_or(0.0, |d| c2 * d[f]));
            }
        }
        if let Some(seam) = &seam {
            seam.same_flux(&mut q);
        }
        if let Some(mv) = &self.moving {
            // ADR 1663: from here on every flux is that through the moving faces
            for (q, m) in q.iter_mut().zip(&mv.mesh_flux) {
                *q -= m;
            }
        }
        // explicit mass flux and compressibility convection
        let rho_ho = self.density_faces(&q, &rho_b);
        let rho_lin = self.face_values(&self.rho, &rho_b);
        let mut m_exp = vec![0.0; mesh.n_faces()];
        let mut m_base = vec![0.0; mesh.n_faces()];
        let mut phid = vec![0.0; mesh.n_faces()];
        // F-1588 (ADR 1671 D3): the flux of a mass flow inlet does not follow the pressure
        let set_flow = self.set_flow_faces();
        let mut p_up_old = vec![0.0; mesh.n_faces()];
        // volumetric flux of the previous iterate: the density change `psi (p' - p*)` multiplies the flux the
        // pressure correction itself produces, so the linearisation uses the current corrected flux, not `HbyA`
        let v_prev: Vec<f64> = self.vflux.clone();
        for f in 0..mesh.n_faces() {
            if g.empty[f] {
                continue;
            }
            if f >= n_int && pbc.fixed_u[f - n_int] {
                let i = f - n_int;
                let us = vec3::dot(ub[i], sf[f]);
                let vb = self.moving.as_ref().map_or(us, |mv| mv.fixed_flux(i, f, us));
                m_exp[f] = rho_b[i] * vb;
                m_base[f] = m_exp[f];
                if coef.is_some() && compressible && vb != 0.0 && set_flow.get(i) != Some(&true) {
                    // ADR 0009: a prescribed-velocity outflow face gets the same implicit upwind density linearisation as
                    // the interior faces. Lagged, the outflow of a cell with a flow Courant number above one makes the
                    // inner iteration diverge (found by the Couette check T6 with imposed end velocities).
                    phid[f] = self.psi_eos(p_bvals[i], tb[i]) * vb;
                    p_up_old[f] = p_old[mesh.owner()[f]];
                    m_exp[f] -= phid[f] * p_up_old[f];
                }
                continue;
            }
            // mass flux = rho_lin * (volumetric flux) + deferred (rho_ho - rho_lin) * (previous volumetric flux)
            m_exp[f] = rho_lin[f] * q[f] + (rho_ho[f] - rho_lin[f]) * v_prev[f];
            m_base[f] = m_exp[f];
            if compressible {
                if f < n_int {
                    let (o, nb) = (mesh.owner()[f], mesh.neighbour()[f]);
                    let sign = if s.pressure_upwind_of_flux { v_prev[f] } else { q[f] };
                    let up = if sign >= 0.0 { o } else { nb };
                    phid[f] = self.psi_eos(p_old[up], self.t.values[up]) * v_prev[f];
                    p_up_old[f] = p_old[up];
                } else if let Some(e) = self.joined(f) {
                    let up = e.upwind(if s.pressure_upwind_of_flux { v_prev[f] } else { q[f] });
                    phid[f] = self.psi_eos(p_old[up], self.t.values[up]) * v_prev[f];
                    p_up_old[f] = p_old[up];
                } else {
                    let i = f - n_int;
                    phid[f] = self.psi_eos(p_bvals[i], tb[i]) * v_prev[f];
                    p_up_old[f] = p_bvals[i];
                }
                m_exp[f] -= phid[f] * p_up_old[f];
            }
        }
        let gamma_p: Vec<f64> = {
            let r_atu_f = match &own_faces {
                Some([_, atu]) => atu.clone(),
                None => self.between(&r_atu),
            };
            (0..mesh.n_faces()).map(|f| rho_lin[f] * r_atu_f[f]).collect()
        };
        let div_exp = divergence(&g, &m_exp);
        let mut pm: FvMatrix = laplacian(&g, &gamma_p, &pbc_mat.coeffs, None);
        for (b, d) in pm.b.iter_mut().zip(&div_exp) {
            *b -= d;
        }
        if compressible {
            pm.add(&convection(
                &g,
                &phid,
                &p_old,
                &pbc_mat.coeffs,
                ConvScheme::Upwind,
                None,
            ));
        }
        if let Some((c0, c1, c2)) = coef {
            // V ddt(rho) with rho = rho* + psi (p' - p*): the psi part to the matrix, the rest to the right-hand side
            let l1 = &levels[0];
            let l2 = (c2 != 0.0).then(|| &levels[1]);
            for c in 0..n {
                let psi = if compressible {
                    self.psi_eos(p_old[c], self.t.values[c])
                } else {
                    0.0
                };
                let r2 = l2.map_or(0.0, |l| l.rho[c]);
                let ddt_star = c0 * self.rho[c] + c1 * l1.rho[c] + c2 * r2;
                pm.a.diag[c] += vol[c] * c0 * psi;
                pm.b[c] += -vol[c] * ddt_star + vol[c] * c0 * psi * p_old[c];
            }
        }
        let p_links = seam.as_ref().map_or(Vec::new(), |seam| seam.links(&phid, &gamma_p));
        let res_p = match &seam {
            Some(seam) => seam.residual(&pm, &p_links, &p_old),
            None => normalised_residual(&pm, &p_old),
        };
        if !(coef.is_some() && compressible) {
            // the level is pinned at the current value (a zero change); the level itself is restored below
            for cell in level_cells(&g, &pbc, s.p_ref.0) {
                let d = pm.a.diag[cell];
                pm.a.diag[cell] += d;
                pm.b[cell] += d * p_old[cell];
            }
        }
        // Solve for the pressure change: the flux is then the (exactly differenced) old-pressure part plus a small
        // correction, which keeps round-off in the large absolute pressure out of the mass flux.
        let mut pm_d = pm.clone();
        pm_d.b = pm.residual(&p_old);
        let mut dp = vec![0.0; n];
        let stats = if let Some(seam) = &seam {
            // the joined ends are in the matrix: the change of the pressure is that of both cells of every pair
            seam.solve_change(&pm_d, &p_links, &mut dp, &s.pressure_solver)
        } else if pm_d.a.is_symmetric() && n > 2000 {
            pm_d.solve_amg(&mut dp, &s.pressure_solver)
        } else {
            pm_d.solve(&mut dp, &s.pressure_solver)
        };
        let p_new: Vec<f64> = (0..n).map(|c| p_old[c] + dp[c]).collect();
        let p_iters = stats.iterations;
        let end = crate::pressure::PressureEnd::new(&stats, &stats, &s.pressure_solver);
        if coef.is_none() {
            self.pressure_ends.clear();
        }
        self.pressure_ends.push(end);
        // corrected mass flux
        let bv_new = boundary_values_pbc(&g, &pbc, &p_new);
        let own = mesh.owner();
        let nei = mesh.neighbour();
        let mut phi = vec![0.0; mesh.n_faces()];
        for f in 0..mesh.n_faces() {
            if g.empty[f] {
                continue;
            }
            if f < n_int {
                let up = if phid[f] >= 0.0 { own[f] } else { nei[f] };
                let mut flux = m_base[f] - gamma_p[f] * g.lap_coeff[f] * (p_old[nei[f]] - p_old[own[f]]);
                flux -= gamma_p[f] * g.lap_coeff[f] * (dp[nei[f]] - dp[own[f]]);
                if compressible {
                    flux += phid[f] * dp[up];
                }
                phi[f] = flux;
            } else if let Some(e) = self.joined(f) {
                let mut flux = m_base[f] - gamma_p[f] * e.lap * (p_old[e.other] - p_old[e.own]);
                flux -= gamma_p[f] * e.lap * (dp[e.other] - dp[e.own]);
                if compressible {
                    flux += phid[f] * dp[e.upwind(phid[f])];
                }
                phi[f] = flux;
            } else {
                let i = f - n_int;
                if pbc.fixed_u[i] {
                    phi[f] = m_base[f] + phid[f] * dp[own[f]];
                } else {
                    let co = &pbc.coeffs[i];
                    let g_old = co.gradient(p_old[own[f]]);
                    let mut flux = m_base[f] - gamma_p[f] * vec3::norm(sf[f]) * g_old;
                    flux -= gamma_p[f] * vec3::norm(sf[f]) * (co.gradient(p_new[own[f]]) - g_old);
                    if compressible {
                        flux += phid[f] * (bv_new[i] - p_up_old[f]);
                    }
                    phi[f] = flux;
                }
            }
        }
        if let Some(seam) = &seam {
            seam.same_flux(&mut phi);
        }
        for f in 0..mesh.n_faces() {
            self.vflux[f] = if g.empty[f] || (f >= n_int && pbc.fixed_u[f - n_int]) || rho_lin[f] <= 0.0 {
                0.0
            } else {
                (phi[f] - (rho_ho[f] - rho_lin[f]) * v_prev[f]) / rho_lin[f]
            };
        }
        self.phi = phi;

        // relax pressure, correct velocity
        for c in 0..n {
            self.p.values[c] = p_old[c] + s.alpha_p * (p_new[c] - p_old[c]);
        }
        if !compressible {
            for cell in level_cells(&g, &pbc, s.p_ref.0) {
                let shift = s.p_ref.1 - self.p.values[cell];
                self.shift_pressure(self.space_of(cell), shift);
            }
        }
        let grad_corr = green_gauss(&g, &p_new, &bv_new, 0);
        // body force present: u = HbyA0 + Rec(rAU f.S - (rAU - rAtU) snGrad p_old |S| - rAtU snGrad p_new |S|)
        let face_corr: Option<Vec<Vec3>> = body.as_ref().map(|bf| {
            if let (Some(source), true) = (&balanced, vec3::norm(s.body_force) > 0.0) {
                // ADR 1887 amendment 3: with the coefficients of the cell, as the momentum equation has them. Those of the faces
                // leave a settled state off its balance wherever the coefficient changes from cell to cell, as at an opening.
                let mut change = vec![0.0; mesh.n_faces()];
                for f in (0..mesh.n_faces()).filter(|&f| !g.empty[f]) {
                    let o = mesh.owner()[f];
                    if f < n_int {
                        change[f] = g.lap_coeff[f] * (dp[mesh.neighbour()[f]] - dp[o]);
                    } else if let Some(e) = self.joined(f) {
                        change[f] = e.lap * (dp[e.other] - dp[o]);
                    } else if !pbc.fixed_u[f - n_int] {
                        let co = &pbc.coeffs[f - n_int];
                        change[f] = vec3::norm(sf[f]) * (co.gradient(p_new[o]) - co.gradient(p_old[o]));
                    }
                }
                let change = self.reconstruct(&change);
                return (0..n)
                    .map(|c| vec3::sub(vec3::scale(source[c], r_au[c]), vec3::scale(change[c], r_atu[c])))
                    .collect();
            }
            let r_au_f = self.between(&r_au);
            let r_atu_f = self.between(&r_atu);
            let mut ssf = vec![0.0; mesh.n_faces()];
            for f in 0..mesh.n_faces() {
                if g.empty[f] {
                    continue;
                }
                ssf[f] = if f < n_int {
                    let (o, nb) = (mesh.owner()[f], mesh.neighbour()[f]);
                    r_au_f[f] * bf.face[f]
                        - r_au_f[f] * g.lap_coeff[f] * (p_old[nb] - p_old[o])
                        - r_atu_f[f] * g.lap_coeff[f] * (dp[nb] - dp[o])
                } else if let Some(e) = self.joined(f) {
                    let (o, nb) = (e.own, e.other);
                    r_au_f[f] * (bf.face[f] - e.lap * (p_old[nb] - p_old[o])) - r_atu_f[f] * e.lap * (dp[nb] - dp[o])
                } else if pbc.fixed_u[f - n_int] {
                    0.0
                } else {
                    let o = mesh.owner()[f];
                    let flux = r_au_f[f] * bf.face[f]
                        - r_atu_f[f] * vec3::norm(sf[f]) * pbc.coeffs[f - n_int].gradient(p_new[o]);
                    open_part.as_ref().map_or(flux, |part| flux + part[f - n_int])
                };
            }
            self.reconstruct(&ssf)
        });
        // ADR 1886: the velocity change from the part of the volume flux that follows the pressure change of this pass
        let wanted = s.reconstructed_correction && coef.is_none() && body.is_none();
        let from_flux: Option<Vec<Vec3>> = wanted.then(|| {
            let (cf, cc) = (mesh.face_centres(), mesh.cell_centres());
            let mut r = vec![[0.0; 3]; n];
            for f in (0..mesh.n_faces()).filter(|&f| !g.empty[f] && rho_lin[f] > 0.0) {
                let o = own[f];
                let gamma = gamma_p[f] / rho_lin[f];
                if f < n_int {
                    let nb = nei[f];
                    let dq = -gamma * g.lap_coeff[f] * (dp[nb] - dp[o]);
                    vec3::axpy(&mut r[o], dq / vol[o], vec3::sub(cf[f], cc[o]));
                    vec3::axpy(&mut r[nb], -dq / vol[nb], vec3::sub(cf[f], cc[nb]));
                } else if !pbc.fixed_u[f - n_int] {
                    let co = &pbc.coeffs[f - n_int];
                    let mut dq = -gamma * vec3::norm(sf[f]) * (co.gradient(p_new[o]) - co.gradient(p_old[o]));
                    if let Some(e) = self.joined(f) {
                        dq = -gamma * e.lap * (dp[e.other] - dp[o]);
                    }
                    vec3::axpy(&mut r[o], dq / vol[o], vec3::sub(cf[f], cc[o]));
                }
            }
            r
        });
        let mut max_du: f64 = 0.0;
        for c in 0..n {
            for k in 0..3 {
                if g.active[k] {
                    let un = match (&face_corr, &from_flux) {
                        (Some(fc), _) => hby_a0[c][k] + fc[c][k],
                        (None, Some(r)) => {
                            let atu = own_rau.as_ref().map_or(r_atu[c], |r| r[1][c][k]);
                            hby_a[c][k] - atu * grad_p[c][k] + r[c][k]
                        }
                        (None, None) => {
                            let atu = own_rau.as_ref().map_or(r_atu[c], |r| r[1][c][k]);
                            hby_a[c][k] - atu * grad_corr[c][k]
                        }
                    };
                    self.u.values[c][k] = un;
                    max_du = max_du.max((un - u_old[c][k]).abs());
                }
            }
        }
        // ---- energy and density ------------------------------------------------------------
        let res_h = self.solve_energy();
        // closed compressible domain: the level comes from the mass, not from the pinned cell
        let spaces = if compressible {
            self.without_level(&pbc)
        } else {
            Vec::new()
        };
        for space in spaces {
            let (mut num, mut den) = (0.0, 0.0);
            for c in (0..n).filter(|&c| self.space_of(c) == space) {
                let psi = self.psi_eos(self.p.values[c], self.t.values[c]);
                // transient: Newton step on the mass with the actual equation of state (exact for the ideal gas, and
                // right for a real gas whose density is not proportional to the pressure)
                num += vol[c]
                    * if coef.is_some() {
                        self.rho_eos(self.p.values[c], self.t.values[c])
                    } else {
                        psi * self.p.values[c]
                    };
                den += vol[c] * psi;
            }
            let shift = (self.mass_target(space) - num) / den;
            self.shift_pressure(space, shift);
        }
        self.update_density(false);

        // continuity measure
        let mut cont: f64 = 0.0;
        for c in 0..n {
            let mut sum = 0.0;
            for &f in mesh.cell_faces(c) {
                if g.empty[f] {
                    continue;
                }
                sum += if f >= n_int || mesh.owner()[f] == c {
                    self.phi[f]
                } else {
                    -self.phi[f]
                };
            }
            if let Some((c0, c1, c2)) = coef {
                let r2 = if c2 != 0.0 { levels[1].rho[c] } else { 0.0 };
                sum += vol[c] * (c0 * self.rho[c] + c1 * levels[0].rho[c] + c2 * r2);
            }
            cont = cont.max(sum.abs());
        }
        let area_scale = sf.iter().map(|s| vec3::norm(*s)).fold(0.0, f64::max);
        let rho_scale = self.rho.iter().cloned().fold(0.0, f64::max);
        let info = VdInfo {
            iteration: self.iteration,
            max_du,
            continuity: cont / (area_scale * rho_scale).max(1e-300),
            p_iters,
            res_u,
            res_p,
            res_h,
        };
        self.history.push(info);
        info
    }

    /// Iterate until the normalised momentum, pressure and energy residuals are below `tol` or `max_iter` is hit.
    pub fn run_until(&mut self, max_iter: usize, tol: f64) -> VdInfo {
        let mut last = None;
        for _ in 0..max_iter {
            let i = self.iterate();
            last = Some(i);
            if i.res_u < tol && i.res_p < tol && i.res_h < tol {
                break;
            }
        }
        last.unwrap_or(VdInfo {
            iteration: 0,
            max_du: f64::INFINITY,
            continuity: f64::INFINITY,
            p_iters: 0,
            res_u: f64::INFINITY,
            res_p: f64::INFINITY,
            res_h: f64::INFINITY,
        })
    }
}

#[cfg(test)]
#[path = "../tests/tetrahedra_box/mod.rs"]
mod tetrahedra_box;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ideal_gas_relations() {
        let gas = IdealGas {
            r: 287.0,
            cp: 3.5 * 287.0,
        };
        assert!((gas.gamma() - 1.4).abs() < 1e-12);
        assert!((gas.rho(101_325.0, 300.0) - 1.1769).abs() < 1e-3);
        assert!((gas.rho(2.0 * 101_325.0, 300.0) / gas.rho(101_325.0, 300.0) - 2.0).abs() < 1e-12);
        assert!((gas.psi(300.0) * 101_325.0 - gas.rho(101_325.0, 300.0)).abs() < 1e-12);
        assert!((gas.sound_speed(300.0) - 347.2).abs() < 0.1);
    }

    #[test]
    fn sutherland_law_returns_the_reference_value() {
        let mu = Property::Sutherland {
            reference: 1.68e-5,
            t_ref: 273.0,
            s: 110.5,
        };
        assert!((mu.at(273.0) - 1.68e-5).abs() < 1e-18);
        assert!(mu.at(600.0) > mu.at(300.0));
        assert_eq!(Property::Constant(2.0).at(1234.0), 2.0);
    }

    /// L4 of ADR 1730: beside a jump of the density from 1 to 3 the limited face values stay between the neighbours; the
    /// unlimited ones do not.
    #[test]
    fn the_limited_density_stays_between_its_neighbours() {
        let mesh = rcfd_mesh::gen::box_2d(8, 1, 1.0, 1.0, false, false).unwrap();
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let gas = IdealGas {
            r: 287.0,
            cp: 3.5 * 287.0,
        };
        let none = Property::Constant(0.0);
        let s = VdSettings::new(gas, none, none, Coupling::Simplec);
        let u = VectorField::uniform("U", &geom, [1.0, 0.0, 0.0]);
        let (p, t) = (
            ScalarField::uniform("p", &geom, 1e5),
            ScalarField::uniform("T", &geom, 300.0),
        );
        let mut solver = VarDensitySolver::new(geom.clone(), u, p, t, s).unwrap();
        let cc = geom.mesh.cell_centres();
        solver.rho = cc.iter().map(|x| if x[0] < 0.5 { 1.0 } else { 3.0 }).collect();
        let rho_b: Vec<f64> = (geom.n_internal..geom.mesh.n_faces())
            .map(|f| solver.rho[geom.mesh.owner()[f]])
            .collect();
        for (limiter, inside) in [(None, false), (Some(Limiter::BarthJespersenPoints), true)] {
            solver.settings.linear_upwind_limiter = limiter;
            for q in [1.0, -1.0] {
                let faces = solver.density_faces(&vec![q; geom.mesh.n_faces()], &rho_b);
                let ok = (0..geom.n_internal).all(|f| {
                    let (a, b) = (solver.rho[geom.mesh.owner()[f]], solver.rho[geom.mesh.neighbour()[f]]);
                    faces[f] >= a.min(b) - 1e-12 && faces[f] <= a.max(b) + 1e-12
                });
                assert_eq!(ok, inside, "{limiter:?}, flow {q}: {:?}", &faces[..geom.n_internal]);
            }
        }
    }

    /// G1 of ADR 1886: on tetrahedra the gradient over the point neighbours meets linear fields, and the density it carries to the
    /// faces is theirs.
    #[test]
    fn a_linear_density_reaches_the_faces_of_tetrahedra() {
        let mesh = Arc::new(tetrahedra_box::tetrahedra(4));
        let gas = IdealGas {
            r: 287.0,
            cp: 3.5 * 287.0,
        };
        let none = Property::Constant(0.0);
        let slope = [0.3, -0.7, 0.5];
        let at = |x: &Vec3| 2.0 + vec3::dot(slope, *x);
        let geom = Arc::new(FvGeometry::new(mesh).unwrap().with_point_fit());
        let s = VdSettings::new(gas, none, none, Coupling::Simplec);
        let u = VectorField::uniform("U", &geom, [1.0, 0.0, 0.0]);
        let (p, t) = (
            ScalarField::uniform("p", &geom, 1e5),
            ScalarField::uniform("T", &geom, 300.0),
        );
        let mut solver = VarDensitySolver::new(geom.clone(), u, p, t, s).unwrap();
        solver.rho = geom.mesh.cell_centres().iter().map(at).collect();
        let want: Vec<f64> = geom.mesh.face_centres().iter().map(at).collect();
        let sides = &want[geom.n_internal..];
        for wide in [0, 1, 2].map(|k| {
            // the velocity `(rho, 2 rho, 3 rho)` and the temperature go the same way: a component, no turned side
            let cells: Vec<f64> = solver.rho.iter().map(|r| (k + 1) as f64 * r).collect();
            let sides: Vec<f64> = sides.iter().map(|r| (k + 1) as f64 * r).collect();
            let turned = turned_component(&geom, |c| [1.0, 2.0, 3.0].map(|m| m * solver.rho[c]), k);
            let g = point_neighbour_gradient(&geom, ConvScheme::LinearUpwind, &cells, &sides, &turned).unwrap();
            let want = vec3::scale(slope, (k + 1) as f64);
            g.iter().map(|g| vec3::norm(vec3::sub(*g, want))).fold(0.0, f64::max)
        }) {
            assert!(wide < 1e-10, "{wide:e}");
        }
        for q in [1.0, -1.0] {
            let faces = solver.density_faces(&vec![q; geom.mesh.n_faces()], sides);
            let d = faces.iter().zip(&want).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
            assert!(d < 1e-10, "{d:e}");
        }
    }
}
