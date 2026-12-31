//! A gas of several species in the variable-density solver (F-1555, ADR 1693).
//!
//! The mass fractions `Y_k` give the gas constant `R = R0 sum Y_k/W_k`, the heat capacity and the enthalpy of every cell. All
//! but the balance species are transported with the solver's mass flux inside the inner loop; the balance species is
//! `1 - sum` of the others. The total enthalpy `h0 = sum Y_k h_k(T) + |u|^2/2` gets the flux
//!
//! ```text
//! m (sum Y_kf h_k(T_f) + K_f) - k grad T . S + sum_k h_k(T_f) J_k,    J_k = -rho D_k grad Y_k . S
//! ```
//!
//! whose first-order, `h`-based part is implicit; the rest is explicit and exact at convergence of the inner loop.
//! Compressible mode, transient, closed domain, fixed mesh, ideal gas.

use super::{mismatch, DensityMode, IdealGas, Property, VarDensitySolver, VdSettings};
use crate::bc::FaceCoeffs;
use crate::convection::{convection, face_value, ConvScheme, TvdLimiter};
use crate::diffusion::laplacian;
use crate::field::ScalarField;
use crate::fvmatrix::FvMatrix;
use crate::geometry::FvGeometry;
use crate::gradient::least_squares;
use crate::pressure::divergence;
use crate::simple::normalised_residual;
use rcfd_core::fluids::R_UNIVERSAL;
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::Result;
use rcfd_linalg::SolveControl;

/// One temperature range of the thermodynamic polynomials of a species:
/// `cp/R = a0/T^2 + a1/T + a2 + a3 T + a4 T^2 + a5 T^3 + a6 T^4`, and `h/R` its integral plus `b`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThermoRange {
    /// Lower limit (K).
    pub t_low: f64,
    /// Upper limit (K).
    pub t_high: f64,
    /// Coefficients `a0 .. a6`.
    pub a: [f64; 7],
    /// Constant of the enthalpy (K); it holds the enthalpy of formation.
    pub b: f64,
}

impl ThermoRange {
    fn cp_r(&self, t: f64) -> f64 {
        let a = &self.a;
        a[0] / (t * t) + a[1] / t + a[2] + t * (a[3] + t * (a[4] + t * (a[5] + t * a[6])))
    }

    fn h_r(&self, t: f64) -> f64 {
        let a = &self.a;
        -a[0] / t
            + a[1] * t.ln()
            + t * (a[2] + t * (a[3] / 2.0 + t * (a[4] / 3.0 + t * (a[5] / 4.0 + t * a[6] / 5.0))))
            + self.b
    }
}

/// Diffusivity of a species in the mixture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpeciesDiffusion {
    /// A constant `D` (m^2/s).
    Diffusivity(f64),
    /// `D = mu/(rho Sc)`.
    Schmidt(f64),
}

/// One species of a [`GasMixture`].
#[derive(Debug, Clone, PartialEq)]
pub struct GasSpecies {
    /// Name.
    pub name: String,
    /// Molar mass (kg/mol).
    pub w: f64,
    /// Polynomials, ascending in temperature. Outside them `cp` keeps the value of the end and `h` goes on as a straight line.
    pub ranges: Vec<ThermoRange>,
    /// Diffusivity; not read for the balance species.
    pub diffusion: SpeciesDiffusion,
    /// Under-relaxation of its equation.
    pub relax: f64,
}

impl GasSpecies {
    /// `cp/R` and `h/R` (K) at `t`.
    fn cp_h_r(&self, t: f64) -> (f64, f64) {
        let (first, last) = (&self.ranges[0], &self.ranges[self.ranges.len() - 1]);
        let tc = t.clamp(first.t_low, last.t_high);
        let r = self.ranges.iter().find(|r| tc < r.t_high).unwrap_or(last);
        let cp = r.cp_r(tc);
        (cp, r.h_r(tc) + cp * (t - tc))
    }

