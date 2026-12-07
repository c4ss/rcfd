//! F-426 (ADR 0456): tied non-matching meshes (node-to-surface and mortar), beam and shell joints to solids, non-matching
//! cyclic boundaries and nodes on the axis. Checks T1 to T5, G1, J1, J2, C1 to C4 and the negative controls N1 to N6 of the
//! registration.

mod common;
use rcfd_fem::loads::{nodal_load_vector, NodalForceAt};
use rcfd_fem::mpc::{self};
use rcfd_fem::solve::StaticOptions;
use rcfd_fem::{BlockProperty, Constraint, ElementKind, Material, SolidMesh, SolidModel};

const E: f64 = 2.0e11;
const RHO: f64 = 7850.0;

fn material(e: f64, nu: f64) -> Material {
    Material::isotropic_elastic(e, nu, RHO, 0.0).unwrap()
}

fn clamp(m: &mut SolidModel, set: &str, comps: usize) {
    for c in 0..comps {
        m.add_constraint(Constraint::displacement(set, c, 0.0)).unwrap();
    }
}

fn solve(m: &SolidModel, forces: &[NodalForceAt]) -> mpc::MpcSolution {
    mpc::solve_static_mpc(m, &[], forces, &[], &StaticOptions::default()).unwrap()
}

/// `sum f . u / P` over the model's loads and `forces`.
fn work_deflection(m: &SolidModel, forces: &[NodalForceAt], u: &[f64], p: f64) -> f64 {
    let f = nodal_load_vector(m, forces).unwrap();
    f.iter().zip(u).map(|(a, b)| a * b).sum::<f64>() / p
}

fn timoshenko(p: f64, l: f64, e: f64, nu: f64, i: f64, a: f64, kappa: f64) -> f64 {
    let g = e / (2.0 * (1.0 + nu));
    p * l.powi(3) / (3.0 * e * i) + p * l / (kappa * g * a)
}

// ------------------------------------------------------------------------------------------------------------ bars

// ------------------------------------------------------------------------------------------------------------ T1

// ------------------------------------------------------------------------------------------------------------ T3, T5

const P_TIP: f64 = 1000.0;

// ------------------------------------------------------------------------------------------------------------ G1

// ------------------------------------------------------------------------------------------------------------ joints

// ------------------------------------------------------------------------------------------------------------ cyclic ring

// ------------------------------------------------------------------------------------------------------------ axis

// ------------------------------------------------------------------------------------------------------------ set-up

// Amendment 1: C3 and C4 with the modal tolerance 1e-8 and 600 iterations.

// Amendment 2: C3 and C4 with the modal tolerance 1e-6.

/// Diagnosis of the J2 known miss (ADR 0456 addendum 1): the one-piece Shell4 strip of the J2 mesh density; no limit.
#[test]
#[ignore = "diagnosis of the J2 known miss of ADR 0456 (addendum 1); numbers only, no limit"]
fn j2_shell_strip_diagnosis() {
    for (nx, t) in [(20usize, 0.02f64), (20, 0.01), (40, 0.02)] {
        let ny = 2usize;
        let mut nodes = Vec::new();
        for j in 0..=ny {
            for i in 0..=nx {
                nodes.push([i as f64 / nx as f64, 0.1 * j as f64 / ny as f64, 0.0]);
            }
        }
        let id = |i: usize, j: usize| i + (nx + 1) * j;
        let mut b = SolidMesh::new(nodes).unwrap();
        let mut conn = Vec::new();
        for j in 0..ny {
            for i in 0..nx {
                conn.extend_from_slice(&[id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)]);
            }
        }
        let k = b.add_block(ElementKind::Shell4, conn).unwrap();
        b.set_block_property(k, BlockProperty::shell(t).unwrap()).unwrap();
        b.add_element_set("all", (0..nx * ny).collect()).unwrap();
        b.add_node_set("root", (0..=ny).map(|j| id(0, j)).collect()).unwrap();
        let mut m = SolidModel::new(b);
        m.add_material("all", material(E, 0.0)).unwrap();
        clamp(&mut m, "root", 6);
        let forces = vec![
            NodalForceAt::new(id(nx, 0), [0.0, 0.0, -P_TIP / 4.0]),
            NodalForceAt::new(id(nx, 1), [0.0, 0.0, -P_TIP / 2.0]),
            NodalForceAt::new(id(nx, 2), [0.0, 0.0, -P_TIP / 4.0]),
        ];
        let sol = solve(&m, &forces);
        let d = work_deflection(&m, &forces, sol.result.displacement_values(), P_TIP);
        let dt = timoshenko(P_TIP, 1.0, E, 0.0, 0.1 * t.powi(3) / 12.0, 0.1 * t, 5.0 / 6.0);
        let eb = P_TIP / (3.0 * E * 0.1 * t.powi(3) / 12.0);
        println!(
            "D6 one-piece Shell4 strip {nx} x {ny}, t = {t}: signed {:+.4e} (against Euler-Bernoulli {:+.4e})",
            d / dt - 1.0,
            d / eb - 1.0
        );
    }
}
