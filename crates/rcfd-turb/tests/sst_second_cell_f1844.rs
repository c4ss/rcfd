//! F-1844 (ADR 1900): omega of the cells next to the wall cells. T1 a second cell of weight 1 holds the viscous value, one in the
//! fade lies between that and the equation, a third cell is left alone; off, or with every second centre beyond y+ 6, not a bit changes.

use rcfd_fv::bc::FixedValue;
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_mesh::gen::box_2d;
use rcfd_turb::sst::second_cell_weight;
use rcfd_turb::KOmegaSst;
use std::sync::Arc;

const NY: usize = 40;
const NU: f64 = 1e-3;

/// A channel of height 2 with even cells after three sweeps in the linear profile whose first centre lies at `y_plus`; the second one
/// lies three times as high.
fn channel(y_plus: f64, on: Option<bool>) -> KOmegaSst {
    let geom = Arc::new(FvGeometry::new(Arc::new(box_2d(4, NY, 1.0, 2.0, true, false).unwrap())).unwrap());
    let speed = (y_plus * NU * NY as f64).powi(2) / NU;
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    for (v, x) in u.values.iter_mut().zip(geom.mesh.cell_centres()) {
        v[0] = speed * x[1].min(2.0 - x[1]);
    }
    for w in ["ymin", "ymax"] {
        u.set_bc(&geom, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    let mut m = KOmegaSst::new(geom.clone(), NU, &["ymin", "ymax"], 1e-3, 10.0).unwrap();
    if let Some(on) = on {
        m.set_second_cells(on);
    }
    for _ in 0..3 {
        m.update(&u, &vec![0.0; geom.mesh.n_faces()]);
    }
    m
}

/// Omega over its viscous value in the cells of one row, counted from the wall, both walls.
fn row(m: &KOmegaSst, number: usize) -> Vec<f64> {
    let d = (2 * number - 1) as f64 / NY as f64;
    let cells = m.wall_distance().iter().zip(&m.omega.values);
    cells
        .filter(|(y, _)| (*y - d).abs() < 1e-9)
        .map(|(y, w)| w * 0.075 * y * y / (6.0 * NU))
        .collect()
}

#[test]
fn t1_the_second_cell_is_drawn_and_no_other() {
    // second centres at y+ 1.44 (weight 1) and near 4.8 (in the fade)
    let (on, off) = (channel(0.48, Some(true)), channel(0.48, None));
    let (second, before) = (row(&on, 2), row(&off, 2));
    println!("T1 weight 1: {second:?}, without {before:?}");
    assert_eq!(second.len(), 8);
    assert!(second.iter().all(|x| (x - 1.0).abs() < 1e-5), "T1 {second:?}");
    assert!(before.iter().all(|x| (x - 1.0).abs() > 0.05), "T1 {before:?}");
    let third = row(&on, 3);
    println!("T1 third cells: {third:?}");
    assert!(third.iter().all(|x| (x - 1.0).abs() > 1e-3), "T1 third {third:?}");

    let (on, off) = (channel(1.6, Some(true)), channel(1.6, None));
    for (x, without) in row(&on, 2).into_iter().zip(row(&off, 2)) {
        println!("T1 in the fade: {x:.4}, without {without:.4}");
        let share = (x - 1.0) / (without - 1.0);
        assert!(
            share > 0.01 && share < 0.99,
            "T1 in the fade: {x} between 1 and {without}"
        );
    }
}

#[test]
fn t1_the_weight_falls_in_a_line() {
    for (y_plus, weight) in [
        (0.1, 1.0),
        (3.5, 1.0),
        (4.0, 0.8),
        (4.75, 0.5),
        (5.5, 0.2),
        (6.0, 0.0),
        (30.0, 0.0),
    ] {
        let found = second_cell_weight(y_plus);
        assert!((found - weight).abs() < 1e-12, "T1 y+ {y_plus}: {found}");
    }
}

#[test]
fn t1_off_or_beyond_the_fade_not_a_bit_changes() {
    let bits = |m: &KOmegaSst| -> Vec<u64> { m.omega.values.iter().chain(&m.nut).map(|x| x.to_bits()).collect() };
    assert_eq!(bits(&channel(0.48, None)), bits(&channel(0.48, Some(false))), "T1 off");
    assert_eq!(
        bits(&channel(2.3, None)),
        bits(&channel(2.3, Some(true))),
        "T1 beyond y+ 6"
    );
}
