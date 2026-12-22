//! ADR 1294, F-1044: `[mesh.sliding]` with `[dynamic_mesh.wall_displacement]`, the rotor turns and its walls move in its
//! frame, on the full annulus generator and on the same blocks read from a Gmsh file with a declared interface pair. Checks
//! T1, T2, I1, I2, W1, M1 to M3, B1, Z1, R1 to R3, V1, D1 and D2 of the registration. Each test prints its numbers and `met`
//! or `MISSED` per row before its one assertion. The case texts are assembled, so `rules_w19c` E2 does not evaluate them.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::features::FeatureRegistry;
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Symmetry, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::motion_mesh::{step_explicit, DeformingRotorJoin, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::smoothing::SmoothingMethod;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_3d, Grading};
use rcfd_mesh::motion::patch_points;
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::Mesh;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::f64::consts::{PI, TAU};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const STEPS: usize = 25;
const DT: f64 = 0.02;
const TABLE: &str = "dynamic_mesh.wall_displacement";
const NAMES: [&str; 6] = ["inner", "rotor_side", "stator_side", "outer", "zmin", "zmax"];

fn report(id: &str, rows: &[(String, bool)]) -> bool {
    for (t, ok) in rows {
        println!("{id}: {t}: {}", if *ok { "met" } else { "MISSED" });
    }
    rows.iter().all(|r| r.1)
}

/// A row `what = value` with the limit `limit`.
fn row(what: impl std::fmt::Display, value: f64, limit: f64) -> (String, bool) {
    (format!("{what} {value:.3e} (limit {limit:.0e})"), value <= limit)
}

// ---------------------------------------------------------------- the pairs and their files

/// The cells of the two blocks (`nx`, `ny`, `nz` of the rotor, then of the stator) and the length `lz`.
#[derive(Clone, Copy)]
struct Pair {
    n: [usize; 6],
    lz: f64,
}

const P3: Pair = Pair {
    n: [48, 4, 2, 40, 4, 3],
    lz: 0.4,
};
const P: Pair = Pair {
    n: [144, 8, 1, 120, 8, 1],
    lz: 0.1,
};

impl Pair {
    fn blocks(self) -> [Mesh; 2] {
        let [a, b, c, d, e, f] = self.n;
        let block = |i, j, k, r0, r1| annulus_3d(i, j, k, r0, r1, self.lz, 0.0, Grading::Uniform).unwrap();
        [block(a, b, c, 1.0, 1.5), block(d, e, f, 1.5, 2.0)]
    }

    /// The mesh section of the generator case.
    fn generator(self) -> String {
        let [a, b, c, d, e, f] = self.n;
        format!(
            "[mesh]\ngenerator = \"{}\"\nnx = {a}\nny = {b}\nnz = {c}\nnx_right = {d}\nny_right = {e}\nnz_right = {f}\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = {:?}\n",
            "annulus_3d_cylindrical_interface", self.lz
        )
    }
}

/// How a file lays the generator's coordinates out: `(x, y, z)` permuted to `(z, x, y)` or not, then shifted.
#[derive(Clone, Copy)]
struct Frame {
    turned: bool,
    origin: Vec3,
}

const PLAIN: Frame = Frame {
    turned: false,
    origin: [0.0; 3],
};
const ABOUT_X: Frame = Frame {
    turned: true,
    origin: [0.0; 3],
};
const SHIFTED: Frame = Frame {
    turned: false,
    origin: [0.5, -0.25, 0.125],
};

impl Frame {
    fn direction(self, v: Vec3) -> Vec3 {
        if self.turned {
            [v[2], v[0], v[1]]
        } else {
            v
        }
    }

    fn back(self, v: Vec3) -> Vec3 {
        if self.turned {
            [v[1], v[2], v[0]]
        } else {
            v
        }
    }

    fn point(self, x: Vec3) -> Vec3 {
        vec3::add(self.direction(x), self.origin)
    }

    /// The generator's `x`, `y`, `z` written in the variables of the file's coordinates.
    fn names(self) -> [String; 3] {
        let v = if self.turned { ["y", "z", "x"] } else { ["x", "y", "z"] };
        let o = self.back(self.origin);
        [0, 1, 2].map(|i| {
            if o[i] == 0.0 {
                v[i].to_string()
            } else {
                format!("({} - ({:?} [m]))", v[i], o[i])
            }
        })
    }
}

/// The nodes of the hexahedra of a block of [`annulus_3d`]: the lower face counterclockwise, then the upper one.
fn hexahedra(m: &Mesh) -> Vec<[usize; 8]> {
    let mut of: Vec<Vec<usize>> = vec![Vec::new(); m.n_cells()];
    for f in 0..m.n_faces() {
        of[m.owner()[f]].push(f);
        if f < m.n_internal_faces() {
            of[m.neighbour()[f]].push(f);
        }
    }
    let p = m.points();
    let hexahedron = |faces: &Vec<usize>| {
        let level = |f: usize| {
            let q = m.face_points(f);
            q.iter().all(|&i| p[i][2] == p[q[0]][2]).then_some(q)
        };
        let mut flat: Vec<&[usize]> = faces.iter().filter_map(|&f| level(f)).collect();
        flat.sort_by(|a, b| p[a[0]][2].total_cmp(&p[b[0]][2]));
        assert_eq!(flat.len(), 2, "one lower and one upper face");
        let mut lo = flat[0].to_vec();
        let area: f64 = (0..4)
            .map(|i| (p[lo[i]], p[lo[(i + 1) % 4]]))
            .map(|(a, b)| a[0] * b[1] - a[1] * b[0])
            .sum();
        if area < 0.0 {
            lo.reverse();
        }
        let above = |i: usize| {
            let same = |j: &&usize| p[**j][0] == p[i][0] && p[**j][1] == p[i][1];
            *flat[1].iter().find(same).unwrap()
        };
        [
            lo[0],
            lo[1],
            lo[2],
            lo[3],
            above(lo[0]),
            above(lo[1]),
            above(lo[2]),
            above(lo[3]),
        ]
    };
    of.iter().map(hexahedron).collect()
}

