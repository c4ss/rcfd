//! F-1191 (ADR 1143, B1): the text of `solid_vtu_string` for the Tet4 fixture with reactions of `si_beam_output_bytes.rs`
//! (F-512, ADR 0423; its fixture copied), printed between marker lines with its FNV-1a 64 hash and length, so that the
//! Windows and the Linux text can be compared. It asserts only that the text is not empty; the existing test is not edited.

use rcfd_fem::builders::{tet_box, BOX_FACES};
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::solve::{solve_static_with, StaticOptions};
use rcfd_fem::{Material, SolidModel};
use rcfd_post::solid_output::solid_vtu_string;
use std::collections::BTreeSet;

const E_MOD: f64 = 2.0e11;
const NU: f64 = 0.3;
const EPS: [[f64; 3]; 3] = [
    [1.0e-3, 0.3e-3, 0.4e-3],
    [0.3e-3, -0.5e-3, -0.2e-3],
    [0.4e-3, -0.2e-3, 0.8e-3],
];

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

#[test]
fn tet4_reactions_text_printed() {
    let mesh = tet_box([0.1, -0.2, 0.3], [1.2, 1.0, 0.8], [2, 2, 2]).unwrap();
    let mut b = BTreeSet::new();
    for f in BOX_FACES {
        b.extend(mesh.node_set(f).unwrap().iter().copied());
    }
    let mut pres = Vec::new();
    for &n in &b {
        let x = mesh.nodes()[n];
        for (i, row) in EPS.iter().enumerate() {
            pres.push(Prescribed::new(n, i, row[0] * x[0] + row[1] * x[1] + row[2] * x[2]));
        }
    }
    let mut model = SolidModel::new(mesh);
    model
        .add_material("all", Material::isotropic_elastic(E_MOD, NU, 7850.0, 0.0).unwrap())
        .unwrap();
    let res = solve_static_with(&model, &pres, &[], &StaticOptions::default()).unwrap();
    let s = solid_vtu_string(&model, &res).unwrap();
    println!(
        "B1 Tet4 reactions: hash {:#018x}, length {} (record 0xe741f54ce312ad4d, 20588)",
        fnv1a64(s.as_bytes()),
        s.len()
    );
    println!("F1191-TEXT-BEGIN Tet4 reactions\n{s}\nF1191-TEXT-END Tet4 reactions");
    assert!(!s.is_empty());
}
