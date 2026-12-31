//! F-1655, ADR 1736, check R9 for the variable-density solver: the pressure on a wall that speeds up, in the first step after a
//! change to a mesh of other cells, when that step is shorter than the one before. Limits as registered in the ADR.

use rcfd_fv::ale::{move_mesh, set_follow_conditions};
use rcfd_fv::bc::{FixedValue, Symmetry};
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::mesh_change::MeshChange;
use rcfd_fv::simple::Coupling;
use rcfd_fv::uneven::UnevenSteps::{self, Corrected, Plain};
use rcfd_fv::varden::{DensityMode, IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::box_2d_coords;
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::Mesh;
use std::f64::consts::TAU;
use std::sync::Arc;

const H: f64 = 0.01;
const LAST: f64 = 0.006;
const R: f64 = 287.0;
const P0: f64 = 1e5;
const SOLVE: SolveControl = SolveControl {
    tol_abs: 1e-15,
    tol_rel: 1e-12,
    max_iter: 20000,
};

/// The way of the wall and its acceleration.
fn way(t: f64) -> f64 {
    0.01 * (1.0 - (TAU * t).cos())
}
fn acceleration(t: f64) -> f64 {
    0.01 * TAU * TAU * (TAU * t).cos()
}

/// The channel of 1 m x 0.25 m x 0.05 m of `nx` by `ny` cells whose wall `xmin` has gone the way of the time `t`.
fn channel(nx: usize, ny: usize) -> Mesh {
    let even = |n: usize, l: f64| (0..=n).map(|i| l * i as f64 / n as f64).collect::<Vec<_>>();
    box_2d_coords(&even(nx, 1.0), &even(ny, 0.25), 0.05).unwrap()
}
fn points(start: &Mesh, t: f64) -> Vec<[f64; 3]> {
    let moved = |q: &[f64; 3]| [q[0] + way(t) * (1.0 - q[0]), q[1], q[2]];
    start.points().iter().map(moved).collect()
}

fn geometry(mesh: Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
}

fn gas(mode: DensityMode, uneven: UnevenSteps) -> VarDensitySolver {
    let level = if mode == DensityMode::Compressible { P0 } else { 0.0 };
    let geom = geometry(channel(20, 4));
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    let mut p = ScalarField::uniform("p", &geom, level);
    let t = ScalarField::uniform("T", &geom, 300.0);
    u.set_bc(&geom, "xmin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(level))).unwrap();
    for side in ["ymin", "ymax"] {
        u.set_bc(&geom, side, Box::new(Symmetry)).unwrap();
    }
    let (mu, k) = (Property::Constant(1.8e-5), Property::Constant(1e-6));
    let mut s = VdSettings::new(IdealGas { r: R, cp: 3.5 * R }, mu, k, Coupling::Simplec);
    s.mode = mode;
    s.reference_pressure = P0;
    s.alpha_h = 1.0;
    s.component_diag_correction = true;
    s.transient = Some(TransientSettings {
        scheme: TimeScheme::ImplicitEuler,
        max_inner: 200,
        tol: 1e-10,
    });
    s.momentum_solver = SOLVE;
    s.pressure_solver = SOLVE;
    s.energy_solver = SOLVE;
    let mut s = VarDensitySolver::new(geom, u, p, t, s).unwrap();
    s.set_uneven_steps(uneven);
    s
}

fn step(s: &mut VarDensitySolver, start: &Mesh, t: f64, dt: f64) {
    let old = s.geom.mesh.clone();
    let step = move_mesh(&s.geom, points(start, t), dt).unwrap();
    let dpdn = set_follow_conditions(&mut s.u, &step, &old, &["xmin".to_string()], dt).unwrap();
    s.advance_moving(dt, step, dpdn).unwrap();
}

/// Pressure drop along the lowest row of cells over the acceleration times the mass per area between its ends, in the first
/// step after a change to 4 x 20 cells. That mesh has as many boundary faces as the first one, in another order.
fn r9(mode: DensityMode, uneven: UnevenSteps) -> f64 {
    let mut s = gas(mode, uneven);
    let (first, other) = (channel(20, 4), channel(4, 20));
    assert_eq!(first.n_boundary_faces(), other.n_boundary_faces());
    let mut t = 0.0;
    for _ in 0..10 {
        t += H;
        step(&mut s, &first, t, H);
    }
    let new = geometry(moved_mesh(&other, points(&other, t)).unwrap());
    s.change_mesh(&MeshChange::new(s.geom.clone(), new).unwrap()).unwrap();
    step(&mut s, &other, t + LAST, LAST);
    let x = s.geom.mesh.cell_centres();
    let low = x.iter().map(|x| x[1]).fold(f64::MAX, f64::min);
    let mut row: Vec<usize> = (0..x.len()).filter(|&c| x[c][1] < low + 1e-9).collect();
    row.sort_by(|a, b| x[*a][0].total_cmp(&x[*b][0]));
    assert_eq!(row.len(), 4);
    let mass: f64 = row
        .windows(2)
        .map(|w| 0.5 * (s.rho[w[0]] + s.rho[w[1]]) * (x[w[1]][0] - x[w[0]][0]))
        .sum();
    // the acceleration at the middle between the middles of the last two steps
    (s.p.values[row[0]] - s.p.values[row[3]]) / mass / acceleration(t + 0.25 * (LAST - H))
}

#[test]
fn r9_the_first_step_of_a_gas_on_another_mesh() {
    for mode in [DensityMode::LowMach, DensityMode::Compressible] {
        let (plain, fixed) = (r9(mode, Plain), r9(mode, Corrected));
        println!("R9 {mode:?}: plain {plain:.4} (above 1.25), corrected {fixed:.4} (limit 1 within 0.05)");
        assert!(plain > 1.25 && (fixed - 1.0).abs() <= 0.05, "{mode:?}");
    }
}
