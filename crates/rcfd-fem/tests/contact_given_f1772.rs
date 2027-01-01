//! N2 and P7 of ADR 1828, amendments 4 and 6 (F-1772): a condition whose gap is given by prescribed displacements on both sides is left out,
//! and the free unknowns do not notice. Two blocks are pressed together; on the side `xmin` both are held so that they overlap.

use rcfd_fem::builders::{hex_box, tet_box};
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::contact::{self, beside_held, Bears, ContactOptions, ContactPair, ContactResult, Target};
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::{Constraint, Material, SolidModel};
use std::collections::BTreeMap;

const DOWN: f64 = 1e-4;

/// The blocks, and the nodes of the upper one at the contact on the side `xmin`.
fn blocks(hex: bool) -> (SolidModel, Vec<usize>) {
    let build = |o: [f64; 3]| {
        if hex {
            hex_box(o, [3.0; 3], [3; 3])
        } else {
            tet_box(o, [3.0; 3], [3; 3])
        }
        .unwrap()
    };
    let (low, up) = (build([0.0; 3]), build([0.0, 0.0, 3.0]));
    let mut mesh = assemble_parts(&[("low", &low), ("up", &up)]).unwrap();
    mesh.add_element_set("every", (0..mesh.n_elements()).collect()).unwrap();
    let side = mesh.node_set("up.xmin").unwrap().to_vec();
    let at_contact = side.into_iter().filter(|&n| mesh.nodes()[n][2] < 3.0 + 1e-9).collect();
    let mut model = SolidModel::new(mesh);
    let steel = Material::isotropic_elastic(2e11, 0.3, 0.0, 0.0).unwrap();
    model.add_material("every", steel).unwrap();
    for (set, value) in [("low.zmin", 0.0), ("up.zmax", -DOWN)] {
        for k in 0..3 {
            let v = if k == 2 { value } else { 0.0 };
            model.add_constraint(Constraint::displacement(set, k, v)).unwrap();
        }
    }
    (model, at_contact)
}

/// The sides `xmin` of both blocks, held as if neither felt the other: they overlap by a third of [`DOWN`] at the contact.
fn held(model: &SolidModel) -> Vec<Prescribed> {
    let mesh = model.mesh();
    let mut out = Vec::new();
    for (set, share) in [("low.xmin", 0.0), ("up.xmin", 1.0 / 3.0)] {
        for &n in mesh.node_set(set).unwrap() {
            let z = mesh.nodes()[n][2];
            if z > 1e-9 && z < 6.0 - 1e-9 {
                let down = if share > 0.0 {
                    -DOWN * (share + (z - 3.0) / 3.0 * (1.0 - share))
                } else {
                    0.0
                };
                out.extend(
                    [0.0, 0.0, down]
                        .into_iter()
                        .enumerate()
                        .map(|(k, v)| Prescribed::new(n, k, v)),
                );
            }
        }
    }
    out
}

fn solve(hex: bool, friction: f64, steps: usize, open: bool) -> (ContactResult, Vec<usize>) {
    let (model, at) = blocks(hex);
    let mut pair = ContactPair::new("up.zmin", Target::Surface("low.zmax".into()), 2e12).friction(friction);
    if open {
        pair = at.iter().fold(pair, |p, &n| p.initial_gap(n, 1.0));
    }
    let options = ContactOptions::new(steps, 1e-10)
        .max_augmentations(200)
        .max_cycles(200)
        .leave_out_given(true);
    (
        contact::solve(&model, &held(&model), &[], &[pair], &options).unwrap(),
        at,
    )
}

#[test]
fn n2_the_free_unknowns_do_not_notice() {
    for (hex, friction, steps) in [(true, 0.0, 1), (false, 0.0, 1), (false, 0.0, 3), (true, 0.2, 2)] {
        let name = format!("hex {hex}, friction {friction}, {steps} steps");
        let (auto, at) = solve(hex, friction, steps, false);
        let (open, _) = solve(hex, friction, steps, true);
        let (a, b) = (auto.result.displacement_values(), open.result.displacement_values());
        let largest = b.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        let off = a.iter().zip(b).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max) / largest;
        let given: Vec<usize> = auto.given.iter().map(|e| auto.nodes[e.0].node).collect();
        println!("N2 {name}: {off:.1e}, left out {given:?} of {at:?}");
        assert!(off <= 1e-12, "{name}: {off:e}");
        assert_eq!(given, at, "{name}");
        assert!(open.given.is_empty());
        assert!(auto
            .given
            .iter()
            .all(|&(i, _)| auto.nodes[i].force == 0.0 && auto.nodes[i].gap.is_none()));
        let overlap = auto.given.iter().map(|e| (e.1 + DOWN / 3.0).abs()).fold(0.0, f64::max);
        assert!(overlap <= 1e-12 * 3.0, "{name}: {overlap:e}");
        // the rest bears
        assert!(auto.nodes.iter().filter(|n| n.force > 0.0).count() > at.len());
    }
}

#[test]
fn p7_without_the_option_the_run_is_refused_as_before() {
    for hex in [true, false] {
        let (model, _) = blocks(hex);
        let pair = ContactPair::new("up.zmin", Target::Surface("low.zmax".into()), 2e12);
        let options = ContactOptions::new(1, 1e-10);
        let refused = contact::solve(&model, &held(&model), &[], &[pair], &options)
            .unwrap_err()
            .to_string();
        println!("P7 {refused}");
        assert!(refused.contains("gap tolerance"), "{refused}");
    }
}

/// Q1 of amendment 9. A strip of faces: the nodes `2 k` and `2 k + 1` are its row `k`, and row 0 is held.
#[test]
fn q1_the_pressure_at_held_nodes_and_two_rows_inside() {
    let faces = |n: usize| -> Vec<Vec<usize>> {
        let face = |k| vec![2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2];
        (0..n).map(face).collect()
    };
    let bears = |values: &[(f64, f64)]| -> BTreeMap<usize, Bears> {
        let of = |&(area, pressure): &(f64, f64)| Bears {
            area,
            pressure,
            closed: pressure > 0.0,
        };
        values.iter().map(of).enumerate().collect()
    };
    let close = |found: Option<[f64; 2]>, right: [f64; 2]| {
        let found = found.unwrap();
        println!("Q1 {found:?}, by hand {right:?}");
        assert!((0..2).all(|i| (found[i] - right[i]).abs() <= 1e-12 * right[i]));
    };
    // a held node that bears nothing does not count, an open one inside does
    let all = bears(&[
        (1.0, 400.0),
        (3.0, 0.0),
        (1.0, 90.0),
        (1.0, 90.0),
        (1.0, 20.0),
        (3.0, 0.0),
        (1.0, 7.0),
        (1.0, 7.0),
    ]);
    close(beside_held(&faces(3), &[0, 1], &all), [400.0, 5.0]);
    let all = bears(&[(1.0, 400.0), (3.0, 200.0), (1.0, 90.0), (2.0, 30.0)]);
    close(beside_held(&faces(1), &[0, 1], &all), [250.0, 50.0]);
    let all = bears(&[(1.0, 0.0), (1.0, 0.0), (1.0, 90.0), (1.0, 90.0)]);
    assert!(beside_held(&faces(1), &[0, 1], &all).is_none());
    assert!(beside_held(&faces(1), &[], &all).is_none());
}
