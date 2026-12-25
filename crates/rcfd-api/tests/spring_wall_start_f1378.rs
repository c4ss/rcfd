//! F-1378 (ADR 1469): the start of the mass-spring-damper wall of a case on a mesh that already moves at its first step. S the
//! turning vessel of ADR 1452 (row S) from a case file, against the library with and without the start velocity, J a mesh
//! that stands beside its place at the start. Units: density, sound speed and `rho c` of the gas at rest are 1. Limits are
//! the registered ones of ADR 1469.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::compressible::{CompSettings, CompressibleSolver, Gas, Prim};
use rcfd_fv::compressible_bc::{MsdWall, MsdWallFrame};
use rcfd_fv::FvGeometry;
use rcfd_mesh::motion::moved_mesh;
use std::f64::consts::PI;
use std::path::PathBuf;
use std::sync::Arc;

const P0: f64 = 1.0 / 1.4;

fn from_file(name: &str, text: &str) -> Case {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1378_{name}"));
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("case.toml");
    std::fs::write(&f, text).unwrap();
    Case::load(&f).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn start(name: &str, text: &str) -> Simulation {
    Simulation::new(&from_file(name, text)).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn step(name: &str, s: &mut Simulation) {
    s.step();
    if let Some(r) = s.stop_reason() {
        assert!(!r.contains("failed"), "{name}: {r}");
    }
}

/// The rate of the vessel, half its length, and the displacement that the centrifugal force alone gives.
const W: f64 = 0.5;
const A: f64 = 0.5;
const SCALE: f64 = 0.125;

/// The gas in solid rotation about the centre of the vessel.
fn gas(x: [f64; 3]) -> Prim {
    let (x, y) = (x[0] - A, x[1] - 0.25);
    let c2 = 1.0 + 0.2 * W * W * (x * x + y * y);
    Prim {
        rho: c2.powf(2.5),
        u: [-W * y, W * x, 0.0],
        p: P0 * c2.powf(3.5),
    }
}

/// `xi` of every plate.
fn plates(s: &CompressibleSolver) -> Vec<f64> {
    ["xmin", "xmax"]
        .iter()
        .flat_map(|p| s.msd_wall_state(p).unwrap())
        .map(|q| q[0])
        .collect()
}

/// S, S0 and S1.
#[test]
fn s_turning_vessel_from_a_case_file() {
    let (nx, ny) = (80, 40);
    let mean = (0..ny)
        .map(|j| gas([0.0, (j as f64 + 0.5) * 0.5 / ny as f64, 0.0]).p)
        .sum::<f64>()
        / ny as f64;
    let wall = MsdWall {
        p: mean + 20.0 * W * W * A,
        r: 1.0,
        m: 20.0,
        k: 25.0,
    };
    let bc = format!(
        "compressible_bc = \"mass_spring_damper\"\npressure_value = {:?}\nwall_damping = 1.0\nwall_mass = 20.0\nwall_stiffness = 25.0\nwall_frame = \"mesh\"\n",
        wall.p
    );
    let text = format!(
        r#"
[mesh]
generator = "box_2d"
nx = {nx}
ny = {ny}
lx = 1.0
ly = 0.5
[solver]
algorithm = "compressible"
end_time = 8.0
[compressible.initial]
mode = "expression"
density_expression = "1 [kg/m^3] * pow(ratio, 2.5)"
pressure_expression = "0.7142857142857143 [Pa] * pow(ratio, 3.5)"
velocity_expression_x = "-0.5 [1/s] * (y - 0.25 [m])"
velocity_expression_y = "0.5 [1/s] * (x - 0.5 [m])"
[compressible.initial.left]
density = 1.0
pressure = 0.7142857142857143
[expressions.ratio]
definition = "1 + 0.05 * (pow(x - 0.5 [m], 2) + pow(y - 0.25 [m], 2)) / 1 [m^2]"
[boundaries.xmin]
{bc}
[boundaries.xmax]
{bc}
[dynamic_mesh]
enabled = true
deformation = "rigid"
rotation_angle_expression = "0.5 * t / 1 [s]"
rotation_origin = [0.5, 0.25, 0.0]
"#
    );
    let mut s = start("S", &text);
    let mesh = s.geom.mesh.clone();
    let mut by_hand = [true, false].map(|given| {
        let g = FvGeometry::new(mesh.clone()).unwrap();
        let mut h = CompressibleSolver::new(g, Gas { gamma: 1.4 }, CompSettings::default(), gas).unwrap();
        for p in ["xmin", "xmax"] {
            h.set_msd_wall(p, Some(wall)).unwrap();
        }
        h.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
        if given {
            let w: Vec<[f64; 3]> = mesh.face_centres()[h.geom.n_internal..]
                .iter()
                .map(|x| [-W * (x[1] - 0.25), W * (x[0] - A), 0.0])
                .collect();
            h.set_msd_start_velocity(&w).unwrap();
        }
        h
    });
    while !s.is_done() {
        step("S", &mut s);
        for h in &mut by_hand {
            let t = s.solver_time();
            let (sin, cos) = (W * t).sin_cos();
            let points = mesh
                .points()
                .iter()
                .map(|p| {
                    let (x, y) = (p[0] - A, p[1] - 0.25);
                    [A + cos * x - sin * y, 0.25 + sin * x + cos * y, p[2]]
                })
                .collect();
            let g = FvGeometry::new(Arc::new(moved_mesh(&mesh, points).unwrap())).unwrap();
            let dt = t - h.time;
            h.step_ale(g, dt).unwrap();
        }
    }
    let case = plates(s.compressible_solver().unwrap());
    let [exact, without] = by_hand.map(|h| plates(&h));
    let mean = |x: &[f64]| x.iter().sum::<f64>() / x.len() as f64 / SCALE;
    let apart = case
        .iter()
        .zip(&exact)
        .map(|(a, b)| (a - b).abs() / SCALE)
        .fold(0.0, f64::max);
    let single = case.iter().fold(0.0f64, |m, x| m.max(x.abs())) / SCALE;
    println!(
        "S: mean displacement {:+.3e} (<= 1e-4), single plates up to {single:.3e}, t = {:.3}",
        mean(&case),
        s.solver_time()
    );
    println!("S1: against the exact start {apart:.3e} (<= 1e-6)");
    println!("S0: without the start velocity {:+.3e} (>= 3e-4)", mean(&without));
    assert!(mean(&case).abs() <= 1e-4, "S {}", mean(&case));
    assert!(apart <= 1e-6, "S1 {apart}");
    assert!(mean(&without).abs() >= 3e-4, "S0 {}", mean(&without));
}

/// J: a mesh whose displacement is not zero at the start takes its plates with it.
#[test]
fn j_displaced_start_takes_the_plates_with_it() {
    const D: f64 = 1e-5;
    let text = format!(
        r#"
[mesh]
generator = "box_2d"
nx = 40
ny = 1
lx = 1.0
ly = 0.025
[solver]
algorithm = "compressible"
end_time = 1.0
[compressible.initial.left]
density = 1.0
pressure = 0.7142857142857143
[boundaries.xmax]
compressible_bc = "mass_spring_damper"
pressure_value = 0.7142857142857143
wall_damping = 0.5
wall_mass = {:?}
wall_stiffness = {:?}
wall_frame = "mesh"
[dynamic_mesh]
enabled = true
deformation = "rigid"
displacement_expression_x = "1e-5 [m]"
"#,
        1.0 / PI,
        16.0 * PI
    );
    let mut s = start("J", &text);
    let x0 = s.geom.mesh.cell_centres()[0][0];
    step("J", &mut s);
    let h = s.compressible_solver().unwrap();
    let moved = h.geom.mesh.cell_centres()[0][0] - x0;
    let xi = h.msd_wall_state("xmax").unwrap()[0][0].abs() / D;
    println!("J: the mesh moved by {moved:.3e}, the plate against its face by {xi:.3e} of it (<= 5e-2)");
    assert!((moved - D).abs() <= 1e-12);
    assert!(xi <= 5e-2, "J {xi}");
}
