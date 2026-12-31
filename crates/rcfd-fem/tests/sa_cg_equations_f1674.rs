//! F-1674 (ADR 1756), by library calls: a body that linear equations, a rigid set or springs leave free to move is refused by
//! the preconditioned conjugate gradients (G), and without the switch they refuse every such model (H).

use rcfd_fem::builders::hex_box;
use rcfd_fem::solve::{solve_static, CgPreconditioner, StaticOptions, StaticSolver};
use rcfd_fem::{Constraint, ElasticSupport, FemError, LinearTerm, Load, Material, SolidModel};

fn options() -> StaticOptions {
    StaticOptions::with_solver(StaticSolver::PreconditionedCg {
        preconditioner: CgPreconditioner::BlockJacobi,
        tolerance: 1e-10,
        max_iterations: 2000,
    })
}

/// A block held along each of `held`, (set, component), and pulled at its end.
fn block(held: &[(&str, usize)]) -> SolidModel {
    let mut m = SolidModel::new(hex_box([0.0; 3], [1.0, 0.5, 0.4], [4, 2, 2]).unwrap());
    m.add_material("all", Material::isotropic_elastic(2.0e11, 0.3, 7800.0, 0.0).unwrap())
        .unwrap();
    for &(set, c) in held {
        m.add_constraint(Constraint::displacement(set, c, 0.0)).unwrap();
    }
    m.add_load(Load::traction("xmax", [1.0e6, 0.0, 0.0])).unwrap();
    m
}

/// `u_x` of every node of `xmax` is that of the first.
fn flat(m: &mut SolidModel) {
    let nodes = m.mesh().node_set("xmax").unwrap().to_vec();
    for &n in &nodes[1..] {
        let terms = vec![LinearTerm::new(n, 0, 1.0), LinearTerm::new(nodes[0], 0, -1.0)];
        m.add_constraint(Constraint::linear(terms, 0.0)).unwrap();
    }
}

fn rigid(m: &mut SolidModel) {
    m.add_constraint(Constraint::rigid_set("xmax", [1.5, 0.0, 0.0]))
        .unwrap();
}

fn springs(m: &mut SolidModel) {
    m.add_support(ElasticSupport::nodal_spring("xmin", 0, 1.0e9)).unwrap();
}

type Case<'a> = (
    &'a str,
    &'a [(&'a str, usize)],
    &'a [(&'a str, usize)],
    fn(&mut SolidModel),
);

/// What is held, what is held with the missing plane, and the equations.
const CASES: [Case; 3] = [
    (
        "a flat face",
        &[("xmin", 0), ("zmin", 2)],
        &[("xmin", 0), ("ymin", 1), ("zmin", 2)],
        flat,
    ),
    (
        "a rigid set",
        &[("xmin", 0), ("ymin", 1)],
        &[("xmin", 0), ("ymin", 1), ("zmin", 2)],
        rigid,
    ),
    ("springs", &[("ymin", 1)], &[("ymin", 1), ("zmin", 2)], springs),
];

#[test]
fn g_a_body_that_can_still_move_is_refused() {
    for (name, loose, held, equations) in CASES {
        let solve = |planes| {
            let mut m = block(planes);
            equations(&mut m);
            (solve_static(&m, &options().linear_equations()), m)
        };
        let e = solve(loose).0.expect_err(name);
        println!("G {name}: {e}");
        assert!(
            matches!(e, FemError::RigidBodyMotionFree { part_node: 0, .. }),
            "{name}: {e:?}"
        );
        let (r, m) = solve(held);
        let r = r.unwrap_or_else(|e| panic!("{name}: {e}"));
        let direct = solve_static(&m, &StaticOptions::default()).unwrap();
        let (u, want) = (r.displacement_values(), direct.displacement_values());
        let size = want.iter().fold(0.0f64, |a, x| a.max(x.abs()));
        let off = u.iter().zip(want).fold(0.0f64, |a, (x, y)| a.max((x - y).abs())) / size;
        println!("G {name}, held: {off:e} off the direct solver (limit 1e-6)");
        assert!(off <= 1e-6, "{name}: {off:e}");
    }
}

#[test]
fn h_without_the_switch_the_library_refuses() {
    for (name, _, held, equations) in CASES {
        let mut m = block(held);
        equations(&mut m);
        let e = solve_static(&m, &options()).expect_err(name);
        println!("H {name}: {e}");
        assert!(
            matches!(e, FemError::InvalidValue { key: "solver", .. }),
            "{name}: {e:?}"
        );
    }
}
