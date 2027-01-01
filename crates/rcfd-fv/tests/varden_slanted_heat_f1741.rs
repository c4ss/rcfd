//! F-1741, ADR 1797: the heat through a wall of slanted cells is that of the energy equation. The rows H1, H1c and H2 and their
//! limits are those of the registration.

mod tetrahedra_box;

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use std::sync::Arc;

const R: f64 = 287.0;
const CP: f64 = 3.5 * R;
const P: f64 = 1e5;
const SIDES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

/// Gas at rest in the unit cube with the temperature `start` in the cells and `wall` on every face of the boundary.
fn cube(scheme: ConvScheme, k: f64, start: fn(Vec3) -> f64, wall: fn(Vec3) -> f64) -> VarDensitySolver {
    let geom = Arc::new(FvGeometry::new(Arc::new(tetrahedra_box::tetrahedra(4))).unwrap());
    let mu = Property::Constant(k * 0.71 / CP);
    let mut s = VdSettings::new(IdealGas { r: R, cp: CP }, mu, Property::Constant(k), Coupling::Simplec);
    s.reference_pressure = P;
    s.alpha_h = 1.0;
    s.energy_convection = scheme;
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
        (*tol, *max) = (1e-10, 5000);
    }
    let mesh = geom.mesh.clone();
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    let p = ScalarField::uniform("p", &geom, P);
    let mut t = ScalarField::uniform("T", &geom, 0.0);
    for (t, x) in t.values.iter_mut().zip(mesh.cell_centres()) {
        *t = start(*x);
    }
    for side in SIDES {
        let faces = mesh.patch(side).unwrap().faces();
        let given = faces.map(|f| [wall(mesh.face_centres()[f]), 0.0, 0.0]).collect();
        t.set_bc(&geom, side, Box::new(FixedValue(Profile::PerFace(given))))
            .unwrap();
        u.set_bc(&geom, side, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    VarDensitySolver::new(geom, u, p, t, s).unwrap()
}

/// Largest relative error of the heat through the two ends of the cube with a temperature linear in x and along the ends.
fn error_of_a_linear_field(scheme: ConvScheme) -> f64 {
    let line = |x: Vec3| 300.0 + 100.0 * x[0] + 50.0 * x[1];
    let sol = cube(scheme, 0.03, line, line);
    let [cold, hot] = ["xmin", "xmax"].map(|side| sol.heat_flow_out(side).unwrap());
    let off = [cold / 3.0 - 1.0, hot / -3.0 - 1.0].map(f64::abs);
    println!(
        "{scheme:?}: {cold:.6} W and {hot:.6} W of 3 W, off by {:.2e} and {:.2e}",
        off[0], off[1]
    );
    assert!(off.iter().all(|o| o.is_finite()));
    off[0].max(off[1])
}

#[test]
fn h1_a_linear_temperature_gives_the_exact_heat() {
    let off = error_of_a_linear_field(ConvScheme::LinearUpwind);
    assert!(off <= 1e-10, "H1: {off:.2e}");
}

#[test]
fn h1c_without_the_part_along_the_wall_it_does_not() {
    let off = error_of_a_linear_field(ConvScheme::Upwind);
    assert!(off >= 1e-3, "H1c: {off:.2e}");
}

#[test]
fn h2_the_heat_reported_is_what_the_gas_gains() {
    let mut sol = cube(ConvScheme::LinearUpwind, 30.0, |_| 300.0, |_| 400.0);
    let energy = |s: &VarDensitySolver| -> f64 {
        let of = |c: usize| s.p.values[c] * (CP / R - 1.0) + 0.5 * s.rho[c] * vec3::dot(s.u.values[c], s.u.values[c]);
        let vol = s.geom.mesh.cell_volumes();
        (0..vol.len()).map(|c| vol[c] * of(c)).sum()
    };
    let (start, dt, mut heat) = (energy(&sol), 1e-3, 0.0);
    for n in 1..=20 {
        let step = sol.advance(dt).unwrap();
        assert!(
            step.converged,
            "H2: step {n} ended with a change of {:.1e} left",
            step.change
        );
        heat -= dt * SIDES.iter().map(|side| sol.heat_flow_out(side).unwrap()).sum::<f64>();
    }
    let gained = energy(&sol) - start;
    let off = (heat / gained - 1.0).abs();
    println!("H2: {heat:.4} J reported, {gained:.4} J gained, off by {off:.2e} (1e-5)");
    assert!(off <= 1e-5, "H2: {off:.2e}");
}
