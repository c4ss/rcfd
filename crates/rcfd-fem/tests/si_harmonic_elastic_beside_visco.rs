//! F-1018 (ADR 0917): the direct harmonic solve of a strip whose clamped half is an elastic Hex8 block on an opted
//! formulation (BBar, Incompatible) with a constant loss factor, beside a viscoelastic Full block of unequal weights, against
//! the modal route (the damped modes at the reference frequency on a basis of all modes but the highest, summed here).
//! Checks A0, A1-I, A1-B, A2, N1, N2, N3 and the observation O-B of the registration. Every aggregated value is required
//! finite before it is compared. The helpers are copies of those of `si_hex8x_linear.rs` (existing tests are not edited).

use rcfd_fem::builders::hex_box;
use rcfd_fem::damped::{damped_modes, DampedModes, DampedOptions};
use rcfd_fem::harmonic::HarmonicLoad;
use rcfd_fem::harmonic_direct::{DirectHarmonic, DirectHarmonicOptions, LossFactor};
use rcfd_fem::mass::consistent;
use rcfd_fem::material::PronyTerm;
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::{BlockProperty, Constraint, ElementKind, Load, Material, SolidFormulation, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;

const E_MOD: f64 = 2.0e11;
const OMEGA: f64 = 50.0;
const ETA: f64 = 0.05;
const BASIS: usize = 119;

/// Measured values against their limits; every value is printed, the test fails at the end if any missed. A value that is
/// not finite misses.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn below(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value < limit;
        println!(
            "{name}: {value:.4e} (limit < {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} >= {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value > limit;
        println!(
            "{name}: {value:.6e} (limit > {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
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
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

/// The largest of finite values; NaN if any is not finite (so that the check misses).
fn worst<I: IntoIterator<Item = f64>>(values: I) -> f64 {
    let mut w = 0.0f64;
    for v in values {
        if !v.is_finite() {
            return f64::NAN;
        }
        w = w.max(v);
    }
    w
}

fn steel() -> Material {
    Material::isotropic_elastic(E_MOD, 0.3, 7850.0, 1.2e-5).unwrap()
}

/// One Prony term of unequal weights (shear 0.3, bulk 0.1) with `tau = 1 / omega`, on the steel base.
fn visco() -> Material {
    Material::viscoelastic(steel(), vec![PronyTerm::new(0.3, 0.1, 1.0 / OMEGA).unwrap()], None).unwrap()
}

/// The strip `[0, 2] x [0, 0.1] x [0, 0.1]` of 10 Hex8 in two blocks: block 0 (elements 0 to 4, set `e`, elastic) on the
/// formulation `f`, block 1 (elements 5 to 9, set `v`, viscoelastic) on Full; `xmin` clamped, `[0, 0, -1e3]` on each
/// `xmax` node.
fn mixed_model(f: SolidFormulation) -> SolidModel {
    let base = hex_box([0.0; 3], [2.0, 0.1, 0.1], [10, 1, 1]).unwrap();
    let conn = base.blocks()[0].connectivity().to_vec();
    assert_eq!(conn.len(), 80);
    let mut mesh = SolidMesh::new(base.nodes().to_vec()).unwrap();
    mesh.add_block(ElementKind::Hex8, conn[..40].to_vec()).unwrap();
    mesh.add_block(ElementKind::Hex8, conn[40..].to_vec()).unwrap();
    if f != SolidFormulation::Full {
        mesh.set_block_property(0, BlockProperty::solid(f)).unwrap();
    }
    mesh.add_element_set("e", (0..5).collect()).unwrap();
    mesh.add_element_set("v", (5..10).collect()).unwrap();
    for set in ["xmin", "xmax"] {
        mesh.add_node_set(set, base.node_set(set).unwrap().to_vec()).unwrap();
    }
    let mut m = SolidModel::new(mesh);
    m.add_material("e", steel()).unwrap();
    m.add_material("v", visco()).unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    m.add_load(Load::nodal_force("xmax", [0.0, 0.0, -1.0e3])).unwrap();
    m
}

/// A complex vector as its real and imaginary parts.
struct Cv {
    re: Vec<f64>,
    im: Vec<f64>,
}

/// The direct route: `(K' + i H - omega^2 M) X = F`.
fn direct(m: &SolidModel) -> Cv {
    let d = DirectHarmonic::new(m, &DirectHarmonicOptions::new().loss_factor("e", LossFactor::Constant(ETA))).unwrap();
    let r = d.response(&HarmonicLoad::from_model(m).unwrap(), OMEGA).unwrap();
    Cv { re: r.re, im: r.im }
}

/// The damped modes at the reference frequency `OMEGA` on a basis of `BASIS` modes, with or without the loss factor of `e`.
fn modes(m: &SolidModel, with_eta: bool) -> DampedModes {
    let modal = ModalOptions::new(BASIS)
        .tolerance(1e-12)
        .residual_test(ResidualTest::Backward);
    let mut o = DampedOptions::with_modal(modal).viscoelastic_reference(OMEGA, None);
    if with_eta {
        o = o.loss_factor("e", LossFactor::Constant(ETA));
    }
    damped_modes(m, &o).unwrap()
}

/// The modal route: `X = sum_j psi_j (psi_j^T F) / ((mu_j - omega^2) psi_j^T M psi_j)`, `mu_j = -lambda_j^2`, plain
/// transposes (the complex symmetric pencil).
fn modal_sum(m: &SolidModel, d: &DampedModes) -> Cv {
    let f = HarmonicLoad::from_model(m).unwrap();
    let f = f.re();
    let mass = consistent(m).unwrap();
    let n = f.len();
    let (mut xr, mut xi) = (vec![0.0; n], vec![0.0; n]);
    for mode in &d.modes {
        let pr: Vec<f64> = mode.shape.iter().map(|c| c.re).collect();
        let pi: Vec<f64> = mode.shape.iter().map(|c| c.im).collect();
        assert_eq!(pr.len(), n);
        let (mut mr, mut mi) = (vec![0.0; n], vec![0.0; n]);
        mass.matvec(&pr, &mut mr);
        mass.matvec(&pi, &mut mi);
        // b = psi^T M psi, g = psi^T F
        let (mut br, mut bi, mut gr, mut gi) = (0.0, 0.0, 0.0, 0.0);
        for k in 0..n {
            br += pr[k] * mr[k] - pi[k] * mi[k];
            bi += pr[k] * mi[k] + pi[k] * mr[k];
            gr += pr[k] * f[k];
            gi += pi[k] * f[k];
        }
        let (lr, li) = (mode.eigenvalue.re, mode.eigenvalue.im);
        // mu - omega^2 = -lambda^2 - omega^2
        let (ar, ai) = (-(lr * lr - li * li) - OMEGA * OMEGA, -2.0 * lr * li);
        // den = (mu - omega^2) b
        let (dr, di) = (ar * br - ai * bi, ar * bi + ai * br);
        let den = dr * dr + di * di;
        // c = g / den
        let (cr, ci) = ((gr * dr + gi * di) / den, (gi * dr - gr * di) / den);
        for k in 0..n {
            xr[k] += pr[k] * cr - pi[k] * ci;
            xi[k] += pr[k] * ci + pi[k] * cr;
        }
    }
    Cv { re: xr, im: xi }
}

/// `max_i |x_i - y_i| / max_i |y_i|`, complex modulus.
fn rel(x: &Cv, y: &Cv) -> f64 {
    assert_eq!(x.re.len(), y.re.len());
    let ymax = worst((0..y.re.len()).map(|i| y.re[i].hypot(y.im[i])));
    worst((0..y.re.len()).map(|i| (x.re[i] - y.re[i]).hypot(x.im[i] - y.im[i]) / ymax))
}

/// Row A2 for the two routes of A1; printed only for the routes of the controls.
fn complete(ch: &mut Checks, tag: &str, d: &DampedModes, row: bool) {
    let ok = d.basis == BASIS && d.modes.len() == BASIS && d.oscillating == BASIS && d.non_oscillating == 0;
    let detail = format!(
        "basis {}, modes {}, oscillating {}, non-oscillating {}",
        d.basis,
        d.modes.len(),
        d.oscillating,
        d.non_oscillating
    );
    if row {
        ch.holds(
            &format!("A2 {tag} basis {BASIS}, {BASIS} modes reported, none non-oscillating"),
            ok,
            &detail,
        );
    } else {
        println!("{tag} (printed, not a row): {detail}");
    }
}

#[test]
fn c1_c2_direct_harmonic_elastic_block_beside_viscoelastic_against_modal_route() {
    let mut ch = Checks::new();
    let inc = mixed_model(SolidFormulation::Incompatible);
    let bbar = mixed_model(SolidFormulation::BBar);
    let full = mixed_model(SolidFormulation::Full);

    let xd_inc = direct(&inc);
    let xd_bbar = direct(&bbar);
    let xd_full = direct(&full);

    for (tag, m, xd) in [("Incompatible", &inc, &xd_inc), ("BBar", &bbar, &xd_bbar)] {
        let d = modes(m, true);
        complete(&mut ch, tag, &d, true);
        ch.below(
            &format!("A0 {tag} omega / sqrt(lambda_1)"),
            OMEGA / d.omegas[0],
            0.6,
        );
        let xm = modal_sum(m, &d);
        let id = if tag == "BBar" { "A1-B" } else { "A1-I" };
        ch.at_most(
            &format!("{id} {tag} max |X_direct - X_modal| / max |X_modal|"),
            rel(xd, &xm),
            1e-3,
        );
    }

    ch.above(
        "N3 Incompatible direct against Full direct (the branch takes the formulation)",
        rel(&xd_inc, &xd_full),
        1e-2,
    );
    let dm_full = modes(&full, true);
    complete(&mut ch, "Full (control N1)", &dm_full, false);
    ch.above(
        "N1 Incompatible direct against the modal route with block 0 Full",
        rel(&xd_inc, &modal_sum(&full, &dm_full)),
        1e-2,
    );
    let dm_noeta = modes(&inc, false);
    complete(&mut ch, "Incompatible without eta (control N2)", &dm_noeta, false);
    ch.above(
        "N2 Incompatible direct against the modal route without the loss factor of e",
        rel(&xd_inc, &modal_sum(&inc, &dm_noeta)),
        5e-3,
    );
    println!(
        "O-B BBar direct against Full direct (observation): {:.4e}",
        rel(&xd_bbar, &xd_full)
    );
    ch.finish();
}
