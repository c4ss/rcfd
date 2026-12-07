//! F-490 (ADR 0393): the transient integrator on the transformation path (elastic supports, rigid sets) and with prescribed
//! motion histories. Checks B1 to B4, R1, R2, X1 to X7, D1, Q1, Q2 and the negative controls N1 to N3 of the registration.

mod common;
use common::{dot, mv};
use rcfd_fem::builders::hex_box;
use rcfd_fem::mass::consistent;
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::transient::{Integrator, TransientOptions};
use rcfd_fem::{Constraint, ElasticSupport, Material, SolidModel};
use std::f64::consts::PI;

const E_MOD: f64 = 2.0e11;
const RHO: f64 = 7850.0;

// ------------------------------------------------------------------------------------------------- bar B (ADR 0389)

// ------------------------------------------------------------------------------------------------------------ checks

/// A list of measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.6e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn at_least(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value >= limit;
        println!(
            "{name}: {value:.6e} (limit >= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} < {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

// ------------------------------------------------------------------------------------------------ KB: B1 to B4, N3

const K_SPRING: f64 = 5e8;

/// KB of ADR 0384: the bar on an end spring, rollers on ymin and zmin.
fn kb() -> SolidModel {
    let mesh = hex_box([0.0; 3], [1.0, 0.1, 0.1], [20, 1, 1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(E_MOD, 0.0, RHO, 0.0).unwrap())
        .unwrap();
    m.add_support(ElasticSupport::nodal_spring("xmin", 0, K_SPRING / 4.0))
        .unwrap();
    m.add_constraint(Constraint::displacement("ymin", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("zmin", 2, 0.0)).unwrap();
    m
}

/// The relative period error of `q_n` from its zero crossings (ADR 0389 A3).
fn period_error(q: &[f64], dt: f64, period: f64) -> f64 {
    let mut times = Vec::new();
    for n in 0..q.len() - 1 {
        let (a, c) = (q[n], q[n + 1]);
        if a != 0.0 && (a > 0.0) != (c > 0.0) {
            times.push(n as f64 * dt + dt * a / (a - c));
        }
    }
    let tm = 2.0 * (times[times.len() - 1] - times[0]) / (times.len() - 1) as f64;
    tm / period - 1.0
}

#[test]
fn b1_to_b4_n3_spring_bar_free_vibration() {
    let model = kb();
    let modal = modal_analysis(&model, &ModalOptions::new(4)).unwrap();
    let phi = modal.modes[0].clone();
    let omega = modal.eigenvalues[0].sqrt();
    let period = 2.0 * PI / omega;
    let m = consistent(&model, None).unwrap();
    let mp = mv(&m, &phi);
    println!("KB: omega_1 = {omega:.9e} rad/s, f_1 = {:.6} Hz", modal.frequencies[0]);
    let mut ch = Checks::new();
    let mut errors = Vec::new();
    for big_omega in [0.2, 0.1] {
        let dt = big_omega / omega;
        let mut it = Integrator::new(&model, &[], &TransientOptions::new(dt)).unwrap();
        ch.holds(
            "KB is on the transformation path",
            it.transformation().is_some(),
            "transformation",
        );
        it.start(0.0, &phi, &vec![0.0; phi.len()]).unwrap();
        let steps = (100.0 * 2.0 * PI / big_omega).ceil() as u64;
        let (mut q, mut p, mut e) = (Vec::new(), Vec::new(), Vec::new());
        let mut rec = |it: &Integrator| {
            q.push(dot(&mp, &it.displacement().unwrap()));
            p.push(dot(&mp, &it.velocity().unwrap()));
            e.push(it.kinetic_energy().unwrap() + it.strain_energy().unwrap());
        };
        rec(&it);
        for _ in 0..steps {
            it.step().unwrap();
            rec(&it);
        }
        let amp = |i: usize| (q[i] * q[i] + (p[i] / omega) * (p[i] / omega)).sqrt();
        ch.at_most(
            &format!("B1 Omega {big_omega}: |A_N/A_0 - 1| ({steps} steps)"),
            (amp(q.len() - 1) / amp(0) - 1.0).abs(),
            1e-9,
        );
        let e_dev = e.iter().fold(0.0f64, |mm, x| mm.max((x / e[0] - 1.0).abs()));
        ch.at_most(&format!("B3 Omega {big_omega}: max |E_n/E_0 - 1|"), e_dev, 1e-10);
        let err = period_error(&q, dt, period);
        let target = big_omega * big_omega / 12.0;
        ch.at_most(
            &format!("B2 Omega {big_omega}: |e/(Omega^2/12) - 1| (e = {err:.6e})"),
            (err / target - 1.0).abs(),
            0.05,
        );
        let n3 = (err / (big_omega * big_omega / 6.0) - 1.0).abs();
        ch.holds(
            &format!("N3 Omega {big_omega}: against Omega^2/6 {n3:.4e} > 0.05"),
            n3 > 0.05,
            "discriminates",
        );
        errors.push(err);
    }
    ch.at_least("B4 order log2(e(0.2)/e(0.1))", (errors[0] / errors[1]).log2(), 1.9);
    ch.finish();
}

// ------------------------------------------------------------------------------------------ B and RB: R1, R2, N2

// ------------------------------------------------------------------------------------- X: the base-excited oscillator

// ------------------------------------------------------------------------------------------------------- Q1, Q2
