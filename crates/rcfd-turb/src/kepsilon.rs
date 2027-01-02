//! k-epsilon eddy-viscosity models with standard wall functions (F-042).
//!
//! Three variants share the transport equations
//!
//! ```text
//! div(phi k)   - div((nu + nu_t/sigma_k) grad k)   = G - eps
//! div(phi eps) - div((nu + nu_t/sigma_e) grad eps) = S_eps
//! nu_t = C_mu k^2 / eps,   G = nu_t S^2,   S = sqrt(2 S_ij S_ij)
//! ```
//!
//! * `Standard`: Launder and Spalding (1974): `C_mu = 0.09`, `C1 = 1.44`, `C2 = 1.92`,
//!   `sigma_k = 1.0`, `sigma_e = 1.3`, `S_eps = (C1 G - C2 eps) eps / k`.
//! * `Rng`: Yakhot and Orszag (1986), Yakhot et al. (1992): `C_mu = 0.0845`, `C1 = 1.42`,
//!   `C2 = 1.68`, `sigma_k = sigma_e = 0.7194`, with the strain-dependent correction
//!   `C2* = C2 + C_mu eta^3 (1 - eta/eta0) / (1 + beta eta^3)`, `eta = S k / eps`,
//!   `eta0 = 4.38`, `beta = 0.012`.
//! * `Realizable`: Shih et al. (1995): variable `C_mu = 1 / (A0 + A_s U* k/eps)`,
//!   `S_eps = C1 S eps - C2 eps^2 / (k + sqrt(nu eps))`, `C1 = max(0.43, eta/(eta+5))`,
//!   `C2 = 1.9`, `sigma_k = 1`, `sigma_e = 1.2`.
//!
//! The RNG and realizable constants were checked against published model documentation, the
//! OpenFOAM class documentation and an arXiv RNG table (see docs/reference-data.md). Note that
//! Shih et al.'s `A0` is 4.0 in the original report (NASA TM-106721, verified) and 4.04 in a commercial-code variant;
//! 4.04 stays the default and `KEpsilon::a0` overrides it (ADR 0017).
//!
//! Walls use the equilibrium log-law wall functions of [`crate::wall`]: in a wall cell
//! `eps = C_mu^(3/4) k^(3/2) / (kappa y)` is imposed and the production is replaced by the
//! wall-shear value `G = tau_w C_mu^(1/4) sqrt(k) / (kappa y)`; `k` has zero gradient at the wall
//! and the wall-face eddy viscosity follows from `k` (`nu_t,w`). A cell with several wall faces
//! uses the nearest one.
//!
//! Transient form (F-294, ADR 0210 D1): after [`KEpsilon::begin_step`] every sweep adds the time derivative of the momentum's
//! time scheme (`rcfd_fv::ddt::add_ddt`, old levels fixed for the step) to the k and epsilon matrices in place of the implicit
//! under-relaxation, and the eddy viscosity is not relaxed. The `pimple` solver makes one sweep at the start of every outer
//! iteration. A model that never starts a step (the steady algorithms) runs the steady sweep unchanged.

use crate::eddy::{effective_viscosity, patch_faces};
use crate::restart::{self, Levels, Reader, RestartState};
use crate::wall::{wall_distance, KaderLaw, Roughness, WallConstants};
use rcfd_core::vec3;
use rcfd_core::Result;
use rcfd_fv::convection::{convection, ConvScheme};
use rcfd_fv::ddt::{add_ddt, History, TimeScheme};
use rcfd_fv::diffusion::{laplacian_opt, GradientOptions};
use rcfd_fv::gradient::{green_gauss, least_squares, point_neighbour_gradient};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use std::sync::Arc;

/// Model variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KEpsilonVariant {
    /// Launder-Spalding standard model.
    Standard,
    /// Renormalisation-group model.
    Rng,
    /// Realizable model of Shih et al.
    Realizable,
}

/// Treatment of the wall-cell production and dissipation around the viscous/log intersection
/// `y* = y*_lam`.
///
/// The sharp switch changes the wall-cell epsilon by a factor of about four (`2 nu k / y^2` below,
/// `C_mu^(3/4) k^(3/2) / (kappa y)` above, i.e. about 8.4 nu k / y^2 at the intersection) and the
/// production from zero to the log-law value, so a cell whose `y*` sits near the intersection can
/// flip between the two branches from one iteration to the next and `nu_t` never settles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WallTreatment {
    /// Sharp switch at `y*_lam` (the Launder-Spalding two-layer form; may chatter).
    Switch,
    /// Sharp switch with a dead band: a wall cell changes branch only when `y*` leaves
    /// `y*_lam (1 -/+ band)`; the branch of each cell is remembered between sweeps.
    Hysteresis {
        /// Relative half width of the dead band (0.1 = 10 percent).
        band: f64,
    },
    /// Smooth blend: `eps_w = sqrt(eps_v^2 + eps_l^2)` (the compound form of Popovac and Hanjalic,
    /// Flow Turbul. Combust. 78 (2007) 177-202, reduces to the two limits) and the log-law
    /// production multiplied by `w = r^n / (1 + r^n)`, `r = y*/y*_lam` (rcfd's own smooth step,
    /// n = 6).
    Smooth,
}

/// Wall function family of the k-epsilon models (F-203, ADR 0015). `Standard` is the default and is the
/// unchanged Launder-Spalding treatment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallFunction {
    /// Equilibrium log law with the viscous/log intersection (see [`WallTreatment`]).
    Standard,
    /// Scalable wall function: `y*` is limited below by the intersection value in the wall shear, epsilon and the
    /// log-law production, so refining the wall mesh below `y* = y*_lam` does not change the model's validity.
    Scalable,
    /// Enhanced wall treatment: two-layer (Wolfstein) near-wall length scales blended with the transported values
    /// for `Re_y = sqrt(k) d / nu` below 200, wall shear from Kader's blended law.
    Enhanced,
    /// Non-equilibrium wall function (F-1280, ADR 1481 D2): the standard function with the pressure gradient along the wall in
    /// the wall shear and in the production ([`WallConstants::pressure_layer`]). Smooth walls; needs
    /// [`KEpsilon::set_wall_driving`] before every sweep, without it the gradient is zero and it is the standard function.
    NonEquilibrium,
}

