//! F-1748 (ADR 1804): a run whose time stands still, or whose step has collapsed, ends with a message. S1, S2 and S5; S3 and
//! S4 are beside the watch in `time_watch.rs`.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use rcfd_api::time_watch::TIME_STEP_COLLAPSED;
use std::sync::Mutex;

/// A closed box of 10 layers with a gas; the end `xmax` comes in by `way` and takes the layers away.
fn piston(way: &str) -> (RunOutcome, usize) {
    let text = format!(
        "[mesh]\ngenerator = \"box_3d\"\nnx = 10\nny = 1\nnz = 1\nlx = 1.0\nly = 0.1\nlz = 0.1\n\
         [solver]\nalgorithm = \"compressible\"\nend_time = 1.2\n\
         [compressible]\nflux = \"hllc\"\nreconstruction = \"first_order\"\nrk_order = 1\ncfl = 0.4\ngamma = 1.4\n\
         [compressible.initial.left]\ndensity = 1.4\npressure = 1.0\n\
         [dynamic_mesh]\nenabled = true\ndeformation = \"layering\"\nmoving_patches = [\"xmax\"]\n\
         displacement_expression_x = \"{way}\"\n"
    );
    let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}")));
    let opts = RunOptions {
        max_steps: Some(5000),
        ..Default::default()
    };
    let mut warnings = 0;
    let out = runctl::drive(&sim, &opts, &|| false, &mut |e| {
        warnings += usize::from(e["event"] == "warning")
    });
    println!(
        "{} {} {:?} after {} steps at {}: {}",
        out.state, out.exit_code, out.end_kind, out.iterations, out.time, out.reason
    );
    (out, warnings)
}

fn collapsed(way: &str, parts: &[&str]) {
    let (out, _) = piston(way);
    let end = (out.state, out.exit_code, out.end_kind);
    assert_eq!(end, ("failed", 1, Some(TIME_STEP_COLLAPSED)), "{}", out.reason);
    let always = [
        "step ",
        " at t = ",
        " s before solver.end_time",
        "the smallest cell of the mesh is cell ",
        " at (",
    ];
    for part in always.iter().chain(parts) {
        assert!(out.reason.contains(part), "'{part}' is not in: {}", out.reason);
    }
}

#[test]
fn s1_a_piston_that_reaches_the_last_layer_ends_the_run() {
    collapsed("-1.0 [m/s] * t", &["the time no longer advances"]);
}

#[test]
fn s2_a_step_that_stays_too_short_ends_the_run() {
    collapsed(
        "-min(1.0 [m/s] * t, 0.89999999999 [m])",
        &["too short to reach the end"],
    );
}

#[test]
fn s5_a_piston_that_stops_half_way_finishes() {
    let (out, warnings) = piston("-min(1.0 [m/s] * t, 0.5 [m])");
    let end = (out.state, out.exit_code, out.end_kind);
    assert_eq!((end, warnings), (("finished", 0, None), 0), "{}", out.reason);
}
