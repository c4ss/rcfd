//! F-1623, ADR 1704 amendment 1, check M1: an even flow through a box whose inner points move stays even with
//! `VdSettings::keep_diagonal`, also in the cells that shrink. The set-up is that of U1 in ADR 1663.

use rcfd_core::vec3;
use rcfd_fv::ale::move_mesh;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pressure::divergence;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{DensityMode, IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_mesh, Grading};
use std::sync::Arc;

const P0: f64 = 1e5;
const T0: f64 = 300.0;
const FLOW: [f64; 3] = [10.0, 4.0, -3.0];

fn settings(mode: DensityMode) -> VdSettings {
    let gas = IdealGas { r: 287.0, cp: 1004.5 };
    let mut s = VdSettings::new(
        gas,
        Property::Constant(1.8e-5),
        Property::Constant(0.025),
        Coupling::Simplec,
    );
    s.mode = mode;
    s.reference_pressure = P0;
    s.alpha_h = 1.0;
    s.component_diag_correction = true;
    s.keep_diagonal = true;
    s.transient = Some(TransientSettings {
        scheme: TimeScheme::ImplicitEuler,
        max_inner: 200,
        tol: 1e-10,
    });
    s.momentum_solver.tol_rel = 1e-10;
    s.momentum_solver.max_iter = 2000;
    s.pressure_solver.tol_rel = 1e-10;
    s.pressure_solver.max_iter = 20000;
    s.energy_solver.tol_rel = 1e-12;
    s.energy_solver.max_iter = 2000;
    s
}

#[test]
fn m1_an_even_flow_stays_even_while_cells_shrink() {
    for mode in [DensityMode::Compressible, DensityMode::LowMach] {
        let p_out = if mode == DensityMode::Compressible { P0 } else { 0.0 };
        let mesh = box_mesh([5, 5, 5], [1.0; 3], [Grading::Uniform; 3]).unwrap();
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let begin = geom.mesh.points().to_vec();
        let mut u = VectorField::uniform("U", &geom, FLOW);
        let mut p = ScalarField::uniform("p", &geom, p_out);
        let t = ScalarField::uniform("T", &geom, T0);
        for patch in geom.mesh.patches() {
            if patch.name == "xmax" {
                p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(p_out))).unwrap();
            } else {
                u.set_bc(&geom, &patch.name, Box::new(FixedValue::vector(FLOW)))
                    .unwrap();
            }
        }
        let mut sol = VarDensitySolver::new(geom, u, p, t, settings(mode)).unwrap();
        let dt = 1e-3;
        // the largest net outflow of a cell, relative to the flux through a cell face
        let (mut worst, mut outflow) = (0.0f64, 0.0f64);
        for n in 1..=10 {
            let points = begin
                .iter()
                .enumerate()
                .map(|(i, &q)| {
                    if q.iter().any(|x| !(1e-9..=1.0 - 1e-9).contains(x)) {
                        return q;
                    }
                    let i = i as f64;
                    let part = |k: f64| 0.02 * ((k * i + k).sin() - (k * i + k + 0.6 * f64::from(n)).sin());
                    vec3::add(q, [part(7.0), part(5.0), part(3.0)])
                })
                .collect();
            let step = move_mesh(&sol.geom, points, dt).unwrap();
            sol.advance_moving(dt, step, Vec::new()).unwrap();
            let through = sol.phi.iter().fold(0.0f64, |a, f| a.max(f.abs()));
            outflow = divergence(&sol.geom, &sol.phi)
                .iter()
                .fold(outflow, |a, d| a.max(d / through));
            for (c, pa) in sol.absolute_pressure().iter().enumerate() {
                worst = worst
                    .max((pa / P0 - 1.0).abs())
                    .max((sol.t.values[c] / T0 - 1.0).abs())
                    .max(vec3::norm(vec3::sub(sol.u.values[c], FLOW)) / vec3::norm(FLOW));
            }
        }
        println!("M1 {mode:?}: {worst:.2e} (limit 1e-12), largest net outflow of a cell {outflow:.2e}");
        assert!(outflow > 1e-2, "{mode:?}: no cell shrinks, {outflow:e}");
        assert!(worst <= 1e-12, "{mode:?}: {worst:e}");
    }
}