/// How the epsilon of the wall cells is imposed in the epsilon equation (F-1280, ADR 1481 D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WallEpsilonRows {
    /// A diagonal 1e8 times larger. These rows rule the residual norm, so the solver can stop before the other cells are solved.
    #[default]
    Penalty,
    /// The row `diag eps = diag eps_w` without off-diagonal coefficients.
    Exact,
}

/// Law of the wall eddy viscosity of the standard wall function on a smooth wall (F-300, ADR 0225 D4): the wall-face eddy
/// viscosity and the `nu_t,w` of the wall-cell production. A library option (`set_option("wall_nut_law", ..)` of the model);
/// no case key selects it. Rough walls and the scalable and enhanced wall functions ignore it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WallNutLaw {
    /// [`WallConstants::nut_wall_from_k`]: `nu (y* kappa / ln(E y*) - 1)` above `y*_lam` and 0 below (a kink at `y*_lam`).
    #[default]
    Standard,
    /// [`WallConstants::nut_wall_from_k_spalding`]: `nu (y* / u+ - 1)` with `u+` from Spalding's law, without a switch.
    Spalding,
}

/// Constants of the two-layer model (Chen and Patel 1988; Jongen 1998 blending), recalled from memory.
pub const TWO_LAYER_RE_Y: f64 = 200.0;
const TWO_LAYER_A_MU: f64 = 70.0;
const TWO_LAYER_BLEND_WIDTH: f64 = 0.1;

/// Two-layer length scales at wall distance `d`: `(nu_t,2L, epsilon_2L, lambda)` where `lambda` is the weight of the
/// transported (outer) values (0 at the wall, 1 for `Re_y >> 200`).
pub fn two_layer(c_mu: f64, kappa: f64, nu: f64, k: f64, d: f64) -> (f64, f64, f64) {
    let k = k.max(0.0);
    let rey = k.sqrt() * d / nu;
    let cl = kappa * c_mu.powf(-0.75);
    let a_eps = 2.0 * cl;
    let l_mu = cl * d * (1.0 - (-rey / TWO_LAYER_A_MU).exp());
    let l_eps = cl * d * (1.0 - (-rey / a_eps).exp());
    let nut = c_mu * k.sqrt() * l_mu;
    let eps = if l_eps > 0.0 {
        k.powf(1.5) / l_eps
    } else {
        2.0 * nu * k / (d * d)
    };
    let a_b = TWO_LAYER_BLEND_WIDTH * TWO_LAYER_RE_Y / 0.98f64.atanh();
    let lambda = 0.5 * (1.0 + ((rey - TWO_LAYER_RE_Y) / a_b).tanh());
    (nut, eps, lambda)
}

/// Production and dissipation imposed in a wall-adjacent cell with turbulent kinetic energy `k`,
/// wall distance `y` and tangential speed `u_t`, as `(G, epsilon)`. `in_log` is the remembered
/// branch used by [`WallTreatment::Hysteresis`].
pub fn wall_cell_sources(
    treatment: WallTreatment,
    in_log: &mut bool,
    wc: &WallConstants,
    nu: f64,
    k: f64,
    y: f64,
    u_t: f64,
) -> (f64, f64) {
    wall_cell_sources_ext(
        treatment,
        WallFunction::Standard,
        &Roughness::SMOOTH,
        in_log,
        wc,
        nu,
        k,
        y,
        u_t,
    )
}

/// [`wall_cell_sources`] with the wall function family and a roughness. `Enhanced` is handled by the model (it needs
/// the velocity law), here it behaves like `Standard`.
#[allow(clippy::too_many_arguments)]
pub fn wall_cell_sources_ext(
    treatment: WallTreatment,
    wf: WallFunction,
    rough: &Roughness,
    in_log: &mut bool,
    wc: &WallConstants,
    nu: f64,
    k: f64,
    y: f64,
    u_t: f64,
) -> (f64, f64) {
    wall_cell_sources_law(treatment, wf, rough, in_log, wc, nu, k, y, u_t, WallNutLaw::Standard)
}

/// [`wall_cell_sources_ext`] with the law of the wall eddy viscosity in the log-law production (F-300, ADR 0225 D4): with
/// [`WallNutLaw::Spalding`] on a smooth wall with the standard wall function the production takes
/// [`WallConstants::nut_wall_from_k_spalding`]; rough walls and the scalable function ignore `law`.
#[allow(clippy::too_many_arguments)]
pub fn wall_cell_sources_law(
    treatment: WallTreatment,
    wf: WallFunction,
    rough: &Roughness,
    in_log: &mut bool,
    wc: &WallConstants,
    nu: f64,
    k: f64,
    y: f64,
    u_t: f64,
    law: WallNutLaw,
) -> (f64, f64) {
    let k = k.max(0.0);
    let c25 = wc.cmu.powf(0.25);
    if wf == WallFunction::Scalable {
        // y* limited below by the intersection value everywhere in the wall cell
        let ustar = c25 * k.sqrt();
        let yst = (ustar * y / nu).max(1e-12);
        let y_eff = y * yst.max(wc.y_plus_lam()) / yst;
        let nu_eff = wc.nu_eff_wall_scalable(nu, k, y, rough);
        let eps = ustar.powi(3) / (wc.kappa * y_eff);
        let g = nu_eff * u_t / y * ustar / (wc.kappa * y_eff);
        return (g, eps);
    }
    let yst = c25 * k.sqrt() * y / nu;
    let ylam = wc.y_plus_lam();
    let eps_log = c25.powi(3) * k.powf(1.5) / (wc.kappa * y);
    let eps_vis = 2.0 * nu * k / (y * y);
    let nut_w = if rough.is_rough() {
        wc.nut_wall_from_k_rough(nu, k, y, rough)
    } else if law == WallNutLaw::Spalding {
        wc.nut_wall_from_k_spalding(nu, k, y)
    } else {
        wc.nut_wall_from_k(nu, k, y)
    };
    let log_prod = (nu + nut_w) * u_t / y * c25 * k.sqrt() / (wc.kappa * y);
    match treatment {
        WallTreatment::Smooth => {
            let r = (yst / ylam).powi(6);
            (r / (1.0 + r) * log_prod, (eps_vis * eps_vis + eps_log * eps_log).sqrt())
        }
        WallTreatment::Switch | WallTreatment::Hysteresis { .. } => {
            if let WallTreatment::Hysteresis { band } = treatment {
                if *in_log && yst < ylam * (1.0 - band) {
                    *in_log = false;
                } else if !*in_log && yst > ylam * (1.0 + band) {
                    *in_log = true;
                }
            } else {
                *in_log = yst > ylam;
            }
            if *in_log {
                (log_prod, eps_log)
            } else {
                // viscous sublayer: laminar production vanishes, epsilon = 2 nu k / y^2
                (0.0, eps_vis)
            }
        }
    }
}

