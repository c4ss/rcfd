//! F-1554 (ADR 1662): `[dynamic_mesh.wall_motions]`, several walls, each with its own prescribed motion, on one stretched
//! mesh. The limits were registered in ADR 1662 before this file existed.
//!
//! S: two spheres that go past each other, apart and back in a uniform flow, on tetrahedra from a file. W: tight walls. P: two
//! plates against the closed form. B: one motion written both ways, to the bit. E: the run ends before a cell turns over. R:
//! refusals.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::field::{ScalarField, VectorField};
use rcfd_fv::motion_mesh::{step_explicit, MotionSource, MovingMesh, Prescribed};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::smoothing::{PatchClass, SmoothingMethod};
use rcfd_fv::FvGeometry;
use rcfd_io::native_mesh::{read_file, write_file, NativeMesh};
use rcfd_linalg::SolveControl;
use rcfd_mesh::motion::{cell_swept_sum, patch_points, swept_volumes};
use rcfd_mesh::surface::{box_surface, icosphere};
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::Mesh;
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::path::PathBuf;
use std::sync::Arc;

/// ADR 1662 S1 to S5, W1 (the acceptance of F-1554).
const EXACT: f64 = 1e-12;
/// ADR 1662 W2, P1.
const CLOSED_FORM: f64 = 1e-9;
/// ADR 1662: the smallest share of its first size that a cell may have.
const LIMIT: f64 = 0.01;
const R: f64 = 0.5;
const A: Vec3 = [-0.25, -1.0, 0.0];
const B: Vec3 = [0.25, 1.0, 0.0];
/// The way of `a` at the turn of the motion M; `b` goes the other way.
const WAY: Vec3 = [0.5, -0.2, 0.0];

/// Mesh S in a file of its own folder, which goes with it.
struct MeshFile(PathBuf);

