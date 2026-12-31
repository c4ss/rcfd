//! F-1628 (ADR 1709 amendment 2): static solves of models that differ in their loads share one factor and keep the bits of
//! a solve of each (K); a model with another matrix gets a factor of its own (L).

use rcfd_fem::builders::hex_box;
use rcfd_fem::solve::{solve_static, solve_static_kept, KeptFactor, StaticOptions, StaticSolver};
use rcfd_fem::{Constraint, Load, Material, SolidModel, SolidResult};

/// A clamped steel bar, with `rigid` the end as a rigid set (the transformation path).
fn bar(rigid: bool) -> SolidModel {
    let mut m = SolidModel::new(hex_box([0.0; 3], [0.6, 0.1, 0.08], [6, 2, 2]).unwrap());
    m.add_material("all", Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    if rigid {
        m.add_constraint(Constraint::rigid_set("xmax", [0.6, 0.05, 0.04]))
            .unwrap();
    }
    m
}

/// The bar without a load and with each of two.
fn states(rigid: bool) -> Vec<SolidModel> {
    let mut out = vec![bar(rigid); 3];
    out[1].add_load(Load::traction("xmax", [1e6, 0.0, 2e4])).unwrap();
    out[2].add_load(Load::traction("xmax", [-3e5, 1e4, 0.0])).unwrap();
    out
}

fn bits(r: &SolidResult) -> Vec<u64> {
    let stats = r.stats().unwrap();
    r.displacement_values()
        .iter()
        .chain(r.reactions().unwrap())
        .chain([&stats.relative_residual()])
        .map(|v| v.to_bits())
        .collect()
}

/// Solves `models` in turn with one [`KeptFactor`], each against [`solve_static`]; how many factors were made.
fn same(models: &[SolidModel], options: &StaticOptions) -> usize {
    let mut kept = KeptFactor::default();
    for (i, m) in models.iter().enumerate() {
        let got = solve_static_kept(m, options, &mut kept).unwrap();
        let want = solve_static(m, options).unwrap();
        assert_eq!(bits(&got), bits(&want), "model {i}");
        assert_eq!(got.stats().unwrap().solver(), want.stats().unwrap().solver());
    }
    kept.made()
}

#[test]
fn k_one_factor_gives_the_bits_of_a_factor_per_state() {
    let direct = StaticOptions::default();
    for rigid in [false, true] {
        let models = states(rigid);
        let largest = |m| {
            let r = solve_static(m, &direct).unwrap();
            r.displacement_values().iter().fold(0.0f64, |a, v| a.max(v.abs()))
        };
        assert_eq!(largest(&models[0]), 0.0);
        assert!(largest(&models[1]) > 0.0);
        assert_eq!(same(&models, &direct), 1, "rigid {rigid}");
    }
    let cg = StaticOptions::with_solver(StaticSolver::ConjugateGradient {
        tolerance: 1e-10,
        max_iterations: 5000,
    });
    assert_eq!(same(&states(false), &cg), 0, "CG has no factor");
}

#[test]
fn l_another_matrix_gets_its_own_factor() {
    let mut models = states(false);
    // fewer free equations, then the same number of them with another stiffness
    models[1]
        .add_constraint(Constraint::displacement("ymin", 1, 0.0))
        .unwrap();
    let mut soft = SolidModel::new(models[0].mesh().clone());
    soft.add_material("all", Material::isotropic_elastic(1.0e11, 0.3, 7850.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        soft.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    soft.add_load(Load::traction("xmax", [1e6, 0.0, 2e4])).unwrap();
    models.push(soft);
    assert_eq!(same(&models, &StaticOptions::default()), 4);
}
