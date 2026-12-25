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
            // 0: the targets are met; 5: the cap of 8000; 6: the divergence guard, which ends both runs of F-linear.
            let (exit, n) = (r["exit"].as_i64().unwrap(), r["iterations"].as_u64().unwrap());
            assert!(
                matches!((exit, n), (0, 1..=8000) | (5, 8000)) || (exit == 6 && p == "F-linear"),
                "{p}: {exit}, {n}"
            );
            assert!(reports(r).len() >= 7, "{p}");
        }
    }
}

/// The two pairs that miss E3 and E4. Their nuTilda ran away in the far field near step 950, and the runs say so.
const RAN_AWAY: [&str; 2] = ["KS-a15", "KS-a17"];

/// The misses of E3 to E5 of the pairs that `take` picks and that converge with both forms, and how many those are.
fn misses(take: impl Fn(&str) -> bool) -> (usize, Vec<String>) {
    let both: Vec<_> = (record().into_iter())
        .filter(|(p, r)| take(p) && r.iter().all(converged))
        .collect();
    let miss = |(p, r): &(String, [Value; 2])| beyond(r).into_iter().map(|m| format!("{p}: {m}")).collect::<Vec<_>>();
    (both.len(), both.iter().flat_map(miss).collect())
}

#[test]
fn e3_e4_e5_where_both_converge_the_forces_agree() {
    let (n, m) = misses(|p| !RAN_AWAY.contains(&p));
    println!("{n} pairs converge with both");
    assert!(n > 0 && m.is_empty(), "{m:#?}");
}

/// Known miss (ADR 1558, addendum 1; the limits intact): cl 1.410321 and 1.413229 at 15 degrees, 1.509154 and 1.505539 at 17.
#[test]
#[ignore = "known miss, ADR 1558: the lifts of KS-a15 and KS-a17 differ by 2.9e-3 and 3.6e-3, limit 1e-4"]
fn e3_e4_the_pairs_that_ran_away_known_miss() {
    let (n, m) = misses(|p| RAN_AWAY.contains(&p));
    assert!(n == 2 && m.is_empty(), "{m:#?}");
}

#[test]
fn the_runs_that_ran_away_are_the_four_of_the_known_miss() {
    for (p, runs) in record() {
        for r in &runs {
            let said = r["reason"].as_str().unwrap().contains("has run away");
            assert_eq!(said, RAN_AWAY.contains(&p.as_str()), "{p}: {}", r["reason"]);
        }
    }
}

/// Points 1 to 3 of the ADR's rule. Point 4 is E3 to E6, and it fails by the known miss.
#[test]
fn points_1_to_3_of_the_rule_hold() {
    let attached = |p: &str| {
        let (set, angle) = (
            p.split('-').next().unwrap(),
            p.get(p.len().min(4)..p.len().min(6)).unwrap_or(""),
        );
        match set {
            "F" => true,
            "SA" | "RN" => angle <= "14",
            "S" => !p.starts_with("S-a16"),
            _ => false,
        }
    };
    let (mut near, mut factors) = ([0, 0], Vec::new());
    for (p, runs) in record() {
        let ok = [converged(&runs[0]), converged(&runs[1])];
        if attached(&p) {
            assert!(ok[1] || !ok[0], "{p}: only `lagged` converges");
        } else {
            near = [near[0] + ok[0] as u32, near[1] + ok[1] as u32];
        }
        if ok == [true, true] {
            let n = |r: &Value| r["iterations"].as_f64().unwrap();
            let f = n(&runs[1]) / n(&runs[0]);
            assert!(!attached(&p) || f <= 1.5, "{p}: factor {f}");
            factors.push(f);
        }
    }
    factors.sort_by(f64::total_cmp);
    let median = factors[factors.len() / 2];
    println!(
        "near stall, lagged and newton: {near:?}; factor: median {median:.3}, largest {:.3}",
        factors.last().unwrap()
    );
    assert!(near[1] >= near[0] && median <= 1.1);
}

#[test]
fn n1_lagged_cycles_on_rn_a13() {
    assert!(!converged(&record()["RN-a13"][0]));
}
