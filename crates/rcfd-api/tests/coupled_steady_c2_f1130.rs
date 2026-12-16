//! F-1130, ADR 1097 amendment 2 (rows A1b, A2b and the records K0, K1, K2): the converging default of C2, named by the
//! rule of the amendment, and the coupled opt-in against it.
//!
//! The candidates, their order, the caps and the limits are those of amendment 2 in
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

/// C2's text with the candidate's change (`k`: 0 as written, 1 the library's SIMPLE factors, 2 SIMPLEC), stepped to
/// 1e-8, to `cap`, to the first residual that is not finite or to the guard's trip, whichever comes first.
fn run(k: u8, coupled: bool) -> Run {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(C2);
    let mut text = std::fs::read_to_string(&path).unwrap();
    let key = "algorithm = \"simple\"";
    assert!(text.contains(key), "C2 has {key}");
    if coupled {
        text = text.replace(key, "algorithm = \"coupled\"");
    } else if k == 2 {
        text = text.replace(key, "algorithm = \"simplec\"");
    }
    let mut case = Case::parse_toml_in(&text, path.parent().unwrap()).unwrap_or_else(|d| panic!("{d:?}"));
    if k == 1 {
        case.tree.set("solver.alpha_u", json!(0.7)).unwrap();
        case.tree.set("solver.alpha_p", json!(0.3)).unwrap();
    }
    let cap = if coupled { 500 } else { 20000 };
    case.tree.set("solver.tolerance_u", json!(1e-8)).unwrap();
    case.tree.set("solver.tolerance_p", json!(1e-8)).unwrap();
    case.tree.set("solver.max_iterations", json!(cap)).unwrap();
    let mut sim = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:?}"));
    if coupled {
        assert!(sim.set_coupled_segregated_fixed_point(k == 2), "the opt-in applies");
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
        "  K{k} {}: {steps} steps, converged {converged}, res_u {:e}, res_p {:e}, stopped by {why}, guard tripped {}, {:.1} s wall (not a timing)",
        if coupled { "coupled" } else { "default" },
        res.0,
        res.1,
        sim.diverged(),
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

/// K0, then the first of K1, K2 that converges (D2), then A1b and A2b against it. Run once.
#[test]
#[ignore = "heavy record of ADR 1097 amendment 2 (K0, K1, K2, A1b, A2b): C2 against its named converging default"]
fn c2_named_default_heavy_record() {
    run(0, false);
    let (k, default) = [1, 2]
        .into_iter()
        .map(|k| (k, run(k, false)))
        .find(|(_, r)| r.converged)
        .expect("neither K1 nor K2 converged: A2 and A3 stay not decided for C2");
    eprintln!("  D2 is K{k}");
    let coupled = run(k, true);
    let m = measure(&coupled, &default);
    eprintln!("  m(coupled, D2) = {m:e} (limit 1e-6)");
    assert!(coupled.converged, "A1b: the coupled run did not converge");
    assert!(m <= 1e-6, "A2b: m = {m:e} above 1e-6");
}
