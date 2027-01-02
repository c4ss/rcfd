//! Steady incompressible laminar flow: SIMPLE and SIMPLEC pressure-velocity
//! coupling on collocated meshes with Rhie-Chow (momentum) interpolation.
//!
//! Algorithm per iteration (kinematic pressure, constant viscosity):
//! 1. assemble and implicitly under-relax the momentum matrix with the
//!    current face flux; solve `A u = b - V grad p`;
//! 2. `HbyA = H / a_P`, face flux `phiHbyA = HbyA_f . S` (linear
//!    interpolation; the pressure-gradient part is dropped so that the
//!    face pressure gradient enters compactly -> Rhie-Chow);
//! 3. solve `div(rAU grad p) = div(phiHbyA)` (reference cell pinned when
//!    the problem is pressure-singular), correct the flux
//!    `phi = phiHbyA - rAU_f snGrad(p) |S|` and the cell velocity
//!    `u = HbyA - rAU grad p`.
//!
//! SIMPLEC replaces `rAU` in the pressure equation by `V / (a_P - H1)`
//! with `H1` the sum of neighbour coefficients.

use crate::convection::{convection, face_flux, lag_boundary_inflow, ConvScheme};
use crate::diffusion::{
    laplacian_opt, secondary_cell_gradient, secondary_face_gradient, uniform_gamma, GradientOptions,
};
use crate::field::{ScalarField, VectorField};
use crate::fvmatrix::FvMatrix;
use crate::geometry::FvGeometry;
use crate::gradient::{green_gauss, least_squares, least_squares_partner, point_neighbour_gradient};
use crate::pressure::{
    boundary_hby_a, boundary_values_pbc, corrected_flux, face_interpolate, pressure_bc, solve_pressure_parts_src,
    PressureBc, PressureControls,
};
use crate::pressure_interp::{BodyForceWeighting, PressureInterpolation};
use rcfd_core::vec3::{self, Vec3};
use rcfd_linalg::vecops::{copied, each_entry, map_indexed, max_of};
use rcfd_linalg::{bicgstab, CsrMatrix, Ilu0, LduMatrix, LinearOptions, SolveControl};
use std::sync::Arc;

/// Pressure-velocity coupling algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coupling {
    /// Classic SIMPLE (needs pressure under-relaxation).
    Simple,
    /// SIMPLE-Consistent (pressure relaxation near 1).
    Simplec,
}

/// Cell and face values of a body acceleration (per unit mass). The face values
/// `a_f . S_f` enter the face flux exactly like the pressure gradient does, which
/// keeps buoyancy and pressure balanced (no spurious currents at rest).
#[derive(Debug, Clone)]
pub struct BodyForce {
    /// Acceleration at every cell centre.
    pub cell: Vec<Vec3>,
    /// `a_f . S_f` at every face (area vector, boundary faces use the owner value).
    pub face: Vec<f64>,
}

impl BodyForce {
    /// Uniform acceleration.
    pub fn uniform(geom: &FvGeometry, a: Vec3) -> Self {
        let sf = geom.mesh.face_area_vectors();
        BodyForce {
            cell: vec![a; geom.n_cells()],
            face: sf.iter().map(|s| vec3::dot(a, *s)).collect(),
        }
    }

    /// Acceleration `a = value(cell scalar) * dir` with the scalar interpolated linearly to the faces
    /// (boundary faces: `boundary` values, indexed `f - n_internal`).
    pub fn from_scalar(geom: &FvGeometry, scalar: &[f64], boundary: &[f64], dir: Vec3) -> Self {
        let mesh = &geom.mesh;
        let sf = mesh.face_area_vectors();
        let cell = scalar.iter().map(|&x| vec3::scale(dir, x)).collect();
        let face = (0..mesh.n_faces())
            .map(|f| {
                let v = if f < geom.n_internal {
                    let w = geom.weights[f];
                    w * scalar[mesh.owner()[f]] + (1.0 - w) * scalar[mesh.neighbour()[f]]
                } else {
                    boundary[f - geom.n_internal]
                };
                v * vec3::dot(dir, sf[f])
            })
            .collect();
        BodyForce { cell, face }
    }

    /// Acceleration given at every cell centre, interpolated linearly to the faces
    /// (boundary faces use the owner value).
    pub fn from_cells(geom: &FvGeometry, cell: Vec<Vec3>) -> Self {
        let mesh = &geom.mesh;
        let sf = mesh.face_area_vectors();
        let face = (0..mesh.n_faces())
            .map(|f| {
                let a = if f < geom.n_internal {
                    let w = geom.weights[f];
                    vec3::add(
                        vec3::scale(cell[mesh.owner()[f]], w),
                        vec3::scale(cell[mesh.neighbour()[f]], 1.0 - w),
                    )
                } else {
                    cell[mesh.owner()[f]]
                };
                vec3::dot(a, sf[f])
            })
            .collect();
        BodyForce { cell, face }
    }

    /// Sum of two body forces.
    pub fn add(&mut self, o: &BodyForce) {
        for (a, b) in self.cell.iter_mut().zip(&o.cell) {
            *a = vec3::add(*a, *b);
        }
        for (a, b) in self.face.iter_mut().zip(&o.face) {
            *a += b;
        }
    }
}

/// How the pseudo-time step of a pseudo-transient steady solve is chosen (F-106).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PseudoMode {
    /// One global pseudo time step.
    Physical {
        /// Pseudo time step.
        dt: f64,
    },
    /// Per-cell step from a local Courant/diffusion number `cfl`:
    /// `dt_c = cfl / ((0.5 sum|phi| + sum nu_f lap_f) / V_c)`.
    Local {
        /// Local pseudo-Courant number.
        cfl: f64,
    },
    /// One global step `factor * L / U` with `L = V_domain^(1/dim)` and `U` the
    /// current maximum speed (after the solver's own boundary-velocity scale).
    Auto,
}

/// Pseudo-transient settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PseudoTransient {
    /// Time-step selection.
    pub mode: PseudoMode,
    /// Multiplier applied to the selected step (the "timescale factor").
    pub factor: f64,
}

/// Adjusts a uniform body acceleration along `dir` each iteration so that the
/// volume-mean velocity along `dir` approaches `target` (the usual way to drive
/// a periodic channel at a prescribed bulk velocity; cf. Patankar, Liu and
/// Sparrow, J. Heat Transfer 99 (1977) 180).
#[derive(Debug, Clone, Copy)]
pub struct MeanVelocityDriver {
    /// Flow direction (unit).
    pub dir: Vec3,
    /// Target bulk velocity along `dir`.
    pub target: f64,
    /// Current acceleration magnitude.
    pub accel: f64,
}

/// Solver settings.
#[derive(Debug, Clone)]
pub struct SimpleSettings {
    /// Kinematic viscosity.
    pub nu: f64,
    /// Coupling algorithm.
    pub coupling: Coupling,
    /// Velocity under-relaxation factor.
    pub alpha_u: f64,
    /// Pressure under-relaxation factor.
    pub alpha_p: f64,
    /// Convection scheme for momentum.
    pub convection: ConvScheme,
    /// Extra pressure solves with non-orthogonal correction per iteration.
    pub non_orth_correctors: usize,
    /// SIMPLEC with `non_orth_correctors > 0`: let the flux compensation `(rAtU - rAU)_f snGrad(p_old) |S|` carry the
    /// non-orthogonal secondary-gradient part as well (ADR 0050 D1). Without it the deferred part of the corrected flux is
    /// weighted with `rAtU` instead of `rAU` and an axial mode of the outer iteration grows for `alpha_u` near 1. Default
    /// `false` (every earlier result unchanged); no effect for SIMPLE or without correctors.
    pub simplec_non_orth_compensation: bool,
    /// Reference cell and value used when the pressure level is undetermined.
    pub p_ref: (usize, f64),
    /// Evaluate the H operator from the solved momentum predictor (as in classic SIMPLE and
    /// OpenFOAM `simpleFoam`) instead of from the previous iterate. Default on since wave 6: the
    /// previous-iterate H makes the iteration marginally unstable for second-order convection on
    /// the backward-facing step (F-106 diagnosis). Ignored (previous iterate used) while a
    /// [`MeanVelocityDriver`] is active, whose `1/rAU` gain assumes the lagged response.
    pub h_from_solution: bool,
    /// Linear solver controls for momentum.
    pub momentum_solver: SolveControl,
    /// Linear solver controls for pressure.
    pub pressure_solver: SolveControl,
    /// Linear-solver device of the pressure equation (ADR 0038); default CPU.
    pub linear: LinearOptions,
    /// The momentum equation takes the coefficient `1 - n_k^2` of a symmetry plane or slip wall as zero below 1e-12, so the
    /// result does not depend on how the mesh is numbered (F-1268, ADR 1353), as
    /// [`crate::pimple::PimpleSettings::rounded_symmetry`] does for a transient run. Default off.
    pub rounded_symmetry: bool,
    /// Start value of [`SimpleSolver::component_diag_correction`] (`solver.component_diagonal = "corrected"`, ADR 0010), for a
    /// loop that builds its solvers from the settings alone ([`crate::adaptive`]; ADR 1386 D3). Default off.
    pub component_diagonal: bool,
    /// Pressure coupling with each velocity component's own diagonal, `rAU_k = V / a_kk`, in place of the mean of the three
    /// (F-1234, ADR 1506), as [`crate::varden::VdSettings::per_component_rau`]. Needed where the diagonals differ much: a layer
    /// that is thin between two symmetry planes. It takes the place of [`SimpleSolver::component_diag_correction`]; not with a face jump
    /// or an immersed solid. Off by default (bit-identical).
    pub per_component_rau: bool,
    /// `simplec` with a body force (F-1419, ADR 1539): the pressure gradient on faces of prescribed normal velocity is the force
    /// itself, and their flux gets the compensation `(rAtU - rAU) f_n |S|` that internal faces have, so that the wall cells feel the
    /// whole wall pressure and the fixed point is that of `simple`. `false` (default) takes `rAU/rAtU` of the force, lagged, and keeps
    /// a false flow beside the walls. No effect with `simple` or with `wall_pressure_trapezoid`.
    pub simplec_wall_compensation: bool,
    /// `simplec_wall_compensation` only in a case in which SIMPLEC leaves no flux correction out: without a face of fixed pressure,
    /// or with [`SimpleSolver::simplec_boundary_compensation`]. With such a face the repaired walls can bring a run that never
    /// settled to a false steady flow (F-1428). Default `false`: everywhere.
    pub wall_compensation_if_closed: bool,
    /// Faces of prescribed velocity hold the pressure slope `-K u_n` of a momentum sink in their cell (F-1444, ADR 1582). Default
    /// `false`: slope zero, and the cell beside an inlet into a porous zone is too slow.
    pub resistance_at_inlets: bool,
    /// The kink of the pressure at internal faces between two resistances (F-1445, ADR 1588). Default `Off`.
    pub resistance_at_edges: crate::porous_edge::EdgeRepair,
}

impl SimpleSettings {
    /// Reasonable defaults for the chosen coupling.
    pub fn new(nu: f64, coupling: Coupling) -> Self {
        let (alpha_u, alpha_p) = match coupling {
            Coupling::Simple => (0.7, 0.3),
            Coupling::Simplec => (0.9, 1.0),
        };
        SimpleSettings {
            nu,
            coupling,
            alpha_u,
            alpha_p,
            convection: ConvScheme::Upwind,
            non_orth_correctors: 0,
            simplec_non_orth_compensation: false,
            p_ref: (0, 0.0),
            h_from_solution: true,
            momentum_solver: SolveControl {
                tol_abs: 1e-12,
                tol_rel: 1e-3,
                max_iter: 200,
            },
            pressure_solver: SolveControl {
                tol_abs: 1e-14,
                tol_rel: 1e-3,
                max_iter: 2000,
            },
            linear: LinearOptions::default(),
            rounded_symmetry: false,
            component_diagonal: false,
            per_component_rau: false,
            simplec_wall_compensation: false,
            wall_compensation_if_closed: false,
            resistance_at_inlets: false,
            resistance_at_edges: crate::porous_edge::EdgeRepair::Off,
        }
    }
}

/// Per-iteration diagnostics.
#[derive(Debug, Clone, Copy)]
pub struct IterationInfo {
    /// Iteration number (1-based).
    pub iteration: usize,
    /// Largest change of any velocity component in the iteration.
    pub max_du: f64,
    /// Largest cell imbalance of the corrected flux, `|sum phi|` divided by `U_scale * face area scale`.
    pub continuity: f64,
    /// Linear-solver iterations spent on pressure.
    pub p_iters: usize,
    /// Normalised initial momentum residual (largest over components).
    pub res_u: f64,
    /// Normalised initial pressure-equation residual.
    pub res_p: f64,
    /// A momentum solve began with an infinite residual, the numbers being too large for its norm, and left the state as it was
    /// (F-1489, ADR 1618).
    pub overflow: bool,
}

/// `a.max(b)` that keeps NaN (`f64::max` drops it, so a NaN state read as 0 in the reported maxima; ADR 0081 part N).
/// Equal to `a.max(b)` for non-NaN arguments.
pub fn nan_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// Normalised residual `sum|b - A x| / normFactor` with the usual
/// `normFactor = sum(|A x - A xbar| + |b - A xbar|)` (xbar = mean of x).
pub fn normalised_residual(m: &FvMatrix, x: &[f64]) -> f64 {
    let n = x.len();
    let xbar = x.iter().sum::<f64>() / n as f64;
    let mut ax = vec![0.0; n];
    m.a.matvec(x, &mut ax);
    let mut axb = vec![0.0; n];
    m.a.matvec(&vec![xbar; n], &mut axb);
    let num: f64 = (0..n).map(|i| (m.b[i] - ax[i]).abs()).sum();
    let norm: f64 = (0..n).map(|i| (ax[i] - axb[i]).abs() + (m.b[i] - axb[i]).abs()).sum();
    num / (norm + 1e-30)
}

