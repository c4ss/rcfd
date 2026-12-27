//! k-omega SST (Menter 2003) for a gas whose density varies, on density-weighted averages (F-1503, ADR 1646).
//!
//! `m` is the mass flux, `D = div u`, `d_t(rho q) + div(m q)` is written below as `rho Dq`:
//!
//! ```text
//! rho Dk     = P - 2/3 rho k D - beta* rho k omega + div((mu + sigma_k mu_t) grad k)
//! rho Domega = gamma rho P/mu_t - 2/3 rho omega D - beta rho omega^2 + div((mu + sigma_w mu_t) grad omega) + rho (1 - F1) CD
//! P = min(mu_t S*^2, 10 beta* rho k omega),  S*^2 = 2 S_ij S_ij - 2/3 D^2,  mu_t = rho a1 k / max(a1 omega, S* F2)
//! ```
//!
//! The averaged equations, the stress and the turbulent Prandtl number are those of the NASA Turbulence Modeling Resource,
//! "Implementing Turbulence Models into the Compressible RANS Equations"
//! (<https://tmbwg.github.io/turbmodels/implementrans.html>); the model's constants and functions are those of [`super`].
//!
//! * The strain is the deviatoric one: an even compression shears nothing and makes no turbulence through `P`.
//! * `D` is the balance of the volume fluxes `m_f/rho_f` of a cell, so that it vanishes in a converged constant-density flow.
//! * The omega equation takes the whole dilatation term (coefficient 1, not gamma): an eddy squeezed evenly keeps its angular
//!   momentum, so `k ~ rho^(2/3)` and `omega ~ rho^(2/3)` (derived in ADR 1646, section "Equations").
//!
//! The walls are not treated here: every boundary face takes the value of its field's condition.

use super::{
    blend_constant, blend_f1, blend_f2, cross_diffusion, cross_diffusion_split, limited_production, strain_magnitude,
    A1, BETA, BETA_STAR, GAMMA, SIGMA_K, SIGMA_W,
};
use crate::eddy::effective_viscosity;
use crate::kepsilon::velocity_gradient;
use rcfd_core::{Error, Result};
use rcfd_fv::convection::{convection, ConvScheme};
use rcfd_fv::ddt::{History, TimeScheme};
use rcfd_fv::diffusion::laplacian;
use rcfd_fv::gradient::{green_gauss, least_squares};
use rcfd_fv::pressure::divergence;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use std::sync::Arc;

/// The state of the gas a sweep works on. Face arrays run over all faces, fluxes are positive out of the owner.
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

/// Time levels of the step in progress.
#[derive(Clone)]
struct Levels {
    scheme: TimeScheme,
    dt: f64,
    rho: History,
    q: History,
}

/// A quantity per unit mass that the mass flux carries: k, omega, a mass fraction, a temperature.
#[derive(Clone)]
pub struct CarriedScalar {
    /// The field with its boundary conditions.
    pub field: ScalarField,
    /// Convection scheme.
    pub convection: ConvScheme,
    /// Implicit under-relaxation of a steady sweep.
    pub relax: f64,
    /// Linear solver controls.
    pub solver: SolveControl,
    /// A given source per volume of every cell, for manufactured solutions; `None` adds nothing.
    pub source: Option<Vec<f64>>,
    levels: Option<Levels>,
}

impl CarriedScalar {
    /// The scalar with upwind convection, under-relaxation 0.7 and the linear solver controls of [`super::KOmegaSst`].
    pub fn new(field: ScalarField) -> Self {
        CarriedScalar {
            field,
            convection: ConvScheme::Upwind,
            relax: 0.7,
            solver: SolveControl {
                tol_abs: 1e-14,
                tol_rel: 1e-6,
                max_iter: 500,
            },
            source: None,
            levels: None,
        }
    }

    /// Start a time step of size `dt`; `rho` is the density at its start. The sweeps until the next call belong to this step
    /// and are not under-relaxed. The first step of `Bdf2` is one of implicit Euler; other schemes than these two are an error.
    pub fn begin_step(&mut self, dt: f64, scheme: TimeScheme, rho: &[f64]) -> Result<()> {
        if !matches!(scheme, TimeScheme::ImplicitEuler | TimeScheme::Bdf2) {
            return Err(Error::InvalidValue {
                path: "solver.time_scheme".into(),
                reason: format!("{scheme:?} is not available with a variable density: use euler or bdf2"),
            });
        }
        match &mut self.levels {
            None => {
                self.levels = Some(Levels {
                    scheme,
                    dt,
                    rho: History::new(rho.to_vec()),
                    q: History::new(self.field.values.clone()),
                })
            }
            Some(l) => {
                l.rho.push(rho.to_vec(), l.dt);
                l.q.push(self.field.values.clone(), l.dt);
                (l.scheme, l.dt) = (scheme, dt);
            }
        }
        Ok(())
    }