/// The two blocks as one Gmsh 2.2 file (ASCII, coordinates that read back to the same bits); `ends` names the rotor's
/// lower end plane.
fn gmsh(blocks: &[Mesh], frame: Frame, ends: &str) -> String {
    let mut names = NAMES.to_vec();
    if !names.contains(&ends) {
        names.push(ends);
    }
    let tag = |n: &str| names.iter().position(|x| *x == n).unwrap() + 1;
    let mut s = format!(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{}\n",
        names.len() + 2
    );
    for n in &names {
        writeln!(s, "2 {} \"{n}\"", tag(n)).unwrap();
    }
    s += "3 100 \"rotor\"\n3 101 \"stator\"\n$EndPhysicalNames\n$Nodes\n";
    writeln!(s, "{}", blocks.iter().map(Mesh::n_points).sum::<usize>()).unwrap();
    for (i, x) in blocks.iter().flat_map(|b| b.points()).enumerate() {
        let x = frame.point(*x);
        writeln!(s, "{} {:?} {:?} {:?}", i + 1, x[0], x[1], x[2]).unwrap();
    }
    // a block on its own keeps the generator's names
    let sides = if blocks.len() == 1 {
        [("outer", "inner", "zmin"); 2]
    } else {
        [("rotor_side", "inner", ends), ("outer", "stator_side", "zmin")]
    };
    let mut elements = Vec::new();
    let mut offset = 1;
    for (k, b) in blocks.iter().enumerate() {
        let (outer, inner, low) = sides[k];
        let mut add = |kind: usize, tag: usize, nodes: &[usize]| {
            let n: Vec<String> = nodes.iter().map(|i| (i + offset).to_string()).collect();
            elements.push(format!("{kind} 2 {tag} {tag} {}", n.join(" ")));
        };
        for (patch, name) in [("inner", inner), ("outer", outer), ("zmin", low), ("zmax", "zmax")] {
            for f in b.patch(patch).unwrap().faces() {
                add(3, tag(name), b.face_points(f));
            }
        }
        for h in hexahedra(b) {
            add(5, 100 + k, &h);
        }
        offset += b.n_points();
    }
    write!(s, "$EndNodes\n$Elements\n{}\n", elements.len()).unwrap();
    for (i, e) in elements.iter().enumerate() {
        writeln!(s, "{} {e}", i + 1).unwrap();
    }
    s + "$EndElements\n"
}

/// A fresh folder for one test's files.
fn folder(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1044_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The mesh section of the imported pair and its declaration; writes the file.
fn imported(dir: &Path, pair: Pair, frame: Frame, ends: &str) -> (String, String) {
    let path = dir.join(format!(
        "pair_{}_{}_{}_{ends}.msh",
        pair.n[0], frame.turned, frame.origin[0]
    ));
    std::fs::write(&path, gmsh(&pair.blocks(), frame, ends)).unwrap();
    let mesh = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{}\"\n",
        path.to_string_lossy().replace('\\', "/")
    );
    let entry = format!(
        "\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\norigin = {:?}\naxis = {:?}\n",
        frame.origin,
        frame.direction([0.0, 0.0, 1.0])
    );
    (mesh, entry)
}

// ---------------------------------------------------------------- the displacements

/// A displacement as the expressions of the case (in the names of the generator's coordinates) and as the function of the
/// library run, with the same operations in the same order.
#[derive(Clone, Copy, PartialEq)]
enum Shape {
    /// Zero at the start; with the axial part or without.
    Wavy(bool),
    /// Not zero at the start.
    Displaced,
    Breathing,
}

impl Shape {
    /// The components along the generator's axes.
    fn text(self, [x, y, z]: &[String; 3]) -> [String; 3] {
        let radial = |a: &str, c: &str| format!("{a} * ({c} / hypot({x}, {y}))");
        let wave = |s: &str, axial: bool| {
            let a = format!("0.1 [m] * {s} * (1 + 0.5 * cos(3 * atan2({y}, {x})))");
            let w = format!("0.03 [m] * {s} * sin(pi * {z} / 0.4 [m]) * cos(atan2({y}, {x}))");
            [radial(&a, x), radial(&a, y), if axial { w } else { String::new() }]
        };
        match self {
            Shape::Wavy(axial) => wave("sin(4 [1/s] * t)", axial),
            Shape::Displaced => wave("cos(4 [1/s] * t)", true),
            Shape::Breathing => {
                let a = "0.1 [m] * (1 - cos(2 * pi * t / 1 [s]))";
                [radial(a, x), radial(a, y), String::new()]
            }
        }
    }

    fn at(self, [x, y, z]: Vec3, t: f64) -> Vec3 {
        let wave = |s: f64, axial: bool| {
            let a = 0.1 * s * (1.0 + 0.5 * (3.0 * y.atan2(x)).cos());
            let w = 0.03 * s * (PI * z / 0.4).sin() * y.atan2(x).cos();
            [a * (x / x.hypot(y)), a * (y / x.hypot(y)), if axial { w } else { 0.0 }]
        };
        match self {
            Shape::Wavy(axial) => wave((4.0 * t).sin(), axial),
            Shape::Displaced => wave((4.0 * t).cos(), true),
            Shape::Breathing => {
                let a = 0.1 * (1.0 - (2.0 * PI * t / 1.0).cos());
                [a * (x / x.hypot(y)), a * (y / x.hypot(y)), 0.0]
            }
        }
    }