/// Impose the values `wall_eps` in the rows of their cells; with exact rows also in the start vector `x` of the solve, so that
/// these rows have no residual from the start.
pub(crate) fn impose_rows(me: &mut rcfd_fv::FvMatrix, rows: WallEpsilonRows, wall_eps: &[Option<f64>], x: &mut [f64]) {
    let scale = match rows {
        WallEpsilonRows::Penalty => 1e8,
        WallEpsilonRows::Exact => 1.0,
    };
    for (c, e) in wall_eps.iter().enumerate() {
        if let Some(e) = e {
            let big = scale * me.a.diag[c].abs().max(1e-30);
            me.a.diag[c] = big;
            me.b[c] = big * e;
            if rows == WallEpsilonRows::Exact {
                x[c] = *e;
            }
        }
    }
    if rows == WallEpsilonRows::Exact {
        let addr = me.a.addr.clone();
        for (f, (&lo, &up)) in addr.lower.iter().zip(addr.upper.iter()).enumerate() {
            if wall_eps[lo].is_some() {
                me.a.upper[f] = 0.0;
            }
            if wall_eps[up].is_some() {
                me.a.lower[f] = 0.0;
            }
        }
    }
}

/// `(G, epsilon)` of a wall cell with the non-equilibrium wall function (ADR 1481 D2): the standard sources at the wall shear of
/// [`WallConstants::pressure_layer`], and its added production with the weight that `treatment` puts on the log-law production.
#[allow(clippy::too_many_arguments)]
pub fn non_equilibrium_wall_cell(
    treatment: WallTreatment,
    in_log: &mut bool,
    wc: &WallConstants,
    nu: f64,
    k: f64,
    y: f64,
    u_t: f64,
    p_s: f64,
) -> (f64, f64) {
    let (g0, eps) = wall_cell_sources(treatment, in_log, wc, nu, k, y, u_t);
    let layer = wc.pressure_layer(nu, k, y, u_t, p_s);
    let tau_std = (nu + wc.nut_wall_from_k(nu, k, y)) * u_t / y;
    let ustar = wc.cmu.powf(0.25) * k.max(0.0).sqrt();
    let log_prod = tau_std * ustar / (wc.kappa * y);
    if p_s == 0.0 || log_prod <= 0.0 {
        return (g0, eps);
    }
    let weight = g0 / log_prod;
    let g = g0 * layer.tau_w / tau_std + weight * layer.extra_production;
    (g.max(0.0), eps)
}

/// Velocity gradient `g[i][c][j] = d u_i / d x_j` by Green-Gauss.
pub(crate) fn velocity_gradient(geom: &FvGeometry, u: &VectorField) -> Vec<Vec<[f64; 3]>> {
    let ub = u.boundary_values(geom);
    (0..3)
        .map(|k| {
            let cells: Vec<f64> = u.values.iter().map(|v| v[k]).collect();
            let bv: Vec<f64> = ub.iter().map(|v| v[k]).collect();
            green_gauss(geom, &cells, &bv, 0)
        })
        .collect()
}

/// Default of the Realizable `A0`: 4.04, a commonly cited commercial-code variant. Shih et al. (NASA TM-106721) print 4.0;
/// the default is kept so that existing results do not move (ADR 0017).
pub const REALIZABLE_A0_DEFAULT: f64 = 4.04;

/// The Realizable `A0` printed in the original report (NASA TM-106721).
pub const REALIZABLE_A0_ORIGINAL: f64 = 4.0;

/// Time levels of a transient run (F-294, ADR 0210 D1).
struct KeTime {
    /// Time scheme of the step in progress.
    scheme: TimeScheme,
    /// Size of the step in progress.
    dt: f64,
    /// Old levels of k.
    k: History,
    /// Old levels of epsilon.
    eps: History,
}

/// k-epsilon model state (steady; transient after [`KEpsilon::begin_step`]).
pub struct KEpsilon {
    /// Variant.
    pub variant: KEpsilonVariant,
    /// Geometry.
    pub geom: Arc<FvGeometry>,
    /// Turbulent kinetic energy (m^2/s^2).
    pub k: ScalarField,
    /// Dissipation rate (m^2/s^3).
    pub eps: ScalarField,
    /// Laminar kinematic viscosity.
    pub nu: f64,
    /// Eddy viscosity of every cell (under-relaxed).
    pub nut: Vec<f64>,
    /// Wall-function eddy viscosity of the wall faces `(global face, nu_t,w)`.
    pub wall_nut: Vec<(usize, f64)>,
    /// Wall constants.
    pub wc: WallConstants,
    /// Convection scheme of k and epsilon.
    pub convection: ConvScheme,
    /// Implicit under-relaxation of k and epsilon.
    pub relax_turb: f64,
    /// Explicit under-relaxation of the eddy viscosity.
    pub relax_nut: f64,
    /// Linear solver controls.
    pub solver: SolveControl,
    /// Wall-cell treatment around the viscous/log intersection.
    pub wall_treatment: WallTreatment,
    /// Wall function family (default [`WallFunction::Standard`]).
    pub wall_function: WallFunction,
    /// Equivalent-sand-grain roughness of all wall patches (default smooth).
    pub roughness: Roughness,
    /// Law of the wall eddy viscosity of the standard wall function on a smooth wall (default [`WallNutLaw::Standard`]; F-300,
    /// ADR 0225 D4).
    pub wall_nut_law: WallNutLaw,
    /// How the wall cells' epsilon is imposed (default [`WallEpsilonRows::Penalty`]; ADR 1481 D1).
    pub wall_epsilon_rows: WallEpsilonRows,
    /// Driving pressure gradient of the wall cells ([`KEpsilon::set_wall_driving`]); empty: zero.
    wall_driving: Vec<vec3::Vec3>,
    /// Model constants.
    pub c_mu: f64,
    /// `C1` (standard and RNG).
    pub c1: f64,
    /// `C2`.
    pub c2: f64,
    /// Realizable `A0` in `C_mu = 1 / (A0 + A_s U* k/eps)` (default [`REALIZABLE_A0_DEFAULT`] = 4.04; the original report
    /// prints 4.0, see ADR 0017). Ignored by the other variants.
    pub a0: f64,
    /// Prandtl number of k.
    pub sigma_k: f64,
    /// Prandtl number of epsilon.
    pub sigma_e: f64,
    /// Gradient options of the explicit non-orthogonal flux of the transport equations' diffusion term (ADR 0204, case value
    /// `solver.gradient_equations.turbulence`); `None` (default) assembles the plain Laplacian. They act only where `convection`
    /// computes a cell gradient.
    pub gradient: Option<GradientOptions>,
    /// One diffusivity per periodic seam pair (F-296, ADR 0212 D1): the pairs with `periodic_seam.diffusivity = "pair"`.
    seam: crate::eddy::SeamPairs,
    wall_names: Vec<String>,
    wall_dist: Vec<f64>,
    wall_faces: Vec<usize>,
    /// Wall face of every wall-adjacent cell (nearest wall face), `usize::MAX` otherwise.
    cell_wall_face: Vec<usize>,
    /// Equally near walls of a cell: take the faster one (F-1754, ADR 1810); `None` keeps the choice by distance alone.
    equal_walls: Option<crate::corner::EqualWalls>,
    /// Branch remembered by the hysteresis treatment (`true` = log layer).
    wall_log: Vec<bool>,
    started: bool,
    /// `None` until the first transient step starts (the steady path never sets it).
    time: Option<KeTime>,
}