    /// One sweep of `rho Dq = div(gamma grad q) + gain - loss q` with the face diffusivity `gamma` and `gain` and `loss` per
    /// volume; the result is kept above `floor`. Continuity is taken out of the equation, so that a uniform field stays
    /// uniform on any mass flux. Returns the largest change over the largest value.
    pub fn sweep(
        &mut self,
        g: &FvGeometry,
        mass_flux: &[f64],
        gamma: &[f64],
        gain: impl Fn(usize) -> f64,
        loss: impl Fn(usize) -> f64,
        floor: f64,
    ) -> f64 {
        let old = self.field.values.clone();
        let vol = g.mesh.cell_volumes();
        let bc = self.field.boundary_coeffs(g);
        let grad = self
            .convection
            .needs_gradient()
            .then(|| least_squares(g, &old, &self.field.boundary_values(g)));
        let mut m = convection(g, mass_flux, &old, &bc, self.convection, grad.as_deref());
        m.add(&laplacian(g, gamma, &bc, grad.as_deref()));
        let div = divergence(g, mass_flux);
        for c in 0..old.len() {
            m.a.diag[c] += loss(c) * vol[c] - div[c];
            m.b[c] += gain(c) * vol[c];
        }
        if let Some(s) = &self.source {
            for (b, (s, v)) in m.b.iter_mut().zip(s.iter().zip(vol)) {
                *b += s * v;
            }
        }
        match &self.levels {
            // d_t(rho q) - q d_t(rho) in the differences of the scheme, as in `rcfd_fv::varden` (ADR 0009)
            Some(l) => {
                let second = match (l.scheme, &l.rho.older, &l.q.older, l.q.dt_old) {
                    (TimeScheme::Bdf2, Some(r2), Some(q2), Some(dt_old)) => Some((r2, q2, l.dt / dt_old)),
                    _ => None,
                };
                let c1 = second.as_ref().map_or(1.0, |s| 1.0 + s.2) / l.dt;
                for c in 0..old.len() {
                    let a = vol[c] * c1 * l.rho.old[c];
                    m.a.diag[c] += a;
                    m.b[c] += a * l.q.old[c];
                    if let Some((r2, q2, r)) = &second {
                        let a = vol[c] * r * r / ((1.0 + r) * l.dt) * r2[c];
                        m.a.diag[c] -= a;
                        m.b[c] -= a * q2[c];
                    }
                }
            }
            None => m.relax(self.relax, &old),
        }
        m.solve(&mut self.field.values, &self.solver);
        let (mut change, mut largest): (f64, f64) = (0.0, 1e-300);
        for (new, old) in self.field.values.iter_mut().zip(&old) {
            *new = new.max(floor);
            change = change.max((*new - old).abs());
            largest = largest.max(new.abs());
        }
        change / largest
    }
}

/// k-omega SST with a variable density: steady, or transient after [`VarDensitySst::begin_step`].
#[derive(Clone)]
pub struct VarDensitySst {
    /// Geometry.
    pub geom: Arc<FvGeometry>,
    /// Turbulent kinetic energy (m^2/s^2).
    pub k: CarriedScalar,
    /// Specific dissipation rate (1/s).
    pub omega: CarriedScalar,
    /// Dynamic eddy viscosity of the cells (Pa s), under-relaxed in steady runs.
    pub mu_t: Vec<f64>,
    /// Explicit under-relaxation of the eddy viscosity of a steady run.
    pub relax_mu_t: f64,
    /// Whether the strain makes turbulence (`P`). Off only in the checks B1 to B3 of ADR 1646, whose closed form has none.
    pub shear_production: bool,
    wall_dist: Vec<f64>,
    f1: Vec<f64>,
    started: bool,
}

impl VarDensitySst {
    /// New model with uniform `k0` and `omega0`; `wall_dist` is the wall distance of the cells, infinite without a wall.
    pub fn new(geom: Arc<FvGeometry>, wall_dist: Vec<f64>, k0: f64, omega0: f64) -> Result<Self> {
        let n = geom.n_cells();
        if wall_dist.len() != n || !(k0 > 0.0 && omega0 > 0.0) {
            return Err(Error::InvalidValue {
                path: "turbulence".into(),
                reason: format!("need {n} wall distances and positive k and omega"),
            });
        }
        Ok(VarDensitySst {
            k: CarriedScalar::new(ScalarField::uniform("k", &geom, k0)),
            omega: CarriedScalar::new(ScalarField::uniform("omega", &geom, omega0)),
            mu_t: vec![0.0; n],
            relax_mu_t: 0.5,
            shear_production: true,
            wall_dist,
            f1: vec![1.0; n],
            started: false,
            geom,
        })
    }

    /// Start a time step ([`CarriedScalar::begin_step`]); its sweeps take the new eddy viscosity without under-relaxation.
    pub fn begin_step(&mut self, dt: f64, scheme: TimeScheme, rho: &[f64]) -> Result<()> {
        self.k.begin_step(dt, scheme, rho)?;
        self.omega.begin_step(dt, scheme, rho)
    }

    /// Blending function `F1` of the last sweep.
    pub fn f1(&self) -> &[f64] {
        &self.f1
    }

