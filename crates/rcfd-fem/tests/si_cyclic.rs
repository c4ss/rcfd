//! F-394 (ADR 0386): cyclic symmetry, one sector of a rotor for statics and for modal analysis by harmonic index. Checks E1
//! to E6, C1 to C3, S1, S2, X1 and the negative controls R1 to R6 of the registration.

mod common;
use common::{dot, mv};
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::cyclic::{boundary, modal_analysis_harmonic};
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::mass::consistent;
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::mpc;
use rcfd_fem::{Constraint, FemError, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use std::f64::consts::PI;

const E: f64 = 2.0e11;
const RHO: f64 = 7850.0;
const N: usize = 12;
const AXIS: Vec3 = [0.0, 0.0, 1.0];
// Ring: centre-line radius, radial thickness, axial width.
const R: f64 = 1.0;
const T: f64 = 0.05;
const W: f64 = 0.1;

/// Records every measured value and its limit; asserts at the end so that one run records all numbers.
struct Checks {
    failed: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { failed: Vec::new() }
    }
    fn le(&mut self, id: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{id}: {value:.3e} (limit {limit:.0e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.failed.push(format!("{id}: {value:e} > {limit:e}"));
        }
    }
    fn holds(&mut self, id: &str, ok: bool, what: &str) {
        println!("{id}: {what}: {}", if ok { "holds" } else { "FAILS" });
        if !ok {
            self.failed.push(format!("{id}: {what}"));
        }
    }
    fn finish(self) {
        assert!(self.failed.is_empty(), "failed: {:?}", self.failed);
    }
}

fn material(nu: f64) -> Material {
    Material::isotropic_elastic(E, nu, RHO, 0.0).unwrap()
}

fn alpha_of(sectors: usize) -> f64 {
    2.0 * PI / sectors as f64
}

/// A Hex20 sector of an annulus: `hex_box` in `(r, phi, z)` mapped to `(r cos phi, r sin phi, z)`; `ymin` is the low face
/// `phi = 0`, `ymax` the high face `phi = alpha`, `xmin` the inner and `xmax` the outer face.
fn polar_sector(r0: f64, dr: f64, z0: f64, dz: f64, alpha: f64, div: [usize; 3]) -> SolidMesh {
    let b = hex_box([r0, 0.0, z0], [dr, alpha, dz], div).unwrap();
    upgrade_to_hex20_mapped(&b, |p| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]])
        .unwrap()
        .0
}

fn nodes_where<F: Fn(Vec3) -> bool>(mesh: &SolidMesh, f: F) -> Vec<usize> {
    (0..mesh.nodes().len()).filter(|&p| f(mesh.nodes()[p])).collect()
}

fn model_on(mesh: SolidMesh, nu: f64) -> SolidModel {
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material(nu)).unwrap();
    m
}

fn clamp(m: &mut SolidModel, set: &str) {
    for c in 0..3 {
        m.add_constraint(Constraint::displacement(set, c, 0.0)).unwrap();
    }
}

fn cyclic_of(sectors: usize) -> Constraint {
    Constraint::cyclic("ymin", "ymax", AXIS, [0.0; 3], sectors)
}

fn invalid(r: Result<impl std::fmt::Debug, FemError>, what: &str) -> (&'static str, String) {
    match r {
        Err(FemError::InvalidValue { key, reason }) => {
            println!("{what}: refused, key {key}: {reason}");
            (key, reason)
        }
        other => panic!("{what}: expected InvalidValue, got {other:?}"),
    }
}

// ------------------------------------------------------------------------------------------------------------ models

/// RS: the supported ring, 4 elements per sector, clamped at the inner-face nodes at phi = alpha/2.
fn rs_mesh() -> SolidMesh {
    let a = alpha_of(N);
    let mut mesh = polar_sector(R - T / 2.0, T, -W / 2.0, W, a, [1, 4, 1]);
    let spoke = nodes_where(&mesh, |x| {
        ((x[0] * x[0] + x[1] * x[1]).sqrt() - (R - T / 2.0)).abs() < 1e-12 && (x[1].atan2(x[0]) - a / 2.0).abs() < 1e-12
    });
    assert_eq!(spoke.len(), 3, "spoke nodes");
    mesh.add_node_set("spoke", spoke).unwrap();
    mesh
}

