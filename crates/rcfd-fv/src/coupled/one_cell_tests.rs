//! F-1482 (ADR 1608): the control of the cause, and the count of bad solves in runs that converge.

use super::*;
use crate::bc::{FixedValue, Profile};
use rcfd_mesh::gen::box_2d;

/// `ny` rows of 8 cells, 1 m by 0.2 m, closed; every side turns at 1 rad/s, or stands still under gravity.
fn solver(ny: usize, nu: f64, tol: f64, turns: bool) -> CoupledSolver {
    let geom = Arc::new(FvGeometry::new(Arc::new(box_2d(8, ny, 1.0, 0.2, false, false).unwrap())).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    for side in ["xmin", "xmax", "ymin", "ymax"] {
        let faces = geom.mesh.patch(side).unwrap().faces();
        let wall = |f: usize| {
            let x = geom.mesh.face_centres()[f];
            if turns {
                [0.1 - x[1], x[0], 0.0]
            } else {
                [0.0; 3]
            }
        };
        u.set_bc(
            &geom,
            side,
            Box::new(FixedValue(Profile::PerFace(faces.map(wall).collect()))),
        )
        .unwrap();
    }
    let mut settings = CoupledSettings::new(nu);
    settings.convection = ConvScheme::Central;
    settings.linear.tol_rel = tol;
    let p = ScalarField::uniform("p", &geom, 0.0);
    let mut s = CoupledSolver::new(geom.clone(), u, p, settings).unwrap();
    if !turns {
        s.body_force = Some(BodyForce::uniform(&geom, [1.0, -9.81, 0.0]));
    }
    s
}

/// C1: with the continuity rows in the unit of the momentum rows, and nothing else changed, the default tolerance settles the box
/// without a warning.
#[test]
fn c1_rows_of_one_unit_settle_the_box() {
    let (mut one_unit, mut tight) = (solver(1, 1000.0, 1e-3, true), solver(1, 1000.0, 1e-10, true));
    one_unit.same_units = true;
    for _ in 0..200 {
        one_unit.iterate();
        tight.iterate();
    }
    let gap = |a: &Vec3, b: &Vec3| vec3::norm(vec3::sub(*a, *b));
    let pairs = one_unit.u.values.iter().zip(&tight.u.values);
    let far = pairs.fold(0.0, |m, (a, b)| crate::simple::nan_max(m, gap(a, b)));
    println!("C1: {far:.3e} of 1 m/s (limit 1e-8)");
    assert!(far <= 1e-8, "{far:e}");
    assert_eq!(one_unit.mass_unsolved_at, None);
}

/// The rule of B1: at most one bad solve in a row in a run that converges.
#[test]
fn runs_that_converge_have_no_bad_solves_in_a_row() {
    for (ny, nu, turns) in [
        (2, 1000.0, true),
        (4, 1.0, true),
        (1, 1.0, true),
        (1, 0.01, false),
        (8, 1000.0, false),
        (8, 0.01, false),
    ] {
        let mut s = solver(ny, nu, 1e-3, turns);
        let longest = (0..200)
            .map(|_| {
                s.iterate();
                s.bad_solves
            })
            .max()
            .unwrap();
        println!("B1 {ny} rows, nu {nu}, turns {turns}: {longest} in a row");
        assert!(longest <= 1, "{ny} rows, nu {nu}: {longest}");
    }
}
