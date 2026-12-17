//! F-1130, ADR 1097 (rows V3, V4 and the heavy record of A1 and A2): the coupled engine at the fixed point of the
//! segregated default, reached through `Simulation::set_coupled_segregated_fixed_point`.
//!
//! The cases, the caps and the limits are those registered in
//! docs/adr/1097-f1130-registration-coupled-steady-solve-at-the-segregated-fixed-point.md before this file was written.
//! Measured values are printed (`--nocapture`).

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use serde_json::json;
use std::path::{Path, PathBuf};

const C1: &str = "example-projects/quick-start/cases/cavity-re100.toml";
const C2: &str = "bench/speed/c2_cavity128_simple.toml";
const C4: &str = "example-projects/wind-tunnel/cases/step-re400.toml";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The case of `rel`, with `algorithm = "<alg>"` replaced by `"coupled"` when `coupled`.
fn case_of(rel: &str, alg: &str, coupled: bool) -> Case {
    let path = root().join(rel);
    let mut text = std::fs::read_to_string(&path).unwrap();
    if coupled {
        let key = format!("algorithm = \"{alg}\"");
        assert!(text.contains(&key), "{rel} has {key}");
        text = text.replace(&key, "algorithm = \"coupled\"");
    }
    Case::parse_toml_in(&text, path.parent().unwrap()).unwrap_or_else(|d| panic!("{rel} does not parse: {d:?}"))
}

struct Run {
    steps: usize,
    converged: bool,
    res: (f64, f64),
    secs: f64,
    fields: [Vec<f64>; 3],
}

/// Run to the residual targets 1e-8: the default with the cap 20000, the coupled opt-in with the cap 500.
fn run_to_1e8(rel: &str, alg: &str, coupled: bool) -> Run {
    let mut case = case_of(rel, alg, coupled);
    let cap = if coupled { 500 } else { 20000 };
    case.tree.set("solver.tolerance_u", json!(1e-8)).unwrap();
    case.tree.set("solver.tolerance_p", json!(1e-8)).unwrap();
    case.tree.set("solver.max_iterations", json!(cap)).unwrap();
    let mut sim = Simulation::new(&case).unwrap_or_else(|d| panic!("{rel} does not build: {d:?}"));
    if coupled {
        assert!(
            sim.set_coupled_segregated_fixed_point(alg == "simplec"),
            "the opt-in applies to {rel}"
        );
    }
    let t0 = std::time::Instant::now();
    let (mut steps, mut converged, mut res) = (0, false, (f64::NAN, f64::NAN));
    while steps < cap {
        let s = sim.step();
        steps += 1;
        converged = s.converged;
        res = (s.res_u, s.res_p);
        if s.done {
            break;
        }
    }
    let run = Run {
        steps,
        converged,
        res,
        secs: t0.elapsed().as_secs_f64(),
        fields: ["ux", "uy", "p"].map(|f| sim.field(f).unwrap()),
    };
    eprintln!(
        "  {rel} {}: {} steps, converged {}, res_u {:e}, res_p {:e}, {:.1} s wall (all threads, not a timing)",
        if coupled { "coupled" } else { "default" },
        run.steps,
        run.converged,
        run.res.0,
        run.res.1,
        run.secs
    );
    run
}

/// The measure `m(a, b)` of ADR 1097: the largest relative maximum difference over `ux`, `uy` and `p - mean(p)`.
fn measure(a: &Run, b: &Run) -> f64 {
    let rel = |x: &[f64], y: &[f64]| {
        let num = x.iter().zip(y).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max);
        num / y.iter().map(|q| q.abs()).fold(0.0, f64::max)
    };
    let centred = |p: &[f64]| {
        let mean = p.iter().sum::<f64>() / p.len() as f64;
        p.iter().map(|x| x - mean).collect::<Vec<f64>>()
    };
    rel(&a.fields[0], &b.fields[0])
        .max(rel(&a.fields[1], &b.fields[1]))
        .max(rel(&centred(&a.fields[2]), &centred(&b.fields[2])))
}

/// Both runs of one case and the list of its rows that are not met.
fn compare(rel: &str, alg: &str) -> Vec<String> {
    let default = run_to_1e8(rel, alg, false);
    let coupled = run_to_1e8(rel, alg, true);
    let m = measure(&coupled, &default);
    eprintln!("  {rel}: m(coupled, default) = {m:e} (limit 1e-6)");
    let mut missed = Vec::new();
    if !coupled.converged {
        missed.push(format!(
            "{rel}: the coupled run did not converge in {} steps",
            coupled.steps
        ));
    }
    if !default.converged {
        missed.push(format!(
            "{rel}: the default did not converge in {} steps (not decided)",
            default.steps
        ));
    }
    if m.is_nan() || m > 1e-6 {
        missed.push(format!("{rel}: m = {m:e} above 1e-6"));
    }
    missed
}

/// V3: the opt-in through the API on C1 (SIMPLEC, 32 x 32).
#[test]
fn v3_c1_coupled_reaches_the_default_fields() {
    let missed = compare(C1, "simplec");
    assert!(missed.is_empty(), "{missed:?}");
}

fn bits(sim: &Simulation) -> Vec<u64> {
    let mut out: Vec<u64> = sim.flux().iter().map(|x| x.to_bits()).collect();
    for f in ["ux", "uy", "p"] {
        out.extend(sim.field(f).unwrap().iter().map(|x| x.to_bits()));
    }
    out
}

/// V4 (a): on the steady engine the call returns `false` and the bits after 20 steps are those of a run without it.
#[test]
fn v4a_refused_on_the_steady_engine_and_nothing_changes() {
    let case = case_of(C1, "simplec", false);
    let mut plain = Simulation::new(&case).unwrap();
    plain.run(20);
    let mut called = Simulation::new(&case).unwrap();
    assert!(!called.set_coupled_segregated_fixed_point(true));
    called.run(20);
    let differing = bits(&plain)
        .iter()
        .zip(bits(&called))
        .filter(|(a, b)| **a != *b)
        .count();
    assert_eq!(differing, 0, "differing bits");
}

/// V4 (b): refused with a body force.
#[test]
fn v4b_refused_with_a_body_force() {
    let mut case = case_of(C1, "simplec", true);
    case.tree.set("physics.body_force", json!([0.0, -1.0, 0.0])).unwrap();
    let mut sim = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:?}"));
    assert!(!sim.set_coupled_segregated_fixed_point(true));
}

/// V4 (c): refused after the first step.
#[test]
fn v4c_refused_after_the_first_step() {
    let mut sim = Simulation::new(&case_of(C1, "simplec", true)).unwrap_or_else(|d| panic!("{d:?}"));
    sim.step();
    assert!(!sim.set_coupled_segregated_fixed_point(true));
}

/// A1 and A2, the heavy record (run once): C2 and C4 of ADR 0943 to 1e-8 by both routes.
#[test]
#[ignore = "heavy record of ADR 1097 (A1, A2): C2 and C4 to 1e-8 by the default and by the coupled opt-in"]
fn c2_c4_to_1e8_heavy_record() {
    let mut missed = compare(C2, "simple");
    missed.extend(compare(C4, "simplec"));
    assert!(missed.is_empty(), "{missed:?}");
}