/// [`normalised_residual`] for a CSR system.
pub fn normalised_residual_csr(a: &rcfd_linalg::CsrMatrix, b: &[f64], x: &[f64]) -> f64 {
    let n = x.len();
    let xbar = x.iter().sum::<f64>() / n as f64;
    let mut ax = vec![0.0; n];
    a.matvec(x, &mut ax);
    let mut axb = vec![0.0; n];
    a.matvec(&vec![xbar; n], &mut axb);
    let num: f64 = (0..n).map(|i| (b[i] - ax[i]).abs()).sum();
    let norm: f64 = (0..n).map(|i| (ax[i] - axb[i]).abs() + (b[i] - axb[i]).abs()).sum();
    num / (norm + 1e-30)
}

/// Normalisation of the momentum residual (ADR 0023). `Reference` is the long-standing definition
/// ([`normalised_residual`]); `Backward` divides by the magnitude of the summed terms instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResidualNorm {
    /// `sum|b - A x| / sum(|A x - A xbar| + |b - A xbar|)` (default; unchanged).
    #[default]
    Reference,
    /// Normwise backward error `sum|b - A x| / sum_i(sum_j |a_ij||x_j| + |b_i|)`: does not vanish with the
    /// variation of the iterate, so a (nearly) uniform exact solution can reach round-off level.
    Backward,
    /// Iterate-independent common scale (ADR 0023 addendum A2): momentum `max_k num_k / max_j S_j` over the
    /// active components; pressure `num / max(S, T)` with `T` half the total absolute face flux of `phiHbyA`.
    Scaled,
    /// `Reference`, but an imbalance that rounding cannot resolve counts as zero (ADR 1565): at most
    /// [`ROUNDING_SHARE`] of the terms that balance. These are, for the momentum, `max_k (S_k + sum_c V_c (|grad p|_k + |f_k|))`,
    /// one threshold for all components, and for the pressure `norm_ref + T`.
    Balance,
    /// `Balance` in an iteration in which `SimpleSettings::simplec_wall_compensation` acts, that is where a body force pushes on a
    /// face of prescribed normal velocity, `Reference` in every other.
    Auto,
}

/// The share of the balancing terms below which [`ResidualNorm::Balance`] takes an imbalance for rounding: the pressure of a
/// column of 1000 cells gives its gradient to `1000 eps = 2e-13` of the force; 1e-12 is five times that (ADR 1565).
pub const ROUNDING_SHARE: f64 = 1e-12;

/// Parts of a normalised residual (diagnostic, ADR 0023): `num = sum|b - A x|`, `norm_ref` the denominator of
/// the reference residual and `scale = sum_i(sum_j |a_ij||x_j| + |b_i|)` (round-off size of `num` is `eps * scale`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResidualParts {
    /// Numerator `sum|b - A x|`.
    pub num: f64,
    /// Denominator of the reference normalisation.
    pub norm_ref: f64,
    /// Magnitude of the summed terms.
    pub scale: f64,
}

impl ResidualParts {
    /// Reference-normalised residual.
    pub fn res_ref(&self) -> f64 {
        self.num / (self.norm_ref + 1e-30)
    }
    /// Residual of [`ResidualNorm::Balance`] where the terms that balance have the size `terms`. Not finite stays not finite.
    pub fn res_balance(&self, terms: f64) -> f64 {
        let floor = ROUNDING_SHARE * terms;
        if floor.is_finite() && self.num <= floor {
            0.0
        } else {
            self.res_ref()
        }
    }
    /// Backward-error residual.
    pub fn res_bwd(&self) -> f64 {
        self.num / (self.scale + 1e-30)
    }
}

/// Parts of the residual of `m` at `x` (see [`ResidualParts`]).
pub fn residual_parts(m: &FvMatrix, x: &[f64]) -> ResidualParts {
    residual_parts_csr(&m.a.to_csr(), &m.b, x)
}

/// [`residual_parts`] for a CSR system.
pub fn residual_parts_csr(csr: &rcfd_linalg::CsrMatrix, b: &[f64], x: &[f64]) -> ResidualParts {
    let n = x.len();
    let xbar = x.iter().sum::<f64>() / n as f64;
    let mut ax = vec![0.0; n];
    csr.matvec(x, &mut ax);
    let mut axb = vec![0.0; n];
    csr.matvec(&vec![xbar; n], &mut axb);
    let num: f64 = (0..n).map(|i| (b[i] - ax[i]).abs()).sum();
    let norm_ref: f64 = (0..n).map(|i| (ax[i] - axb[i]).abs() + (b[i] - axb[i]).abs()).sum();
    let mut scale = 0.0;
    for i in 0..n {
        let mut row = b[i].abs();
        for k in csr.row_ptr[i]..csr.row_ptr[i + 1] {
            row += csr.val[k].abs() * x[csr.col[k]].abs();
        }
        scale += row;
    }
    ResidualParts { num, norm_ref, scale }
}

/// Update law of the [`PseudoController`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PseudoLaw {
    /// ADR 0023 D1 (settings value `ser`): grows on every falling residual, backs off only on a rise by more than
    /// `rise`. A one-way ratchet for oscillating residuals (registered misses, addendum A3); kept for the record.
    Ratchet,
    /// ADR 0023 addendum A3 (settings value `ser2`): switched evolution relaxation, the scale follows the inverse
    /// residual ratio in both directions, clamped to `[backoff, growth]` per iteration.
    Symmetric,
}

/// Automatic pseudo-time-step controller (ADR 0023 D1, A3): switched evolution relaxation.
/// The pseudo time step of every cell is multiplied by `scale`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PseudoController {
    /// Update law.
    pub law: PseudoLaw,
    /// Largest growth factor of the scale per iteration.
    pub growth: f64,
    /// Factor applied to the scale when the residual rises by more than `rise` or is not finite.
    pub backoff: f64,
    /// Residual rise ratio that triggers the back-off.
    pub rise: f64,
    /// Smallest scale.
    pub min_scale: f64,
    /// Largest scale.
    pub max_scale: f64,
    /// Current scale.
    pub scale: f64,
    prev: f64,
}

impl PseudoController {
    /// Controller with the registered constants (growth 2, back-off 0.5, rise 2, minimum 1/64) and the given cap.
    pub fn new(max_scale: f64) -> Self {
        PseudoController {
            law: PseudoLaw::Ratchet,
            growth: 2.0,
            backoff: 0.5,
            rise: 2.0,
            min_scale: 1.0 / 64.0,
            max_scale,
            scale: 1.0,
            prev: f64::INFINITY,
        }
    }

    /// Controller with the symmetric law of addendum A3 and the same constants.
    pub fn new_symmetric(max_scale: f64) -> Self {
        PseudoController {
            law: PseudoLaw::Symmetric,
            ..Self::new(max_scale)
        }
    }

    /// The state a restart file holds: the scale and the last residual (ADR 1395).
    pub fn to_f64s(&self) -> Vec<f64> {
        vec![self.scale, self.prev]
    }

    /// Take the state of [`to_f64s`](Self::to_f64s).
    pub fn restore_f64s(&mut self, v: [f64; 2]) {
        self.scale = v[0];
        self.prev = v[1];
    }

    /// Update the scale from the residual `r` of the iteration just finished.
    pub fn update(&mut self, r: f64) {
        if !r.is_finite() {
            self.scale = (self.backoff * self.scale).max(self.min_scale);
            return;
        }
        if self.law == PseudoLaw::Symmetric {
            if self.prev.is_finite() {
                let ratio = if r > 0.0 { self.prev / r } else { self.growth };
                self.scale =
                    (self.scale * ratio.clamp(self.backoff, self.growth)).clamp(self.min_scale, self.max_scale);
            }
            self.prev = r;
            return;
        }
        if self.prev.is_finite() {
            if r > self.rise * self.prev {
                self.scale = (self.backoff * self.scale).max(self.min_scale);
            } else {
                let ratio = if r > 0.0 {
                    (self.prev / r).clamp(1.0, self.growth)
                } else {
                    self.growth
                };
                self.scale = (self.scale * ratio).min(self.max_scale);
            }
        }
        self.prev = r;
    }
}

/// Residual-based stopping criteria (all given tolerances must be met).
#[derive(Debug, Clone, Copy)]
pub struct ConvergenceCriteria {
    /// Iteration cap.
    pub max_iter: usize,
    /// Tolerance on the normalised momentum residual.
    pub res_u: f64,
    /// Tolerance on the normalised pressure residual.
    pub res_p: f64,
}

/// Outcome of [`SimpleSolver::run`].
#[derive(Debug, Clone)]
pub struct RunSummary {
    /// Iterations performed.
    pub iterations: usize,
    /// Convergence criterion reached.
    pub converged: bool,
    /// Last iteration diagnostics.
    pub last: IterationInfo,
}

