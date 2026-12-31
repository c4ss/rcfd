//! F-1697, ADR 1782: the pressure at an opening is the total pressure of the gas that comes in. The rows I1 and I2 and their limits
//! are those of the registration.

use rcfd_fv::bc::{FixedValue, Symmetry};
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_mesh, Grading};
use std::sync::Arc;

const R: f64 = 287.0;
const CP: f64 = 3.5 * R;
const P: f64 = 1e5;
const T: f64 = 300.0;
const START: usize = 50;

/// A duct of 20 boxes without friction, open at `xmin`, after `steps` steps of 1 ms. The velocity at `xmax` grows to `u_end` over the
/// first `START` of them.
fn duct(u_end: f64, total: bool, steps: usize) -> VarDensitySolver {
    let mesh = box_mesh([20, 1, 1], [0.1, 0.01, 0.01], [Grading::Uniform; 3]).unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let none = Property::Constant(0.0);
    let mut s = VdSettings::new(IdealGas { r: R, cp: CP }, none, none, Coupling::Simplec);
    s.reference_pressure = P;
    s.alpha_h = 1.0;
    s.transient = Some(TransientSettings {
        scheme: TimeScheme::ImplicitEuler,
        max_inner: 300,
        tol: 1e-11,
    });
    for (tol, max) in [
        (&mut s.momentum_solver.tol_rel, &mut s.momentum_solver.max_iter),
        (&mut s.pressure_solver.tol_rel, &mut s.pressure_solver.max_iter),
        (&mut s.energy_solver.tol_rel, &mut s.energy_solver.max_iter),
    ] {
        (*tol, *max) = (1e-11, 20000);
    }
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    let mut p = ScalarField::uniform("p", &geom, P);
    let mut t = ScalarField::uniform("T", &geom, T);
    p.set_bc(&geom, "xmin", Box::new(FixedValue::scalar(P))).unwrap();
    if u_end > 0.0 {
        t.set_bc(&geom, "xmin", Box::new(FixedValue::scalar(T))).unwrap();
    }
    for side in ["ymin", "ymax", "zmin", "zmax"] {
        u.set_bc(&geom, side, Box::new(Symmetry)).unwrap();
    }
    u.set_bc(&geom, "xmax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    let mut sol = VarDensitySolver::new(geom.clone(), u, p, t, s).unwrap();
    if total {
        sol.set_inflow_total_pressure("xmin").unwrap();
    }
    for n in 1..=steps {
        let now = u_end * (n as f64 / START as f64).min(1.0);
        let bc = Box::new(FixedValue::vector([now, 0.0, 0.0]));
        sol.u.set_bc(&geom, "xmax", bc).unwrap();
        let step = sol.advance(1e-3).unwrap();
        assert!(step.change.is_finite(), "the run diverged at time {}", step.time);
    }
    // the largest change may pass over a value that is no number
    let speeds = sol.u.values.iter().flatten();
    assert!(sol
        .t
        .values
        .iter()
        .chain(&sol.p.values)
        .chain(speeds)
        .all(|x| x.is_finite()));
    sol
}

/// The duct with gas drawn in at `v`: `p` and `u` of the cells against the isentropic formula.
fn drawn_in(row: &str, v: f64) {
    let sol = duct(v, true, 300);
    let t0 = T + 0.5 * v * v / CP;
    let p = P * (T / t0).powf(CP / R);
    let off = |x: &[f64], want: f64| x.iter().map(|x| (x / want - 1.0).abs()).fold(0.0, f64::max);
    let u: Vec<f64> = sol.u.values.iter().map(|u| u[0]).collect();
    let (dp, du, dt) = (off(&sol.p.values, p), off(&u, v), off(&sol.t.values, T));
    println!(
        "{row}: p {dp:.2e}, u {du:.2e}, T {dt:.2e} (1e-6); the static pressure is {:.1} Pa lower",
        P - p
    );
    assert!(dp.max(du) <= 1e-6, "{row}: p {dp:.2e}, u {du:.2e}");
}

#[test]
fn i1_gas_that_comes_in_has_the_pressure_given_as_its_total_pressure() {
    drawn_in("I1", 50.0);
}

#[test]
fn i10_also_where_the_density_falls_with_the_pressure() {
    drawn_in("I10", 200.0);
}

#[test]
fn i2_gas_that_leaves_does_not_see_the_key() {
    let (a, b) = (duct(-20.0, true, 60), duct(-20.0, false, 60));
    for c in 0..a.p.values.len() {
        assert_eq!(a.p.values[c].to_bits(), b.p.values[c].to_bits(), "I2 p of cell {c}");
        assert_eq!(a.t.values[c].to_bits(), b.t.values[c].to_bits(), "I2 T of cell {c}");
        assert_eq!(
            a.u.values[c].map(f64::to_bits),
            b.u.values[c].map(f64::to_bits),
            "I2 u of cell {c}"
        );
    }
}
