//! Transport properties of gas mixtures from a CHEMKIN-layout transport file (roadmap F-1556, ADR 1668).
//!
//! Chapman-Enskog viscosity and pair diffusion with Lennard-Jones collision integrals, the conductivity of one species from its
//! translational, rotational and vibrational parts, and mixture averages. Formulas: appendix A.3 of arXiv:2411.02640v2; collision
//! integrals after Neufeld and others (1972), doi 10.1063/1.1678363. The effect of the dipole on the collision integral is left out.
//! Everything that depends on the temperature alone is fitted once by Chebyshev polynomials in `ln T`.

use crate::mech::{Mechanism, R_GAS};

/// Boltzmann constant, J/K.
const K_B: f64 = 1.380649e-23;
/// Avogadro constant, 1/mol.
const N_A: f64 = 6.02214076e23;
/// Coefficients of one fit.
const NC: usize = 8;
/// Temperatures of the fit, K; outside, the end value of the fitted factor is used.
const T_FIT: (f64, f64) = (200.0, 3500.0);
/// Smallest mole fraction in the averages, so that a species that is absent or alone has a finite diffusivity.
const X_MIN: f64 = 1e-12;

/// Error of the transport data; the text names the line or the species.
#[derive(Debug, Clone, PartialEq)]
pub struct TransportError(pub String);

impl std::fmt::Display for TransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for TransportError {}

/// Lennard-Jones and relaxation data of one species, as in the file.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeciesTransport {
    /// 0 one atom, 1 linear molecule, 2 bent molecule.
    pub shape: u8,
    /// Well depth divided by the Boltzmann constant, K.
    pub eps: f64,
    /// Collision diameter, m.
    pub sigma: f64,
    /// Dipole moment, debye.
    pub dipole: f64,
    /// Polarizability, m^3.
    pub polar: f64,
    /// Rotational collision number at 298 K.
    pub z_rot: f64,
}

/// Collision integral for diffusion, reduced temperature `ts`.
fn omega11(ts: f64) -> f64 {
    1.06036 * ts.powf(-0.15610)
        + 0.19300 * (-0.47635 * ts).exp()
        + 1.03587 * (-1.52996 * ts).exp()
        + 1.76474 * (-3.89411 * ts).exp()
}

/// Collision integral for viscosity, reduced temperature `ts`.
fn omega22(ts: f64) -> f64 {
    1.16145 * ts.powf(-0.14874) + 0.52487 * (-0.77320 * ts).exp() + 2.16178 * (-2.43787 * ts).exp()
}

/// Mixture-averaged transport of the species of one mechanism.
#[derive(Debug, Clone)]
pub struct Transport {
    /// Data per species, in the mechanism's order.
    pub species: Vec<SpeciesTransport>,
    w: Vec<f64>,
    /// `lambda_k / sqrt(T)`.
    lam: Vec<[f64; NC]>,
    /// `eta_k / sqrt(T)`.
    eta: Vec<[f64; NC]>,
    /// `p D_jk / T^1.5` for `j < k`, row by row.
    dif: Vec<[f64; NC]>,
}

/// Position of `t` in the fitted range of `ln T`, from -1 to 1.
fn scaled(t: f64) -> f64 {
    let (a, b) = (T_FIT.0.ln(), T_FIT.1.ln());
    ((2.0 * t.ln() - a - b) / (b - a)).clamp(-1.0, 1.0)
}

fn basis(t: f64) -> [f64; NC] {
    let s = scaled(t);
    let mut b = [1.0; NC];
    b[1] = s;
    for i in 2..NC {
        b[i] = 2.0 * s * b[i - 1] - b[i - 2];
    }
    b
}

/// Chebyshev coefficients of `f(T)` from its values at the 24 Chebyshev points of the range.
fn fit(f: impl Fn(f64) -> f64) -> [f64; NC] {
    const M: usize = 24;
    let (a, b) = (T_FIT.0.ln(), T_FIT.1.ln());
    let mut c = [0.0; NC];
    for m in 0..M {
        let th = std::f64::consts::PI * (m as f64 + 0.5) / M as f64;
        let v = f((0.5 * (a + b) + 0.5 * (b - a) * th.cos()).exp());
        for (j, cj) in c.iter_mut().enumerate() {
            *cj += v * (j as f64 * th).cos() * if j == 0 { 1.0 } else { 2.0 } / M as f64;
        }
    }
    c
}

