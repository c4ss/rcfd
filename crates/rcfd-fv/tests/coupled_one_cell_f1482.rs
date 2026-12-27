// ADR 1608: the record of this file, the primary ADR of its tests.
//! F-1482 (ADR 1608): the coupled solver at its default linear tolerance on a closed box one cell deep. S1, S2: it settles to the
//! flow of a tight linear solve. B3, B4: cases that converged before, and fluid at rest, never reach the repair; their digests are printed and compared with
//! those of the code before in the gate. Limits as registered before this code ran.

use rcfd_core::hash::fnv64;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::coupled::{CoupledSettings, CoupledSolver};
use rcfd_fv::simple::BodyForce;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_2d, cavity_2d, warp};
use std::sync::Arc;

/// `nx` by `ny` cells, 1 m long, between the walls `y = -h` and `y = h`, `h = 0.1 + slope x`.
fn strip(nx: usize, ny: usize, slope: f64) -> Arc<FvGeometry> {
    let flat = box_2d(nx, ny, 1.0, 2.0, false, false).unwrap();
    let mesh = warp(&flat, |p| [p[0], (p[1] - 1.0) * (0.1 + slope * p[0]), p[2]]).unwrap();
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
}

fn spin(x: Vec3) -> Vec3 {
    [-x[1], x[0], 0.0]
}

/// Only the upper side moves, along itself.
fn lid(x: Vec3) -> Vec3 {
    [if x[1] > 0.0999 { 1.0 } else { 0.0 }, 0.0, 0.0]
}

/// The state after `n` iterations from rest; `tol` replaces the default linear tolerance.
fn run(g: &Arc<FvGeometry>, wall: fn(Vec3) -> Vec3, nu: f64, tol: Option<f64>, n: usize) -> CoupledSolver {
    let mut u = VectorField::uniform("u", g, vec3::ZERO);
    for side in ["xmin", "xmax", "ymin", "ymax"] {
        let faces = g.mesh.patch(side).unwrap().faces();
        let values = faces.map(|f| wall(g.mesh.face_centres()[f])).collect();
        u.set_bc(g, side, Box::new(FixedValue(Profile::PerFace(values))))
            .unwrap();
    }
    let mut s = CoupledSettings::new(nu);
    s.convection = ConvScheme::Central;
    s.linear.tol_rel = tol.unwrap_or(s.linear.tol_rel);
    let mut s = CoupledSolver::new(g.clone(), u, ScalarField::uniform("p", g, 0.0), s).unwrap();
    for _ in 0..n {
        s.iterate();
    }
    s
}

/// The largest difference of the velocity over the largest speed of `b` in the cells and on the walls.
fn apart(a: &CoupledSolver, b: &CoupledSolver) -> f64 {
    let gap =
        a.u.values
            .iter()
            .zip(&b.u.values)
            .map(|(x, y)| vec3::norm(vec3::sub(*x, *y)));
    let walls = b.u.boundary_values(&b.geom);
    let top =
        b.u.values
            .iter()
            .chain(&walls)
            .map(|v| vec3::norm(*v))
            .fold(0.0, f64::max);
    // a velocity that is not a number is no agreement
    gap.fold(0.0, |m: f64, d| if d.is_nan() || d > m { d } else { m }) / top
}

fn settles(id: &str, g: &Arc<FvGeometry>, wall: fn(Vec3) -> Vec3) {
    let (s, tight) = (run(g, wall, 1000.0, None, 200), run(g, wall, 1000.0, Some(1e-10), 200));
    let far = apart(&s, &tight);
    println!(
        "{id}: {far:.3e} (limit 1e-8), held from iteration {:?}, {} GMRES iterations against {} at 1e-10",
        s.continuity_held_from, s.linear_iterations, tight.linear_iterations
    );
    assert!(far <= 1e-8, "{id}: {far:e}");
}

#[test]
fn s1_one_row_of_cells_settles_at_the_default_settings() {
    settles("S1", &strip(8, 1, 0.0), spin);
}

