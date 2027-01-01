//! Wilcox (2006) k-omega model with the low-Reynolds-number toggle (F-043, ADR 1126).
//!
//! Source: the NASA Turbulence Modeling Resource page "The Wilcox k-omega Turbulence Model"
//! (https://tmbwg.github.io/turbmodels/wilcox.html, read 2026-12-16), sections `Wilcox2006` and `Wilcox2006-LRN`, which cite
//! Wilcox, *Turbulence Modeling for CFD*, 3rd ed., DCW Industries, 2006. Incompressible, kinematic form (`rho = 1`):
//!
//! ```text
//! div(phi k) - div((nu + sigma_k a* k/w) grad k) = P - beta* w k
//! div(phi w) - div((nu + sigma_w a* k/w) grad w) = gamma (w/k) P - beta w^2 + (sigma_d/w) grad k . grad w
//! P = nu_t S^2, S^2 = 2 S_ij S_ij;  nu_t = a* k / w^,  w^ = max(w, C_lim sqrt(2 Sb_ij Sb_ij / beta_lim))
//! beta = beta_0 f_beta, f_beta = (1 + 85 chi)/(1 + 100 chi), chi = |Om_ij Om_jk Sh_ki/(beta* w)^3|
//! sigma_d = 1/8 where grad k . grad w > 0, else 0
//! ```
//!
//! Standard (`low_re` off): `a* = 1`, `beta* = 0.09`, `gamma = 13/25`, `beta_lim = beta*`. Low-Re (`low_re` on, Wilcox2006-LRN):
//! `a*`, `beta*` and `gamma` are the damping functions [`lrn_alpha_star`], [`lrn_beta_star`], [`lrn_gamma`] of
//! `Re_T = k/(nu w)`, and `beta_lim = beta*_0/a*`. Walls: `k = 0` and `w = 10 * 6 nu/(beta_0 d_1^2)` on the wall faces
//! (ADR 1126 D3), no wall law.

use crate::eddy::{effective_viscosity, patch_faces};
use crate::kepsilon::velocity_gradient;
use crate::model::{CoefficientInfo, ModelContext, TurbulenceModel};
use crate::restart::{self, Levels, Reader, RestartState};
use crate::wall::wall_distance;
use rcfd_core::{vec3, Error, Result};
use rcfd_fv::convection::{convection, ConvScheme};
use rcfd_fv::ddt::{add_ddt, History, TimeScheme};
use rcfd_fv::diffusion::{laplacian_opt, GradientOptions};
use rcfd_fv::gradient::{green_gauss, least_squares, point_neighbour_gradient};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use std::sync::Arc;

/// `sigma_k` (eqns/img17).
pub const SIGMA_K: f64 = 0.6;
/// `sigma_w` (eqns/img18).
pub const SIGMA_W: f64 = 0.5;
/// `beta*` of the standard model and `beta*_0` of the low-Re model (eqns/img19, lrn/img24).
pub const BETA_STAR_0: f64 = 0.09;
/// `gamma` of the standard model (eqns/img20).
pub const GAMMA: f64 = 13.0 / 25.0;
/// `C_lim` (eqns/img21).
pub const C_LIM: f64 = 7.0 / 8.0;
/// `beta_0` (eqns/img23).
pub const BETA_0: f64 = 0.0708;
/// `R_beta` (lrn/img18).
pub const R_BETA: f64 = 8.0;
/// `R_k` (lrn/img19).
pub const R_K: f64 = 6.0;
/// `R_w` (lrn/img20).
pub const R_W: f64 = 2.61;
/// `alpha_0` (lrn/img21).
pub const ALPHA_0: f64 = 1.0 / 9.0;
/// `alpha*_0 = beta_0/3` (lrn/img22).
pub const ALPHA_STAR_0: f64 = BETA_0 / 3.0;

