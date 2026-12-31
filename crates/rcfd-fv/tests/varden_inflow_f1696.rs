//! F-1696, ADR 1781: a temperature at an opening that holds only for gas that comes in. The rows O1 to O5 and their limits are
//! those of the registration.

use rcfd_fv::bc::FixedValue;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_mesh, Grading};
use std::f64::consts::PI;
use std::sync::Arc;

const R: f64 = 287.0;
const GAMMA: f64 = 1.4;
const P: f64 = 1e5;
const HOT: f64 = 900.0;
const COLD: f64 = 300.0;
const L: f64 = 0.1;
const FASTEST: f64 = 5.0;
const STEPS: usize = 400;

/// The temperature at the opening `xmin`.
#[derive(Clone, Copy, PartialEq)]
enum Open {
    Free,
    Fixed,
    InflowOnly,
}

/// The duct of 20 boxes with gas of 900 K; the end `xmax` has the velocity that [`step`] gives.
fn duct(open: Open) -> VarDensitySolver {
    let mesh = box_mesh([20, 1, 1], [L, 0.01, 0.01], [Grading::Uniform; 3]).unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let gas = IdealGas {
        r: R,
        cp: GAMMA * R / (GAMMA - 1.0),
    };
    let mut s = VdSettings::new(
        gas,
        Property::Constant(1.8e-5),
        Property::Constant(0.0),
        Coupling::Simplec,
    );
    s.reference_pressure = P;
    s.alpha_h = 1.0;
    s.transient = Some(TransientSettings {
        scheme: TimeScheme::ImplicitEuler,
        max_inner: 200,
        tol: 1e-10,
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
    let mut t = ScalarField::uniform("T", &geom, HOT);
    p.set_bc(&geom, "xmin", Box::new(FixedValue::scalar(P))).unwrap();
    if open != Open::Free {
        t.set_bc(&geom, "xmin", Box::new(FixedValue::scalar(COLD))).unwrap();
    }
    for side in ["ymin", "ymax", "zmin", "zmax"] {
        u.set_bc(&geom, side, Box::new(rcfd_fv::bc::Symmetry)).unwrap();
    }
    u.set_bc(&geom, "xmax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    let mut sol = VarDensitySolver::new(geom, u, p, t, s).unwrap();
    if open == Open::InflowOnly {
        sol.set_inflow_temperature("xmin").unwrap();
    }
    sol
}

/// Time of a cycle in which 30 percent of the length goes out and comes in again.
fn cycle() -> f64 {
    0.3 * L * PI / FASTEST
}

/// One step with the velocity `u` at the end `xmax`.
fn step(sol: &mut VarDensitySolver, u: f64) {
    let geom = sol.geom.clone();
    let bc = Box::new(FixedValue::vector([u, 0.0, 0.0]));
    sol.u.set_bc(&geom, "xmax", bc).unwrap();
    let info = sol.advance(cycle() / STEPS as f64).unwrap();
    // far below the limits of the rows; the last digits may go on flickering at the tolerance of the run
    assert!(
        info.change <= 1e-8,
        "a step ended with a change of {:.1e} left",
        info.change
    );
    // the largest change may pass over a value that is no number
    let speeds = sol.u.values.iter().flatten();
    assert!(sol
        .t
        .values
        .iter()
        .chain(&sol.p.values)
        .chain(speeds)
        .all(|x| x.is_finite()));
}

/// The mass, its error and that of the energy so far.
#[derive(Default)]
struct Sums {
    mass: [f64; 2],
    energy: [f64; 2],
}

fn total(sol: &VarDensitySolver) -> f64 {
    sol.rho
        .iter()
        .zip(sol.geom.mesh.cell_volumes())
        .map(|(r, v)| r * v)
        .sum()
}

#[test]
fn o1_o2_one_way_it_is_the_free_and_the_fixed_condition() {
    let run = |open: Open, way: f64| {
        let mut sol = duct(open);
        for n in 1..=100 {
            step(&mut sol, way * FASTEST * (PI * n as f64 / 200.0).sin());
        }
        sol
    };
    let (a, b) = (run(Open::InflowOnly, -1.0), run(Open::Free, -1.0));
    for c in 0..a.p.values.len() {
        assert_eq!(a.t.values[c].to_bits(), b.t.values[c].to_bits(), "O1 T of cell {c}");
        assert_eq!(a.p.values[c].to_bits(), b.p.values[c].to_bits(), "O1 p of cell {c}");
        assert_eq!(
            a.u.values[c].map(f64::to_bits),
            b.u.values[c].map(f64::to_bits),
            "O1 u of cell {c}"
        );
    }
    let (a, b) = (run(Open::InflowOnly, 1.0), run(Open::Fixed, 1.0));
    let sound = (GAMMA * R * COLD).sqrt();
    let mut worst = [0.0_f64; 3];
    for c in 0..a.p.values.len() {
        worst[0] = worst[0].max((a.t.values[c] / b.t.values[c] - 1.0).abs());
        worst[1] = worst[1].max((a.p.values[c] / b.p.values[c] - 1.0).abs());
        worst[2] = worst[2].max((a.u.values[c][0] - b.u.values[c][0]).abs() / sound);
    }
    println!(
        "O2: T {:.2e}, p {:.2e}, u {:.2e}; T at the opening {:.1}",
        worst[0], worst[1], worst[2], a.t.values[0]
    );
    assert!(a.t.values[0] < 0.6 * HOT, "O2: no cold gas came in");
    assert!(worst.iter().all(|w| *w <= 1e-7), "O2");
}

#[test]
fn o3_o4_o5_a_cycle_brings_cold_gas_and_keeps_mass_and_energy() {
    let mut sol = duct(Open::InflowOnly);
    let start = total(&sol);
    let gas = sol.settings.gas;
    let volume: f64 = sol.geom.mesh.cell_volumes().iter().sum();
    let mut sums = Sums {
        mass: [0.0, start],
        energy: [0.0, start * gas.cp * HOT - P * volume],
    };
    for n in 1..=STEPS {
        // the gas goes out first, then comes in
        step(&mut sol, -FASTEST * (2.0 * PI * n as f64 / STEPS as f64).sin());
        let rest = sol.rest;
        let energy = rest.energy.expect("no balance of energy");
        for (sum, add) in [(&mut sums.mass, [rest.mass, rest.mass_in]), (&mut sums.energy, energy)] {
            sum[0] += add[0];
            sum[1] += add[1];
        }
    }
    let want = 0.7 + 0.3 * HOT / COLD;
    let is = total(&sol) / start;
    let errors = [sums.mass, sums.energy].map(|s| (s[0] / s[1]).abs());
    let most = *sol.inflow_changes().iter().max().unwrap();
    println!(
        "O3: {is:.5} of the mass, want {want:.5}; O4: mass {:.2e}, energy {:.2e}; O5: {most} changes of a face",
        errors[0], errors[1]
    );
    assert!(
        (is / want - 1.0).abs() <= 5e-3,
        "O3: {is} of the mass at the start, want {want}"
    );
    assert!(errors[0] <= 1e-8 && errors[1] <= 1e-7, "O4: {errors:?}");
    assert!((1..=2).contains(&most), "O5: {most} changes");
}

#[test]
fn o5_a_face_without_flow_keeps_its_state() {
    let mut sol = duct(Open::InflowOnly);
    for _ in 0..100 {
        step(&mut sol, 0.0);
    }
    assert!(
        sol.inflow_changes().iter().all(|n| *n == 0),
        "O5: {:?}",
        sol.inflow_changes()
    );
    assert!(
        sol.t.values.iter().all(|t| (t / HOT - 1.0).abs() < 1e-9),
        "O5: the gas at rest changed"
    );
}