#[test]
fn s2_other_boxes_one_cell_deep_settle_too() {
    settles("S2 one side moves", &strip(8, 1, 0.0), lid);
    settles("S2 wedge", &strip(8, 1, 0.1), spin);
    settles("S2 40 cells long", &strip(40, 1, 0.0), spin);
}

fn digest(s: &CoupledSolver) -> u64 {
    let all = s.u.values.iter().flatten().chain(&s.p.values).chain(&s.phi);
    fnv64(&all.flat_map(|x| x.to_bits().to_le_bytes()).collect::<Vec<u8>>())
}

fn cavity() -> CoupledSolver {
    let g = Arc::new(FvGeometry::new(Arc::new(cavity_2d(16, 1.0).unwrap())).unwrap());
    let mut u = VectorField::uniform("u", &g, vec3::ZERO);
    u.set_bc(&g, "lid", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
        .unwrap();
    u.set_bc(&g, "walls", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    let p = ScalarField::uniform("p", &g, 0.0);
    let mut s = CoupledSolver::new(g, u, p, CoupledSettings::new(0.01)).unwrap();
    for _ in 0..60 {
        s.iterate();
    }
    s
}

fn channel() -> CoupledSolver {
    let g = Arc::new(FvGeometry::new(Arc::new(box_2d(20, 8, 2.0, 1.0, false, false).unwrap())).unwrap());
    let mut u = VectorField::uniform("u", &g, vec3::ZERO);
    u.set_bc(&g, "xmin", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
        .unwrap();
    for side in ["ymin", "ymax"] {
        u.set_bc(&g, side, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut s = CoupledSolver::new(g, u, p, CoupledSettings::new(0.1)).unwrap();
    for _ in 0..60 {
        s.iterate();
    }
    s
}

/// Fluid at rest under gravity: the flow is rounding, and no solve is at fault.
fn at_rest(ny: usize, nu: f64) -> CoupledSolver {
    let g = strip(8, ny, 0.0);
    let mut s = run(&g, |_| vec3::ZERO, nu, None, 0);
    s.body_force = Some(BodyForce::uniform(&g, [1.0, -9.81, 0.0]));
    for _ in 0..200 {
        s.iterate();
    }
    s
}

#[test]
fn b4_fluid_at_rest_does_not_reach_the_repair() {
    for (ny, nu) in [(1, 1000.0), (1, 0.01), (8, 1000.0), (8, 0.01)] {
        let s = at_rest(ny, nu);
        let top = s.u.values.iter().map(|v| vec3::norm(*v)).fold(0.0, f64::max);
        println!("B4 {ny} rows, nu {nu}: {:016x}", digest(&s));
        println!("{ny} rows, nu {nu}: top speed {top:.1e} m/s");
        assert_eq!(s.continuity_held_from, None, "{ny} rows, nu {nu}");
    }
}

/// C3, reported: a box that stays away from its solution without blowing up.
#[test]
fn c3_a_box_that_did_not_settle() {
    let g = strip(8, 1, 0.0);
    let (s, tight) = (run(&g, lid, 100.0, None, 200), run(&g, lid, 100.0, Some(1e-10), 200));
    println!(
        "C3: {:.3e}, held from iteration {:?}",
        apart(&s, &tight),
        s.continuity_held_from
    );
}

#[test]
fn b3_cases_that_converged_before_do_not_reach_the_repair() {
    for (id, s) in [
        ("cavity", cavity()),
        ("channel", channel()),
        ("two rows", run(&strip(8, 2, 0.0), spin, 1000.0, None, 60)),
    ] {
        let last = s.history.last().unwrap();
        println!("B3 {id}: {:016x}", digest(&s));
        println!("{id}: last change {:.1e} m/s", last.max_du);
        assert!(last.max_du < 1e-3, "{id} does not converge: {last:?}");
        assert_eq!(s.continuity_held_from, None, "{id}");
    }
}
