//! ADR 1558 (F-1434): the record of the study "newton as the default linearisation of the SA destruction term", judged again.
//! `docs/investigations/f1434-sa-newton-default/results.json` is written by `scripts/f1434_sa_newton_study.py collect` from
//! hosted runs. No solver runs here: the checks E1 to E5 and N1 of the ADR, and the counts behind its recommendation.

use serde_json::Value;
use std::collections::BTreeMap;

/// E3 (ADR 1484, C7), E4 (E3 scaled by ADR 0167's D5) and E5 (relative, the fan).
const LIFT: f64 = 1e-4;
const DRAG: f64 = 1e-5;
const FAN: f64 = 1e-4;

/// Pair name -> the runs `lagged` and `newton`.
fn record() -> BTreeMap<String, [Value; 2]> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/investigations/f1434-sa-newton-default/results.json"
    );
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let runs = &v["runs"];
    (pairs().into_iter())
        .map(|p| {
            let of = |form: &str| runs[format!("{p}.{form}")].clone();
            (p.clone(), [of("lagged"), of("newton")])
        })
        .collect()
}

/// The pairs of the registration.
fn pairs() -> Vec<String> {
    let mut out = vec!["B-a15".to_string(), "F-upwind".into(), "F-linear".into()];
    for a in [0, 2, 4, 6, 8, 10, 12, 13, 14, 15, 16, 17] {
        out.extend([format!("SA-a{a:02}"), format!("RN-a{a:02}")]);
    }
    for k in ["KC", "KG", "KS", "KU"] {
        out.extend([format!("{k}-a15"), format!("{k}-a17")]);
    }
    for a in ["04", "10", "13", "16"] {
        out.extend(["50", "60", "80", "90"].map(|r| format!("S-a{a}-r{r}")));
    }
    out
}

fn converged(run: &Value) -> bool {
    run["exit"].as_i64().unwrap() == 0
}

fn reports(run: &Value) -> BTreeMap<String, f64> {
    let of = run["reports"].as_object().unwrap();
    of.iter().map(|(k, v)| (k.clone(), v.as_f64().unwrap())).collect()
}

/// The changes of a pair's reports beyond their limit: E3 and E4 on the aerofoil, E5 on the fan.
fn beyond([a, b]: &[Value; 2]) -> Vec<String> {
    let (a, b) = (reports(a), reports(b));
    assert!(a.keys().eq(b.keys()), "{a:?} {b:?}");
    let kind = |k: &str| match k {
        "m_in" | "m_out" => 0,
        k if k.starts_with("p_") => 1,
        _ => 2,
    };
    let size = |k: &str| a[k].abs().max(b[k].abs());
    let limit = |k: &str| {
        if !a.contains_key("m_blade") {
            return if k.starts_with("cl") { LIFT } else { DRAG };
        }
        let top = (a.keys().filter(|j| kind(j) == kind(k))).fold(0.0, |t: f64, j| t.max(size(j)));
        FAN * size(k).max(1e-6 * top)
    };
    (a.keys().filter(|k| *k != "nut_avg" && (b[*k] - a[*k]).abs() > limit(k)))
        .map(|k| format!("{k}: {} and {}", a[k], b[k]))
        .collect()
}

#[test]
fn e1_e2_every_registered_pair_has_both_runs_and_their_reports() {
    for (p, runs) in record() {
        for r in &runs {
            assert!(r.is_object(), "{p}: a run is missing");
            assert!(matches!(r["exit"].as_i64(), Some(0 | 5)), "{p}: {}", r["exit"]);
            let n = r["iterations"].as_u64().unwrap();
            assert!(n <= 8000 && (converged(r) || n == 8000), "{p}: {n}");
            assert!(reports(r).len() >= 7, "{p}");
        }
    }
}

#[test]
fn e3_e4_e5_where_both_converge_the_forces_agree() {
    let mut n = 0;
    for (p, runs) in record() {
        if runs.iter().all(converged) {
            let b = beyond(&runs);
            assert!(b.is_empty(), "{p}: {b:?}");
            n += 1;
        }
    }
    println!("{n} pairs converge with both");
    assert!(n > 0);
}

#[test]
fn n1_lagged_cycles_on_rn_a13() {
    assert!(!converged(&record()["RN-a13"][0]));
}
