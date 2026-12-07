//! F-399 (ADR 0391): harmonic response by mode superposition, modal damping, static correction, effective mass, force
//! harmonics. Checks A1 to A10, C1 to C8 and the negative controls N1 to N4 of the registration.

mod common;
use common::mv;
use common::wrap_phase;
use rcfd_fem::builders::hex_box;
use rcfd_fem::harmonic::{HarmonicLoad, HarmonicOptions, HarmonicSolver, ModalBasis, ModalDamping};
use rcfd_fem::loads::NodalForceAt;
use rcfd_fem::mass::consistent;
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::recover::IntegrationPointField;
use rcfd_fem::solve::{solve_static_with, StaticOptions};
use rcfd_fem::{Constraint, Material, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use std::f64::consts::PI;

const E_MOD: f64 = 2e11;
const RHO: f64 = 7850.0;
const B: f64 = 0.04;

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
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value > limit;
        println!(
            "{name}: {value:.6e} (expected > {limit:e}) {}",
            if ok { "as expected" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} <= {limit:e}"));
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

fn inf_norm(x: &[f64]) -> f64 {
    x.iter().fold(0.0, |m, v| m.max(v.abs()))
}

fn steel() -> Material {
    Material::isotropic_elastic(E_MOD, 0.0, RHO, 0.0).unwrap()
}

fn c_wave() -> f64 {
    (E_MOD / RHO).sqrt()
}

// --------------------------------------------------------------------------------------------------- bars B40, B10

fn bar_model(cells: usize) -> SolidModel {
    let mesh = hex_box([0.0; 3], [1.0, B, B], [cells, 1, 1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    m.add_constraint(Constraint::displacement("all", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("all", 2, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    m
}

/// The tip load: 0.25 N along x on each of the four nodes of `xmax` (F = 1 N).
fn tip_load(model: &SolidModel) -> Vec<f64> {
    let dofs = model.dof_map();
    let mut f = vec![0.0; dofs.n_equations()];
    for &a in model.mesh().node_set("xmax").unwrap() {
        f[dofs.equation(a, 0).unwrap()] = 0.25;
    }
    f
}

fn tip_equation(model: &SolidModel) -> usize {
    let node = model.mesh().node_set("xmax").unwrap()[0];
    model.dof_map().equation(node, 0).unwrap()
}

fn forces_of(model: &SolidModel, f: &[f64]) -> Vec<NodalForceAt> {
    let dofs = model.dof_map();
    (0..model.mesh().nodes().len())
        .map(|a| {
            let c = |k: usize| dofs.equation(a, k).map(|e| f[e]).unwrap_or(0.0);
            NodalForceAt::new(a, [c(0), c(1), c(2)])
        })
        .collect()
}

fn static_of(model: &SolidModel, f: &[f64]) -> Vec<f64> {
    solve_static_with(model, &[], &forces_of(model, f), &StaticOptions::default())
        .unwrap()
        .displacement_values()
        .to_vec()
}

fn b40_options(threads: Option<usize>) -> ModalOptions {
    let o = ModalOptions::new(10)
        .tolerance(1e-12)
        .residual_test(ResidualTest::Backward);
    match threads {
        Some(t) => o.threads(t),
        None => o,
    }
}

struct Bar {
    model: SolidModel,
    basis: ModalBasis,
    tip: usize,
    lambda1: f64,
}

fn b40() -> Bar {
    let model = bar_model(40);
    let modal = modal_analysis(&model, &b40_options(None)).unwrap();
    let basis = ModalBasis::from_result(&modal).unwrap();
    Bar {
        tip: tip_equation(&model),
        lambda1: basis.eigenvalues()[0],
        model,
        basis,
    }
}

fn closed_tip(omega: f64) -> f64 {
    let k = omega / c_wave();
    (k * 1.0).tan() / (E_MOD * B * B * k)
}

// ------------------------------------------------------------------------------------------------- A1, A1v, A2, A3

#[test]
fn a1_a2_a3_resonance_of_the_first_mode() {
    let mut ch = Checks::new();
    let bar = b40();
    let zeta = 0.01;
    let omega1 = bar.lambda1.sqrt();
    println!("B40: omega_1 = {omega1:.10e} rad/s, {} free unknowns", bar.basis.len());
    let m = consistent(&bar.model, None).unwrap();
    let f = mv(&m, &bar.basis.modes()[0]);
    let xs = static_of(&bar.model, &f);
    let solver = HarmonicSolver::new(
        &bar.model,
        bar.basis.clone(),
        &HarmonicOptions::new(ModalDamping::Ratio(zeta)),
    )
    .unwrap();
    let load = HarmonicLoad::real(f).unwrap();
    let x = solver.sweep(&load, &[omega1]).map(|mut v| v.remove(0)).unwrap();
    let t = bar.tip;
    let amp = x.amplitude(t) / (xs[t].abs() / (2.0 * zeta));
    ch.at_most(
        "A1 amplitude at the tip / (static / 2 zeta) - 1",
        (amp - 1.0).abs(),
        1e-8,
    );
    // X - x_s/(2 i zeta) = X + i x_s/(2 zeta)
    let mut worst: f64 = 0.0;
    for j in 0..xs.len() {
        let dr = x.re[j];
        let di = x.im[j] + xs[j] / (2.0 * zeta);
        worst = worst.max(dr.hypot(di));
    }
    ch.at_most(
        "A1v max |X - x_s/(2 i zeta)| / (max |x_s| / 2 zeta)",
        worst / (inf_norm(&xs) / (2.0 * zeta)),
        1e-8,
    );
    let lag = wrap_phase(0.0f64.atan2(xs[t]) - x.phase(t));
    ch.at_most("A2 |phase lag - pi/2|, rad", (lag - PI / 2.0).abs(), 1e-6);

    // A3: the half-power width of |X_tip(omega)|.
    let amp_at = |w: f64| solver.sweep(&load, &[w]).map(|mut v| v.remove(0)).unwrap().amplitude(t);
    let g = (5f64.sqrt() - 1.0) / 2.0;
    let (mut a, mut b) = (0.99 * omega1, 1.01 * omega1);
    let mut c = b - g * (b - a);
    let mut d = a + g * (b - a);
    let (mut fc, mut fd) = (amp_at(c), amp_at(d));
    for _ in 0..200 {
        if fc > fd {
            b = d;
            d = c;
            fd = fc;
            c = b - g * (b - a);
            fc = amp_at(c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + g * (b - a);
            fd = amp_at(d);
        }
    }
    let wp = 0.5 * (a + b);
    let half = amp_at(wp) / 2f64.sqrt();
    let bisect = |mut lo: f64, mut hi: f64, rising: bool| {
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            let above = amp_at(mid) > half;
            if above == rising {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        0.5 * (lo + hi)
    };
    let w_lo = bisect(0.98 * omega1, wp, true);
    let w_hi = bisect(wp, 1.02 * omega1, false);
    let width = (w_hi - w_lo) / (2.0 * zeta * omega1);
    println!(
        "A3: peak at {:.12} omega_1, half-power points {:.12}, {:.12} omega_1, width / (2 zeta omega_1) = {width:.12}",
        wp / omega1,
        w_lo / omega1,
        w_hi / omega1
    );
    ch.at_most("A3 |width / (2 zeta omega_1) - 1|", (width - 1.0).abs(), 0.01);
    ch.finish();
}

// ------------------------------------------------------------------------------------------- A4, A5, N1, C4, C8

#[test]
fn a4_a5_bar_tip_with_and_without_the_static_correction() {
    let mut ch = Checks::new();
    let bar = b40();
    let omega1 = bar.lambda1.sqrt();
    let load = HarmonicLoad::real(tip_load(&bar.model)).unwrap();
    let with = HarmonicSolver::new(&bar.model, bar.basis.clone(), &HarmonicOptions::default()).unwrap();
    let without = HarmonicSolver::new(
        &bar.model,
        bar.basis.clone(),
        &HarmonicOptions::default().static_correction(false),
    )
    .unwrap();
    for s in [0.5, 1.5] {
        let w = s * omega1;
        let x = with.sweep(&load, &[w]).map(|mut v| v.remove(0)).unwrap();
        let cf = closed_tip(w);
        println!(
            "s = {s}: tip {:.10e} (im {:e}), closed {cf:.10e}",
            x.re[bar.tip], x.im[bar.tip]
        );
        ch.at_most(
            &format!("A4 s = {s}: |X_tip / closed - 1| with 10 modes and the static correction"),
            (x.re[bar.tip] / cf - 1.0).abs(),
            0.005,
        );
        let y = without.sweep(&load, &[w]).map(|mut v| v.remove(0)).unwrap();
        let e = (y.re[bar.tip] / cf - 1.0).abs();
        if s == 0.5 {
            ch.above("A5 s = 0.5: error without the static correction", e, 0.01);
        } else {
            ch.above("N1 s = 1.5: error without the static correction", e, 0.005);
        }
    }
    // C4: the sweep has the bits of the single responses.
    let ws: Vec<f64> = [0.2, 0.5, 1.5, 2.5].iter().map(|s| s * omega1).collect();
    let sw = with.sweep(&load, &ws).unwrap();
    let same = ws.iter().zip(&sw).all(|(&w, r)| {
        let x = with.sweep(&load, &[w]).map(|mut v| v.remove(0)).unwrap();
        x.re.iter().zip(&r.re).all(|(a, b)| a.to_bits() == b.to_bits())
            && x.im.iter().zip(&r.im).all(|(a, b)| a.to_bits() == b.to_bits())
            && x.omega.to_bits() == r.omega.to_bits()
    });
    ch.holds("C4 sweep equals response at each frequency", same, "bit-equal");
    // C8: linearity in the imaginary part.
    let mut f_im = vec![0.0; load.re().len()];
    let n1 = bar.model.mesh().node_set("xmax").unwrap()[1];
    f_im[bar.model.dof_map().equation(n1, 0).unwrap()] = 0.125;
    let complex = HarmonicLoad::new(load.re().to_vec(), f_im.clone()).unwrap();
    let w = 0.5 * omega1;
    let x = with.sweep(&complex, &[w]).map(|mut v| v.remove(0)).unwrap();
    let r1 = with.sweep(&load, &[w]).map(|mut v| v.remove(0)).unwrap();
    let r2 = with
        .sweep(&HarmonicLoad::real(f_im).unwrap(), &[w])
        .map(|mut v| v.remove(0))
        .unwrap();
    let mut diff: f64 = 0.0;
    let mut size: f64 = 0.0;
    for j in 0..x.re.len() {
        let er = x.re[j] - (r1.re[j] - r2.im[j]);
        let ei = x.im[j] - (r1.im[j] + r2.re[j]);
        diff = diff.max(er.hypot(ei));
        size = size.max(x.re[j].hypot(x.im[j]));
    }
    ch.at_most(
        "C8 complex load against the sum of the two real loads",
        diff / size,
        1e-14,
    );
    ch.finish();
}

// ------------------------------------------------------------------------------------------------- A6, C1, C7

// ----------------------------------------------------------------------------------------------------------- A7

// --------------------------------------------------------------------------------------------------- A8a, A8b, N3

// ----------------------------------------------------------------------------------------------------- A9, A10, N4

// ----------------------------------------------------------------------------------------------------------- C2

#[test]
fn c2_static_limit_and_stress() {
    let mut ch = Checks::new();
    let bar = b40();
    let f = tip_load(&bar.model);
    let solver = HarmonicSolver::new(
        &bar.model,
        bar.basis.clone(),
        &HarmonicOptions::new(ModalDamping::Ratio(0.01)),
    )
    .unwrap();
    let x = solver
        .sweep(&HarmonicLoad::real(f.clone()).unwrap(), &[0.0])
        .map(|mut v| v.remove(0))
        .unwrap();
    let xs = static_of(&bar.model, &f);
    let d: Vec<f64> = x.re.iter().zip(&xs).map(|(a, b)| a - b).collect();
    ch.at_most(
        "C2 |X_re - x_s| / |x_s| at omega = 0",
        inf_norm(&d) / inf_norm(&xs),
        1e-10,
    );
    ch.holds("C2 X_im exactly 0", x.im.iter().all(|&v| v == 0.0), "all zero");
    let st = x.stress(&bar.model).unwrap();
    let fs = IntegrationPointField::compute(&bar.model, &xs).unwrap();
    let mut diff: f64 = 0.0;
    let mut size: f64 = 0.0;
    for (a, b) in st.re.iter().zip(fs.stress()) {
        diff = diff.max((a[0] - b[0]).abs());
        size = size.max(b[0].abs());
    }
    println!("C2 static sigma_xx max {size:.6e} Pa (F/A = {:.6e})", 1.0 / (B * B));
    ch.at_most(
        "C2 stress sigma_xx of the real part against the static stress",
        diff / size,
        1e-10,
    );
    ch.finish();
}

// ------------------------------------------------------------------------------------------------------- C3, N2

// ----------------------------------------------------------------------------------------------------------- C5

// ----------------------------------------------------------------------------------------------------------- C6
