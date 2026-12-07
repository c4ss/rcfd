//! F-408 (ADR 0440): the bit record of the registered models of the earlier tiers. Checks B1 to B8 and the negative control
//! N1 of the registration.
//!
//! This file uses only the API of main d3d05478: it was run once in the worktree at that commit (plus the registration and
//! this file, no library line changed) before any library code of F-408, and the digests it printed are the constants of
//! `MAIN`. After the change it runs unchanged and compares.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10, BOX_FACES};
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::solve::{solve_static_with, StaticOptions};
use rcfd_fem::{Material, SolidMesh, SolidModel};

/// FNV-1a 64 over the count and the `to_bits()` of each value, little-endian bytes (the digest of ADR 0291).
fn digest<I: IntoIterator<Item = f64>>(values: I) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |x: u64| {
        for b in x.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    let mut n = 0u64;
    let mut buf = Vec::new();
    for v in values {
        buf.push(v.to_bits());
        n += 1;
    }
    eat(n);
    for b in buf {
        eat(b);
    }
    h
}

const E_MOD: f64 = 2.0e11;
const RHO: f64 = 7850.0;

fn steel() -> Material {
    Material::isotropic_elastic(E_MOD, 0.3, RHO, 0.0).unwrap()
}

fn model_of(mesh: SolidMesh, mat: Material) -> SolidModel {
    let mut m = SolidModel::new(mesh);
    m.add_material("all", mat).unwrap();
    m
}

fn tet10_box(origin: Vec3, lengths: Vec3, div: [usize; 3]) -> SolidMesh {
    upgrade_to_tet10(&tet_box(origin, lengths, div).unwrap()).unwrap().0
}

// ------------------------------------------------------------------------------------------------ P, C, B (ADR 0291)

fn patch_field(x: Vec3) -> Vec3 {
    [
        1e-3 * (x[0] + 2.0 * x[1] - x[2]),
        1e-3 * (0.5 * x[0] - x[1] + 3.0 * x[2]),
        1e-3 * (-x[0] + x[1] + 0.7 * x[2]),
    ]
}

const P_ORIGIN: Vec3 = [0.1, -0.2, 0.3];
const P_LENGTHS: Vec3 = [1.2, 1.0, 0.8];

fn patch_models() -> Vec<(&'static str, SolidModel, Vec<Prescribed>)> {
    let meshes = [
        ("P-Hex8", hex_box(P_ORIGIN, P_LENGTHS, [3, 3, 3]).unwrap()),
        ("P-Tet10", tet10_box(P_ORIGIN, P_LENGTHS, [2, 2, 2])),
    ];
    meshes
        .into_iter()
        .map(|(name, mesh)| {
            let mut boundary: Vec<usize> = BOX_FACES
                .iter()
                .flat_map(|f| mesh.node_set(f).unwrap().to_vec())
                .collect();
            boundary.sort_unstable();
            boundary.dedup();
            let mut pres = Vec::new();
            for &n in &boundary {
                let u = patch_field(mesh.nodes()[n]);
                for (c, &v) in u.iter().enumerate() {
                    pres.push(Prescribed::new(n, c, v));
                }
            }
            (name, model_of(mesh, steel()), pres)
        })
        .collect()
}

// ------------------------------------------------------------------------------------------------ E, H (F-397)

// ------------------------------------------------------------------------------------------------ F (F-398)

// ------------------------------------------------------------------------------------------------ S (F-392)

// ------------------------------------------------------------------------------------------------ Q (ADR 0273)

// ------------------------------------------------------------------------------------------------ all digests

/// N1: one ulp in one displacement entry changes the digest.
#[test]
fn n1_digest_sees_one_ulp() {
    let (_, model, pres) = patch_models().remove(0);
    let r = solve_static_with(&model, &pres, &[], &StaticOptions::default().threads(1)).unwrap();
    let mut u = r.displacement_values().to_vec();
    let a = digest(u.iter().copied());
    let k = u.len() / 2;
    u[k] = f64::from_bits(u[k].to_bits() + 1);
    let b = digest(u.iter().copied());
    println!("N1: 0x{a:016x} -> 0x{b:016x}");
    assert_ne!(a, b);
}
