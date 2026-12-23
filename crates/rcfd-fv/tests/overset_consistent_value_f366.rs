//! F-366 (ADR 1404), check O: the overset step refuses the consistent correctors asked for with the value
//! `PimpleSettings::consistent` alone, without the older field `consistent_correctors`.

use rcfd_fv::overset::{MassMode, OversetSolver};
use rcfd_fv::pimple::PimpleSettings;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::rectilinear_2d;
use std::sync::Arc;

#[test]
fn o_the_value_alone_is_refused() {
    let x: Vec<f64> = (0..=4).map(|i| 0.25 * i as f64).collect();
    let geom = Arc::new(FvGeometry::new(Arc::new(rectilinear_2d(&x, &x, 0.1).unwrap())).unwrap());
    let build = |enabled: bool| {
        let mut s = PimpleSettings::piso(0.01);
        s.convection = rcfd_fv::convection::ConvScheme::Central;
        s.consistent.enabled = enabled;
        let u = VectorField::uniform("U", &geom, [0.0; 3]);
        let p = ScalarField::uniform("p", &geom, 0.0);
        OversetSolver::new(geom.clone(), u, p, s, MassMode::Conservative, None)
            .err()
            .map(|e| e.to_string())
    };
    assert_eq!(build(false), None, "O: the negative control");
    let e = build(true).expect("O: not refused");
    println!("O: {e}");
    assert!(e.contains("a setting outside the overset path"), "O: {e}");
}
