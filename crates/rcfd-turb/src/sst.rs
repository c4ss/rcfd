//! k-omega SST eddy-viscosity model, Menter 2003 formulation (F-043).
//!
//! Source: F. R. Menter, M. Kuntz and R. Langtry, "Ten years of industrial experience with the SST
//! turbulence model", Turbulence, Heat and Mass Transfer 4 (2003) 625-632, as tabulated on the NASA
//! Turbulence Modeling Resource SST page (https://tmbwg.github.io/turbmodels/sst.html, fetched in
//! wave 7; see docs/reference-data.md). Incompressible, kinematic form (`rho = 1`):
//!
//! ```text
//! div(phi k)     - div((nu + sigma_k nu_t) grad k)     = P~ - beta* omega k
//! div(phi omega) - div((nu + sigma_w nu_t) grad omega) = gamma P~/nu_t - beta omega^2 + (1 - F1) CD
//! P = nu_t S^2,  P~ = min(P, 10 beta* k omega),  S = sqrt(2 S_ij S_ij)
//! CD = 2 sigma_w2 / omega  grad k . grad omega
//! nu_t = a1 k / max(a1 omega, S F2)
//! F1 = tanh(arg1^4), arg1 = min(max(sqrt(k)/(beta* omega d), 500 nu/(d^2 omega)),
//!                               4 sigma_w2 k/(max(CD, 1e-10) d^2))
//! F2 = tanh(arg2^2), arg2 = max(2 sqrt(k)/(beta* omega d), 500 nu/(d^2 omega))
//! phi = F1 phi_1 + (1 - F1) phi_2 for sigma_k, sigma_w, beta, gamma
//! ```
//!
//! Constants (SST-2003): `beta* = 0.09`, `a1 = 0.31`, set 1 `sigma_k = 0.85`, `sigma_w = 0.5`,
//! `beta = 0.075`, `gamma = 5/9`; set 2 `sigma_k = 1`, `sigma_w = 0.856`, `beta = 0.0828`,
//! `gamma = 0.44`.
//!
//! Wall treatment (rcfd, automatic in the sense of Menter and Esch, "Elements of industrial heat
//! transfer predictions", 16th Brazilian Congress of Mechanical Engineering, 2001): the wall shear
//! comes from Spalding's single-formula law of the wall ([`crate::wall::SpaldingLaw`]), valid from
//! `y+ ~ 1` to the log layer. In the wall-adjacent cell `omega = sqrt(omega_vis^2 + omega_log^2)`
//! with `omega_vis = 6 nu / (beta_1 y^2)` and `omega_log = u_tau / (sqrt(beta*) kappa y)`, the strain is
//! the Spalding velocity gradient, and the production is the turbulent share of the wall shear
//! stress times that gradient. `k` has zero gradient at walls.
//!
//! Transient form (F-286, ADR 0199 D1): after [`KOmegaSst::begin_step`] every sweep adds the time derivative of the momentum's
//! time scheme (`rcfd_fv::ddt::add_ddt`, old levels fixed for the step) in place of the implicit under-relaxation, and the eddy
//! viscosity is not relaxed. The `pimple` solver makes one sweep at the start of every outer iteration. A model that never
//! starts a step (the steady algorithms) runs the steady sweep unchanged.

use crate::eddy::{effective_viscosity, pair_periodic_faces, patch_faces, SeamDiffusivity};
use crate::kepsilon::{impose_rows, velocity_gradient, WallEpsilonRows};
use crate::restart::{self, Levels, Reader, RestartState};
use crate::wall::{wall_distance, Roughness, SpaldingLaw};
use rcfd_core::vec3;
use rcfd_core::Result;
use rcfd_fv::convection::{convection, ConvScheme};
use rcfd_fv::ddt::{add_ddt, History, TimeScheme};
use rcfd_fv::diffusion::{laplacian_opt, GradientOptions};
use rcfd_fv::gradient::{green_gauss, least_squares, point_neighbour_gradient};
use rcfd_fv::pressure::CoupledNonOrth;
use rcfd_fv::{FvGeometry, FvMatrix, PeriodicPair, ScalarField, VectorField};
use rcfd_linalg::vecops::{map_costly, map_indexed};
use rcfd_linalg::SolveControl;
use std::sync::Arc;

mod moving;
pub mod variable_density;

/// `beta*` (and `C_mu` of the k-epsilon family).
pub const BETA_STAR: f64 = 0.09;
const A1: f64 = 0.31;
const SIGMA_K: [f64; 2] = [0.85, 1.0];
const SIGMA_W: [f64; 2] = [0.5, 0.856];
const BETA: [f64; 2] = [0.075, 0.0828];
const GAMMA: [f64; 2] = [5.0 / 9.0, 0.44];

/// Model variant (F-043, ADR 0015).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SstVariant {
    /// Menter 2003 SST (the NASA TMR form), default.
    Sst,
    /// Menter 1994 baseline model: `nu_t = k/omega` (no a1 limiter, no F2), `sigma_k1 = 0.5`, `gamma_i` from the
    /// consistency relation `beta_i/beta* - sigma_wi kappa^2/sqrt(beta*)` with `kappa = 0.41`.
    Bsl,
}

/// Wall omega / wall-shear options (F-203 wall-omega options, ADR 0015).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SstWallMode {
    /// Spalding wall law for the shear and strain, cell omega fixed for `y+ > 5` (default, see the module docs).
    Automatic,
    /// Plain low-Re boundary conditions of the TMR page: `k = 0` and `omega = 10 * 6 nu/(beta1 y1^2)` on the wall
    /// face, laminar wall shear, no wall law, no cell fixing. Needs `y+` of order 1.
    LowRe,
}

/// BSL `gamma_i = beta_i/beta* - sigma_wi kappa^2/sqrt(beta*)`.
pub fn bsl_gamma(i: usize) -> f64 {
    BETA[i] / BETA_STAR - SIGMA_W[i] * 0.41f64.powi(2) / BETA_STAR.sqrt()
}

/// Blending function `F1` from the local state (`d` wall distance, `cd` the cross-diffusion
/// `2 sigma_w2/omega grad k . grad omega`).
pub fn blend_f1(k: f64, omega: f64, d: f64, nu: f64, cd: f64) -> f64 {
    let a = (k.sqrt() / (BETA_STAR * omega * d)).max(500.0 * nu / (d * d * omega));
    let b = 4.0 * SIGMA_W[1] * k / (cd.max(1e-10) * d * d);
    a.min(b).powi(4).tanh()
}

/// Blending function `F2`.
pub fn blend_f2(k: f64, omega: f64, d: f64, nu: f64) -> f64 {
    let a = (2.0 * k.sqrt() / (BETA_STAR * omega * d)).max(500.0 * nu / (d * d * omega));
    (a * a).tanh()
}

