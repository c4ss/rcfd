//! F-1649, ADR 1730: `solver.linear_upwind_limiter` with a gas of variable density. L1 and L1m (closed drums of very flat
//! tetrahedra), L2 (the closed cylinder of F-1504), L5 (the key), L6 (the warning SV323) and L8 (the message of a divergence).
//! Limits as registered before any code.

use rcfd_api::case::Case;
use rcfd_api::flat_cells::{Steepest, LEVEL};
use rcfd_api::rules::dynamic_setup_diagnostics;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::Vec3;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_mesh::surface::cylinder;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_post::integrals::volume_average;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

const LIMITER: &str = "linear_upwind_limiter = \"barth_jespersen\"";
/// How far the inner points of the drums move, and the seed. Chosen by the mesh alone: 78 to 84 degrees, no cell turned over.
const DRUMS: [(f64, u64); 6] = [
    (1.4e-3, 5),
    (1.4e-3, 6),
    (1.4e-3, 9),
    (1.4e-3, 11),
    (1.5e-3, 5),
    (1.5e-3, 12),
];
/// Steps of a drum.
const DRUM: usize = 40;

/// A mesh file that goes with its run.
struct MeshFile(PathBuf);

impl MeshFile {
    fn new(name: &str, mesh: Mesh) -> Self {
        let path = std::env::temp_dir().join(format!("rcfd-f1649-{}-{name}.rcfdmesh", std::process::id()));
        let file = NativeMesh {
            mesh: Some(mesh),
            ..NativeMesh::default()
        };
        write_file(&path, &file).unwrap();
        MeshFile(path)
    }

    fn text(&self) -> String {
        self.0.display().to_string().replace('\\', "/")
    }
}

impl Drop for MeshFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A closed drum of 2520 tetrahedra, radius and length 0.05 m: 24 faces around, 4 rings, 5 layers of prisms, each cut in
/// three. The inner points are moved by up to `amp` along each axis.
fn drum(amp: f64, seed: u64) -> Mesh {
    const N: usize = 24;
    const RINGS: usize = 4;
    const LAYERS: usize = 5;
    const SIZE: f64 = 0.05;
    let np = 1 + RINGS * N;
    let mut state = seed;
    let mut random = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        2.0 * (state >> 11) as f64 / (1u64 << 53) as f64 - 1.0
    };
    let mut points: Vec<Vec3> = Vec::new();
    for k in 0..=LAYERS {
        let z = SIZE * k as f64 / LAYERS as f64;
        for i in 0..np {
            let (ring, turn) = if i == 0 { (0, 0) } else { (1 + (i - 1) / N, (i - 1) % N) };
            let (s, c) = (2.0 * std::f64::consts::PI * turn as f64 / N as f64).sin_cos();
            let r = SIZE * ring as f64 / RINGS as f64;
            let mut x = [r * c, r * s, z];
            if ring < RINGS && k > 0 && k < LAYERS {
                x = x.map(|v| v + amp * random());
            }
            points.push(x);
        }
    }
    let id = |r: usize, i: usize| if r == 0 { 0 } else { 1 + (r - 1) * N + i % N };
    let mut flat = Vec::new();
    for i in 0..N {
        flat.push([0, id(1, i), id(1, i + 1)]);
        for r in 1..RINGS {
            let (a, b, c, d) = (id(r, i), id(r + 1, i), id(r + 1, i + 1), id(r, i + 1));
            flat.extend([[a, b, c], [a, c, d]]);
        }
    }
    let mut cells = Vec::new();
    let mut count: HashMap<[usize; 3], usize> = HashMap::new();
    for k in 0..LAYERS {
        for tri in &mut flat {
            tri.sort_unstable();
            let [a, b, c] = tri.map(|v| v + k * np);
            for q in [[a, b, c, c + np], [a, b, b + np, c + np], [a, a + np, b + np, c + np]] {
                let faces = [[0, 1, 2], [0, 1, 3], [1, 2, 3], [0, 2, 3]].map(|f| f.map(|i| q[i]));
                for f in faces {
                    *count.entry(f).or_default() += 1;
                }
                cells.push(faces.iter().map(|f| f.to_vec()).collect::<Vec<_>>());
            }
        }
    }
    let mut sides: Vec<[usize; 3]> = count.iter().filter(|(_, n)| **n == 1).map(|(f, _)| *f).collect();
    sides.sort_unstable();
    let last = np * LAYERS;
    let patch = |f: &[usize; 3]| {
        if f.iter().all(|&v| v < np) {
            1
        } else if f.iter().all(|&v| v >= last) {
            2
        } else {
            0
        }
    };
    let boundary = ["side", "bottom", "top"]
        .iter()
        .enumerate()
        .map(|(i, name)| BoundarySpec {
            name: (*name).into(),
            kind: PatchKind::Wall,
            faces: sides.iter().filter(|f| patch(f) == i).map(|f| f.to_vec()).collect(),
        });
    Mesh::from_cell_faces(points, &cells, &boundary.collect::<Vec<_>>()).unwrap()
}

