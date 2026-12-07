//! Helpers shared by the particle tests.
#![allow(dead_code)]

use rcfd_core::vec3::Vec3;
use rcfd_fv::particles::*;
use rcfd_mesh::gen::box_mesh;
use rcfd_mesh::gen::Grading;
use rcfd_mesh::Mesh;
use std::sync::Arc;

/// A change of a spec (the refusal lists).
pub type Mutator<T> = Box<dyn Fn(&mut T)>;

pub fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs()
}

pub const D: f64 = 1e-4;

pub const RHO_P: f64 = 2500.0;

pub const RHO_F: f64 = 1.2;

pub const G: f64 = 9.81;

pub fn quiet_box(n: [usize; 3], l: [f64; 3]) -> Arc<Mesh> {
    Arc::new(box_mesh(n, l, [Grading::Uniform; 3]).unwrap())
}

pub fn total(v: &[f64]) -> f64 {
    v.iter().sum()
}

/// Molar gas constant `N_A k` (CODATA, exact).
pub const RU: f64 = 6.022_140_76e23 * 1.380_649e-23;

pub const C_L: f64 = 2200.0;

pub const LV: f64 = 3.2e5;

pub const TB: f64 = 371.5;

pub const PB: f64 = 101_325.0;

pub const P: f64 = 101_325.0;

pub const WF: f64 = 0.1;

pub const WB: f64 = 0.029;

pub const RHO: f64 = 0.5;

pub const LAM: f64 = 0.05;

pub const CPM: f64 = 1100.0;

pub const CPV: f64 = 2500.0;

pub const DIFF: f64 = 3e-5;

pub const DMIN: f64 = 1e-7;

pub const D0: f64 = 5e-5;

pub const N0: f64 = 1000.0;

pub fn spec_e() -> EvaporationSpec {
    EvaporationSpec {
        latent_heat: LV,
        boiling_temperature: TB,
        boiling_pressure: PB,
        pressure: P,
        vapour_molar_mass: WF,
        gas_molar_mass: WB,
        diffusivity: DIFF,
        vapour_cp: CPV,
        min_diameter: DMIN,
        max_step_fraction: 0.1,
    }
}

pub fn x_of(t: f64) -> f64 {
    PB / P * (LV * WF / RU * (1.0 / TB - 1.0 / t)).exp()
}

pub fn y_i(t: f64) -> f64 {
    let x = x_of(t);
    x * WF / (x * WF + (1.0 - x) * WB)
}

pub fn b_m(t: f64, ys: f64) -> f64 {
    (y_i(t) - ys) / (1.0 - y_i(t))
}

/// Geometry P of ADR 0194: the plate `ymin` of `box_mesh([6, 4, 2], [0.06, 0.04, 0.02])`.
pub fn plate() -> Arc<Mesh> {
    Arc::new(box_mesh([6, 4, 2], [0.06, 0.04, 0.02], [Grading::Uniform; 3]).unwrap())
}

/// The streams of ADR 0194 B: (angle [deg], target, rate [1/s]); `U = 20` m/s, `d = 2e-4` m, density 2650.
pub const B_STREAMS: [(f64, Vec3, f64); 3] = [
    (15.0, [0.045, 0.0, 0.005], 1000.0),
    (35.0, [0.035, 0.0, 0.015], 2000.0),
    (90.0, [0.015, 0.0, 0.005], 500.0),
];

/// The data of ADR 0206: incline angle [deg] of geometry G, liquid, design flow, column width and row length, gravity.
pub const THETA_DEG: f64 = 30.0;

pub const MU_L: f64 = 1e-3;

pub const GAMMA: f64 = 5e-4;

pub const W_COL: f64 = 5e-3;

pub const DX: f64 = 5e-3;

/// Station row (local x centre 32.5 mm).
pub const STATION: usize = 6;

pub fn theta() -> f64 {
    THETA_DEG.to_radians()
}

pub fn parcel_mass(p: &Particle) -> f64 {
    p.parcel * p.rho * std::f64::consts::PI * p.d.powi(3) / 6.0
}