    /// Specific enthalpy (J/kg) with the enthalpy of formation.
    pub fn h(&self, t: f64) -> f64 {
        R_UNIVERSAL / self.w * self.cp_h_r(t).1
    }

    /// Whether `t` lies in the range of the polynomials.
    pub fn covers(&self, t: f64) -> bool {
        self.ranges[0].t_low <= t && t <= self.ranges[self.ranges.len() - 1].t_high
    }
}

/// An ideal gas made of species. The functions take the mass fraction of species `k` as `y(k)`.
#[derive(Debug, Clone, PartialEq)]
pub struct GasMixture {
    /// Species, in the order of [`VarDensitySolver::y`].
    pub species: Vec<GasSpecies>,
    /// Index of the balance species, `1 - sum` of the others.
    pub balance: usize,
    /// Convection scheme of the mass fractions.
    pub convection: ConvScheme,
}

impl GasMixture {
    /// The mixture with the last species as the balance and the van Leer scheme.
    pub fn new(species: Vec<GasSpecies>) -> Self {
        GasMixture {
            balance: species.len().saturating_sub(1),
            species,
            convection: ConvScheme::Tvd(TvdLimiter::VanLeer),
        }
    }

    /// Specific gas constant (J/kg/K).
    pub fn r(&self, y: impl Fn(usize) -> f64) -> f64 {
        let n: f64 = self.species.iter().enumerate().map(|(k, s)| y(k) / s.w).sum();
        R_UNIVERSAL * n
    }

    /// Heat capacity (J/kg/K) and enthalpy (J/kg) at `t`.
    pub fn cp_h(&self, t: f64, y: impl Fn(usize) -> f64) -> (f64, f64) {
        let (mut cp, mut h) = (0.0, 0.0);
        for (k, s) in self.species.iter().enumerate() {
            let (c, e) = s.cp_h_r(t);
            let n = y(k) * R_UNIVERSAL / s.w;
            cp += n * c;
            h += n * e;
        }
        (cp, h)
    }

    /// Gas constant and heat capacity at `t`.
    pub fn gas(&self, t: f64, y: impl Fn(usize) -> f64) -> IdealGas {
        IdealGas {
            r: self.r(&y),
            cp: self.cp_h(t, &y).0,
        }
    }

    /// Temperature of the enthalpy `h` (J/kg), at least 1 K: Newton's method from `guess`, kept inside a bracket.
    pub fn t_from_h(&self, h: f64, guess: f64, y: impl Fn(usize) -> f64) -> f64 {
        if !h.is_finite() {
            return f64::NAN;
        }
        let (mut lo, mut hi) = (1.0, f64::INFINITY);
        let mut t = guess.max(1.0);
        for _ in 0..100 {
            let (cp, ht) = self.cp_h(t, &y);
            let next = t - (ht - h) / cp;
            if (next - t).abs() <= 1e-13 * t {
                return next.max(1.0);
            }
            if ht > h {
                hi = t;
            } else {
                lo = t;
            }
            if hi - lo <= 1e-13 * t {
                break;
            }
            t = if next > lo && next < hi {
                next
            } else if hi.is_finite() {
                0.5 * (lo + hi)
            } else {
                2.0 * t
            };
        }
        t
    }

    /// What is wrong with the data, if anything.
    fn fault(&self) -> Option<String> {
        if self.balance >= self.species.len() {
            return Some("the balance species is not one of the species".into());
        }
        for (k, s) in self.species.iter().enumerate() {
            let ordered = s.ranges.windows(2).all(|w| w[0].t_high <= w[1].t_low);
            if !(s.w > 0.0 && s.w.is_finite())
                || s.ranges.is_empty()
                || !ordered
                || s.ranges.iter().any(|r| !(r.t_low > 0.0 && r.t_low < r.t_high))
            {
                return Some(format!(
                    "species '{}' needs a positive molar mass and temperature ranges in order",
                    s.name
                ));
            }
            // cp > R is what makes the enthalpy rise with the temperature and the speed of sound real
            let ends = s.ranges.iter().flat_map(|r| [r.cp_r(r.t_low), r.cp_r(r.t_high)]);
            if ends.into_iter().any(|c| c.is_nan() || c <= 1.0) {
                return Some(format!("species '{}' has a heat capacity cp <= R", s.name));
            }
            let d = match s.diffusion {
                SpeciesDiffusion::Diffusivity(d) => d >= 0.0 && d.is_finite(),
                SpeciesDiffusion::Schmidt(sc) => sc > 0.0,
            };
            if k != self.balance && !(d && s.relax > 0.0 && s.relax <= 1.0) {
                return Some(format!(
                    "species '{}' needs a diffusivity >= 0 or a Schmidt number > 0, and a relaxation factor in (0, 1]",
                    s.name
                ));
            }
        }
        None
    }
}

