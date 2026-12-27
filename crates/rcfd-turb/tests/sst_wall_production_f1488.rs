//! F-1488 (ADR 1616), row K1: one sweep of k-omega SST in wall cells below y+ 5 whose k has vanished. Without the option omega grows
//! about sixfold, with it not at all.

use rcfd_fv::bc::FixedValue;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_mesh::gen::box_2d;
use rcfd_turb::sst::wall_omega;
use rcfd_turb::KOmegaSst;
use std::sync::Arc;

/// Largest omega of a wall cell after one long step, over its value before, and the largest y+ of the walls.
fn growth(bounded: bool) -> (f64, f64) {
    let (nu, ny) = (0.01, 10);
    let geom = Arc::new(FvGeometry::new(Arc::new(box_2d(4, ny, 1.0, 2.0, true, false).unwrap())).unwrap());
    // the start is the wall value, so that nothing diffuses from the wall
    let start = wall_omega(nu, 1.0 / ny as f64);
    let mut u = VectorField::uniform("U", &geom, [0.9, 0.0, 0.0]);
    for w in ["ymin", "ymax"] {
        u.set_bc(&geom, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    let mut m = KOmegaSst::new(geom.clone(), nu, &["ymin", "ymax"], 1e-12, start).unwrap();
    m.bounded_wall_production = bounded;
    m.begin_step(1e3, TimeScheme::ImplicitEuler);
    m.update(&u, &vec![0.0; geom.mesh.n_faces()]);
    let own = geom.mesh.owner();
    let walls = m.wall_nut.iter().map(|&(f, _)| m.omega.values[own[f]] / start);
    (
        walls.fold(0.0, f64::max),
        m.y_plus().iter().copied().fold(0.0, f64::max),
    )
}

#[test]
fn k1_omega_of_a_wall_cell_without_k_does_not_grow() {
    let ((limited, y_plus), (bounded, _)) = (growth(false), growth(true));
    println!("K1 y+ {y_plus:.2}: omega grows {limited:.3} times, with the bound {bounded:.4}");
    assert!(y_plus > 1.0 && y_plus < 5.0, "K1 y+ {y_plus}");
    assert!(limited > 3.0, "K1 without the bound {limited}");
    assert!(bounded <= 1.05, "K1 with the bound {bounded}");
}