impl KEpsilon {
    /// New model with uniform initial `k` and `eps`; `walls` are the wall patch names.
    pub fn new(
        variant: KEpsilonVariant,
        geom: Arc<FvGeometry>,
        nu: f64,
        walls: &[&str],
        k0: f64,
        eps0: f64,
    ) -> Result<Self> {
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
        let (c_mu, c1, c2, sigma_k, sigma_e) = match variant {
            KEpsilonVariant::Standard => (0.09, 1.44, 1.92, 1.0, 1.3),
            KEpsilonVariant::Rng => (0.0845, 1.42, 1.68, 0.7194, 0.7194),
            KEpsilonVariant::Realizable => (0.09, 1.44, 1.9, 1.0, 1.2),
        };
        let n = geom.n_cells();
        let wc = WallConstants {
            cmu: c_mu,
            ..WallConstants::default()
        };
        Ok(KEpsilon {
            variant,
            k: ScalarField::uniform("k", &geom, k0),
            eps: ScalarField::uniform("epsilon", &geom, eps0),
            nu,
            nut: (0..n).map(|_| c_mu * k0 * k0 / eps0).collect(),
            wall_nut: Vec::new(),
            wc,
            convection: ConvScheme::Upwind,
            relax_turb: 0.7,
            relax_nut: 0.5,
            solver: SolveControl {
                tol_abs: 1e-14,
                tol_rel: 1e-6,
                max_iter: 500,
            },
            wall_treatment: WallTreatment::Smooth,
            wall_function: WallFunction::Standard,
            roughness: Roughness::SMOOTH,
            wall_nut_law: WallNutLaw::Standard,
            wall_epsilon_rows: WallEpsilonRows::Penalty,
            wall_driving: Vec::new(),
            c_mu,
            c1,
            c2,
            a0: REALIZABLE_A0_DEFAULT,
            sigma_k,
            sigma_e,
            gradient: None,
            seam: Default::default(),
            wall_log: vec![false; geom.n_cells()],
            wall_names: walls.iter().map(|w| w.to_string()).collect(),
            wall_dist,
            wall_faces,
            cell_wall_face,
            equal_walls: None,
            geom,
            started: false,
            time: None,
        })
    }

    /// Start a transient step of size `dt` with the time scheme `scheme` (F-294, ADR 0210 D1). The first call takes the
    /// present k and epsilon as the old level; every later call pushes the fields at the end of the previous step with that
    /// step's size. Every [`KEpsilon::update`] until the next call is a sweep of this step: the time derivative of `scheme`
    /// (Euler on the first step of either BDF2) replaces the implicit under-relaxation, and the eddy viscosity is not relaxed.
    pub fn begin_step(&mut self, dt: f64, scheme: TimeScheme) {
        match &mut self.time {
            None => {
                self.time = Some(KeTime {
                    scheme,
                    dt,
                    k: History::new(self.k.values.clone()),
                    eps: History::new(self.eps.values.clone()),
                })
            }
            Some(t) => {
                t.k.push(self.k.values.clone(), t.dt);
                t.eps.push(self.eps.values.clone(), t.dt);
                t.dt = dt;
                t.scheme = scheme;
            }
        }
    }

    /// The state for a restart file (F-1314, ADR 1383 D1).
    pub fn restart_state(&self) -> RestartState {
        let mut out = vec![
            ("k".to_string(), self.k.values.clone()),
            ("epsilon".to_string(), self.eps.values.clone()),
            ("nut".to_string(), self.nut.clone()),
            ("started".to_string(), vec![f64::from(u8::from(self.started))]),
        ];
        restart::put(&mut out, "wall_nut", self.wall_nut.iter().map(|w| w.1).collect());
        let log = self.wall_log.iter().map(|&b| f64::from(u8::from(b)));
        restart::put(&mut out, "wall_log", log.collect());
        if let Some(t) = &self.time {
            restart::put_levels(&mut out, t.dt, ["k", "epsilon"], [&t.k, &t.eps]);
        }
        out
    }

    /// Take the state of [`KEpsilon::restart_state`]; an error changes nothing.
    pub fn restore_state(&mut self, state: &[(String, Vec<f64>)]) -> std::result::Result<(), String> {
        let (r, n) = (Reader(state), self.nut.len());
        let (k, second, nut) = (r.array("k", n)?, r.array("epsilon", n)?, r.array("nut", n)?);
        let started = r.flag("started")?;
        let wall_nut = r.wall("wall_nut", &self.wall_faces)?;
        let wall_log = r.array("wall_log", n)?;
        let time = r.levels(["k", "epsilon"], n)?;
        self.k.values = k;
        self.eps.values = second;
        self.nut = nut;
        self.started = started;
        self.wall_nut = wall_nut;
        self.wall_log = wall_log.iter().map(|&b| b != 0.0).collect();
        self.time = time.map(|l| {
            let [k, eps] = l.fields;
            KeTime {
                scheme: Levels::SCHEME,
                dt: l.dt,
                k,
                eps,
            }
        });
        Ok(())
    }

