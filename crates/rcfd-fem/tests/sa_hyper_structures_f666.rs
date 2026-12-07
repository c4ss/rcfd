//! F-666 (ADR 0593): hyperelastic Beam2, Shell4 (and Shell3) elements on the cyclic, rotating, cms and mpc-transformation
//! paths, opted in by `SolidModel::set_hyperelastic_structures(true)`, against the isotropic twin of the same small-strain
//! moduli. Checks CY, A-B, RO, CM, MP, the extras X, the controls C, N1, N2 of the registration; set-ups of ADR 0593 D3. Every
//! value is printed; a non-finite value, an error or a loss of stiffness is a miss.

mod common;
use rcfd_core::vec3::Vec3;
use rcfd_fem::beam;
use rcfd_fem::mat_hyper::{self};
use rcfd_fem::material::HyperelasticEnergy;
use rcfd_fem::modal::{ModalOptions, ModalResult};
use rcfd_fem::rotating::{RotatingOptions, RotatingPart, SpeedModes};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, Load, Material, SolidMesh, SolidModel};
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

// ----------------------------------------------------------------------------------------------- a4: mpc transformation

// ----------------------------------------------------------------------------------------------- registered extras

// ----------------------------------------------------------------------------------------------- controls

// ----------------------------------------------------------------------------------------------- amendment 1: corrected runs

/// ADR 0593 amendment 1: RO-B, RO-P4 after D5, the body of the run-1 record.
#[test]
fn ro_rotating_part_amended() {
    ro_rotating_part_known_miss();
}
