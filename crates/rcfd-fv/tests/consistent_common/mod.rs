//! Helpers shared by the consistent-corrector, PISO and six-DOF flow tests.
#![allow(dead_code)]

use rcfd_core::vec3;
use rcfd_core::vec3::Vec3;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pimple::PimpleSettings;
use rcfd_fv::pimple::PimpleSolver;
use rcfd_linalg::SolveControl;
use std::f64::consts::PI;

pub fn g_of(t: f64) -> f64 {
    80.0 * (1.0 + 0.5 * (2.0 * t + 0.3).sin())
}

pub fn gdot_of(t: f64) -> f64 {
    80.0 * (2.0 * t + 0.3).cos()
}

pub fn xs(x: f64) -> [f64; 4] {
    [
        x * x * (1.0 - x) * (1.0 - x),
        2.0 * x - 6.0 * x * x + 4.0 * x * x * x,
        2.0 - 12.0 * x + 12.0 * x * x,
        -12.0 + 24.0 * x,
    ]
}

pub fn p_amp(t: f64) -> f64 {
    0.5 * (g_of(t) / 80.0).powi(2)
}

pub fn mms_pressure(x: Vec3, t: f64) -> f64 {
    p_amp(t) * (PI * x[0]).cos() * (PI * x[1]).cos()
}

pub fn mms_grad_p(x: Vec3, t: f64) -> Vec3 {
    let a = p_amp(t);
    [
        -a * PI * (PI * x[0]).sin() * (PI * x[1]).cos(),
        -a * PI * (PI * x[0]).cos() * (PI * x[1]).sin(),
        0.0,
    ]
}

pub fn mms_velocity(x: Vec3, t: f64) -> Vec3 {
    let (a, b) = (xs(x[0]), xs(x[1]));
    let g = g_of(t);
    [g * a[0] * b[1], -g * a[1] * b[0], 0.0]
}

pub fn const_seq(dt: f64) -> Vec<f64> {
    vec![dt; (1.0 / dt).round() as usize]
}

pub fn var_seq(dt: f64) -> Vec<f64> {
    let pairs = (1.0 / (2.0 * dt)).round() as usize;
    (0..2 * pairs)
        .map(|i| if i % 2 == 0 { 1.25 * dt } else { 0.75 * dt })
        .collect()
}

pub const DT_REF: f64 = 1.0 / 1280.0;

pub fn rel_l2(a: &[Vec3], b: &[Vec3]) -> f64 {
    let (mut num, mut den) = (0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        num += (x[0] - y[0]).powi(2) + (x[1] - y[1]).powi(2);
        den += y[0] * y[0] + y[1] * y[1];
    }
    (num / den).sqrt()
}

pub const FINE: f64 = 0.025;

pub const COARSE: f64 = 0.1;

pub const BDF2: TimeScheme = TimeScheme::Bdf2;

pub const EULER: TimeScheme = TimeScheme::ImplicitEuler;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Alg {
    Piso,
    Pimple2,
    Pimple4,
}

pub const T_END: f64 = 10.0;

pub fn required_co(alg: Alg) -> &'static [f64] {
    match alg {
        Alg::Piso => &[0.25, 0.5, 1.0],
        _ => &[0.5, 1.0, 2.0, 4.0],
    }
}

pub fn scan_co(alg: Alg) -> &'static [f64] {
    match alg {
        Alg::Piso => &[2.0, 4.0, 8.0],
        _ => &[8.0, 16.0],
    }
}

pub fn ubits(v: &[Vec3]) -> Vec<u64> {
    v.iter().flat_map(|x| x.iter().map(|y| y.to_bits())).collect()
}

pub fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

pub fn max_du(a: &[Vec3], b: &[Vec3]) -> f64 {
    a.iter()
        .zip(b)
        .fold(0.0f64, |m, (x, y)| m.max(vec3::norm(vec3::sub(*x, *y))))
}

