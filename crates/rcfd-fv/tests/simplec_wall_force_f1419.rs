//! F-1419 (ADR 1539): a fluid at rest under a body force in the steady kernel, library level (rows L1 to L6 and VD). `simplec` with
//! its default wall pressure keeps a false flow beside the walls; with `simplec_wall_compensation` it does not.

use rcfd_fv::pressure_interp::PressureInterpolation;
use rcfd_fv::simple::{BodyForce, Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::varden::{DensityMode, IdealGas, Property, VarDensitySolver, VdSettings};
use rcfd_fv::{FixedValue, FvGeometry, ScalarField, Symmetry, VectorField};
use rcfd_mesh::gen::{box_2d, box_mesh, Grading};
use std::sync::Arc;

fn largest(u: &VectorField) -> f64 {
    u.values.iter().flatten().fold(
        0.0,
        |m: f64, x| if x.is_finite() { m.max(x.abs()) } else { f64::INFINITY },
    )
}

/// Every wall of the unit box at rest.
fn closed(g: &FvGeometry) -> VectorField {
    let mut u = VectorField::uniform("U", g, [0.0; 3]);
    for patch in ["xmin", "xmax", "ymin", "ymax"] {
        u.set_bc(g, patch, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    u
}

fn square(n: usize) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(box_2d(n, n, 1.0, 1.0, false, false).unwrap())).unwrap())
}

/// The box of ADR 1506 with a unit force along -y, or with the force `3x` along x (its wall value is that of the wall).
fn solver(n: usize, coupling: Coupling, linear_force: bool) -> SimpleSolver {
    let g = square(n);
    let force = if linear_force {
        let x: Vec<f64> = g.mesh.cell_centres().iter().map(|c| c[0]).collect();
        let b: Vec<f64> = g.mesh.face_centres()[g.n_internal..].iter().map(|c| c[0]).collect();
        BodyForce::from_scalar(&g, &x, &b, [3.0, 0.0, 0.0])
    } else {
        BodyForce::uniform(&g, [0.0, -1.0, 0.0])
    };
    let (u, p) = (closed(&g), ScalarField::uniform("p", &g, 0.0));
    let mut set = SimpleSettings::new(0.01, coupling);
    if coupling == Coupling::Simple {
        (set.alpha_u, set.alpha_p) = (0.7, 0.3);
    }
    let mut s = SimpleSolver::new(g, u, p, set);
    s.body_force = Some(force);
    s
}

fn after(s: &mut SimpleSolver, iterations: usize) -> f64 {
    for _ in 0..iterations {
        s.iterate();
    }
    largest(&s.u)
}

#[test]
fn l1_l2_the_default_ends_in_a_false_steady_flow() {
    let mut s = solver(8, Coupling::Simplec, false);
    let mut done = 0;
    let speeds = [300, 3000, 20000, 30000].map(|n| {
        let v = after(&mut s, n - done);
        done = n;
        println!("L1 default after {n} iterations: {v:.4} sqrt(gL)");
        v
    });
    let change = (speeds[3] / speeds[2] - 1.0).abs();
    println!("L2 change from 20000 to 30000: {change:.1e}");
    assert!(speeds[3] >= 0.1);
    assert!(change <= 1e-2);
}

#[test]
fn l3_l4_simple_the_trapezoid_and_the_compensated_wall_come_to_rest() {
    for (n, linear_force) in [(8, false), (10, true), (20, true)] {
        let what = if linear_force { "force 3x" } else { "constant force" };
        let run = |c, set: fn(&mut SimpleSolver)| {
            let mut s = solver(n, c, linear_force);
            set(&mut s);
            after(&mut s, 3000)
        };
        let default = run(Coupling::Simplec, |_| ());
        let simple = run(Coupling::Simple, |_| ());
        let trapezoid = run(Coupling::Simplec, |s| s.wall_pressure_trapezoid = true);
        let weighted = run(Coupling::Simplec, |s| {
            s.pressure_interpolation = PressureInterpolation::BodyForceWeighted
        });
        let key = run(Coupling::Simplec, |s| s.settings.simplec_wall_compensation = true);
        let both = run(Coupling::Simplec, |s| {
            s.settings.simplec_wall_compensation = true;
            s.pressure_interpolation = PressureInterpolation::BodyForceWeighted
        });
        println!("L3 L4 {what}, {n} cells: default {default:.2e}, simple {simple:.1e}, trapezoid {trapezoid:.1e}, weighted {weighted:.1e}, the key {key:.1e}, both {both:.1e}");
        assert!(both <= 1e-8);
        if !linear_force {
            assert!(simple <= 1e-8 && trapezoid <= 1e-8 && key <= 1e-8);
        }
    }
}

