//! F-1593 (ADR 1678): `[dynamic_mesh.slide]`, the points of a curved wall stay on it while the mesh is stretched, and the
//! warning when they do not. The limits were registered in ADR 1678 before this file existed.
//!
//! C: a cylinder with irregular triangles. K: a cone. F: an ellipse, held on its first triangles. N: the control without the
//! table. G: another mesh takes over during the run. L: the rim of a moving lid. S: recognised and named shapes. R: refusals.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::motion::{patch_points, rotation_matrix};
use rcfd_mesh::surface::{cylinder, TriSurface};
use rcfd_mesh::surface_remesh::SurfaceQuery;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::wall_shape::{ShapeKind, WallShapes};
use rcfd_mesh::Mesh;
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::path::PathBuf;

/// ADR 1678 C1 to C4, K1, F1, S2, M1: a distance [m] or a relative volume.
const EXACT: f64 = 1e-12;
/// ADR 1678 S1.
const CLOSED_FORM: f64 = 1e-9;
/// ADR 1678 N1 [m].
const SEEN: f64 = 1e-3;
const R: f64 = 0.5;
/// The radius of vessel K at the lid.
const TOP: f64 = 0.3;

/// A fixed irregular pattern in `[-1, 1]`.
fn pattern(n: usize) -> f64 {
    let x = (n as f64 * 12.9898 + 4.1414).sin() * 43758.5453;
    2.0 * (x - x.floor()) - 1.0
}

/// How the wall of a vessel is cut: points around (a power of 2) and rows, the share of the spacing by which the inner points
/// are shifted, the turn about the axis in spacings, where the pattern starts, and the height.
struct Cut {
    nu: usize,
    nz: usize,
    shift: f64,
    turn: f64,
    start: usize,
    height: f64,
}

/// A vessel of height 1 with the radius `r(z)`, tags liner 0, lid 1, floor 2.
fn vessel(r: impl Fn(f64) -> f64) -> TriSurface {
    let cut = Cut {
        nu: 32,
        nz: 6,
        shift: 0.3,
        turn: 0.0,
        start: 0,
        height: 1.0,
    };
    vessel_cut(r, &cut)
}

fn vessel_cut(r: impl Fn(f64) -> f64, cut: &Cut) -> TriSurface {
    let (nu, nz) = (cut.nu, cut.nz);
    let mut points = Vec::new();
    for k in 0..=nz {
        for i in 0..nu {
            let n = cut.start + k * nu + i;
            let inside = if k == 0 || k == nz { 0.0 } else { cut.shift };
            let a = TAU * (i as f64 + cut.turn + inside * pattern(2 * n)) / nu as f64;
            let z = cut.height * (k as f64 + inside * pattern(2 * n + 1)) / nz as f64;
            points.push([r(z) * a.cos(), r(z) * a.sin(), z]);
        }
    }
    let (mut tris, mut tags) = (Vec::new(), Vec::new());
    for k in 0..nz {
        for i in 0..nu {
            let [a, b, c, d] = [(k, i), (k, i + 1), (k + 1, i + 1), (k + 1, i)].map(|(k, i)| k * nu + i % nu);
            tris.extend([[a, b, c], [a, c, d]]);
            tags.extend([0, 0]);
        }
    }
    // the two ends: rings of half as many points each, down to 8 about a centre, seen from outside
    let turned = TAU * cut.turn / nu as f64;
    for (tag, z, rim) in [(1, cut.height, nz * nu), (2, 0.0, 0)] {
        let mut cap = Vec::new();
        let mut outer: Vec<usize> = (rim..rim + nu).collect();
        let rings = [(32, 0.8), (16, 0.62), (8, 0.3)];
        for (n, share) in rings.into_iter().filter(|(n, _)| 2 * n <= nu) {
            let inner: Vec<usize> = (points.len()..points.len() + n).collect();
            for i in 0..n {
                // between the points of the outer ring
                let a = turned + TAU * (2 * i + 1) as f64 / (2 * n) as f64;
                points.push([share * r(z) * a.cos(), share * r(z) * a.sin(), z]);
            }
            for i in 0..n {
                let [p, q, s] = [2 * i, 2 * i + 1, (2 * i + 2) % (2 * n)].map(|j| outer[j]);
                let (here, next) = (inner[i], inner[(i + 1) % n]);
                cap.extend([[p, q, here], [q, s, here], [s, next, here]]);
            }
            outer = inner;
        }
        let centre = points.len();
        points.push([0.0, 0.0, z]);
        cap.extend((0..8).map(|i| [outer[i], outer[(i + 1) % 8], centre]));
        for [a, b, c] in cap {
            tris.push(if tag == 1 { [a, b, c] } else { [a, c, b] });
            tags.push(tag);
        }
    }
    let mut s = TriSurface::new(points, tris);
    s.tags = tags;
    s
}

