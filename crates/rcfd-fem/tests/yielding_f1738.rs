//! F-1738 (ADR 1794), by library calls: A1 a uniform block stretched, pressed and stretched again under each rule of
//! hardening, against the return map in one dimension; E the patch test of two blocks in contact beyond yield, with friction.
//! F1, the tangent against differences, is beside the code. Every value is printed.

mod common;

use common::Checks;
use rcfd_fem::builders::hex_box;
use rcfd_fem::contact::friction::Stage;
use rcfd_fem::contact::yielding::{solve_stages, Curve, Hardening, Law};
use rcfd_fem::contact::{ContactOptions, ContactPair, Target};
use rcfd_fem::recover::IntegrationPointField;
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::{Constraint, Material, SolidMesh, SolidModel};

const YOUNG: f64 = 7.0e10;
const STRENGTH: f64 = 2.0e8;

fn steel(model: &mut SolidModel, set: &str) {
    let m = Material::isotropic_elastic(YOUNG, 0.3, 2700.0, 0.0).unwrap();
    model.add_material(set, m).unwrap();
}

fn hold(model: &mut SolidModel, set: &str, component: usize, value: f64) {
    model
        .add_constraint(Constraint::displacement(set, component, value))
        .unwrap();
}

/// A1.
#[test]
fn a1_a_uniform_block_over_a_load_cycle() {
    let mut c = Checks::new();
    let mesh: SolidMesh = hex_box([0.0; 3], [1.0, 0.5, 0.5], [3, 2, 2]).unwrap();
    let h = 5.0e9;
    for (name, h, rule) in [
        ("no hardening", 0.0, Hardening::Isotropic),
        ("isotropic", h, Hardening::Isotropic),
        ("kinematic", h, Hardening::Kinematic),
    ] {
        let ends = [0.008, -0.004, 0.006, 0.0];
        let model = |pull: f64| {
            let mut m = SolidModel::new(mesh.clone());
            steel(&mut m, "all");
            for (set, k) in [("xmin", 0), ("ymin", 1), ("zmin", 2)] {
                hold(&mut m, set, k, 0.0);
            }
            hold(&mut m, "xmax", 0, pull);
            m
        };
        let law = Law {
            strength: Curve::constant(STRENGTH),
            hardening: Curve::constant(h),
            rule,
        };
        let (mut plastic, mut total) = (0.0, 0.0);
        let models = ends.map(model);
        for (n, end) in ends.into_iter().enumerate() {
            let kin = if rule == Hardening::Kinematic { h } else { 0.0 };
            let trial = YOUNG * (end - plastic);
            let over: f64 = trial - kin * plastic;
            let flow = ((over.abs() - STRENGTH - (h - kin) * total) / (YOUNG + h)).max(0.0);
            plastic += flow * over.signum();
            total += flow;
            let stress = YOUNG * (end - plastic);
            let stages: Vec<Stage> = models[..=n].iter().map(|m| Stage::new(m, 2)).collect();
            let s = solve_stages(
                &stages,
                &[],
                &ContactOptions::new(1, 0.0),
                &[(0, law.clone())],
                None,
                false,
            )
            .unwrap();
            let mut last = models[n].clone();
            last.set_plastic_strain(s.yielded.plastic.clone()).unwrap();
            let field = IntegrationPointField::from_result(&last, &s.contact.result).unwrap();
            let off = field
                .stress()
                .iter()
                .flat_map(|s| [s[0] - stress, s[1], s[2], s[3], s[4], s[5]]);
            let off = off.fold(0.0f64, |m, x| m.max(x.abs())) / STRENGTH;
            c.at_most(&format!("A1 {name}, stage {}: stress {stress:.4e}", n + 1), off, 1e-8);
            let strains = s.yielded.stages[n].iter();
            let off = strains.fold(0.0f64, |m, a| m.max((a - total).abs())) * YOUNG / STRENGTH;
            c.at_most(
                &format!("A1 {name}, stage {}: plastic strain {total:.4e}", n + 1),
                off,
                1e-8,
            );
        }
    }
    c.finish();
}

/// E.
#[test]
fn e_two_blocks_in_contact_beyond_yield_pass_the_patch_test() {
    let mut c = Checks::new();
    let cells = [3, 3, 2];
    let low = hex_box([0.0; 3], [0.03, 0.03, 0.02], cells).unwrap();
    let top = hex_box([0.0, 0.0, 0.02], [0.03, 0.03, 0.02], cells).unwrap();
    let mesh = assemble_parts(&[("low", &low), ("top", &top)]).unwrap();
    let h = 5.0e9;
    let strain = -0.006;
    let stress = -(STRENGTH + h / (YOUNG + h) * (YOUNG * -strain - STRENGTH));
    let law = Law {
        strength: Curve::constant(STRENGTH),
        hardening: Curve::constant(h),
        rule: Hardening::Isotropic,
    };
    let pair = ContactPair::new("top.zmin", Target::Surface("low.zmax".into()), 1e14);
    let pressed = |push: f64, rough: bool| {
        let mut m = SolidModel::new(mesh.clone());
        steel(&mut m, "low.all");
        steel(&mut m, "top.all");
        hold(&mut m, "low.zmin", 2, 0.0);
        hold(&mut m, "top.zmax", 2, strain * 0.04);
        for body in ["low", "top"] {
            hold(&mut m, &format!("{body}.ymin"), 1, 0.0);
            hold(
                &mut m,
                &format!("{body}.xmin"),
                0,
                if body == "top" { push } else { 0.0 },
            );
            if rough {
                hold(
                    &mut m,
                    &format!("{body}.xmax"),
                    0,
                    if body == "top" { push } else { 0.0 },
                );
            }
        }
        m
    };
    let laws = [(0, law.clone()), (1, law)];
    let options = ContactOptions::new(1, 1e-12).small_sliding(true);
    let m = pressed(0.0, false);
    let s = solve_stages(
        &[Stage::new(&m, 3)],
        std::slice::from_ref(&pair),
        &options,
        &laws,
        None,
        false,
    )
    .unwrap();
    let mut last = m.clone();
    last.set_plastic_strain(s.yielded.plastic.clone()).unwrap();
    let field = IntegrationPointField::from_result(&last, &s.contact.result).unwrap();
    let off = field
        .stress()
        .iter()
        .flat_map(|s| [s[2] - stress, s[0], s[1], s[3], s[4], s[5]]);
    let off = off.fold(0.0f64, |m, x| m.max(x.abs())) / STRENGTH;
    c.at_most("E stress", off, 1e-6);

    let (still, pushed) = (pressed(0.0, true), pressed(1e-3, true));
    let options = options.max_augmentations(400).max_cycles(200);
    let rough = [pair.friction(0.1)];
    let stages = [Stage::new(&still, 3), Stage::new(&pushed, 3)];
    let s = solve_stages(&stages, &rough, &options, &laws, None, false).unwrap();
    let normal: f64 = s.contact.nodes.iter().map(|n| n.force).sum();
    let along = s.contact.steps[5]
        .friction
        .iter()
        .map(|f| f.force[0])
        .sum::<f64>()
        .abs();
    c.at_most(
        "E friction force over the normal force",
        (along / normal / 0.1 - 1.0).abs(),
        1e-6,
    );
    c.finish();
}
