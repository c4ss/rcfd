//! ADR 1409, F-1309: the smoothing inside a rotor with deforming walls takes the slip planes by a tolerance. Rows L1 (a rotor
//! whose cells are tilted against its end planes gives the same run for renumbered meshes), its control L2 and L3 (the switch
//! of a running join). Each limit was registered before this file was written. The rows of the case key are in
//! `numbering_key_f1309.rs` of rcfd-api.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Symmetry, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::motion_mesh::{step_explicit, DeformingRotorJoin, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::smoothing::SmoothingMethod;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_3d, Grading};
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::Mesh;
use std::f64::consts::PI;
use std::sync::Arc;

const STEPS: usize = 25;
const DT: f64 = 0.02;
const AXIS: Vec3 = [0.0, 0.0, 1.0];

fn met(what: &str, ok: bool, value: f64, limit: f64) -> bool {
    let said = if ok { "met" } else { "MISSED" };
    println!("{what}: {value:.3e} (limit {limit:.0e}) {said}");
    ok
}

/// The largest difference over the largest value of `b`; infinite with a NaN.
fn off(a: &[Vec3], b: &[Vec3]) -> f64 {
    assert_eq!(a.len(), b.len(), "not the same number of values");
    let (mut d, mut top) = (0.0f64, 0.0f64);
    for (x, y) in a.iter().zip(b) {
        let e = vec3::norm(vec3::sub(*x, *y));
        d = if e.is_nan() { f64::INFINITY } else { d.max(e) };
        top = top.max(vec3::norm(*y));
    }
    d / top
}

/// A linear congruential generator, numbers in 0 to 1.
struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// `mesh` with its points in another order and the loop of every face started at another corner.
fn renumbered(mesh: &Mesh, seed: u64) -> Mesh {
    let (n, mut r) = (mesh.n_points(), Random(seed));
    let mut to: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        to.swap(i, (r.next() * (i + 1) as f64) as usize);
    }
    let mut t = mesh.topology().clone();
    for (p, x) in mesh.points().iter().enumerate() {
        t.points[to[p]] = *x;
    }
    for p in &mut t.face_points {
        *p = to[*p];
    }
    for f in 0..mesh.n_faces() {
        let one = &mut t.face_points[t.face_offsets[f]..t.face_offsets[f + 1]];
        one.rotate_left((r.next() * one.len() as f64) as usize);
    }
    Mesh::from_topology(t).unwrap()
}

/// The blocks of ADR 1294's pair P3, the cells of the rotor tilted against the planes `zmin` and `zmax` (ADR 1409, TR with amendment 1).
fn blocks() -> [Mesh; 2] {
    let block = |n: [usize; 3], a, b| annulus_3d(n[0], n[1], n[2], a, b, 0.4, 0.0, Grading::Uniform).unwrap();
    let rotor = block([48, 4, 2], 1.0, 1.5);
    let tilted = |&[x, y, z]: &Vec3| {
        let (r, s) = (x.hypot(y), z / 0.4);
        let angle = y.atan2(x) + 0.15 * (1.5 - r) / 0.5 * s;
        let to = r - 0.08 * s * (PI * (r - 1.0) / 0.5).sin();
        [to * angle.cos(), to * angle.sin(), z]
    };
    let points = rotor.points().iter().map(tilted).collect();
    [moved_mesh(&rotor, points).unwrap(), block([40, 4, 3], 1.5, 2.0)]
}

/// ADR 1294's wavy wall with its axial part, `s` its size.
fn wavy([x, y, z]: Vec3, s: f64) -> Vec3 {
    let a = 0.1 * s * (1.0 + 0.5 * (3.0 * y.atan2(x)).cos());
    let w = 0.03 * s * (PI * z / 0.4).sin() * y.atan2(x).cos();
    [a * (x / x.hypot(y)), a * (y / x.hypot(y)), w]
}

fn control(tol_abs: f64, tol_rel: f64) -> SolveControl {
    SolveControl {
        tol_abs,
        tol_rel,
        max_iter: 5000,
    }
}

