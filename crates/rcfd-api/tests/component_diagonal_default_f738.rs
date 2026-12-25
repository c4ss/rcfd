//! F-738, ADR 1386: `solver.component_diagonal` is `corrected` when a case does not write it. The half channel and the packed bed
//! without the key, and the combinations that worked without the key before: the consistent correctors (also on periodic patches
//! and on a moving mesh) and the adapted mesh. Limits as registered in ADR 1386.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use serde_json::json;

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}"))
}

/// H without the key: u_i = f (h y_i - y_i^2/2)/nu + f dy^2/(8 nu) (ADR 0074, part A).
#[test]
fn h_half_channel_without_the_key() {
    let c = case(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 10\nlx = 1.0\nly = 1.0\nperiodic_x = true\n[physics]\nnu = 0.1\nrho = 1.0\nbody_force = [1.0, 0.0, 0.0]\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"symmetry\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 200000\ntolerance_u = 1e-14\ntolerance_p = 1e-14\n",
    );
    assert_eq!(c.get("solver.component_diagonal").unwrap(), json!("corrected"));
    let mut sim = Simulation::new(&c).unwrap();
    sim.run(200_000);
    let ux = sim.field("ux").unwrap();
    let cells = sim.geom.mesh.cell_centres().iter().zip(&ux);
    let e = cells
        .map(|(c, u)| (u - (c[1] - 0.5 * c[1] * c[1]) / 0.1 - 0.0125).abs())
        .fold(0.0, f64::max)
        / 5.0;
    println!("H without the key: velocity {e:e} (<= 1e-6)");
    assert!(e <= 1e-6, "H: {e:e}");
}

const TRANSIENT: &str = "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0\n@PERIODIC@[physics]\nnu = 0.1\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n[boundaries.ymin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.ymax]\nvelocity = \"symmetry\"\n@SIDES@[solver]\nalgorithm = \"piso\"\nn_correctors = 2\ndt = 0.05\nend_time = 2.0\n[solver.consistent_correctors]\nenabled = true\n";

/// The plug beside a symmetry plane with the consistent correctors, on periodic patches: built, and exact.
#[test]
fn consistent_correctors_without_the_key_keep_the_plug() {
    let text = TRANSIENT
        .replace("@PERIODIC@", "periodic_x = true\n")
        .replace("@SIDES@", "");
    let mut sim = Simulation::new(&case(&text)).unwrap_or_else(|d| panic!("{d:?}"));
    sim.run(40);
    let e = sim
        .field("ux")
        .unwrap()
        .iter()
        .map(|u| (u - 1.0).abs())
        .fold(0.0, f64::max);
    println!("consistent correctors, periodic: {e:e} (<= 1e-10)");
    assert!(!sim.diverged() && e <= 1e-10, "{e:e}");
}

/// A piston with a symmetry plane and the consistent correctors on a deforming mesh: built and run without the key.
#[test]
fn consistent_correctors_on_a_moving_mesh_without_the_key() {
    let sides = "[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[dynamic_mesh]\nenabled = true\nmoving_patches = [\"xmin\"]\ndeformation = \"smoothing\"\ndisplacement_expression_x = \"0.1 [m/s^2] * t^2\"\nfixed_patches = [\"xmax\"]\n";
    let text = TRANSIENT.replace("@PERIODIC@", "").replace("@SIDES@", sides);
    let mut sim = Simulation::new(&case(&text)).unwrap_or_else(|d| panic!("{d:?}"));
    let n = sim.run(20);
    println!(
        "consistent correctors, moving mesh: {n} steps, diverged {}",
        sim.diverged()
    );
    assert!(n == 20 && !sim.diverged());
}

/// An adapted case without the key builds, and its last solve is the solution the key gives on the same mesh.
#[test]
fn an_adapted_case_without_the_key_runs_corrected() {
    let text = "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0\n[mesh.adapt]\ncycles = 1\n[physics]\nnu = 0.05\n[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"symmetry\"\n[solver]\nalgorithm = \"simplec\"\nmax_iterations = 400\n";
    let run = |d: Option<&str>| {
        let mut c = case(text);
        if let Some(d) = d {
            c.set("solver.component_diagonal", json!(d)).unwrap();
        }
        let mut sim = Simulation::new(&c).unwrap_or_else(|d| panic!("{d:?}"));
        sim.run(100_000);
        sim.field("ux").unwrap()
    };
    let (none, cor, avg) = (run(None), run(Some("corrected")), run(Some("averaged")));
    println!(
        "adapted: {} cells, as corrected {}, as averaged {}",
        none.len(),
        none == cor,
        none == avg
    );
    assert!(none == cor && none != avg);
}
