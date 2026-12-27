//! F-1484 (ADR 1612): a plane between a turning passage and a resting room changes the frame.
//!
//! T1, the trap: what a `rotating_frame` zone does today whose edge lies inside the mesh.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input};
use std::path::Path;

/// Inner and outer radius and length of the sector [m], speed of the zone [rad/s].
const R: [f64; 2] = [0.05, 0.1];
const LENGTH: f64 = 0.1;
const OMEGA: f64 = 20.0;

/// The closed empty sector of T1 with every wall at rest in the room; the cells with `z < edge` are solved in the frame.
fn closed_sector(edge: f64) -> String {
    let wall = |patch: &str| {
        format!(
            "[boundaries.{patch}]\nvelocity = \"fixed\"\nvelocity_expression_x = \"if(z < {edge:?} [m], {OMEGA:?} [1/s] * y, 0 [m/s])\"\nvelocity_expression_y = \"if(z < {edge:?} [m], -{OMEGA:?} [1/s] * x, 0 [m/s])\"\n"
        )
    };
    let walls: String = ["inner", "outer", "zmin", "zmax"].map(wall).concat();
    let frame = if edge > 0.0 {
        format!(
            "[sources.frame]\ntype = \"rotating_frame\"\nrotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = {OMEGA:?}\nzone = \"box\"\nbox_min = [-1.0, -1.0, -1.0]\nbox_max = [1.0, 1.0, {edge:?}]\n"
        )
    } else {
        String::new()
    };
    format!(
        "[mesh]\ngenerator = \"annulus_3d_sector\"\nnx = 16\nny = 10\nnz = 20\nr_in = {:?}\nr_out = {:?}\nlz = {LENGTH:?}\nsector_angle = 40.0\n[physics]\nnu = 0.02\nrho = 1.0\n{walls}{frame}[solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nmax_iterations = 1000\ntolerance_u = 1e-10\ntolerance_p = 1e-10\n",
        R[0], R[1]
    )
}

/// The largest speed seen from the room in the cells of the zone and in the others, in parts of `Omega r` at the outer wall.
fn largest_speeds(sim: &Simulation, edge: f64) -> [f64; 2] {
    let mut out = [0.0f64; 2];
    for (x, u) in sim.geom.mesh.cell_centres().iter().zip(&sim.velocity().values) {
        let inside = x[2] < edge;
        let w = if inside { OMEGA } else { 0.0 };
        let v = [u[0] - w * x[1], u[1] + w * x[0], u[2]];
        let k = usize::from(!inside);
        out[k] = out[k].max(v.iter().map(|c| c * c).sum::<f64>().sqrt() / (OMEGA * R[1]));
    }
    out
}

/// T1. It states what the program does at the base; the pull request of F-1484 changes that, so it is a record.
#[test]
#[ignore = "record of ADR 1612 T1: the state before F-1484"]
fn t1_a_zone_that_ends_inside_the_mesh_before_the_key() {
    let mut speeds = Vec::new();
    for (name, edge) in [("room", 0.0), ("frame", 1.0), ("edge", 0.5 * LENGTH)] {
        let text = closed_sector(edge);
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let report = validate(&Input {
            text: &text,
            is_json: false,
            solid: false,
            base_dir: root,
            root,
            confine: &|_, _| Ok(()),
        });
        for d in &report.diagnostics {
            println!("T1 {name} DIAGNOSTIC {d}");
        }
        let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
        let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
        let steps = sim.run(1000);
        let s = largest_speeds(&sim, edge);
        println!(
            "T1 {name}: {} diagnostics, {steps} iterations, largest speed in the zone {:.3e}, outside {:.3e} of Omega r; {:?}",
            report.diagnostics.len(),
            s[0],
            s[1],
            sim.last()
        );
        speeds.push(s);
    }
    println!(
        "T1 the trap is {}",
        if speeds[2][1] > 0.05 { "shown" } else { "not shown" }
    );
    assert!(
        speeds[0][1] < 0.05 && speeds[1][0] < 0.05,
        "a control moves: {speeds:?}"
    );
}