/// Strain-rate magnitude `S = sqrt(2 S_ij S_ij)` of cell `c` from the velocity gradient `gr[i][c][j] = d u_i / d x_j`
/// (NASA TMR SST page; the vorticity magnitude is NOT used by the 2003 form).
pub(crate) fn strain_magnitude(gr: &[Vec<[f64; 3]>], c: usize) -> f64 {
    let mut s2 = 0.0;
    for i in 0..3 {
        for j in 0..3 {
            let sij = 0.5 * (gr[i][c][j] + gr[j][c][i]);
            s2 += sij * sij;
        }
    }
    (2.0 * s2).sqrt()
}

/// Limited production `P~ = min(P, 10 beta* k omega)` of both equations (SST-2003, TMR SST page).
pub fn limited_production(p: f64, k: f64, omega: f64) -> f64 {
    p.min(10.0 * BETA_STAR * k * omega)
}

/// Cross-diffusion `2 sigma_w2 / omega  grad k . grad omega` (without the `(1 - F1)` factor and without the 1e-10 floor of F1).
pub fn cross_diffusion(grad_k: [f64; 3], grad_w: [f64; 3], omega: f64) -> f64 {
    2.0 * SIGMA_W[1] / omega * vec3::dot(grad_k, grad_w)
}

/// Splits the omega-equation cross-diffusion term `cdc = (1 - F1) CD` into an explicit source and an implicit
/// (always non-negative) diagonal coefficient; on the right-hand side `source - coefficient * omega = cdc` for either sign
/// of `cdc` (the coefficient is added to the matrix diagonal, i.e. it is a sink when `cdc < 0`).
pub fn cross_diffusion_split(cdc: f64, omega: f64) -> (f64, f64) {
    if cdc >= 0.0 {
        (cdc, 0.0)
    } else {
        (0.0, -cdc / omega.max(1e-30))
    }
}

/// Blend `phi = F1 phi_1 + (1 - F1) phi_2` of an inner/outer constant pair.
pub fn blend_constant(f1: f64, a: [f64; 2]) -> f64 {
    f1 * a[0] + (1.0 - f1) * a[1]
}

/// Wall value of omega on a wall face, `10 * 6 nu / (beta_1 y^2)` with `y` the first-cell centre distance (TMR SST page).
pub fn wall_omega(nu: f64, y: f64) -> f64 {
    10.0 * 6.0 * nu / (BETA[0] * y * y)
}

/// y+ of the centre of a second cell up to which [`KOmegaSst::set_second_cells`] gives omega its viscous value, and from which on it
/// leaves the cell to the equation (F-1844, ADR 1900).
pub const SECOND_CELL_Y_PLUS: [f64; 2] = [3.5, 6.0];

/// Weight of the viscous value of omega in a second cell: 1 up to the first of [`SECOND_CELL_Y_PLUS`], 0 from the second one on, a
/// straight line between.
pub fn second_cell_weight(y_plus: f64) -> f64 {
    let [full, none] = SECOND_CELL_Y_PLUS;
    ((none - y_plus) / (none - full)).clamp(0.0, 1.0)
}

/// What the diagonal `diagonal` of a row gains, and times `value` its right-hand side, so that the row reads
/// `(1 - weight) (row) + weight diagonal (x - value) = 0`, divided by `1 - weight`. At most 1e8 times the diagonal.
fn drawing_diagonal(diagonal: f64, weight: f64) -> f64 {
    diagonal.abs().max(1e-30) * (weight / (1.0 - weight).max(1e-30)).min(1e8)
}

/// Time levels of a transient run (F-286, ADR 0199 D1).
#[derive(Clone)]
struct SstTime {
    /// Time scheme of the step in progress.
    scheme: TimeScheme,
    /// Size of the step in progress.
    dt: f64,
    /// Old levels of k.
    k: History,
    /// Old levels of omega.
    w: History,
}

/// k-omega SST model state (steady; transient after [`KOmegaSst::begin_step`]).
#[derive(Clone)]
pub struct KOmegaSst {
    /// Geometry.
    pub geom: Arc<FvGeometry>,
    /// Turbulent kinetic energy (m^2/s^2).
    pub k: ScalarField,
    /// Specific dissipation rate (1/s).
    pub omega: ScalarField,
    /// Laminar kinematic viscosity.
    pub nu: f64,
    /// Eddy viscosity of every cell (under-relaxed).
    pub nut: Vec<f64>,
    /// Wall eddy viscosity of the wall faces `(global face, nu_t,w)`.
    pub wall_nut: Vec<(usize, f64)>,
    /// Law of the wall used for the wall shear.
    pub law: SpaldingLaw,
    /// Wall-cell `y+` above which omega of the wall cell is fixed to the blended viscous/log value
    /// instead of being solved with the Menter wall value on the wall face.
    pub omega_fix_y_plus: f64,
    /// Convection scheme of k and omega.
    pub convection: ConvScheme,
    /// Implicit under-relaxation of k and omega.
    pub relax_turb: f64,
    /// Explicit under-relaxation of the eddy viscosity.
    pub relax_nut: f64,
    /// Linear solver controls.
    pub solver: SolveControl,
    /// Model variant (default [`SstVariant::Sst`]).
    pub variant: SstVariant,
    /// Wall treatment mode (default [`SstWallMode::Automatic`]); change it with [`KOmegaSst::set_wall_mode`].
    pub wall_mode: SstWallMode,
    /// Equivalent-sand-grain roughness of the wall patches (default smooth; `Automatic` mode only).
    pub roughness: Roughness,
    /// Whether the omega production of a wall cell stays below `gamma S^2` (F-1488, ADR 1616), `S` being the gradient of the law
    /// of the wall there. `false` (default): the production of the law is divided by the eddy viscosity of the cell, which has no
    /// bound when that vanishes. The published production `gamma P / nu_t` with `P = nu_t S^2` keeps the bound by itself.
    pub bounded_wall_production: bool,
    /// How the omega of the wall cells above `omega_fix_y_plus` is imposed (F-1794, ADR 1850). `Penalty` (default): a diagonal 1e8 times
    /// larger, whose residual can end the solve before the other cells are solved. `Exact`: the value alone.
    pub wall_omega_rows: WallEpsilonRows,
    /// Whether a cell whose old levels sum below zero in a BDF2 step takes the implicit Euler step (F-1490, ADR 1619), for k and
    /// for omega each by its own levels. `false` (default): BDF2 in every cell, clipped when the solve gives a value below zero.
    pub time_fallback: bool,
    /// The cells next to the wall cells, each with its nearest wall face (an index into `wall_faces`), when their omega is drawn to
    /// its viscous value ([`KOmegaSst::set_second_cells`], F-1844, ADR 1900). Empty (default): left to the equation.
    second_cells: Vec<(usize, usize)>,
    /// Cells of the last solve of k and of omega that took that step.
    fallbacks: [usize; 2],
    /// Gradient options of the explicit non-orthogonal flux of the transport equations' diffusion term (ADR 0204, case value
    /// `solver.gradient_equations.turbulence`); `None` (default) assembles the plain Laplacian. They act only where `convection`
    /// computes a cell gradient.
    pub gradient: Option<GradientOptions>,
    wall_names: Vec<String>,
    wall_dist: Vec<f64>,
    wall_faces: Vec<usize>,
    cell_wall_face: Vec<usize>,
    /// Equally near walls of a cell: take the faster one (F-1754, ADR 1810); `None` keeps the choice by distance alone.
    equal_walls: Option<crate::corner::EqualWalls>,
    f1: Vec<f64>,
    y_plus: Vec<f64>,
    started: bool,
    /// `None` until the first transient step starts (the steady path never sets it).
    time: Option<SstTime>,
    /// The periodic pairs when every pair takes one diffusivity (F-295, ADR 0205); `None`: each face its owner's value.
    seam_pairs: Option<Vec<PeriodicPair>>,
    /// The periodic pairs when k and omega take the partner's value at the new level (F-1252, ADR 1302); `None`: the value of
    /// the last sweep.
    implicit_pairs: Option<Vec<PeriodicPair>>,
    /// Whether k and omega treat the periodic faces as internal ones in a scheme with a gradient (F-1322, ADR 1394).
    coupled_scheme: bool,
    /// The sliding step in progress (F-1046, ADR 1273); `None` on every mesh at rest.
    moving: Option<moving::SstMoving>,
}