/// Where a property of the gas is taken.
#[derive(Debug, Clone, Copy)]
pub(super) enum At {
    /// Cell.
    Cell(usize),
    /// Boundary face, index `f - n_internal`; it has the composition of its cell, since nothing enters.
    Edge(usize),
}

/// Vector `k = S - (S.S/S.d) d` of the non-orthogonal part, as in [`laplacian`].
fn non_orthogonal(g: &FvGeometry, f: usize) -> Vec3 {
    let s = g.mesh.face_area_vectors()[f];
    let d = g.delta[f];
    vec3::sub(s, vec3::scale(d, vec3::dot(s, s) / vec3::dot(s, d)))
}

/// Outward diffusive flux `-gamma dphi/dn |S|` through face `f`, the flux of [`laplacian`] at the values `x`.
fn diffusive_flux(g: &FvGeometry, f: usize, gamma: f64, x: &[f64], bc: &[FaceCoeffs], grad: &[Vec3]) -> f64 {
    let o = g.mesh.owner()[f];
    if f < g.n_internal {
        let n = g.mesh.neighbour()[f];
        let w = g.weights[f];
        let gf = [0, 1, 2].map(|i| w * grad[o][i] + (1.0 - w) * grad[n][i]);
        return -gamma * (g.lap_coeff[f] * (x[n] - x[o]) + vec3::dot(non_orthogonal(g, f), gf));
    }
    let c = &bc[f - g.n_internal];
    let skew = if c.a == 0.0 {
        vec3::dot(non_orthogonal(g, f), grad[o])
    } else {
        0.0
    };
    -gamma * (vec3::norm(g.mesh.face_area_vectors()[f]) * c.gradient(x[o]) + skew)
}

/// `x += dx` with `A dx = b - A x`, so that a large common level of `x` does not enter the stopping rule.
fn solve_change(mut m: FvMatrix, x: &mut [f64], ctl: &SolveControl) {
    m.b = m.residual(x);
    let mut dx = vec![0.0; x.len()];
    let ctl = SolveControl {
        tol_abs: 1e-300,
        ..*ctl
    };
    m.solve(&mut dx, &ctl);
    for (x, d) in x.iter_mut().zip(&dx) {
        *x += d;
    }
}

/// A cell field with its boundary conditions and gradient, for the values at the faces.
struct Carried {
    cells: Vec<f64>,
    bc: Vec<FaceCoeffs>,
    grad: Vec<Vec3>,
}

impl Carried {
    fn new(g: &FvGeometry, field: &ScalarField) -> Self {
        let bvals = field.boundary_values(g);
        Carried {
            grad: least_squares(g, &field.values, &bvals),
            bc: field.boundary_coeffs(g),
            cells: field.values.clone(),
        }
    }

    /// Convected value at face `f`.
    fn at(&self, g: &FvGeometry, f: usize, forward: bool, scheme: ConvScheme) -> f64 {
        if f < g.n_internal {
            face_value(g, f, forward, scheme, &self.cells, Some(&self.grad))
        } else {
            self.bc[f - g.n_internal].value(self.cells[g.mesh.owner()[f]])
        }
    }
}