fn volume_mesh(s: &TriSurface) -> Mesh {
    let opt = TetOptions {
        quality_sweeps: 3,
        ..TetOptions::default()
    };
    let names = [(0, "liner"), (1, "lid"), (2, "floor")].map(|(t, n)| (t, n.to_string()));
    let mesh = tetrahedralize(s, &opt)
        .unwrap()
        .to_mesh(&BTreeMap::from(names))
        .unwrap();
    println!("{} tetrahedra", mesh.n_cells());
    mesh
}

fn bore() -> TriSurface {
    vessel(|_| R)
}

fn cone_radius(z: f64) -> f64 {
    R + (TOP - R) * z
}

fn pressed() -> TriSurface {
    let mut s = bore();
    s.points.iter_mut().for_each(|p| p[1] *= 0.7);
    s
}

/// A vessel with 6 flat sides whose corners are on the cylinder of radius [`R`], height 1 from 0.
fn hexagon() -> TriSurface {
    let mut s = cylinder(R, 1.0, 6, 3);
    s.points.iter_mut().for_each(|p| p[2] += 0.5);
    s.tags = (0..s.n_tris())
        .map(|i| match s.tri_area_vector(i)[2] {
            z if z > 1e-6 => 1,
            z if z < -1e-6 => 2,
            _ => 0,
        })
        .collect();
    s
}

/// A mesh in a file of its own folder, which goes with it.
struct MeshFile(PathBuf);

