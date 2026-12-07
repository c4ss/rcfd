//! F-489 (ADR 0395): cyclic symmetry, harmonic static loads and rigid sets at a non-zero harmonic index. Checks H1 to H8
//! and the negative controls N1 to N8 of the registration.

mod common;
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::mpc::{self};
use rcfd_fem::{Constraint, Material, SolidMesh, SolidModel};
use std::f64::consts::PI;

const E: f64 = 2.0e11;
const RHO: f64 = 7850.0;
const NU: f64 = 0.3;
const N: usize = 12;
const AXIS: Vec3 = [0.0, 0.0, 1.0];
/// Index of the rigid set in the sector models (three Displacement, the Cyclic, then the RigidSet).
const RIGID: usize = 4;

struct Checks {
    failed: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { failed: Vec::new() }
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

fn alpha() -> f64 {
    2.0 * PI / N as f64
}

fn polar_sector(r0: f64, dr: f64, z0: f64, dz: f64, alpha: f64, div: [usize; 3]) -> SolidMesh {
    let b = hex_box([r0, 0.0, z0], [dr, alpha, dz], div).unwrap();
    upgrade_to_hex20_mapped(&b, |p| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]])
        .unwrap()
        .0
}

fn nodes_where<F: Fn(Vec3) -> bool>(mesh: &SolidMesh, f: F) -> Vec<usize> {
    (0..mesh.nodes().len()).filter(|&p| f(mesh.nodes()[p])).collect()
}

fn radius(x: Vec3) -> f64 {
    (x[0] * x[0] + x[1] * x[1]).sqrt()
}

/// The disc sector of D4 with the node sets `rim` (outer face, `0 < phi < alpha`), `shroud` (outer face) and `pair` (the two
/// outer nodes at `phi = alpha/2`, `z = +/-0.1`).
fn d_mesh() -> SolidMesh {
    let a = alpha();
    let mut mesh = polar_sector(0.25, 0.75, -0.1, 0.2, a, [3, 2, 1]);
    let outer = |x: Vec3| (radius(x) - 1.0).abs() < 1e-12;
    let phi = |x: Vec3| x[1].atan2(x[0]);
    let rim = nodes_where(&mesh, |x| outer(x) && phi(x) > 1e-9 && phi(x) < a - 1e-9);
    assert_eq!(rim.len(), 7, "rim nodes");
    let shroud = nodes_where(&mesh, outer);
    let pair = nodes_where(&mesh, |x| {
        outer(x) && (phi(x) - a / 2.0).abs() < 1e-12 && (x[2].abs() - 0.1).abs() < 1e-12
    });
    assert_eq!(pair.len(), 2, "pair nodes");
    mesh.add_node_set("rim", rim).unwrap();
    mesh.add_node_set("shroud", shroud).unwrap();
    mesh.add_node_set("pair", pair).unwrap();
    mesh
}

fn x_ref() -> Vec3 {
    [(alpha() / 2.0).cos(), (alpha() / 2.0).sin(), 0.0]
}

fn model_on(mesh: SolidMesh) -> SolidModel {
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(E, NU, RHO, 0.0).unwrap())
        .unwrap();
    m
}

fn clamp(m: &mut SolidModel, set: &str) {
    for c in 0..3 {
        m.add_constraint(Constraint::displacement(set, c, 0.0)).unwrap();
    }
}

/// D (no rigid set), DR (`rim`) or DSH (`shroud`).
fn d_sector(rigid: Option<&str>) -> SolidModel {
    let mut m = model_on(d_mesh());
    clamp(&mut m, "xmin");
    m.add_constraint(Constraint::cyclic("ymin", "ymax", AXIS, [0.0; 3], N))
        .unwrap();
    if let Some(set) = rigid {
        m.add_constraint(Constraint::rigid_set(set, x_ref())).unwrap();
    }
    m
}

#[test]
fn h7_reference_unknowns_doubled() {
    let mut ch = Checks::new();
    let dr = d_sector(Some("rim"));
    let n = dr.dof_map().n_equations();
    let t2 = mpc::harmonic_transformation(&dr, &[], 2).unwrap();
    println!(
        "H7 k = 2: {} unknowns, references {:?}",
        t2.n_unknowns(),
        t2.references()
    );
    ch.holds(
        "H7 k = 2",
        t2.n_unknowns() == 2 * n + 12
            && t2.n_mesh() == 2 * n
            && t2.references() == [(RIGID, 2 * n), (RIGID, 2 * n + 6)]
            && t2.reference_offset(RIGID) == Some(2 * n),
        "2n + 12 unknowns, the rim listed at 2n and 2n + 6",
    );
    let t6 = mpc::harmonic_transformation(&dr, &[], 6).unwrap();
    ch.holds(
        "H7 k = 6",
        t6.n_unknowns() == n + 6 && t6.references() == [(RIGID, n)],
        "n + 6 unknowns, the rim once",
    );
    let t0 = mpc::transformation(&dr, &[]).unwrap();
    ch.holds(
        "H7 k = 0",
        t0.n_unknowns() == n + 6 && t0.references() == [(RIGID, n)],
        "n + 6 unknowns, the rim once",
    );
    ch.finish();
}