/// Steady SIMPLE/SIMPLEC solver state.
pub struct SimpleSolver {
    /// Geometry.
    pub geom: Arc<FvGeometry>,
    /// Settings.
    pub settings: SimpleSettings,
    /// Velocity field with its boundary conditions.
    pub u: VectorField,
    /// Kinematic pressure with its boundary conditions.
    pub p: ScalarField,
    /// Face flux (positive out of the owner), consistent with continuity.
    pub phi: Vec<f64>,
    /// Diagnostics of every iteration performed so far.
    pub history: Vec<IterationInfo>,
    /// How the pressure solve of the last iteration ended (F-1647, ADR 1728 D5).
    pub pressure_end: Option<crate::pressure::PressureEnd>,
    /// Effective kinematic viscosity at every face (laminar plus turbulent); `None` uses `settings.nu`.
    pub nu_face: Option<Vec<f64>>,
    /// Body acceleration (buoyancy, ...), applied with balanced-force treatment.
    pub body_force: Option<BodyForce>,
    /// Implicit linear momentum sink per cell, `-sink * u` (porous media), in 1/s.
    pub sink: Option<Vec<f64>>,
    /// Immersed-solid forcing `-(coeff u - source)` (F-219, ADR 0218 D3): added to the momentum diagonal and right-hand side next to
    /// the sink. `None` (default) leaves the solver unchanged.
    pub immersed: Option<crate::immersed::ImmersedForcing>,
    /// Pseudo-transient (local time stepping) option.
    pub pseudo: Option<PseudoTransient>,
    /// Automatic pseudo-time-step controller (ADR 0023); needs `pseudo`. `None` keeps the step as configured.
    pub pseudo_control: Option<PseudoController>,
    /// Scale applied to the pseudo time step in every iteration performed (filled when the controller is on).
    pub pseudo_scale_history: Vec<f64>,
    /// Normalisation of the momentum residual (default [`ResidualNorm::Reference`], the historical definition).
    pub residual_norm: ResidualNorm,
    /// Record the residual parts of every momentum component in every iteration (diagnostic, off by default).
    pub record_parts: bool,
    /// ADR 0943 O1 (opt-in): precondition the pressure CG with the aggregation AMG of `rcfd_linalg::amg` instead of DIC.
    /// It changes the iterates (a different linear solve to the same tolerance), so it is off by default; `false` leaves
    /// every result unchanged. Not set by the case file.
    pub amg_pressure: bool,
    /// Residual parts per iteration and active component (filled when `record_parts` is on).
    pub parts_history: Vec<Vec<ResidualParts>>,
    /// The residual of each momentum component of the last iteration; `None` for one that is not solved for, and with the norms
    /// that judge the components together (F-1819, ADR 1875).
    pub component_residuals: [Option<f64>; 3],
    /// Parts of the initial pressure-equation residual per iteration (filled when `record_parts` is on).
    pub pressure_parts_history: Vec<Option<ResidualParts>>,
    /// Bulk-velocity driver for periodic flows.
    pub driver: Option<MeanVelocityDriver>,
    /// Wall pressure used by the cell gradients next to fixed-velocity walls with a body force: chosen so that the
    /// wall-normal gradient of the wall cell equals the cell-centre body force (off by default; set for
    /// rotating-frame sources, F-031). With SIMPLEC it also applies the lagged (rAU - rAtU) correction to the wall
    /// pressure gradient of the flux balance.
    pub wall_pressure_trapezoid: bool,
    /// Use the distance-weighted mean of `rAU` of the two cells of a periodic pair for the body-force term of the face flux on
    /// periodic boundary faces (ADR 0071 C5). The default (owner value) makes the two fluxes of a pair differ by
    /// `(rAU_a - rAU_b) f_f . S` whenever the solution is not the same on both sides of the seam, so a body force that acts on
    /// the seam faces (Coriolis, centrifugal) breaks the exact antisymmetry of the rotational pair. Off by default so that every
    /// earlier case stays bit-identical; the API switches it on together with `wall_pressure_trapezoid` (rotating-frame sources).
    pub coupled_body_pair_mean: bool,
    /// Per-face offset subtracted from the flux that convects momentum (`phi_conv = phi - offset`, F-031 MRF zones:
    /// the frame flux `(Omega x r) . S`); the pressure equation and `phi` itself are unaffected.
    pub conv_flux_offset: Option<Vec<f64>>,
    /// Count the lagged partner coefficient of every cyclic face in `h1` (so in `rAtU`) as an internal face counts its
    /// neighbour (ADR 0113 F1): without it a cell on a cyclic seam has a different `rAU / rAtU` from the same cell of the
    /// unsplit mesh, which moves the fixed-velocity wall pressure gradient `(rAU / rAtU) f_n` in the seam-wall corner cells when
    /// a body force acts. Off by default (every earlier case bit-identical); the API switches it on for MRF zones with
    /// `cyclic_seams`.
    pub coupled_offdiag_in_h1: bool,
    /// Test-only route of ADR 0117 (its case key was removed under rule b): the API ORs this into `coupled_offdiag_in_h1` in every
    /// step, so a test can keep F1 on through `Simulation::step()`. Not read by this crate; default false.
    #[doc(hidden)]
    pub cyclic_partner_in_h1_test_only: bool,
    /// Make the H operator consistent with the component-averaged diagonal `a_p`: in cells where the component
    /// matrices have different diagonals (a symmetry plane puts a Dirichlet term on the normal component only) the
    /// H of component `k` gets `(a_p - a_k) u_k`, as OpenFOAM's `fvMatrix::H` does. Without it the converged
    /// tangential velocity next to such a plane is multiplied by `a_k / a_p < 1` (a spurious end-wall drag, found by the
    /// MRF Taylor-Couette checks of ADR 0008). Off by default so that every earlier case stays bit-identical (it
    /// changes the packed-bed baseline hash, ADR 0010); the API switches it on for MRF zones and for
    /// `solver.component_diagonal = "corrected"`.
    pub component_diag_correction: bool,
    /// Pressure jumps at internal faces (lumped fans and porous jumps, ADR 0012); `None` leaves the solver unchanged.
    pub face_jump: Option<crate::lumped::FaceJump>,
    /// Per boundary face (index `f - n_internal`): `true` makes the mass flux of a fixed-velocity face zero while the momentum
    /// condition keeps the prescribed wall velocity (ADR 0072, the impermeable wall of revolution whose facets are not exactly
    /// perpendicular to its velocity). `None` (default) leaves the solver unchanged.
    pub impermeable: Option<Vec<bool>>,
    /// Momentum least-squares gradient on coupled (periodic) faces from the partner cell mapped into the owner's frame instead of the
    /// interpolated face value (ADR 0077 F-H0; exact for linear fields where the cells are not aligned across the seam). Default `false`.
    pub periodic_gradient_partner: bool,
    /// Treat the coupled (periodic) faces as the internal faces of the mesh continued across the seam (F-1784, ADR 1840; what
    /// `coupled_non_orth` with `coupled_convection` is for the transient solver, ADR 1544): the scheme's own face value, the limiter
    /// with the partner cell's value, the gradients with the partner cell as the point, the non-orthogonal part of momentum and
    /// pressure, the SIMPLEC flux compensation, and the partner coefficient in `h1` (`coupled_offdiag_in_h1`). Default `false`.
    pub coupled_scheme: bool,
    /// Slope limiter of the `linear_upwind` face extrapolation of the momentum equation (ADR 0081 part L): the cell gradient of each
    /// velocity component is multiplied by its limiter factor in the convection term only (the Laplacian's non-orthogonal correction
    /// keeps the unlimited gradient). `None` (default) leaves the solver unchanged; ignored for other schemes.
    pub linear_upwind_limiter: Option<crate::gradient::Limiter>,
    /// Cell velocity correction reconstructed from the face flux correction (ADR 0084, case value `solver.velocity_correction = "face_flux"`):
    /// `u = HbyA - rAtU grad(p_old) + (1/V) sum_f s_f (phi_f - phi_f(p_old)) (x_f - x_c)` instead of `HbyA - rAtU grad(p_new)`. Both are equal at a
    /// fixed point; the reconstruction carries only the pressure change the face fluxes carry, which removes the period-two pressure mode of the
    /// outer iteration on strongly non-orthogonal meshes. `false` (default) leaves the solver unchanged.
    pub reconstructed_correction: bool,
    /// SIMPLEC flux compensation `(rAtU - rAU) snGrad(p_old) |S|` on the boundary faces whose flux the pressure sets (fixed or
    /// mixed pressure, and periodic seams; ADR 0102), as internal faces get it. Without it a converged boundary flux carries `rAtU`
    /// where internal faces carry `rAU`, and the first iteration after a boundary pressure change puts `(rAtU - rAU) grad(p_old)`
    /// into the cell velocity next to the boundary uncompensated. `false` (default) leaves the solver unchanged.
    pub simplec_boundary_compensation: bool,
    /// Boundary faces whose fixed pressure follows the total flow with a lag (a network outlet), with the pressure of the iteration
    /// before (kinematic). With [`simplec_boundary_compensation`](Self::simplec_boundary_compensation) the compensation takes
    /// `grad(p_old)` there with this value instead of the new one, so that a change of the outlet pressure acts with `rAtU` as a change
    /// inside does; otherwise the loop of pressure and flow has almost no damping (ADR 1587). Nothing changes at a fixed point. Empty
    /// (default): the solver is unchanged.
    pub lagged_outlet_pressure: Vec<(std::ops::Range<usize>, f64)>,
    /// Frozen slope-limiter factors of the `linear_upwind` momentum convection, one vector per Cartesian component (ADR 0110): with `Some`
    /// the kernel uses these factors instead of recomputing `linear_upwind_limiter` from the iterate, which removes the limiter's switching
    /// between branches from the outer iteration. `None` (default) leaves the solver unchanged.
    pub frozen_limiter: Option<[Vec<f64>; 3]>,
    /// Diagnostic hook on the momentum convection gradient (ADR 0111): called per component with the cell values, the boundary values
    /// and the (limited) gradient the high-order correction uses, which it may change. `None` (default) leaves the solver unchanged.
    pub conv_gradient_hook: Option<ConvGradientHook>,
    /// Test-only localisation hook of ADR 0175: per-cell regions in which the momentum convection deferred correction
    /// (`conv`) or the explicit non-orthogonal Laplacian correction (`lap`) is removed. `None` (default) leaves the solver
    /// unchanged. Not set by the API.
    #[doc(hidden)]
    pub high_order_mask_test_only: Option<HighOrderMask>,
    /// Test-only under-relaxed deferred correction of ADR 0177 (ADR 0111 F-R): with `Some(beta)` the momentum convection
    /// correction source `c(u)` (the right-hand side beyond the upwind one) of every cell is relaxed,
    /// `c = c_prev + beta (c(u) - c_prev)`, the first relaxed iteration taking `c(u)`. `None` (default) leaves the solver
    /// unchanged and clears the state. Not set by the API.
    #[doc(hidden)]
    pub deferred_correction_relaxation_test_only: Option<f64>,
    /// Pressure-interpolation variant (ADR 0193, case value `solver.pressure_interpolation`): the face pressures of the Green-Gauss
    /// cell gradients and, for `BodyForceWeighted`, the non-orthogonal correction gradients and the body-force part of the face flux.
    /// `Linear` (default) leaves the solver unchanged.
    pub pressure_interpolation: PressureInterpolation,
    /// Gradient options of the explicit non-orthogonal flux of the momentum Laplacian (ADR 0204, case value
    /// `solver.gradient_equations.momentum` with the `solver.gradient_*` keys); `None` (default) assembles the plain Laplacian.
    pub gradient_momentum: Option<GradientOptions>,
    /// Take the offset of a wall cell's centre from the normal of its wall face into account (F-1447, ADR 1583): in the momentum
    /// equation where its diffusion operator has no gradient and so leaves the term out at faces with a fixed velocity
    /// ([`wall_offset`](crate::wall_offset)). Default off.
    pub wall_cell_offset: bool,
    /// Gradient options of the explicit non-orthogonal flux of the pressure equation, of the flux correction's internal faces and of
    /// the SIMPLEC non-orthogonal compensation (ADR 0204, `solver.gradient_equations.pressure`); `None` (default) leaves them
    /// unchanged. They act only with `non_orth_correctors > 0`, and not on the implicit solve of `implicit_non_orth_pressure`
    /// (ADR 0198, not set by the API), which keeps its own operator.
    pub gradient_pressure: Option<GradientOptions>,
    /// Solve the pressure equation with its non-orthogonal part implicit (ADR 0198, F-285): with `true` and
    /// `settings.non_orth_correctors > 0` the equation `A p = b_N(p) - D(HbyA)` that the corrector passes iterate on is solved by
    /// [`crate::pressure::solve_pressure_implicit_non_orth`] in place of those passes (with `BodyForceWeighted` its V2-c gradient),
    /// so its fixed points are those of the corrector passes. The deferred correction diverges where its step has an eigenvalue
    /// below -1 (F-208's warped mesh W from n = 32); the implicit solve does not. Ignored without correctors; periodic faces are
    /// not supported (panics); the linear-solver device is not used by it. F-285's fix is this field together with
    /// `reconstructed_correction`. `false` (default) leaves the solver unchanged. Not set by the API.
    pub implicit_non_orth_pressure: bool,
    /// State of `deferred_correction_relaxation_test_only`: the relaxed correction of each component.
    dc_state: [Vec<f64>; 3],
    /// Relaxed jump per face consistent with the relaxed pressure (face-jump hook state).
    jump_state: Vec<f64>,
    /// Momentum matrices turned into a CSR and an ILU(0) so far (diagnostic, F-1376, ADR 1467 D4).
    pub momentum_builds: usize,
    iteration: usize,
    /// Wall pressure gradient used in the previous iteration at every boundary face (SIMPLEC wall treatment of
    /// `wall_pressure_trapezoid`).
    wall_grad: Vec<f64>,
    /// `rAU / rAtU` of the previous iteration (wall pressure extrapolation with body forces).
    body_ratio: Vec<f64>,
    /// The same per boundary face with [`SimpleSettings::per_component_rau`]; not in a restart file (ADR 1506).
    own_ratio: Vec<f64>,
}

/// Regions of [`SimpleSolver::high_order_mask_test_only`] (ADR 0175), one entry per cell. A face is masked for a term iff its
/// owner or neighbour is in that term's region; a periodic face also iff the owner of its partner face is.
#[doc(hidden)]
#[derive(Debug, Clone, PartialEq)]
pub struct HighOrderMask {
    /// Cells whose faces carry no convection deferred correction (internal high-order and periodic central corrections).
    pub conv: Vec<bool>,
    /// Cells whose faces carry no explicit non-orthogonal correction in the momentum Laplacian.
    pub lap: Vec<bool>,
}

impl HighOrderMask {
    /// Per-face mask of a per-cell region (the face rule above).
    pub fn face_mask(geom: &FvGeometry, region: &[bool]) -> Vec<bool> {
        let mesh = &geom.mesh;
        let (own, nei) = (mesh.owner(), mesh.neighbour());
        let n_int = geom.n_internal;
        let mut m: Vec<bool> = (0..mesh.n_faces())
            .map(|f| region[own[f]] || (f < n_int && region[nei[f]]))
            .collect();
        for (pi, patch) in mesh.patches().iter().enumerate() {
            let Some(map) = &geom.periodic_partner[pi] else {
                continue;
            };
            for (j, f) in patch.faces().enumerate() {
                if region[own[map[j]]] {
                    m[f] = true;
                }
            }
        }
        m
    }
}

/// Diagnostic hook of [`SimpleSolver::conv_gradient_hook`]: (component, cell values, boundary values, convection gradient).
pub type ConvGradientHook = Box<dyn Fn(usize, &[f64], &[f64], &mut [Vec3]) + Send + Sync>;

/// Restartable solver state (everything that influences later iterations).
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleState {
    /// Iterations completed.
    pub iteration: usize,
    /// Cell velocities.
    pub u: Vec<Vec3>,
    /// Cell pressures.
    pub p: Vec<f64>,
    /// Face fluxes.
    pub phi: Vec<f64>,
}

impl SimpleSolver {
    /// Boundary-face pressures for the cell Green-Gauss gradients. By default the values of `pbc`. With
    /// `wall_pressure_trapezoid` the value on a fixed-velocity wall face is chosen so that the wall-normal
    /// component of the cell gradient equals the cell-centre body force exactly (the gradient of the
    /// linearly interpolated opposite faces is O(h) off for a curved pressure otherwise).
    fn gradient_wall_values(&self, pbc: &PressureBc, body: Option<&BodyForce>, p: &[f64]) -> Vec<f64> {
        let g = &self.geom;
        let mut out = boundary_values_pbc(g, pbc, p);
        let (Some(bf), true) = (body, self.wall_pressure_trapezoid) else {
            return out;
        };
        let mesh = &g.mesh;
        let (sf, own, nei, vol) = (
            mesh.face_area_vectors(),
            mesh.owner(),
            mesh.neighbour(),
            mesh.cell_volumes(),
        );
        let base = out.clone();
        for i in 0..out.len() {
            if !(pbc.fixed_u[i] && pbc.coupled[i].is_none()) {
                continue;
            }
            let f = g.n_internal + i;
            let c = own[f];
            let area = vec3::norm(sf[f]).max(1e-300);
            let nhat = vec3::scale(sf[f], 1.0 / area);
            let mut others = 0.0;
            for &fo in mesh.cell_faces(c) {
                if fo == f || g.empty[fo] {
                    continue;
                }
                let (pf, sign) = if fo < g.n_internal {
                    let w = g.weights[fo];
                    (
                        w * p[own[fo]] + (1.0 - w) * p[nei[fo]],
                        if own[fo] == c { 1.0 } else { -1.0 },
                    )
                } else {
                    (base[fo - g.n_internal], 1.0)
                };
                others += pf * sign * vec3::dot(sf[fo], nhat);
            }
            out[i] = (vol[c] * vec3::dot(bf.cell[c], nhat) - others) / area;
        }
        out
    }

