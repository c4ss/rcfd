//! F-1822 (ADR 1878 D3): omega in the viscous layer beyond the wall cells. T1 the cells below y+ 3.5 hold the viscous value and the
//! others do not; T2 off, or on a mesh without such cells, not a bit changes.

use rcfd_fv::bc::FixedValue;
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_mesh::gen::box_2d;
use rcfd_turb::sst::VISCOUS_Y_PLUS;
use rcfd_turb::KOmegaSst;
use std::sync::Arc;

const NY: usize = 40;

/// A channel of height 2 with even cells after three sweeps in the linear profile `u = speed * d`, and its friction velocity.
fn channel(nu: f64, speed: f64, on: Option<bool>) -> (KOmegaSst, f64) {
    let geom = Arc::new(FvGeometry::new(Arc::new(box_2d(4, NY, 1.0, 2.0, true, false).unwrap())).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    for (v, x) in u.values.iter_mut().zip(geom.mesh.cell_centres()) {
        v[0] = speed * x[1].min(2.0 - x[1]);
    }
    for w in ["ymin", "ymax"] {
        u.set_bc(&geom, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    let mut m = KOmegaSst::new(geom.clone(), nu, &["ymin", "ymax"], 1e-3, 10.0).unwrap();
    if let Some(on) = on {
        m.set_viscous_omega(on);
    }
    for _ in 0..3 {
        m.update(&u, &vec![0.0; geom.mesh.n_faces()]);
    }
    let y = 1.0 / NY as f64;
    let u_tau = m.y_plus()[0] * nu / y;
    (m, u_tau)
}

#[test]
fn t1_the_cells_below_the_limit_hold_the_viscous_value() {
    // first centre at y+ 0.5, the next ones at 1.5, 2.5, 3.5 (the limit itself) and 4.5
    let nu = 1e-3;
    let y = 1.0 / NY as f64;
    let speed = (0.48 * nu / y).powi(2) / nu;
    let (m, u_tau) = channel(nu, speed, Some(true));
    let (off, _) = channel(nu, speed, None);
    let mut rows = [0; 2];
    for (c, &d) in m.wall_distance().iter().enumerate() {
        let (y_plus, law) = (u_tau * d / nu, 6.0 * nu / (0.075 * d * d));
        let (error, before) = (m.omega.values[c] / law - 1.0, off.omega.values[c] / law - 1.0);
        if d > 1.5 * y && y_plus < VISCOUS_Y_PLUS {
            assert!(error.abs() < 1e-5, "T1 y+ {y_plus:.2}: {error:.2e}");
            assert!(
                before.abs() > 0.05,
                "T1 y+ {y_plus:.2}: without the option {before:.2e}"
            );
            rows[0] += 1;
        } else if y_plus > 4.0 && y_plus < 8.0 {
            assert!(error.abs() > 1e-3, "T1 y+ {y_plus:.2}: set above the limit");
            rows[1] += 1;
        }
    }
    println!(
        "T1 u_tau {u_tau:.4}, cells set {} and looked at above {}",
        rows[0], rows[1]
    );
    assert!(rows[0] >= 16 && rows[1] >= 8, "T1 {rows:?}");
}

#[test]
fn t2_off_or_without_such_cells_not_a_bit_changes() {
    let bits = |m: &KOmegaSst| -> Vec<u64> { m.omega.values.iter().chain(&m.nut).map(|x| x.to_bits()).collect() };
    let nu = 1e-3;
    let low = (0.48 * nu * NY as f64).powi(2) / nu;
    assert_eq!(
        bits(&channel(nu, low, None).0),
        bits(&channel(nu, low, Some(false)).0),
        "T2 off"
    );
    // wall functions: the first centre near y+ 30
    let (on, u_tau) = channel(1e-5, 20.0, Some(true));
    let y_plus = u_tau / NY as f64 / 1e-5;
    println!("T2 first centre at y+ {y_plus:.1}");
    assert!(y_plus > 5.0, "T2 {y_plus}");
    assert_eq!(
        bits(&on),
        bits(&channel(1e-5, 20.0, None).0),
        "T2 no cell below the limit"
    );
}