impl KOmegaSst {
    /// New model with uniform initial `k` and `omega`; `walls` are the wall patch names.
    pub fn new(geom: Arc<FvGeometry>, nu: f64, walls: &[&str], k0: f64, omega0: f64) -> Result<Self> {
        let wall_dist = wall_distance(&geom.mesh, walls)?;
        let wall_faces = patch_faces(&geom, walls);
        let own = geom.mesh.owner();
        let mut cell_wall_face = vec![usize::MAX; geom.n_cells()];
        for &f in &wall_faces {
            let c = own[f];
            if cell_wall_face[c] == usize::MAX
                || geom.dn[f - geom.n_internal] < geom.dn[cell_wall_face[c] - geom.n_internal]
            {
                cell_wall_face[c] = f;
            }
        }
        let n = geom.n_cells();
        let wall_faces_len = wall_faces.len();
        // Menter's wall value omega_w = 10 * 6 nu / (beta_1 y^2) on the wall faces, y being the
        // distance of the first cell centre
        let mut omega = ScalarField::uniform("omega", &geom, omega0);
        for name in walls {
            if let Some(patch) = geom.mesh.patch(name) {
                let vals: Vec<[f64; 3]> = patch
                    .faces()
                    .map(|f| {
                        let y = geom.dn[f - geom.n_internal];
                        [wall_omega(nu, y), 0.0, 0.0]
                    })
                    .collect();
                omega.set_bc(
                    &geom,
                    name,
                    Box::new(rcfd_fv::bc::FixedValue(rcfd_fv::bc::Profile::PerFace(vals))),
                )?;
            }
        }
        Ok(KOmegaSst {
            k: ScalarField::uniform("k", &geom, k0),
            omega,
            nu,
            nut: vec![k0 / omega0; n],
            wall_nut: Vec::new(),
            law: SpaldingLaw::default(),
            omega_fix_y_plus: 5.0,
            convection: ConvScheme::Upwind,
            relax_turb: 0.7,
            relax_nut: 0.5,
            solver: SolveControl {
                tol_abs: 1e-14,
                tol_rel: 1e-6,
                max_iter: 500,
            },
            variant: SstVariant::Sst,
            wall_mode: SstWallMode::Automatic,
            roughness: Roughness::SMOOTH,
            bounded_wall_production: false,
            wall_omega_rows: WallEpsilonRows::Penalty,
            time_fallback: false,
            second_cells: Vec::new(),
            fallbacks: [0; 2],
            gradient: None,
            wall_names: walls.iter().map(|w| w.to_string()).collect(),
            wall_dist,
            wall_faces,
            cell_wall_face,
            equal_walls: None,
            f1: vec![1.0; n],
            y_plus: vec![0.0; wall_faces_len],
            geom,
            started: false,
            time: None,
            seam_pairs: None,
            implicit_pairs: None,
            coupled_scheme: false,
            moving: None,
        })
    }

    /// Start a transient step of size `dt` with the time scheme `scheme` (F-286, ADR 0199 D1). The first call takes the
    /// present k and omega as the old level; every later call pushes the fields at the end of the previous step with that
    /// step's size. Every [`KOmegaSst::update`] until the next call is a sweep of this step: the time derivative of `scheme`
    /// (Euler on the first step of either BDF2) replaces the implicit under-relaxation, and the eddy viscosity is not relaxed.
    pub fn begin_step(&mut self, dt: f64, scheme: TimeScheme) {
        match &mut self.time {
            None => {
                self.time = Some(SstTime {
                    scheme,
                    dt,
                    k: History::new(self.k.values.clone()),
                    w: History::new(self.omega.values.clone()),
                })
            }
            Some(t) => {
                t.k.push(self.k.values.clone(), t.dt);
                t.w.push(self.omega.values.clone(), t.dt);
                t.dt = dt;
                t.scheme = scheme;
            }
        }
    }

    /// Diffusivity of the faces of a periodic pair (F-295, ADR 0205 D2): with [`SeamDiffusivity::Pair`] both faces of every pair
    /// take `nu + w a_P + (1 - w) a_Q` in the momentum face viscosity and in the k and omega diffusivities of every sweep;
    /// [`SeamDiffusivity::Owner`] (the default) gives each face its own owner's value. An error when the periodic maps of the
    /// mesh are not a pairing (the model is then unchanged).
    pub fn set_periodic_diffusivity(&mut self, mode: SeamDiffusivity) -> Result<()> {
        self.seam_pairs = match mode {
            SeamDiffusivity::Owner => None,
            SeamDiffusivity::Pair => Some(self.geom.periodic_pairs()?),
        };
        Ok(())
    }

    /// The diffusivity rule of the periodic pairs ([`KOmegaSst::set_periodic_diffusivity`]).
    pub fn periodic_diffusivity(&self) -> SeamDiffusivity {
        if self.seam_pairs.is_some() {
            SeamDiffusivity::Pair
        } else {
            SeamDiffusivity::Owner
        }
    }

    /// `effective_viscosity` of the cell values `a`, with one value per periodic pair when it is set (ADR 0205 D1).
    fn face_diffusivity(&self, a: &[f64], wall_nut: &[(usize, f64)]) -> Vec<f64> {
        let mut v = effective_viscosity(&self.geom, self.nu, a, wall_nut);
        let pairs = self.moving.as_ref().map(|m| &m.paired).or(self.seam_pairs.as_ref());
        if let Some(pairs) = pairs {
            pair_periodic_faces(pairs, self.geom.mesh.owner(), self.nu, a, &mut v);
        }
        v
    }