    /// Green-Gauss cell gradient of the pressure `p` with the face pressures of [`Self::pressure_interpolation`] (ADR 0193):
    /// `Linear` is `green_gauss(p, gradient_wall_values, 0)` as before, `SkewCorrected` one skewness pass, `BodyForceWeighted`
    /// (with `bfw` built for a body force) V2-a and V2-b.
    fn pressure_gradient(
        &self,
        pbc: &PressureBc,
        body: Option<&BodyForce>,
        bfw: Option<&BodyForceWeighting>,
        p: &[f64],
    ) -> Vec<Vec3> {
        let bvals = self.gradient_wall_values(pbc, body, p);
        match (self.pressure_interpolation, bfw) {
            (_, Some(w)) => {
                let bv = w.boundary_values(&self.geom, p, &bvals);
                w.green_gauss(&self.geom, p, &bv)
            }
            (PressureInterpolation::SkewCorrected, None) => green_gauss(&self.geom, p, &bvals, 1),
            _ => green_gauss(&self.geom, p, &bvals, 0),
        }
    }

    /// V2-c of ADR 0193: the body-force-weighted least-squares gradient of `p` for the non-orthogonal corrections.
    fn bfw_least_squares(geom: &FvGeometry, pbc: &PressureBc, w: &BodyForceWeighting, p: &[f64]) -> Vec<Vec3> {
        let bv = w.boundary_values(geom, p, &boundary_values_pbc(geom, pbc, p));
        w.least_squares(geom, p, &bv)
    }

    /// Acceleration of every cell by the body force and the mean-velocity driver; `None` without either (F-1280, ADR 1481).
    pub fn body_acceleration(&self) -> Option<Vec<Vec3>> {
        let mut a = match (&self.body_force, &self.driver) {
            (None, None) => return None,
            (Some(b), _) => b.cell.clone(),
            (None, Some(_)) => vec![[0.0; 3]; self.geom.n_cells()],
        };
        if let Some(d) = &self.driver {
            let g = vec3::scale(d.dir, d.accel);
            a.iter_mut().for_each(|a| *a = vec3::add(*a, g));
        }
        Some(a)
    }

    /// Create a solver; initial flux is computed from the velocity field.
    pub fn new(geom: Arc<FvGeometry>, u: VectorField, p: ScalarField, settings: SimpleSettings) -> Self {
        let bu = u.boundary_values(&geom);
        let phi = face_flux(&geom, &u.values, &bu);
        let component_diag_correction = settings.component_diagonal;
        SimpleSolver {
            geom,
            settings,
            u,
            p,
            phi,
            history: Vec::new(),
            pressure_end: None,
            nu_face: None,
            body_force: None,
            sink: None,
            immersed: None,
            face_jump: None,
            impermeable: None,
            periodic_gradient_partner: false,
            coupled_scheme: false,
            linear_upwind_limiter: None,
            reconstructed_correction: false,
            simplec_boundary_compensation: false,
            lagged_outlet_pressure: Vec::new(),
            frozen_limiter: None,
            conv_gradient_hook: None,
            high_order_mask_test_only: None,
            deferred_correction_relaxation_test_only: None,
            pressure_interpolation: PressureInterpolation::Linear,
            gradient_momentum: None,
            wall_cell_offset: false,
            gradient_pressure: None,
            implicit_non_orth_pressure: false,
            dc_state: [Vec::new(), Vec::new(), Vec::new()],
            jump_state: Vec::new(),
            momentum_builds: 0,
            pseudo: None,
            pseudo_control: None,
            pseudo_scale_history: Vec::new(),
            residual_norm: ResidualNorm::Reference,
            record_parts: false,
            amg_pressure: false,
            parts_history: Vec::new(),
            component_residuals: [None; 3],
            pressure_parts_history: Vec::new(),
            driver: None,
            wall_pressure_trapezoid: false,
            coupled_body_pair_mean: false,
            conv_flux_offset: None,
            coupled_offdiag_in_h1: false,
            cyclic_partner_in_h1_test_only: false,
            component_diag_correction,
            iteration: 0,
            wall_grad: Vec::new(),
            body_ratio: Vec::new(),
            own_ratio: Vec::new(),
        }
    }

    /// Pseudo time step of every cell for the current state (None without pseudo-transient).
    pub fn pseudo_time_steps(&self) -> Option<Vec<f64>> {
        let ps = self.pseudo?;
        let g = &self.geom;
        let mesh = &g.mesh;
        let n = g.n_cells();
        let vol = mesh.cell_volumes();
        let dt: Vec<f64> = match ps.mode {
            PseudoMode::Physical { dt } => vec![dt; n],
            PseudoMode::Local { cfl } => (0..n)
                .map(|c| {
                    let mut rate = 0.0;
                    for &f in mesh.cell_faces(c) {
                        if g.empty[f] {
                            continue;
                        }
                        let nu = self.nu_face.as_ref().map_or(self.settings.nu, |v| v[f]);
                        rate += 0.5 * self.phi[f].abs() + nu * g.lap_coeff[f];
                    }
                    cfl * vol[c] / rate.max(1e-300)
                })
                .collect(),
            PseudoMode::Auto => {
                let dim = g.active.iter().filter(|&&a| a).count().max(1) as f64;
                let len = mesh.total_volume().powf(1.0 / dim);
                let ub = self.u.boundary_values(g);
                let umax = self
                    .u
                    .values
                    .iter()
                    .chain(ub.iter())
                    .map(|v| vec3::norm(*v))
                    .fold(0.0, f64::max)
                    .max(1e-12);
                vec![len / umax; n]
            }
        };
        let scale = self.pseudo_control.map_or(1.0, |c| c.scale);
        Some(dt.into_iter().map(|d| d * ps.factor * scale).collect())
    }

    /// Whether `simplec_wall_compensation` acts under the pressure conditions `pbc`.
    pub fn wall_compensation_acts(&self, pbc: &crate::pressure::PressureBc) -> bool {
        let s = &self.settings;
        let gap = !self.simplec_boundary_compensation && pbc.has_dirichlet();
        s.simplec_wall_compensation
            && s.coupling == Coupling::Simplec
            && !self.wall_pressure_trapezoid
            && !(s.wall_compensation_if_closed && gap)
    }

