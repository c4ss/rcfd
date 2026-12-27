//! F-1489 (ADR 1618), R1 and R2: a steady run whose numbers are too large for a residual norm does not stand still as if it had
//! settled; the steady guard ends it. With the runaway checks off the state stays finite and the run goes on, as before.

use rcfd_core::vec3;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::coupled::{CoupledSettings, CoupledSolver};
use rcfd_fv::simple::{Coupling, IterationInfo, SimpleSettings, SimpleSolver, SteadyGuard};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::box_2d;
use std::sync::Arc;

fn fields() -> (Arc<FvGeometry>, VectorField, ScalarField) {
    let g = Arc::new(FvGeometry::new(Arc::new(box_2d(4, 4, 1.0, 1.0, false, false).unwrap())).unwrap());
    let mut u = VectorField::uniform("u", &g, [1e90, 0.0, 0.0]);
    for side in ["xmin", "xmax", "ymin", "ymax"] {
        u.set_bc(&g, side, Box::new(FixedValue::vector(vec3::ZERO))).unwrap();
    }
    let p = ScalarField::uniform("p", &g, 0.0);
    (g, u, p)
}

/// What the guard records after the iteration, with and without the runaway checks.
fn trips(
    g: &FvGeometry,
    i: &IterationInfo,
    u: &VectorField,
    p: &ScalarField,
    phi: &[f64],
) -> [Option<&'static str>; 2] {
    println!("R1: {i:?}");
    [true, false].map(|on| {
        let trip = SteadyGuard::new(on).check(g, i, u, &p.values, phi);
        println!("R1: runaway checks {on}: {trip:?}");
        trip.map(|t| t.kind)
    })
}

#[test]
fn r1_r2_a_coupled_run_too_large_to_solve() {
    let (g, u, p) = fields();
    let mut s = CoupledSolver::new(g.clone(), u, p, CoupledSettings::new(0.01)).unwrap();
    let info = s.iterate();
    assert_eq!(trips(&g, &info, &s.u, &s.p, &s.phi), [Some("non_finite"), None]);
}

/// R2 is only printed here: the pressure step may leave a state of its own.
#[test]
fn r1_a_simple_run_too_large_to_solve() {
    let (g, u, p) = fields();
    let mut s = SimpleSolver::new(g.clone(), u, p, SimpleSettings::new(0.01, Coupling::Simple));
    let info = s.iterate();
    assert!(info.overflow, "{info:?}");
    assert_eq!(trips(&g, &info, &s.u, &s.p, &s.phi)[0], Some("non_finite"));
}