    /// The state for a restart file (F-1314, ADR 1383 D1).
    pub fn restart_state(&self) -> RestartState {
        let mut out = vec![
            ("k".to_string(), self.k.values.clone()),
            ("omega".to_string(), self.omega.values.clone()),
            ("nut".to_string(), self.nut.clone()),
            ("started".to_string(), vec![f64::from(u8::from(self.started))]),
        ];
        restart::put(&mut out, "wall_nut", self.wall_nut.iter().map(|w| w.1).collect());
        restart::put(&mut out, "f1", self.f1.clone());
        restart::put(&mut out, "y_plus", self.y_plus.clone());
        if let Some(t) = &self.time {
            restart::put_levels(&mut out, t.dt, ["k", "omega"], [&t.k, &t.w]);
        }
        if self.moving.is_some() {
            restart::put(&mut out, "omega_wall", self.omega_wall());
        }
        out
    }

    /// Take the state of [`KOmegaSst::restart_state`]; an error changes nothing.
    pub fn restore_state(&mut self, state: &[(String, Vec<f64>)]) -> std::result::Result<(), String> {
        let (r, n) = (Reader(state), self.nut.len());
        let (k, second, nut) = (r.array("k", n)?, r.array("omega", n)?, r.array("nut", n)?);
        let started = r.flag("started")?;
        let wall_nut = r.wall("wall_nut", &self.wall_faces)?;
        let (f1, y_plus) = (r.array("f1", n)?, r.array("y_plus", self.y_plus.len())?);
        let time = r.levels(["k", "omega"], n)?;
        if self.moving.is_some() {
            self.set_omega_wall(&r.array("omega_wall", self.wall_faces.len())?)?;
        }
        self.k.values = k;
        self.omega.values = second;
        self.nut = nut;
        self.started = started;
        self.wall_nut = wall_nut;
        self.f1 = f1;
        self.y_plus = y_plus;
        self.time = time.map(|l| {
            let [k, w] = l.fields;
            SstTime {
                scheme: Levels::SCHEME,
                dt: l.dt,
                k,
                w,
            }
        });
        Ok(())
    }

    /// How many cells of the last solve of k and of omega took the Euler step of [`KOmegaSst::time_fallback`]. Every sweep of a
    /// step has the same ones, as they depend on the old levels alone.
    pub fn time_fallbacks(&self) -> [usize; 2] {
        self.fallbacks
    }

    /// Add the time derivative of the quantity with the levels `q`; also the number of cells that took the Euler step.
    fn time_term(&self, m: FvMatrix, vol: &[f64], t: &SstTime, q: &History) -> (FvMatrix, usize) {
        let plain = self.time_fallback.then(|| (m.a.diag.clone(), m.b.clone()));
        let mut m = add_ddt(t.scheme, m, vol, t.dt, q);
        if let Some(mv) = &self.moving {
            mv.old_volumes(&mut m, vol, t, q);
        }
        let (Some((diag, b)), TimeScheme::Bdf2, Some(older), Some(dt_old)) = (plain, t.scheme, &q.older, q.dt_old)
        else {
            return (m, 0);
        };
        let r = t.dt / dt_old;
        let (c0, c1, c2) = ((1.0 + 2.0 * r) / (1.0 + r), 1.0 + r, r * r / (1.0 + r));
        let mut cells = 0;
        for c in 0..vol.len() {
            let (v0, v00) = self.moving.as_ref().map_or((vol[c], vol[c]), |mv| mv.levels(c));
            let (q0, q00) = (q.old[c], older[c]);
            // what BDF2 puts on the right side, with the curvature term of `old_volumes`
            let sum = c1 * v0 * q0 - c2 * v00 * q00 + r * (v0 - v00) * (c1 * q0 - r * q00);
            if sum < 0.0 {
                // BDF2 with the older level on the line through the other two: Euler where the volumes agree, and a uniform
                // value stays uniform where they do not
                m.a.diag[c] = diag[c] + (c0 * vol[c] - (c0 - 1.0) * v00) / t.dt;
                m.b[c] = b[c] + (c1 * v0 - r * v00) / t.dt * q0;
                cells += 1;
            }
        }
        (m, cells)
    }

    /// Has a transient step been started ([`KOmegaSst::begin_step`])?
    pub fn is_transient(&self) -> bool {
        self.time.is_some()
    }

    /// Select the wall treatment. `LowRe` sets `k = 0` on the wall faces; `Automatic` restores zero gradient.
    pub fn set_wall_mode(&mut self, mode: SstWallMode) -> Result<()> {
        self.wall_mode = mode;
        for name in self.wall_names.clone() {
            let bc: Box<dyn rcfd_fv::bc::Bc> = match mode {
                SstWallMode::LowRe => Box::new(rcfd_fv::bc::FixedValue::scalar(0.0)),
                SstWallMode::Automatic => Box::new(rcfd_fv::ZeroGradient),
            };
            self.k.set_bc(&self.geom, &name, bc)?;
        }
        Ok(())
    }

    /// Model coefficients `(sigma_k, sigma_w, beta, gamma)` (sets 1 and 2) of the active variant.
    fn coeffs(&self) -> ([f64; 2], [f64; 2], [f64; 2], [f64; 2]) {
        match self.variant {
            SstVariant::Sst => (SIGMA_K, SIGMA_W, BETA, GAMMA),
            SstVariant::Bsl => ([0.5, 1.0], SIGMA_W, BETA, [bsl_gamma(0), bsl_gamma(1)]),
        }
    }

    /// Eddy viscosity from the local state (`s` strain magnitude, `f2` blending function).
    fn nut_of(&self, k: f64, w: f64, s: f64, f2: f64) -> f64 {
        match self.variant {
            SstVariant::Sst => A1 * k / (A1 * w).max(s * f2).max(1e-30),
            SstVariant::Bsl => k / w.max(1e-30),
        }
    }

    /// Wall distance of every cell centre.
    pub fn wall_distance(&self) -> &[f64] {
        &self.wall_dist
    }

    /// `y+ = u_tau y / nu` (Spalding `u_tau`) of every wall face, in the order of the wall patches'
    /// faces, from the last sweep.
    pub fn y_plus(&self) -> &[f64] {
        &self.y_plus
    }

    /// Blending function `F1` of the last sweep.
    pub fn f1(&self) -> &[f64] {
        &self.f1
    }

    /// Effective face viscosity `nu + nu_t` (wall faces from the wall law) for the momentum equation; with
    /// [`SeamDiffusivity::Pair`] one value per periodic pair (ADR 0205).
    pub fn nu_face(&self) -> Vec<f64> {
        self.face_diffusivity(&self.nut, &self.wall_nut)
    }

    /// Of two equally near walls a cell takes the one along which it moves faster (F-1754, ADR 1810). Default off: the nearer one by
    /// a plain comparison, in which rounding decides between equal distances.
    pub fn set_faster_corner_wall(&mut self, on: bool) {
        self.equal_walls = on.then(|| crate::corner::EqualWalls::of_wall_cells(&self.geom, &self.wall_faces));
    }

