//! Helpers shared by the sponge tests.
#![allow(dead_code)]

use rcfd_core::vec3;
use rcfd_core::vec3::Vec3;
use rcfd_fv::compressible::to_prim;
use rcfd_fv::compressible::CompBc;
use rcfd_fv::compressible::CompSettings;
use rcfd_fv::compressible::CompressibleSolver;
use rcfd_fv::compressible::Gas;
use rcfd_fv::compressible::Prim;
use rcfd_fv::sponge::rate_max_for_reflection;
use rcfd_fv::FvGeometry;
use rcfd_mesh::gen::box_2d;
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::Mesh;
use std::f64::consts::PI;
use std::sync::Arc;

pub const AIR: Gas = Gas { gamma: 1.4 };

pub const GAMMA: f64 = 1.4;

/// Ambient pressure: with `rho0 = 1` the sound speed is 1.
pub const P0: f64 = 1.0 / 1.4;

/// Perturbation amplitude of the waves.
pub const EPS: f64 = 1e-4 * P0;

/// Width of the Gaussian pulses.
pub const W: f64 = 0.04;

/// Cell size of the reflection checks.
pub const DX: f64 = 0.005;

/// The registered layer (ADR 0237 D7): thickness, exponent, two-way attenuation at normal incidence.
pub const LAYER: f64 = 0.2;

pub const EXPONENT: f64 = 2.0;

pub const R0: f64 = 1e-6;

/// The acceptance limit of F-331.
pub const LIMIT: f64 = 0.01;

pub fn ambient() -> Prim {
    Prim {
        rho: 1.0,
        u: [0.0; 3],
        p: P0,
    }
}

/// Superposition of exact isentropic simple waves: each part is a pressure perturbation travelling along a unit vector.
pub fn superpose(parts: &[(f64, [f64; 3])]) -> Prim {
    let mut u = [0.0; 3];
    let mut dp_sum = 0.0;
    for &(dp, d) in parts {
        let a = ((P0 + dp) / P0).powf((GAMMA - 1.0) / (2.0 * GAMMA));
        let v = 2.0 * (a - 1.0) / (GAMMA - 1.0);
        for k in 0..3 {
            u[k] += v * d[k];
        }
        dp_sum += dp;
    }
    Prim {
        rho: ((P0 + dp_sum) / P0).powf(1.0 / GAMMA),
        u,
        p: P0 + dp_sum,
    }
}

pub fn gauss(xi: f64) -> f64 {
    (-(xi / W).powi(2)).exp()
}

pub fn solver(nx: usize, ny: usize, lx: f64, ly: f64, init: impl Fn([f64; 3]) -> Prim) -> CompressibleSolver {
    let mesh = Arc::new(box_2d(nx, ny, lx, ly, false, false).unwrap());
    let geom = FvGeometry::new(mesh).unwrap();
    CompressibleSolver::new(geom, AIR, CompSettings::default(), init).unwrap()
}

pub fn pressure(s: &CompressibleSolver, cell: usize) -> f64 {
    to_prim(s.gas, &s.u[cell]).p
}

/// The cells of the column with the centre `x`, sorted by `y`.
pub fn column(s: &CompressibleSolver, x: f64) -> Vec<usize> {
    let cc = s.geom.mesh.cell_centres();
    let mut v: Vec<usize> = (0..cc.len()).filter(|&c| (cc[c][0] - x).abs() < 0.2 * DX).collect();
    v.sort_by(|&a, &b| cc[a][1].total_cmp(&cc[b][1]));
    assert!(!v.is_empty(), "no cell at x = {x}");
    v
}

pub const THOMPSON: CompBc = CompBc::NonReflecting { p: P0, sigma: 0.0 };

/// The periodic, zero-mean train of set-up D (ADR 0237) in a duct of height `h`: two families of plane Gaussian pulses
/// along `(cos, +sin)` and `(cos, -sin)`, period `2 h sin` along each direction.
pub fn train(x: [f64; 3], theta: f64, h: f64) -> Prim {
    let (c, s) = (theta.cos(), theta.sin());
    let lam = 2.0 * h * s;
    let mean = W * std::f64::consts::PI.sqrt() / lam;
    let g = |xi: f64| {
        let r = xi - lam * (xi / lam).round();
        (-1..=1).map(|m| gauss(r - m as f64 * lam)).sum::<f64>() - mean
    };
    superpose(&[
        (EPS * g(x[0] * c + x[1] * s), [c, s, 0.0]),
        (EPS * g(x[0] * c - x[1] * s), [c, -s, 0.0]),
    ])
}

/// One row of the table of set-up D.
pub struct Duct {
    pub theta_deg: f64,
    pub h: f64,
    pub ny: usize,
    pub t_s: f64,
    pub t_end: f64,
    pub x_i: f64,
    pub nx: usize,
    pub nx_ref: usize,
}

pub const D30: Duct = Duct {
    theta_deg: 30.0,
    h: 0.64,
    ny: 128,
    t_s: 0.84,
    t_end: 1.53,
    x_i: 1.75,
    nx: 390,
    nx_ref: 660,
};

pub const D45: Duct = Duct {
    theta_deg: 45.0,
    h: 0.455,
    ny: 91,
    t_s: 1.05,
    t_end: 1.75,
    x_i: 1.95,
    nx: 430,
    nx_ref: 740,
};