    /// Has a transient step been started ([`KEpsilon::begin_step`])?
    pub fn is_transient(&self) -> bool {
        self.time.is_some()
    }

    /// Wall distance of every cell centre.
    pub fn wall_distance(&self) -> &[f64] {
        &self.wall_dist
    }

    /// Enhanced wall treatment in the wall-adjacent cell: `(G, epsilon)` from Kader's wall law and the two-layer
    /// epsilon (blended with the transported value `eps_prev` by the `Re_y` weight).
    fn enhanced_wall_cell(&self, k: f64, y: f64, u_t: f64, eps_prev: f64) -> (f64, f64) {
        let nu = self.nu;
        let kd = KaderLaw {
            kappa: self.wc.kappa,
            e: self.wc.e,
        };
        let ut = kd.u_tau(nu, u_t, y);
        let yp = ut * y / nu;
        let s_w = if yp > 0.0 { ut * ut / nu * kd.du_dy(yp) } else { 0.0 };
        let g = (ut * ut - nu * s_w).max(0.0) * s_w;
        let (_, eps2, lam) = two_layer(self.c_mu, self.wc.kappa, nu, k, y);
        (g, lam * eps_prev + (1.0 - lam) * eps2)
    }

    /// Set the driving pressure gradient `grad p - f` of every cell for [`WallFunction::NonEquilibrium`] from the kinematic
    /// pressure and the body acceleration `body` of the cells (ADR 1481 D2). Other wall functions ignore it.
    pub fn set_wall_driving(&mut self, p: &ScalarField, body: Option<&[vec3::Vec3]>) {
        let mut g = least_squares(&self.geom, &p.values, &p.boundary_values(&self.geom));
        if let Some(b) = body {
            g.iter_mut().zip(b).for_each(|(g, b)| *g = vec3::sub(*g, *b));
        }
        self.wall_driving = g;
    }

    /// The driving pressure gradient along the wall-parallel velocity of the cell next to wall face `f`.
    fn wall_driving_along(&self, u: &VectorField, f: usize) -> f64 {
        let c = self.geom.mesh.owner()[f];
        let (n, v) = (self.geom.normal(f), u.values[c]);
        let t = vec3::sub(v, vec3::scale(n, vec3::dot(v, n)));
        match (self.wall_driving.get(c), vec3::norm(t)) {
            (Some(g), s) if s > 0.0 => vec3::dot(*g, t) / s,
            _ => 0.0,
        }
    }

    /// Wall-face eddy viscosity of the active wall function.
    fn wall_face_nut(&self, k: f64, y: f64, u: &VectorField, f: usize) -> f64 {
        match self.wall_function {
            WallFunction::Standard => {
                if self.roughness.is_rough() {
                    self.wc.nut_wall_from_k_rough(self.nu, k, y, &self.roughness)
                } else if self.wall_nut_law == WallNutLaw::Spalding {
                    // F-300 (ADR 0225 D4): the opt-in law without a switch at y*_lam
                    self.wc.nut_wall_from_k_spalding(self.nu, k, y)
                } else {
                    self.wc.nut_wall_from_k(self.nu, k, y)
                }
            }
            WallFunction::Scalable => self.wc.nu_eff_wall_scalable(self.nu, k, y, &self.roughness) - self.nu,
            WallFunction::NonEquilibrium => {
                let (u_t, p_s) = (self.tangential_speed(u, f), self.wall_driving_along(u, f));
                if u_t <= 0.0 || p_s == 0.0 {
                    return self.wc.nut_wall_from_k(self.nu, k, y);
                }
                self.wc.pressure_layer(self.nu, k, y, u_t, p_s).tau_w * y / u_t - self.nu
            }
            WallFunction::Enhanced => {
                let uu = self.tangential_speed(u, f);
                if uu <= 0.0 {
                    return 0.0;
                }
                let kd = KaderLaw {
                    kappa: self.wc.kappa,
                    e: self.wc.e,
                };
                let ut = kd.u_tau(self.nu, uu, y);
                (ut * ut * y / uu - self.nu).max(0.0)
            }
        }
    }

    /// Diffusivity of the faces of a periodic pair (F-296, ADR 0212 D1): with [`crate::SeamDiffusivity::Pair`] both faces of
    /// every pair take `nu + w nu_t,P + (1 - w) nu_t,Q` in the momentum face viscosity and the face eddy viscosity
    /// `w nu_t,P + (1 - w) nu_t,Q` in the k and epsilon diffusivities of every sweep; `Owner` (the default) gives each face its
    /// own owner's value. An error when the periodic maps of the mesh are not a pairing (the model is then unchanged).
    pub fn set_periodic_diffusivity(&mut self, mode: crate::SeamDiffusivity) -> Result<()> {
        self.seam.set(&self.geom, mode)
    }

    /// Take the distance to the nearest wall also across the periodic sides (`turbulence.periodic_seam.wall_distance = "across"`,
    /// F-1782, ADR 1838).
    pub fn set_walls_across(&mut self) -> Result<()> {
        let walls: Vec<&str> = self.wall_names.iter().map(String::as_str).collect();
        self.wall_dist = crate::wall::wall_distance_across(&self.geom, &walls)?;
        Ok(())
    }
    /// The diffusivity rule of the periodic pairs ([`KEpsilon::set_periodic_diffusivity`]).
    pub fn periodic_diffusivity(&self) -> crate::SeamDiffusivity {
        self.seam.mode()
    }

    /// Effective face viscosity `nu + nu_t` (wall faces from the wall function) for the momentum equation; one value per
    /// periodic pair when it is set (ADR 0212).
    pub fn nu_face(&self) -> Vec<f64> {
        let mut v = effective_viscosity(&self.geom, self.nu, &self.nut, &self.wall_nut);
        self.seam.apply(&self.geom, self.nu, &self.nut, &mut v);
        v
    }