impl MeshFile {
    fn new(what: &str) -> MeshFile {
        let mut s = box_surface([-3.0, -3.0, -2.5], [3.0, 3.0, 2.5], [6, 6, 5]);
        for (tag, at) in [(1, A), (2, B)] {
            let mut ball = icosphere(R, 1);
            ball.points.iter_mut().for_each(|p| *p = vec3::add(*p, at));
            ball.flip_all();
            ball.set_tag(tag);
            s.append(&ball);
        }
        let opt = TetOptions {
            quality_sweeps: 3,
            ..TetOptions::default()
        };
        let names = [(0, "box"), (1, "a"), (2, "b")].map(|(t, n)| (t, n.to_string()));
        let mesh = tetrahedralize(&s, &opt)
            .unwrap()
            .to_mesh(&BTreeMap::from(names))
            .unwrap();
        println!("{what}: mesh S has {} tetrahedra", mesh.n_cells());
        let dir = std::env::temp_dir().join(format!("rcfd-f1554-{}-{what}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let nm = NativeMesh {
            mesh: Some(mesh),
            ..NativeMesh::default()
        };
        write_file(dir.join("spheres.rcfdmesh"), &nm).unwrap();
        MeshFile(dir)
    }

    fn path(&self) -> PathBuf {
        self.0.join("spheres.rcfdmesh")
    }

    fn section(&self) -> String {
        let file = self.path().display().to_string().replace('\\', "/");
        format!("[mesh]\nsource = \"file\"\nfile = \"{file}\"\n")
    }
}

impl Drop for MeshFile {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

/// The volume between the box and the two spheres of flat triangles, wherever they stand.
fn exact_volume() -> f64 {
    6.0 * 6.0 * 5.0 - 2.0 * icosphere(R, 1).enclosed_volume()
}

fn volume_error(m: &Mesh) -> f64 {
    let exact = exact_volume();
    (m.cell_volumes().iter().sum::<f64>() - exact).abs() / exact
}

/// The share of [`WAY`] at the time `t` of the motion M with the period `period`.
fn share(t: f64, period: f64) -> f64 {
    (1.0 - (TAU * t / period).cos()) / 2.0
}

/// The entries of the motion M.
fn motion_m(period: f64) -> String {
    let mut out = String::new();
    for (name, patch, sign) in [("left", "a", 1.0), ("right", "b", -1.0)] {
        out += &format!("[dynamic_mesh.wall_motions.{name}]\npatches = [\"{patch}\"]\n");
        for (k, d) in ["x", "y"].iter().zip(WAY) {
            let d = sign * d;
            out +=
                &format!("displacement_expression_{k} = \"{d:?} [m] * (1 - cos(2 * pi * t / {period:?} [s])) / 2\"\n");
        }
    }
    out
}

const SMOOTHING: &str = "[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\n";
const INVERSE: &str = "[dynamic_mesh.smoothing]\nmethod = \"inverse_distance\"\nexponent = 1.0\n";

/// The compressible keys with the initial state `density 1.4, pressure 1` (sound speed 1) at the velocity `u`.
fn gas(end: f64, scheme: &str, order: usize, u: Vec3) -> String {
    format!(
        "[solver]\nalgorithm = \"compressible\"\nend_time = {end:?}\n\
         [compressible]\nflux = \"hllc\"\nreconstruction = \"{scheme}\"\nrk_order = {order}\ncfl = 0.4\ngamma = 1.4\n\
         [compressible.initial.left]\ndensity = 1.4\npressure = 1.0\nvelocity = {u:?}\n"
    )
}

/// Walls that carry the state of [`gas`]: the flow passes through them.
fn open_walls(names: &[&str], u: Vec3) -> String {
    let wall = |n: &&str| {
        format!("[boundaries.{n}]\ncompressible_bc = \"fixed\"\ndensity_value = 1.4\npressure_value = 1.0\nvelocity_value = {u:?}\n")
    };
    names.iter().map(wall).collect()
}

const STREAM: Vec3 = [0.3, 0.1, -0.05];

fn simulation(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    let errs = case.semantic_errors();
    assert!(errs.is_empty(), "{errs:#?}\n{text}");
    Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

fn gas_mesh(s: &Simulation) -> &Mesh {
    &s.compressible_solver().unwrap().geom.mesh
}

/// The largest error of the points of `patch` against their first place plus `way`.
fn patch_error(now: &Mesh, first: &Mesh, patch: &str, way: Vec3) -> f64 {
    let ids = patch_points(first, patch).unwrap();
    let err = |&q: &usize| vec3::norm(vec3::sub(now.points()[q], vec3::add(first.points()[q], way)));
    ids.iter().map(err).fold(0.0, f64::max)
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn s1_two_spheres_leave_a_uniform_gas_uniform() {
    let file = MeshFile::new("s1");
    let period = 2.0;
    let mut s = simulation(&format!(
        "{}{}{}{SMOOTHING}{INVERSE}{}",
        file.section(),
        gas(period, "tvd_van_leer", 3, STREAM),
        open_walls(&["box", "a", "b"], STREAM),
        motion_m(period)
    ));
    let first = gas_mesh(&s).clone();
    let u0 = s.compressible_solver().unwrap().u[0];
    let scale = [u0[0], 1.4, 1.4, 1.4, u0[4]];
    let (mut state, mut volume, mut swept, mut place) = (0.0f64, volume_error(&first), 0.0f64, 0.0f64);
    let (mut steps, mut worst) = (0, f64::INFINITY);
    loop {
        let before = gas_mesh(&s).clone();
        let done = s.step().done;
        assert!(s.failure().is_none(), "{:?}", s.failure());
        steps += 1;
        let solver = s.compressible_solver().unwrap();
        let now = &solver.geom.mesh;
        for u in &solver.u {
            for k in 0..5 {
                state = state.max((u[k] - u0[k]).abs() / scale[k]);
            }
        }
        volume = volume.max(volume_error(now));
        let sum = cell_swept_sum(&before, &swept_volumes(&before, now.points()));
        let mean = exact_volume() / now.n_cells() as f64;
        for (c, w) in sum.iter().enumerate() {
            swept = swept.max((w - (now.cell_volumes()[c] - before.cell_volumes()[c])).abs() / mean);
        }
        let way = vec3::scale(WAY, share(solver.time, period));
        place = place.max(patch_error(now, &first, "a", way));
        place = place.max(patch_error(now, &first, "b", vec3::scale(way, -1.0)));
        worst = worst.min(s.worst_cell().unwrap().ratio);
        if done {
            break;
        }
    }
    let back = gas_mesh(&s).points().iter().zip(first.points());
    let back = back.map(|(p, q)| vec3::norm(vec3::sub(*p, *q))).fold(0.0, f64::max);
    println!(
        "S1: {steps} steps, state {state:.2e}, S3 volume {volume:.2e}, S4 swept {swept:.2e}, S5 place {place:.2e}, back {back:.2e} \
         (limit {EXACT:.0e}); worst cell {worst:.3}"
    );
    let seen = s.monitors.get("worst_cell_ratio").unwrap();
    assert_eq!(seen.y.len(), steps);
    assert_eq!(seen.y.iter().fold(f64::INFINITY, |a, &b| a.min(b)), worst);
    assert_eq!(s.monitors.get("worst_cell").unwrap().y.len(), steps);
    for (what, v) in [
        ("S1", state),
        ("S3", volume),
        ("S4", swept),
        ("S5", place),
        ("S5 back", back),
    ] {
        assert!(v <= EXACT, "{what}: {v:.3e}");
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn s2_two_spheres_leave_a_uniform_flow_of_constant_density_uniform() {
    let file = MeshFile::new("s2");
    let mesh = read_file(file.path()).unwrap().mesh.unwrap();
    let u0: Vec3 = [1.0, 0.5, -0.25];
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh.clone())).unwrap());
    let mut u = VectorField::uniform("U", &geom, u0);
    for p in mesh.patches() {
        u.set_bc(&geom, &p.name, Box::new(FixedValue::vector(u0))).unwrap();
    }
    let p = ScalarField::uniform("p", &geom, 0.0);
    let control = SolveControl {
        tol_abs: 1e-16,
        tol_rel: 1e-14,
        max_iter: 5000,
    };
    let mut settings = PimpleSettings::piso(0.01);
    settings.momentum_solver = control;
    settings.pressure_solver = control;
    let mut s = PimpleSolver::new(geom.clone(), u, p, settings);
    let period = 0.5;
    let law = |sign: f64| {
        let way = move |t: f64| vec3::scale(WAY, sign * share(t, period));
        Prescribed::new(vec3::ZERO, [0.0, 0.0, 1.0], Box::new(|_| 0.0), Box::new(way))
    };
    let (mut left, right) = (law(1.0), law(-1.0));
    let classes = mesh.patches().iter().map(|p| match p.name.as_str() {
        "box" => PatchClass::Slip,
        _ => PatchClass::Prescribed,
    });
    let mut tech = MovingMesh::new(
        mesh.clone(),
        (*geom).clone(),
        false,
        vec!["a".into(), "b".into()],
        // no following walls: they carry the state of the flow
        Vec::new(),
        Vec::new(),
        classes.collect(),
        SmoothingMethod::InverseDistance(1.0),
        SolveControl {
            tol_rel: 1e-12,
            ..control
        },
        Vec::new(),
        1.0,
        0.01,
        rcfd_fv::fsi::WallPressure::Extrapolated,
    );
    tech.watch_cells();
    assert!(!left.needs_load());
    let (mut du, mut dp, mut volume, mut place) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let speed = vec3::norm(u0);
    for _ in 0..10 {
        let dt = 0.05;
        tech.own = vec![(vec!["b".into()], right.map_at(s.time + dt))];
        step_explicit(&mut left, &mut tech, &mut s, dt).unwrap();
        let far = s.u.values.iter().map(|v| vec3::norm(vec3::sub(*v, u0)));
        du = du.max(far.fold(0.0, f64::max) / speed);
        dp = dp.max(s.p.values.iter().fold(0.0, |a: f64, b| a.max(b.abs())) / (speed * speed));
        volume = volume.max(volume_error(&s.geom.mesh));
        let way = vec3::scale(WAY, share(s.time, period));
        place = place.max(patch_error(&s.geom.mesh, &mesh, "a", way));
        place = place.max(patch_error(&s.geom.mesh, &mesh, "b", vec3::scale(way, -1.0)));
    }
    println!("S2: u {du:.2e}, p {dp:.2e}, S3 volume {volume:.2e}, place {place:.2e} (limit {EXACT:.0e})");
    for (what, v) in [("u", du), ("p", dp), ("volume", volume), ("place", place)] {
        assert!(v <= EXACT, "S2 {what}: {v:.3e}");
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn w1_tight_spheres_keep_the_mass_of_the_gas() {
    let file = MeshFile::new("w1");
    let mut s = simulation(&format!(
        "{}{}{SMOOTHING}{INVERSE}{}",
        file.section(),
        gas(2.0, "first_order", 1, vec3::ZERO),
        motion_m(4.0)
    ));
    let mass = |s: &Simulation| s.compressible_solver().unwrap().totals()[0];
    let m0 = mass(&s);
    let (mut drift, mut fastest) = (0.0f64, 0.0f64);
    loop {
        let done = s.step().done;
        assert!(s.failure().is_none(), "{:?}", s.failure());
        drift = drift.max((mass(&s) - m0).abs() / m0);
        let speeds = s.compressible_solver().unwrap().primitives();
        fastest = speeds.iter().map(|q| vec3::norm(q.u)).fold(fastest, f64::max);
        if done {
            break;
        }
    }
    let end = s.compressible_solver().unwrap().time;
    println!("W1: to t = {end} s, mass {drift:.2e} (limit {EXACT:.0e}), fastest gas {fastest:.3} m/s");
    assert!((end - 2.0).abs() < 1e-9, "ended at {end}: {:?}", s.stop_reason());
    assert!(fastest > 0.01, "the walls did not move the gas");
    assert!(drift <= EXACT, "{drift:.3e}");
}

const PISO: &str = "algorithm = \"piso\"\nconvection = \"central\"\nend_time = 100.0\nmomentum_rel_tol = 1e-13\n\
    momentum_max_iter = 5000\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\npressure_max_iter = 5000\n";

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn w2_each_tight_sphere_has_its_own_speed_in_a_flow_of_constant_density() {
    let file = MeshFile::new("w2");
    let walls: String = ["box", "a", "b"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"fixed\"\n"))
        .concat();
    let mut s = simulation(&format!(
        "{}[physics]\nnu = 0.1\nrho = 1.0\n{walls}[solver]\ndt = 0.02\n{PISO}{SMOOTHING}{INVERSE}{}",
        file.section(),
        motion_m(4.0)
    ));
    let (mut speed, mut volume) = (0.0f64, 0.0f64);
    for n in 1..=5 {
        let before = s.pimple_solver().unwrap().time;
        s.step();
        assert!(s.failure().is_none(), "step {n}: {:?}", s.failure());
        let f = s.pimple_solver().unwrap();
        let rate = (share(f.time, 4.0) - share(before, 4.0)) / (f.time - before);
        let at_walls = f.u.boundary_values(&f.geom);
        for (patch, sign) in [("a", 1.0), ("b", -1.0)] {
            for k in f.geom.mesh.patch(patch).unwrap().faces() {
                let want = vec3::scale(WAY, sign * rate);
                speed = speed.max(vec3::norm(vec3::sub(at_walls[k - f.geom.n_internal], want)));
            }
        }
        volume = volume.max(volume_error(&f.geom.mesh));
    }
    println!("W2: wall speed {speed:.2e} m/s (limit {CLOSED_FORM:.0e}), volume {volume:.2e} (limit {EXACT:.0e})");
    assert!(speed <= CLOSED_FORM, "{speed:.3e}");
    assert!(volume <= EXACT, "{volume:.3e}");
}

/// A box of `n x 2 x 2` cells, 1 m long and 0.2 m wide.
fn duct(n: usize) -> String {
    format!("[mesh]\ngenerator = \"box_3d\"\nnx = {n}\nny = 2\nnz = 2\nlx = 1.0\nly = 0.2\nlz = 0.2\n")
}

/// The duct with walls that a flow of constant density leaves through `ymax`.
fn piso_duct() -> String {
    let walls: String = ["xmin", "xmax", "ymin", "zmin", "zmax"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"fixed\"\n"))
        .concat();
    format!(
        "{}[physics]\nnu = 0.1\nrho = 1.0\n{walls}[boundaries.ymax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         pressure_value = 0.0\n[solver]\ndt = 0.05\n{PISO}{SMOOTHING}",
        duct(8)
    )
}

#[test]
fn p1_two_plates_squeeze_the_mesh_evenly() {
    let mut s = simulation(&format!(
        "{}[dynamic_mesh.wall_motions.left]\npatches = [\"xmin\"]\ndisplacement_expression_x = \"0.1 [m/s] * t\"\n\
         [dynamic_mesh.wall_motions.right]\npatches = [\"xmax\"]\ndisplacement_expression_x = \"-0.4 [m/s^2] * t^2\"\n",
        piso_duct()
    ));
    let first = s.pimple_solver().unwrap().geom.mesh.points().to_vec();
    let (mut place, mut ratio) = (0.0f64, 0.0f64);
    for n in 1..=10 {
        s.step();
        assert!(s.failure().is_none(), "step {n}: {:?}", s.failure());
        let f = s.pimple_solver().unwrap();
        let (left, right) = (0.1 * f.time, -0.4 * f.time * f.time);
        for (p, q) in f.geom.mesh.points().iter().zip(&first) {
            let want = [q[0] + left + (right - left) * q[0], q[1], q[2]];
            place = place.max(vec3::norm(vec3::sub(*p, want)));
        }
        ratio = ratio.max((s.worst_cell().unwrap().ratio - (1.0 + right - left)).abs());
    }
    println!("P1: points {place:.2e} m, worst cell {ratio:.2e} (limit {CLOSED_FORM:.0e})");
    assert_eq!(s.monitors.get("worst_cell_ratio").unwrap().y.len(), 10);
    assert!(place <= CLOSED_FORM, "points {place:.3e}");
    assert!(ratio <= CLOSED_FORM, "worst cell {ratio:.3e}");
}

/// The values whose bits differ.
fn differing(a: &[f64], b: &[f64]) -> usize {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
}

/// Runs the case `base` with the motion `keys` of `patches` in the single form and as one entry, side by side.
fn both_ways(base: &str, patches: &str, keys: &str, state: fn(&Simulation) -> Vec<f64>) {
    let mut one = simulation(&base.replace(SMOOTHING, &format!("{SMOOTHING}moving_patches = {patches}\n{keys}")));
    let mut entry = simulation(&format!(
        "{base}[dynamic_mesh.wall_motions.only]\npatches = {patches}\n{keys}"
    ));
    let start = state(&one);
    for n in 1..=5 {
        one.step();
        entry.step();
        assert!(one.failure().is_none() && entry.failure().is_none(), "step {n}");
        let (a, b) = (state(&one), state(&entry));
        assert_eq!(differing(&a, &b), 0, "step {n} of {} values", a.len());
        assert!(differing(&a, &start) > 0, "step {n}: nothing moved");
    }
    assert!(one.worst_cell().is_none() && one.monitors.get("worst_cell_ratio").is_none());
    assert!(entry.worst_cell().is_some());
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn b1_one_motion_both_ways_gives_the_same_bits_with_the_compressible_solver() {
    let file = MeshFile::new("b1");
    let base = format!(
        "{}{}{SMOOTHING}{INVERSE}",
        file.section(),
        gas(2.0, "tvd_van_leer", 3, vec3::ZERO)
    );
    let keys = "displacement_expression_x = \"0.1 [m/s] * t\"\ndisplacement_expression_z = \"0.2 [m/s^2] * t^2\"\n\
                rotation_angle_expression = \"0.2 [1/s] * t\"\nrotation_origin = [0.1, 0.0, 0.0]\nrotation_axis = [0.0, 1.0, 2.0]\n";
    both_ways(&base, "[\"a\", \"b\"]", keys, |s| {
        let c = s.compressible_solver().unwrap();
        let points = c.geom.mesh.points().iter().flatten();
        c.u.iter().flatten().chain(points).copied().collect()
    });
}

#[test]
fn b2_one_motion_both_ways_gives_the_same_bits_with_piso() {
    let keys = "displacement_expression_x = \"-0.4 [m/s^2] * t^2\"\n";
    both_ways(&piso_duct(), "[\"xmax\"]", keys, |s| {
        let f = s.pimple_solver().unwrap();
        let points = f.geom.mesh.points().iter().flatten();
        let flow = f.u.values.iter().flatten().chain(&f.p.values).chain(&f.phi);
        flow.chain(points).copied().collect()
    });
}

/// Runs to the end; the message and the time it names.
fn run_to_the_message(s: &mut Simulation) -> (String, f64) {
    let mut steps = 0;
    while !s.step().done {
        steps += 1;
        assert!(steps < 20_000, "no end");
    }
    let message = s.failure().expect("the run ended without a message").to_string();
    println!("after {steps} steps: {message}");
    let time = message.split("t = ").nth(1).unwrap().split(':').next().unwrap();
    assert!(message.contains("step ") && message.contains("cell "), "{message}");
    let time = time.parse().unwrap();
    assert!(
        gas_mesh(s).cell_volumes().iter().all(|v| *v > 0.0),
        "a cell turned over"
    );
    assert!(s.worst_cell().unwrap().ratio > LIMIT);
    (message, time)
}

const MESH_SPEED: &str = "[dynamic_mesh.compressible]\ntime_step = \"mesh_speed\"\n";

#[test]
fn e1_closing_plates_end_the_run_in_time() {
    let walls = open_walls(&["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"], STREAM);
    let mut s = simulation(&format!(
        "{}{}{walls}{SMOOTHING}{MESH_SPEED}\
         [dynamic_mesh.wall_motions.left]\npatches = [\"xmin\"]\ndisplacement_expression_x = \"0.5 [m/s] * t\"\n\
         [dynamic_mesh.wall_motions.right]\npatches = [\"xmax\"]\ndisplacement_expression_x = \"-0.5 [m/s] * t\"\n",
        duct(4),
        gas(2.0, "first_order", 1, STREAM)
    ));
    let (message, time) = run_to_the_message(&mut s);
    let last = 1.0 - s.compressible_solver().unwrap().time;
    println!(
        "E1: the gap is {last:.4e} m in the last mesh and {:.4e} m at the named time",
        1.0 - time
    );
    // the message rounds the time to seven digits
    assert!(1.0 - time <= LIMIT + 1e-6, "{message}");
    assert!(last > LIMIT, "{last}");
    assert!(message.contains("moving wall 'xm"), "{message}");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn e2_a_sphere_driven_at_the_box_is_named() {
    let file = MeshFile::new("e2");
    let mut s = simulation(&format!(
        "{}{}{}{SMOOTHING}{INVERSE}{MESH_SPEED}\
         [dynamic_mesh.wall_motions.left]\npatches = [\"a\"]\ndisplacement_expression_x = \"-1.5 [m/s] * t\"\n\
         [dynamic_mesh.wall_motions.right]\npatches = [\"b\"]\ndisplacement_expression_y = \"0.05 [m/s] * t\"\n",
        file.section(),
        gas(2.0, "first_order", 1, STREAM),
        open_walls(&["box", "a", "b"], STREAM)
    ));
    let (message, time) = run_to_the_message(&mut s);
    assert!(time < 1.5, "{message}");
    assert!(message.contains("moving wall 'a'"), "{message}");
    let place = message.split("at (").nth(1).unwrap().split(')').next().unwrap();
    let place: Vec<f64> = place.split(", ").map(|x| x.parse().unwrap()).collect();
    let far = |c: Vec3| vec3::norm(vec3::sub([place[0], place[1], place[2]], c));
    let (a, b) = (
        far([A[0] - 1.5 * time, A[1], A[2]]),
        far([B[0], B[1] + 0.05 * time, B[2]]),
    );
    println!("E2: the cell is {a:.3} m from the centre of a and {b:.3} m from that of b");
    assert!(a < b);
}

/// The errors of a case text, each as path and message.
fn errors(text: &str) -> Vec<String> {
    let found = Case::parse_toml(text).and_then(|case| {
        let d = case.semantic_errors();
        if d.is_empty() {
            Simulation::new(&case).map(|_| ())
        } else {
            Err(d)
        }
    });
    let d = found.err().unwrap_or_default();
    d.iter().map(|x| format!("{}: {}", x.path, x.message)).collect()
}

#[test]
fn r1_refusals_at_their_keys() {
    const ENTRIES: &str =
        "[dynamic_mesh.wall_motions.left]\npatches = [\"xmin\"]\ndisplacement_expression_x = \"0.1 [m/s] * t\"\n\
        [dynamic_mesh.wall_motions.right]\npatches = [\"xmax\"]\ndisplacement_expression_x = \"0.2 [m/s] * t\"\n";
    let good = format!("{}{ENTRIES}", piso_duct());
    assert_eq!(errors(&good), Vec::<String>::new());
    let table = "dynamic_mesh.wall_motions";
    let right = "dynamic_mesh.wall_motions.right.patches";
    let top = |line: &str| (SMOOTHING, format!("{SMOOTHING}{line}\n"));
    let rows: Vec<((&str, String), &str, &str)> = vec![
        (("[\"xmax\"]", "[\"xmin\"]".into()), right, "also moved by 'left'"),
        (top("fixed_patches = [\"xmax\"]"), right, "also in fixed_patches"),
        (("[\"xmax\"]", "[\"ymin\"]".into()), right, "touch at"),
        (("[\"xmax\"]", "[]".into()), right, "at least one patch"),
        (("[\"xmax\"]", "[\"nowhere\"]".into()), right, "unknown patch 'nowhere'"),
        (
            ("displacement_expression_x = \"0.2 [m/s] * t\"\n", String::new()),
            "dynamic_mesh.wall_motions.right",
            "moves nothing",
        ),
        (
            ("0.2 [m/s] * t", "0.2 * t".into()),
            "dynamic_mesh.wall_motions.right.displacement_expression_x",
            "dimension",
        ),
        (
            (
                "\"0.2 [m/s] * t\"\n",
                "\"0.2 [m/s] * t\"\nrotation_angle_expression = \"1 [1/s] * t\"\nrotation_axis = [0.0, 0.0, 0.0]\n"
                    .into(),
            ),
            "dynamic_mesh.wall_motions.right.rotation_axis",
            "non-zero length",
        ),
        (
            top("moving_patches = [\"xmax\"]"),
            "dynamic_mesh.moving_patches",
            "names its own patches",
        ),
        (
            top("displacement_expression_y = \"0.1 [m/s] * t\""),
            "dynamic_mesh.displacement_expression_y",
            "write the expression there",
        ),
        (
            top("rotation_angle_expression = \"0.1 [1/s] * t\""),
            "dynamic_mesh.rotation_angle_expression",
            "write the expression there",
        ),
        (top("region_motion = \"m\""), table, "region_motion"),
        (top("motion = \"six_dof\""), table, "six_dof"),
        (
            ("\"smoothing\"", "\"rigid\"".into()),
            table,
            "deformation = \"smoothing\"",
        ),
        (
            ("\"smoothing\"", "\"layering\"".into()),
            table,
            "deformation = \"smoothing\"",
        ),
        (
            ("\"smoothing\"", "\"remeshing\"".into()),
            table,
            "deformation = \"smoothing\"",
        ),
        (
            (
                "[physics]\n",
                "[mesh.sliding]\nangular_velocity = 1.0\n[physics]\n".into(),
            ),
            table,
            "[mesh.sliding]",
        ),
    ];
    let mut missed = Vec::new();
    for ((from, to), path, words) in &rows {
        assert_eq!(good.matches(from).count(), 1, "set-up: {from}");
        let got = errors(&good.replace(from, to));
        let hit = got
            .iter()
            .any(|e| e.starts_with(&format!("{path}: ")) && e.contains(words));
        println!("R1 {path} ({words}): {}", if hit { "refused" } else { "MISSED" });
        if !hit {
            missed.push(format!("{path} ({words}): {got:#?}"));
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}
