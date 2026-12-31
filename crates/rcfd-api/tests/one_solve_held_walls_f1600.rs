//! F-1600 (ADR 1685, amendment 2), rows C12 to C14: one smoothing solve per direction of motion with points that are held on a
//! curved wall, and with a change of mesh, gives the mesh of a solve at every step. The vessel and its irregular triangles are
//! those of ADR 1678.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::motion::patch_points;
use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::Mesh;
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::path::PathBuf;

/// C12, C14: distance of a point over the largest displacement of a point.
const PLACE: f64 = 1e-9;
/// C13, C14: distance of a point of the liner from the cylinder [m].
const ON_THE_WALL: f64 = 1e-12;
const R: f64 = 0.5;
const ONCE: &str = "[dynamic_mesh.smoothing]\nsolves = \"once\"\n";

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

/// A cylinder of radius [`R`], tags liner 0, lid 1, floor 2.
fn vessel(cut: &Cut) -> TriSurface {
    let (nu, nz) = (cut.nu, cut.nz);
    let mut points = Vec::new();
    for k in 0..=nz {
        for i in 0..nu {
            let n = cut.start + k * nu + i;
            let inside = if k == 0 || k == nz { 0.0 } else { cut.shift };
            let a = TAU * (i as f64 + cut.turn + inside * pattern(2 * n)) / nu as f64;
            let z = cut.height * (k as f64 + inside * pattern(2 * n + 1)) / nz as f64;
            points.push([R * a.cos(), R * a.sin(), z]);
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
                points.push([share * R * a.cos(), share * R * a.sin(), z]);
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

/// A folder of mesh files, which goes with it.
struct Files(PathBuf);

impl Files {
    fn new(what: &str) -> Files {
        let dir = std::env::temp_dir().join(format!("rcfd-f1600-{}-{what}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Files(dir)
    }

    /// Writes the vessel; its path.
    fn add(&self, name: &str, cut: &Cut) -> String {
        let nm = NativeMesh {
            mesh: Some(volume_mesh(&vessel(cut))),
            ..NativeMesh::default()
        };
        let file = self.0.join(format!("{name}.rcfdmesh"));
        write_file(&file, &nm).unwrap();
        file.display().to_string().replace('\\', "/")
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

fn mesh_of(s: &Simulation) -> &Mesh {
    match s.compressible_solver() {
        Some(c) => &c.geom.mesh,
        None => &s.pimple_solver().unwrap().geom.mesh,
    }
}

/// The distance of every point of the liner from the axis.
fn radii(mesh: &Mesh) -> Vec<f64> {
    let ids = patch_points(mesh, "liner").unwrap();
    ids.iter()
        .map(|&q| mesh.points()[q][0].hypot(mesh.points()[q][1]))
        .collect()
}

/// The points after every step, from the start on, and the largest change of the radius of a point of the liner over all steps,
/// since the mesh of the file that it is in, one of `files` (ADR 1678, amendment 3).
fn run(text: &str, files: &[&Cut]) -> (Vec<Vec<Vec3>>, f64) {
    let files: Vec<Mesh> = files.iter().map(|c| volume_mesh(&vessel(c))).collect();
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    let mut s = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    let (mut all, mut far) = (vec![mesh_of(&s).points().to_vec()], 0.0f64);
    loop {
        let done = s.step().done;
        assert!(s.failure().is_none(), "{:?}", s.failure());
        let mesh = mesh_of(&s);
        let file = files.iter().find(|m| m.n_points() == mesh.n_points()).unwrap();
        let pairs = radii(mesh).into_iter().zip(radii(file));
        far = pairs.map(|(a, b)| (a - b).abs()).fold(far, f64::max);
        all.push(mesh.points().to_vec());
        assert!(all.len() <= 5000, "a cell is pressed flat, the run has no end");
        if done {
            return (all, far);
        }
    }
}

fn gap(a: &[Vec3], b: &[Vec3]) -> f64 {
    assert_eq!(a.len(), b.len(), "another number of points");
    let pairs = a.iter().zip(b);
    pairs.map(|(x, y)| vec3::norm(vec3::sub(*x, *y))).fold(0.0, f64::max)
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn c12_c13_points_held_on_a_round_wall() {
    let files = Files::new("c12");
    let cut = Cut {
        nu: 32,
        nz: 6,
        shift: 0.3,
        turn: 0.0,
        start: 0,
        height: 1.0,
    };
    let vessel = files.add("vessel", &cut);
    let text = |more: &str| {
        format!(
            "[mesh]\nsource = \"file\"\nfile = \"{vessel}\"\n[solver]\nalgorithm = \"compressible\"\nend_time = 0.17\n\
             [compressible]\nflux = \"hllc\"\nreconstruction = \"first_order\"\nrk_order = 1\ncfl = 0.4\ngamma = 1.4\n\
             [compressible.initial.left]\ndensity = 1.4\npressure = 1.0\n\
             [dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"lid\"]\n\
             displacement_expression_z = \"-0.6 [m/s] * t\"\nrotation_angle_expression = \"0.8 [1/s] * t\"\n\
             [dynamic_mesh.slide]\non = \"shape\"\n{more}"
        )
    };
    let ((each, _), (once, off)) = (run(&text(""), &[&cut]), run(&text(ONCE), &[&cut]));
    assert_eq!(each.len(), once.len());
    let (a, b) = (each.last().unwrap(), once.last().unwrap());
    let (far, moved) = (gap(a, b), gap(a, &each[0]));
    println!(
        "C12: {} steps, {:.2e} of {moved:.3} m; C13: {off:.2e} m off the wall",
        each.len() - 1,
        far / moved
    );
    assert!(moved > 0.1 && far <= PLACE * moved, "C12: {far:.3e} m of {moved:.3} m");
    assert!(a != b, "C12: nothing reads the key");
    assert!(off <= ON_THE_WALL, "C13: {off:.3e} m");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn c14_a_mesh_that_takes_over_is_solved_anew() {
    let files = Files::new("c14");
    let cut = Cut {
        nu: 64,
        nz: 5,
        shift: 0.1,
        turn: 0.0,
        start: 0,
        height: 0.5,
    };
    let first = files.add("first", &cut);
    let other = Cut {
        nz: 6,
        turn: 1.0 / 3.0,
        start: 1000,
        height: 0.46,
        ..cut
    };
    let second = files.add("second", &other);
    let text = |more: &str| {
        format!(
            "[mesh]\nsource = \"file\"\nfile = \"{first}\"\n[physics]\nnu = 0.1\nrho = 1.0\n\
             [boundaries.liner]\nvelocity = \"fixed\"\n[boundaries.lid]\nvelocity = \"fixed\"\n\
             [boundaries.floor]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n\
             [solver]\nalgorithm = \"piso\"\ndt = 0.02\nend_time = 0.08\n\
             [dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nwall_difference = 4e-3\n\
             moving_patches = [\"lid\"]\ndisplacement_expression_z = \"-1 [m/s] * t\"\n\
             rotation_angle_expression = \"1 [1/s] * t\"\n[dynamic_mesh.slide]\n\
             [dynamic_mesh.meshes.second]\nfile = \"{second}\"\ntime = 0.04\n{more}"
        )
    };
    let ((each, _), (once, off)) = (run(&text(""), &[&cut, &other]), run(&text(ONCE), &[&cut, &other]));
    let points: Vec<usize> = once.iter().map(Vec::len).collect();
    assert_eq!(points.len(), 5);
    assert!(points[2] != points[3] && points[3] == points[4], "C14: {points:?}");
    // the lid goes 0.08 m down
    let far = each.iter().zip(&once).map(|(a, b)| gap(a, b)).fold(0.0, f64::max);
    println!("C14: {far:.2e} m, {off:.2e} m off the wall");
    assert!(far <= PLACE * 0.08, "C14: {far:.3e} m");
    assert!(off <= ON_THE_WALL, "C14: {off:.3e} m off the wall");
}