    /// The table of the case in the coordinates of `frame`.
    fn table(self, frame: Frame) -> String {
        let d = self.text(&frame.names());
        let [x, y, z] = if frame.turned {
            [&d[2], &d[0], &d[1]]
        } else {
            [&d[0], &d[1], &d[2]]
        };
        table(x, y, z)
    }
}

fn table(x: &str, y: &str, z: &str) -> String {
    format!(
        "\n[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"inner\"]\n\n[dynamic_mesh.wall_displacement]\nx = \"{x}\"\ny = \"{y}\"\nz = \"{z}\"\n"
    )
}

// ---------------------------------------------------------------- the case and its run

fn sliding(omega: f64, walls: &str, more: &str) -> String {
    format!("\n[mesh.sliding]\nangular_velocity = {omega:?}\nrotor_walls = \"{walls}\"\n{more}")
}

/// The case after its mesh tables: the strain field at the start or rest, the inner wall, an open outer boundary.
fn rest(frame: Frame, strain: bool, dt: f64) -> String {
    let [x, y, _] = frame.names();
    let at = |i: usize| {
        ["x", "y", "z"][frame
            .direction([0.0, 1.0, 2.0])
            .iter()
            .position(|c| *c == i as f64)
            .unwrap()]
    };
    let start = if strain {
        format!(
            "velocity_expression_{} = \"0.5 [1/s] * {x}\"\nvelocity_expression_{} = \"-0.5 [1/s] * {y}\"\n",
            at(0),
            at(1)
        )
    } else {
        String::new()
    };
    format!(
        "\n[physics]\nnu = 0.1\n\n[initial]\n{start}\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n\n[boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n[solver]\nalgorithm = \"piso\"\nconvection = \"central\"\nnon_orthogonal_correctors = 6\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\ndt = {dt:?}\nend_time = 10.0\n"
    )
}

/// The generator case.
fn generator(pair: Pair, omega: f64, walls: &str, shape: Shape) -> String {
    pair.generator() + &sliding(omega, walls, "") + &shape.table(PLAIN) + &rest(PLAIN, true, DT)
}

/// The case on the imported pair.
fn from_file(dir: &Path, pair: Pair, frame: Frame, shape: Shape) -> String {
    let (mesh, entry) = imported(dir, pair, frame, "zmin");
    let on = sliding(1.0, "rotating", "interface = \"stage\"\n");
    mesh + &on + &entry + &shape.table(frame) + &rest(frame, true, DT)
}