/// `alpha* = (alpha*_0 + Re_T/R_k)/(1 + Re_T/R_k)` (lrn/img17).
pub fn lrn_alpha_star(re_t: f64) -> f64 {
    (ALPHA_STAR_0 + re_t / R_K) / (1.0 + re_t / R_K)
}

/// `beta* = 0.09 (100 beta_0/27 + (Re_T/R_beta)^4)/(1 + (Re_T/R_beta)^4)` (lrn/img3).
pub fn lrn_beta_star(re_t: f64) -> f64 {
    let x4 = (re_t / R_BETA).powi(4);
    BETA_STAR_0 * (100.0 * BETA_0 / 27.0 + x4) / (1.0 + x4)
}

/// `gamma = 13/25 (alpha_0 + Re_T/R_w)/(1 + Re_T/R_w) / alpha*` (lrn/img5).
pub fn lrn_gamma(re_t: f64) -> f64 {
    GAMMA * (ALPHA_0 + re_t / R_W) / (1.0 + re_t / R_W) / lrn_alpha_star(re_t)
}

/// `(alpha*, beta*, gamma, beta_lim)` of a cell state.
fn closure(low_re: bool, k: f64, w: f64, nu: f64) -> (f64, f64, f64, f64) {
    if low_re {
        let re_t = k / (nu * w);
        let a = lrn_alpha_star(re_t);
        (a, lrn_beta_star(re_t), lrn_gamma(re_t), BETA_STAR_0 / a)
    } else {
        (1.0, BETA_STAR_0, GAMMA, BETA_STAR_0)
    }
}

/// Wall value of omega, `10 * 6 nu/(beta_0 y^2)` with `y` the first-cell centre distance (ADR 1126 D3).
pub fn wall_omega(nu: f64, y: f64) -> f64 {
    10.0 * 6.0 * nu / (BETA_0 * y * y)
}

/// `(2 Sb_ij Sb_ij, chi)` of cell `c` from `gr[i][c][j] = du_i/dx_j`: the trace-free strain and the Pope invariant without
/// its `(beta* w)^3` (eqns/img9, img25 to img27).
fn strain_and_pope(gr: &[Vec<[f64; 3]>], c: usize) -> (f64, f64) {
    let g = |i: usize, j: usize| gr[i][c][j];
    let div = g(0, 0) + g(1, 1) + g(2, 2);
    let s = |i: usize, j: usize| 0.5 * (g(i, j) + g(j, i));
    let om = |i: usize, j: usize| 0.5 * (g(i, j) - g(j, i));
    let mut s2 = 0.0;
    let mut pope = 0.0;
    for i in 0..3 {
        for j in 0..3 {
            let sb = s(i, j) - if i == j { div / 3.0 } else { 0.0 };
            s2 += sb * sb;
            for k in 0..3 {
                let sh = s(k, i) - if k == i { 0.5 * div } else { 0.0 };
                pope += om(i, j) * om(j, k) * sh;
            }
        }
    }
    (2.0 * s2, pope)
}

struct WilcoxTime {
    scheme: TimeScheme,
    dt: f64,
    k: History,
    w: History,
}

/// Wilcox (2006) k-omega model state (steady; transient after [`KOmegaWilcox::begin_step`]).
pub struct KOmegaWilcox {
    /// Geometry.
    pub geom: Arc<FvGeometry>,
    /// Turbulent kinetic energy.
    pub k: ScalarField,
    /// Specific dissipation rate.
    pub omega: ScalarField,
    /// Laminar kinematic viscosity.
    pub nu: f64,
    /// Eddy viscosity of every cell.
    pub nut: Vec<f64>,
    /// Low-Reynolds-number damping (Wilcox2006-LRN) on; `false` (default) is the standard Wilcox2006.
    pub low_re: bool,
    /// Convection scheme of k and omega.
    pub convection: ConvScheme,
    /// Implicit under-relaxation of k and omega (steady sweeps).
    pub relax_turb: f64,
    /// Under-relaxation of the eddy viscosity (steady sweeps).
    pub relax_nut: f64,
    /// Linear solver controls.
    pub solver: SolveControl,
    /// Gradient options of the diffusion term (ADR 0204); `None` the plain Laplacian.
    pub gradient: Option<GradientOptions>,
    /// The diffusion has its part on slanted cells with every convection scheme, not only with those that need a gradient (F-1746,
    /// ADR 1802); `false` from `new`.
    pub slanted_diffusion: bool,
    wall_dist: Vec<f64>,
    wall_faces: Vec<usize>,
    y_plus: Vec<f64>,
    started: bool,
    time: Option<WilcoxTime>,
}

