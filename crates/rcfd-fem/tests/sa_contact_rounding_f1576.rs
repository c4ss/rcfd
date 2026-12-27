//! F-1576 (ADR 1677 amendment 3): the contact solve at the rounding of its forces. R1: a bar pressed by a much stiffer block
//! that only the contact holds along the axis, against the closed form, with a gap tolerance that asks for solves which
//! start next to their answer; R2: a block so stiff that rounding alone is above the residual tolerance is still refused.
//! Every value is printed.

use rcfd_fem::builders::hex_box;
use rcfd_fem::contact::{solve, ContactOptions, ContactPair, ContactResult, Target};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::{Constraint, Load, Material, Result, SolidModel};

const LENGTH: f64 = 0.1;
const SIDE: f64 = 0.01;
const STIFF: f64 = 7.0e10;
const PRESSURE: f64 = 1.0e8;
/// So small that it says only that the surfaces touch.
const TOUCH: f64 = 1.0e-9;

/// The bar under a block of `ratio` times its modulus that the pressure pushes along the axis.
fn pressed(ratio: f64) -> (SolidModel, Result<ContactResult>) {
    let bar = hex_box([0.0; 3], [LENGTH, SIDE, SIDE], [4, 2, 2]).unwrap();
    let block = hex_box([LENGTH, 0.0, 0.0], [2.0 * SIDE, SIDE, SIDE], [3, 1, 1]).unwrap();
    let mut model = SolidModel::new(assemble_parts(&[("bar", &bar), ("block", &block)]).unwrap());
    for (set, e) in [("bar.all", STIFF), ("block.all", ratio * STIFF)] {
        let elastic = Material::isotropic_elastic(e, 0.0, 0.0, 0.0).unwrap();
        model.add_material(set, elastic).unwrap();
    }
    let held = [
        ("bar.xmin", 0),
        ("bar.ymin", 1),
        ("bar.zmin", 2),
        ("block.ymin", 1),
        ("block.zmin", 2),
    ];
    for (set, k) in held {
        model.add_constraint(Constraint::displacement(set, k, 0.0)).unwrap();
    }
    model.add_load(Load::pressure("block.xmax", PRESSURE)).unwrap();
    let penalty = 100.0 * STIFF / (0.5 * SIDE);
    let pair = ContactPair::new("bar.xmax", Target::Surface("block.xmin".into()), penalty).offset(-TOUCH);
    let options = ContactOptions::new(1, 1.0e-13).newton(NewtonOptions::new(1).max_iterations(30));
    let result = solve(&model, &[], &[], &[pair], &options);
    (model, result)
}

#[test]
fn r1_a_stiff_block_on_a_bar_is_solved_to_the_closed_form() {
    let mut missed = Vec::new();
    for ratio in [1.0, 1.0e2, 1.0e3] {
        let (model, result) = pressed(ratio);
        let result = result.unwrap_or_else(|e| panic!("ratio {ratio:e}: {e}"));
        for (i, s) in result.steps[0].solves.iter().enumerate() {
            println!(
                "R1 ratio {ratio:e}, solve {i}: penetration {:.2e}, rounding {:?}, residuals {:.1e?}, energies {:.1e?}",
                s.penetration, s.rounding, s.residuals, s.energies
            );
        }
        let exact = -PRESSURE * LENGTH / STIFF;
        let load = PRESSURE * SIDE * SIDE;
        let force: f64 = result.nodes.iter().map(|n| n.force).sum();
        let end = model.mesh().surface_set_nodes("bar.xmax").unwrap();
        let ends = end
            .iter()
            .map(|&n| (result.result.displacement(n)[0] / exact - 1.0).abs());
        let off = ends.chain([(force / load - 1.0).abs()]);
        for (i, off) in off.enumerate() {
            println!("R1 ratio {ratio:e}, value {i}: {off:.3e} (limit <= 1e-6)");
            if off.is_nan() || off > 1.0e-6 {
                missed.push((ratio, i, off));
            }
        }
    }
    assert!(missed.is_empty(), "missed: {missed:?}");
}

#[test]
fn r2_rounding_above_the_residual_tolerance_is_refused() {
    let said = pressed(1.0e7).1.expect_err("rounding above the tolerance").to_string();
    println!("R2: {said}");
    assert!(said.contains("not converged in 30 iterations"), "{said}");
}