    /// Draw omega of the cells next to the wall cells to `6 nu / (beta_1 d^2)`, with [`second_cell_weight`] (F-1844, ADR 1900). There
    /// omega falls as `1/d^2`, and the flux between two cell centres carries half as much again into the second cell. Default off.
    pub fn set_second_cells(&mut self, on: bool) {
        self.second_cells = if on {
            self.cells_next_to_wall_cells()
        } else {
            Vec::new()
        };
    }

    fn cells_next_to_wall_cells(&self) -> Vec<(usize, usize)> {
        let (mesh, own) = (&self.geom.mesh, self.geom.mesh.owner());
        let (centres, faces) = (mesh.cell_centres(), mesh.face_centres());
        let mut of_wall_cell = vec![usize::MAX; self.geom.n_cells()];
        for (i, &f) in self.wall_faces.iter().enumerate() {
            if self.cell_wall_face[own[f]] == f {
                of_wall_cell[own[f]] = i;
            }
        }
        let mut near = std::collections::BTreeMap::<usize, usize>::new();
        for (&a, &b) in own.iter().zip(mesh.neighbour()) {
            for (wall, second) in [(a, b), (b, a)] {
                let i = of_wall_cell[wall];
                if i == usize::MAX || self.cell_wall_face[second] != usize::MAX {
                    continue;
                }
                let far = |i: usize| vec3::norm(vec3::sub(centres[second], faces[self.wall_faces[i]]));
                near.entry(second)
                    .and_modify(|j| {
                        if far(i).total_cmp(&far(*j)).then(i.cmp(j)).is_lt() {
                            *j = i;
                        }
                    })
                    .or_insert(i);
            }
        }
        near.into_iter().collect()
    }

    /// The second cells that the option acts on for the velocity `u`: cell, weight, viscous value of omega.
    fn second_cell_omega(&self, u: &VectorField, ub: &[vec3::Vec3]) -> Vec<(usize, f64, f64)> {
        let (g, nu) = (&self.geom, self.nu);
        let all = map_costly(self.second_cells.len(), |k| {
            let (c, i) = self.second_cells[k];
            let (f, d) = (self.wall_faces[i], self.wall_dist[c]);
            let u_tau = self
                .law
                .u_tau(nu, self.tangential_speed(u, ub, f), g.dn[f - g.n_internal]);
            let weight = if u_tau > 0.0 {
                second_cell_weight(u_tau * d / nu)
            } else {
                0.0
            };
            (c, weight, 6.0 * nu / (BETA[0] * d * d))
        });
        all.into_iter().filter(|&(_, w, _)| w > 0.0).collect()
    }

    /// Tangential speed of the wall cell relative to the wall (ADR 0075: the cell velocity minus the face boundary velocity, so a
    /// moving wall is treated in its own frame; a wall at rest has the boundary velocity 0 exactly and is unchanged).
    fn tangential_speed(&self, u: &VectorField, ub: &[vec3::Vec3], f: usize) -> f64 {
        let c = self.geom.mesh.owner()[f];
        let n = self.geom.normal(f);
        let v = vec3::sub(u.values[c], ub[f - self.geom.n_internal]);
        vec3::norm(vec3::sub(v, vec3::scale(n, vec3::dot(v, n))))
    }

    fn transport(&self, fld: &ScalarField, phi: &[f64], gamma_f: &[f64]) -> rcfd_fv::FvMatrix {
        let g = &self.geom;
        let cells = fld.values.clone();
        let bc = fld.boundary_coeffs(g);
        let bvals = fld.boundary_values(g);
        if self.coupled_scheme && self.convection.needs_gradient() {
            // F-1322 (ADR 1394 D2): the periodic faces as internal ones, in the gradient, the convection and the diffusion
            let cn = CoupledNonOrth::build(g, |pi| fld.bc(pi).is_coupled());
            let grad = cn.scalar_gradient(g, &cells, &bvals);
            let mut m = cn.scalar_convection(g, phi, &cells, &bc, self.convection, &grad);
            m.add(&laplacian_opt(
                g,
                gamma_f,
                &bc,
                Some(&grad),
                &cells,
                &bvals,
                self.gradient,
            ));
            cn.add_scalar_rhs(&mut m.b, gamma_f, &grad);
            return m;
        }
        let grad = if self.convection.needs_gradient() {
            Some(least_squares(g, &cells, &bvals))
        } else {
            None
        };
        let wide = point_neighbour_gradient(g, self.convection, &cells, &bvals, &[]);
        let mut m = convection(
            g,
            phi,
            &cells,
            &bc,
            self.convection,
            wide.as_deref().or(grad.as_deref()),
        );
        m.add(&laplacian_opt(
            g,
            gamma_f,
            &bc,
            grad.as_deref(),
            &cells,
            &bvals,
            self.gradient,
        ));
        m
    }