/// The checks of a solver with species, and the balance species closed.
pub(super) fn prepare(s: &VdSettings, g: &FvGeometry, y: &mut [ScalarField]) -> Result<()> {
    let refuse = |why: String| Err(mismatch("species", why));
    let Some(mix) = &s.mixture else {
        return if y.is_empty() {
            Ok(())
        } else {
            refuse("mass fractions need VdSettings::mixture".into())
        };
    };
    if let Some(why) = mix.fault() {
        return refuse(why);
    }
    if y.len() != mix.species.len() {
        return refuse("needs one field of mass fractions for each species".into());
    }
    if s.mode != DensityMode::Compressible || s.real.is_some() || s.transient.is_none() || !s.inlets.is_empty() {
        return refuse("needs the compressible mode, an ideal gas, a transient run and no inlet".into());
    }
    if y.iter().any(|y| y.values.len() != g.n_cells()) {
        return refuse("the mass fractions need one value for each cell".into());
    }
    for c in 0..g.n_cells() {
        let sum: f64 = (0..y.len()).filter(|&k| k != mix.balance).map(|k| y[k].values[c]).sum();
        y[mix.balance].values[c] = 1.0 - sum;
        if let Some(k) = (0..y.len()).find(|&k| !(-1e-12..=1.0 + 1e-12).contains(&y[k].values[c])) {
            return refuse(format!(
                "the mass fraction of '{}' starts at {} in cell {c}, outside 0 to 1",
                mix.species[k].name, y[k].values[c]
            ));
        }
    }
    for y in y.iter_mut() {
        // zero gradient on every patch but the empty ones
        let values = std::mem::take(&mut y.values);
        *y = ScalarField::uniform(&y.name, g, 0.0);
        y.values = values;
    }
    Ok(())
}

impl VarDensitySolver {
    /// Gas constant and heat capacity at a place and temperature: the one place where the solver takes them.
    pub(super) fn gas_at(&self, at: At, t: f64) -> IdealGas {
        match &self.settings.mixture {
            None => self.settings.gas,
            Some(m) => m.gas(t, self.fractions(at)),
        }
    }

