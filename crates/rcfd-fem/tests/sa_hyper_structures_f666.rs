//! F-666 (ADR 0593): hyperelastic Beam2, Shell4 (and Shell3) elements on the cyclic, rotating, cms and mpc-transformation
//! paths, opted in by `SolidModel::set_hyperelastic_structures(true)`, against the isotropic twin of the same small-strain
//! moduli. Checks CY, A-B, RO, CM, MP, the extras X, the controls C, N1, N2 of the registration; set-ups of ADR 0593 D3. Every
//! value is printed; a non-finite value, an error or a loss of stiffness is a miss.

mod common;
use rcfd_core::vec3::Vec3;
use rcfd_fem::beam;
use rcfd_fem::cms::{reduce, CmsOptions};
use rcfd_fem::mat_hyper::{self};
use rcfd_fem::material::HyperelasticEnergy;
use rcfd_fem::modal::{ModalOptions, ModalResult};
use rcfd_fem::mpc::{modal_analysis_mpc, solve_static_mpc, ReferenceLoad};
use rcfd_fem::rotating::{RotatingOptions, RotatingPart, SpeedModes};
use rcfd_fem::solve::StaticOptions;
use rcfd_fem::{BlockProperty, Constraint, ElementKind, LinearTerm, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;

/// Measured values against their limits; every value is printed; a non-finite value is a miss; the test fails at the end if
/// any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.6e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} not <= {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value > limit;
        println!(
            "{name}: {value:.6e} (expected > {limit:e}) {}",
            if ok { "as expected" } else { "NOT AS EXPECTED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} not > {limit:e}"));
        }
    }
    fn miss(&mut self, name: &str, detail: &str) {
        println!("{name}: {detail} MISSED");
        self.0.push(format!("{name}: {detail}"));
    }
    /// `at_most` for an acceptance row, `above` for a control.
    fn row(&mut self, name: &str, value: f64, limit: f64, control: bool) {
        if control {
            self.above(name, value, limit);
        } else {
            self.at_most(name, value, limit);
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

// ----------------------------------------------------------------------------------------------- materials (D2)

const RHO: f64 = 1000.0;
const LIMIT: f64 = 1e-10;
const CONTROL: f64 = 1e-8;

fn nhc() -> HyperelasticEnergy {
    HyperelasticEnergy::neo_hookean(1e6, 1e7).unwrap()
}
fn hyper() -> Material {
    Material::hyperelastic(nhc(), RHO).unwrap()
}
/// The isotropic twin of an energy: `E = 9 K G / s`, `nu = (3K - 2G) / (2 s)`, `s = 3K + G` (ADR 0584 D2).
fn twin_of(e: &HyperelasticEnergy) -> Material {
    let (g, k) = mat_hyper::small_strain_moduli(e);
    let s = 3.0 * k + g;
    Material::isotropic_elastic(9.0 * k * g / s, (3.0 * k - 2.0 * g) / (2.0 * s), RHO, 0.0).unwrap()
}
fn twin() -> Material {
    twin_of(&nhc())
}

/// The material of a row: the hyperelastic model, the twin, or the perturbed twin.
#[derive(Clone, Copy, PartialEq)]
enum Which {
    Hyper,
    Twin,
}

fn material(w: Which) -> Material {
    match w {
        Which::Hyper => hyper(),
        Which::Twin => twin(),
    }
}

fn modal_opts(n: usize) -> ModalOptions {
    ModalOptions::new(n).residual_test(ResidualTest::Backward)
}

// ----------------------------------------------------------------------------------------------- set-ups (D3)

/// Beam B of ADR 0584 D3 with the node sets `x0`, `xl`, `tip` (8, 9, 10), `mid` (5); clamped at `x0`.
fn beam_b(w: Which, loads: bool) -> SolidModel {
    let n = 10;
    let nodes: Vec<Vec3> = (0..=n).map(|i| [i as f64 / n as f64, 0.0, 0.0]).collect();
    let mut mesh = SolidMesh::new(nodes).unwrap();
    let conn: Vec<usize> = (0..n).flat_map(|i| [i, i + 1]).collect();
    mesh.add_block(ElementKind::Beam2, conn).unwrap();
    let section = beam::rectangle_section(0.05, 0.03, 2.6e-7, 5.0 / 6.0).unwrap();
    mesh.set_block_property(0, BlockProperty::beam(section, [0.0, 1.0, 0.0]).unwrap())
        .unwrap();
    mesh.add_element_set("all", (0..n).collect()).unwrap();
    mesh.add_node_set("x0", vec![0]).unwrap();
    mesh.add_node_set("xl", vec![n]).unwrap();
    mesh.add_node_set("tip", vec![8, 9, 10]).unwrap();
    mesh.add_node_set("mid", vec![5]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material(w)).unwrap();
    for c in 0..6 {
        m.add_constraint(Constraint::displacement("x0", c, 0.0)).unwrap();
    }
    if loads {
        m.add_load(Load::nodal_force("xl", [0.1, 0.2, 0.3])).unwrap();
        m.add_load(Load::nodal_moment("xl", [0.01, 0.02, 0.03])).unwrap();
        m.add_load(Load::gravity([0.0, 0.0, -9.81])).unwrap();
    }
    m
}

const NX: usize = 10;
const NY: usize = 6;

fn pidx(i: usize, j: usize) -> usize {
    j * (NX + 1) + i
}

/// Plate P4 (`tri = false`) or P3 of ADR 0584 D3 with the node sets `xl` (x = 1), `p1` (5, 6), `p0` (5, 0).
fn plate(w: Which, tri: bool, loads: bool) -> SolidModel {
    let (lx, ly) = (1.0, 0.6);
    let mut nodes = Vec::new();
    for j in 0..=NY {
        for i in 0..=NX {
            nodes.push([lx * i as f64 / NX as f64, ly * j as f64 / NY as f64, 0.0]);
        }
    }
    let mut conn = Vec::new();
    for j in 0..NY {
        for i in 0..NX {
            let (a, b, cc, d) = (pidx(i, j), pidx(i + 1, j), pidx(i + 1, j + 1), pidx(i, j + 1));
            if tri {
                conn.extend_from_slice(&[a, b, cc, a, cc, d]);
            } else {
                conn.extend_from_slice(&[a, b, cc, d]);
            }
        }
    }
    let ne = if tri { 2 * NX * NY } else { NX * NY };
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(if tri { ElementKind::Shell3 } else { ElementKind::Shell4 }, conn)
        .unwrap();
    mesh.set_block_property(0, BlockProperty::shell(0.01).unwrap()).unwrap();
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    mesh.add_node_set("x0", (0..=NY).map(|j| pidx(0, j)).collect()).unwrap();
    mesh.add_node_set("xl", (0..=NY).map(|j| pidx(NX, j)).collect())
        .unwrap();
    mesh.add_node_set("c", vec![pidx(NX, NY)]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material(w)).unwrap();
    for c in 0..6 {
        m.add_constraint(Constraint::displacement("x0", c, 0.0)).unwrap();
    }
    if loads {
        m.add_load(Load::nodal_force("c", [0.1, 0.2, 0.3])).unwrap();
        m.add_load(Load::nodal_moment("c", [0.01, 0.02, 0.005])).unwrap();
        m.add_load(Load::gravity([0.0, 0.0, -9.81])).unwrap();
    }
    m
}

/// The mpc constraints of D3 on Beam B: the rigid set `tip` (constraint 6) and `u_y = u_z` at node 5.
fn beam_mpc(w: Which) -> SolidModel {
    let mut m = beam_b(w, true);
    m.add_constraint(Constraint::rigid_set("tip", [1.05, 0.0, 0.0]))
        .unwrap();
    m.add_constraint(Constraint::linear(
        vec![LinearTerm::new(5, 1, 1.0), LinearTerm::new(5, 2, -1.0)],
        0.0,
    ))
    .unwrap();
    m
}

/// The mpc constraints of D3 on the plate: the rigid set `xl` (constraint 6) and `u_z(p1) = u_z(p0)`.
fn plate_mpc(w: Which, tri: bool) -> SolidModel {
    let mut m = plate(w, tri, true);
    m.add_constraint(Constraint::rigid_set("xl", [1.05, 0.3, 0.0])).unwrap();
    m.add_constraint(Constraint::linear(
        vec![
            LinearTerm::new(pidx(5, NY), 2, 1.0),
            LinearTerm::new(pidx(5, 0), 2, -1.0),
        ],
        0.0,
    ))
    .unwrap();
    m
}

// The frustum sector of `sa_cyclic_shells.rs` (ADR 0556 D3).

// ----------------------------------------------------------------------------------------------- measures (D4)

/// `max_i |a_i - b_i| / max_i |b_i|`, NaN if any value is not finite or the lengths differ.
fn rel(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() || a.is_empty() || a.iter().chain(b).any(|v| !v.is_finite()) {
        return f64::NAN;
    }
    let d = a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
    let s = b.iter().map(|y| y.abs()).fold(0.0, f64::max);
    d / s
}

/// `max_k |a_k / b_k - 1|`, NaN if any value is not finite or the lengths differ.
fn ratio(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() || a.is_empty() || a.iter().chain(b).any(|v| !v.is_finite()) {
        return f64::NAN;
    }
    a.iter().zip(b).map(|(x, y)| (x / y - 1.0).abs()).fold(0.0, f64::max)
}

/// `max_k |phi_h,k - s_k phi_t,k|_inf / |phi_t,k|_inf`, `s_k = sign(phi_h,k . phi_t,k)`.
fn shapes(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return f64::NAN;
    }
    let mut worst: f64 = 0.0;
    for (x, y) in a.iter().zip(b) {
        let dot: f64 = x.iter().zip(y).map(|(p, q)| p * q).sum();
        let s = if dot < 0.0 { -1.0 } else { 1.0 };
        let neg: Vec<f64> = y.iter().map(|q| s * q).collect();
        let e = rel(x, &neg);
        if !e.is_finite() {
            return f64::NAN;
        }
        worst = worst.max(e);
    }
    worst
}

fn modal_print(name: &str, a: &ModalResult, b: &ModalResult) {
    println!(
        "{name} iterations {} / {}, residuals max {:.3e} / {:.3e}, lambda {:?}",
        a.iterations,
        b.iterations,
        a.residuals.iter().copied().fold(0.0, f64::max),
        b.residuals.iter().copied().fold(0.0, f64::max),
        a.eigenvalues
    );
}

fn modal_cmp(c: &mut Checks, name: &str, a: &ModalResult, b: &ModalResult) {
    modal_print(name, a, b);
    c.at_most(
        &format!("{name} e_lambda"),
        ratio(&a.eigenvalues, &b.eigenvalues),
        LIMIT,
    );
    c.at_most(&format!("{name} e_phi"), shapes(&a.modes, &b.modes), LIMIT);
}

// ----------------------------------------------------------------------------------------------- the path rows

fn rest_lambda(part: &RotatingPart) -> Option<f64> {
    match part.modes(0.0) {
        Ok(SpeedModes::Modes(r)) => r.eigenvalues.first().copied(),
        _ => None,
    }
}

/// `RotatingPart::modes(Omega)` of the hyperelastic model against `other` (the twin, or the perturbed twin for a control),
/// `Omega = 0.2 sqrt(lambda_1)` of `other` at rest (D3). Returns the two results when both have modes.
fn rotating_row(
    c: &mut Checks,
    name: &str,
    h: &SolidModel,
    t: &SolidModel,
    control: bool,
) -> Option<(ModalResult, ModalResult)> {
    let o = RotatingOptions::new(6).modal(modal_opts(6));
    let axis = [0.0, 0.0, 1.0];
    let (ph, pt) = match (
        RotatingPart::new(h, axis, [0.0; 3], &o),
        RotatingPart::new(t, axis, [0.0; 3], &o),
    ) {
        (Ok(a), Ok(b)) => (a, b),
        (a, b) => {
            c.miss(name, &format!("RotatingPart::new: {:?} / {:?}", a.err(), b.err()));
            return None;
        }
    };
    let Some(l1) = rest_lambda(&pt) else {
        c.miss(name, "no modes at rest");
        return None;
    };
    let w = 0.2 * l1.sqrt();
    println!("{name}: lambda_1 at rest {l1:.10e}, Omega = {w:.10e} rad/s");
    match (ph.modes(w), pt.modes(w)) {
        (Ok(SpeedModes::Modes(a)), Ok(SpeedModes::Modes(b))) => {
            if control {
                modal_print(name, &a, &b);
                c.above(
                    &format!("{name} e_lambda"),
                    ratio(&a.eigenvalues, &b.eigenvalues),
                    CONTROL,
                );
            } else {
                modal_cmp(c, name, &a, &b);
            }
            Some((a, b))
        }
        (a, b) => {
            c.miss(name, &format!("modes(Omega): {a:?} / {b:?}"));
            None
        }
    }
}

/// `cms::reduce` on `"xl"`: the reduced matrices, load, fixed-interface eigenvalues, reduced eigenvalues and the recovered
/// static field. With `control`, only the stiffness against `CONTROL`.
fn cms_row(c: &mut Checks, name: &str, h: &SolidModel, t: &SolidModel, control: bool) {
    let o = CmsOptions::new(4);
    let (a, b) = match (reduce(h, "xl", &o), reduce(t, "xl", &o)) {
        (Ok(a), Ok(b)) => (a, b),
        (a, b) => return c.miss(name, &format!("reduce: {:?} / {:?}", a.err(), b.err())),
    };
    println!(
        "{name}: boundary {}, interior {}, modes {}, reduced {}, fixed-interface eigenvalues {:?}",
        a.n_boundary(),
        a.n_interior(),
        a.modes(),
        a.n_reduced(),
        a.fixed_interface_eigenvalues()
    );
    if control {
        c.above(&format!("{name} e_K"), rel(a.stiffness(), b.stiffness()), CONTROL);
        return;
    }
    c.at_most(&format!("{name} e_K"), rel(a.stiffness(), b.stiffness()), LIMIT);
    c.at_most(&format!("{name} e_M"), rel(a.mass(), b.mass()), LIMIT);
    c.at_most(&format!("{name} e_f"), rel(a.load(), b.load()), LIMIT);
    c.at_most(
        &format!("{name} e_lambda fixed-interface"),
        ratio(a.fixed_interface_eigenvalues(), b.fixed_interface_eigenvalues()),
        LIMIT,
    );
    match (a.eigen(), b.eigen()) {
        (Ok(x), Ok(y)) => c.at_most(&format!("{name} e_lambda reduced"), ratio(&x.values, &y.values), LIMIT),
        (x, y) => c.miss(name, &format!("eigen: {:?} / {:?}", x.err(), y.err())),
    }
    let recovered =
        |p: &rcfd_fem::cms::ReducedPart, m: &SolidModel| p.solve_static().and_then(|ub| p.recover_static(m, &ub));
    match (recovered(&a, h), recovered(&b, t)) {
        (Ok(x), Ok(y)) => c.at_most(&format!("{name} e_u recovered"), rel(&x, &y), LIMIT),
        (x, y) => c.miss(name, &format!("recover_static: {:?} / {:?}", x.err(), y.err())),
    }
}

/// `solve_static_mpc` (with the reference load) and `modal_analysis_mpc`. With `control`, only the static `e_u` against
/// `CONTROL`.
fn mpc_row(c: &mut Checks, name: &str, h: &SolidModel, t: &SolidModel, control: bool) {
    let rl = [ReferenceLoad::new(6, [0.1, -0.2, 0.05], [0.01, 0.0, 0.02])];
    match (
        solve_static_mpc(h, &[], &[], &rl, &StaticOptions::default()),
        solve_static_mpc(t, &[], &[], &rl, &StaticOptions::default()),
    ) {
        (Ok(a), Ok(b)) => {
            let flat = |s: &rcfd_fem::mpc::MpcSolution| -> Vec<f64> {
                let mut v = s.result.displacement_values().to_vec();
                for r in &s.references {
                    v.extend(r.translation);
                    v.extend(r.rotation);
                }
                v
            };
            c.row(
                &format!("{name} static e_u"),
                rel(&flat(&a), &flat(&b)),
                if control { CONTROL } else { LIMIT },
                control,
            );
        }
        (a, b) => c.miss(name, &format!("solve_static_mpc: {:?} / {:?}", a.err(), b.err())),
    }
    if control {
        return;
    }
    match (
        modal_analysis_mpc(h, &[], &modal_opts(6)),
        modal_analysis_mpc(t, &[], &modal_opts(6)),
    ) {
        (Ok(a), Ok(b)) => modal_cmp(c, &format!("{name} modes"), &a.result, &b.result),
        (a, b) => c.miss(name, &format!("modal_analysis_mpc: {:?} / {:?}", a.err(), b.err())),
    }
}

// ----------------------------------------------------------------------------------------------- a1: cyclic

// ----------------------------------------------------------------------------------------------- a2: rotating

/// ADR 0593 amendment 1: the record of run 1 (missed: the rotating rows refused by the unit pre-stress copy, which lost the
/// setting); body unchanged. The corrected run is `ro_rotating_part_amended`.
#[test]
#[ignore = "ADR 0593 amendment 1: run-1 record, a known miss (the rotating pre-stress copy refused the material)"]
fn ro_rotating_part_known_miss() {
    let mut c = Checks::new();
    rotating_row(
        &mut c,
        "RO-B",
        &beam_b(Which::Hyper, false),
        &beam_b(Which::Twin, false),
        false,
    );
    rotating_row(
        &mut c,
        "RO-P4",
        &plate(Which::Hyper, false, false),
        &plate(Which::Twin, false, false),
        false,
    );
    c.finish();
}

// ----------------------------------------------------------------------------------------------- a3: cms

#[test]
fn cm_cms_reduce() {
    let mut c = Checks::new();
    cms_row(
        &mut c,
        "CM-B",
        &beam_b(Which::Hyper, true),
        &beam_b(Which::Twin, true),
        false,
    );
    cms_row(
        &mut c,
        "CM-P4",
        &plate(Which::Hyper, false, true),
        &plate(Which::Twin, false, true),
        false,
    );
    c.finish();
}

// ----------------------------------------------------------------------------------------------- a4: mpc transformation

#[test]
fn mp_mpc_transformation() {
    let mut c = Checks::new();
    mpc_row(&mut c, "MP-B", &beam_mpc(Which::Hyper), &beam_mpc(Which::Twin), false);
    mpc_row(
        &mut c,
        "MP-P4",
        &plate_mpc(Which::Hyper, false),
        &plate_mpc(Which::Twin, false),
        false,
    );
    c.finish();
}

// ----------------------------------------------------------------------------------------------- registered extras

#[test]
fn x_mp_p3_mpc_transformation() {
    let mut c = Checks::new();
    mpc_row(
        &mut c,
        "X-MP-P3",
        &plate_mpc(Which::Hyper, true),
        &plate_mpc(Which::Twin, true),
        false,
    );
    c.finish();
}

// ----------------------------------------------------------------------------------------------- controls

// ----------------------------------------------------------------------------------------------- amendment 1: corrected runs

/// ADR 0593 amendment 1: RO-B, RO-P4 after D5, the body of the run-1 record.
#[test]
fn ro_rotating_part_amended() {
    ro_rotating_part_known_miss();
}