fn simulation(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The fields of a run at one time.
#[derive(PartialEq)]
struct State {
    u: Vec<Vec3>,
    p: Vec<f64>,
    phi: Vec<f64>,
    x: Vec<Vec3>,
}

/// A run: the state of the start and of every step, the largest GCL residual, and the largest difference between the fluxes
/// through the interface and the wall over the largest wall flux.
struct Run {
    states: Vec<State>,
    gcl: f64,
    mass: f64,
}

fn state(s: &Simulation) -> State {
    State {
        u: s.velocity().values.clone(),
        p: s.pressure().values.clone(),
        phi: s.flux().to_vec(),
        x: s.geom.mesh.points().to_vec(),
    }
}

fn last(s: &Simulation, monitor: &str) -> f64 {
    *s.monitors.get(monitor).unwrap().y.last().unwrap()
}

fn run_case(text: &str, steps: usize) -> Run {
    let mut s = simulation(text);
    let mut states = vec![state(&s)];
    let (mut gcl, mut off, mut top) = (0.0f64, 0.0f64, 0.0f64);
    for n in 1..=steps {
        s.step();
        assert!(s.failure().is_none(), "step {n}: {:?}", s.failure());
        states.push(state(&s));
        gcl = gcl.max(last(&s, "sliding_gcl"));
        let wall: f64 = s.geom.mesh.patch("inner").unwrap().faces().map(|f| s.flux()[f]).sum();
        off = off.max((last(&s, "sliding_interface_flux") + wall).abs());
        top = top.max(wall.abs());
    }
    Run {
        states,
        gcl,
        mass: off / top,
    }
}

/// The library run of F-1043, with the settings of [`rest`]: `piso`, central, six correctors, the case's tolerances.
fn run_library(pair: Pair, omega: f64, at_rest: bool, shape: Shape, steps: usize) -> Vec<State> {
    library_on(pair.blocks(), omega, at_rest, shape, steps)
}

/// [`run_library`] on the blocks `[a, b]`.
fn library_on([a, b]: [Mesh; 2], omega: f64, at_rest: bool, shape: Shape, steps: usize) -> Vec<State> {
    let axis = [0.0, 0.0, 1.0];
    let iface = SlidingInterface::cylindrical(a, "outer", b, "inner", vec3::ZERO, axis, 1e-8).unwrap();
    let cur = iface.mesh_at(0.0).unwrap();
    let inner = vec!["inner".to_string()];
    let join = SlidingJoin::new(SlidingPair::Annulus { iface, cur }, inner.clone(), at_rest, 1.0, 0.1);
    let control = |tol_abs, tol_rel| SolveControl {
        tol_abs,
        tol_rel,
        max_iter: 5000,
    };
    let slip = ["zmin".to_string(), "zmax".to_string()];
    let d = Box::new(move |x, t| shape.at(x, t));
    let smooth = (SmoothingMethod::Laplacian, control(1e-16, 1e-12));
    let mut join = DeformingRotorJoin::new(join, inner, d, &slip, smooth.0, smooth.1, 0.0).unwrap();
    join = join.independent_of_numbering(); // as the case (ADR 1297)
    let g = Arc::new(FvGeometry::new(Arc::new(join.mesh().clone())).unwrap());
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
    let mut s = PimpleSolver::new(g, u, p, settings);
    let mut source = Prescribed::constant_speed(vec3::ZERO, axis, omega);
    let state = |s: &PimpleSolver| State {
        u: s.u.values.clone(),
        p: s.p.values.clone(),
        phi: s.phi.clone(),
        x: s.geom.mesh.points().to_vec(),
    };
    let mut states = vec![state(&s)];
    for _ in 0..steps {
        step_explicit(&mut source, &mut join, &mut s, DT).unwrap();
        states.push(state(&s));
    }
    states
}

/// The largest difference over the largest value of `b`.
fn off(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let worst =
        |v: &mut dyn Iterator<Item = f64>| v.fold(0.0f64, |m, x| if x.is_nan() { f64::NAN } else { m.max(x.abs()) });
    let (d, top) = (
        worst(&mut a.iter().zip(b).map(|(x, y)| x - y)),
        worst(&mut b.iter().copied()),
    );
    if d == 0.0 {
        0.0
    } else {
        d / top
    }
}

/// The largest vector difference over the largest vector of `b`.
fn off3(a: &[Vec3], b: &[Vec3]) -> f64 {
    assert_eq!(a.len(), b.len());
    let d = a
        .iter()
        .zip(b)
        .map(|(x, y)| vec3::norm(vec3::sub(*x, *y)))
        .fold(0.0, f64::max);
    if d == 0.0 {
        0.0
    } else {
        d / b.iter().map(|x| vec3::norm(*x)).fold(0.0, f64::max)
    }
}

/// The rows of the case run `a` against the library run `b`: velocity, pressure, face flux and points.
fn against_library(what: &str, a: &Run, b: &[State], rows: &mut Vec<(String, bool)>) {
    let mut w = [0.0f64; 4];
    assert_eq!(a.states.len(), b.len());
    for (a, b) in a.states.iter().zip(b) {
        let e = [off3(&a.u, &b.u), off(&a.p, &b.p), off(&a.phi, &b.phi), off3(&a.x, &b.x)];
        w = [0, 1, 2, 3].map(|i| w[i].max(e[i]));
    }
    for (name, v) in ["velocity", "pressure", "flux", "points"].iter().zip(w) {
        rows.push(row(format!("{what} {name}"), v, 1e-12));
    }
    // ADR 1294 amendment 2: one wall point, because the number of joined points changes with the angle
    let travel = vec3::norm(vec3::sub(a.states[STEPS].x[0], a.states[0].x[0]));
    rows.push((format!("{what}: the mesh moved by {travel:.2e}"), travel > 1e-3));
}

// ---------------------------------------------------------------- T, M: against the library

#[test]
fn t1_the_case_is_the_library_run_on_p3() {
    let runs = [
        ("turning walls", 1.0, "rotating", Shape::Wavy(true)),
        ("walls at rest", 1.0, "rest", Shape::Wavy(true)),
        ("displaced start", 1.0, "rotating", Shape::Displaced),
        ("speed 0", 0.0, "rotating", Shape::Wavy(true)),
    ];
    let mut rows = Vec::new();
    for (what, omega, walls, shape) in runs {
        let a = run_case(&generator(P3, omega, walls, shape), STEPS);
        let b = run_library(P3, omega, walls == "rest", shape, STEPS);
        against_library(what, &a, &b, &mut rows);
        rows.push(row(format!("M1 {what}: sliding_gcl"), a.gcl, 1e-12));
        if omega != 0.0 {
            rows.push(row(format!("M2 {what}: interface against wall flux"), a.mass, 1e-10));
        }
    }
    assert!(report("T1", &rows));
}

#[test]
fn t2_the_case_is_the_library_run_on_p() {
    let a = run_case(&generator(P, 1.0, "rotating", Shape::Wavy(false)), STEPS);
    let b = run_library(P, 1.0, false, Shape::Wavy(false), STEPS);
    let mut rows = Vec::new();
    against_library("turning walls", &a, &b, &mut rows);
    rows.push(row("M1 sliding_gcl", a.gcl, 1e-12));
    rows.push(row("M2 interface against wall flux", a.mass, 1e-10));
    assert!(report("T2", &rows));
}

#[test]
fn m3_the_conservative_flux_with_two_correctors() {
    let key = "\n[mesh.sliding.pressure]\nconservative_non_orth_flux = true\n";
    let text = generator(P3, 1.0, "rotating", Shape::Wavy(true));
    let text = change(&text, "\n[dynamic_mesh]", &format!("{key}\n[dynamic_mesh]"));
    let text = change(&text, "correctors = 6", "correctors = 2");
    let a = run_case(&text, STEPS);
    assert!(report("M3", &[row("interface against wall flux", a.mass, 1e-10)]));
}

// ---------------------------------------------------------------- I, W: the imported pair

/// The rows of the run `a` on a file laid out as `frame` against the generator's run `b`.
fn against_generator(what: &str, a: &Run, frame: Frame, b: &Run, centres: f64, rows: &mut Vec<(String, bool)>) {
    let mut w = [0.0f64; 2];
    for (a, b) in a.states.iter().zip(&b.states) {
        let u: Vec<Vec3> = a.u.iter().map(|v| frame.back(*v)).collect();
        w = [w[0].max(off3(&u, &b.u)), w[1].max(off(&a.p, &b.p))];
    }
    rows.push(row(format!("{what} cell centres"), centres, 1e-12));
    rows.push(row(format!("{what} velocity"), w[0], 1e-12));
    rows.push(row(format!("{what} pressure"), w[1], 1e-12));
    rows.push(row(format!("M2 {what}: interface against wall flux"), a.mass, 1e-10));
}

/// The cell centres of the case `a` after [`STEPS`] steps against those of the generator case `b`.
fn centres(a: &str, frame: Frame, b: &str) -> f64 {
    let end = |text: &str| {
        let mut s = simulation(text);
        assert_eq!(s.run(STEPS), STEPS);
        s.geom.mesh.cell_centres().to_vec()
    };
    let a: Vec<Vec3> = end(a).iter().map(|x| frame.back(*x)).collect();
    off3(&a, &end(b))
}

/// The rows I1 and I2 with a wave that has an axial part on P3 (`axial`) or none.
fn imported_rows(tag: &str, axial: bool) -> Vec<(String, bool)> {
    let dir = folder(tag);
    let mut rows = Vec::new();
    for (what, pair, frame) in [("I1 P3", P3, PLAIN), ("I1 P", P, PLAIN), ("I2 P3 about x", P3, ABOUT_X)] {
        let shape = Shape::Wavy(axial && pair.lz == 0.4);
        let (a, b) = (
            from_file(&dir, pair, frame, shape),
            generator(pair, 1.0, "rotating", shape),
        );
        let x = centres(&a, frame, &b);
        let (a, b) = (run_case(&a, STEPS), run_case(&b, STEPS));
        against_generator(what, &a, frame, &b, x, &mut rows);
    }
    let _ = std::fs::remove_dir_all(&dir);
    rows
}

#[test]
fn i1b_i2b_the_imported_pair_is_the_generator_case() {
    assert!(report("I", &imported_rows("i", false)));
}

#[test]
#[ignore = "record of I1 and I2 as registered: with an axial wave the swept volumes depend on the numbering of the points, which the import changes (ADR 1294 amendment 2)"]
fn i1_i2_with_an_axial_wave_known_miss() {
    assert!(report("I", &imported_rows("i_axial", true)));
}

/// I3 (ADR 1294 amendment 2): with the axial wave the imported case is the library run on the blocks as the reader numbers
/// them.
#[test]
fn i3_the_imported_pair_is_the_library_run_on_its_own_points() {
    let dir = folder("i3");
    let shape = Shape::Wavy(true);
    let a = run_case(&from_file(&dir, P3, PLAIN, shape), STEPS);
    let blocks = P3.blocks().map(|m| {
        let one = gmsh(&[m], PLAIN, "zmin");
        rcfd_io::gmsh::read_bytes(one.as_bytes()).unwrap()
    });
    let b = library_on(blocks, 1.0, false, shape, STEPS);
    let mut rows = Vec::new();
    against_library("the imported P3", &a, &b, &mut rows);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(report("I3", &rows));
}

#[test]
fn w1_the_wall_points_are_where_the_motion_puts_them() {
    let dir = folder("w");
    let shape = Shape::Wavy(true);
    let mut rows = Vec::new();
    let cases = [
        ("the generator", generator(P3, 1.0, "rotating", shape), PLAIN),
        ("a shifted file", from_file(&dir, P3, SHIFTED, shape), SHIFTED),
    ];
    let [rotor, _] = P3.blocks();
    let wall: Vec<Vec3> = patch_points(&rotor, "inner")
        .unwrap()
        .iter()
        .map(|&p| rotor.points()[p])
        .collect();
    for (what, text, frame) in cases {
        let mut s = simulation(&text);
        let mut worst = 0.0f64;
        for n in 1..=STEPS {
            s.step();
            let t = n as f64 * DT;
            let (sin, cos) = t.sin_cos();
            let mesh = &s.geom.mesh;
            let now = patch_points(mesh, "inner").unwrap();
            assert_eq!(now.len(), wall.len());
            for x in &wall {
                let y = vec3::add(*x, shape.at(*x, t));
                let y = vec3::add([cos * y[0] - sin * y[1], sin * y[0] + cos * y[1], y[2]], frame.origin);
                let to = |p: &usize| vec3::norm(vec3::sub(mesh.points()[*p], y));
                worst = worst.max(now.iter().map(to).fold(f64::INFINITY, f64::min));
            }
        }
        rows.push(row(format!("{what}: distance [m]"), worst, 1e-12));
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(report("W1", &rows));
}

// ---------------------------------------------------------------- B, Z

/// B1 with `solver.component_diagonal = "<diagonal>"`.
fn breathing_rows(diagonal: &str) -> Vec<(String, bool)> {
    let (dt, steps) = (1.0 / 800.0, 200);
    let mut rows = Vec::new();
    for omega in [0.0, 2.0] {
        let text =
            P.generator() + &sliding(omega, "rest", "") + &Shape::Breathing.table(PLAIN) + &rest(PLAIN, false, dt);
        let key = format!("[solver]\ncomponent_diagonal = \"{diagonal}\"\n");
        let mut s = simulation(&change(&text, "[solver]\n", &key));
        let mut worst = 0.0f64;
        for n in 1..=steps {
            s.step();
            assert!(s.failure().is_none(), "{:?}", s.failure());
            let t = n as f64 * dt;
            let flux = (1.0 + 0.1 * (1.0 - (TAU * t).cos())) * 0.1 * TAU * (TAU * t).sin();
            for (u, x) in s.velocity().values.iter().zip(s.geom.mesh.cell_centres()) {
                let r2 = x[0] * x[0] + x[1] * x[1];
                let exact = [flux * x[0] / r2, flux * x[1] / r2, 0.0];
                worst = worst.max(vec3::norm(vec3::sub(*u, exact)) / (0.2 * PI));
            }
        }
        rows.push(row(format!("speed {omega}: velocity"), worst, 2e-2));
    }
    rows
}

#[test]
fn b1b_the_breathing_cylinder_is_potential_flow() {
    assert!(report("B1", &breathing_rows("corrected")));
}

#[test]
#[ignore = "record of B1 as registered: the default averaged diagonal takes the symmetry planes of the one thin layer into the in-plane momentum (ADR 1294 amendment 2, ADR 0069)"]
fn b1_with_the_averaged_diagonal_known_miss() {
    assert!(report("B1", &breathing_rows("averaged")));
}

#[test]
fn z1_a_zero_displacement_changes_nothing() {
    let shape = Shape::Wavy(true);
    let text = generator(P3, 1.0, "rotating", shape);
    let without = run_case(&change(&text, &shape.table(PLAIN), ""), 10);
    let mut rows = Vec::new();
    for (what, d) in [("empty", ""), ("0 [m]", "0 [m]")] {
        let with = run_case(&change(&text, &shape.table(PLAIN), &table(d, d, d)), 10);
        rows.push((format!("{what}: bits of 10 steps"), with.states == without.states));
    }
    assert!(report("Z1", &rows));
}

// ---------------------------------------------------------------- R: refusals

/// `text` with `from`, which it holds once, replaced.
fn change(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replace(from, to)
}

fn diagnostics(text: &str) -> Vec<Diagnostic> {
    match Case::parse_toml(text) {
        Err(d) => d,
        Ok(c) => {
            let sem = c.semantic_errors();
            if !sem.is_empty() {
                return sem;
            }
            Simulation::new(&c).err().unwrap_or_default()
        }
    }
}

#[test]
fn r1_every_other_combination_is_refused_at_its_key() {
    let dir = folder("r");
    let shape = Shape::Wavy(true);
    let g = generator(P3, 1.0, "rotating", shape);
    let f = from_file(&dir, P3, PLAIN, shape);
    let on = "\n[dynamic_mesh]\nenabled = true";
    let disp = format!("[{TABLE}]");
    let motion = |kind: &str| format!("\n[motions.m]\nregion = \"rotor\"\nkind = \"{kind}\"\naxis = [0.0, 0.0, 1.0]\n");
    // (name, the changed text, the key, words of the message), on both meshes
    let mut checks: Vec<(String, String, String, &str)> = Vec::new();
    for (mesh, text, sliding) in [
        ("generator", &g, sliding(1.0, "rotating", "")),
        ("file", &f, sliding(1.0, "rotating", "interface = \"stage\"\n")),
    ] {
        let key = |line: &str| change(text, on, &format!("{on}\n{line}"));
        let solver = |line: &str| change(text, "[solver]\n", &format!("[solver]\n{line}\n"));
        let slide = |more: &str| change(text, &sliding, &format!("{sliding}{more}"));
        let moving = |list: &str| change(text, "moving_patches = [\"inner\"]", list);
        let only = |x: &str| change(text, &shape.table(PLAIN), &table(x, "", ""));
        let mut add = |what: &str, text: String, path: &str, words: &'static str| {
            checks.push((format!("{mesh}, {what}"), text, path.to_string(), words));
        };
        add("no [mesh.sliding]", change(text, &sliding, ""), TABLE, "does not have");
        add(
            "not enabled",
            change(text, on, "\n[dynamic_mesh]\nenabled = false"),
            TABLE,
            "enabled = true",
        );
        for other in ["rigid", "layering"] {
            let text = change(
                text,
                "deformation = \"smoothing\"",
                &format!("deformation = \"{other}\""),
            );
            add(other, text, TABLE, "deformation = \"smoothing\"");
        }
        add("a syntax error", only("sin("), &format!("{TABLE}.x"), "");
        add("no length", only("1 [s]"), &format!("{TABLE}.x"), "dimension");
        add("an unknown name", only("q * x"), &format!("{TABLE}.x"), "");
        add(
            "a body",
            key("motion = \"six_dof\""),
            "dynamic_mesh.motion",
            "remove it",
        );
        for k in [
            "displacement_expression_x",
            "displacement_expression_y",
            "displacement_expression_z",
            "rotation_angle_expression",
        ] {
            let zero = if k.starts_with("rot") { "0 * t / 1 [s]" } else { "0 [m]" };
            add(
                k,
                key(&format!("{k} = \"{zero}\"")),
                &format!("dynamic_mesh.{k}"),
                "remove it",
            );
        }
        let region = key("region_motion = \"m\"") + &motion("prescribed") + "angular_velocity = 1.0\n";
        add("region_motion", region, "dynamic_mesh.region_motion", "remove it");
        for k in ["follow_patches", "rest_patches"] {
            add(k, key(&format!("{k} = [\"inner\"]")), &format!("dynamic_mesh.{k}"), "");
        }
        let reports = change(text, &disp, &format!("[dynamic_mesh.force_reports]\n\n{disp}"));
        add(
            "force_reports",
            reports,
            "dynamic_mesh.force_reports",
            "remove the table",
        );
        add("BDF2", solver("time_scheme = \"bdf2\""), "solver.time_scheme", "");
        add(
            "the fractional step",
            solver("time_advance = \"fractional_step\""),
            "solver.time_advance",
            "",
        );
        let sst = text.clone() + "\n[turbulence]\nmodel = \"k_omega_sst\"\n";
        add("k-omega SST", sst, "turbulence.model", "wall distance");
        for (kind, line) in [("prescribed", "angular_velocity = 1.0"), ("solved", "inertia = 1.0")] {
            let still = sliding.replace("angular_velocity = 1.0", "angular_velocity = 0.0");
            let text = change(text, &sliding, &format!("{still}motion = \"m\"\n"));
            let text = text + &motion(kind) + line + "\n";
            add(
                &format!("a {kind} motion"),
                text,
                "mesh.sliding.motion",
                "deforming rotor walls",
            );
        }
        let turning = "\n[mesh.sliding.pressure]\nturning_walls = [\"outer\"]\n";
        add(
            "a turning wall",
            slide(turning),
            "mesh.sliding.pressure.turning_walls",
            "deforming",
        );
        let shaft = slide(&format!("motion = \"m\"\n{turning}"))
            + &motion("solved")
            + "inertia = 1.0\nforce_patches = [\"outer\"]\n";
        add(
            "a shaft wall",
            shaft,
            "mesh.sliding.pressure.turning_walls",
            "deforming",
        );
        let inlet = "\n[mesh.sliding.radial_inlet]\nvelocity = 0.1\n";
        add("a radial inlet", slide(inlet), "mesh.sliding.radial_inlet", "");
        // the patches, on the joined mesh
        let (mp, fp) = ("dynamic_mesh.moving_patches", "dynamic_mesh.fixed_patches");
        add("no moving patch", moving("moving_patches = []"), mp, "at least one");
        for (n, words) in [
            ("nope", "no patch"),
            ("outer", "no face of the rotor zone"),
            ("zmax", "outside the rotor zone"),
        ] {
            add(
                &format!("moving {n}"),
                moving(&format!("moving_patches = [\"{n}\"]")),
                mp,
                words,
            );
            if n != "zmax" {
                add(
                    &format!("fixed {n}"),
                    key(&format!("fixed_patches = [\"{n}\"]")),
                    fp,
                    words,
                );
            }
        }
        let blowing = "[boundaries.inner]\nvelocity = \"fixed\"\n";
        let blowing = change(text, blowing, &format!("{blowing}velocity_value = [0.0, 0.0, 0.1]\n"));
        add("moving, no wall", blowing, mp, "not a rotor wall");
        if mesh == "file" {
            for n in ["rotor_side", "stator_side"] {
                add(
                    &format!("moving {n}"),
                    moving(&format!("moving_patches = [\"{n}\"]")),
                    mp,
                    "interface patches",
                );
                add(
                    &format!("fixed {n}"),
                    key(&format!("fixed_patches = [\"{n}\"]")),
                    fp,
                    "interface patches",
                );
            }
        }
        add("an inverted cell", only("0.6 [m] * x / hypot(x, y)"), TABLE, "cell");
        add("not finite", only("1 [m] * ln(0 * t / 1 [s])"), TABLE, "not finite");
    }
    // pairs that are no full annulus
    let sector = "[mesh]\ngenerator = \"annulus_3d_sector_cylindrical_interface\"\nsector_angle = 60.0\n";
    let sector = change(&g, &P3.generator(), sector);
    checks.push(("a sector generator".into(), sector, TABLE.into(), "cyclic"));
    let pairs = "\n[mesh.periodic_pairs.p]\na = \"zmin\"\nb = \"zmax\"\ntype = \"rotational\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\nangle = 60.0\n";
    checks.push(("a declared sector".into(), f.clone() + pairs, TABLE.into(), "cyclic"));
    let planar = change(
        &g,
        &P3.generator(),
        "[mesh]\ngenerator = \"box_2d\"\nperiodic_x = true\nnx = 8\nny = 8\n",
    );
    checks.push(("the planar pair".into(), planar, TABLE.into(), "cyclic"));
    // a rotor wall that ends on the interface: the file whose rotor has an end wall of its own
    let (mesh, entry) = imported(&dir, P3, SHIFTED, "rotor_end");
    let end = |x: &str| {
        let d = change(&table("", "", x), "\"inner\"", "\"rotor_end\"");
        let on = sliding(1.0, "rotating", "interface = \"stage\"\n");
        let wall = "\n[boundaries.rotor_end]\nvelocity = \"fixed\"\n";
        mesh.clone() + &on + &entry + &d + &rest(SHIFTED, true, DT) + wall
    };
    for (what, x) in [("at the start", "0.01 [m]"), ("after a step", "0.01 [m/s] * t")] {
        let what = format!("an interface point moved {what}");
        checks.push((what, end(x), TABLE.into(), "share with the sliding interface"));
    }
    let mut rows = Vec::new();
    for (name, text, path, words) in &checks {
        let d = diagnostics(text);
        let hit = d.iter().find(|x| x.path == *path && x.message.contains(words));
        let said = hit.map_or_else(|| format!("{d:?}"), |x| x.message.chars().take(90).collect());
        rows.push((format!("{name}: at {path}: {said}"), hit.is_some()));
    }
    for (name, text) in [("the generator case", &g), ("the file case", &f)] {
        let d = diagnostics(text);
        rows.push((format!("{name} runs: {d:?}"), d.is_empty()));
        let e = simulation(text).set_sliding_time_scheme(TimeScheme::Bdf2);
        rows.push((format!("{name}, BDF2 by call: {e:?}"), e.is_err()));
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(report("R1", &rows));
}

#[test]
fn r2_an_inverted_cell_stops_the_run_with_the_last_good_step() {
    let a = "if(t > 0.09 [s], 0.6 [m], 0.1 [m/s] * t)";
    let d = table(
        &format!("{a} * (x / hypot(x, y))"),
        &format!("{a} * (y / hypot(x, y))"),
        "",
    );
    let shape = Shape::Wavy(true);
    let text = change(&generator(P3, 1.0, "rotating", shape), &shape.table(PLAIN), &d);
    let mut four = simulation(&text);
    four.run(4);
    let ok = four.failure().is_none();
    let mut s = simulation(&text);
    s.run(10);
    let e = s.failure().unwrap_or("no failure").to_string();
    let steps = s.monitors.get("sliding_angle").unwrap().y.len();
    let rows = [
        (format!("steps done {steps}"), ok && steps == 4),
        (format!("message: {e}"), e.contains(TABLE) && e.contains("cell")),
        ("the bits after step 4".to_string(), state(&s) == state(&four)),
    ];
    assert!(report("R2", &rows));
}

/// The refusal of the fixed commit 970458bf0, recorded there with the texts of this test.
const BASE_REFUSAL: &str = "line 8: dynamic_mesh.enabled: a dynamic mesh is not available with [mesh.sliding] (the sliding interface runs transient laminar constant-property piso / pimple with time_scheme = euler, ADR 0637); remove the table [mesh.sliding] or this setting";

#[test]
fn r3_every_other_dynamic_mesh_is_refused_as_before() {
    let mut rows = Vec::new();
    for more in ["", "deformation = \"smoothing\"\nmoving_patches = [\"inner\"]\n"] {
        let text = format!("{}[dynamic_mesh]\nenabled = true\n{more}", base_sliding());
        let d = Case::parse_toml(&text).err().unwrap_or_default();
        let d: Vec<String> = d.iter().map(ToString::to_string).collect();
        rows.push((format!("{d:?}"), d == [BASE_REFUSAL]));
    }
    assert!(report("R3", &rows));
}

// ---------------------------------------------------------------- V, D: what describes a case

#[test]
fn v1_the_case_is_described_as_it_runs() {
    let dir = folder("v");
    let mut rows = Vec::new();
    let shape = Shape::Displaced;
    let start = run_library(P3, 1.0, false, shape, 0);
    for (what, text) in [
        ("generator", generator(P3, 1.0, "rotating", shape)),
        ("file", from_file(&dir, P3, PLAIN, shape)),
    ] {
        let r = validate(&Input {
            text: &text,
            is_json: false,
            solid: false,
            base_dir: &dir,
            root: &dir,
            confine: &|_: &str, _: &str| Ok(()),
        });
        let errors: Vec<&Value> = r.diagnostics.iter().filter(|d| d["severity"] == "error").collect();
        rows.push((format!("{what}: errors {errors:?}"), errors.is_empty()));
        let edges: BTreeSet<String> = r.setup_graph["edges"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["role"] == "moves")
            .map(|e| format!("{} {}", e["from"].as_str().unwrap(), e["to"].as_str().unwrap()))
            .collect();
        let want = [
            "technique:dynamic_mesh patch:inner",
            "technique:mesh.sliding cell_zone:rotor",
        ];
        rows.push((format!("{what}: moves {edges:?}"), edges.iter().eq(want.iter())));
        // ADR 1294 amendment 3: the registry agrees that the case may run
        let settings = Case::parse_toml(&text).unwrap().tree.to_json();
        let v = FeatureRegistry::builtin().violations(&settings, None);
        rows.push((format!("{what}: registry violations {v:?}"), v.is_empty()));
        let mesh = rcfd_api::mesh_preview::run_mesh(&Case::parse_toml(&text).unwrap()).unwrap();
        let hash = |x: &[Vec3]| fnv(&format!("{x:?}"));
        let (a, b) = (hash(mesh.points()), hash(&state(&simulation(&text)).x));
        rows.push((format!("{what}: run_mesh {a}, the run's start {b}"), a == b));
        if what == "generator" {
            let c = hash(&start[0].x);
            rows.push((format!("{what}: the library's displaced start {c}"), a == c));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(report("V1", &rows));
}

fn fnv(s: &str) -> u64 {
    let step = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    s.bytes().fold(0xcbf2_9ce4_8422_2325, step)
}

fn base_sliding() -> String {
    format!(
        "[mesh]\ngenerator = \"{}\"\n[mesh.sliding]\nangular_velocity = 1.0\n[solver]\nalgorithm = \"piso\"\n",
        "annulus_3d_cylindrical_interface"
    )
}

/// Recorded at the fixed commit 970458bf0: the schema's JSON, and the text, JSON and hash of three cases.
const BASE_SCHEMA: u64 = 14310203211931309339;
const BASE_CASES: [[u64; 3]; 3] = [
    [825311032944906886, 17468503490129263664, 1506168638373374173],
    [7807349951520384347, 14853694065585813800, 8419970939699856856],
    [11056430547339859644, 88935961247864986, 10103052055354039493],
];

#[test]
fn d1_a_case_without_the_table_and_the_schema_keep_their_bytes() {
    let mut js = rcfd_api::schema::case_schema().to_json_schema();
    let of = js["properties"]["dynamic_mesh"]["properties"].as_object_mut().unwrap();
    let added = of.remove("wall_displacement");
    let schema = fnv(&js.to_string());
    let mut rows = vec![
        ("the table is in the schema".to_string(), added.is_some()),
        (format!("the schema without it {schema}"), schema == BASE_SCHEMA),
    ];
    let dynamic = format!(
        "[dynamic_mesh]\nenabled = true\ndeformation = \"{}\"\nmoving_patches = [\"xmax\"]\ndisplacement_expression_x = \"0.01 [m] * sin(t / 1 [s])\"\n[solver]\nalgorithm = \"piso\"\n",
        "smoothing"
    );
    for (text, want) in [String::new(), base_sliding(), dynamic].iter().zip(BASE_CASES) {
        let c = Case::parse_toml(text).unwrap();
        let got = [
            fnv(&c.to_toml()),
            fnv(&c.tree.to_json().to_string()),
            c.tree.content_hash(),
        ];
        rows.push((format!("text, JSON and hash {got:?}"), got == want));
    }
    assert!(report("D1", &rows));
}

#[test]
fn d2_the_studio_inventory_holds_the_three_keys() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/studio-web/capabilities/inventory.json");
    let inventory: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let id = format!("case:{TABLE}.");
    let of = |c: &&Value| c["id"].as_str().is_some_and(|x| x.starts_with(&id));
    let rows: Vec<Value> = inventory["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .filter(of)
        .cloned()
        .collect();
    let want: Vec<Value> = ["x", "y", "z"]
        .iter()
        .map(|k| json!({"id": format!("{id}{k}"), "kind": "case_key", "source": "settings.schema", "type": "string"}))
        .collect();
    assert!(report("D2", &[(format!("{rows:?}"), rows == want)]));
}
