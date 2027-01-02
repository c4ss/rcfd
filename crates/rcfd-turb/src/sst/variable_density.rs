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
//! The walls of [`VarDensitySst::with_walls`] have the automatic treatment of [`super`] with the density and viscosity of the
//! wall face, and for heat and mass fractions the law [`SpaldingLaw::t_plus`]. Without them every boundary face takes the value
//! of its field's condition.

use super::{
    blend_constant, blend_f1, blend_f2, cross_diffusion, cross_diffusion_split, limited_production, strain_magnitude,
    wall_omega, A1, BETA, BETA_STAR, GAMMA, SIGMA_K, SIGMA_W,
};
use crate::eddy::{effective_viscosity, patch_faces};
use crate::kepsilon::velocity_gradient;
use crate::wall::{wall_distance, SpaldingLaw};
use rcfd_core::{vec3, Error, Result};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::{convection, ConvScheme};
use rcfd_fv::ddt::{History, TimeScheme};
use rcfd_fv::diffusion::laplacian;
use rcfd_fv::gradient::{green_gauss, least_squares, point_neighbour_gradient};
use rcfd_fv::pressure::divergence;
use rcfd_fv::seam::Seam;
use rcfd_fv::varden::EddyClosure;
pub use rcfd_fv::varden::GasState;
use rcfd_fv::{FvGeometry, ScalarField};
use rcfd_linalg::vecops::map_costly;
use rcfd_linalg::SolveControl;
use std::sync::Arc;

/// A cell value between the cells at the inner faces and the joined ends, that of the cell at the other faces.
fn on_faces(geom: &FvGeometry, seam: Option<&Seam>, cells: &[f64]) -> Vec<f64> {
    let mut out = effective_viscosity(geom, 0.0, cells, &[]);
    if let Some(seam) = seam {
        seam.mean(cells, 0, &mut out);
    }
    out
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
    /// Cells held at a value in place of their equation (omega beside a wall).
    pub held: Vec<(usize, f64)>,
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
            held: Vec::new(),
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
        // the joined ends of a piece (ADR 1887); turned pairs keep the plain condition
        let seam = Seam::of(g).ok().flatten();
        let least_squares = |g: &FvGeometry, cells: &[f64], bvals: &[f64]| match &seam {
            Some(seam) => seam.gradient(g, cells, bvals),
            None => least_squares(g, cells, bvals),
        };
        let bc = self.field.boundary_coeffs(g);
        let bvals = self.field.boundary_values(g);
        let grad = (self.convection.needs_gradient()).then(|| least_squares(g, &old, &bvals));
        // ADR 1886: the convection's gradient over the point neighbours
        let wide = point_neighbour_gradient(g, self.convection, &old, &bvals, &[]);
        let wide = wide.as_deref().or(grad.as_deref());
        let mut m = convection(g, mass_flux, &old, &bc, self.convection, wide);
        m.add(&laplacian(g, gamma, &bc, grad.as_deref()));
        if let Some(seam) = &seam {
            seam.add_explicit(&mut m.b, mass_flux, gamma, &old, self.convection, wide, grad.as_deref());
        }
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
        for &(c, v) in &self.held {
            let big = 1e8 * m.a.diag[c].abs().max(1e-30);
            m.a.diag[c] = big;
            m.b[c] = big * v;
        }
        match &seam {
            Some(seam) => seam.solve(&m, &seam.links(mass_flux, gamma), &mut self.field.values, &self.solver),
            None => m.solve(&mut self.field.values, &self.solver),
        };
        let (mut change, mut largest): (f64, f64) = (0.0, 1e-300);
        for (new, old) in self.field.values.iter_mut().zip(&old) {
            *new = new.max(floor);
            change = change.max((*new - old).abs());
            largest = largest.max(new.abs());
        }
        change / largest
    }
}