    /// Face diffusivity `mu_face/laminar + mu_t/turbulent` of a carried scalar with these Prandtl or Schmidt numbers.
    pub fn scalar_diffusivity(&self, mu_face: &[f64], laminar: f64, turbulent: f64) -> Vec<f64> {
        let mut out = effective_viscosity(&self.geom, 0.0, &self.mu_t, &[]);
        for (o, mu) in out.iter_mut().zip(mu_face) {
            *o = *o / turbulent + mu / laminar;
        }
        out
    }

    /// One sweep of k and omega on the given state, then the new eddy viscosity. Returns the largest of the three changes, each
    /// over the largest value of its field (the eddy viscosity over that of `mu + mu_t`).
    pub fn update(&mut self, gas: &GasState) -> f64 {
        let g = self.geom.clone();
        let n = g.n_cells();
        let vol = g.mesh.cell_volumes();
        let (kv, wv) = (self.k.field.values.clone(), self.omega.field.values.clone());

        // rate of volume change, and the magnitude of the deviatoric strain
        let volume_flux: Vec<f64> = gas.mass_flux.iter().zip(gas.rho_face).map(|(m, r)| m / r).collect();
        let dil: Vec<f64> = divergence(&g, &volume_flux)
            .iter()
            .zip(vol)
            .map(|(d, v)| d / v)
            .collect();
        let gr = velocity_gradient(&g, gas.u);
        let strain: Vec<f64> = (0..n)
            .map(|c| {
                (strain_magnitude(&gr, c).powi(2) - 2.0 / 3.0 * dil[c] * dil[c])
                    .max(0.0)
                    .sqrt()
            })
            .collect();

        let gk = green_gauss(&g, &kv, &self.k.field.boundary_values(&g), 0);
        let gw = green_gauss(&g, &wv, &self.omega.field.boundary_values(&g), 0);
        let cd: Vec<f64> = (0..n).map(|c| cross_diffusion(gk[c], gw[c], wv[c])).collect();
        let nu = |c: usize| gas.mu[c] / gas.rho[c];
        for c in 0..n {
            self.f1[c] = blend_f1(kv[c], wv[c], self.wall_dist[c], nu(c), cd[c]);
        }
        let f1 = &self.f1;
        let f2: Vec<f64> = (0..n)
            .map(|c| blend_f2(kv[c], wv[c], self.wall_dist[c], nu(c)))
            .collect();
        // kinematic eddy viscosity from the local state
        let nut = |k: f64, w: f64, c: usize| A1 * k / (A1 * w).max(strain[c] * f2[c]);
        let nut_now: Vec<f64> = (0..n).map(|c| nut(kv[c], wv[c], c)).collect();
        let production: Vec<f64> = (0..n)
            .map(|c| {
                if self.shear_production {
                    limited_production(nut_now[c] * strain[c] * strain[c], kv[c], wv[c])
                } else {
                    0.0
                }
            })
            .collect();
        let diffusivity = |sigma: [f64; 2]| {
            let cells: Vec<f64> = (0..n)
                .map(|c| blend_constant(f1[c], sigma) * gas.rho[c] * nut_now[c])
                .collect();
            let mut face = effective_viscosity(&g, 0.0, &cells, &[]);
            face.iter_mut().zip(gas.mu_face).for_each(|(f, mu)| *f += mu);
            face
        };
        // the dilatation term `-2/3 rho q D` of both equations: a gain in compression, an implicit loss in expansion
        let squeeze = |c: usize| 2.0 / 3.0 * (-dil[c]).max(0.0);
        let stretch = |c: usize| 2.0 / 3.0 * dil[c].max(0.0);

        let dk = self.k.sweep(
            &g,
            gas.mass_flux,
            &diffusivity(SIGMA_K),
            |c| gas.rho[c] * (production[c] + squeeze(c) * kv[c]),
            |c| gas.rho[c] * (BETA_STAR * wv[c] + stretch(c)),
            1e-12,
        );
        let cross: Vec<(f64, f64)> = (0..n)
            .map(|c| cross_diffusion_split((1.0 - f1[c]) * cd[c], wv[c]))
            .collect();
        let dw = self.omega.sweep(
            &g,
            gas.mass_flux,
            &diffusivity(SIGMA_W),
            |c| {
                let made = blend_constant(f1[c], GAMMA) * production[c] / nut_now[c].max(1e-30);
                gas.rho[c] * (made + squeeze(c) * wv[c] + cross[c].0)
            },
            |c| gas.rho[c] * (blend_constant(f1[c], BETA) * wv[c] + stretch(c) + cross[c].1),
            1e-10,
        );

        // under-relaxed only between the sweeps of a steady run
        let alpha = if self.started && self.k.levels.is_none() {
            self.relax_mu_t
        } else {
            1.0
        };
        self.started = true;
        let (mut change, mut largest): (f64, f64) = (0.0, 1e-300);
        for c in 0..n {
            let new = nut(self.k.field.values[c], self.omega.field.values[c], c).min(1e5 * nu(c)) * gas.rho[c];
            let step = alpha * (new - self.mu_t[c]);
            self.mu_t[c] += step;
            change = change.max(step.abs());
            largest = largest.max(self.mu_t[c] + gas.mu[c]);
        }
        dk.max(dw).max(change / largest)
    }
}
