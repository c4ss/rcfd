//! F-1489 (ADR 1618), R1: a coupled run whose numbers are too large for a residual norm does not stand still as if it had settled;
//! the steady guard ends it, also with its runaway checks off.

use rcfd_core::vec3;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::coupled::{CoupledSettings, CoupledSolver};
use rcfd_fv::simple::SteadyGuard;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::box_2d;
use std::sync::Arc;

#[test]
fn r1_the_guard_sees_a_run_that_is_too_large_to_solve() {
    let g = Arc::new(FvGeometry::new(Arc::new(box_2d(4, 4, 1.0, 1.0, false, false).unwrap())).unwrap());
    let mut u = VectorField::uniform("u", &g, [1e90, 0.0, 0.0]);
    for side in ["xmin", "xmax", "ymin", "ymax"] {
        u.set_bc(&g, side, Box::new(FixedValue::vector(vec3::ZERO))).unwrap();
    }
    let p = ScalarField::uniform("p", &g, 0.0);
    let mut s = CoupledSolver::new(g.clone(), u, p, CoupledSettings::new(0.01)).unwrap();
    let info = s.iterate();
    println!("R1: {info:?}");
    let trip = SteadyGuard::new(false).check(&g, &info, &s.u, &s.p.values, &s.phi);
    println!("R1: {trip:?}");
    assert_eq!(trip.expect("the guard has to end this run").kind, "non_finite");
}
