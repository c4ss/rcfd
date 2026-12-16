//! F-396 (ADR 1115): the flap-lag miss of the solid beam shown to be the slenderness of the clause (G1 to G6, NC1), and the
//! opt-in Rayleigh-quotient eigenvalues of `RotatingPart::modes` (Q1 to Q3, NC2). The set-ups are copies of those of
//! `si_rotating_flap_lag.rs` (ADR 0408) with the mesh and the section as parameters.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::hex20::upgrade_to_hex20;
use rcfd_fem::modal::{modal_analysis, ModalOptions, ModalResult};
use rcfd_fem::rotating::{RotatingOptions, RotatingPart, SpeedModes};
use rcfd_fem::{Constraint, Material, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use rcfd_linalg::CsrMatrix;

/// Measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value > limit;
        println!(
            "{name}: {value:.4e} (limit > {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} <= {limit:e}"));
        }
    }
    fn below(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value < limit;
        println!(
            "{name}: {value:.4e} (limit < {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} >= {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool) {
        println!("{name}: {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(name.to_string());
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

const E: f64 = 2.0e11;
const RHO: f64 = 7850.0;
const AXIS: Vec3 = [0.0, 0.0, 1.0];
const ORIGIN: Vec3 = [0.0; 3];
/// ADR 0403 arithmetic 3: `f_x = (h^2/12)(4.6478/L^2)` at `L/h = 20`.
const FX20: f64 = 9.683e-4;

/// A square radial beam of length 1 and side `h`, Hex20, `n` elements along and `k` across, clamped at x = 0.
fn beam(h: f64, n: usize, k: usize) -> SolidModel {
    let base = hex_box([0.0, -h / 2.0, -h / 2.0], [1.0, h, h], [n, k, k]).unwrap();
    let mesh = upgrade_to_hex20(&base).unwrap().0;
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(E, 0.0, RHO, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    m
}

fn options() -> RotatingOptions {
    RotatingOptions::new(4).modal(
        ModalOptions::new(4)
            .residual_test(ResidualTest::Backward)
            .tolerance(1e-12),
    )
}

/// `phi^T M_c phi / phi^T M phi`: the share of the kinetic energy in component `c`.
fn share(model: &SolidModel, m: &CsrMatrix, phi: &[f64], c: usize) -> f64 {
    let dofs = model.dof_map();
    let (mut part, mut all) = (0.0, 0.0);
    for r in 0..m.n {
        let rc = dofs.node_component(r).unwrap().1;
        for p in m.row_ptr[r]..m.row_ptr[r + 1] {
            let v = m.val[p] * phi[r] * phi[m.col[p]];
            all += v;
            if rc == c {
                part += v;
            }
        }
    }
    part / all
}

fn modes_of(s: SpeedModes) -> ModalResult {
    match s {
        SpeedModes::Modes(r) => r,
        SpeedModes::LossOfStiffness(l) => panic!("unexpected loss of stiffness {l:?}"),
    }
}

/// `(d, f_x,h)` at `0.2 omega_0`: `d = (lambda_flap - lambda_lag)/Omega^2`, flap the lowest mode with a z share above 0.5,
/// lag the lowest with a y share above 0.5, `f_x,h` the x share of the flap mode.
fn flap_lag(model: &SolidModel, options: &RotatingOptions) -> (f64, f64) {
    let part = RotatingPart::new(model, AXIS, ORIGIN, options).unwrap();
    let rest = modes_of(part.modes(0.0).unwrap());
    let omega = 0.2 * rest.eigenvalues[0].sqrt();
    let r = modes_of(part.modes(omega).unwrap());
    let pick = |c: usize| {
        (0..r.modes.len())
            .find(|&i| share(model, part.mass(), &r.modes[i], c) > 0.5)
            .unwrap_or_else(|| panic!("no mode with a share above 0.5 in component {c}"))
    };
    let (f, l) = (pick(2), pick(1));
    let d = (r.eigenvalues[f] - r.eigenvalues[l]) / (omega * omega);
    let fx = share(model, part.mass(), &r.modes[f], 0);
    println!(
        "  Omega = {omega:.6} rad/s, d = {d:.10}, f_x,h = {fx:.6e}, 1 - 2 f_x,h = {:.10}",
        1.0 - 2.0 * fx
    );
    (d, fx)
}

#[test]
fn g1_g2_g3_refined_mesh_slenderness_20() {
    let mut ck = Checks::new();
    println!("F (20 x 2 x 2):");
    let (df, _) = flap_lag(&beam(0.05, 20, 2), &options());
    println!("R (40 x 4 x 4):");
    let (dr, fxr) = flap_lag(&beam(0.05, 40, 4), &options());
    ck.above("G1 R abs(d - 1)", (dr - 1.0).abs(), 1e-4);
    ck.at_most(
        "G2 F abs((1 - d)/(2 f_x) - 1)",
        ((1.0 - df) / (2.0 * FX20) - 1.0).abs(),
        5e-2,
    );
    ck.at_most(
        "G2 R abs((1 - d)/(2 f_x) - 1)",
        ((1.0 - dr) / (2.0 * FX20) - 1.0).abs(),
        5e-2,
    );
    ck.at_most("G3 R abs(d - (1 - 2 f_x,h))", (dr - (1.0 - 2.0 * fxr)).abs(), 1e-4);
    ck.finish();
}

#[test]
fn g4_g5_g6_nc1_solid_of_slenderness_200() {
    let mut ck = Checks::new();
    let t = beam(0.005, 200, 2);
    println!("T (200 x 2 x 2, L/h = 200):");
    let (d, fx) = flap_lag(&t, &options());
    ck.at_most("G4 T abs(d - 1)", (d - 1.0).abs(), 1e-4);
    ck.at_most("G5 T abs(d - (1 - 2 f_x,h))", (d - (1.0 - 2.0 * fx)).abs(), 1e-4);
    ck.at_most("G6 T abs(f_x,h/9.683e-6 - 1)", (fx / (FX20 * 1e-2) - 1.0).abs(), 5e-2);
    println!("T, spin softening off:");
    let (d0, _) = flap_lag(&t, &options().spin_softening(false));
    ck.below("NC1 T no softening abs(d)", d0.abs(), 1e-3);
    ck.finish();
}

fn same_bits(a: &ModalResult, b: &ModalResult) -> bool {
    let v = |x: &[f64], y: &[f64]| x.len() == y.len() && x.iter().zip(y).all(|(p, q)| p.to_bits() == q.to_bits());
    v(&a.eigenvalues, &b.eigenvalues)
        && v(&a.frequencies, &b.frequencies)
        && v(&a.residuals, &b.residuals)
        && a.modes.len() == b.modes.len()
        && a.modes.iter().zip(&b.modes).all(|(p, q)| v(p, q))
        && a.iterations == b.iterations
        && a.shift.to_bits() == b.shift.to_bits()
        && a.sturm == b.sturm
        && a.unknowns == b.unknowns
        && a.rigid_free == b.rigid_free
}

/// Everything but the eigenvalues and frequencies, by bits.
fn same_but_values(a: &ModalResult, b: &ModalResult) -> bool {
    let v = |x: &[f64], y: &[f64]| x.len() == y.len() && x.iter().zip(y).all(|(p, q)| p.to_bits() == q.to_bits());
    v(&a.residuals, &b.residuals)
        && a.modes.len() == b.modes.len()
        && a.modes.iter().zip(&b.modes).all(|(p, q)| v(p, q))
        && a.iterations == b.iterations
        && a.shift.to_bits() == b.shift.to_bits()
}

/// `phi^T A phi / phi^T B phi`.
fn quotient(a: &CsrMatrix, b: &CsrMatrix, phi: &[f64]) -> f64 {
    let (mut ap, mut bp) = (vec![0.0; a.n], vec![0.0; b.n]);
    a.matvec(phi, &mut ap);
    b.matvec(phi, &mut bp);
    let num: f64 = phi.iter().zip(&ap).map(|(x, y)| x * y).sum();
    let den: f64 = phi.iter().zip(&bp).map(|(x, y)| x * y).sum();
    num / den
}

#[test]
fn q1_q2_q3_nc2_rayleigh_eigenvalues() {
    let mut ck = Checks::new();
    let f = beam(0.05, 20, 2);
    let off = RotatingPart::new(&f, AXIS, ORIGIN, &options()).unwrap();
    let def = RotatingPart::new(&f, AXIS, ORIGIN, &options().rayleigh_eigenvalues(false)).unwrap();
    let on = RotatingPart::new(&f, AXIS, ORIGIN, &options().rayleigh_eigenvalues(true)).unwrap();
    let rest = modes_of(off.modes(0.0).unwrap());
    let omega = 0.2 * rest.eigenvalues[0].sqrt();
    let mut largest_change: f64 = 0.0;
    for w in [0.0, omega] {
        let r_off = modes_of(off.modes(w).unwrap());
        let r_def = modes_of(def.modes(w).unwrap());
        let r_on = modes_of(on.modes(w).unwrap());
        let k = on.operator(w);
        let q1 = (0..r_on.modes.len())
            .map(|i| (r_on.eigenvalues[i] / quotient(&k, on.mass(), &r_on.modes[i]) - 1.0).abs())
            .fold(0.0, f64::max);
        ck.at_most(&format!("Q1 speed {w:.4}: max abs(lambda/rho - 1)"), q1, 1e-12);
        ck.holds(
            &format!("Q2 speed {w:.4}: option off equals the default by bits"),
            same_bits(&r_off, &r_def),
        );
        if w == 0.0 {
            let m = modal_analysis(&f, &options().modal).unwrap();
            ck.holds(
                "Q2 speed 0: option off equals modal_analysis by bits",
                same_bits(&r_def, &m),
            );
        }
        ck.holds(
            &format!("Q3 speed {w:.4}: on and off equal but for the values, by bits"),
            same_but_values(&r_on, &r_off),
        );
        let q3 = (0..r_on.eigenvalues.len())
            .map(|i| (r_on.eigenvalues[i] / r_off.eigenvalues[i] - 1.0).abs())
            .fold(0.0, f64::max);
        for i in 0..r_on.eigenvalues.len() {
            println!(
                "  speed {w:.4} mode {i}: off {:.17e}, on {:.17e}",
                r_off.eigenvalues[i], r_on.eigenvalues[i]
            );
        }
        ck.at_most(&format!("Q3 speed {w:.4}: max abs(lambda_on/lambda_off - 1)"), q3, 1e-8);
        largest_change = largest_change.max(q3);
    }
    let rq = on.rest_quotients().unwrap();
    let q1b = rq
        .iter()
        .map(|q| (q.eigenvalue / q.quotient - 1.0).abs())
        .fold(0.0, f64::max);
    ck.at_most(
        "Q1b speed 0: max abs(lambda/quotient - 1) against rest_quotients",
        q1b,
        1e-12,
    );
    ck.above("NC2 max abs(lambda_on/lambda_off - 1)", largest_change, 0.0);
    ck.finish();
}