    /// Run one SIMPLE/SIMPLEC iteration.
    pub fn iterate(&mut self) -> IterationInfo {
        let g = self.geom.clone();
        let mesh = &g.mesh;
        let n = g.n_cells();
        let vol = mesh.cell_volumes();
        let sf = mesh.face_area_vectors();
        let n_int = g.n_internal;
        let s = self.settings.clone();
        self.iteration += 1;
        let u_old = copied(&self.u.values);

        // ---- momentum predictor ------------------------------------------
        let gamma_nu = match &self.nu_face {
            Some(v) => v.clone(),
            None => uniform_gamma(&g, s.nu),
        };
        let pseudo_dt = self.pseudo_time_steps();
        let body: Option<BodyForce> = match (&self.body_force, &self.driver) {
            (None, None) => None,
            (b, d) => {
                let mut tot = b.clone().unwrap_or_else(|| BodyForce::uniform(&g, [0.0; 3]));
                if let Some(d) = d {
                    tot.add(&BodyForce::uniform(&g, vec3::scale(d.dir, d.accel)));
                }
                Some(tot)
            }
        };
        let mut pbc = pressure_bc(&g, &self.u, &self.p);
        let wall_compensation = self.wall_compensation_acts(&pbc);
        let pushed = |bf: &BodyForce| {
            (0..pbc.coeffs.len()).any(|i| {
                let f = n_int + i;
                let all = vec3::norm(bf.cell[mesh.owner()[f]]) * vec3::norm(sf[f]);
                pbc.fixed_u[i] && pbc.coupled[i].is_none() && !g.empty[f] && bf.face[f].abs() > ROUNDING_SHARE * all
            })
        };
        let norm = match self.residual_norm {
            ResidualNorm::Auto if wall_compensation && body.as_ref().is_some_and(pushed) => ResidualNorm::Balance,
            ResidualNorm::Auto => ResidualNorm::Reference,
            written => written,
        };
        let mut wall_prev = self.wall_grad.clone();
        if let Some(bf) = &body {
            // Where the normal velocity is prescribed the flux is zero, so the pressure
            // gradient balances the body force there: extrapolate the wall pressure with
            // that gradient (the fixed-flux pressure condition) so that the cell-centred
            // gradient matches the cell-centred body force next to walls.
            for i in 0..pbc.coeffs.len() {
                if pbc.fixed_u[i] && pbc.coupled[i].is_none() {
                    let f = n_int + i;
                    let ratio = if wall_compensation {
                        1.0
                    } else if s.per_component_rau {
                        self.own_ratio.get(i).copied().unwrap_or(1.0)
                    } else {
                        self.body_ratio.get(mesh.owner()[f]).copied().unwrap_or(1.0)
                    };
                    let mut gradient = ratio * bf.face[f] / vec3::norm(sf[f]).max(1e-300);
                    if self.wall_pressure_trapezoid && s.coupling == Coupling::Simplec {
                        // SIMPLEC: the interior faces converge to dp/dn = f_f (the (rAU - rAtU) grad p_old term of
                        // the flux); apply the same lagged correction at walls so that the wall gradient also
                        // converges to f_f while the wall flux stays zero
                        if wall_prev.len() != pbc.coeffs.len() {
                            wall_prev = (0..pbc.coeffs.len())
                                .map(|j| bf.face[n_int + j] / vec3::norm(sf[n_int + j]).max(1e-300))
                                .collect();
                        }
                        let f_n = bf.face[f] / vec3::norm(sf[f]).max(1e-300);
                        gradient = ratio * f_n - (ratio - 1.0) * wall_prev[i];
                    }
                    pbc.coeffs[i] = crate::bc::FaceCoeffs {
                        a: 1.0,
                        b: g.dn[i] * gradient,
                        c: 0.0,
                        d: gradient,
                    };
                }
            }
        }
        let wall_used: Vec<f64> = pbc.coeffs.iter().map(|c| c.d).collect();
        let slopes = match &self.sink {
            Some(k) if s.resistance_at_inlets => {
                let ub = self.u.boundary_values(&g);
                crate::pressure::resistance_slopes(&g, k, &ub, self.impermeable.as_deref(), &pbc)
            }
            _ => Vec::new(),
        };
        crate::pressure::add_slopes(&g, &slopes, &mut pbc);
        // wall pressure used by the cell gradients only: with the trapezoid option the wall gradient is the mean
        // of the cell-centre and face force (the matrix and the flux keep the face value, so mass stays balanced)
        // ADR 0193: the body-force-weighted variant needs a body force; without one it is the linear path
        let bfw: Option<BodyForceWeighting> = match (self.pressure_interpolation, &body) {
            (PressureInterpolation::BodyForceWeighted, Some(bf)) => Some(BodyForceWeighting::new(&g, bf, &pbc)),
            _ => None,
        };
        let mut grad_p = self.pressure_gradient(&pbc, body.as_ref(), bfw.as_ref(), &self.p.values);
        if let Some(j) = &self.face_jump {
            if self.jump_state.len() != j.rise.len() {
                self.jump_state = vec![0.0; j.rise.len()];
            }
            let fix = j.gradient_fix(&g, &self.jump_state);
            for (a, b) in grad_p.iter_mut().zip(&fix) {
                *a = vec3::add(*a, *b);
            }
        }
        let edge_sink = (self.sink.clone()).filter(|_| s.resistance_at_edges != crate::porous_edge::EdgeRepair::Off);
        let edge_pressure = edge_sink.as_ref().filter(|_| s.resistance_at_edges.face_pressure());
        if edge_pressure.is_some() {
            assert!(
                self.face_jump.is_none(),
                "resistance_at_edges: not supported with a face jump (ADR 1588)"
            );
            // the steps are relaxed with the pressure, in the field that the jumps use
            self.jump_state.resize(mesh.n_faces(), 0.0);
            crate::porous_edge::add_to_gradient(&g, &self.jump_state, &mut grad_p);
        }
        // ADR 1587: the pressure conditions and the cell gradient of the compensation, with the outlet pressure of the iteration before
        let lagged = (self.simplec_boundary_compensation && !self.lagged_outlet_pressure.is_empty()).then(|| {
            let mut old = pbc.clone();
            for (faces, value) in &self.lagged_outlet_pressure {
                for i in faces.clone().map(|f| f - n_int).filter(|&i| !pbc.fixed_u[i]) {
                    old.coeffs[i] = crate::bc::FaceCoeffs::from_value(0.0, *value, g.dn[i]);
                }
            }
            let mut grad = self.pressure_gradient(&old, body.as_ref(), bfw.as_ref(), &self.p.values);
            if let Some(j) = &self.face_jump {
                for (a, b) in grad.iter_mut().zip(&j.gradient_fix(&g, &self.jump_state)) {
                    *a = vec3::add(*a, *b);
                }
            }
            if edge_pressure.is_some() {
                crate::porous_edge::add_to_gradient(&g, &self.jump_state, &mut grad);
            }
            (old, grad)
        });
        let mut a_p = vec![0.0; n];
        let mut h = vec![[0.0; 3]; n];
        let mut h1 = vec![0.0; n];
        let mut n_active = 0.0;
        let mut res_u: f64 = 0.0;
        let mut overflow = false;
        let mut parts_now: Vec<ResidualParts> = Vec::new();
        let mut scaled_parts: Vec<ResidualParts> = Vec::new();
        let mut balancing: f64 = 0.0;
        let mut comp_diag: Vec<Vec<f64>> = vec![Vec::new(); 3];
        let mut comp_x: Vec<Vec<f64>> = vec![Vec::new(); 3];
        // ADR 1506: rAU_k and rAtU_k of each component, zero for an inactive one
        assert!(
            !s.per_component_rau || (self.face_jump.is_none() && self.immersed.is_none()),
            "per_component_rau: not supported with a face jump or an immersed solid (ADR 1506)"
        );
        let mut own_rau = s.per_component_rau.then(|| [vec![[0.0; 3]; n], vec![[0.0; 3]; n]]);
        let ub = self.u.boundary_values(&g);
        let phi_conv: Vec<f64> = match &self.conv_flux_offset {
            Some(o) => self.phi.iter().zip(o).map(|(p, o)| p - o).collect(),
            None => copied(&self.phi),
        };
        // F-1784 (ADR 1840, opt-in): the periodic faces as internal ones
        type Slopes = [Option<Vec<Vec3>>; 3];
        let seam: Option<(crate::pressure::CoupledNonOrth, Slopes, Slopes)> = self.coupled_scheme.then(|| {
            assert!(
                self.gradient_momentum.is_none()
                    && self.gradient_pressure.is_none()
                    && self.pressure_interpolation != PressureInterpolation::BodyForceWeighted
                    && !self.implicit_non_orth_pressure
                    && self.frozen_limiter.is_none()
                    && self.conv_gradient_hook.is_none()
                    && self.high_order_mask_test_only.is_none()
                    && self.immersed.is_none(),
                "coupled_scheme: not supported with the gradient options, the body-force-weighted or implicit pressure equation, \
                 a frozen limiter, an immersed solid and the diagnostic hooks (ADR 1840)"
            );
            let cn = crate::pressure::CoupledNonOrth::build(&g, |pi| self.u.bc(pi).is_coupled());
            let cells = [0, 1, 2].map(|k| u_old.iter().map(|v| v[k]).collect::<Vec<f64>>());
            let bvals = [0, 1, 2].map(|k| ub.iter().map(|v| v[k]).collect::<Vec<f64>>());
            let grads = cn.vector_gradients(&g, &u_old, &cells, &bvals);
            let mut own = grads.clone();
            if let (Some(kind), ConvScheme::LinearUpwind) = (self.linear_upwind_limiter, s.convection) {
                for (k, gr) in own.iter_mut().enumerate() {
                    let Some(gr) = gr else { continue };
                    let psi = cn.vector_limiter(&g, &u_old, k, &bvals[k], gr, kind);
                    gr.iter_mut().zip(&psi).for_each(|(v, f)| *v = vec3::scale(*v, *f));
                }
            }
            (cn, grads, own)
        });
        let partners = if self.periodic_gradient_partner {
            crate::gradient::periodic_partner_points(&g, &self.u, &u_old)
        } else {
            Vec::new()
        };
        let ho_masks: Option<(Vec<bool>, Vec<bool>)> = self.high_order_mask_test_only.as_ref().map(|m| {
            (
                HighOrderMask::face_mask(&g, &m.conv),
                HighOrderMask::face_mask(&g, &m.lap),
            )
        });
        // the last matrix of the loop below, its CSR and its ILU(0)
        let mut factored: Option<(LduMatrix, CsrMatrix, Ilu0)> = None;
        for k in 0..3 {
            if !g.active[k] {
                continue;
            }
            n_active += 1.0;
            let cells: Vec<f64> = u_old.iter().map(|v| v[k]).collect();
            let mut bc = self.u.boundary_coeffs(&g, k);
            if s.rounded_symmetry {
                crate::bc::round_fixed_values(&mut bc);
            }
            let bvals: Vec<f64> = ub.iter().map(|v| v[k]).collect();
            let pk: Vec<(usize, Vec3, f64)> = partners.iter().map(|&(i, d, v)| (i, d, v[k])).collect();
            // ADR 1670 amendment 3 (opt-in): the convection's gradient over the point neighbours
            let turned = crate::gradient::turned_component(&g, |c| u_old[c], k);
            let wide = point_neighbour_gradient(&g, s.convection, &cells, &bvals, &turned);
            let grad = if s.convection.needs_gradient() || s.non_orth_correctors > 0 {
                match &seam {
                    Some((_, grads, _)) => grads[k].clone(),
                    None => Some(least_squares_partner(&g, &cells, &bvals, &pk)),
                }
            } else {
                None
            };
            let mut limited = match (self.linear_upwind_limiter, wide.as_ref().or(grad.as_ref())) {
                (Some(kind), Some(gr)) if s.convection == ConvScheme::LinearUpwind && seam.is_none() => {
                    let psi = match &self.frozen_limiter {
                        Some(f) => f[k].clone(),
                        None => crate::gradient::limiter(&g, &cells, &bvals, gr, kind),
                    };
                    Some(
                        gr.iter()
                            .zip(&psi)
                            .map(|(v, k)| vec3::scale(*v, *k))
                            .collect::<Vec<Vec3>>(),
                    )
                }
                _ => None,
            };
            limited = limited.or(wide);
            if let (Some(hook), Some(gr)) = (&self.conv_gradient_hook, &grad) {
                let mut v = limited.take().unwrap_or_else(|| gr.clone());
                hook(k, &cells, &bvals, &mut v);
                limited = Some(v);
            }
            let mut m = match &ho_masks {
                None if seam.is_some() && s.convection.needs_gradient() => {
                    let (cn, _, own) = seam.as_ref().expect("checked");
                    cn.vector_convection(&g, &phi_conv, &u_old, k, &bc, s.convection, own)
                }
                None => convection(
                    &g,
                    &phi_conv,
                    &cells,
                    &bc,
                    s.convection,
                    limited.as_deref().or(grad.as_deref()),
                ),
                Some((fc, _)) => crate::convection::convection_masked(
                    &g,
                    &phi_conv,
                    &cells,
                    &bc,
                    s.convection,
                    limited.as_deref().or(grad.as_deref()),
                    fc,
                ),
            };
            match self.deferred_correction_relaxation_test_only {
                None => self.dc_state[k].clear(),
                Some(beta) => {
                    let m_up = convection(&g, &phi_conv, &cells, &bc, ConvScheme::Upwind, None);
                    let first = self.dc_state[k].len() != n;
                    let mut c_new = vec![0.0; n];
                    for c in 0..n {
                        let cu = m.b[c] - m_up.b[c];
                        c_new[c] = if first {
                            cu
                        } else {
                            self.dc_state[k][c] + beta * (cu - self.dc_state[k][c])
                        };
                        m.b[c] = m_up.b[c] + c_new[c];
                    }
                    self.dc_state[k] = c_new;
                }
            }
            lag_boundary_inflow(&g, &phi_conv, &cells, &bc, &mut m);
            match &ho_masks {
                // ADR 0204 K3: the gradient options of the momentum Laplacian (`None`: the plain Laplacian)
                None => m.add(&laplacian_opt(
                    &g,
                    &gamma_nu,
                    &bc,
                    grad.as_deref(),
                    &cells,
                    &bvals,
                    self.gradient_momentum,
                )),
                Some((_, fl)) => m.add(&crate::diffusion::laplacian_masked(
                    &g,
                    &gamma_nu,
                    &bc,
                    grad.as_deref(),
                    fl,
                )),
            }
            if let (Some((cn, grads, _)), true) = (&seam, grad.is_some()) {
                cn.add_vector_rhs(&mut m.b, k, &gamma_nu, grads);
            }
            if self.wall_cell_offset && grad.is_none() {
                crate::wall_offset::add_to_rhs(&g, &gamma_nu, &bc, &cells, &bvals, &mut m.b);
            }
            if let Some(sink) = &self.sink {
                for c in 0..n {
                    m.a.diag[c] += sink[c] * vol[c];
                }
            }
            if let Some(ib) = &self.immersed {
                // ADR 0218 D3: the immersed-solid forcing, implicit coefficient and source
                for c in 0..n {
                    m.a.diag[c] += ib.coeff[c] * vol[c];
                    m.b[c] += ib.source[c][k] * vol[c];
                }
            }
            if let Some(dtc) = &pseudo_dt {
                for c in 0..n {
                    let a = vol[c] / dtc[c];
                    m.a.diag[c] += a;
                    m.b[c] += a * cells[c];
                }
            }
            // the size of the partner coefficient of a periodic face, as an internal face has it in the matrix
            let link = |f: usize| (-phi_conv[f]).max(0.0) - gamma_nu[f] * vec3::norm(sf[f]) * bc[f - n_int].c;
            if seam.is_some() {
                // `relax` raises a diagonal below the sum of its row (an outlet cell with a mass error); the partner belongs to the row
                let mut row = m.a.off_diag_abs_sum();
                for (i, &cpl) in g.coupled_face.iter().enumerate() {
                    if cpl && !g.empty[n_int + i] {
                        row[mesh.owner()[n_int + i]] += link(n_int + i);
                    }
                }
                for (c, row) in row.iter().enumerate() {
                    let more = (row - m.a.diag[c]).max(0.0);
                    m.a.diag[c] += more;
                    m.b[c] += more * cells[c];
                }
            }
            m.relax(s.alpha_u, &cells);
            if self.component_diag_correction {
                comp_diag[k] = copied(&m.a.diag);
            }
            // H operator (without pressure): b - sum offdiag u
            let mut hk = m.a.h_operator(&cells, &m.b);
            let off = m.a.off_diag_abs_sum();
            each_entry(&mut a_p, |c, a| *a += m.a.diag[c]);
            each_entry(&mut h1, |c, h| *h += off[c]);
            let mut own_h1 = own_rau.is_some().then(|| copied(&off));
            if self.coupled_offdiag_in_h1 || seam.is_some() {
                // ADR 0113 F1: a cyclic face keeps its partner coefficient in the lagged source; count it in h1 as an
                // internal face counts its neighbour (upwind convection part and the Laplacian partner coefficient)
                for (i, &cpl) in g.coupled_face.iter().enumerate() {
                    let f = n_int + i;
                    if cpl && !g.empty[f] {
                        h1[mesh.owner()[f]] += link(f);
                        if let Some(h) = &mut own_h1 {
                            h[mesh.owner()[f]] += link(f);
                        }
                    }
                }
            }
            if let (Some([au, atu]), Some(h)) = (&mut own_rau, &own_h1) {
                for c in 0..n {
                    let a = m.a.diag[c];
                    au[c][k] = vol[c] / a;
                    atu[c][k] = match s.coupling {
                        Coupling::Simple => au[c][k],
                        Coupling::Simplec => vol[c] / (a - h[c]).max(1e-3 * a),
                    };
                }
            }
            // solve with the pressure gradient as source
            let b = copied(&m.b);
            let mut sys = m;
            each_entry(&mut sys.b, |c, b| {
                *b -= vol[c] * grad_p[c][k];
                if let Some(bf) = &body {
                    *b += vol[c] * bf.cell[c][k];
                }
            });
            let r_k = if self.record_parts || norm != ResidualNorm::Reference {
                let parts = residual_parts(&sys, &cells);
                if self.record_parts {
                    parts_now.push(parts);
                }
                scaled_parts.push(parts);
                match norm {
                    ResidualNorm::Reference | ResidualNorm::Auto => normalised_residual(&sys, &cells),
                    ResidualNorm::Backward => parts.res_bwd(),
                    ResidualNorm::Scaled => 0.0,
                    ResidualNorm::Balance => {
                        let force = |c: usize| body.as_ref().map_or(0.0, |bf| bf.cell[c][k].abs());
                        let held: f64 = (0..n).map(|c| vol[c] * (grad_p[c][k].abs() + force(c))).sum();
                        balancing = nan_max(balancing, parts.scale + held);
                        0.0
                    }
                }
            } else {
                normalised_residual(&sys, &cells)
            };
            res_u = nan_max(res_u, r_k);
            self.component_residuals[k] =
                (!matches!(norm, ResidualNorm::Scaled | ResidualNorm::Balance)).then_some(r_k);
            let mut x = cells;
            let a = if sys.a.is_symmetric() {
                overflow |= sys.solve(&mut x, &s.momentum_solver).initial_residual.is_infinite();
                &sys.a
            } else {
                // F-1376 (ADR 1467 D4): one CSR and ILU(0) for the components whose matrices have the same bits
                let (_, csr, ilu) = match factored.take() {
                    Some(kept) if crate::pressure::same_ldu(&kept.0, &sys.a) => factored.insert(kept),
                    _ => {
                        self.momentum_builds += 1;
                        let csr = sys.a.to_csr();
                        let ilu = Ilu0::new(&csr);
                        factored.insert((sys.a, csr, ilu))
                    }
                };
                let stats = bicgstab(csr, &sys.b, &mut x, ilu, &s.momentum_solver);
                overflow |= stats.initial_residual.is_infinite();
                &factored.as_ref().expect("kept above").0
            };
            if s.h_from_solution && self.driver.is_none() {
                // classic SIMPLE: neighbour contributions from the solved predictor instead of the old iterate
                hk = a.h_operator(&x, &b);
            }
            if self.component_diag_correction {
                comp_x[k] = if s.h_from_solution && self.driver.is_none() {
                    x.clone()
                } else {
                    u_old.iter().map(|v| v[k]).collect()
                };
            }
            each_entry(&mut h, |c, h| h[k] = hk[c]);
            each_entry(&mut self.u.values, |c, u| u[k] = x[c]);
        }
        if norm == ResidualNorm::Balance {
            res_u = (scaled_parts.iter())
                .map(|p| p.res_balance(balancing))
                .fold(0.0, nan_max);
        }
        if norm == ResidualNorm::Scaled {
            let s_max = scaled_parts.iter().map(|p| p.scale).fold(0.0, nan_max);
            let n_max = scaled_parts.iter().map(|p| p.num).fold(0.0, nan_max);
            res_u = n_max / (s_max + 1e-30);
        }
        each_entry(&mut a_p, |_, a| *a /= n_active);
        each_entry(&mut h1, |_, h| *h /= n_active);
        if self.component_diag_correction && own_rau.is_none() {
            for c in 0..n {
                let ks: Vec<usize> = (0..3).filter(|&k| g.active[k]).collect();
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

        // ---- pressure equation --------------------------------------------
        let r_au: Vec<f64> = map_indexed(n, |c| vol[c] / a_p[c]);
        let r_atu: Vec<f64> = match s.coupling {
            Coupling::Simple => r_au.clone(),
            Coupling::Simplec => map_indexed(n, |c| vol[c] / (a_p[c] - h1[c]).max(1e-3 * a_p[c])),
        };
        self.body_ratio = (0..n).map(|c| r_au[c] / r_atu[c]).collect();
        // ADR 1506: their face coefficients `sum_k n_k^2 interp(rAU_k)`, and the difference the SIMPLEC flux terms carry
        let own_faces = own_rau
            .as_ref()
            .map(|r| [&r[0], &r[1]].map(|r| crate::own_rau::on_faces(&g, r)));
        let own_dr: Option<Vec<f64>> = own_faces
            .as_ref()
            .map(|[au, atu]| atu.iter().zip(au).map(|(t, a)| t - a).collect());
        let own_dr = own_dr.as_deref();
        if let Some([au, atu]) = &own_faces {
            self.own_ratio = (n_int..mesh.n_faces())
                .map(|f| if g.empty[f] { 1.0 } else { au[f] / atu[f] })
                .collect();
        }
        if self.wall_pressure_trapezoid && s.coupling == Coupling::Simplec && body.is_some() {
            self.wall_grad = wall_used.clone();
        }
        let hby_a0: Vec<Vec3> = map_indexed(n, |c| {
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
        });
        // SIMPLEC: cell velocity uses HbyA - (rAU - rAtU) grad p; the face flux uses the
        // compact form of the same correction (added below), built from the original HbyA.
        let mut hby_a = hby_a0.clone();
        if let Some(bf) = &body {
            for c in 0..n {
                for k in 0..3 {
                    if g.active[k] {
                        hby_a[c][k] += own_rau.as_ref().map_or(r_au[c], |r| r[0][c][k]) * bf.cell[c][k];
                    }
                }
            }
        }
        if s.coupling == Coupling::Simplec {
            let grad_old = lagged.as_ref().map_or(&grad_p, |l| &l.1);
            each_entry(&mut hby_a, |c, h| {
                for k in 0..3 {
                    let dr = own_rau
                        .as_ref()
                        .map_or(r_au[c] - r_atu[c], |[au, atu]| au[c][k] - atu[c][k]);
                    h[k] -= dr * grad_old[c][k];
                }
            });
        }
        let mut gamma_p = match &own_faces {
            Some([_, atu]) => atu.clone(),
            None => face_interpolate(&g, &r_atu),
        };
        // velocity that carries the boundary mass flux: the prescribed one, or its tangential part on impermeable faces
        let ub_mass_store: Vec<Vec3>;
        let ub_mass: &[Vec3] = match &self.impermeable {
            None => &ub,
            Some(mask) => {
                let sfb: Vec<Vec3> = (0..ub.len()).map(|i| sf[n_int + i]).collect();
                let (proj, _) = crate::bc::tangential_projection(&ub, &sfb);
                ub_mass_store = ub
                    .iter()
                    .zip(proj)
                    .zip(mask)
                    .map(|((u, p), &m)| if m { p } else { *u })
                    .collect();
                &ub_mass_store
            }
        };
        // HbyA at boundary faces: prescribed velocity or owner value
        let hb = boundary_hby_a(&g, &pbc, ub_mass, &hby_a0);
        let mut phi_hby_a = face_flux(&g, &hby_a0, &hb);
        // ADR 0234 D1 to D3: the flux of the fluid-solid faces at the surface crossing, the volume source of the solid cells
        let ib_src = self.immersed.as_ref().and_then(|ib| {
            let plain = bfw.is_none()
                && self.gradient_pressure.is_none()
                && !(self.implicit_non_orth_pressure && s.non_orth_correctors > 0);
            ib.reconstruct_face_flux(&hby_a0, &mut phi_hby_a, plain)
        });
        if let Some(bf) = &body {
            let mut r_au_f = match &own_faces {
                Some([au, _]) => au.clone(),
                None => face_interpolate(&g, &r_au),
            };
            if self.coupled_body_pair_mean {
                for (i, cp) in pbc.coupled.iter().enumerate() {
                    if let Some(gf) = *cp {
                        let (dp, dq) = (g.dn[i], g.dn[gf - n_int]);
                        let w = dq / (dp + dq);
                        r_au_f[n_int + i] = match &own_faces {
                            Some([au, _]) => w * au[n_int + i] + (1.0 - w) * au[gf],
                            None => w * r_au[mesh.owner()[n_int + i]] + (1.0 - w) * r_au[mesh.owner()[gf]],
                        };
                    }
                }
            }
            let non_orth = s.non_orth_correctors > 0;
            for f in 0..mesh.n_faces() {
                if !g.empty[f] {
                    // ADR 0193 V2-d: the internal body-force flux matched to the face pressure gradient
                    let a = match &bfw {
                        Some(w) if f < n_int => w.face_flux(&g, f, non_orth),
                        _ => bf.face[f],
                    };
                    phi_hby_a[f] += r_au_f[f] * a;
                }
            }
        }
        if body.is_some() && self.wall_pressure_trapezoid && s.coupling == Coupling::Simplec && !wall_prev.is_empty() {
            for i in 0..pbc.coeffs.len() {
                if pbc.fixed_u[i] && pbc.coupled[i].is_none() {
                    let f = n_int + i;
                    let c = mesh.owner()[f];
                    let dr = own_dr.map_or(r_au[c] - r_atu[c], |d| -d[f]);
                    phi_hby_a[f] -= dr * wall_prev[i] * vec3::norm(sf[f]);
                }
            }
        }
        if let Some(bf) = body.as_ref().filter(|_| wall_compensation) {
            // ADR 1539: the wall gradient is f_n, so the wall flux needs rAtU f_n |S| to stay zero
            for i in 0..pbc.coeffs.len() {
                let f = n_int + i;
                if pbc.fixed_u[i] && pbc.coupled[i].is_none() && !g.empty[f] {
                    let c = mesh.owner()[f];
                    phi_hby_a[f] += own_dr.map_or(r_atu[c] - r_au[c], |d| d[f]) * bf.face[f];
                }
            }
        }
        crate::pressure::hold_flux(&g, &slopes, &gamma_p, &mut phi_hby_a);
        if s.coupling == Coupling::Simplec {
            let corr = self.simplec_flux_correction(&r_au, &r_atu, own_dr, &self.p.values);
            each_entry(&mut phi_hby_a[..n_int], |f, phi| *phi += corr[f]);
            if s.simplec_non_orth_compensation && s.non_orth_correctors > 0 {
                let seam_gradient = seam.as_ref().map(|(cn, ..)| {
                    let p = &self.p.values;
                    cn.scalar_gradient(&g, p, &boundary_values_pbc(&g, &pbc, p))
                });
                let corr = self.simplec_non_orth_flux_correction(
                    &r_au,
                    &r_atu,
                    own_dr,
                    &pbc,
                    bfw.as_ref(),
                    seam_gradient.as_deref(),
                );
                for f in 0..n_int {
                    phi_hby_a[f] += corr[f];
                }
                if let (Some((cn, ..)), Some(gr)) = (&seam, &seam_gradient) {
                    let less: Vec<f64> = r_au.iter().zip(&r_atu).map(|(a, t)| a - t).collect();
                    let less = match own_dr {
                        Some(d) => d.iter().map(|d| -d).collect(),
                        None => face_interpolate(&g, &less),
                    };
                    cn.fix_flux(&mut phi_hby_a, &crate::pressure::coupled_gamma(&g, &pbc, &less), gr);
                }
            }
            if self.simplec_boundary_compensation || seam.is_some() {
                let old = lagged.as_ref().map_or(&pbc, |l| &l.0);
                let corr = self.simplec_boundary_flux_correction(&r_au, &r_atu, own_dr, old);
                for f in n_int..mesh.n_faces() {
                    if self.simplec_boundary_compensation || pbc.coupled[f - n_int].is_some() {
                        phi_hby_a[f] += corr[f];
                    }
                }
            }
        }
        if let Some(j) = &self.face_jump {
            // jump faces: phi (1 + G K) = phiHbyA + G R_explicit - G snGrad(p) with G = gamma_p lap, the same face
            // coefficient the flux correction uses (the jump is then exactly the removed part of the pressure)
            for f in 0..n_int {
                if g.empty[f] || (j.rise[f] == 0.0 && j.resist[f] == 0.0) {
                    continue;
                }
                let gu = gamma_p[f] * g.lap_coeff[f];
                let den = 1.0 + gu * j.resist[f];
                phi_hby_a[f] = (phi_hby_a[f] + gu * j.rise[f]) / den;
                gamma_p[f] /= den;
            }
        }
        if let Some(k) = edge_sink.as_ref().filter(|_| s.resistance_at_edges.flux()) {
            let r = |c: usize, f: usize| match &own_rau {
                None => r_au[c],
                Some([au, _]) => crate::own_rau::along(&au[c], g.normal(f)),
            };
            crate::porous_edge::correct_flux(&g, k, r, &mut phi_hby_a, &mut gamma_p);
        }
        let mut p_new = copied(&self.p.values);
        let p_old = copied(&self.p.values);
        let controls = PressureControls {
            p_ref: s.p_ref,
            non_orth_correctors: s.non_orth_correctors,
            solver: s.pressure_solver,
            amg: self.amg_pressure,
            linear: s.linear,
        };
        let want_parts = self.record_parts || matches!(norm, ResidualNorm::Scaled | ResidualNorm::Balance);
        let implicit = self.implicit_non_orth_pressure && s.non_orth_correctors > 0;
        // ADR 0204 K3: the gradient options of the pressure equation (`None`: the equation as before)
        let gp = self.gradient_pressure;
        let (res_p, p_iters, p_parts) = match (&bfw, gp) {
            // ADR 0198: the non-orthogonal part implicit (its own operator, without the gradient options)
            (None, _) if implicit => {
                let (r, it) = crate::pressure::solve_pressure_implicit_non_orth(
                    &g, &gamma_p, &pbc, &phi_hby_a, &mut p_new, &controls, None,
                );
                (r, it, None)
            }
            (Some(w), _) if implicit => {
                let grad = |p: &[f64]| Self::bfw_least_squares(&g, &pbc, w, p);
                let (r, it) = crate::pressure::solve_pressure_implicit_non_orth(
                    &g,
                    &gamma_p,
                    &pbc,
                    &phi_hby_a,
                    &mut p_new,
                    &controls,
                    Some(&grad),
                );
                (r, it, None)
            }
            (None, None) if seam.is_some() => {
                let (cn, ..) = seam.as_ref().expect("checked");
                crate::pressure::solve_pressure_parts_coupled(
                    &g, &gamma_p, &pbc, &phi_hby_a, &mut p_new, &controls, want_parts, cn,
                )
            }
            (None, None) => solve_pressure_parts_src(
                &g,
                &gamma_p,
                &pbc,
                &phi_hby_a,
                &mut p_new,
                &controls,
                want_parts,
                ib_src.as_deref(),
            ),
            (Some(w), None) => {
                // ADR 0193 V2-c: the non-orthogonal correction gradient of the pressure equation
                let grad = |p: &[f64]| Self::bfw_least_squares(&g, &pbc, w, p);
                crate::pressure::solve_pressure_parts_grad(
                    &g,
                    &gamma_p,
                    &pbc,
                    &phi_hby_a,
                    &mut p_new,
                    &controls,
                    want_parts,
                    Some(&grad),
                )
            }
            (Some(w), Some(o)) => {
                let grad = |p: &[f64]| Self::bfw_least_squares(&g, &pbc, w, p);
                crate::pressure::solve_pressure_parts_opt(
                    &g,
                    &gamma_p,
                    &pbc,
                    &phi_hby_a,
                    &mut p_new,
                    &controls,
                    want_parts,
                    Some(&grad),
                    Some(o),
                )
            }
            (None, Some(o)) => crate::pressure::solve_pressure_parts_opt(
                &g,
                &gamma_p,
                &pbc,
                &phi_hby_a,
                &mut p_new,
                &controls,
                want_parts,
                None,
                Some(o),
            ),
        };
        self.pressure_end = crate::pressure::last_end();
        let throughput = || {
            let through = (0..mesh.n_faces()).filter(|&f| !g.empty[f]);
            through.map(|f| phi_hby_a[f].abs()).sum::<f64>() * 0.5
        };
        let res_p = match (norm, p_parts) {
            (ResidualNorm::Scaled, Some(pp)) => pp.num / (pp.scale.max(throughput()) + 1e-30),
            (ResidualNorm::Balance, Some(pp)) => pp.res_balance(pp.norm_ref + throughput()),
            _ => res_p,
        };
        if self.record_parts {
            self.pressure_parts_history.push(p_parts);
        }
        // flux correction: phi = phiHbyA - rAtU_f snGrad(p) |S|
        // ADR 0193 V2-c: with the body-force-weighted variant the non-orthogonal part takes its gradient
        // ADR 0204 K3: with the pressure equation's gradient options the internal faces follow them too
        let flux_of = |p: &[f64]| match (&bfw, gp) {
            (None, None) => match &seam {
                Some((cn, ..)) => crate::pressure::corrected_flux_coupled(
                    &g,
                    &gamma_p,
                    &pbc,
                    &phi_hby_a,
                    p,
                    ub_mass,
                    s.non_orth_correctors > 0,
                    cn,
                ),
                None => corrected_flux(&g, &gamma_p, &pbc, &phi_hby_a, p, ub_mass, s.non_orth_correctors > 0),
            },
            (Some(w), None) => {
                let grad = (s.non_orth_correctors > 0).then(|| Self::bfw_least_squares(&g, &pbc, w, p));
                crate::pressure::corrected_flux_with(&g, &gamma_p, &pbc, &phi_hby_a, p, ub_mass, grad.as_deref())
            }
            (w, Some(o)) => {
                let grad = (s.non_orth_correctors > 0).then(|| match w {
                    Some(w) => Self::bfw_least_squares(&g, &pbc, w, p),
                    None => least_squares(&g, p, &boundary_values_pbc(&g, &pbc, p)),
                });
                crate::pressure::corrected_flux_opt(
                    &g,
                    &gamma_p,
                    &pbc,
                    &phi_hby_a,
                    p,
                    ub_mass,
                    grad.as_deref(),
                    Some(o),
                )
            }
        };
        self.phi = flux_of(&p_new);
        // ADR 0084: the cell-velocity correction reconstructed from the part of the face flux that depends on q = p_new - p_old
        let recon: Option<Vec<Vec3>> = if self.reconstructed_correction {
            let phi_old_p = flux_of(&p_old);
            let (cf, cc) = (mesh.face_centres(), mesh.cell_centres());
            let mut r = vec![[0.0; 3]; n];
            for f in 0..mesh.n_faces() {
                if g.empty[f] {
                    continue;
                }
                let dphi = self.phi[f] - phi_old_p[f];
                let o = mesh.owner()[f];
                r[o] = vec3::add(r[o], vec3::scale(vec3::sub(cf[f], cc[o]), dphi / vol[o]));
                if f < n_int {
                    let nb = mesh.neighbour()[f];
                    r[nb] = vec3::sub(r[nb], vec3::scale(vec3::sub(cf[f], cc[nb]), dphi / vol[nb]));
                }
            }
            Some(r)
        } else {
            None
        };

        // under-relax pressure, correct velocity
        each_entry(&mut self.p.values, |c, p| {
            *p = p_old[c] + s.alpha_p * (p_new[c] - p_old[c])
        });
        // velocity correction uses the new (unrelaxed-consistent) pressure gradient
        let mut grad_corr = self.pressure_gradient(&pbc, body.as_ref(), bfw.as_ref(), &p_new);
        if let Some(j) = &self.face_jump {
            let r_new = j.totals(&self.phi);
            let fix = j.gradient_fix(&g, &r_new);
            for (st, r) in self.jump_state.iter_mut().zip(&r_new) {
                *st += s.alpha_p * (r - *st);
            }
            for (a, b) in grad_corr.iter_mut().zip(&fix) {
                *a = vec3::add(*a, *b);
            }
        }
        if let Some(k) = edge_pressure {
            let steps = crate::porous_edge::face_pressure_steps(&g, k, &self.phi);
            for (st, new) in self.jump_state.iter_mut().zip(&steps) {
                *st += s.alpha_p * (new - *st);
            }
            crate::porous_edge::add_to_gradient(&g, &steps, &mut grad_corr);
        }
        each_entry(&mut self.u.values, |c, u| {
            for k in 0..3 {
                if g.active[k] {
                    let atu = own_rau.as_ref().map_or(r_atu[c], |r| r[1][c][k]);
                    u[k] = match &recon {
                        Some(r) => hby_a[c][k] - atu * grad_p[c][k] + r[c][k],
                        None => hby_a[c][k] - atu * grad_corr[c][k],
                    };
                }
            }
        });
        let mut max_du: f64 = 0.0;
        for (un, uo) in self.u.values.iter().zip(&u_old) {
            for k in 0..3 {
                if g.active[k] {
                    max_du = nan_max(max_du, (un[k] - uo[k]).abs());
                }
            }
        }
        // bulk-velocity driver: adapt the acceleration so the mean velocity approaches the target
        if let Some(d) = self.driver.as_mut() {
            let (mut ub, mut ra, mut vt) = (0.0, 0.0, 0.0);
            for c in 0..n {
                ub += vol[c] * vec3::dot(self.u.values[c], d.dir);
                ra += vol[c]
                    * match &own_rau {
                        Some([au, _]) => (0..3).map(|k| d.dir[k] * d.dir[k] * au[c][k]).sum(),
                        None => r_au[c],
                    };
                vt += vol[c];
            }
            let (ub, ra) = (ub / vt, ra / vt);
            d.accel += (d.target - ub) / ra.max(1e-300);
        }
        // continuity measure
        // ADR 1131 D4: each cell's sum alone over the thread pool, then the maximum in cell order as before
        let phi_new = &self.phi;
        let sums = map_indexed(n, |c| {
            let mut sum = 0.0;
            for &f in mesh.cell_faces(c) {
                if g.empty[f] {
                    continue;
                }
                sum += if f >= n_int || mesh.owner()[f] == c {
                    phi_new[f]
                } else {
                    -phi_new[f]
                };
            }
            sum
        });
        let mut cont: f64 = 0.0;
        for sum in sums {
            cont = nan_max(cont, sum.abs());
        }
        let area_scale = max_of(sf.len(), |f| vec3::norm(sf[f]));
        let info = IterationInfo {
            iteration: self.iteration,
            max_du,
            continuity: cont / area_scale.max(1e-300),
            p_iters,
            res_u,
            res_p,
            overflow,
        };
        if self.record_parts {
            self.parts_history.push(parts_now);
        }
        if let Some(c) = self.pseudo_control.as_mut() {
            self.pseudo_scale_history.push(c.scale);
            c.update(res_u.max(res_p));
        }
        self.history.push(info);
        info
    }

    /// The wall-pressure quantities lagged from the previous iteration (`wall_grad`, `body_ratio`); with [`set_lagged_state`](Self::set_lagged_state)
    /// a linearisation can evaluate one iteration as a function of `(u, p, phi)` alone (ADR 0111).
    pub fn lagged_state(&self) -> (Vec<f64>, Vec<f64>) {
        (self.wall_grad.clone(), self.body_ratio.clone())
    }

    /// Restore the lagged wall-pressure quantities captured with [`lagged_state`](Self::lagged_state).
    pub fn set_lagged_state(&mut self, wall_grad: Vec<f64>, body_ratio: Vec<f64>) {
        self.wall_grad = wall_grad;
        self.body_ratio = body_ratio;
    }

    /// The relaxed pressure jump per face (fans, porous jumps); empty before the first iteration with one (ADR 1395).
    pub fn jump_state(&self) -> &[f64] {
        &self.jump_state
    }

    /// Restore the relaxed pressure jump taken with [`jump_state`](Self::jump_state).
    pub fn set_jump_state(&mut self, jump: Vec<f64>) {
        self.jump_state = jump;
    }

    /// Capture the restartable state.
    pub fn snapshot(&self) -> SimpleState {
        SimpleState {
            iteration: self.iteration,
            u: self.u.values.clone(),
            p: self.p.values.clone(),
            phi: self.phi.clone(),
        }
    }

    /// Restore a state captured with [`snapshot`](Self::snapshot) (sizes must match the mesh).
    pub fn restore(&mut self, st: &SimpleState) -> rcfd_core::Result<()> {
        let (nc, nf) = (self.geom.n_cells(), self.geom.mesh.n_faces());
        if st.u.len() != nc || st.p.len() != nc || st.phi.len() != nf {
            return Err(rcfd_core::Error::InvalidValue {
                path: "checkpoint".into(),
                reason: "state size does not match the mesh".into(),
            });
        }
        self.u.values = st.u.clone();
        self.p.values = st.p.clone();
        self.phi = st.phi.clone();
        self.iteration = st.iteration;
        self.history.clear();
        Ok(())
    }

    /// Replace the cell velocity and pressure (for example by values interpolated from another
    /// mesh) and rebuild the face flux from the velocity and the boundary values. The iteration
    /// counter restarts at zero.
    pub fn set_fields(&mut self, u: Vec<Vec3>, p: Vec<f64>) -> rcfd_core::Result<()> {
        let nc = self.geom.n_cells();
        if u.len() != nc || p.len() != nc {
            return Err(rcfd_core::Error::InvalidValue {
                path: "initial fields".into(),
                reason: "field size does not match the mesh".into(),
            });
        }
        self.u.values = u;
        self.p.values = p;
        let bu = self.u.boundary_values(&self.geom);
        self.phi = face_flux(&self.geom, &self.u.values, &bu);
        self.iteration = 0;
        self.history.clear();
        Ok(())
    }

    /// Residual history as CSV (`iteration,res_u,res_p,continuity,max_du,p_iters`).
    pub fn history_csv(&self) -> String {
        let mut o = String::from("iteration,res_u,res_p,continuity,max_du,p_iters\n");
        for h in &self.history {
            o.push_str(&format!(
                "{},{:e},{:e},{:e},{:e},{}\n",
                h.iteration, h.res_u, h.res_p, h.continuity, h.max_du, h.p_iters
            ));
        }
        o
    }

    /// Explicit SIMPLEC flux correction `(rAtU - rAU)_f snGrad(p) |S|` from the old pressure
    /// (outward from the owner, internal faces; boundary faces carry none).
    fn simplec_flux_correction(&self, r_au: &[f64], r_atu: &[f64], own_dr: Option<&[f64]>, p: &[f64]) -> Vec<f64> {
        let g = &self.geom;
        let mesh = &g.mesh;
        let mut out = vec![0.0; mesh.n_faces()];
        each_entry(&mut out[..g.n_internal], |f, out| {
            let w = g.weights[f];
            let (o, nb) = (mesh.owner()[f], mesh.neighbour()[f]);
            let dr = match own_dr {
                Some(d) => d[f],
                None => w * (r_atu[o] - r_au[o]) + (1.0 - w) * (r_atu[nb] - r_au[nb]),
            };
            // phiHbyA += (rAtU - rAU) snGrad(p) |S|  ->  sign: HbyA' = HbyA - (rAU - rAtU) grad p
            // a pressure jump plane (face-jump hook) is not part of the smooth difference
            let jump = if self.face_jump.is_some() {
                self.jump_state.get(f).copied().unwrap_or(0.0)
            } else {
                0.0
            };
            *out = dr * g.lap_coeff[f] * (p[nb] - p[o] - jump);
        });
        out
    }

    /// Boundary part of the SIMPLEC flux compensation (ADR 0102): `(rAtU - rAU)_f snGrad(p_old) |S|` with the boundary forms of
    /// [`corrected_flux`] (owner value and the pressure condition's gradient; the distance-weighted pair mean and the partner-cell
    /// difference on periodic faces), so that `rAtU_f - (rAtU - rAU)_f = rAU_f` on every face whose flux the pressure sets. Zero on
    /// fixed-velocity faces.
    fn simplec_boundary_flux_correction(
        &self,
        r_au: &[f64],
        r_atu: &[f64],
        own_dr: Option<&[f64]>,
        pbc: &PressureBc,
    ) -> Vec<f64> {
        let g = &self.geom;
        let mesh = &g.mesh;
        let (own, sf, n_int) = (mesh.owner(), mesh.face_area_vectors(), g.n_internal);
        let dr: Vec<f64> = r_atu.iter().zip(r_au).map(|(a, b)| a - b).collect();
        let dr_f = own_dr.map_or_else(|| face_interpolate(g, &dr), <[f64]>::to_vec);
        let dr_f = crate::pressure::coupled_gamma(g, pbc, &dr_f);
        let p = &self.p.values;
        let mut out = vec![0.0; mesh.n_faces()];
        for f in n_int..mesh.n_faces() {
            let i = f - n_int;
            if g.empty[f] || pbc.fixed_u[i] {
                continue;
            }
            let sn = match pbc.coupled[i] {
                Some(q) => (p[own[q]] - p[own[f]]) / (g.dn[i] + g.dn[q - n_int]),
                None => pbc.coeffs[i].gradient(p[own[f]]),
            };
            out[f] = dr_f[f] * vec3::norm(sf[f]) * sn;
        }
        out
    }

    /// Non-orthogonal part of the SIMPLEC flux compensation, `(rAtU - rAU)_f k . grad(p_old)_f` with the least-squares cell
    /// gradient and boundary values of the pressure corrector (ADR 0050 D1); internal faces only.
    fn simplec_non_orth_flux_correction(
        &self,
        r_au: &[f64],
        r_atu: &[f64],
        own_dr: Option<&[f64]>,
        pbc: &PressureBc,
        bfw: Option<&BodyForceWeighting>,
        seam_gradient: Option<&[Vec3]>,
    ) -> Vec<f64> {
        let g = &self.geom;
        let mesh = &g.mesh;
        let (own, nei) = (mesh.owner(), mesh.neighbour());
        let sf = mesh.face_area_vectors();
        // ADR 0193 V2-c: the body-force-weighted gradient with that variant
        let gr = match (bfw, seam_gradient) {
            (Some(w), _) => Self::bfw_least_squares(g, pbc, w, &self.p.values),
            (None, Some(gr)) => gr.to_vec(),
            (None, None) => {
                let bv = boundary_values_pbc(g, pbc, &self.p.values);
                least_squares(g, &self.p.values, &bv)
            }
        };
        // ADR 0204 K3: the face rule of the pressure equation's gradient options (`None`: unchanged)
        let opts = self.gradient_pressure;
        let gr = match opts.and_then(|o| {
            let bv = boundary_values_pbc(g, pbc, &self.p.values);
            secondary_cell_gradient(g, &self.p.values, &bv, &gr, &o)
        }) {
            Some(l) => l,
            None => gr,
        };
        let face_correction = opts.is_some_and(|o| o.face_correction);
        let mut out = vec![0.0; mesh.n_faces()];
        for f in 0..g.n_internal {
            let d = g.delta[f];
            let delta = vec3::scale(d, vec3::dot(sf[f], sf[f]) / vec3::dot(sf[f], d));
            let k = vec3::sub(sf[f], delta);
            let w = g.weights[f];
            let gf = if face_correction {
                secondary_face_gradient(g, f, &gr, &self.p.values, true)
            } else {
                [0, 1, 2].map(|i| w * gr[own[f]][i] + (1.0 - w) * gr[nei[f]][i])
            };
            let dr = match own_dr {
                Some(d) => d[f],
                None => w * (r_atu[own[f]] - r_au[own[f]]) + (1.0 - w) * (r_atu[nei[f]] - r_au[nei[f]]),
            };
            out[f] = dr * vec3::dot(k, gf);
        }
        out
    }

    /// Iterate until the normalised momentum and pressure residuals are below the given criteria.
    pub fn run_until(&mut self, c: &ConvergenceCriteria) -> RunSummary {
        let mut last = IterationInfo {
            iteration: 0,
            max_du: f64::INFINITY,
            continuity: f64::INFINITY,
            p_iters: 0,
            res_u: f64::INFINITY,
            res_p: f64::INFINITY,
            overflow: false,
        };
        for _ in 0..c.max_iter {
            last = self.iterate();
            if last.res_u < c.res_u && last.res_p < c.res_p {
                return RunSummary {
                    iterations: last.iteration,
                    converged: true,
                    last,
                };
            }
        }
        RunSummary {
            iterations: last.iteration,
            converged: false,
            last,
        }
    }

    /// Iterate until the largest velocity change and the continuity error
    /// both fall below `tol`, or `max_iter` is reached.
    pub fn run(&mut self, max_iter: usize, tol: f64) -> RunSummary {
        let mut last = IterationInfo {
            iteration: 0,
            max_du: f64::INFINITY,
            continuity: f64::INFINITY,
            p_iters: 0,
            res_u: f64::INFINITY,
            res_p: f64::INFINITY,
            overflow: false,
        };
        for _ in 0..max_iter {
            last = self.iterate();
            if last.max_du < tol && last.continuity < 1e-6 {
                return RunSummary {
                    iterations: last.iteration,
                    converged: true,
                    last,
                };
            }
        }
        RunSummary {
            iterations: last.iteration,
            converged: false,
            last,
        }
    }
}

/// Continuity growth factor of the steady divergence guard (ADR 0077 K2).
pub const STEADY_GROWTH_FACTOR: f64 = 1e6;
/// Iterations over which K2 takes the smallest earlier continuity.
pub const STEADY_GROWTH_WINDOW: usize = 50;
/// Floor of the K2 reference, relative to the reference speed.
pub const STEADY_GROWTH_FLOOR: f64 = 1e-6;
/// Largest cell speed, relative to the reference speed, before K3 trips.
pub const STEADY_SPEED_FACTOR: f64 = 1e6;
/// Largest pressure range, relative to the reference pressure, before K4 trips.
pub const STEADY_PRESSURE_FACTOR: f64 = 1e12;

/// Where and why the steady divergence guard stopped a run (ADR 0077 part A).
#[derive(Debug, Clone, PartialEq)]
pub struct SteadyDivergence {
    /// Iteration that tripped.
    pub iteration: usize,
    /// `non_finite`, `continuity_growth`, `velocity_runaway` or `pressure_runaway`.
    pub kind: &'static str,
    /// `res_u`, `res_p`, `continuity`, `velocity`, `pressure`, `flux` or `linear residual`.
    pub quantity: &'static str,
    /// Cell holding the offending value (owner cell of a face), if any.
    pub cell: Option<usize>,
    /// The offending value.
    pub value: f64,
    /// The threshold that was exceeded (NaN for a non-finite value).
    pub limit: f64,
    /// Iteration with the smallest continuity before the trip (0 when there was none).
    pub last_good: usize,
    /// Continuity of `last_good`.
    pub last_good_continuity: f64,
}

impl SteadyDivergence {
    /// One-line located message; `centres` (cell centres of the mesh) adds the position of the cell.
    pub fn message(&self, centres: Option<&[Vec3]>) -> String {
        self.message_with_hint(centres, None)
    }

    /// [`message`](Self::message) with the closing advice replaced by `hint` when it is `Some` (ADR 0172 D4: the caller knows
    /// the scheme and the cell; this crate does not). `None` gives exactly the text of [`message`](Self::message).
    pub fn message_with_hint(&self, centres: Option<&[Vec3]>, hint: Option<&str>) -> String {
        let advice = hint.unwrap_or(
            "lower the relaxation factors (solver.alpha_u, solver.alpha_p) or use a more dissipative convection scheme",
        );
        let at = match (self.cell, centres) {
            (Some(c), Some(x)) if c < x.len() => {
                format!(", cell {c} at ({:.4e}, {:.4e}, {:.4e})", x[c][0], x[c][1], x[c][2])
            }
            (Some(c), _) => format!(", cell {c}"),
            _ => String::new(),
        };
        let what = if self.kind == "non_finite" {
            format!("{} is {} (not finite)", self.quantity, self.value)
        } else {
            format!("{} is {:.4e} (limit {:.4e})", self.quantity, self.value, self.limit)
        };
        let good = if self.last_good == 0 {
            "last good iteration 0 (none)".to_string()
        } else {
            format!(
                "last good iteration {} (continuity {:.3e})",
                self.last_good, self.last_good_continuity
            )
        };
        format!(
            "steady divergence guard: {}: {what} at iteration {}{at}; {good}; {advice}",
            self.kind, self.iteration
        )
    }
}

/// Divergence guard of the steady solvers (ADR 0077 part A): a read-only monitor called after every iteration.
///
/// K1 stops at any non-finite residual, continuity, cell velocity, cell pressure or face flux (always). The references are taken
/// at the first observed iteration: `U_ref` the largest cell or boundary-face speed, `P_ref = max(U_ref^2, pressure range)`. From
/// the second iteration on, with `runaway` set: K2 the continuity exceeds [`STEADY_GROWTH_FACTOR`] times the larger of its smallest
/// value over the last [`STEADY_GROWTH_WINDOW`] iterations and [`STEADY_GROWTH_FLOOR`] `U_ref`; K3 the largest cell speed exceeds
/// [`STEADY_SPEED_FACTOR`] `U_ref`; K4 the pressure range exceeds [`STEADY_PRESSURE_FACTOR`] `P_ref`. A zero reference switches its
/// criteria off. Also with `runaway` set, from the first iteration: a momentum solve whose residual was infinite
/// ([`IterationInfo::overflow`]).
#[derive(Debug, Clone)]
pub struct SteadyGuard {
    /// K2 to K4 active.
    pub runaway: bool,
    /// Largest ratio to the K2, K3 and K4 reference seen so far (diagnostics; the trip ratios are the factors).
    pub peak: [f64; 3],
    refs: Option<(f64, f64)>,
    recent: std::collections::VecDeque<f64>,
    best: (usize, f64),
}

impl SteadyGuard {
    /// A guard; `runaway = false` keeps only the non-finite check.
    pub fn new(runaway: bool) -> Self {
        SteadyGuard {
            runaway,
            peak: [0.0; 3],
            refs: None,
            recent: std::collections::VecDeque::new(),
            best: (0, f64::INFINITY),
        }
    }

    /// `(U_ref, P_ref)` once the first iteration has been observed.
    pub fn references(&self) -> Option<(f64, f64)> {
        self.refs
    }

    /// Check the state after an iteration; returns the record of a trip.
    pub fn check(
        &mut self,
        geom: &FvGeometry,
        info: &IterationInfo,
        u: &VectorField,
        p: &[f64],
        phi: &[f64],
    ) -> Option<SteadyDivergence> {
        let (last_good, last_good_continuity) = if self.best.0 == 0 { (0, f64::NAN) } else { self.best };
        let trip = |kind, quantity, cell, value, limit| {
            Some(SteadyDivergence {
                iteration: info.iteration,
                kind,
                quantity,
                cell,
                value,
                limit,
                last_good,
                last_good_continuity,
            })
        };
        // fields first, so that a non-finite state is reported with its cell (its reported maxima are NaN too, ADR 0081 part N)
        if let Some(c) = u.values.iter().position(|v| v.iter().any(|x| !x.is_finite())) {
            let v = u.values[c].iter().copied().find(|x| !x.is_finite()).unwrap_or(f64::NAN);
            return trip("non_finite", "velocity", Some(c), v, f64::NAN);
        }
        if let Some(c) = p.iter().position(|x| !x.is_finite()) {
            return trip("non_finite", "pressure", Some(c), p[c], f64::NAN);
        }
        if let Some(f) = phi.iter().position(|x| !x.is_finite()) {
            return trip(
                "non_finite",
                "flux",
                geom.mesh.owner().get(f).copied(),
                phi[f],
                f64::NAN,
            );
        }
        for (q, v) in [
            ("res_u", info.res_u),
            ("res_p", info.res_p),
            ("continuity", info.continuity),
        ] {
            if !v.is_finite() {
                return trip("non_finite", q, None, v, f64::NAN);
            }
        }
        let (mut umax, mut ucell) = (0.0f64, 0);
        for (c, v) in u.values.iter().enumerate() {
            let s = vec3::norm(*v);
            if s > umax {
                (umax, ucell) = (s, c);
            }
        }
        let (mut lo, mut hi, mut pcell) = (f64::INFINITY, f64::NEG_INFINITY, 0);
        for (c, &x) in p.iter().enumerate() {
            lo = lo.min(x);
            hi = hi.max(x);
            if x.abs() > p[pcell].abs() {
                pcell = c;
            }
        }
        let range = if p.is_empty() { 0.0 } else { hi - lo };
        let cont = info.continuity;
        match self.refs {
            None => {
                let ub = u.boundary_values(geom);
                let mut u_ref = umax;
                for (i, v) in ub.iter().enumerate() {
                    if !geom.empty[geom.n_internal + i] {
                        u_ref = u_ref.max(vec3::norm(*v));
                    }
                }
                self.refs = Some((u_ref, (u_ref * u_ref).max(range)));
            }
            Some((u_ref, p_ref)) if self.runaway => {
                if u_ref > 0.0 && !self.recent.is_empty() {
                    let floor = self
                        .recent
                        .iter()
                        .copied()
                        .fold(f64::INFINITY, f64::min)
                        .max(STEADY_GROWTH_FLOOR * u_ref);
                    self.peak[0] = self.peak[0].max(cont / floor);
                    if cont > STEADY_GROWTH_FACTOR * floor {
                        let div = crate::pressure::divergence(geom, phi);
                        let cell = (0..div.len()).max_by(|&a, &b| div[a].abs().total_cmp(&div[b].abs()));
                        return trip(
                            "continuity_growth",
                            "continuity",
                            cell,
                            cont,
                            STEADY_GROWTH_FACTOR * floor,
                        );
                    }
                }
                if u_ref > 0.0 {
                    self.peak[1] = self.peak[1].max(umax / u_ref);
                    if umax > STEADY_SPEED_FACTOR * u_ref {
                        return trip(
                            "velocity_runaway",
                            "velocity",
                            Some(ucell),
                            umax,
                            STEADY_SPEED_FACTOR * u_ref,
                        );
                    }
                }
                if p_ref > 0.0 {
                    self.peak[2] = self.peak[2].max(range / p_ref);
                    if range > STEADY_PRESSURE_FACTOR * p_ref {
                        return trip(
                            "pressure_runaway",
                            "pressure",
                            Some(pcell),
                            range,
                            STEADY_PRESSURE_FACTOR * p_ref,
                        );
                    }
                }
            }
            Some(_) => {}
        }
        // last, so that a run that trips on its state keeps that record (F-1489, ADR 1618)
        if self.runaway && info.overflow {
            return trip("non_finite", "linear residual", None, f64::INFINITY, f64::NAN);
        }
        self.recent.push_back(cont);
        if self.recent.len() > STEADY_GROWTH_WINDOW {
            self.recent.pop_front();
        }
        if cont < self.best.1 {
            self.best = (info.iteration, cont);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bc::FixedValue;
    use rcfd_mesh::gen::cavity_2d;

    fn small_cavity(coupling: Coupling) -> SimpleSolver {
        let geom = Arc::new(FvGeometry::new(Arc::new(cavity_2d(10, 1.0).unwrap())).unwrap());
        let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
        u.set_bc(&geom, "lid", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
            .unwrap();
        u.set_bc(&geom, "walls", Box::new(FixedValue::vector([0.0; 3])))
            .unwrap();
        let p = ScalarField::uniform("p", &geom, 0.0);
        SimpleSolver::new(geom, u, p, SimpleSettings::new(0.01, coupling))
    }

    #[test]
    fn residual_criteria_stop_the_run_and_flux_is_conservative() {
        for coupling in [Coupling::Simple, Coupling::Simplec] {
            let mut s = small_cavity(coupling);
            let r = s.run_until(&ConvergenceCriteria {
                max_iter: 3000,
                res_u: 1e-7,
                res_p: 1e-7,
            });
            assert!(r.converged, "{coupling:?}: {:?}", r.last);
            assert!(r.iterations < 3000);
            assert!(r.last.continuity < 1e-8, "{:?}", r.last);
            // residuals decrease by orders of magnitude over the run
            assert!(s.history.first().unwrap().res_u > 1e3 * s.history.last().unwrap().res_u);
            // reference cell pins the pressure level
            assert!(s.p.values[0].abs() < 0.5);
        }
    }

    #[test]
    fn restore_rejects_wrong_sizes() {
        let mut s = small_cavity(Coupling::Simple);
        let mut st = s.snapshot();
        st.p.pop();
        assert!(s.restore(&st).is_err());
    }
}
