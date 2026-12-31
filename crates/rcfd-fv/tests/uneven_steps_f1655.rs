//! F-1655, ADR 1736: the pressure on a wall that speeds up in a step of another length than the one before, with
//! `UnevenSteps::Corrected`. Checks R1 to R10 of the ADR; limits as registered there before the code ran. Each check also shows
//! that `Plain` has the fault. The planted faults are the mutation patches beside this file.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::{move_mesh, set_follow_conditions};
use rcfd_fv::bc::{FixedValue, Symmetry};
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::overset::{MassMode, OversetCoupling, OversetSolver};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::simple::Coupling;
use rcfd_fv::uneven::UnevenSteps::{self, Corrected, Plain};
use rcfd_fv::varden::{DensityMode, IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_2d, cylinder_ogrid, Grading};
use rcfd_mesh::motion::{moved_mesh, Pose};
use rcfd_mesh::overset::{compose, Overset, OversetSpec};
use rcfd_mesh::Mesh;
use std::f64::consts::TAU;
use std::sync::Arc;

const H: f64 = 0.01;
const SOLVE: SolveControl = SolveControl {
    tol_abs: 1e-15,
    tol_rel: 1e-12,
    max_iter: 3000,
};

/// Ten even steps and one of length `last`.
fn steps(last: f64) -> Vec<f64> {
    let mut v = vec![H; 10];
    v.push(last);
    v
}

/// The way of the wall and its acceleration.
fn way(t: f64) -> f64 {
    0.01 * (1.0 - (TAU * t).cos())
}
fn acceleration(t: f64) -> f64 {
    0.01 * TAU * TAU * (TAU * t).cos()
}

/// The acceleration that the last of `steps` stands for: at the middle between the middles of the last two steps.
fn acceleration_of(steps: &[f64]) -> f64 {
    let [h1, h2] = steps[steps.len() - 2..] else { panic!() };
    let start: f64 = steps[..steps.len() - 1].iter().sum();
    acceleration(start + 0.25 * (h2 - h1))
}

fn geometry(mesh: Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
}

fn names(patches: &[&str]) -> Vec<String> {
    patches.iter().map(|p| p.to_string()).collect()
}

fn settings() -> PimpleSettings {
    let mut s = PimpleSettings::piso(1e-5);
    s.n_correctors = 6;
    s.momentum_solver = SOLVE;
    s.pressure_solver = SOLVE;
    s
}

/// Largest difference of `a` and `b` over the largest value of `b`.
fn difference(a: &[f64], b: &[f64]) -> f64 {
    let top = b.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs())) / top
}

fn less_mean(p: &[f64]) -> Vec<f64> {
    let mean = p.iter().sum::<f64>() / p.len() as f64;
    p.iter().map(|x| x - mean).collect()
}

fn over(p: &[f64], a: f64) -> Vec<f64> {
    p.iter().map(|x| x / a).collect()
}

// ---- constant density -----------------------------------------------------------------------------------------------