fn rs_sector_on(mesh: SolidMesh) -> SolidModel {
    let mut m = model_on(mesh, 0.0);
    clamp(&mut m, "spoke");
    m.add_constraint(cyclic_of(N)).unwrap();
    m
}

fn rs_sector() -> SolidModel {
    rs_sector_on(rs_mesh())
}

/// DS: the thick disc a = 0.25, b = 1, h = 0.2, clamped on the inner face.
fn ds_sector(sectors: usize) -> SolidModel {
    let mut m = model_on(polar_sector(0.25, 0.75, -0.1, 0.2, alpha_of(sectors), [3, 1, 1]), 0.3);
    clamp(&mut m, "xmin");
    m.add_constraint(cyclic_of(sectors)).unwrap();
    m
}

fn equivalence_options(modes: usize) -> ModalOptions {
    let mut o = ModalOptions::new(modes).tolerance(1e-9);
    o.max_iterations = 400;
    o
}

// ------------------------------------------------------------------------------------------------------- equivalence

// ------------------------------------------------------------------------------------------------------- closed forms

#[test]
fn c1_to_c3_thin_ring_in_plane_bending() {
    let mut ch = Checks::new();
    let mut rf = model_on(polar_sector(R - T / 2.0, T, -W / 2.0, W, alpha_of(N), [1, 6, 1]), 0.0);
    rf.add_constraint(cyclic_of(N)).unwrap();
    let m = consistent(&rf, None).unwrap();
    let dofs = rf.dof_map();
    let opts = ModalOptions::new(2)
        .residual_test(ResidualTest::Backward)
        .tolerance(1e-12);
    for (id, n) in [("C1", 2usize), ("C2", 3usize)] {
        let h = modal_analysis_harmonic(&rf, &[], n, &opts).unwrap();
        let nf = n as f64;
        let w2 = E * T * T * nf * nf * (nf * nf - 1.0).powi(2) / (12.0 * RHO * R.powi(4) * (nf * nf + 1.0));
        println!(
            "RF k = {n}: values {:?}, closed form {w2:e}, splits {:?}, shift {:e}, residuals {:?}",
            h.values, h.pair_splits, h.shift, h.residuals
        );
        ch.le(&format!("{id} n = {n}"), (h.values[0] / w2 - 1.0).abs(), 0.02);
        println!("{id} signed: {:+.4e}", h.values[0] / w2 - 1.0);
        // C3: the axial share of the selected mode (both eigenvectors of the pair).
        let mut share: f64 = 0.0;
        for mode in &h.modes[..2] {
            let (ma, mb) = (mv(&m, &mode.cos), mv(&m, &mode.sin));
            let total = dot(&mode.cos, &ma) + dot(&mode.sin, &mb);
            let mut zpart = 0.0;
            for p in 0..dofs.n_nodes() {
                let e = dofs.equation(p, 2).unwrap();
                zpart += mode.cos[e] * ma[e] + mode.sin[e] * mb[e];
            }
            share = share.max((zpart / total).abs());
        }
        ch.le(&format!("C3 n = {n} axial share"), share, 1e-2);
    }
    ch.finish();
}

// ------------------------------------------------------------------------------------------------------------ statics

// ------------------------------------------------------------------------------------------------------------ X1

#[test]
fn x1_landed_and_dispatched() {
    let mut ch = Checks::new();
    ch.holds(
        "X1 dispatch",
        mpc::uses_transformation(&rs_sector()),
        "a model with a Cyclic constraint takes the transformation",
    );
    let mut plain = model_on(rs_mesh(), 0.0);
    clamp(&mut plain, "spoke");
    ch.holds(
        "X1 plain",
        !mpc::uses_transformation(&plain),
        "RS without the Cyclic constraint does not",
    );
    ch.finish();
}

// ------------------------------------------------------------------------------------------------- negative controls

#[test]
fn r2_fewer_than_two_sectors_refused() {
    for s in [1usize, 0] {
        let mut m = model_on(rs_mesh(), 0.0);
        let (key, _) = invalid(
            m.add_constraint(Constraint::cyclic("ymin", "ymax", AXIS, [0.0; 3], s)),
            &format!("R2 N = {s}"),
        );
        assert_eq!(key, "sectors");
    }
}

