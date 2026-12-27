//! F-1504, ADR 1663: the variable-density solver on a mesh that stretches. Checks U1, U2 (uniform flow while the inner points
//! move), E1 (energy balance against the wall's work), O1, O2 (order in time and space against an exact solution), B1 (a mesh
//! that does not move gives the bits of the fixed step) and R2 (a mesh pushed through a wall). Limits as registered in the ADR
//! before any code. The negative controls N1 and N2 are the mutation patches beside this file.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::{move_mesh, set_follow_conditions, MeshStep};
use rcfd_fv::bc::{FixedValue, Symmetry};
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{DensityMode, IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_2d, box_mesh, Grading};
use rcfd_mesh::surface::box_surface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::Mesh;
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::sync::Arc;

const R: f64 = 287.0;
const GAMMA: f64 = 1.4;
const P0: f64 = 1e5;
const T0: f64 = 300.0;
const MODES: [DensityMode; 2] = [DensityMode::Compressible, DensityMode::LowMach];

fn settings(mode: DensityMode, k: f64) -> VdSettings {
    let gas = IdealGas {
        r: R,
        cp: GAMMA * R / (GAMMA - 1.0),
    };
    let mut s = VdSettings::new(
        gas,
        Property::Constant(1.8e-5),
        Property::Constant(k),
        Coupling::Simplec,
    );
    s.mode = mode;
    s.reference_pressure = P0;
    s.alpha_h = 1.0;
    s.component_diag_correction = true;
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

fn geometry(mesh: Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
}

/// The dynamic pressure of the low-Mach mode is zero where the absolute one is `P0`.
fn p_start(mode: DensityMode) -> f64 {
    match mode {
        DensityMode::Compressible => P0,
        DensityMode::LowMach => 0.0,
    }
}

// ---- U1, U2: uniform flow -------------------------------------------------------------------------------------------

/// Largest relative departure of `p`, `T` and `u` from a uniform flow through the unit box while its inner points move for 10
/// steps. The flow leaves through the patch `out` at fixed pressure; every other face has the velocity prescribed.
fn uniform_flow(mesh: Mesh, out: &str, amplitude: f64, mode: DensityMode) -> f64 {
    let flow = [10.0, 4.0, -3.0];
    let geom = geometry(mesh);
    let start: Vec<Vec3> = geom.mesh.points().to_vec();
    let mut u = VectorField::uniform("U", &geom, flow);
    let mut p = ScalarField::uniform("p", &geom, p_start(mode));
    let t = ScalarField::uniform("T", &geom, T0);
    for patch in geom.mesh.patches() {
        if patch.name == out {
            p.set_bc(&geom, out, Box::new(FixedValue::scalar(p_start(mode))))
                .unwrap();
        } else {
            u.set_bc(&geom, &patch.name, Box::new(FixedValue::vector(flow)))
                .unwrap();
        }
    }
    let mut sol = VarDensitySolver::new(geom, u, p, t, settings(mode, 0.025)).unwrap();
    let dt = 1e-3;
    let (mut worst, mut moved) = (0.0f64, 0.0f64);
    for n in 1..=10 {
        let points = start
            .iter()
            .enumerate()
            .map(|(i, &q)| {
                if q.iter().any(|x| !(1e-9..=1.0 - 1e-9).contains(x)) {
                    return q;
                }
                let phase = |k: f64| amplitude * ((k * i as f64 + k).sin() - (k * i as f64 + k + 0.6 * n as f64).sin());
                vec3::add(q, [phase(7.0), phase(5.0), phase(3.0)])
            })
            .collect();
        let step = move_mesh(&sol.geom, points, dt).unwrap();
        moved = step.mesh_flux.iter().fold(moved, |a, m| a.max(m.abs()));
        sol.advance_moving(dt, step, Vec::new()).unwrap();
        let pa = sol.absolute_pressure();
        for c in 0..pa.len() {
            worst = worst
                .max((pa[c] / P0 - 1.0).abs())
                .max((sol.t.values[c] / T0 - 1.0).abs())
                .max(vec3::norm(vec3::sub(sol.u.values[c], flow)) / vec3::norm(flow));
        }
    }
    assert!(moved > 1e-3, "the mesh did not move: {moved:e}");
    worst
}

#[test]
fn u1_a_uniform_flow_stays_uniform_on_hexahedra() {
    for mode in MODES {
        let mesh = box_mesh([5, 5, 5], [1.0; 3], [Grading::Uniform; 3]).unwrap();
        let e = uniform_flow(mesh, "xmax", 0.02, mode);
        println!("U1 {mode:?}: {e:.2e} (limit 1e-12)");
        assert!(e <= 1e-12, "{mode:?}: {e:e}");
    }
}

#[test]
fn u2_a_uniform_flow_stays_uniform_on_tetrahedra() {
    for mode in MODES {
        let mut surface = box_surface([0.0; 3], [1.0; 3], [3, 3, 3]);
        for (tri, tag) in surface.tris.iter().zip(surface.tags.iter_mut()) {
            *tag = u32::from(tri.iter().all(|&q| surface.points[q][0] == 1.0));
        }
        let options = TetOptions {
            size: Some(0.25),
            ..TetOptions::default()
        };
        let tets = tetrahedralize(&surface, &options).unwrap();
        let names = BTreeMap::from([(0, "sides".to_string()), (1, "out".to_string())]);
        let e = uniform_flow(tets.to_mesh(&names).unwrap(), "out", 0.005, mode);
        println!("U2 {mode:?}: {e:.2e} (limit 1e-12)");
        assert!(e <= 1e-12, "{mode:?}: {e:e}");
    }
}

// ---- a box in x whose end xmax moves --------------------------------------------------------------------------------

/// The slip box `[0, 1] x [0, 0.25]` with a fixed wall at `x = 0`. `u`, `p`, `T` start as given at `x`.
fn piston_box(
    n: usize,
    s: VdSettings,
    u0: impl Fn(f64) -> f64,
    p0: impl Fn(f64) -> f64,
    t0: impl Fn(f64) -> f64,
) -> VarDensitySolver {
    let geom = geometry(box_2d(n, 4, 1.0, 0.25, false, false).unwrap());
    let mut u = VectorField::from_fn("U", &geom, |x| [u0(x[0]), 0.0, 0.0]);
    u.set_bc(&geom, "xmin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    u.set_bc(&geom, "xmax", Box::new(FixedValue::vector([u0(1.0), 0.0, 0.0])))
        .unwrap();
    for side in ["ymin", "ymax"] {
        u.set_bc(&geom, side, Box::new(Symmetry)).unwrap();
    }
    let p = ScalarField::from_fn("p", &geom, |x| p0(x[0]));
    let t = ScalarField::from_fn("T", &geom, |x| t0(x[0]));
    VarDensitySolver::new(geom, u, p, t, s).unwrap()
}

/// The mesh of the box with its end at `length`; the inner points are moved by `wobble` times a sine besides.
fn stretched(start: &[Vec3], length: f64, wobble: f64) -> Vec<Vec3> {
    start
        .iter()
        .map(|q| [length * (q[0] + wobble * (2.0 * PI * q[0]).sin()), q[1], q[2]])
        .collect()
}

/// Move the mesh to `points` and take the step.
fn step_to(sol: &mut VarDensitySolver, points: Vec<Vec3>, dt: f64) {
    let old = sol.geom.mesh.clone();
    let step: MeshStep = move_mesh(&sol.geom, points, dt).unwrap();
    let walls = set_follow_conditions(&mut sol.u, &step, &old, &["xmax".to_string()], dt).unwrap();
    let info = sol.advance_moving(dt, step, walls).unwrap();
    assert!(
        info.change < 1e-8,
        "inner change {:.2e} after {}",
        info.change,
        info.inner
    );
}

/// Total energy `sum (rho h0 - p) V`.
fn energy(sol: &VarDensitySolver) -> f64 {
    let vol = sol.geom.mesh.cell_volumes();
    let cp = sol.settings.gas.cp;
    (0..vol.len())
        .map(|c| {
            let u = sol.u.values[c];
            vol[c] * (sol.rho[c] * (cp * sol.t.values[c] + 0.5 * vec3::dot(u, u)) - sol.p.values[c])
        })
        .sum()
}

/// E1: (energy at the start, its change, work given to the walls, worst change of the mass in a step).
fn pushed_box() -> (f64, f64, f64, f64) {
    let mut sol = piston_box(
        24,
        settings(DensityMode::Compressible, 0.025),
        |_| 0.0,
        |x| P0 * (1.0 + 0.05 * (PI * x).cos()),
        |x| T0 * (1.0 + 0.1 * (2.0 * PI * x).cos()),
    );
    let start = sol.geom.mesh.points().to_vec();
    let (e0, dt) = (energy(&sol), 1e-3);
    let (mut work, mut drift) = (0.0, 0.0f64);
    for n in 1..=20 {
        let m = sol.total_mass();
        let s = n as f64 / 20.0;
        step_to(&mut sol, stretched(&start, 1.0 - 0.2 * s, 0.04 * (PI * s).sin()), dt);
        work += sol.wall_work;
        drift = drift.max((sol.total_mass() / m - 1.0).abs());
    }
    (e0, energy(&sol) - e0, work, drift)
}

#[test]
fn e1_the_energy_changes_by_the_work_of_the_wall() {
    let (start, gain, work, drift) = pushed_box();
    let e = ((gain + work) / work).abs();
    println!(
        "E1: energy gained {gain:.6e} J, work given {work:.6e} J, difference {e:.2e} (limit 1e-6); mass {drift:.2e}"
    );
    assert!(work < -0.05 * start, "the wall did no work: {work:e}");
    assert!(e <= 1e-6, "{e:e}");
}

// ---- O1, O2: the exact solution -------------------------------------------------------------------------------------

const SPEED: f64 = -10.0;
const END: f64 = 0.02;

fn t_start(x: f64) -> f64 {
    T0 * (1.0 + 0.1 * (PI * x).cos())
}

/// The box pushed in at constant speed in `steps` steps on `n` cells: the temperatures at the end and their relative L2 error.
fn constant_speed(n: usize, steps: usize) -> (Vec<f64>, f64) {
    let mut sol = piston_box(
        n,
        settings(DensityMode::Compressible, 0.0),
        |x| SPEED * x,
        |_| P0,
        t_start,
    );
    let start = sol.geom.mesh.points().to_vec();
    let dt = END / steps as f64;
    for i in 1..=steps {
        let s = i as f64 / steps as f64;
        step_to(
            &mut sol,
            stretched(&start, 1.0 + SPEED * END * s, 0.05 * (PI * s).sin()),
            dt,
        );
    }
    let length = 1.0 + SPEED * END;
    let vol = sol.geom.mesh.cell_volumes();
    let (mut num, mut den) = (0.0, 0.0);
    for (c, x) in sol.geom.mesh.cell_centres().iter().enumerate() {
        let exact = t_start(x[0] / length) * length.powf(1.0 - GAMMA);
        num += vol[c] * (sol.t.values[c] - exact).powi(2);
        den += vol[c] * exact * exact;
    }
    (sol.t.values.clone(), (num / den).sqrt())
}

#[test]
fn o1_first_order_in_time() {
    let t: Vec<Vec<f64>> = [10, 20, 40].map(|steps| constant_speed(32, steps).0).to_vec();
    let gap = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>().sqrt();
    let (d1, d2) = (gap(&t[0], &t[1]), gap(&t[1], &t[2]));
    let order = (d1 / d2).log2();
    println!("O1: differences {d1:.3e}, {d2:.3e}: order {order:.3} (limits 0.9 to 1.5)");
    assert!((0.9..=1.5).contains(&order), "{order}");
}

#[test]
fn o2_second_order_in_space() {
    let e = [(16, 40), (32, 160), (64, 640)].map(|(n, steps)| constant_speed(n, steps).1);
    for w in e.windows(2) {
        let order = (w[0] / w[1]).log2();
        println!(
            "O2: errors {:.3e}, {:.3e}: order {order:.3} (limits 1.5 to 2.5)",
            w[0], w[1]
        );
        assert!((1.5..=2.5).contains(&order), "{order}");
    }
}

// ---- B1, R2 ---------------------------------------------------------------------------------------------------------

#[test]
fn b1_a_mesh_that_does_not_move_keeps_every_bit() {
    for mode in MODES {
        let make = || {
            let p = move |x: f64| p_start(mode) + 0.02 * P0 * (PI * x).cos();
            piston_box(
                12,
                settings(mode, 0.025),
                |x| x * (1.0 - x),
                p,
                |x| T0 * (1.0 + 0.1 * (2.0 * PI * x).cos()),
            )
        };
        let (mut fixed, mut moving) = (make(), make());
        let points = fixed.geom.mesh.points().to_vec();
        // both start from the geometry that the mover makes of the same points
        let again = move_mesh(&fixed.geom, points.clone(), 1e-3).unwrap().geom;
        (fixed.geom, moving.geom) = (again.clone(), again);
        let mut differ = 0;
        for _ in 0..5 {
            fixed.advance(1e-3).unwrap();
            step_to(&mut moving, points.clone(), 1e-3);
            // `!=` takes the two zeros as equal
            let count = |a: &[f64], b: &[f64]| a.iter().zip(b).filter(|(x, y)| x != y).count();
            differ += count(&fixed.p.values, &moving.p.values)
                + count(&fixed.t.values, &moving.t.values)
                + count(&fixed.rho, &moving.rho)
                + count(&fixed.phi, &moving.phi)
                + count(fixed.u.values.as_flattened(), moving.u.values.as_flattened());
        }
        println!("B1 {mode:?}: {differ} values differ (limit 0)");
        assert_eq!(differ, 0, "{mode:?}");
    }
}

#[test]
fn r2_a_mesh_pushed_through_a_wall_names_the_patch() {
    let mut sol = piston_box(8, settings(DensityMode::Compressible, 0.025), |_| 0.0, |_| P0, |_| T0);
    let points = stretched(sol.geom.mesh.points(), 0.99, 0.0);
    let step = move_mesh(&sol.geom, points, 1e-3).unwrap();
    let e = sol.advance_moving(1e-3, step, Vec::new()).unwrap_err().to_string();
    println!("R2: {e}");
    assert!(e.contains("through patch 'xmax'"), "{e}");
}