/// The join of ADR 1297 on the tilted rotor, displaced at the start if `cosine`.
fn join(blocks: [Mesh; 2], cosine: bool) -> DeformingRotorJoin {
    let [a, b] = blocks;
    let iface = SlidingInterface::cylindrical(a, "outer", b, "inner", vec3::ZERO, AXIS, 1e-8).unwrap();
    let cur = iface.mesh_at(0.0).unwrap();
    let inner = vec!["inner".to_string()];
    let join = SlidingJoin::new(SlidingPair::Annulus { iface, cur }, inner.clone(), false, 1.0, 0.1);
    let wall = move |x: Vec3, t: f64| wavy(x, if cosine { (4.0 * t).cos() } else { (4.0 * t).sin() });
    let slip = ["zmin", "zmax"].map(String::from);
    let c = control(1e-16, 1e-14);
    DeformingRotorJoin::new(join, inner, Box::new(wall), &slip, SmoothingMethod::Laplacian, c, 0.0)
        .unwrap()
        .independent_of_numbering()
}

/// The solver of ADR 1294's library run.
fn solver(mesh: &Mesh) -> PimpleSolver {
    let g = Arc::new(FvGeometry::new(Arc::new(mesh.clone())).unwrap());
    let mut u = VectorField::from_fn("U", &g, |x| [0.5 * x[0], -0.5 * x[1], 0.0]);
    let wall = Box::new(FixedValue::vector(vec3::ZERO));
    u.set_bc(&g, "inner", wall).unwrap();
    u.set_bc(&g, "outer", Box::new(ZeroGradient)).unwrap();
    for z in ["zmin", "zmax"] {
        u.set_bc(&g, z, Box::new(Symmetry)).unwrap();
    }
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, "outer", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut settings = PimpleSettings::piso(0.1);
    settings.convection = ConvScheme::Central;
    settings.non_orth_correctors = 6;
    settings.momentum_solver = control(1e-14, 1e-13);
    settings.pressure_solver = control(1e-16, 1e-13);
    PimpleSolver::new(g, u, p, settings)
}

/// Velocity, pressure and cell centres after the steps of `join`.
fn run(mut join: DeformingRotorJoin) -> [Vec<Vec3>; 3] {
    let mut s = solver(join.mesh());
    let mut source = Prescribed::constant_speed(vec3::ZERO, AXIS, 1.0);
    for _ in 0..STEPS {
        step_explicit(&mut source, &mut join, &mut s, DT).unwrap();
    }
    let p = s.p.values.iter().map(|p| [*p, 0.0, 0.0]).collect();
    [s.u.values.clone(), p, s.geom.mesh.cell_centres().to_vec()]
}

#[test]
fn l1_l2_a_tilted_rotor_on_renumbered_meshes() {
    let smoothed = |b| run(join(b, false).with_independent_smoothing().unwrap());
    let (with, without) = (smoothed(blocks()), run(join(blocks(), false)));
    let mut ok = true;
    for seed in [1, 2] {
        let other = || blocks().map(|m| renumbered(&m, seed));
        for (what, (a, b)) in ["velocity", "pressure", "cell centres"]
            .iter()
            .zip(smoothed(other()).iter().zip(&with))
        {
            let d = off(a, b);
            ok &= met(&format!("L1 order {seed}: {what}"), d <= 1e-12, d, 1e-12);
        }
        let d = off(&run(join(other(), false))[2], &without[2]);
        ok &= met(
            &format!("L2 order {seed}, without the switch: cell centres"),
            d >= 1e-9,
            d,
            1e-9,
        );
    }
    assert!(ok);
}

#[test]
fn l3_the_switch_of_a_join_that_exists() {
    let bits = |r: [Vec<Vec3>; 3]| r.concat().iter().flatten().map(|x| x.to_bits()).collect::<Vec<u64>>();
    // from rest: the same as with the switch from the start
    let mut late = join(blocks(), false);
    late.set_independent_smoothing(true).unwrap();
    let early = join(blocks(), false).with_independent_smoothing().unwrap();
    assert_eq!(bits(run(late)), bits(run(early)));
    // displaced: refused and unchanged
    let mut displaced = join(blocks(), true);
    let e = displaced.set_independent_smoothing(true).unwrap_err();
    assert!(e.contains("already displaced"), "{e}");
    assert_eq!(bits(run(displaced)), bits(run(join(blocks(), true))));
}