impl MeshFile {
    fn new(what: &str, s: &TriSurface) -> MeshFile {
        let dir = std::env::temp_dir().join(format!("rcfd-f1593-{}-{what}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = MeshFile(dir);
        file.add("vessel", s);
        file
    }

    /// Writes one more mesh into the folder; its path.
    fn add(&self, name: &str, s: &TriSurface) -> String {
        let nm = NativeMesh {
            mesh: Some(volume_mesh(s)),
            ..NativeMesh::default()
        };
        write_file(self.0.join(format!("{name}.rcfdmesh")), &nm).unwrap();
        self.path(name)
    }

    fn path(&self, name: &str) -> String {
        let file = self.0.join(format!("{name}.rcfdmesh"));
        file.display().to_string().replace('\\', "/")
    }

    fn section(&self) -> String {
        format!("[mesh]\nsource = \"file\"\nfile = \"{}\"\n", self.path("vessel"))
    }
}

impl Drop for MeshFile {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

const GAS: &str = "[solver]\nalgorithm = \"compressible\"\nend_time = 0.5\n\
    [compressible]\nflux = \"hllc\"\nreconstruction = \"first_order\"\nrk_order = 1\ncfl = 0.4\ngamma = 1.4\n\
    [compressible.initial.left]\ndensity = 1.4\npressure = 1.0\n\
    [dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\n";
const DOWN: &str = "moving_patches = [\"lid\"]\ndisplacement_expression_z = \"-0.6 [m/s] * t\"\n";
const TURN: &str = "moving_patches = [\"lid\"]\nrotation_angle_expression = \"0.8 [1/s] * t\"\n";
const SLIDE: &str = "[dynamic_mesh.slide]\n";

/// More steps than any of these runs needs: the step of one with a cell pressed flat goes to zero, and it has no end.
const MOST: usize = 5000;

/// The first `end` seconds of a motion that would press a cell of its coarse mesh flat later on (ADR 1678, amendment 4).
fn until(end: f64) -> String {
    GAS.replace("end_time = 0.5", &format!("end_time = {end}"))
}

fn simulation(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    let errs = case.semantic_errors();
    assert!(errs.is_empty(), "{errs:#?}\n{text}");
    Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

fn mesh_of(s: &Simulation) -> &Mesh {
    match s.compressible_solver() {
        Some(c) => &c.geom.mesh,
        None => &s.pimple_solver().unwrap().geom.mesh,
    }
}

/// `off` at every point of the liner. A point that the volume mesher put in the middle of an edge starts inside the round wall,
/// so what a point has left the wall by is the change of this since the start (ADR 1678, amendment 3).
fn places(mesh: &Mesh, off: impl Fn(Vec3) -> f64) -> Vec<f64> {
    let ids = patch_points(mesh, "liner").unwrap();
    ids.iter().map(|&q| off(mesh.points()[q])).collect()
}

/// The largest change of `off` over the points of the liner since `start`.
fn liner(mesh: &Mesh, start: &[f64], off: impl Fn(Vec3) -> f64) -> f64 {
    let now = places(mesh, off);
    assert_eq!(now.len(), start.len());
    now.iter().zip(start).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max)
}

fn off_bore(p: Vec3) -> f64 {
    p[0].hypot(p[1]) - R
}

fn off_cone(p: Vec3) -> f64 {
    (p[0].hypot(p[1]) - cone_radius(p[2])) / 1.0f64.hypot(TOP - R)
}

/// C2: the relative error of the sum of the cells against the polyhedron of the wall triangles, whose volume must lie between
/// the bounds of the true volume `exact` by the widest angle of a liner triangle.
fn volume_error(mesh: &Mesh, exact: f64) -> f64 {
    let p = |q: usize| mesh.points()[q];
    let mut polyhedron = 0.0;
    for f in mesh.n_internal_faces()..mesh.n_faces() {
        let [a, b, c] = [0, 1, 2].map(|k| p(mesh.face_points(f)[k]));
        polyhedron += vec3::dot(a, vec3::cross(b, c)) / 6.0;
    }
    let mut widest = 0.0f64;
    for f in mesh.patch("liner").unwrap().faces() {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let [a, b] = [a, b].map(|k| p(mesh.face_points(f)[k]));
            let (cross, dot) = (a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1]);
            widest = widest.max(cross.atan2(dot).abs());
        }
    }
    let least = exact * (widest / 2.0).cos().powi(2);
    assert!(
        least <= polyhedron && polyhedron <= exact,
        "the polyhedron {polyhedron} is not between {least} and {exact}"
    );
    (mesh.cell_volumes().iter().sum::<f64>() - polyhedron).abs() / polyhedron
}

/// What a run gave: the first points, the farthest point of the liner over all steps by `off`, the volume error, the steps and the warnings.
struct Run {
    first: Vec<Vec3>,
    far: f64,
    /// `far` without the rim of the lid, which goes where the lid goes.
    slid: f64,
    last: f64,
    volume: f64,
    steps: usize,
    warnings: Vec<serde_json::Value>,
    sim: Simulation,
}

fn run(text: &str, off: impl Fn(Vec3) -> f64, exact: Option<&dyn Fn(f64) -> f64>) -> Run {
    let mut sim = simulation(text);
    let (first, start) = (mesh_of(&sim).points().to_vec(), places(mesh_of(&sim), &off));
    let of_lid = patch_points(mesh_of(&sim), "lid").unwrap();
    let of_liner = patch_points(mesh_of(&sim), "liner").unwrap();
    let mut slid = 0.0f64;
    let (mut far, mut volume, mut steps, mut warnings) = (0.0f64, 0.0f64, 0, Vec::new());
    let last = loop {
        let step = sim.step();
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
        steps += 1;
        assert!(
            steps <= MOST,
            "a cell is pressed flat: {steps} steps to t = {}",
            step.time
        );
        warnings.extend(sim.take_runtime_warnings());
        let last = liner(mesh_of(&sim), &start, &off);
        far = far.max(last);
        let now = places(mesh_of(&sim), &off);
        for ((q, a), b) in of_liner.iter().zip(&now).zip(&start) {
            if !of_lid.contains(q) {
                slid = slid.max((a - b).abs());
            }
        }
        if let Some(exact) = exact {
            volume = volume.max(volume_error(mesh_of(&sim), exact(step.time)));
        }
        if step.done {
            break last;
        }
    };
    warnings.retain(|w| w["kind"] == "wall_off_shape");
    println!(
        "{steps} steps: farthest {far:.3e} m, last {last:.3e} m, volume {volume:.2e}, {} warnings",
        warnings.len()
    );
    Run {
        first,
        far,
        slid,
        last,
        volume,
        steps,
        warnings,
        sim,
    }
}

/// M1: the monitor has a value for every step, the last one that of the test.
fn monitor(r: &Run) {
    let seen = r.sim.monitors.get("wall_distance").expect("the monitor");
    assert_eq!(seen.y.len(), r.steps);
    assert!(
        (seen.y[r.steps - 1] - r.last).abs() <= EXACT,
        "{} and {}",
        seen.y[r.steps - 1],
        r.last
    );
}

/// W1: the warnings of a control run name the liner, its shape, a distance above the limit, and the cure.
fn warned(r: &Run, shape: &str) {
    assert!(!r.warnings.is_empty());
    for w in &r.warnings {
        println!("{}", w["message"]);
        assert_eq!((w["patch"].as_str(), w["shape"].as_str()), (Some("liner"), Some(shape)));
        assert!(w["distance"].as_f64() > w["limit"].as_f64());
        assert!(w["message"]
            .as_str()
            .unwrap()
            .contains("[dynamic_mesh.slide] on = \"shape\""));
    }
    assert!(r.sim.monitors.get("wall_distance").is_none());
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn c1_a_lid_in_a_round_bore_leaves_the_points_on_the_wall() {
    let file = MeshFile::new("c1", &bore());
    let volume = |t: f64| PI * R * R * (1.0 - 0.6 * t);
    let r = run(
        &format!("{}{GAS}{DOWN}{SLIDE}", file.section()),
        off_bore,
        Some(&volume),
    );
    assert!(r.far <= EXACT, "C1: {:.3e}", r.far);
    assert!(r.volume <= EXACT, "C2: {:.3e}", r.volume);
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
    monitor(&r);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn n1_without_the_table_the_points_leave_the_bore_and_the_run_says_so() {
    let file = MeshFile::new("n1", &bore());
    let text = format!("{}{GAS}{DOWN}", file.section());
    let plain = run(&text, off_bore, None);
    assert!(plain.far >= SEEN, "N1: {:.3e}", plain.far);
    warned(&plain, "cylinder");
    // B1: the table with the present way measures and changes nothing
    let faces = run(&format!("{text}{SLIDE}on = \"faces\"\n"), off_bore, None);
    monitor(&faces);
    assert!(!faces.warnings.is_empty());
    let bits = |r: &Run| -> Vec<u64> {
        let c = r.sim.compressible_solver().unwrap();
        let points = c.geom.mesh.points().iter().flatten();
        c.u.iter().flatten().chain(points).map(|v| v.to_bits()).collect()
    };
    assert!(bits(&plain) == bits(&faces), "B1: the measure changed the run");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn c3_both_ends_move_each_by_its_own_law() {
    let file = MeshFile::new("c3", &bore());
    let ends = "[dynamic_mesh.wall_motions.top]\npatches = [\"lid\"]\ndisplacement_expression_z = \"-0.4 [m/s] * t\"\n\
                [dynamic_mesh.wall_motions.bottom]\npatches = [\"floor\"]\ndisplacement_expression_z = \"0.4 [m/s^2] * t^2\"\n";
    let volume = |t: f64| PI * R * R * (1.0 - 0.4 * t - 0.4 * t * t);
    let r = run(
        &format!("{}{GAS}{SLIDE}{ends}", file.section()),
        off_bore,
        Some(&volume),
    );
    assert!(r.far <= EXACT, "C3: {:.3e}", r.far);
    assert!(r.volume <= EXACT, "C3 volume: {:.3e}", r.volume);
    assert!(r.sim.worst_cell().is_some());
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn c4_the_points_stay_on_the_wall_with_piso() {
    let file = MeshFile::new("c4", &bore());
    let text = format!(
        "{}[physics]\nnu = 0.1\nrho = 1.0\n[boundaries.liner]\nvelocity = \"fixed\"\n[boundaries.lid]\nvelocity = \"fixed\"\n\
         [boundaries.floor]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n\
         [solver]\nalgorithm = \"piso\"\ndt = 0.01\nend_time = 0.04\n\
         [dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\n\
         moving_patches = [\"lid\"]\ndisplacement_expression_z = \"-0.5 [m/s] * t\"\n{SLIDE}",
        file.section()
    );
    let r = run(&text, off_bore, None);
    assert_eq!(r.steps, 4);
    assert!(r.far <= EXACT, "C4: {:.3e}", r.far);
    monitor(&r);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn k1_a_turning_lid_leaves_the_points_on_the_cone_and_its_edge() {
    let file = MeshFile::new("k1", &vessel(cone_radius));
    let text = format!("{}{}{TURN}", file.section(), until(0.17));
    let exact = |_: f64| PI / 3.0 * (R * R + R * TOP + TOP * TOP);
    let r = run(&format!("{text}{SLIDE}"), off_cone, Some(&exact));
    assert!(r.far <= EXACT, "K1: {:.3e}", r.far);
    assert!(r.volume <= EXACT, "C2: {:.3e}", r.volume);
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
    monitor(&r);
    let mesh = mesh_of(&r.sim);
    let floor = patch_points(mesh, "floor").unwrap();
    let edge = patch_points(mesh, "liner").unwrap();
    let edge: Vec<usize> = edge.into_iter().filter(|q| floor.contains(q)).collect();
    assert!(edge.len() >= 32);
    for q in edge {
        let (p, first) = (mesh.points()[q], r.first[q]);
        let left = (off_bore(p) - off_bore(first)).abs();
        assert!(left <= EXACT && p[2].abs() <= EXACT, "K1: the edge point {p:?}");
    }
    // N1, W1: the control
    let plain = run(&text, off_cone, None);
    assert!(plain.far >= SEEN, "N1: {:.3e}", plain.far);
    warned(&plain, "cone");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn l1_a_lid_that_goes_down_a_cone_is_told_that_its_rim_leaves_it() {
    let file = MeshFile::new("l1", &vessel(cone_radius));
    let text = format!(
        "{}{}moving_patches = [\"lid\"]\ndisplacement_expression_z = \"-0.2 [m/s] * t\"\n",
        file.section(),
        until(0.3)
    );
    let sine = (R - TOP) / 1.0f64.hypot(R - TOP);
    let r = run(&format!("{text}{SLIDE}"), off_cone, None);
    assert!(!r.warnings.is_empty());
    for w in &r.warnings {
        println!("{}", w["message"]);
        assert_eq!(w["moved_by"], "lid", "L2: {w}");
        let off = 0.2 * w["time"].as_f64().unwrap() * sine;
        assert!(
            (w["distance"].as_f64().unwrap() - off).abs() <= CLOSED_FORM,
            "L1: {w} against {off}"
        );
    }
    let said = r.warnings[0]["message"].as_str().unwrap();
    for part in [
        "the motion of 'lid' takes its rim off the wall 'liner' (cone)",
        "[dynamic_mesh.slide] does not change that",
    ] {
        assert!(said.contains(part), "{said}");
    }
    let seen = *r.sim.monitors.get("wall_distance").unwrap().y.last().unwrap();
    assert!((seen - 0.2 * 0.3 * sine).abs() <= CLOSED_FORM, "L1: the monitor {seen}");
    // L2: all but the rim
    let mesh = mesh_of(&r.sim);
    let lid = patch_points(mesh, "lid").unwrap();
    let rest = patch_points(mesh, "liner").unwrap();
    let rest = rest.into_iter().filter(|q| !lid.contains(q));
    let left = |q: usize| (off_cone(mesh.points()[q]) - off_cone(r.first[q])).abs();
    let far = rest.map(left).fold(0.0, f64::max);
    println!("L2: {far:.2e}");
    assert!(far <= EXACT, "L2: {far:.3e}");
    // L3: without the table both are told
    let plain = run(&text, off_cone, None);
    let rims = plain.warnings.iter().filter(|w| w.get("moved_by").is_some()).count();
    assert!(rims > 0 && rims < plain.warnings.len(), "L3: {:#?}", plain.warnings);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn f1_the_points_of_any_other_wall_stay_on_its_first_triangles() {
    let surface = pressed();
    let file = MeshFile::new("f1", &surface);
    let mut wall = surface.clone();
    wall.tris = (0..surface.n_tris())
        .filter(|&i| surface.tags[i] == 0)
        .map(|i| surface.tris[i])
        .collect();
    let query = SurfaceQuery::new(&wall);
    let r = run(
        &format!("{}{}{DOWN}{SLIDE}", file.section(), until(0.25)),
        |p| query.distance(p),
        None,
    );
    println!("F1: {:.2e} m, the rim {:.2e} m", r.slid, r.far);
    assert!(r.slid <= EXACT, "F1: {:.3e}", r.slid);
    monitor(&r);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn g1_a_mesh_that_takes_over_gets_the_shapes_of_its_own_walls() {
    // the lid goes down 1 m/s and turns 1 rad/s; the second file holds the bore at 0.04 s
    let mut cut = Cut {
        nu: 64,
        nz: 5,
        shift: 0.1,
        turn: 0.0,
        start: 0,
        height: 0.5,
    };
    let file = MeshFile::new("g1", &vessel_cut(|_| R, &cut));
    (cut.nz, cut.turn, cut.start, cut.height) = (6, 1.0 / 3.0, 1000, 0.46);
    let taking_over = vessel_cut(|_| R, &cut);
    let second = file.add("second", &taking_over);
    let after = places(&volume_mesh(&taking_over), off_bore);
    let mut s = simulation(&format!(
        "{}[physics]\nnu = 0.1\nrho = 1.0\n[boundaries.liner]\nvelocity = \"fixed\"\n[boundaries.lid]\nvelocity = \"fixed\"\n\
         [boundaries.floor]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n\
         [solver]\nalgorithm = \"piso\"\ndt = 0.02\nend_time = 0.08\n\
         [dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nwall_difference = 4e-3\n\
         moving_patches = [\"lid\"]\ndisplacement_expression_z = \"-1 [m/s] * t\"\n\
         rotation_angle_expression = \"1 [1/s] * t\"\n{SLIDE}\
         [dynamic_mesh.meshes.second]\nfile = \"{second}\"\ntime = 0.04\n",
        file.section()
    ));
    let before = places(mesh_of(&s), off_bore);
    let (mut points, mut far) = (Vec::new(), 0.0f64);
    loop {
        let done = s.step().done;
        assert!(s.failure().is_none(), "{:?}", s.failure());
        points.push(mesh_of(&s).n_points());
        let start = if points.len() <= 2 { &before } else { &after };
        let off = liner(mesh_of(&s), start, off_bore);
        println!(
            "G1: step {}, {} points, {off:.2e} m off",
            points.len(),
            points[points.len() - 1]
        );
        far = far.max(off);
        let said = s.take_runtime_warnings();
        assert!(said.iter().all(|w| w["kind"] != "wall_off_shape"), "G2: {said:?}");
        if done {
            break;
        }
    }
    assert_eq!(points.len(), 4);
    assert!(
        points[0] == points[1] && points[1] != points[2] && points[2] == points[3],
        "{points:?}"
    );
    assert!(far <= EXACT, "G1: {far:.3e}");
    let seen = s.monitors.get("wall_distance").unwrap();
    assert!(
        seen.y.len() == 4 && seen.y.iter().all(|d| *d <= EXACT),
        "G2: {:?}",
        seen.y
    );
}

#[test]
fn s1_the_shapes_are_recognised_in_any_direction() {
    let turn = rotation_matrix([1.0, 2.0, -0.5], 0.7);
    let place = |p: Vec3| {
        let q = [0, 1, 2].map(|i| vec3::dot(turn[i], p));
        vec3::add(q, [3.0, -1.0, 2.0])
    };
    let shapes = |s: &TriSurface| {
        let mut s = s.clone();
        let mesh = volume_mesh(&s);
        // amendment 3: the mesher has split edges of the round wall, and such a point is not on it
        let split = patch_points(&mesh, "liner").unwrap().len() - 7 * 32;
        println!("S1: {split} points in the middle of edges");
        assert!(split > 0, "S1: the set-up has no split edge");
        s.points.iter_mut().for_each(|p| *p = place(*p));
        let mesh = volume_mesh(&s);
        let walls = ["liner", "lid", "floor"].map(|n| (n.to_string(), ShapeKind::Auto, None));
        WallShapes::new(&mesh, &walls, &vec![false; mesh.n_points()], &[]).unwrap()
    };
    let axis = vec3::sub(place([0.0, 0.0, 1.0]), place(vec3::ZERO));
    for (what, surface, half_angle) in [
        ("cylinder", bore(), 0.0),
        ("cone", vessel(cone_radius), (R - TOP).atan()),
    ] {
        let found = shapes(&surface);
        let found = found.found();
        assert_eq!(found.iter().map(|f| f.1).collect::<Vec<_>>(), [what, "plane", "plane"]);
        let g = found[0].2.unwrap();
        // the point found is on the axis; its height gives the radius
        let w = vec3::sub(g.point, place(vec3::ZERO));
        let z = vec3::dot(w, axis);
        let off = vec3::norm(vec3::sub(w, vec3::scale(axis, z)));
        let along = vec3::dot(g.axis, axis);
        let radius = if what == "cone" { cone_radius(z) } else { R };
        let errors = [
            off,
            1.0 - along.abs(),
            (g.radius - radius).abs(),
            (g.half_angle * along.signum() + half_angle).abs(),
        ];
        println!(
            "S1 {what}: axis off {:.1e}, turned {:.1e}, radius {:.1e}, angle {:.1e}",
            errors[0], errors[1], errors[2], errors[3]
        );
        assert!(errors.iter().all(|e| *e <= CLOSED_FORM), "{what}: {errors:?}");
    }
    let found = shapes(&pressed());
    assert_eq!(
        found.found().iter().map(|f| f.1).collect::<Vec<_>>(),
        ["surface", "plane", "plane"]
    );
    // the sides of a box in one patch
    let mesh = box_mesh([3, 2, 2], [1.0, 0.7, 0.5], [Grading::Uniform; 3]).unwrap();
    let walls: Vec<_> = mesh
        .patches()
        .iter()
        .map(|p| (p.name.clone(), ShapeKind::Auto, None))
        .collect();
    let found = WallShapes::new(&mesh, &walls, &vec![false; mesh.n_points()], &[]).unwrap();
    assert_eq!(found.found().len(), 6);
    assert!(found.found().iter().all(|f| f.1 == "plane"));
}

#[test]
fn s2_a_named_shape_holds_where_the_wall_is_coarse() {
    let file = MeshFile::new("s2", &hexagon());
    let text = format!("{}{GAS}{TURN}{SLIDE}", file.section()).replace("end_time = 0.5", "end_time = 0.1");
    let r = run(
        &format!("{text}[dynamic_mesh.slide.walls.liner]\nshape = \"cylinder\"\n"),
        off_bore,
        None,
    );
    assert!(r.far <= EXACT, "S2: {:.3e}", r.far);
    let given = "shape = \"cylinder\"\npoint = [0.0, 0.0, 0.3]\naxis = [0.0, 0.0, -2.0]\nradius = 0.5\n";
    let r = run(
        &format!("{text}[dynamic_mesh.slide.walls.liner]\n{given}"),
        off_bore,
        None,
    );
    assert!(r.far <= EXACT, "S2, given: {:.3e}", r.far);
}

/// The duct with one plate that moves.
const DUCT: &str = "[mesh]\ngenerator = \"box_3d\"\nnx = 4\nny = 2\nnz = 2\nlx = 1.0\nly = 0.2\nlz = 0.2\n";

fn plate() -> String {
    let gas = GAS.replace("end_time = 0.5", "end_time = 0.2");
    format!("{DUCT}{gas}moving_patches = [\"xmax\"]\ndisplacement_expression_x = \"-0.5 [m/s] * t\"\n")
}

#[test]
fn w1_flat_walls_give_no_warning() {
    let mut s = simulation(&plate());
    loop {
        let done = s.step().done;
        assert!(s.failure().is_none(), "{:?}", s.failure());
        let said = s.take_runtime_warnings();
        assert!(said.iter().all(|w| w["kind"] != "wall_off_shape"), "{said:?}");
        if done {
            break;
        }
    }
    let w = s.wall_distance().expect("the walls beside the plate are measured");
    println!("W1: {w:?}");
    assert!(w.distance <= EXACT && w.shape == "plane");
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
    let good = format!("{}{SLIDE}[dynamic_mesh.slide.walls.ymin]\nshape = \"plane\"\n", plate());
    assert_eq!(errors(&good), Vec::<String>::new());
    let wall = "dynamic_mesh.slide.walls.ymin";
    let with = |s: &str| ("shape = \"plane\"\n", s.to_string());
    let rows: Vec<((&str, String), &str, &str)> = vec![
        (("\"smoothing\"", "\"rigid\"".into()), "dynamic_mesh.slide", "smoothing"),
        (
            ("[solver]\n", "[mesh.sliding]\nangular_velocity = 1.0\n[solver]\n".into()),
            "dynamic_mesh.slide",
            "[mesh.sliding]",
        ),
        (("walls.ymin", "walls.nowhere".into()), "dynamic_mesh.slide.walls.nowhere", "unknown patch"),
        (("walls.ymin", "walls.xmax".into()), "dynamic_mesh.slide.walls.xmax", "no point slides"),
        (("moving_patches", "fixed_patches = [\"ymin\"]\nmoving_patches".into()), wall, "no point slides"),
        (
            with("shape = \"cylinder\"\npoint = [0.5, 0.0, 0.1]\naxis = [1.0, 0.0, 0.0]\nradius = 0.3\n"),
            wall,
            "from that cylinder",
        ),
        (with("shape = \"plane\"\npoint = [0.0, 0.1, 0.0]\naxis = [0.0, 1.0, 0.0]\n"), wall, "from that plane"),
        (with("shape = \"cylinder\"\nradius = 0.3\n"), wall, "give point and axis together"),
        (with("point = [0.0, 0.0, 0.0]\naxis = [0.0, 1.0, 0.0]\n"), "dynamic_mesh.slide.walls.ymin.shape", "belong to"),
        (
            with("shape = \"plane\"\npoint = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 0.0]\n"),
            "dynamic_mesh.slide.walls.ymin.axis",
            "non-zero length",
        ),
        (
            with("shape = \"plane\"\npoint = [0.0, 0.0]\naxis = [0.0, 1.0, 0.0]\n"),
            "dynamic_mesh.slide.walls.ymin.point",
            "three components",
        ),
        (
            with("shape = \"cylinder\"\npoint = [0.0, 0.0, 0.0]\naxis = [1.0, 0.0, 0.0]\nradius = 0.3\nhalf_angle = 0.1\n"),
            "dynamic_mesh.slide.walls.ymin.half_angle",
            "of a cone",
        ),
    ];
    let mut missed = Vec::new();
    for ((from, to), path, words) in &rows {
        assert_eq!(good.matches(from).count(), 1, "set-up: {from}");
        let got = errors(&good.replace(from, to));
        if !got
            .iter()
            .any(|e| e.starts_with(&format!("{path}: ")) && e.contains(words))
        {
            missed.push(format!("{path} ({words}): {got:#?}"));
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}