    /// One sweep: solve k and omega on the flux `phi` for the current velocity, then update `nut`
    /// and `wall_nut`. Returns the largest relative change of `nut`.
    pub fn update(&mut self, u: &VectorField, phi: &[f64]) -> f64 {
        let g = self.geom.clone();
        let n = g.n_cells();
        let nu = self.nu;
        let vol = g.mesh.cell_volumes().to_vec();
        // ADR 1273: the sources of a sliding step are integrated over the volumes of its start
        let vol_src = self
            .moving
            .as_ref()
            .map_or_else(|| vol.clone(), |m| m.source_volumes().to_vec());
        let gr = velocity_gradient(&g, u);
        let ub = u.boundary_values(&g);
        let mut s_mag: Vec<f64> = (0..n).map(|c| strain_magnitude(&gr, c)).collect();
        let kv = self.k.values.clone();
        let wv = self.omega.values.clone();
        if let Some(equal) = self.equal_walls.take() {
            let mut chosen = std::mem::take(&mut self.cell_wall_face);
            equal.choose(&mut chosen, |f| self.tangential_speed(u, &ub, f));
            self.cell_wall_face = chosen;
            self.equal_walls = Some(equal);
        }

        // ---- wall cells: law of the wall, strain, production and omega
        let mut wall_g: Vec<Option<f64>> = vec![None; n];
        let mut wall_w: Vec<Option<f64>> = vec![None; n];
        let wall_cells: Vec<usize> = (0..n).filter(|&c| self.cell_wall_face[c] != usize::MAX).collect();
        let low_re = self.wall_mode == SstWallMode::LowRe;
        let rough = self.roughness.is_rough();
        // strain, production and omega of one wall cell; each inverts the law of the wall, so that a few hundred occupy a thread
        let law_of = |&c: &usize| -> Option<(f64, f64, Option<f64>)> {
            let f = self.cell_wall_face[c];
            let y = g.dn[f - g.n_internal];
            let uu = self.tangential_speed(u, &ub, f);
            let ut = if rough {
                self.law.u_tau_rough(nu, uu, y, &self.roughness)
            } else {
                self.law.u_tau(nu, uu, y)
            };
            if ut <= 0.0 {
                return None;
            }
            // u+ at the cell centre from the law (invert y+ = y+(u+) by u+ = U/u_tau)
            let up = uu / ut;
            let dy_du = if rough {
                self.law.dy_du_with_e(up, self.law.e_rough(nu, ut, &self.roughness))
            } else {
                self.law.dy_du(up)
            };
            let dudy = ut * ut / nu / dy_du;
            let f_t = 1.0 - 1.0 / dy_du;
            let w = (ut * y / nu > self.omega_fix_y_plus).then(|| {
                let w_vis = 6.0 * nu / (BETA[0] * y * y);
                let w_log = ut / (BETA_STAR.sqrt() * self.law.kappa * y);
                (w_vis * w_vis + w_log * w_log).sqrt()
            });
            Some((dudy, ut * ut * f_t * dudy, w))
        };
        if !low_re {
            let laws = map_costly(wall_cells.len(), |i| law_of(&wall_cells[i]));
            for (&c, (dudy, gw, w)) in wall_cells.iter().zip(laws).filter_map(|(c, l)| Some((c, l?))) {
                s_mag[c] = dudy;
                wall_g[c] = Some(gw);
                wall_w[c] = w;
            }
        }

        // ---- cross diffusion, F1 and F2
        let kb = self.k.boundary_values(&g);
        let wb = self.omega.boundary_values(&g);
        let gk = green_gauss(&g, &kv, &kb, 0);
        let gw = green_gauss(&g, &wv, &wb, 0);
        let state = |c: usize| (kv[c].max(1e-30), wv[c].max(1e-30), self.wall_dist[c]);
        // 2 sigma_w2 / omega grad k . grad omega
        let cd: Vec<f64> = map_indexed(n, |c| cross_diffusion(gk[c], gw[c], state(c).1));
        let f1: Vec<f64> = map_indexed(n, |c| {
            let (kc, wc, d) = state(c);
            blend_f1(kc, wc, d, nu, cd[c])
        });
        let f2: Vec<f64> = map_indexed(n, |c| {
            let (kc, wc, d) = state(c);
            blend_f2(kc, wc, d, nu)
        });
        self.f1 = f1.clone();
        let mix = blend_constant;
        let (c_sigma_k, c_sigma_w, c_beta, c_gamma) = self.coeffs();

        // eddy viscosity used in the transport equations (consistent with the strain used here)
        let nut_now: Vec<f64> = map_indexed(n, |c| self.nut_of(kv[c], wv[c], s_mag[c], f2[c]));
        let gam_k: Vec<f64> = (0..n).map(|c| mix(f1[c], c_sigma_k) * nut_now[c]).collect();
        let gam_w: Vec<f64> = (0..n).map(|c| mix(f1[c], c_sigma_w) * nut_now[c]).collect();
        // ADR 0205 D2: one value per periodic pair when it is set
        let gk_f = self.face_diffusivity(&gam_k, &[]);
        let gw_f = self.face_diffusivity(&gam_w, &[]);

        // production (limited)
        let mut ptil = vec![0.0; n];
        for c in 0..n {
            let p = wall_g[c].unwrap_or(nut_now[c] * s_mag[c] * s_mag[c]);
            ptil[c] = limited_production(p, kv[c], wv[c]);
        }

        // ---- k equation
        let mut mk = self.transport(&self.k, phi, &gk_f);
        for c in 0..n {
            mk.b[c] += ptil[c] * vol_src[c];
            mk.a.diag[c] += BETA_STAR * wv[c] * vol_src[c];
        }
        match &self.time {
            // ADR 0199 D1: the time derivative takes the place of the relaxation
            Some(t) => {
                let cells;
                (mk, cells) = self.time_term(mk, &vol, t, &t.k);
                self.fallbacks[0] = cells;
            }
            None => mk.relax(self.relax_turb, &kv),
        }
        let mut knew = kv.clone();
        self.solve_paired(mk, &mut knew, phi, &gk_f, None);
        knew.iter_mut().for_each(|x| *x = x.max(1e-12));
        if self.moving.is_some() {
            let start = self.k.clone();
            self.record_k_balance(&start, &knew, phi, &gk_f);
        }
        self.k.values = knew;

        // ---- omega equation
        let mut mw = self.transport(&self.omega, phi, &gw_f);
        for c in 0..n {
            let beta = mix(f1[c], c_beta);
            let gamma = mix(f1[c], c_gamma);
            let nut_c = nut_now[c].max(1e-30);
            let mut production = gamma * ptil[c] / nut_c;
            if self.bounded_wall_production && wall_g[c].is_some() {
                production = production.min(gamma * s_mag[c] * s_mag[c]);
            }
            mw.b[c] += production * vol_src[c];
            mw.a.diag[c] += beta * wv[c] * vol_src[c];
            let cdc = (1.0 - f1[c]) * cd[c];
            let (src, coef) = cross_diffusion_split(cdc, wv[c]);
            mw.b[c] += src * vol_src[c];
            mw.a.diag[c] += coef * vol_src[c];
        }
        // F-1844, ADR 1900: with the diagonal of the balance itself, before the relaxation enlarges it
        let drawn: Vec<_> = self
            .second_cell_omega(u, &ub)
            .into_iter()
            .map(|(c, weight, value)| (c, mw.a.diag[c], weight, value))
            .collect();
        match &self.time {
            Some(t) => {
                let cells;
                (mw, cells) = self.time_term(mw, &vol, t, &t.w);
                self.fallbacks[1] = cells;
            }
            None => mw.relax(self.relax_turb, &wv),
        }
        for &(c, diagonal, weight, value) in &drawn {
            let add = drawing_diagonal(diagonal, weight);
            mw.a.diag[c] += add;
            mw.b[c] += add * value;
        }
        let mut wnew = wv.clone();
        impose_rows(&mut mw, self.wall_omega_rows, &wall_w, &mut wnew);
        let alone = (self.wall_omega_rows == WallEpsilonRows::Exact).then_some(&wall_w[..]);
        self.solve_paired(mw, &mut wnew, phi, &gw_f, alone);
        wnew.iter_mut().for_each(|x| *x = x.max(1e-10));
        self.omega.values = wnew;

        // ---- eddy viscosity
        let (kc, wcv) = (self.k.values.clone(), self.omega.values.clone());
        let cap = 1e5 * nu;
        let mut change: f64 = 0.0;
        // ADR 0199 D1: a transient sweep takes the new eddy viscosity
        let alpha = if self.started && self.time.is_none() {
            self.relax_nut
        } else {
            1.0
        };
        for c in 0..n {
            let new = self.nut_of(kc[c], wcv[c], s_mag[c], f2[c]).min(cap);
            let upd = alpha * new + (1.0 - alpha) * self.nut[c];
            change = change.max((upd - self.nut[c]).abs() / (self.nut[c] + nu));
            self.nut[c] = upd;
        }
        self.started = true;
        let old = std::mem::take(&mut self.wall_nut);
        let law = self.law;
        let new = map_costly(self.wall_faces.len(), |i| {
            let f = self.wall_faces[i];
            let y = g.dn[f - g.n_internal];
            let uu = self.tangential_speed(u, &ub, f);
            let ut = if uu <= 0.0 {
                0.0
            } else if low_re {
                (nu * uu / y).sqrt()
            } else if rough {
                law.u_tau_rough(nu, uu, y, &self.roughness)
            } else {
                law.u_tau(nu, uu, y)
            };
            let new = if uu > 0.0 && !low_re {
                (ut * ut * y / uu - nu).max(0.0)
            } else {
                0.0
            };
            let v = match old.get(i) {
                Some(&(_, o)) => alpha * new + (1.0 - alpha) * o,
                None => new,
            };
            ((f, v), ut * y / nu)
        });
        let yp;
        (self.wall_nut, yp) = new.into_iter().unzip();
        self.y_plus = yp;
        change
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR 0015 unit checks: BSL constants and eddy viscosity.
    #[test]
    fn bsl_constants_and_eddy_viscosity() {
        assert!((bsl_gamma(0) - 0.5532).abs() < 5e-4, "{}", bsl_gamma(0));
        assert!((bsl_gamma(1) - 0.4403).abs() < 5e-4, "{}", bsl_gamma(1));
        let mesh = rcfd_mesh::gen::box_2d(4, 4, 1.0, 1.0, false, false).unwrap();
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let mut sst = KOmegaSst::new(geom, 1e-3, &["ymin"], 1e-3, 10.0).unwrap();
        sst.variant = SstVariant::Bsl;
        // BSL: nu_t = k/omega whatever the strain and F2
        assert!((sst.nut_of(2.0, 40.0, 1e6, 1.0) - 0.05).abs() < 1e-15);
        sst.variant = SstVariant::Sst;
        // SST: a1 limiter active for large strain
        let nut = sst.nut_of(2.0, 40.0, 1e6, 1.0);
        assert!((nut - 0.31 * 2.0 / 1e6).abs() < 1e-18);
    }

    #[test]
    fn blending_functions_limits() {
        let nu = 1.5e-5;
        // very close to a wall (small d): F1 -> 1; far from it with weak cross diffusion: F1 -> 0
        assert!(blend_f1(1e-3, 100.0, 1e-5, nu, 0.0) > 0.999);
        assert!(blend_f1(1e-3, 10.0, 10.0, nu, 1e-3) < 1e-6);
        assert!(blend_f2(1e-3, 100.0, 1e-5, nu) > 0.999);
        assert!(blend_f2(1e-3, 10.0, 10.0, nu) < 1e-3);
        // both in [0, 1]
        for &d in &[1e-6, 1e-4, 1e-2, 1.0] {
            let (a, b) = (blend_f1(0.01, 50.0, d, nu, 0.3), blend_f2(0.01, 50.0, d, nu));
            assert!((0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b));
        }
    }

    /// ADR 1850 R1, R2 (F-1794): wall values that moved by a tenth. With exact rows the other cells are solved to the tolerance of the
    /// solve and the values are met; with the scaled rows the solve stops before the other cells are solved.
    #[test]
    fn exact_omega_rows_leave_the_other_cells_solved() {
        let mesh = rcfd_mesh::gen::box_2d(24, 16, 2.0, 1.0, false, false).unwrap();
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let mut m = KOmegaSst::new(geom.clone(), 1e-4, &["ymin"], 1e-2, 10.0).unwrap();
        for (w, x) in m.omega.values.iter_mut().zip(geom.mesh.cell_centres()) {
            *w = 10.0 * (1.0 + 0.5 * (3.0 * x[0] + 5.0 * x[1]).sin());
        }
        let areas = geom.mesh.face_area_vectors();
        let phi: Vec<f64> = (0..geom.mesh.n_faces()).map(|f| areas[f][0] * 0.1).collect();
        let old = m.omega.values.clone();
        let n = old.len();
        let wall: Vec<Option<f64>> = (0..n)
            .map(|c| (m.cell_wall_face[c] != usize::MAX).then_some(1.1 * old[c]))
            .collect();
        let gamma = m.face_diffusivity(&vec![1e-3; n], &[]);
        let system = |rows, x: &mut [f64]| {
            let mut a = m.transport(&m.omega, &phi, &gamma);
            for (c, v) in geom.mesh.cell_volumes().iter().enumerate() {
                a.a.diag[c] += v;
            }
            a.relax(0.7, &old);
            impose_rows(&mut a, rows, &wall, x);
            a
        };
        let free = |a: &FvMatrix, x: &[f64]| -> f64 {
            let r = a.residual(x);
            let free = (0..n).filter(|&c| wall[c].is_none());
            free.map(|c| r[c] * r[c]).sum::<f64>().sqrt()
        };
        let solved = |rows| {
            let mut x = old.clone();
            let a = system(rows, &mut x);
            let start = free(&a, &x);
            let alone = (rows == WallEpsilonRows::Exact).then_some(&wall[..]);
            m.solve_paired(a.clone(), &mut x, &phi, &gamma, alone);
            let off = (0..n).filter_map(|c| wall[c].map(|w| (x[c] / w - 1.0).abs()));
            (free(&a, &x) / start, off.fold(0.0, f64::max))
        };
        let (e, p) = (solved(WallEpsilonRows::Exact), solved(WallEpsilonRows::Penalty));
        println!(
            "R1 free rows: exact {:.2e}, penalty {:.2e}; R2 imposed omega: exact {:.2e}",
            e.0, p.0, e.1
        );
        assert!(e.0 <= 1e-6, "R1 {e:?}");
        assert!(p.0 > 1e-6, "R1 {p:?}");
        assert!(e.1 <= 1e-12, "R2 {e:?}");
    }

    // ---- Wave 33C (ADR 0070): term-by-term audit against the NASA TMR SST page, hand values computed independently.

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-12 * b.abs().max(1e-300)
    }