#[test]
fn r3_harmonic_above_half_refused() {
    let (key, reason) = invalid(
        modal_analysis_harmonic(&rs_sector(), &[], 7, &ModalOptions::new(2)),
        "R3 k = 7",
    );
    assert_eq!(key, "harmonic");
    assert!(reason.contains('7') && reason.contains("12"), "R3: {reason}");
    let five = ds_sector(5);
    let (key, _) = invalid(
        modal_analysis_harmonic(&five, &[], 3, &ModalOptions::new(2)),
        "R3 N = 5, k = 3",
    );
    assert_eq!(key, "harmonic");
    let h = modal_analysis_harmonic(&five, &[], 2, &equivalence_options(2)).unwrap();
    println!(
        "R3 N = 5, k = 2: accepted, multiplicity {}, f = {:?}",
        h.multiplicity, h.frequencies
    );
    assert_eq!(h.multiplicity, 2);
}

#[test]
fn r4_node_on_both_boundaries_refused() {
    let mesh = rs_mesh();
    let first = mesh.surface_set_nodes("ymin").unwrap()[0];
    let mut m = model_on(mesh, 0.0);
    m.add_constraint(Constraint::cyclic("ymin", "ymin", AXIS, [0.0; 3], N))
        .unwrap();
    let (key, reason) = invalid(boundary(&m, 0), "R4");
    assert_eq!(key, "cyclic");
    assert!(reason.contains(&format!("node {first} is on both")), "R4: {reason}");
}

#[test]
fn r5_cyclic_constraint_count_refused() {
    let mut plain = model_on(rs_mesh(), 0.0);
    clamp(&mut plain, "spoke");
    let (key, _) = invalid(
        modal_analysis_harmonic(&plain, &[], 1, &ModalOptions::new(2)),
        "R5 none",
    );
    assert_eq!(key, "cyclic");
    let mut two = rs_sector();
    two.add_constraint(cyclic_of(N)).unwrap();
    let (key, _) = invalid(modal_analysis_harmonic(&two, &[], 1, &ModalOptions::new(2)), "R5 two");
    assert_eq!(key, "cyclic");
}

#[test]
#[ignore = "record of ADR 0386 before ADR 0395 (F-489) accepted rigid sets at k > 0; the valid row is kept in the _after_landed copy below (maintainer, 2026-11-13)"]
fn r6_rigid_set_and_non_zero_value_refused_at_k_2() {
    let mut m = rs_sector();
    m.add_constraint(Constraint::rigid_set("spoke", [R - T / 2.0, 0.0, 0.0]))
        .unwrap();
    let e = modal_analysis_harmonic(&m, &[], 2, &ModalOptions::new(2)).unwrap_err();
    println!("R6 rigid set: {e}");
    assert!(
        matches!(
            e,
            FemError::NotYetSupported {
                variant: "RigidSet",
                ..
            }
        ),
        "R6 {e:?}"
    );
    let node = rs_mesh().node_set("ymin").unwrap()[0];
    let (key, reason) = invalid(
        modal_analysis_harmonic(
            &rs_sector(),
            &[Prescribed::new(node, 0, 1e-3)],
            2,
            &ModalOptions::new(2),
        ),
        "R6 value",
    );
    assert_eq!(key, "constraint");
    assert!(reason.contains("zero values only"), "R6: {reason}");
}

/// The copy of R6 after ADR 0395 (F-489): a rigid set at `k = 2` is accepted; the refusal of a non-zero value stays.
#[test]
fn r6_non_zero_value_refused_at_k_2_after_landed() {
    let node = rs_mesh().node_set("ymin").unwrap()[0];
    let (key, reason) = invalid(
        modal_analysis_harmonic(
            &rs_sector(),
            &[Prescribed::new(node, 0, 1e-3)],
            2,
            &ModalOptions::new(2),
        ),
        "R6 value",
    );
    assert_eq!(key, "constraint");
    assert!(reason.contains("zero values only"), "R6: {reason}");
}