    /// Of two equally near walls a cell takes the one along which it moves faster (F-1754, ADR 1810). Default off: the nearer one by
    /// a plain comparison, in which rounding decides between equal distances.
    pub fn set_faster_corner_wall(&mut self, on: bool) {
        self.equal_walls = on.then(|| crate::corner::EqualWalls::of_wall_cells(&self.geom, &self.wall_faces));
    }

    /// Tangential speed of the cell next to a wall face relative to the wall.
    fn tangential_speed(&self, u: &VectorField, f: usize) -> f64 {
        let c = self.geom.mesh.owner()[f];
        let n = self.geom.normal(f);
        let v = u.values[c];
        vec3::norm(vec3::sub(v, vec3::scale(n, vec3::dot(v, n))))
    }

    fn transport(&self, fld: &ScalarField, phi: &[f64], gamma_t: f64, nut_f: &[f64]) -> rcfd_fv::FvMatrix {
        let g = &self.geom;
        let cells = fld.values.clone();
        let bc = fld.boundary_coeffs(g);
        let bvals = fld.boundary_values(g);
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
        let gamma: Vec<f64> = nut_f.iter().map(|&nt| self.nu + nt / gamma_t).collect();
        m.add(&laplacian_opt(
            g,
            &gamma,
            &bc,
            grad.as_deref(),
            &cells,
            &bvals,
            self.gradient,
        ));
        m
    }