impl KOmegaWilcox {
    /// New model with uniform initial `k` and `omega`; `walls` are the wall patch names (may be empty).
    pub fn new(geom: Arc<FvGeometry>, nu: f64, walls: &[&str], k0: f64, omega0: f64) -> Result<Self> {
        let n = geom.n_cells();
        let wall_dist = if walls.is_empty() {
            vec![f64::INFINITY; n]
        } else {
            wall_distance(&geom.mesh, walls)?
        };
        let wall_faces = patch_faces(&geom, walls);
        let mut k = ScalarField::uniform("k", &geom, k0);
        let mut omega = ScalarField::uniform("omega", &geom, omega0);
        for name in walls {
            if let Some(patch) = geom.mesh.patch(name) {
                let vals: Vec<[f64; 3]> = patch
                    .faces()
                    .map(|f| [wall_omega(nu, geom.dn[f - geom.n_internal]), 0.0, 0.0])
                    .collect();
                omega.set_bc(
                    &geom,
                    name,
                    Box::new(rcfd_fv::bc::FixedValue(rcfd_fv::bc::Profile::PerFace(vals))),
                )?;
                k.set_bc(&geom, name, Box::new(rcfd_fv::bc::FixedValue::scalar(0.0)))?;
            }
        }
        Ok(KOmegaWilcox {
            k,
            omega,
            nu,
            nut: vec![k0 / omega0; n],
            low_re: false,
            convection: ConvScheme::Upwind,
            relax_turb: 0.7,
            relax_nut: 0.5,
            solver: SolveControl {
                tol_abs: 1e-14,
                tol_rel: 1e-6,
                max_iter: 500,
            },
            gradient: None,
            slanted_diffusion: false,
            y_plus: vec![0.0; wall_faces.len()],
            wall_dist,
            wall_faces,
            geom,
            started: false,
            time: None,
        })
    }

    /// The state for a restart file (F-1314, ADR 1383 D1).
    pub fn restart_state(&self) -> RestartState {
        let mut out = vec![
            ("k".to_string(), self.k.values.clone()),
            ("omega".to_string(), self.omega.values.clone()),
            ("nut".to_string(), self.nut.clone()),
            ("started".to_string(), vec![f64::from(u8::from(self.started))]),
        ];
        restart::put(&mut out, "y_plus", self.y_plus.clone());
        if let Some(t) = &self.time {
            restart::put_levels(&mut out, t.dt, ["k", "omega"], [&t.k, &t.w]);
        }
        out
    }

    /// Take the state of [`KOmegaWilcox::restart_state`]; an error changes nothing.
    pub fn restore_state(&mut self, state: &[(String, Vec<f64>)]) -> std::result::Result<(), String> {
        let (r, n) = (Reader(state), self.nut.len());
        let (k, second, nut) = (r.array("k", n)?, r.array("omega", n)?, r.array("nut", n)?);
        let started = r.flag("started")?;
        let y_plus = r.array("y_plus", self.y_plus.len())?;
        let time = r.levels(["k", "omega"], n)?;
        self.k.values = k;
        self.omega.values = second;
        self.nut = nut;
        self.started = started;
        self.y_plus = y_plus;
        self.time = time.map(|l| {
            let [k, w] = l.fields;
            WilcoxTime {
                scheme: Levels::SCHEME,
                dt: l.dt,
                k,
                w,
            }
        });
        Ok(())
    }