fn dot(c: &[f64; NC], b: &[f64; NC]) -> f64 {
    c.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Read a transport file: one species per line with name, shape, well depth (K), diameter (angstrom), dipole (debye),
/// polarizability (cubic angstrom) and rotational collision number; `!` starts a comment. The first entry of a name counts.
pub fn read(text: &str) -> Result<Vec<(String, SpeciesTransport)>, TransportError> {
    let mut out: Vec<(String, SpeciesTransport)> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.split('!').next().unwrap_or("");
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.is_empty() || ["TRANSPORT", "TRAN", "END"].contains(&w[0].to_ascii_uppercase().as_str()) {
            continue;
        }
        let bad = |what: &str| TransportError(format!("transport file, line {}: {what}", i + 1));
        if w.len() < 7 {
            return Err(bad(&format!(
                "species '{}' needs six numbers, found {}",
                w[0],
                w.len() - 1
            )));
        }
        let mut v = [0.0; 6];
        for (q, x) in v.iter_mut().enumerate() {
            *x = w[q + 1]
                .parse()
                .ok()
                .filter(|x: &f64| x.is_finite())
                .ok_or_else(|| bad(&format!("'{}' is not a number", w[q + 1])))?;
        }
        if ![0.0, 1.0, 2.0].contains(&v[0]) {
            return Err(bad(&format!("shape {} of '{}' is not 0, 1 or 2", w[1], w[0])));
        }
        if !(v[1] > 0.0 && v[2] > 0.0) || v[3..].iter().any(|x| *x < 0.0) {
            return Err(bad(&format!(
                "'{}' needs a positive well depth and diameter and no negative value",
                w[0]
            )));
        }
        if !out.iter().any(|(n, _)| n.eq_ignore_ascii_case(w[0])) {
            out.push((
                w[0].to_string(),
                SpeciesTransport {
                    shape: v[0] as u8,
                    eps: v[1],
                    sigma: v[2] * 1e-10,
                    dipole: v[3],
                    polar: v[4] * 1e-30,
                    z_rot: v[5],
                },
            ));
        }
    }
    Ok(out)
}

/// Pure-species viscosity by formula, Pa s; `w` in kg/mol.
pub fn viscosity(s: &SpeciesTransport, w: f64, t: f64) -> f64 {
    let m = w / N_A;
    5.0 / 16.0 * (std::f64::consts::PI * m * K_B * t).sqrt()
        / (std::f64::consts::PI * s.sigma * s.sigma * omega22(t / s.eps))
}

/// Pair diffusivity times pressure by formula, m2/s Pa. The dipole of a
/// polar partner induces one in a non-polar partner, which adds `-alpha mu^2 / r^6` to the attraction (derived in ADR 1668, amendment 1).
pub fn pair_diffusion(a: &SpeciesTransport, wa: f64, b: &SpeciesTransport, wb: f64, t: f64) -> f64 {
    let mu = wa * wb / (wa + wb) / N_A;
    let xi = if (a.dipole > 0.0) == (b.dipole > 0.0) {
        1.0
    } else {
        let (p, n) = if a.dipole > 0.0 { (a, b) } else { (b, a) };
        // one debye is 1e-18 esu cm, and (1e-18 esu cm)^2 = 1e-36 erg cm3 = 1e-49 J m3
        let mu_r = p.dipole * (1e-49 / (p.eps * K_B * p.sigma.powi(3))).sqrt();
        1.0 + 0.25 * n.polar / n.sigma.powi(3) * mu_r * mu_r * (p.eps / n.eps).sqrt()
    };
    let sigma = 0.5 * (a.sigma + b.sigma) * xi.powf(-1.0 / 6.0);
    let eps = (a.eps * b.eps).sqrt() * xi * xi;
    3.0 / 16.0 * (2.0 * std::f64::consts::PI * (K_B * t).powi(3) / mu).sqrt()
        / (std::f64::consts::PI * sigma * sigma * omega11(t / eps))
}