    /// The mass fractions at a place.
    pub(super) fn fractions(&self, at: At) -> impl Fn(usize) -> f64 + '_ {
        let c = match at {
            At::Cell(c) => c,
            At::Edge(i) => self.geom.mesh.owner()[self.geom.n_internal + i],
        };
        move |k| self.y[k].values[c]
    }

    /// Whether the gas has more than one species. One species alone goes the way of the gas without any (ADR 1693 G6).
    pub(super) fn several_species(&self) -> bool {
        self.settings.mixture.as_ref().is_some_and(|m| m.species.len() > 1)
    }

    /// Whether the domain is closed, as a gas of several species needs it.
    pub(super) fn check_closed(&self) -> Result<()> {
        let g = &self.geom;
        let sf = g.mesh.face_area_vectors();
        let ub = self.u.boundary_values(g);
        let through = (g.n_internal..g.mesh.n_faces()).any(|f| {
            let u = ub[f - g.n_internal];
            !g.empty[f] && vec3::dot(u, sf[f]).abs() > 1e-9 * vec3::norm(u) * vec3::norm(sf[f])
        });
        if self.is_closed() && !through {
            return Ok(());
        }
        Err(mismatch(
            "species",
            "a gas of several species needs a closed domain: walls and symmetry planes, no inlet and no outlet",
        ))
    }

    /// `rho D` of species `k` at the faces: the one place that gives the diffusivity of a species.
    fn species_diffusion_faces(&self, k: usize) -> Vec<f64> {
        let g = &self.geom;
        let own = g.mesh.owner();
        let edge = |x: &[f64]| -> Vec<f64> { (g.n_internal..g.mesh.n_faces()).map(|f| x[own[f]]).collect() };
        let diffusion = self.settings.mixture.as_ref().map(|m| m.species[k].diffusion);
        match diffusion {
            Some(SpeciesDiffusion::Diffusivity(d)) => {
                let rho = self.face_values(&self.rho, &edge(&self.rho));
                rho.iter().map(|r| r * d).collect()
            }
            Some(SpeciesDiffusion::Schmidt(sc)) => {
                let t = self.face_values(&self.t.values, &self.t.boundary_values(g));
                t.iter().map(|&t| self.settings.mu.at(t) / sc).collect()
            }
            None => vec![0.0; g.mesh.n_faces()],
        }
    }

    /// Conductivity at the faces for the temperatures `t_face`: the one place that gives it to the energy flux of a mixture.
    fn conductivity_faces(&self, t_face: &[f64]) -> Vec<f64> {
        let k: Property = self.settings.k;
        t_face.iter().map(|&t| k.at(t)).collect()
    }

    /// Conducted heat out through the faces of `patch`: the flux that the energy equation has there, with its part along the face.
    pub(super) fn mixture_heat_out(&self, patch: &rcfd_mesh::Patch) -> f64 {
        let g = &self.geom;
        let t = Carried::new(g, &self.t);
        let faces = patch.faces().filter(|&f| !g.empty[f]);
        faces
            .map(|f| {
                let t_b = t.bc[f - g.n_internal].value(t.cells[g.mesh.owner()[f]]);
                diffusive_flux(g, f, self.settings.k.at(t_b), &t.cells, &t.bc, &t.grad)
            })
            .sum()
    }

    /// One sweep of the equations of the mass fractions with the mass flux of the iteration in progress.
    pub(super) fn solve_species(&mut self) {
        let Some(mix) = self.settings.mixture.clone() else {
            return;
        };
        let g = self.geom.clone();
        let n = g.n_cells();
        let vol = g.mesh.cell_volumes();
        let div = divergence(&g, &self.phi);
        let mut rest = vec![1.0; n];
        let flame = self.flame_terms();
        for (k, s) in mix.species.iter().enumerate().filter(|(k, _)| *k != mix.balance) {
            let mut gamma = self.species_diffusion_faces(k);
            // F-1682: the front spreads the burnt gas; `mixture_flux` does not know it, so it carries no enthalpy
            if let Some(f) = &flame {
                gamma.iter_mut().zip(&f.gamma).for_each(|(g, f)| *g += f);
            }
            let Carried { cells, bc, grad } = Carried::new(&g, &self.y[k]);
            let mut m = convection(&g, &self.phi, &cells, &bc, mix.convection, Some(&grad));
            m.add(&laplacian(&g, &gamma, &bc, Some(&grad)));
            for (d, div) in m.a.diag.iter_mut().zip(&div) {
                *d -= div;
            }
            if let Some((_, c1, c2)) = self.coef {
                // the accumulation with the error of continuity taken out, as in the momentum and energy equations
                let l1 = &self.levels[0];
                let l2 = (c2 != 0.0).then(|| &self.levels[1]);
                for c in 0..n {
                    let (r2, y2) = l2.map_or((0.0, 0.0), |l| (l.rho[c], l.y[k][c]));
                    m.a.diag[c] -= vol[c] * (c1 * l1.rho[c] + c2 * r2);
                    m.b[c] -= vol[c] * (c1 * l1.rho[c] * l1.y[k][c] + c2 * r2 * y2);
                }
            }
            if let Some(f) = &flame {
                for c in 0..n {
                    m.a.diag[c] += f.diag[c];
                    m.b[c] += f.b[c];
                }
            }
            self.res_y[k] = normalised_residual(&m, &cells);
            m.relax(s.relax, &cells);
            let mut x = cells;
            solve_change(m, &mut x, &self.settings.energy_solver);
            for (r, x) in rest.iter_mut().zip(&x) {
                *r -= x;
            }
            self.y[k].values = x;
        }
        self.y[mix.balance].values = rest;
    }

    /// Outward flux of total enthalpy through every face (W per unit depth of the mesh), see the head of this file.
    fn mixture_flux(&self, mix: &GasMixture, k_face: &[f64], t_face: &[f64]) -> Vec<f64> {
        let g = &self.geom;
        let scheme = self.settings.energy_convection;
        let others: Vec<usize> = (0..mix.species.len()).filter(|&k| k != mix.balance).collect();
        let y: Vec<(Carried, Vec<f64>)> = others
            .iter()
            .map(|&k| (Carried::new(g, &self.y[k]), self.species_diffusion_faces(k)))
            .collect();
        let t = Carried::new(g, &self.t);
        let ub = self.u.boundary_values(g);
        let kin_c: Vec<f64> = self.u.values.iter().map(|v| 0.5 * vec3::dot(*v, *v)).collect();
        let kin_b: Vec<f64> = ub.iter().map(|v| 0.5 * vec3::dot(*v, *v)).collect();
        let kin_grad = least_squares(g, &kin_c, &kin_b);
        (0..g.mesh.n_faces())
            .map(|f| {
                if g.empty[f] {
                    return 0.0;
                }
                let forward = self.phi[f] >= 0.0;
                let kin = if f < g.n_internal {
                    face_value(g, f, forward, scheme, &kin_c, Some(&kin_grad))
                } else {
                    kin_b[f - g.n_internal]
                };
                // carried by the flow and by diffusion; the balance species takes what the others leave
                let (tc, td) = (t.at(g, f, forward, scheme), t_face[f]);
                let last = &mix.species[mix.balance];
                let (mut carried, mut diffused) = (last.h(tc), 0.0);
                for (&k, (yk, gamma)) in others.iter().zip(&y) {
                    let s = &mix.species[k];
                    carried += yk.at(g, f, forward, mix.convection) * (s.h(tc) - last.h(tc));
                    let j = diffusive_flux(g, f, gamma[f], &yk.cells, &yk.bc, &yk.grad);
                    diffused += j * (s.h(td) - last.h(td));
                }
                let conducted = diffusive_flux(g, f, k_face[f], &t.cells, &t.bc, &t.grad);
                self.phi[f] * (carried + kin) + conducted + diffused
            })
            .collect()
    }

    /// The energy equation of a gas of several species at the present values, and the kinetic energy; `h` becomes the enthalpy of
    /// the present temperature, velocity and composition.
    fn mixture_energy_equation(&mut self, mix: &GasMixture) -> (FvMatrix, Vec<f64>) {
        let g = self.geom.clone();
        let n = g.n_cells();
        let kin: Vec<f64> = self.u.values.iter().map(|v| 0.5 * vec3::dot(*v, *v)).collect();
        self.h.values = (0..n)
            .map(|c| mix.cp_h(self.t.values[c], self.fractions(At::Cell(c))).1 + kin[c])
            .collect();
        self.update_energy_bcs();
        let bc = self.h.boundary_coeffs(&g);
        let cells = self.h.values.clone();
        let tb = self.t.boundary_values(&g);
        let t_face = self.face_values(&self.t.values, &tb);
        let k_face = self.conductivity_faces(&t_face);
        let cp_c: Vec<f64> = (0..n).map(|c| self.gas_at(At::Cell(c), self.t.values[c]).cp).collect();
        let cp_b: Vec<f64> = (0..tb.len()).map(|i| self.gas_at(At::Edge(i), tb[i]).cp).collect();
        let cp_face = self.face_values(&cp_c, &cp_b);
        let gamma: Vec<f64> = k_face.iter().zip(&cp_face).map(|(k, cp)| k / cp).collect();
        let mut m = convection(&g, &self.phi, &cells, &bc, ConvScheme::Upwind, None);
        m.add(&laplacian(&g, &gamma, &bc, None));
        let div = divergence(&g, &self.phi);
        for (d, div) in m.a.diag.iter_mut().zip(&div) {
            *d -= div;
        }
        // right-hand side: at the present values the equation has the flux of `mixture_flux`, whatever the matrix holds
        let implicit = m.residual(&cells);
        let out = divergence(&g, &self.mixture_flux(mix, &k_face, &t_face));
        for c in 0..n {
            m.b[c] -= implicit[c] + (out[c] - div[c] * cells[c]);
        }
        self.add_energy_terms(&mut m, true);
        for (b, r) in m.b.iter_mut().zip(&self.energy_rest) {
            *b -= r;
        }
        (m, kin)
    }

    /// What the finished step leaves of the energy equation goes into the next one (F-1682, ADR 1766, amendment 4). Without it the
    /// errors of the inner iterations add up: in a flame they have the same sign in every step.
    pub(super) fn keep_energy_rest(&mut self, dt: f64, ended: bool) {
        let Some(mix) = self.settings.mixture.clone() else {
            return;
        };
        let Some((c0, c1, c2)) = self.coef.filter(|_| ended) else {
            self.energy_rest.clear();
            return;
        };
        let (m, _) = self.mixture_energy_equation(&mix);
        let vol = self.geom.mesh.cell_volumes();
        let n = vol.len();
        let mass: Vec<f64> = (0..n).map(|c| vol[c] * self.rho[c]).collect();
        let total: f64 = mass.iter().sum();
        let mean = (0..n).map(|c| mass[c] * self.h.values[c]).sum::<f64>() / total;
        let div = divergence(&self.geom, &self.phi);
        // the equation has the error of continuity taken out with the enthalpy of the cell. These errors add up to no mass, but to
        // an energy, which each cell takes by its mass; a uniform gas has none (amendment 7)
        let made: f64 = (0..n)
            .map(|c| {
                let old = c1 * self.levels[0].rho[c] + self.levels.get(1).map_or(0.0, |l| c2 * l.rho[c]);
                (self.h.values[c] - mean) * (vol[c] * (c0 * self.rho[c] + old) + div[c])
            })
            .sum();
        let left = m.residual(&self.h.values);
        let rest = left
            .iter()
            .zip(&mass)
            .map(|(r, m)| dt * (made * m / total - r))
            .collect();
        self.energy_rest = rest;
    }

    /// The energy sweep of a gas of several species; returns the normalised residual.
    pub(super) fn solve_mixture_energy(&mut self, mix: &GasMixture) -> f64 {
        let (mut m, kin) = self.mixture_energy_equation(mix);
        let cells = self.h.values.clone();
        let n = cells.len();
        let res = normalised_residual(&m, &cells);
        m.relax(self.settings.alpha_h, &cells);
        let mut x = cells;
        solve_change(m, &mut x, &self.settings.energy_solver);
        let t: Vec<f64> = (0..n)
            .map(|c| mix.t_from_h(x[c] - kin[c], self.t.values[c], self.fractions(At::Cell(c))))
            .collect();
        self.t.values = t;
        self.h.values = x;
        res
    }

    /// A species that is present in a cell whose temperature lies outside its polynomials: name, cell, temperature.
    pub fn outside_data(&self) -> Option<(String, usize, f64)> {
        let mix = self.settings.mixture.as_ref()?;
        mix.species.iter().enumerate().find_map(|(k, s)| {
            let y = &self.y[k].values;
            let c = (0..y.len()).find(|&c| y[c] > 1e-12 && !s.covers(self.t.values[c]))?;
            Some((s.name.clone(), c, self.t.values[c]))
        })
    }

    /// Mass of species `k` in the domain (kg per unit depth of the mesh).
    pub fn species_mass(&self, k: usize) -> f64 {
        let vol = self.geom.mesh.cell_volumes();
        (0..vol.len()).map(|c| vol[c] * self.rho[c] * self.y[k].values[c]).sum()
    }

    /// Energy `sum V (rho h0 - p)` of a gas of several species, with the enthalpy of formation; 0 without species.
    pub fn mixture_energy(&self) -> f64 {
        let Some(mix) = &self.settings.mixture else { return 0.0 };
        let vol = self.geom.mesh.cell_volumes();
        (0..vol.len())
            .map(|c| {
                let h = mix.cp_h(self.t.values[c], self.fractions(At::Cell(c))).1;
                let kin = 0.5 * vec3::dot(self.u.values[c], self.u.values[c]);
                vol[c] * (self.rho[c] * (h + kin) - self.p.values[c])
            })
            .sum()
    }
}