/// Gas that starts with one velocity in a closed drum with frictionless walls. `solver` adds lines to its table.
fn drum_text(file: &MeshFile, mode: &str, viscosity: f64, solver: &str) -> String {
    format!(
        r#"
[mesh]
source = "file"
file = "{}"
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = 1.4
viscosity = {viscosity}
mode = "{mode}"
reference_pressure = 1e5
inner_iterations = 200
inner_tolerance = 1e-9
[energy]
enabled = true
relax = 1.0
[initial]
temperature = 300.0
pressure = 1e5
velocity = [10.0, 3.0, 5.0]
[boundaries.side]
velocity = "symmetry"
[boundaries.bottom]
velocity = "symmetry"
[boundaries.top]
velocity = "symmetry"
[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = 1.5625e-4
end_time = {end}
alpha_u = 0.9
alpha_p = 1.0
momentum_rel_tol = 1e-10
momentum_max_iter = 2000
pressure_rel_tol = 1e-10
pressure_max_iter = 20000
{solver}
[reports.mass]
type = "volume_integral"
field = "rho"
"#,
        file.text(),
        end = 1.5625e-4 * DRUM as f64,
    )
}

fn simulation(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

fn mass(sim: &Simulation) -> f64 {
    let (_, value) = sim.report_values().into_iter().find(|(n, _)| n == "mass").unwrap();
    value.unwrap().value
}

/// Steps until the end, whether every field is finite there, and the reason of the end.
fn finish(sim: &mut Simulation) -> (usize, bool, String) {
    let n = sim.run(DRUM + 1);
    let finite = ["T", "rho", "p_abs"]
        .iter()
        .all(|f| sim.field(f).unwrap().iter().all(|v| v.is_finite()));
    (n, finite, sim.stop_reason().unwrap_or_default().to_string())
}

fn flat_drums(mode: &str) {
    let mut ended = 0;
    for (amp, seed) in DRUMS {
        let mesh = drum(amp, seed);
        let angle = Steepest::of(&mesh).unwrap().angle;
        let file = MeshFile::new(&format!("{mode}-{amp}-{seed}"), mesh);
        let mut plain = simulation(&drum_text(&file, mode, 1.8e-5, ""));
        let (n, finite, reason) = finish(&mut plain);
        let mut sim = simulation(&drum_text(&file, mode, 1.8e-5, LIMITER));
        let start = mass(&sim);
        let (limited, whole, why) = finish(&mut sim);
        let change = (mass(&sim) / start - 1.0).abs();
        println!("{mode}, drum {seed}, {angle:.1} degrees: {n} steps, limited {limited}, mass {change:.1e}; {reason}");
        assert!(limited == DRUM && whole, "{mode}, drum {seed}: {limited} steps, {why}");
        assert!(change <= 1e-9, "{mode}, drum {seed}: mass {change:e}");
        if n < DRUM || !finite {
            ended += 1;
            assert!(angle >= LEVEL, "a run ended below the level: {angle}");
        }
    }
    assert!(
        ended >= 1,
        "{mode}: no drum needs the limiter, so the check shows nothing"
    );
}

#[test]
fn l1_flat_drums_run_with_the_limiter_compressible() {
    flat_drums("compressible");
}

#[test]
fn l1_flat_drums_run_with_the_limiter_low_mach() {
    flat_drums("low_mach");
}

/// L2: C1 to C3 of ADR 1663 (`vd_moving_mesh_f1504.rs`), the same case with the limited default in place of `upwind`.
fn squeeze(mode: &str) {
    const LENGTH: f64 = 0.1;
    const STROKE: f64 = 0.04;
    const STEPS: usize = 100;
    let mut surface = cylinder(0.05, LENGTH, 16, 5);
    for (tri, tag) in surface.tris.iter().zip(surface.tags.iter_mut()) {
        let at = |z: f64| tri.iter().all(|&q| (surface.points[q][2] - z).abs() < 1e-12);
        *tag = u32::from(at(-0.5 * LENGTH)) + 2 * u32::from(at(0.5 * LENGTH));
    }
    let options = TetOptions {
        size: Some(0.02),
        ..TetOptions::default()
    };
    let names = BTreeMap::from([(0, "side".into()), (1, "bottom".into()), (2, "top".into())]);
    let mesh = tetrahedralize(&surface, &options).unwrap().to_mesh(&names).unwrap();
    let cells = mesh.n_cells();
    let file = MeshFile::new(&format!("squeeze-{mode}"), mesh);
    let text = format!(
        r#"
[mesh]
source = "file"
file = "{}"
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = 1.4
mode = "{mode}"
reference_pressure = 1e5
inner_iterations = 100
inner_tolerance = 1e-9
[energy]
enabled = true
relax = 1.0
[initial]
temperature = 300.0
pressure = 1e5
[boundaries.side]
velocity = "symmetry"
[boundaries.bottom]
velocity = "fixed"
[boundaries.top]
velocity = "fixed"
[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = {dt}
end_time = 0.1
alpha_u = 0.9
alpha_p = 1.0
{LIMITER}
momentum_rel_tol = 1e-8
momentum_max_iter = 2000
pressure_rel_tol = 1e-8
pressure_max_iter = 20000
[dynamic_mesh]
enabled = true
deformation = "smoothing"
moving_patches = ["top"]
fixed_patches = ["bottom"]
displacement_expression_z = "-{half} [m] * (1 - cos(2 * 3.141592653589793 * t / 0.1 [s]))"
[reports.mass]
type = "volume_integral"
field = "rho"
"#,
        file.text(),
        dt = 0.1 / STEPS as f64,
        half = 0.5 * STROKE,
    );
    let mut sim = simulation(&text);
    let pressure = |sim: &Simulation| volume_average(&sim.geom, &sim.field("p_abs").unwrap());
    let (p0, mut before) = (pressure(&sim), mass(&sim));
    let (mut worst, mut drift, mut peak) = (0.0f64, 0.0f64, 0.0);
    let mut n = 0;
    while !sim.is_done() {
        sim.step();
        n += 1;
        assert_eq!(sim.failure(), None, "step {n}");
        let t = n as f64 / STEPS as f64;
        let volume = 1.0 - 0.5 * STROKE / LENGTH * (1.0 - (2.0 * std::f64::consts::PI * t).cos());
        let ratio = pressure(&sim) / p0;
        worst = worst.max((ratio * volume.powf(1.4) - 1.0).abs());
        let m = mass(&sim);
        drift = drift.max((m / before - 1.0).abs());
        before = m;
        if n == STEPS / 2 {
            peak = ratio;
        }
    }
    let full = (1.0 - STROKE / LENGTH).powf(-1.4);
    println!("L2 {mode}, {cells} cells, {n} steps: C1 {worst:.3e}, C2 {drift:.2e}, C3 {peak:.4} for {full:.4}");
    assert_eq!(n, STEPS, "{:?}", sim.stop_reason());
    assert!(worst <= 0.02, "{mode}: C1 {worst:e}");
    assert!(drift <= 1e-12, "{mode}: C2 {drift:e}");
    assert!((peak / full - 1.0).abs() <= 0.02, "{mode}: C3 {peak}");
}

#[test]
fn l2_the_closed_cylinder_with_the_limiter_compressible() {
    squeeze("compressible");
}

#[test]
fn l2_the_closed_cylinder_with_the_limiter_low_mach() {
    squeeze("low_mach");
}

/// L5 and L6: the key, and the warning SV323.
#[test]
fn l5_l6_the_key_and_the_warning() {
    let file = MeshFile::new("key", drum(1.4e-3, 6));
    let built = |solver: &str| {
        Case::parse_toml(&drum_text(&file, "compressible", 1.8e-5, solver)).and_then(|c| Simulation::new(&c))
    };
    let warned = |sim: &Simulation| {
        let list = dynamic_setup_diagnostics(sim);
        list.into_iter().filter(|d| d.id == "SV323").collect::<Vec<_>>()
    };
    let list = warned(&built("").unwrap());
    assert_eq!(list.len(), 1);
    println!("{}", list[0].message);
    assert_eq!(list[0].path, "solver.linear_upwind_limiter");
    for part in ["barth_jespersen", "tvd_minmod", "upwind", "degrees"] {
        assert!(list[0].message.contains(part), "{part}");
    }
    for silent in [LIMITER, "convection = \"upwind\"", "convection = \"tvd_minmod\""] {
        assert!(warned(&built(silent).unwrap()).is_empty(), "{silent}");
    }
    let steady = drum_text(&file, "compressible", 1.8e-5, LIMITER)
        .replace("algorithm = \"pimple\"", "algorithm = \"simplec\"")
        .replace("inner_iterations = 200\ninner_tolerance = 1e-9\n", "");
    let _ = simulation(&steady);
    for scheme in ["upwind", "tvd_minmod"] {
        let Err(e) = built(&format!("{LIMITER}\nconvection = \"{scheme}\"")) else {
            panic!("the limiter is taken with {scheme}");
        };
        assert!(
            e.iter().any(|d| d.path == "solver.linear_upwind_limiter"),
            "{scheme}: {e:?}"
        );
    }
    // constant density on the same mesh, and a gas on hexahedra
    let still = "velocity = \"symmetry\"";
    let constant = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{}\"\n[boundaries.side]\n{still}\n[boundaries.bottom]\n{still}\n[boundaries.top]\n{still}\n",
        file.text()
    );
    assert!(warned(&simulation(&constant)).is_empty());
    let hexahedra = rcfd_mesh::gen::box_mesh([4; 3], [0.05; 3], [rcfd_mesh::gen::Grading::Uniform; 3]).unwrap();
    let sides: String = hexahedra
        .patches()
        .iter()
        .map(|p| format!("[boundaries.{}]\n{still}\n", p.name))
        .collect();
    let square = MeshFile::new("hexahedra", hexahedra);
    let text = drum_text(&square, "compressible", 1.8e-5, "");
    let (head, rest) = text.split_once("[boundaries.side]").unwrap();
    let tail = rest.split_once("[solver]").unwrap().1;
    assert!(warned(&simulation(&format!("{head}{sides}[solver]{tail}"))).is_empty());
}

/// L8: what a divergence says, with the default scheme on flat cells and with `upwind`, which `control` makes diverge.
fn messages(control: impl Fn(&MeshFile) -> String) {
    const OLD: &str = "lower solver.dt or the relaxation factors";
    let mut seen = [0, 0];
    for (n, (amp, seed)) in DRUMS.into_iter().enumerate() {
        let file = MeshFile::new(&format!("message-{n}"), drum(amp, seed));
        for (i, text) in [drum_text(&file, "compressible", 1.8e-5, ""), control(&file)]
            .iter()
            .enumerate()
        {
            let mut sim = simulation(text);
            let (_, _, reason) = finish(&mut sim);
            println!("drum {seed}, {i}: {reason}");
            if !reason.contains("diverged") {
                continue;
            }
            seen[i] += 1;
            assert_eq!(reason.contains(OLD), i == 1, "{reason}");
            for part in ["linear_upwind_limiter", "tvd_minmod", "\"upwind\""] {
                assert_eq!(reason.contains(part), i == 0, "{part}: {reason}");
            }
        }
    }
    assert!(
        seen[0] > 0 && seen[1] > 0,
        "a kind of divergence did not happen: {seen:?}"
    );
}

#[test]
fn l8_the_message_names_the_scheme_where_it_is_the_cause() {
    messages(|file| {
        drum_text(file, "compressible", 1.8e-5, "convection = \"upwind\"")
            .replace("velocity = [10.0, 3.0, 5.0]", "velocity = [600.0, 180.0, 300.0]")
    });
}

#[test]
#[ignore = "record of the first control (ADR 1730 amendment 1): no drum ends early with upwind at 0.018 Pa s"]
fn l8_viscous_control_known_miss() {
    messages(|file| drum_text(file, "compressible", 0.018, "convection = \"upwind\""));
}