/// Pure-species conductivity by formula, W/m/K; `cp_r` is the molar heat capacity over the gas constant.
pub fn conductivity(s: &SpeciesTransport, w: f64, cp_r: f64, t: f64) -> f64 {
    let eta = viscosity(s, w, t);
    if s.shape == 0 {
        return eta / w * 2.5 * 1.5 * R_GAS;
    }
    let pi = std::f64::consts::PI;
    let f = |t: f64| {
        let r = s.eps / t;
        1.0 + 0.5 * pi.powf(1.5) * r.sqrt() + (0.25 * pi * pi + 2.0) * r + pi.powf(1.5) * r.powf(1.5)
    };
    let z = s.z_rot * f(298.0) / f(t);
    let rot = if s.shape == 1 { 1.0 } else { 1.5 };
    let vib = cp_r - 1.0 - 1.5 - rot;
    let fv = w / (R_GAS * t) * pair_diffusion(s, w, s, w, t) / eta; // rho D / eta
    let a = 2.5 - fv;
    let b = z + 2.0 / pi * (5.0 / 3.0 * rot + fv);
    let r = 2.0 / pi * a / b;
    eta / w * R_GAS * (2.5 * (1.0 - r * rot / 1.5) * 1.5 + fv * (1.0 + r) * rot + fv * vib)
}

impl Transport {
    /// Data of the file `text` for the species of `mech`; a species without an entry is an error that names it.
    pub fn from_text(mech: &Mechanism, text: &str) -> Result<Transport, TransportError> {
        let all = read(text)?;
        let mut species = Vec::new();
        for s in &mech.species {
            let Some((_, d)) = all.iter().find(|(n, _)| n.eq_ignore_ascii_case(&s.name)) else {
                return Err(TransportError(format!(
                    "transport file: no entry for species '{}'",
                    s.name
                )));
            };
            species.push(d.clone());
        }
        let w: Vec<f64> = mech.species.iter().map(|s| s.w).collect();
        let n = w.len();
        let lam = (0..n)
            .map(|k| fit(|t| conductivity(&species[k], w[k], mech.species[k].cp_r(t), t) / t.sqrt()))
            .collect();
        let eta = (0..n)
            .map(|k| fit(|t| viscosity(&species[k], w[k], t) / t.sqrt()))
            .collect();
        let mut dif = Vec::with_capacity(n * n.saturating_sub(1) / 2);
        for j in 0..n {
            for k in j + 1..n {
                dif.push(fit(|t| {
                    pair_diffusion(&species[j], w[j], &species[k], w[k], t) / t.powf(1.5)
                }));
            }
        }
        Ok(Transport {
            species,
            w,
            lam,
            eta,
            dif,
        })
    }

    /// Fitted viscosity of species `k`, Pa s.
    pub fn eta(&self, k: usize, t: f64) -> f64 {
        dot(&self.eta[k], &basis(t)) * t.sqrt()
    }

    /// Fitted conductivity of species `k`, W/m/K.
    pub fn lambda(&self, k: usize, t: f64) -> f64 {
        dot(&self.lam[k], &basis(t)) * t.sqrt()
    }

    /// Fitted diffusivity times pressure of two different species, m2/s Pa.
    pub fn p_d(&self, j: usize, k: usize, t: f64) -> f64 {
        let (j, k) = (j.min(k), j.max(k));
        let n = self.w.len();
        dot(&self.dif[j * (2 * n - j - 1) / 2 + k - j - 1], &basis(t)) * t.powf(1.5)
    }

    /// Conductivity of the mixture (W/m/K) and, in `d`, the mixture-averaged diffusivity of each species (m2/s) for the mole
    /// fractions `x`.
    pub fn mixture(&self, t: f64, p: f64, x: &[f64], d: &mut [f64]) -> f64 {
        let n = self.w.len();
        let b = basis(t);
        let xs: Vec<f64> = x.iter().map(|v| v.max(0.0) + X_MIN).collect();
        let tot: f64 = xs.iter().sum();
        let (mut s1, mut s2) = (0.0, 0.0);
        let rt = t.sqrt();
        for k in 0..n {
            let l = dot(&self.lam[k], &b) * rt;
            s1 += xs[k] * l;
            s2 += xs[k] / l;
        }
        let mut q = vec![0.0; n];
        let mut at = 0;
        for j in 0..n {
            for k in j + 1..n {
                let r = 1.0 / dot(&self.dif[at], &b);
                at += 1;
                q[j] += xs[k] * r;
                q[k] += xs[j] * r;
            }
        }
        let wm: f64 = xs.iter().zip(&self.w).map(|(x, w)| x * w).sum();
        let scale = t * rt / p;
        for k in 0..n {
            // (1 - Y_k) as the sum over the others, which keeps its digits when species k is nearly alone
            let others: f64 = (0..n).filter(|&j| j != k).map(|j| xs[j] * self.w[j]).sum();
            d[k] = if n == 1 { 0.0 } else { others / wm * tot / q[k] * scale };
        }
        0.5 * (s1 / tot + tot / s2)
    }
}
