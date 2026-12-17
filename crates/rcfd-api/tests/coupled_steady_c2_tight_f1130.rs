//! F-1130, ADR 1097 amendment 3 (row A2c): the named default of C2 (K1 of amendment 2) continued to residuals of 1e-11
//! and the coupled opt-in at 1e-8 compared with it.
//!
//! The set-up, the caps, the limit and what each outcome means are those of amendment 3 in
//! docs/adr/1097-f1130-registration-coupled-steady-solve-at-the-segregated-fixed-point.md, written before this file.
//! Measured values are printed (`--nocapture`).

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use serde_json::json;
use std::path::Path;

const C2: &str = "bench/speed/c2_cavity128_simple.toml";

struct Run {
    converged: bool,
    fields: [Vec<f64>; 3],
}

/// C2's text with the library's SIMPLE factors (0.7, 0.3), stepped to `tol`, to the cap, to the first residual that is
/// not finite or to the guard's trip, whichever comes first; `coupled` runs the opt-in on the same case.
fn run(coupled: bool, tol: f64) -> Run {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(C2);
    let mut text = std::fs::read_to_string(&path).unwrap();
    let key = "algorithm = \"simple\"";
    assert!(text.contains(key), "C2 has {key}");
    if coupled {
        text = text.replace(key, "algorithm = \"coupled\"");
    }
    let mut case = Case::parse_toml_in(&text, path.parent().unwrap()).unwrap_or_else(|d| panic!("{d:?}"));
    let cap = if coupled { 500 } else { 20000 };
    case.tree.set("solver.alpha_u", json!(0.7)).unwrap();
    case.tree.set("solver.alpha_p", json!(0.3)).unwrap();
    case.tree.set("solver.tolerance_u", json!(tol)).unwrap();
    case.tree.set("solver.tolerance_p", json!(tol)).unwrap();
    case.tree.set("solver.max_iterations", json!(cap)).unwrap();
    let mut sim = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:?}"));
    if coupled {
        assert!(sim.set_coupled_segregated_fixed_point(false), "the opt-in applies");
    }
    let t0 = std::time::Instant::now();
    let (mut steps, mut converged, mut res, mut why) = (0, false, (f64::NAN, f64::NAN), "the cap");
    while steps < cap {
        let s = sim.step();
        steps += 1;
        converged = s.converged;
        res = (s.res_u, s.res_p);
        if !(s.res_u.is_finite() && s.res_p.is_finite()) {
            why = "a residual that is not finite";
        } else if sim.diverged() {
            why = "the guard's trip";
        } else if s.done {
            why = "done";
        } else {
            continue;
        }
        break;
    }
    eprintln!(
        "  {} to {tol:e}: {steps} steps, converged {converged}, res_u {:e}, res_p {:e}, stopped by {why}, {:.1} s wall (not a timing)",
        if coupled { "coupled" } else { "default" },
        res.0,
        res.1,
        t0.elapsed().as_secs_f64()
    );
    Run {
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

/// A2c, and the record of the coupled run at 1e-11 beside it. Run once.
#[test]
#[ignore = "heavy record of ADR 1097 amendment 3 (A2c): C2's named default to 1e-11 against the coupled opt-in"]
fn c2_default_to_1e11_heavy_record() {
    let default = run(false, 1e-11);
    let coupled = run(true, 1e-8);
    let m = measure(&coupled, &default);
    eprintln!("  A2c: m(coupled at 1e-8, default at 1e-11) = {m:e} (limit 1e-6)");
    let tight = run(true, 1e-11);
    eprintln!(
        "  record, no limit: m(coupled at 1e-11, default at 1e-11) = {:e}",
        measure(&tight, &default)
    );
    assert!(default.converged, "not decided: the default did not converge at 1e-11");
    assert!(coupled.converged, "the coupled run did not converge at 1e-8");
    assert!(m <= 1e-6, "A2c: m = {m:e} above 1e-6");
}