    #[test]
    fn w33c_constants_and_model_kappa() {
        assert_eq!(BETA_STAR, 0.09);
        assert_eq!(A1, 0.31);
        assert_eq!(SIGMA_K, [0.85, 1.0]);
        assert_eq!(SIGMA_W, [0.5, 0.856]);
        assert_eq!(BETA, [0.075, 0.0828]);
        assert_eq!(GAMMA, [5.0 / 9.0, 0.44]);
        // kappa^2 = sqrt(beta*) (beta/beta* - gamma) / sigma_w for both sets (TMR: kappa = 0.41 in the consistency relation)
        for (i, want) in [(0usize, 0.408248290463863), (1, 0.410151556214798)] {
            let k = (BETA_STAR.sqrt() * (BETA[i] / BETA_STAR - GAMMA[i]) / SIGMA_W[i]).sqrt();
            assert!(close(k, want), "set {i}: {k}");
        }
        assert!(close(bsl_gamma(0), 0.5531666666666668) && close(bsl_gamma(1), 0.4403546666666667));
    }

    #[test]
    fn w33c_constant_blending() {
        let f = 0.3;
        assert!(close(blend_constant(f, SIGMA_K), 0.955));
        assert!(close(blend_constant(f, SIGMA_W), 0.7492));
        assert!(close(blend_constant(f, BETA), 0.08046));
        assert!(close(blend_constant(f, GAMMA), 0.4746666666666667));
        assert_eq!(blend_constant(1.0, BETA), BETA[0]);
        assert_eq!(blend_constant(0.0, BETA), BETA[1]);
    }