    /// One sweep: solve k and epsilon on the flux `phi` for the current velocity, then update
    /// `nut` and `wall_nut`. Returns the largest relative change of `nut`.
    pub fn update(&mut self, u: &VectorField, phi: &[f64]) -> f64 {
        let g = self.geom.clone();
        let n = g.n_cells();
        if let Some(equal) = self.equal_walls.take() {
            let mut chosen = std::mem::take(&mut self.cell_wall_face);
            equal.choose(&mut chosen, |f| self.tangential_speed(u, f));
            self.cell_wall_face = chosen;
            self.equal_walls = Some(equal);
        }
        let vol = g.mesh.cell_volumes().to_vec();
        let gr = velocity_gradient(&g, u);
        // strain, rotation invariants
        let mut s_mag = vec![0.0; n]; // sqrt(2 S_ij S_ij)
        let mut u_star = vec![0.0; n]; // sqrt(S_ij S_ij + W_ij W_ij)
        let mut w_cos = vec![0.0; n]; // W = S_ij S_jk S_ki / (S_ij S_ij)^1.5
        for c in 0..n {
            let (mut s2, mut o2) = (0.0, 0.0);
            let mut sm = [[0.0; 3]; 3];
            for i in 0..3 {
                for j in 0..3 {
                    let sij = 0.5 * (gr[i][c][j] + gr[j][c][i]);
                    let oij = 0.5 * (gr[i][c][j] - gr[j][c][i]);
                    sm[i][j] = sij;
                    s2 += sij * sij;
                    o2 += oij * oij;
                }
            }
            s_mag[c] = (2.0 * s2).sqrt();
            u_star[c] = (s2 + o2).sqrt();
            let mut tr3 = 0.0;
            for i in 0..3 {
                for j in 0..3 {
                    for l in 0..3 {
                        tr3 += sm[i][j] * sm[j][l] * sm[l][i];
                    }
                }
            }
            w_cos[c] = if s2 > 1e-300 { tr3 / s2.powf(1.5) } else { 0.0 };
        }
        let kv = self.k.values.clone();
        let ev = self.eps.values.clone();
        let cmu = self.c_mu;
        let a0 = self.a0;
        let c_mu_cell = |c: usize| -> f64 {
            if self.variant == KEpsilonVariant::Realizable {
                let phi_a = (6f64.sqrt() * w_cos[c].clamp(-1.0, 1.0)).clamp(-1.0, 1.0).acos() / 3.0;
                let a_s = 6f64.sqrt() * phi_a.cos();
                1.0 / (a0 + a_s * u_star[c] * kv[c] / ev[c])
            } else {
                cmu
            }
        };
        let mut nut_f = effective_viscosity(&g, 0.0, &self.nut, &[]);
        // ADR 0212 D1: one face eddy viscosity per periodic pair when it is set (k and epsilon)
        self.seam.apply(&g, 0.0, &self.nut, &mut nut_f);

        // wall-cell production and dissipation (wall functions)
        let mut prod = vec![0.0; n];
        for (c, p) in prod.iter_mut().enumerate() {
            *p = self.nut[c] * s_mag[c] * s_mag[c];
        }
        let mut wall_eps: Vec<Option<f64>> = vec![None; n];
        let wall_cells: Vec<usize> = (0..n).filter(|&c| self.cell_wall_face[c] != usize::MAX).collect();
        for &c in &wall_cells {
            let f = self.cell_wall_face[c];
            let y = g.dn[f - g.n_internal];
            let u_t = self.tangential_speed(u, f);
            let p_s = if self.wall_function == WallFunction::NonEquilibrium {
                self.wall_driving_along(u, f)
            } else {
                0.0
            };
            let (pc, ec) = if self.wall_function == WallFunction::Enhanced {
                self.enhanced_wall_cell(kv[c], y, u_t, ev[c])
            } else if p_s != 0.0 {
                non_equilibrium_wall_cell(
                    self.wall_treatment,
                    &mut self.wall_log[c],
                    &self.wc,
                    self.nu,
                    kv[c],
                    y,
                    u_t,
                    p_s,
                )
            } else {
                wall_cell_sources_law(
                    self.wall_treatment,
                    self.wall_function,
                    &self.roughness,
                    &mut self.wall_log[c],
                    &self.wc,
                    self.nu,
                    kv[c],
                    y,
                    u_t,
                    self.wall_nut_law,
                )
            };
            prod[c] = pc;
            wall_eps[c] = Some(ec);
        }

        // ---- k equation
        let mut mk = self.transport(&self.k, phi, self.sigma_k, &nut_f);
        for c in 0..n {
            mk.b[c] += prod[c] * vol[c];
            let e = wall_eps[c].unwrap_or(ev[c]);
            mk.a.diag[c] += e / kv[c].max(1e-30) * vol[c];
        }
        match &self.time {
            // ADR 0210 D1: the time derivative takes the place of the relaxation
            Some(t) => mk = add_ddt(t.scheme, mk, &vol, t.dt, &t.k),
            None => mk.relax(self.relax_turb, &kv),
        }
        let mut knew = kv.clone();
        mk.solve(&mut knew, &self.solver);
        knew.iter_mut().for_each(|x| *x = x.max(1e-10));
        self.k.values = knew;

        // ---- epsilon equation (uses the updated k)
        let kv2 = self.k.values.clone();
        let mut me = self.transport(&self.eps, phi, self.sigma_e, &nut_f);
        for c in 0..n {
            let (kc, ec) = (kv2[c].max(1e-30), ev[c].max(1e-30));
            let eta = s_mag[c] * kc / ec;
            match self.variant {
                KEpsilonVariant::Standard => {
                    me.b[c] += self.c1 * prod[c] * ec / kc * vol[c];
                    me.a.diag[c] += self.c2 * ec / kc * vol[c];
                }
                KEpsilonVariant::Rng => {
                    let r = cmu * eta.powi(3) * (1.0 - eta / 4.38) / (1.0 + 0.012 * eta.powi(3));
                    me.b[c] += self.c1 * prod[c] * ec / kc * vol[c];
                    // C2* may turn negative for large eta; keep the sink implicit-positive part only
                    let c2s = self.c2 + r;
                    if c2s >= 0.0 {
                        me.a.diag[c] += c2s * ec / kc * vol[c];
                    } else {
                        me.b[c] += -c2s * ec * ec / kc * vol[c];
                    }
                }
                KEpsilonVariant::Realizable => {
                    let c1 = (eta / (eta + 5.0)).max(0.43);
                    me.b[c] += c1 * s_mag[c] * ec * vol[c];
                    me.a.diag[c] += self.c2 * ec / (kc + (self.nu * ec).sqrt()) * vol[c];
                }
            }
        }
        match &self.time {
            Some(t) => me = add_ddt(t.scheme, me, &vol, t.dt, &t.eps),
            None => me.relax(self.relax_turb, &ev),
        }
        // wall cells: fix epsilon
        let mut enew = ev.clone();
        impose_rows(&mut me, self.wall_epsilon_rows, &wall_eps, &mut enew);
        me.solve(&mut enew, &self.solver);
        enew.iter_mut().for_each(|x| *x = x.max(1e-10));
        // enhanced wall treatment: blend the transported epsilon and the eddy viscosity with the two-layer values
        // for Re_y < 200 (lambda = weight of the transported values)
        let mut nut_outer: Vec<Option<(f64, f64, f64)>> = vec![None; n];
        if self.wall_function == WallFunction::Enhanced {
            for c in 0..n {
                let (nut2, eps2, lam) = two_layer(self.c_mu, self.wc.kappa, self.nu, kv2[c], self.wall_dist[c]);
                if lam < 1.0 - 1e-9 {
                    nut_outer[c] = Some((nut2, lam, enew[c]));
                    if wall_eps[c].is_none() {
                        enew[c] = (lam * enew[c] + (1.0 - lam) * eps2).max(1e-10);
                    }
                }
            }
        }
        self.eps.values = enew;

        // ---- eddy viscosity
        let (kc, ec) = (self.k.values.clone(), self.eps.values.clone());
        let cap = 1e5 * self.nu;
        let mut change: f64 = 0.0;
        // ADR 0210 D1: a transient sweep takes the new eddy viscosity
        let alpha = if self.started && self.time.is_none() {
            self.relax_nut
        } else {
            1.0
        };
        for c in 0..n {
            let mut new = (c_mu_cell(c) * kc[c] * kc[c] / ec[c]).min(cap);
            if let Some((nut2, lam, eps_solved)) = nut_outer[c] {
                let outer = (c_mu_cell(c) * kc[c] * kc[c] / eps_solved).min(cap);
                new = (lam * outer + (1.0 - lam) * nut2).min(cap);
            }
            let upd = alpha * new + (1.0 - alpha) * self.nut[c];
            change = change.max((upd - self.nut[c]).abs() / (self.nut[c] + self.nu));
            self.nut[c] = upd;
        }
        self.started = true;
        let old = std::mem::take(&mut self.wall_nut);
        self.wall_nut = self
            .wall_faces
            .iter()
            .enumerate()
            .map(|(i, &f)| {
                let c = g.mesh.owner()[f];
                let y = g.dn[f - g.n_internal];
                let new = self.wall_face_nut(kc[c], y, u, f);
                let v = match old.get(i) {
                    Some(&(_, o)) => alpha * new + (1.0 - alpha) * o,
                    None => new,
                };
                (f, v)
            })
            .collect();
        change
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// k giving a requested `y*` at wall distance `y`.
    fn k_for(wc: &WallConstants, nu: f64, y: f64, yst: f64) -> f64 {
        (yst * nu / (wc.cmu.powf(0.25) * y)).powi(2)
    }

    #[test]
    fn smooth_treatment_has_no_jump_at_the_intersection() {
        let wc = WallConstants::default();
        let (nu, y, ut) = (1e-3, 1e-2, 0.5);
        let yl = wc.y_plus_lam();
        let at = |t, st: &mut bool, ys: f64| wall_cell_sources(t, st, &wc, nu, k_for(&wc, nu, y, ys), y, ut);
        // sharp switch: epsilon jumps by a factor of more than three across y*_lam
        let (mut a, mut b) = (false, false);
        let lo = at(WallTreatment::Switch, &mut a, yl * 0.999);
        let hi = at(WallTreatment::Switch, &mut b, yl * 1.001);
        assert!(hi.1 / lo.1 > 3.0, "switch eps jump {}", hi.1 / lo.1);
        assert_eq!(lo.0, 0.0);
        assert!(hi.0 > 0.0);
        // smooth blend: relative change over a 0.2 percent step in y* is tiny for both quantities
        let (mut a, mut b) = (false, false);
        let lo = at(WallTreatment::Smooth, &mut a, yl * 0.999);
        let hi = at(WallTreatment::Smooth, &mut b, yl * 1.001);
        assert!((hi.1 / lo.1 - 1.0).abs() < 0.01, "eps {} {}", lo.1, hi.1);
        assert!((hi.0 / lo.0 - 1.0).abs() < 0.05, "G {} {}", lo.0, hi.0);
        // limits: viscous sublayer gives eps = 2 nu k / y^2 and G -> 0; deep log layer the log law
        let (mut a, mut b) = (false, false);
        let deep = at(WallTreatment::Smooth, &mut a, 0.02);
        let k = k_for(&wc, nu, y, 0.02);
        assert!((deep.1 / (2.0 * nu * k / (y * y)) - 1.0).abs() < 1e-3);
        assert!(deep.0 < 1e-9 * at(WallTreatment::Switch, &mut b, 100.0).0);
        let mut c = false;
        let log = at(WallTreatment::Smooth, &mut c, 100.0);
        let k = k_for(&wc, nu, y, 100.0);
        let eps_l = wc.cmu.powf(0.75) * k.powf(1.5) / (wc.kappa * y);
        assert!((log.1 / eps_l - 1.0).abs() < 1e-3);
    }

    #[test]
    fn two_layer_blending_limits() {
        let (cmu, kappa, nu, d) = (0.09, 0.41, 1e-5, 1e-3);
        let k_for_rey = |rey: f64| (rey * nu / d).powi(2);
        // Re_y << 200: pure two-layer (lambda -> 0); Re_y = 200: one half; Re_y >> 200: transported values (lambda -> 1)
        assert!(two_layer(cmu, kappa, nu, k_for_rey(20.0), d).2 < 1e-6);
        assert!((two_layer(cmu, kappa, nu, k_for_rey(200.0), d).2 - 0.5).abs() < 1e-12);
        assert!(two_layer(cmu, kappa, nu, k_for_rey(2000.0), d).2 > 1.0 - 1e-6);
        // far from the wall the two-layer scales reduce to the log-layer ones: l_mu = l_eps = c_l d
        let k = k_for_rey(1e5);
        let (nut, eps, _) = two_layer(cmu, kappa, nu, k, d);
        let cl = kappa * cmu.powf(-0.75);
        assert!((nut / (cmu * k.sqrt() * cl * d) - 1.0).abs() < 1e-9);
        assert!((eps / (k.powf(1.5) / (cl * d)) - 1.0).abs() < 1e-9);
        // at the wall the eddy viscosity vanishes like Re_y^2 while epsilon stays finite
        let (nut0, eps0, _) = two_layer(cmu, kappa, nu, k_for_rey(0.01), d);
        assert!(nut0 < 1e-6 * nu * 1e3 && eps0.is_finite() && eps0 > 0.0);
    }

    /// ADR 1481 R1 (F-1280): with exact rows the imposed epsilon is met and the interior rows are solved to the solver
    /// tolerance; with the penalty rows the solver stops before they are.
    #[test]
    fn exact_wall_rows_leave_the_interior_solved() {
        use rcfd_mesh::gen::{box_2d_graded, Grading};
        let mesh = box_2d_graded(24, 16, 2.0, 1.0, [Grading::Uniform, Grading::Uniform], false, false).unwrap();
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let mut m = KEpsilon::new(KEpsilonVariant::Standard, geom.clone(), 1e-4, &["ymin"], 1e-2, 1e-2).unwrap();
        let cc = geom.mesh.cell_centres().to_vec();
        for (e, x) in m.eps.values.iter_mut().zip(&cc) {
            *e = 1e-2 * (1.0 + 0.5 * (3.0 * x[0] + 5.0 * x[1]).sin());
        }
        let phi: Vec<f64> = (0..geom.mesh.n_faces())
            .map(|f| geom.mesh.face_area_vectors()[f][0] * 0.1)
            .collect();
        let old = m.eps.values.clone();
        let wall: Vec<Option<f64>> = (0..cc.len())
            .map(|c| (m.cell_wall_face[c] != usize::MAX).then_some(1.1 * old[c]))
            .collect();
        let system = |rows, x: &mut [f64]| {
            let nut = effective_viscosity(&geom, 0.0, &m.nut, &[]);
            let mut me = m.transport(&m.eps, &phi, m.sigma_e, &nut);
            for (c, v) in geom.mesh.cell_volumes().iter().enumerate() {
                me.a.diag[c] += v;
            }
            me.relax(0.6, &old);
            impose_rows(&mut me, rows, &wall, x);
            me
        };
        let exact = system(WallEpsilonRows::Exact, &mut old.clone());
        let norm = |x: &[f64], interior: bool| {
            let mut ax = vec![0.0; x.len()];
            exact.a.matvec(x, &mut ax);
            (0..x.len())
                .filter(|&c| !interior || wall[c].is_none())
                .map(|c| (exact.b[c] - ax[c]).powi(2))
                .sum::<f64>()
                .sqrt()
        };
        let start = norm(&old, false);
        let left = |rows| {
            let mut x = old.clone();
            let me = system(rows, &mut x);
            me.solve(&mut x, &m.solver);
            let worst = (0..x.len())
                .filter_map(|c| wall[c].map(|e| (x[c] / e - 1.0).abs()))
                .fold(0.0, f64::max);
            (norm(&x, true) / start, worst)
        };
        let (e, p) = (left(WallEpsilonRows::Exact), left(WallEpsilonRows::Penalty));
        println!(
            "R1 interior residual: exact {:.2e}, penalty {:.2e}; imposed epsilon: exact {:.2e}",
            e.0, p.0, e.1
        );
        assert!(e.0 <= 1e-6, "{e:?}");
        assert!(e.1 <= 1e-12, "{e:?}");
        assert!(p.0 > 1e-6, "{p:?}");
    }

    #[test]
    fn hysteresis_keeps_its_branch_inside_the_dead_band() {
        let wc = WallConstants::default();
        let (nu, y, ut) = (1e-3, 1e-2, 0.5);
        let yl = wc.y_plus_lam();
        let t = WallTreatment::Hysteresis { band: 0.1 };
        let mut st = false;
        let mut run = |ys: f64| {
            wall_cell_sources(t, &mut st, &wc, nu, k_for(&wc, nu, y, ys), y, ut);
            st
        };
        assert!(!run(yl * 1.05)); // inside the band: stays viscous
        assert!(run(yl * 1.2)); // above the band: log
        assert!(run(yl * 0.95)); // inside the band: stays log
        assert!(!run(yl * 0.8)); // below the band: viscous
        assert!(!run(yl * 1.05));
    }
}
