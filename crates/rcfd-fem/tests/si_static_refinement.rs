//! F-455 (ADR 0397): the residual of the direct static solve on twelve slender cantilevers (Tet4, Hex8, Tet10; L/h = 5,
//! 10, 20, 40) and one step of iterative refinement with a compensated residual. Checks A1 to A6, C1 to C6, U1, U2, the
//! negative controls N1 to N3 and the records X1 of the registration; A2 and A3 (the relative residual 1e-14, a registered
//! expected miss) in the ignored record `a2_a3_relative_residual_1e14_known_miss`; A5 (missed in run 1) in the ignored
//! record `a1_a4_to_a6_c1_to_c5_n1_n2_x1_cantilevers_known_miss`, the other checks in `a1_a4_a6_c1_to_c5_n1_n2_x1_met_clauses`. A7 (a) is in
//! `si_static_refinement_defaults.rs`.

use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::mesh::ElementKind;
use rcfd_fem::solve::{solve_static, CgPreconditioner, StaticOptions, StaticSolver};
use rcfd_fem::{Constraint, FemError, LinearTerm, Load, Material, SolidModel};
use rcfd_linalg::precond::IcOptions;

const H: f64 = 0.2;

/// The cantilever of D4 (the same as `si_static_refinement_defaults.rs`).
fn cantilever(kind: ElementKind, s: usize) -> SolidModel {
    let lengths = [s as f64 * H, H, H];
    let div = [s, 2, 2];
    let mesh = match kind {
        ElementKind::Hex8 => hex_box([0.0; 3], lengths, div).unwrap(),
        ElementKind::Tet4 => tet_box([0.0; 3], lengths, div).unwrap(),
        _ => upgrade_to_tet10(&tet_box([0.0; 3], lengths, div).unwrap()).unwrap().0,
    };
    let mut model = SolidModel::new(mesh);
    model
        .add_material("all", Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 0.0).unwrap())
        .unwrap();
    for k in 0..3 {
        model.add_constraint(Constraint::displacement("xmin", k, 0.0)).unwrap();
    }
    model.add_load(Load::traction("xmax", [0.0, 0.0, -1e6])).unwrap();
    model
}

#[test]
fn c6_refusals() {
    let model = cantilever(ElementKind::Hex8, 5);
    let solvers = [
        StaticSolver::ConjugateGradient {
            tolerance: 1e-10,
            max_iterations: 1000,
        },
        StaticSolver::PreconditionedCg {
            preconditioner: CgPreconditioner::IncompleteCholesky(IcOptions::default()),
            tolerance: 1e-10,
            max_iterations: 1000,
        },
    ];
    for solver in solvers {
        let e = solve_static(&model, &StaticOptions::with_solver(solver).refinement(1)).unwrap_err();
        println!("C6: {e}");
        assert!(
            matches!(&e, FemError::Solver { reason, .. } if reason.contains("ADR 0397")),
            "{e}"
        );
    }
    let mut m = cantilever(ElementKind::Hex8, 5);
    let node = m.mesh().node_set("xmax").unwrap()[0];
    m.add_constraint(Constraint::linear(vec![LinearTerm::new(node, 1, 1.0)], 0.0))
        .unwrap();
    assert!(
        solve_static(&m, &StaticOptions::default()).is_ok(),
        "the transformation model solves by default"
    );
    let e = solve_static(&m, &StaticOptions::default().refinement(1)).unwrap_err();
    println!("C6: {e}");
    assert!(
        matches!(&e, FemError::Solver { reason, .. } if reason.contains("ADR 0397")),
        "{e}"
    );
}