/// A wall face and what the law of the wall gave there in the last sweep.
#[derive(Clone, Copy)]
struct WallFace {
    face: usize,
    /// Laminar dynamic viscosity of the face.
    mu: f64,
    /// Eddy viscosity that gives the wall shear, under-relaxed in steady runs.
    mu_t: f64,
    u_plus: f64,
    y_plus: f64,
}

/// Two distances that differ by less than this part of the smaller one are the same distance (ADR 1810).
const SAME_DISTANCE: f64 = 1e-6;

/// Of every cell with a wall face, `(cell, entries of walls)` of the nearest one and of those equally near.
fn nearest_walls(geom: &FvGeometry, walls: &[WallFace]) -> Vec<(usize, Vec<usize>)> {
    let distance = |i: usize| geom.dn[walls[i].face - geom.n_internal];
    let mut of_cell = std::collections::BTreeMap::<usize, Vec<usize>>::new();
    for (i, w) in walls.iter().enumerate() {
        of_cell.entry(geom.mesh.owner()[w.face]).or_default().push(i);
    }
    for near in of_cell.values_mut() {
        let least = near.iter().map(|&i| distance(i)).fold(f64::INFINITY, f64::min);
        near.retain(|&i| distance(i) <= least * (1.0 + SAME_DISTANCE));
    }
    of_cell.into_iter().collect()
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
    /// Turbulent Prandtl number of the heat flux.
    pub prandtl_t: f64,
    /// Law of the wall.
    pub law: SpaldingLaw,
    /// `y+` of a wall cell above which its omega is held at the blended viscous and logarithmic value.
    pub omega_fix_y_plus: f64,
    /// Whether the omega production of a wall cell stays below `gamma S^2`, as [`super::KOmegaSst::bounded_wall_production`]
    /// (ADR 1616); `true` here (ADR 1646, amendment 10): without it a step with y+ below 5 may never settle.
    pub bounded_wall_production: bool,
    wall_names: Vec<String>,
    walls: Vec<WallFace>,
    /// The entries of `walls` nearest to each cell that has one, `(cell, entries)`; more than one when they are equally near.
    wall_cells: Vec<(usize, Vec<usize>)>,
    wall_dist: Vec<f64>,
    seam: Option<Arc<Seam>>,
    f1: Vec<f64>,
    started: bool,
    /// Which entries of `wall_cells` hold their omega in the time step in progress. The first sweep of the step decides: decided
    /// anew in every sweep, a cell near the limit goes to and fro and the step never settles (ADR 1646, amendment 9).
    holds: Option<Vec<bool>>,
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
            prandtl_t: 0.9,
            law: SpaldingLaw::default(),
            omega_fix_y_plus: 5.0,
            bounded_wall_production: true,
            wall_names: Vec::new(),
            walls: Vec::new(),
            wall_cells: Vec::new(),
            wall_dist,
            seam: Seam::of(&geom).ok().flatten().map(Arc::new),
            f1: vec![1.0; n],
            started: false,
            holds: None,
            geom,
        })
    }

    /// New model with walls on the patches `walls`, treated by the law of the wall.
    pub fn with_walls(geom: Arc<FvGeometry>, walls: &[&str], k0: f64, omega0: f64) -> Result<Self> {
        let mut s = Self::new(geom.clone(), wall_distance(&geom.mesh, walls)?, k0, omega0)?;
        s.wall_names = walls.iter().map(|w| w.to_string()).collect();
        let at_rest = |face| WallFace {
            face,
            mu: 0.0,
            mu_t: 0.0,
            u_plus: 0.0,
            y_plus: 0.0,
        };
        s.walls = patch_faces(&geom, walls).into_iter().map(at_rest).collect();
        s.wall_cells = nearest_walls(&geom, &s.walls);
        Ok(s)
    }

    /// `(face, y+)` of every wall face in the last sweep.
    pub fn y_plus(&self) -> Vec<(usize, f64)> {
        self.walls.iter().map(|w| (w.face, w.y_plus)).collect()
    }

    /// Friction velocity and speed along the wall `(u_tau, u)` of the owner cell of a wall face, relative to the wall.
    fn friction(&self, gas: &GasState, ub: &[vec3::Vec3], f: usize) -> (f64, f64) {
        let g = &self.geom;
        let n = g.normal(f);
        let v = vec3::sub(gas.u.values[g.mesh.owner()[f]], ub[f - g.n_internal]);
        let speed = vec3::norm(vec3::sub(v, vec3::scale(n, vec3::dot(v, n))));
        let nu = gas.mu_face[f] / gas.rho_face[f];
        (self.law.u_tau(nu, speed, g.dn[f - g.n_internal]), speed)
    }

    /// Start a time step ([`CarriedScalar::begin_step`]); its sweeps take the new eddy viscosity without under-relaxation.
    pub fn begin_step(&mut self, dt: f64, scheme: TimeScheme, rho: &[f64]) -> Result<()> {
        self.holds = None;
        self.k.begin_step(dt, scheme, rho)?;
        self.omega.begin_step(dt, scheme, rho)
    }

    /// Wall distance of the cells.
    pub fn wall_distance(&self) -> &[f64] {
        &self.wall_dist
    }

    /// Blending function `F1` of the last sweep.
    pub fn f1(&self) -> &[f64] {
        &self.f1
    }

    /// Face diffusivity `mu_face/laminar + mu_t/turbulent` of a carried scalar with these Prandtl or Schmidt numbers; on a wall
    /// face the one that returns the flux of the thermal law of the wall.
    pub fn scalar_diffusivity(&self, mu_face: &[f64], laminar: f64, turbulent: f64) -> Vec<f64> {
        let mut out = self.turbulent_part(|_| laminar, turbulent);
        for (o, mu) in out.iter_mut().zip(mu_face) {
            *o += mu / laminar;
        }
        out
    }

    /// What turbulence adds to the diffusivity of a scalar with the laminar number `laminar(face)`.
    fn turbulent_part(&self, laminar: impl Fn(usize) -> f64, turbulent: f64) -> Vec<f64> {
        let mut out = on_faces(&self.geom, self.seam.as_deref(), &self.mu_t);
        out.iter_mut().for_each(|o| *o /= turbulent);
        for w in &self.walls {
            let l = laminar(w.face);
            // flux = rho u_tau dq/T+ = gamma dq/y, so that gamma = mu y+/T+
            out[w.face] = if w.y_plus > 1e-6 {
                (w.mu * (w.y_plus / self.law.t_plus(w.u_plus, l, turbulent) - 1.0 / l)).max(0.0)
            } else {
                0.0
            };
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
        let mut strain: Vec<f64> = (0..n)
            .map(|c| {
                (strain_magnitude(&gr, c).powi(2) - 2.0 / 3.0 * dil[c] * dil[c])
                    .max(0.0)
                    .sqrt()
            })
            .collect();

        // wall cells: strain, production and omega from the law of the wall, as in `KOmegaSst::update`
        let ub = gas.u.boundary_values(&g);
        for name in &self.wall_names {
            let faces = g.mesh.patch(name).into_iter().flat_map(|p| p.faces());
            let w = faces
                .map(|f| {
                    [
                        wall_omega(gas.mu_face[f] / gas.rho_face[f], g.dn[f - g.n_internal]),
                        0.0,
                        0.0,
                    ]
                })
                .collect();
            let bc = Box::new(FixedValue(Profile::PerFace(w)));
            self.omega.field.set_bc(&g, name, bc).expect("a patch of the mesh");
        }
        let friction = map_costly(self.walls.len(), |i| self.friction(gas, &ub, self.walls[i].face));
        // of equally near walls a cell takes the one along which it moves faster, the first if the speeds are equal (ADR 1810)
        let faster = |a: usize, b: usize| if friction[b].1 > friction[a].1 { b } else { a };
        let wall_cells: Vec<(usize, usize)> = (self.wall_cells.iter())
            .filter_map(|(c, near)| Some((*c, near.iter().copied().reduce(faster)?)))
            .collect();
        self.omega.held.clear();
        let mut wall_production: Vec<Option<f64>> = vec![None; n];
        let above: Vec<bool> = (wall_cells.iter())
            .map(|&(_, i)| {
                let f = self.walls[i].face;
                friction[i].0 * g.dn[f - g.n_internal] * gas.rho_face[f] / gas.mu_face[f] > self.omega_fix_y_plus
            })
            .collect();
        let holds = match (&self.holds, &self.k.levels) {
            (Some(of_step), Some(_)) => of_step.clone(),
            _ => above,
        };
        for (&(c, i), &hold) in wall_cells.iter().zip(&holds) {
            let f = self.walls[i].face;
            let (ut, speed) = friction[i];
            if ut <= 0.0 {
                continue;
            }
            let (nu, y) = (gas.mu_face[f] / gas.rho_face[f], g.dn[f - g.n_internal]);
            let dy_du = self.law.dy_du(speed / ut);
            strain[c] = ut * ut / nu / dy_du;
            wall_production[c] = Some(ut * ut * (1.0 - 1.0 / dy_du) * strain[c]);
            if hold {
                let viscous = 6.0 * nu / (BETA[0] * y * y);
                let logarithmic = ut / (BETA_STAR.sqrt() * self.law.kappa * y);
                let w = (viscous * viscous + logarithmic * logarithmic).sqrt();
                self.omega.held.push((c, w));
            }
        }

        self.holds = Some(holds);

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
                    let made = wall_production[c].unwrap_or(nut_now[c] * strain[c] * strain[c]);
                    limited_production(made, kv[c], wv[c])
                } else {
                    0.0
                }
            })
            .collect();
        let seam = self.seam.clone();
        let diffusivity = |sigma: [f64; 2]| {
            let cells: Vec<f64> = (0..n)
                .map(|c| blend_constant(f1[c], sigma) * gas.rho[c] * nut_now[c])
                .collect();
            let mut face = on_faces(&g, seam.as_deref(), &cells);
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
                let gamma = blend_constant(f1[c], GAMMA);
                let mut made = gamma * production[c] / nut_now[c].max(1e-30);
                if self.bounded_wall_production && wall_production[c].is_some() {
                    made = made.min(gamma * strain[c] * strain[c]);
                }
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
        for (w, (ut, speed)) in self.walls.iter_mut().zip(friction) {
            let f = w.face;
            let (rho, mu, y) = (gas.rho_face[f], gas.mu_face[f], g.dn[f - g.n_internal]);
            let new = if speed > 0.0 {
                (rho * ut * ut * y / speed - mu).max(0.0)
            } else {
                0.0
            };
            let step = alpha * (new - w.mu_t);
            w.mu_t += step;
            w.mu = mu;
            w.y_plus = rho * ut * y / mu;
            w.u_plus = if ut > 0.0 { speed / ut } else { 0.0 };
            change = change.max(step.abs());
        }
        dk.max(dw).max(change / largest)
    }
}

impl EddyClosure for VarDensitySst {
    fn begin_step(&mut self, dt: f64, scheme: TimeScheme, rho: &[f64]) -> Result<()> {
        VarDensitySst::begin_step(self, dt, scheme, rho)
    }

    fn update(&mut self, gas: &GasState) -> f64 {
        VarDensitySst::update(self, gas)
    }

    fn mu_t(&self) -> &[f64] {
        &self.mu_t
    }

    fn mu_t_faces(&self) -> Vec<f64> {
        let walls: Vec<(usize, f64)> = self.walls.iter().map(|w| (w.face, w.mu_t)).collect();
        let mut out = on_faces(&self.geom, self.seam.as_deref(), &self.mu_t);
        walls.iter().for_each(|&(f, v)| out[f] = v);
        out
    }

    fn heat_faces(&self, prandtl: &[f64]) -> Vec<f64> {
        self.turbulent_part(|f| prandtl[f], self.prandtl_t)
    }
}
