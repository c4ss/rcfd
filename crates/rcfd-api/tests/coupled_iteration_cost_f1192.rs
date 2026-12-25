//! F-1192, ADR 1528 (rows A1 and A2): C4 of ADR 0943 by the coupled route of ADR 1097
//! (`Simulation::set_coupled_segregated_fixed_point`) to 1e-8, and its fields against the default's.
//!
//! The case, the caps and the limits are those of docs/adr/1528-f1192-registration-cost-of-an-outer-iteration-of-the-coupled-route.md.
//! Measured values are printed (`--nocapture`).

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use serde_json::json;
use std::path::Path;

const C4: &str = "example-projects/wind-tunnel/cases/step-re400.toml";

struct Run {
    steps: usize,
    converged: bool,
    fields: [Vec<f64>; 3],
}

/// C4 to the residual targets 1e-8: the default (SIMPLEC) with the cap 20000, the coupled route with the cap 500.
fn run_to_1e8(coupled: bool) -> Run {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(C4);
    let mut text = std::fs::read_to_string(&path).unwrap();
    if coupled {
        let key = "algorithm = \"simplec\"";
        assert!(text.contains(key), "{C4} has {key}");
        text = text.replace(key, "algorithm = \"coupled\"");
    }
    let mut case = Case::parse_toml_in(&text, path.parent().unwrap()).unwrap_or_else(|d| panic!("{d:?}"));
    let cap = if coupled { 500 } else { 20000 };
    case.tree.set("solver.tolerance_u", json!(1e-8)).unwrap();
    case.tree.set("solver.tolerance_p", json!(1e-8)).unwrap();
    case.tree.set("solver.max_iterations", json!(cap)).unwrap();
    let mut sim = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:?}"));
    if coupled {
        assert!(sim.set_coupled_segregated_fixed_point(true), "the opt-in applies to C4");
    }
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
    eprintln!(
        "  C4 {}: {steps} steps, converged {converged}, res_u {:e}, res_p {:e}",
        if coupled { "coupled" } else { "default" },
        res.0,
        res.1
    );
    Run {
        steps,
        converged,
        fields: ["ux", "uy", "p"].map(|f| sim.field(f).unwrap()),
    }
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

/// A1, the coupled route converges to 1e-8 within 500 steps; A2, the default converges within 20000 and
/// `m(coupled, default) <= 1e-6`.
#[test]
fn c4_coupled_route_to_1e8_and_the_default_fields() {
    let default = run_to_1e8(false);
    let coupled = run_to_1e8(true);
    let m = measure(&coupled, &default);
    eprintln!("  m(coupled, default) = {m:e} (limit 1e-6)");
    let mut missed = Vec::new();
    if !coupled.converged {
        missed.push(format!(
            "A1: the coupled run did not converge in {} steps",
            coupled.steps
        ));
    }
    if !default.converged {
        missed.push(format!("A2: the default did not converge in {} steps", default.steps));
    }
    if m.is_nan() || m > 1e-6 {
        missed.push(format!("A2: m = {m:e} above 1e-6"));
    }
    assert!(missed.is_empty(), "{missed:?}");
}