pub fn max_dp(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()))
}

pub fn range(p: &[f64]) -> f64 {
    let hi = p.iter().fold(f64::NEG_INFINITY, |m, x| m.max(*x));
    let lo = p.iter().fold(f64::INFINITY, |m, x| m.min(*x));
    hi - lo
}

pub const H: f64 = 0.01; // gap width

pub const WB: f64 = 0.04; // block width

pub const HB: f64 = 5.0; // block height

pub const YB: f64 = 0.1; // fluid below the block (and above it)

pub const DZ: f64 = 0.01; // depth (one cell, empty front and back)

pub const RHO: f64 = 1.0;

pub const NU: f64 = 0.01;

pub const MASS: f64 = 0.03;

pub const GRAV: f64 = 27.0;

pub const N_GAP: usize = 16;

pub fn width() -> f64 {
    WB + 2.0 * H
}

pub fn ramp(first: f64, growth: f64, cap: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut s = first;
    while s < cap {
        out.push(s);
        s *= growth;
    }
    out
}

pub fn one_sided(len: f64, first: f64, growth: f64, cap: f64) -> Vec<f64> {
    let mut sizes = ramp(first, growth, cap);
    let rest = len - sizes.iter().sum::<f64>();
    assert!(rest > 0.0, "ramp longer than the segment");
    let n = (rest / cap).ceil() as usize;
    let len = sizes.len();
    sizes.resize(len + n, rest / n as f64);
    sizes
}

pub fn two_sided(len: f64, first: f64, growth: f64, cap: f64) -> Vec<f64> {
    let r = ramp(first, growth, cap);
    let mid = len - 2.0 * r.iter().sum::<f64>();
    assert!(mid > 0.0, "ramps longer than the segment");
    let n = (mid / cap).ceil() as usize;
    let mut sizes = r.clone();
    let len = sizes.len();
    sizes.resize(len + n, mid / n as f64);
    sizes.extend(r.iter().rev());
    sizes
}

pub fn push_segment(coords: &mut Vec<f64>, sizes: &[f64], end: f64) {
    for (k, s) in sizes.iter().enumerate() {
        let next = if k + 1 == sizes.len() {
            end
        } else {
            coords.last().unwrap() + s
        };
        coords.push(next);
    }
}

pub const U0: f64 = 0.1;

pub const V0: f64 = 0.02;

pub const LP: f64 = 0.3;

pub fn fnv(words: impl IntoIterator<Item = u64>) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for w in words {
        for b in w.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    h
}

pub const DT: f64 = 0.002;

pub const SHEAR: f64 = 0.5;

pub const R0: f64 = 0.2;

/// Result of one coupled FB run.
#[derive(Debug, Clone)]
pub struct FbRun {
    /// `(t, U)` after every step, `U = -v_y`.
    pub history: Vec<(f64, f64)>,
    pub cont: f64,
    pub gcl: f64,
    pub vol: f64,
    pub min_ratio: f64,
    pub travel: f64,
    pub p_iters: usize,
}

pub const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};

/// Solver controls of every set-up (ADR 0219 PS).
pub const SOLVE: SolveControl = SolveControl {
    tol_abs: 1e-15,
    tol_rel: 1e-12,
    max_iter: 3000,
};

/// ADR 0219 PS (as `bdf2_remainder_f344.rs`).
pub fn settings(nu: f64) -> PimpleSettings {
    let mut s = PimpleSettings::piso(nu);
    s.convection = ConvScheme::Central;
    s.momentum_solver = SOLVE;
    s.pressure_solver = SOLVE;
    s
}

pub fn state_bits(s: &PimpleSolver) -> Vec<u64> {
    let mut v: Vec<u64> = s.u.values.iter().flatten().map(|x| x.to_bits()).collect();
    v.extend(s.p.values.iter().chain(&s.phi).map(|x| x.to_bits()));
    v
}