    /// Start a transient step of size `dt` (as `KOmegaSst::begin_step`, ADR 0199 D1): the time derivative replaces the
    /// relaxation and the eddy viscosity is not relaxed.
    pub fn begin_step(&mut self, dt: f64, scheme: TimeScheme) {
        match &mut self.time {
            None => {
                self.time = Some(WilcoxTime {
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

    /// Wall distance of every cell centre (infinite without walls).
    pub fn wall_distance(&self) -> &[f64] {
        &self.wall_dist
    }

    /// Wall faces (global indices).
    pub fn wall_faces(&self) -> &[usize] {
        &self.wall_faces
    }

    /// Laminar `y+` of every wall face from the last sweep.
    pub fn y_plus(&self) -> &[f64] {
        &self.y_plus
    }

    /// Effective face viscosity `nu + nu_t` for the momentum equation.
    pub fn nu_face(&self) -> Vec<f64> {
        effective_viscosity(&self.geom, self.nu, &self.nut, &[])
    }

    /// `nu_t = alpha* k / w^` with `w^ = max(w, C_lim sqrt(s2 / beta_lim))`, `s2 = 2 Sb_ij Sb_ij`.
    pub fn eddy_viscosity(&self, k: f64, w: f64, s2: f64) -> f64 {
        let (a, _, _, beta_lim) = closure(self.low_re, k, w, self.nu);
        a * k / w.max(C_LIM * (s2 / beta_lim).sqrt())
    }

    fn transport(&self, fld: &ScalarField, phi: &[f64], gamma_f: &[f64]) -> rcfd_fv::FvMatrix {
        let g = &self.geom;
        let cells = fld.values.clone();
        let bc = fld.boundary_coeffs(g);
        let bvals = fld.boundary_values(g);
        let grad = self
            .convection
            .needs_gradient()
            .then(|| least_squares(g, &cells, &bvals));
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
        if self.slanted_diffusion && grad.is_none() {
            let part = crate::slanted::part(g, gamma_f, &bc, &cells, &bvals, self.gradient);
            crate::slanted::add_bounded(&mut m, &part, &cells);
        }
        m
    }

    /// One sweep: solve k and omega on the flux `phi`, then update `nut`. Returns the largest relative change of `nut`.
    pub fn update(&mut self, u: &VectorField, phi: &[f64]) -> f64 {
        let g = self.geom.clone();
        let n = g.n_cells();
        let nu = self.nu;
        let vol = g.mesh.cell_volumes().to_vec();
        let gr = velocity_gradient(&g, u);
        let kv = self.k.values.clone();
        let wv = self.omega.values.clone();
        let sp: Vec<(f64, f64)> = (0..n).map(|c| strain_and_pope(&gr, c)).collect();
        let cl: Vec<(f64, f64, f64, f64)> = (0..n).map(|c| closure(self.low_re, kv[c], wv[c], nu)).collect();
        let nut_now: Vec<f64> = (0..n).map(|c| self.eddy_viscosity(kv[c], wv[c], sp[c].0)).collect();

        let gk = green_gauss(&g, &kv, &self.k.boundary_values(&g), 0);
        let gw = green_gauss(&g, &wv, &self.omega.boundary_values(&g), 0);
        let dif = |sigma: f64| -> Vec<f64> {
            let a: Vec<f64> = (0..n).map(|c| sigma * cl[c].0 * kv[c] / wv[c]).collect();
            effective_viscosity(&g, nu, &a, &[])
        };

        // ---- k
        let mut mk = self.transport(&self.k, phi, &dif(SIGMA_K));
        for c in 0..n {
            mk.b[c] += nut_now[c] * sp[c].0 * vol[c];
            mk.a.diag[c] += cl[c].1 * wv[c] * vol[c];
        }
        match &self.time {
            Some(t) => mk = add_ddt(t.scheme, mk, &vol, t.dt, &t.k),
            None => mk.relax(self.relax_turb, &kv),
        }
        let mut knew = kv.clone();
        mk.solve(&mut knew, &self.solver);
        knew.iter_mut().for_each(|x| *x = x.max(1e-30));
        self.k.values = knew;

        // ---- omega
        let mut mw = self.transport(&self.omega, phi, &dif(SIGMA_W));
        for c in 0..n {
            let (a, bstar, gamma, _) = cl[c];
            let w = wv[c];
            // gamma (w/k) P with P = (a* k/w^) S^2, written without the division by k
            let what = w.max(C_LIM * (sp[c].0 / cl[c].3).sqrt());
            mw.b[c] += gamma * a * w / what * sp[c].0 * vol[c];
            let chi = (sp[c].1 / (bstar * w).powi(3)).abs();
            let beta = BETA_0 * (1.0 + 85.0 * chi) / (1.0 + 100.0 * chi);
            mw.a.diag[c] += beta * w * vol[c];
            let gkw = vec3::dot(gk[c], gw[c]);
            if gkw > 0.0 {
                mw.b[c] += 0.125 / w * gkw * vol[c];
            }
        }
        match &self.time {
            Some(t) => mw = add_ddt(t.scheme, mw, &vol, t.dt, &t.w),
            None => mw.relax(self.relax_turb, &wv),
        }
        let mut wnew = wv.clone();
        mw.solve(&mut wnew, &self.solver);
        wnew.iter_mut().for_each(|x| *x = x.max(1e-30));
        self.omega.values = wnew;

        // ---- eddy viscosity (a transient sweep takes the new value, ADR 0199 D1)
        let alpha = if self.started && self.time.is_none() {
            self.relax_nut
        } else {
            1.0
        };
        let mut change: f64 = 0.0;
        for c in 0..n {
            let new = self.eddy_viscosity(self.k.values[c], self.omega.values[c], sp[c].0);
            let upd = alpha * new + (1.0 - alpha) * self.nut[c];
            change = change.max((upd - self.nut[c]).abs() / (self.nut[c] + nu));
            self.nut[c] = upd;
        }
        self.started = true;

        // ---- laminar wall y+ (no wall law)
        let ub = u.boundary_values(&g);
        let own = g.mesh.owner();
        self.y_plus = self
            .wall_faces
            .iter()
            .map(|&f| {
                let y = g.dn[f - g.n_internal];
                let nrm = g.normal(f);
                let v = vec3::sub(u.values[own[f]], ub[f - g.n_internal]);
                let ut = vec3::norm(vec3::sub(v, vec3::scale(nrm, vec3::dot(v, nrm))));
                (nu * ut / y).sqrt() * y / nu
            })
            .collect();
        change
    }
}

/// The page's constants as fixed coefficients of the settings tree.
const COEFFICIENTS: [(&str, f64, &str); 6] = [
    ("sigma_k", SIGMA_K, "diffusion constant of k"),
    ("sigma_w", SIGMA_W, "diffusion constant of omega"),
    (
        "beta_star",
        BETA_STAR_0,
        "k destruction constant beta* (beta*_0 of the low-Re form)",
    ),
    ("beta_0", BETA_0, "omega destruction constant beta_0"),
    ("gamma", GAMMA, "omega production constant 13/25"),
    ("c_lim", C_LIM, "stress limiter constant 7/8"),
];

/// [`KOmegaWilcox`] behind the interface, registered as `k_omega_wilcox` (ADR 1126 D4).
pub struct WilcoxModel {
    /// The model.
    pub m: KOmegaWilcox,
}

impl WilcoxModel {
    /// Build from a context; `omega0` must be positive.
    pub fn new(ctx: &ModelContext) -> Result<Self> {
        if ctx.omega0.is_nan() || ctx.omega0 <= 0.0 {
            return Err(Error::InvalidValue {
                path: "turbulence.omega_initial".into(),
                reason: format!("k_omega_wilcox needs a positive initial omega, got {}", ctx.omega0),
            });
        }
        let walls: Vec<&str> = ctx.walls.iter().map(String::as_str).collect();
        let mut m = KOmegaWilcox::new(ctx.geom.clone(), ctx.nu, &walls, ctx.k0, ctx.omega0)?;
        m.relax_turb = ctx.relax_turb;
        m.relax_nut = ctx.relax_nut;
        m.convection = ctx.convection;
        Ok(WilcoxModel { m })
    }
}

impl TurbulenceModel for WilcoxModel {
    fn restart_state(&self) -> Option<RestartState> {
        Some(self.m.restart_state())
    }
    fn restore_state(&mut self, state: &[(String, Vec<f64>)]) -> std::result::Result<(), String> {
        self.m.restore_state(state)
    }
    fn key(&self) -> &str {
        "k_omega_wilcox"
    }
    fn update(&mut self, u: &VectorField, phi: &[f64]) -> f64 {
        self.m.update(u, phi)
    }
    fn nu_face(&self) -> Vec<f64> {
        self.m.nu_face()
    }
    fn nut(&self) -> &[f64] {
        &self.m.nut
    }
    fn wall_distance(&self) -> &[f64] {
        self.m.wall_distance()
    }
    fn scalars(&self) -> Vec<(&'static str, &ScalarField)> {
        vec![("k", &self.m.k), ("omega", &self.m.omega)]
    }
    fn scalar_mut(&mut self, name: &str) -> Option<&mut ScalarField> {
        match name {
            "k" => Some(&mut self.m.k),
            "omega" => Some(&mut self.m.omega),
            _ => None,
        }
    }
    fn y_plus_faces(&self) -> Vec<f64> {
        self.m.y_plus().to_vec()
    }
    fn wall_faces(&self) -> Vec<usize> {
        self.m.wall_faces().to_vec()
    }
    fn coefficients(&self) -> Vec<CoefficientInfo> {
        COEFFICIENTS
            .iter()
            .map(|&(name, v, doc)| CoefficientInfo {
                name,
                value: v,
                default: v,
                min: 0.0,
                max: 100.0,
                doc,
            })
            .collect()
    }
    fn set_coefficient(&mut self, name: &str, value: f64) -> std::result::Result<(), String> {
        let c = COEFFICIENTS
            .iter()
            .find(|c| c.0 == name)
            .ok_or_else(|| format!("unknown coefficient '{name}'"))?;
        if value == c.1 {
            Ok(())
        } else {
            Err(format!(
                "the Wilcox k-omega coefficients are fixed at their published (NASA TMR) values; {name} = {value} differs from {}",
                c.1
            ))
        }
    }
    fn initialize_from_nut(&mut self, nut: &[f64]) {
        for (c, &v) in nut.iter().enumerate() {
            self.m.omega.values[c] = (self.m.k.values[c].max(1e-12) / v.max(1e-30)).max(1e-10);
        }
        self.m.nut = nut.to_vec();
    }
    fn begin_step(&mut self, dt: f64) {
        self.m.begin_step(dt, TimeScheme::ImplicitEuler)
    }
    fn begin_time_step(&mut self, dt: f64, scheme: TimeScheme) {
        self.m.begin_step(dt, scheme)
    }
    fn set_gradient_options(&mut self, opts: Option<GradientOptions>) -> std::result::Result<(), String> {
        self.m.gradient = opts;
        Ok(())
    }
    /// `low_re` = `on` | `off` (ADR 1126 D2).
    fn set_option(&mut self, name: &str, value: &str) -> std::result::Result<(), String> {
        match (name, value) {
            ("slanted_diffusion", v) => self.m.slanted_diffusion = crate::slanted::mode(v)?,
            ("low_re", "on") => self.m.low_re = true,
            ("low_re", "off") => self.m.low_re = false,
            ("low_re", v) => return Err(format!("low_re = '{v}': use on or off")),
            _ => return Err(format!("the model 'k_omega_wilcox' has no option '{name}'")),
        }
        Ok(())
    }
}