    #[test]
    fn w33c_f1_branches_and_cd_floor() {
        let nu = 1.5e-5;
        // (k, omega, d, CD) -> F1; the active branch of the min/max is named
        assert!(close(blend_f1(0.006561, 10.0, 0.1, nu, 0.01), 0.5757621252496801)); // sqrt(k)/(beta* w d)
        assert!(close(blend_f1(1e-6, 100.0, 0.01, nu, 0.01), 0.3062538284406168)); // 500 nu/(d^2 w)
        assert!(close(blend_f1(0.01, 10.0, 0.1, nu, 10.0), 0.013743826901846232)); // 4 sigma_w2 k/(CD d^2)
        assert!(close(blend_f1(0.01, 10.0, 0.1, nu, -5.0), 0.90941951863331)); // CD floored at 1e-10
    }

    #[test]
    fn w33c_f2_branches() {
        let nu = 1.5e-5;
        assert!(close(blend_f2(0.006561, 10.0, 0.1, nu), 0.9969370765859934));
        assert!(close(blend_f2(1e-6, 100.0, 0.01, nu), 0.5098299737352566));
        assert!(close(blend_f2(0.01, 10.0, 0.1, nu), 0.9998972742141851));
    }

    #[test]
    fn w33c_cross_diffusion_value_and_split() {
        let cd = cross_diffusion([0.2, -0.1, 0.0], [3.0, 4.0, 0.0], 25.0);
        assert!(close(cd, 0.013696));
        for &t in &[0.013696, -0.013696, 0.0] {
            let (src, coef) = cross_diffusion_split(t, 25.0);
            assert!(coef >= 0.0, "implicit coefficient must not be negative");
            assert!((src - coef * 25.0 - t).abs() < 1e-15);
        }
    }

    #[test]
    fn w33c_strain_magnitude_is_not_vorticity() {
        let g = 3.0;
        let one = |m: [[f64; 3]; 3]| -> Vec<Vec<[f64; 3]>> { (0..3).map(|i| vec![m[i]]).collect() };
        // simple shear du/dy = g
        let shear = one([[0.0, g, 0.0], [0.0; 3], [0.0; 3]]);
        assert!(close(strain_magnitude(&shear, 0), g));
        // plane strain (a x, -a y): S = 2 a
        let strain = one([[g, 0.0, 0.0], [0.0, -g, 0.0], [0.0; 3]]);
        assert!(close(strain_magnitude(&strain, 0), 2.0 * g));
        // solid-body rotation u = (-W y, W x): S = 0 although the vorticity is 2 W
        let rot = one([[0.0, -g, 0.0], [g, 0.0, 0.0], [0.0; 3]]);
        assert!(strain_magnitude(&rot, 0) < 1e-15);
    }

    #[test]
    fn w33c_eddy_viscosity_limiter_branches() {
        let mesh = rcfd_mesh::gen::box_2d(4, 4, 1.0, 1.0, false, false).unwrap();
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let sst = KOmegaSst::new(geom, 1.5e-5, &["ymin"], 1e-3, 10.0).unwrap();
        // strain-limited: a1 w = 3.1 < S F2 = 4
        assert!(close(sst.nut_of(0.01, 10.0, 5.0, 0.8), 7.75e-4));
        // omega-limited: a1 w = 3.1 > S F2 = 1.8 -> k / omega
        assert!(close(sst.nut_of(0.01, 10.0, 2.0, 0.9), 1.0e-3));
    }

    #[test]
    fn w33c_production_limiter_both_branches() {
        // P = nu_t S^2 = 1e-3 * 100^2 = 10 is limited to 10 beta* k w = 0.45; 0.1 stays
        assert!(close(limited_production(1e-3 * 100.0 * 100.0, 0.01, 50.0), 0.45));
        assert!(close(limited_production(0.1, 0.01, 50.0), 0.1));
    }

    #[test]
    fn w33c_wall_omega_on_the_wall_face() {
        // the helper: 10 * 6 nu/(beta1 y^2); nu 2e-7, y 1e-5 -> 1.6e6
        assert!(close(wall_omega(2e-7, 1e-5), 1.6e6));
        // and the field really carries it: first cell height 2e-5 -> centre distance 1e-5
        let mesh = rcfd_mesh::gen::box_2d_graded(
            4,
            10,
            1.0,
            1.0,
            [
                rcfd_mesh::gen::Grading::Uniform,
                rcfd_mesh::gen::Grading::WallLayers {
                    first: 2e-5,
                    growth: 1.2,
                    layers: 5,
                    both: false,
                },
            ],
            false,
            false,
        )
        .unwrap();
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let sst = KOmegaSst::new(geom.clone(), 2e-7, &["ymin"], 1e-6, 100.0).unwrap();
        let wb = sst.omega.boundary_values(&geom);
        let patch = geom.mesh.patch("ymin").unwrap();
        for f in patch.faces() {
            assert!(close(wb[f - geom.n_internal], 1.6e6), "{}", wb[f - geom.n_internal]);
        }
    }

    #[test]
    fn w33c_wall_modes_set_k_boundary() {
        let mesh = rcfd_mesh::gen::box_2d(4, 4, 1.0, 1.0, false, false).unwrap();
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let mut sst = KOmegaSst::new(geom.clone(), 1e-3, &["ymin"], 0.5, 10.0).unwrap();
        let patch = geom.mesh.patch("ymin").unwrap();
        let f0 = patch.faces().next().unwrap() - geom.n_internal;
        sst.set_wall_mode(SstWallMode::LowRe).unwrap();
        assert_eq!(sst.k.boundary_values(&geom)[f0], 0.0);
        sst.set_wall_mode(SstWallMode::Automatic).unwrap();
        assert_eq!(
            sst.k.boundary_values(&geom)[f0],
            0.5,
            "zero gradient takes the cell value"
        );
    }

    /// T1 of F-1844 (ADR 1900): the drawn row reads `(1 - weight) (row) + weight diagonal (x - value) = 0`.
    #[test]
    fn a_drawn_row_is_the_weighted_balance() {
        let (diagonal, right, value) = (7.0, 3.0, 20.0);
        for weight in [0.2, 0.5, 0.8] {
            let add = drawing_diagonal(diagonal, weight);
            let x = (right + add * value) / (diagonal + add);
            let rest = (1.0 - weight) * (diagonal * x - right) + weight * diagonal * (x - value);
            assert!(rest.abs() < 1e-12, "{weight}: {rest}");
        }
        assert_eq!(drawing_diagonal(diagonal, 1.0), 1e8 * diagonal);
    }
}