#[test]
fn l4b_the_compensated_wall_gives_the_flow_of_simple() {
    for n in [10, 20] {
        let run = |c| {
            let mut s = solver(n, c, true);
            s.settings.alpha_u = 0.7;
            s.settings.simplec_wall_compensation = true;
            after(&mut s, 6000);
            s.u
        };
        let (mut a, b) = (run(Coupling::Simplec), run(Coupling::Simple));
        let speed = largest(&b);
        for (x, y) in a.values.iter_mut().flatten().zip(b.values.iter().flatten()) {
            *x -= y;
        }
        let d = largest(&a) / 3.0_f64.sqrt();
        println!("L4b {n} cells: simplec with the key against simple {d:.1e}, speed of simple {speed:.2e}");
        assert!(d <= 1e-8);
    }
}

#[test]
fn l5_a_thin_layer_with_its_own_diagonals_comes_to_rest() {
    let b = box_mesh([8, 8, 1], [1.0, 1.0, 0.01], [Grading::Uniform; 3]).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(b)).unwrap());
    let mut u = closed(&g);
    for patch in ["zmin", "zmax"] {
        u.set_bc(&g, patch, Box::new(Symmetry)).unwrap();
    }
    let (p, force) = (
        ScalarField::uniform("p", &g, 0.0),
        BodyForce::uniform(&g, [0.0, -1.0, 0.0]),
    );
    let mut set = SimpleSettings::new(0.01, Coupling::Simplec);
    set.per_component_rau = true;
    set.simplec_wall_compensation = true;
    let mut s = SimpleSolver::new(g, u, p, set);
    s.body_force = Some(force);
    let v = after(&mut s, 3000);
    println!("L5 thin layer: {v:.1e} sqrt(gL)");
    assert!(v <= 1e-8);
}

/// L6, printed: how the false speed falls with the cells.
#[test]
fn l6_the_false_speed_on_three_meshes() {
    for n in [8, 16, 32] {
        let v = after(&mut solver(n, Coupling::Simplec, false), 10000);
        println!("L6 {n} cells: {v:.4} sqrt(gL)");
    }
}

/// VD, printed: the variable-density kernel, hot above cold, reduced gravity about 1.
#[test]
fn vd_a_stable_layer_in_the_variable_density_kernel() {
    for coupling in [Coupling::Simple, Coupling::Simplec] {
        let g = square(8);
        let mut t = ScalarField::uniform("T", &g, 300.0);
        t.values = g.mesh.cell_centres().iter().map(|c| 285.0 + 30.0 * c[1]).collect();
        t.set_bc(&g, "ymin", Box::new(FixedValue::scalar(285.0))).unwrap();
        t.set_bc(&g, "ymax", Box::new(FixedValue::scalar(315.0))).unwrap();
        let gas = IdealGas {
            r: 101_325.0 / 300.0,
            cp: 1000.0,
        };
        let mut set = VdSettings::new(gas, Property::Constant(0.01), Property::Constant(14.0), coupling);
        set.mode = DensityMode::LowMach;
        set.gravity = [0.0, -10.0, 0.0];
        if coupling == Coupling::Simple {
            (set.alpha_u, set.alpha_p) = (0.7, 0.3);
        }
        let (u, p) = (closed(&g), ScalarField::uniform("p", &g, 0.0));
        let mut s = VarDensitySolver::new(g, u, p, t, set).unwrap();
        for n in [300, 3000] {
            while s.history.len() < n {
                s.iterate();
            }
            println!("VD {coupling:?} after {n} iterations: {:.2e} m/s", largest(&s.u));
        }
    }
}
