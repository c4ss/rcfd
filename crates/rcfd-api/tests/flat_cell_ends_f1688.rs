//! F-1688 (ADR 1772): a compressible run whose stretched mesh has a cell pressed flat ends with a message, instead of going on for
//! ever with steps that shrink with the cell.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

/// A duct whose end wall would reach the other end at 2 s.
fn plate(end: f64) -> Simulation {
    let text = format!(
        "[mesh]\ngenerator = \"box_3d\"\nnx = 4\nny = 2\nnz = 2\nlx = 1.0\nly = 0.2\nlz = 0.2\n\
         [solver]\nalgorithm = \"compressible\"\nend_time = {end}\n\
         [compressible]\nflux = \"hllc\"\nreconstruction = \"first_order\"\nrk_order = 1\ncfl = 0.4\ngamma = 1.4\n\
         [compressible.initial.left]\ndensity = 1.4\npressure = 1.0\n\
         [dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"xmax\"]\n\
         displacement_expression_x = \"-0.5 [m/s] * t\"\nfixed_patches = [\"xmin\"]\n"
    );
    let case = Case::parse_toml(&text).unwrap_or_else(|d| panic!("{d:#?}"));
    let errs = case.semantic_errors();
    assert!(errs.is_empty(), "{errs:#?}");
    Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}"))
}

/// Steps until the run ends, at most 5000, and the time then.
fn go(s: &mut Simulation) -> (usize, f64) {
    for n in 1..=5000 {
        let step = s.step();
        if step.done || s.failure().is_some() {
            return (n, step.time);
        }
    }
    panic!("E1: 5000 steps and no end")
}

#[test]
fn e1_a_cell_pressed_flat_ends_the_run_with_a_message() {
    let mut s = plate(3.0);
    let (steps, time) = go(&mut s);
    let why = s.failure().expect("E1: the run ends with a message").to_string();
    println!("E1: {steps} steps to {time:.4} s: {why}");
    for part in [
        "dynamic_mesh: step",
        "cell ",
        "next to the moving wall 'xmax'",
        "of its first size",
    ] {
        assert!(why.contains(part), "E1: '{part}' in {why}");
    }
    assert!(
        s.worst_cell().is_none(),
        "E1: a run of one motion records no worst cell"
    );
}

#[test]
fn e2_a_run_that_stays_clear_of_it_goes_to_its_end() {
    let mut s = plate(1.8);
    let (_, time) = go(&mut s);
    assert!(s.failure().is_none(), "{:?}", s.failure());
    assert!((time - 1.8).abs() <= 1e-9, "E2: {time}");
    let said = s.take_runtime_warnings();
    assert!(said.iter().all(|w| w["kind"] != "displacement_unsettled"), "{said:?}");
}