pub const D60: Duct = Duct {
    theta_deg: 60.0,
    h: 0.37,
    ny: 74,
    t_s: 1.58,
    t_end: 2.28,
    x_i: 2.5,
    nx: 540,
    nx_ref: 960,
};

/// The antiderivative with zero mean of the periodic, zero-mean train profile, on the reduced coordinate `r` in
/// `[-lam/2, lam/2]`: Simpson's rule with 256 intervals for the Gaussian, minus `mean r`.
pub fn train_antiderivative(r: f64, mean: f64) -> f64 {
    let n = 256;
    let h = r / n as f64;
    let mut sum = gauss(0.0) + gauss(r);
    for i in 1..n {
        sum += if i % 2 == 1 { 4.0 } else { 2.0 } * gauss(i as f64 * h);
    }
    sum * h / 3.0 - mean * r
}

/// DR8 of ADR 0237 (amendment 1) at `t = 0`: the linear state of the train of set-up D at the point `x` and the memory
/// `Q` there. `layer_front` is the front of the registered matched layer, or `None` for a run without a layer (then the
/// state is the plain train and `Q = 0`).
pub fn train_in_layer(x: [f64; 3], theta: f64, h: f64, layer_front: Option<f64>) -> (Prim, f64) {
    let (c, s) = (theta.cos(), theta.sin());
    let lam = 2.0 * h * s;
    let mean = W * std::f64::consts::PI.sqrt() / lam;
    // attenuation and rate at the depth of the point
    let (att, rate) = match layer_front {
        Some(front) if x[0] > front => {
            let rate_max = rate_max_for_reflection(LAYER, 1.0, R0, EXPONENT).unwrap();
            let d = (x[0] - front).min(LAYER);
            let integral = rate_max * LAYER / (EXPONENT + 1.0) * (d / LAYER).powf(EXPONENT + 1.0);
            ((-c * integral).exp(), rate_max * (d / LAYER).powf(EXPONENT))
        }
        _ => (1.0, 0.0),
    };
    let (mut p, mut q, mut v) = (0.0, 0.0, 0.0);
    for sign in [1.0, -1.0] {
        let xi = x[0] * c + sign * x[1] * s;
        let r = xi - lam * (xi / lam).round();
        let g = (-1..=1).map(|m| gauss(r - m as f64 * lam)).sum::<f64>() - mean;
        let p_fam = EPS * att * g;
        let q_fam = -EPS * att * train_antiderivative(r, mean);
        p += p_fam;
        q += q_fam;
        v += sign * s * (p_fam + rate * q_fam);
    }
    // rho0 = c = 1
    let state = Prim {
        rho: 1.0 + p,
        u: [c * p, v, 0.0],
        p: P0 + p,
    };
    (state, if rate > 0.0 { q } else { 0.0 })
}

/// The registered frequency shift (ADR 0248 E5) [1/s].
pub const SHIFT: f64 = 0.25;

/// The acceptance limits of F-341: round-off (clause 1) and 1 percent (clause 2).
pub const ROUND_OFF: f64 = 1e-12;

pub fn geom(m: Mesh) -> FvGeometry {
    FvGeometry::new(Arc::new(m)).unwrap()
}

/// The end test of ADR 0191's library loops, the schedule of ADR 0207.
pub fn ended(time: f64, end: f64) -> bool {
    time >= end - 1e-12 * end.max(1.0)
}

/// The step of ADR 0207's schedule: `max_dt_ale()` clipped to the end time.
pub fn step_to(s: &CompressibleSolver, end: f64) -> f64 {
    s.max_dt_ale().min((end - s.time).max(1e-300))
}

/// The motion of set-up U of ADR 0207 T2 at time `t` (copied from `compressible_ale_f258.rs`).
pub fn u_motion(p: Vec3, t: f64) -> Vec3 {
    let (s1, s2) = ((2.0 * PI * t).sin(), (4.0 * PI * t).sin());
    let bump = 0.01 * s1 * (PI * p[0] / 1.2).sin() * (PI * p[1] / 0.8).sin();
    let q = [p[0] + bump, p[1] + bump];
    let (cx, cy) = (0.6, 0.4);
    let d = [(1.0 + 0.03 * s1) * (q[0] - cx), (1.0 + 0.02 * s2) * (q[1] - cy)];
    let th = 0.05 * s1;
    let (c, s) = (th.cos(), th.sin());
    [
        cx + c * d[0] - s * d[1] + 0.02 * s1,
        cy + s * d[0] + c * d[1] + 0.01 * s2,
        p[2],
    ]
}

pub fn moved(mesh0: &Mesh, f: impl Fn(Vec3) -> Vec3) -> FvGeometry {
    let points: Vec<Vec3> = mesh0.points().iter().map(|&p| f(p)).collect();
    geom(moved_mesh(mesh0, points).unwrap())
}

/// Superposition of exact isentropic simple waves (ADR 0237): each part a pressure perturbation along a unit vector.
pub fn simple_wave(dp: f64, d: Vec3) -> Prim {
    let a = ((P0 + dp) / P0).powf((GAMMA - 1.0) / (2.0 * GAMMA));
    let v = 2.0 * (a - 1.0) / (GAMMA - 1.0);
    Prim {
        rho: ((P0 + dp) / P0).powf(1.0 / GAMMA),
        u: vec3::scale(d, v),
        p: P0 + dp,
    }
}
