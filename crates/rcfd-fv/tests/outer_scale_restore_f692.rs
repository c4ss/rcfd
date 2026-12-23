//! F-692 (ADR 1388 D4), check L: steps that are taken back with `PimpleSolver::restore` leave the history of
//! `PimpleSettings::outer_scale_window` as it was before them, on the small driven channel of ADR 0458.

use rcfd_core::vec3;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_mesh, Grading};
use std::f64::consts::PI;
use std::sync::Arc;

const DT: f64 = 0.05;

fn solver() -> PimpleSolver {
    let mesh = box_mesh([12, 6, 1], [2.0, 1.0, 0.2], [Grading::Uniform; 3]).unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("U", &geom, vec3::ZERO);
    for name in ["ymin", "ymax", "xmin"] {
        u.set_bc(&geom, name, Box::new(FixedValue::vector(vec3::ZERO))).unwrap();
    }
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut s = PimpleSettings::piso(1e-2);
    s.n_outer = 30;
    s.outer_pressure_tolerance = Some(1e-2);
    s.outer_scale_window = Some(3);
    PimpleSolver::new(geom, u, p, s)
}

fn step(s: &mut PimpleSolver, dt: f64) {
    let g = s.geom.clone();
    let v = (PI * (s.time + dt)).sin();
    s.u.set_bc(&g, "xmin", Box::new(FixedValue::vector([v, 0.0, 0.0])))
        .unwrap();
    s.step(dt);
    assert!(s.diverged.is_none());
}

fn bits(s: &PimpleSolver) -> Vec<u64> {
    let u = s.u.values.iter().flatten();
    u.chain(&s.p.values).chain(&s.phi).map(|x| x.to_bits()).collect()
}

/// L from step 5, and from step 10 (amendment 1), the peak of the inflow, after which the window acts.
#[test]
fn l_steps_taken_back_leave_the_window_as_it_was() {
    assert!(!taken_back_at(5));
    assert!(taken_back_at(10), "the window acts");
}

/// Whether an earlier step sets the scale of one of the six steps after the trials at step `first`.
fn taken_back_at(first: usize) -> bool {
    let (mut plain, mut tried) = (solver(), solver());
    for _ in 0..first {
        step(&mut plain, DT);
        step(&mut tried, DT);
    }
    let start = tried.snapshot();
    let history = tried.outer_scale_history();
    for _ in 0..2 {
        // one trial of step doubling, refused: the full step, then the two half steps from the same start
        step(&mut tried, DT);
        tried.restore(&start).unwrap();
        step(&mut tried, 0.5 * DT);
        step(&mut tried, 0.5 * DT);
        tried.restore(&start).unwrap();
        let now = tried.outer_scale_history();
        assert_eq!(now[now.len() - 2..], history[history.len() - 2..], "the last two steps");
    }
    for _ in 0..6 {
        step(&mut plain, DT);
        step(&mut tried, DT);
    }
    let differ = bits(&plain).iter().zip(bits(&tried)).filter(|(a, b)| **a != *b).count();
    println!("L from step {first}: {differ} values differ after 6 steps");
    assert_eq!(differ, 0, "L");
    let (a, b) = (
        &plain.outer_record[first..],
        &tried.outer_record[tried.outer_record.len() - 6..],
    );
    assert!(a == b, "L: {a:?}\n{b:?}");
    a.iter().any(|r| r.scale > r.first)
}