/// The channel of 1 m x 0.5 m whose wall `xmin` moves; the pressure is given at `xmax`.
fn channel(nx: usize, ny: usize, mode: UnevenSteps) -> PimpleSolver {
    let geom = geometry(box_2d(nx, ny, 1.0, 0.5, false, false).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    u.set_bc(&geom, "xmin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    for side in ["ymin", "ymax"] {
        u.set_bc(&geom, side, Box::new(Symmetry)).unwrap();
    }
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut s = PimpleSolver::new(geom, u, p, settings());
    s.set_uneven_steps(mode);
    s
}

/// Take the step `dt` onto `points` with the following walls `walls`.
fn step_to(s: &mut PimpleSolver, points: Vec<Vec3>, walls: &[&str], dt: f64) {
    let old = s.geom.mesh.clone();
    let step = move_mesh(&s.geom, points, dt).unwrap();
    let dpdn = set_follow_conditions(&mut s.u, &step, &old, &names(walls), dt).unwrap();
    s.step_ale_with_walls(dt, step.geom, step.mesh_flux, dpdn).unwrap();
}

/// The points of the channel at the time `t`; `bend`: how much more the middle of the wall moves than its mean.
fn bent(start: &[Vec3], t: f64, bend: f64) -> Vec<Vec3> {
    let moved = |q: &Vec3| q[0] + way(t) * (1.0 + bend * (TAU * q[1]).cos()) * (1.0 - q[0]);
    start.iter().map(|q| [moved(q), q[1], q[2]]).collect()
}

fn run_channel(mode: UnevenSteps, steps: &[f64]) -> PimpleSolver {
    let mut s = channel(20, 10, mode);
    let start = s.geom.mesh.points().to_vec();
    let mut t = 0.0;
    for &dt in steps {
        t += dt;
        step_to(&mut s, bent(&start, t, 0.5), &["xmin"], dt);
    }
    s
}

/// The pressure error of a half step and, for the repair, the change of the velocity.
fn r1() -> [f64; 3] {
    let run = |mode, last| {
        let s = run_channel(mode, &steps(last));
        (over(&s.p.values, acceleration_of(&steps(last))), s.u.values.clone())
    };
    let ((even, _), (plain, u0), (fixed, u1)) = (run(Plain, H), run(Plain, 0.5 * H), run(Corrected, 0.5 * H));
    let top = u0.iter().fold(0.0f64, |m, v| m.max(vec3::norm(*v)));
    let du = u0
        .iter()
        .zip(&u1)
        .fold(0.0f64, |m, (a, b)| m.max(vec3::norm(vec3::sub(*a, *b))));
    [difference(&plain, &even), difference(&fixed, &even), du / top]
}

#[test]
fn r1_the_pressure_of_a_half_step_is_that_of_an_even_one() {
    let [plain, fixed, du] = r1();
    println!("R1: plain {plain:.4} (above 0.25), corrected {fixed:.4} (limit 0.02), velocity {du:.2e} (limit 0.01)");
    assert!(plain > 0.25 && fixed <= 0.02 && du <= 0.01);
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

fn state(s: &PimpleSolver) -> Vec<u64> {
    let mut v = bits(&s.u.values.iter().flatten().copied().collect::<Vec<f64>>());
    v.extend(bits(&s.p.values));
    v.extend(bits(&s.phi));
    v
}

#[test]
fn r2_even_steps_keep_their_bits() {
    let mut dts = steps(H);
    dts[5] = H * (1.0 + 1e-13);
    assert_ne!(dts[5], H);
    let (a, b) = (run_channel(Plain, &dts), run_channel(Corrected, &dts));
    assert!(state(&a) == state(&b));
    assert!(b.retimed_walls().is_none());
}

/// Difference of the pressure of a half step to that of the even step before, in a closed box that turns with its fluid.
fn r3() -> f64 {
    let geom = geometry(box_2d(16, 16, 1.0, 1.0, false, false).unwrap());
    let start = geom.mesh.points().to_vec();
    let mut u = VectorField::from_fn("U", &geom, |x| [-x[1], x[0], 0.0]);
    let walls = ["xmin", "xmax", "ymin", "ymax"];
    for w in walls {
        u.set_bc(&geom, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    let p = ScalarField::uniform("p", &geom, 0.0);
    let mut s = PimpleSolver::new(geom, u, p, settings());
    s.set_uneven_steps(Corrected);
    let (mut t, mut before) = (0.0, Vec::new());
    for dt in steps(0.5 * H) {
        t += dt;
        before = less_mean(&s.p.values);
        let (sin, cos) = f64::sin_cos(t);
        let points = start
            .iter()
            .map(|q| [cos * q[0] - sin * q[1], sin * q[0] + cos * q[1], q[2]]);
        step_to(&mut s, points.collect(), &walls, dt);
    }
    difference(&less_mean(&s.p.values), &before)
}

#[test]
fn r3_a_box_that_turns_steadily_keeps_its_pressure() {
    let e = r3();
    println!("R3: {e:.5} (limit 0.02)");
    assert!(e <= 0.02);
}

#[test]
fn r8_a_step_taken_again_gives_the_same_bits() {
    let once = run_channel(Corrected, &steps(0.5 * H));
    let mut s = run_channel(Corrected, &[H; 10]);
    let start = box_2d(20, 10, 1.0, 0.5, false, false).unwrap().points().to_vec();
    let t: f64 = [H; 10].iter().sum();
    let (saved, geom, u) = (s.snapshot(), s.geom.clone(), s.u.clone());
    for dt in [0.7 * H, 0.5 * H] {
        s.geom = geom.clone();
        s.u = u.clone();
        s.restore(&saved).unwrap();
        step_to(&mut s, bent(&start, t + dt, 0.5), &["xmin"], dt);
    }
    assert!(s.retimed_walls().is_some());
    assert!(state(&s) == state(&once));
}

/// Pressure drop between the first and the last column of cells over `rho a` and their distance, in the first step after a
/// change to a mesh of other cells.
fn r9(mode: UnevenSteps) -> f64 {
    let mut s = channel(20, 10, mode);
    let start = s.geom.mesh.points().to_vec();
    let mut dts = vec![H; 10];
    let mut t = 0.0;
    for &dt in &dts {
        t += dt;
        step_to(&mut s, bent(&start, t, 0.0), &["xmin"], dt);
    }
    // the fluid moves as one piece, so its state on the other mesh is known
    let other = box_2d(10, 20, 1.0, 0.5, false, false).unwrap();
    let points = other.points().to_vec();
    let geom = geometry(moved_mesh(&other, bent(&points, t, 0.0)).unwrap());
    let speed = s.u.values.iter().map(|v| v[0]).sum::<f64>() / s.u.values.len() as f64;
    let slope = pressure_slope(&s.geom, &s.p.values);
    let u = vec![[speed, 0.0, 0.0]; geom.n_cells()];
    let p = geom.mesh.cell_centres().iter().map(|x| slope * (x[0] - 1.0)).collect();
    let phi = geom.mesh.face_area_vectors().iter().map(|a| speed * a[0]).collect();
    // the wall has other faces, so its speed is given as one value
    let old = s.geom.clone();
    s.u.set_bc(&old, "xmin", Box::new(FixedValue::vector([speed, 0.0, 0.0])))
        .unwrap();
    s.replace_mesh(geom, u, p, phi).unwrap();
    dts.push(0.6 * H);
    step_to(&mut s, bent(&points, t + 0.6 * H, 0.0), &["xmin"], 0.6 * H);
    -pressure_slope(&s.geom, &s.p.values) / acceleration_of(&dts)
}

/// `dp/dx` between the first and the last column of cells.
fn pressure_slope(geom: &FvGeometry, p: &[f64]) -> f64 {
    let x = geom.mesh.cell_centres();
    let by = |a: &usize, b: &usize| x[*a][0].total_cmp(&x[*b][0]);
    let (a, b) = ((0..p.len()).min_by(by).unwrap(), (0..p.len()).max_by(by).unwrap());
    (p[b] - p[a]) / (x[b][0] - x[a][0])
}

#[test]
fn r9_the_first_step_on_another_mesh() {
    let (plain, fixed) = (r9(Plain), r9(Corrected));
    println!("R9: plain {plain:.4} (above 1.25), corrected {fixed:.4} (limit 1 within 0.05)");
    assert!(plain > 1.25 && (fixed - 1.0).abs() <= 0.05);
}

// ---- variable density -----------------------------------------------------------------------------------------------

const R: f64 = 287.0;
const CP: f64 = 3.5 * R;
const P0: f64 = 1e5;

/// The gas channel (`closed`: a box) of 1 m x 0.25 m whose wall `xmin` moves. The density at `x` is `1 - fall x` of that at 0.
fn gas(mode: DensityMode, uneven: UnevenSteps, nx: usize, fall: f64, closed: bool) -> VarDensitySolver {
    let level = if mode == DensityMode::Compressible { P0 } else { 0.0 };
    let geom = geometry(box_2d(nx, 4, 1.0, 0.25, false, false).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    let mut p = ScalarField::uniform("p", &geom, level);
    let t = ScalarField::from_fn("T", &geom, |x| 300.0 / (1.0 - fall * x[0]));
    u.set_bc(&geom, "xmin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    if closed {
        u.set_bc(&geom, "xmax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    } else {
        p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(level))).unwrap();
    }
    for side in ["ymin", "ymax"] {
        u.set_bc(&geom, side, Box::new(Symmetry)).unwrap();
    }
    let (mu, k) = (Property::Constant(1.8e-5), Property::Constant(1e-6));
    let mut s = VdSettings::new(IdealGas { r: R, cp: CP }, mu, k, Coupling::Simplec);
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
    s.pressure_solver = SolveControl {
        max_iter: 20000,
        ..SOLVE
    };
    s.energy_solver = SOLVE;
    let mut s = VarDensitySolver::new(geom, u, p, t, s).unwrap();
    s.set_uneven_steps(uneven);
    s
}

/// Take `steps` with the wall at `at(t)`.
fn run_gas(s: &mut VarDensitySolver, steps: &[f64], at: impl Fn(f64) -> f64) {
    let start = s.geom.mesh.points().to_vec();
    let mut t = 0.0;
    for &dt in steps {
        t += dt;
        let points = start
            .iter()
            .map(|q| [q[0] + at(t) * (1.0 - q[0]), q[1], q[2]])
            .collect();
        let old = s.geom.mesh.clone();
        let step = move_mesh(&s.geom, points, dt).unwrap();
        let dpdn = set_follow_conditions(&mut s.u, &step, &old, &names(&["xmin"]), dt).unwrap();
        s.advance_moving(dt, step, dpdn).unwrap();
    }
}

/// Pressure drop along the lowest row of cells over the acceleration times the mass per area between its ends.
fn column(mode: DensityMode, uneven: UnevenSteps, fall: f64, last: f64) -> f64 {
    let mut s = gas(mode, uneven, 20, fall, false);
    run_gas(&mut s, &steps(last), way);
    let x = s.geom.mesh.cell_centres();
    let low = x.iter().map(|x| x[1]).fold(f64::MAX, f64::min);
    let mut row: Vec<usize> = (0..x.len()).filter(|&c| x[c][1] < low + 1e-9).collect();
    row.sort_by(|a, b| x[*a][0].total_cmp(&x[*b][0]));
    let mass: f64 = row
        .windows(2)
        .map(|w| 0.5 * (s.rho[w[0]] + s.rho[w[1]]) * (x[w[1]][0] - x[w[0]][0]))
        .sum();
    (s.p.values[row[0]] - s.p.values[row[19]]) / mass / acceleration_of(&steps(last))
}

fn r4_r5(mode: DensityMode, fall: f64) -> [f64; 3] {
    [(Plain, H), (Plain, 0.5 * H), (Corrected, 0.5 * H)].map(|(m, last)| column(mode, m, fall, last))
}

#[test]
fn r4_a_density_that_falls_along_the_channel_low_mach() {
    let [even, plain, fixed] = r4_r5(DensityMode::LowMach, 0.5);
    println!("R4: even {even:.4}, plain {plain:.4} (above 1.25), corrected {fixed:.4} (limit 1 within 0.02)");
    assert!(plain > 1.25 && (fixed - 1.0).abs() <= 0.02);
}

#[test]
fn r5_the_channel_in_compressible_mode() {
    for (id, fall) in [("R5", 0.0), ("R5b", 0.5)] {
        let [even, plain, fixed] = r4_r5(DensityMode::Compressible, fall);
        println!("{id}: even {even:.4}, plain {plain:.4} (above 1.25), corrected {fixed:.4} (limit 1 within 0.05)");
        assert!(plain > 1.25 && (fixed - 1.0).abs() <= 0.05, "{id}");
    }
}

/// A closed box: the error of the pressure less its mean, over the acceleration, plain and corrected.
fn r6(mode: DensityMode, fall: f64) -> [f64; 2] {
    let run = |uneven, last| {
        let mut s = gas(mode, uneven, 20, fall, true);
        run_gas(&mut s, &steps(last), way);
        over(&less_mean(&s.p.values), acceleration_of(&steps(last)))
    };
    let even = run(Plain, H);
    [Plain, Corrected].map(|m| difference(&run(m, 0.5 * H), &even))
}

#[test]
fn r6_a_closed_box_of_gas() {
    for mode in [DensityMode::LowMach, DensityMode::Compressible] {
        for (id, fall) in [("R6", 0.0), ("R6b", 0.5)] {
            let [plain, fixed] = r6(mode, fall);
            println!("{id} {mode:?}: plain {plain:.4} (above 0.25), corrected {fixed:.4} (limit 0.05)");
            assert!(plain > 0.25 && fixed <= 0.05, "{id} {mode:?}");
        }
    }
}

/// Steps short against sound (`c h` is 0.2 cells): the pressure error against steps of a tenth, plain and corrected.
fn r7() -> [f64; 2] {
    let h = 0.2 / 40.0 / (1.4 * R * 300.0).sqrt();
    let run = |uneven, steps: &[f64]| {
        let mut s = gas(DensityMode::Compressible, uneven, 40, 0.0, false);
        run_gas(&mut s, steps, |t| 0.5 * 1e4 * t * t);
        s.p.values.iter().map(|p| p - P0).collect::<Vec<f64>>()
    };
    let fine = run(Plain, &[0.1 * h; 105]);
    let mut dts = vec![h; 10];
    dts.push(0.5 * h);
    [Plain, Corrected].map(|m| difference(&run(m, &dts), &fine))
}

#[test]
fn r7_steps_short_against_sound_are_not_made_worse() {
    let [plain, fixed] = r7();
    println!("R7: plain {plain:.4}, corrected {fixed:.4} (limit 1.1 of plain)");
    assert!(fixed <= 1.1 * plain);
}

// ---- overset --------------------------------------------------------------------------------------------------------

/// Pressure force along x on a cylinder that starts from rest on its own mesh over a background at rest, over the
/// acceleration, in the last of `steps`.
fn cylinder(mode: UnevenSteps, steps: &[f64]) -> f64 {
    let background = box_2d(60, 40, 3.0, 2.0, false, false).unwrap();
    let ring = cylinder_ogrid(48, 14, 0.25, 0.6, Grading::Uniform, 0.05).unwrap();
    let spec = OversetSpec {
        outer_patches: names(&["c_farfield"]),
        hole: Arc::new(|x: Vec3| x[0].hypot(x[1]) < 0.4),
    };
    let overset = Overset::new(compose(&background, &ring, "c_").unwrap(), spec).unwrap();
    let pose = |t: f64| Pose {
        origin: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        angle: 0.0,
        translation: [1.4 + way(t), 1.0, 0.0],
    };
    let mesh = moved_mesh(&overset.composite.mesh, overset.composite.points_at(&pose(0.0))).unwrap();
    let geom = geometry(mesh);
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    for w in ["xmin", "ymin", "ymax", "c_cylinder"] {
        u.set_bc(&geom, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let coupling = OversetCoupling {
        overset,
        pose: pose(0.0),
    };
    let mut s = OversetSolver::new(geom, u, p, settings(), MassMode::Conservative, Some(coupling)).unwrap();
    s.set_uneven_steps(mode);
    let walls = names(&["c_cylinder"]);
    for &dt in steps {
        let t = s.time + dt;
        s.step(dt, pose(t), &walls).unwrap();
    }
    let mesh = &s.geom.mesh;
    let faces = mesh.patch("c_cylinder").unwrap().faces();
    let force: f64 = faces
        .map(|f| s.p.values[mesh.owner()[f]] * mesh.face_area_vectors()[f][0])
        .sum();
    force / acceleration_of(steps)
}

#[test]
fn r10_a_cylinder_on_its_own_mesh() {
    let even = cylinder(Plain, &[H; 10]);
    let [plain, fixed] = [Plain, Corrected].map(|m| cylinder(m, &steps(0.5 * H)) / even);
    println!("R10: plain {plain:.4} (above 1.25), corrected {fixed:.4} (limit 1 within 0.05)");
    assert!(plain > 1.25 && (fixed - 1.0).abs() <= 0.05);
}
