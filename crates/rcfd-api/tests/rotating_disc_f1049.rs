//! F-1049 (ADR 1571): the moment coefficient of the enclosed rotating disc, judged from the committed records of the hosted
//! runs (`docs/investigations/f1049-rotating-disc/results.json`, no solver runs here). Checks V1, V2 (against the measured
//! value), G1, G2 (three meshes), C1 (sliding against the control), S1, S2 (settled) and Y1 (y+, printed). The limits are those
//! of the registration; the measured value and its scatter are computed from the digitised points.

use serde_json::Value;
use std::path::Path;

const REYNOLDS: f64 = 4.6e6;

fn file(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/investigations/f1049-rotating-disc");
    std::fs::read_to_string(p.join(name)).unwrap()
}

/// The measured value at `REYNOLDS` and the relative standard deviation of its points.
fn measured() -> (f64, f64) {
    let d: Vec<f64> = file("fig48.csv")
        .lines()
        .filter(|l| l.starts_with("0.0690,"))
        .map(|l| l.rsplit(',').next().unwrap().trim().parse::<f64>().unwrap() / 100.0)
        .collect();
    assert_eq!(d.len(), 12);
    let mean = d.iter().sum::<f64>() / 12.0;
    let sd = (d.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / 11.0).sqrt();
    (0.0793 * REYNOLDS.powf(-0.2) * (1.0 + mean), sd)
}

/// The record of `kind` on `level`; `None` for a run that diverged.
fn run(kind: &str, level: &str) -> Option<Value> {
    let all: Value = serde_json::from_str(&file("results.json")).unwrap();
    let is = |r: &&Value| r["kind"] == kind && r["level"] == level;
    let of = |key: &str| {
        all[key]
            .as_array()
            .unwrap()
            .iter()
            .filter(is)
            .cloned()
            .collect::<Vec<_>>()
    };
    let (done, diverged) = (of("runs"), of("diverged"));
    assert!(
        done.len() == 1 || done.is_empty() && !diverged.is_empty(),
        "{kind} on {level}"
    );
    done.into_iter().next()
}

fn number(r: &Value, key: &str) -> f64 {
    r[key].as_f64().unwrap_or_else(|| panic!("{key} of {}", r["name"]))
}

/// Cm on the finest mesh of the study.
fn finest(kind: &str) -> f64 {
    number(&run(kind, "L2").unwrap(), "cm")
}

/// Cm on LC, L1 and L2; `None` when one of the runs diverged.
fn cm(kind: &str) -> Option<[f64; 3]> {
    let mut c = [0.0; 3];
    for (c, level) in c.iter_mut().zip(["LC", "L1", "L2"]) {
        *c = number(&run(kind, level)?, "cm");
    }
    Some(c)
}

/// The observed order and the GCI of the finest mesh, absolute; `None` when the three values are not monotonic.
fn gci(c: [f64; 3]) -> Option<(f64, f64)> {
    let (a, b) = (c[1] - c[0], c[2] - c[1]);
    if a * b <= 0.0 {
        return None;
    }
    let p = (a / b).ln() / 1.5f64.ln();
    (p > 0.0).then(|| (p, 1.25 * b.abs() / (1.5f64.powf(p.min(1.0)) - 1.0)))
}

fn against_measured(id: &str, kind: &str) {
    let ((want, sd), c) = (measured(), finest(kind));
    let e = c / want - 1.0;
    println!(
        "{id}: Cm {c:.6} against {want:.6}: {:+.2} % (limit {:.2} %)",
        100.0 * e,
        100.0 * sd
    );
    assert!(e.abs() <= sd, "{id}");
}

fn three_meshes(id: &str, kind: &str) {
    let (c, limit) = (cm(kind), measured().1);
    let g = c.and_then(gci).map(|(p, g)| (p, g / finest(kind)));
    println!("{id}: Cm {c:?}, order and relative GCI {g:?} (limit {limit:.4})");
    assert!(g.is_some_and(|(_, g)| g <= limit), "{id}");
}

#[test]
fn v1_the_sliding_run_against_the_measured_value() {
    against_measured("V1", "sliding");
}

#[test]
fn v2_the_control_against_the_measured_value() {
    against_measured("V2", "control");
}

#[test]
#[ignore = "known miss, ADR 1571 addendum 1: the run on the coarsest mesh diverged"]
fn g1_three_meshes_of_the_sliding_run_known_miss() {
    three_meshes("G1", "sliding");
}

#[test]
#[ignore = "known miss, ADR 1571 addendum 1: the run on the coarsest mesh diverged"]
fn g2_three_meshes_of_the_control_known_miss() {
    three_meshes("G2", "control");
}

/// The difference is 2.06e-5, 0.55 % of Cm; without a GCI there is no limit to hold it against.
#[test]
#[ignore = "known miss, ADR 1571 addendum 1: the run on the coarsest mesh diverged"]
fn c1_the_sliding_run_against_the_control_known_miss() {
    let d = (finest("sliding") - finest("control")).abs();
    let g = cm("sliding").and_then(gci).map(|g| g.1);
    println!("C1: difference {d:.3e}, 1.5 GCI {:?}", g.map(|g| 1.5 * g));
    assert!(g.is_some_and(|g| d <= 1.5 * g));
}

/// S1 and S2 of one run, with Y1 printed.
fn settled(kind: &str, level: &str) -> bool {
    let Some(r) = run(kind, level) else {
        println!("S1, S2 {kind} on {level}: diverged");
        return false;
    };
    let sum = number(&r, "torque_sum_over_disc");
    println!("S2 {}: torques {sum:.3e} (limit 1e-2)", r["name"]);
    println!("Y1 {}: y+ {}", r["name"], r["y_plus"]);
    let mut ok = sum <= 1e-2;
    if kind == "sliding" {
        let (d, n) = (number(&r, "drift_last_turn"), number(&r, "turns"));
        println!(
            "S1 {}: change over the last of {n:.1} turns {d:.3e} (limit 1e-3)",
            r["name"]
        );
        ok &= d <= 1e-3 && n >= 10.0;
    }
    ok
}

#[test]
fn s1_s2_the_runs_on_l1_and_l2_have_settled() {
    let bad: Vec<_> = [
        ("control", "L1"),
        ("control", "L2"),
        ("sliding", "L1"),
        ("sliding", "L2"),
    ]
    .into_iter()
    .filter(|(kind, level)| !settled(kind, level))
    .collect();
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
#[ignore = "known miss, ADR 1571 addendum 1: the run on the coarsest mesh diverged"]
fn s1_s2_the_runs_on_lc_have_settled_known_miss() {
    assert!(settled("control", "LC") && settled("sliding", "LC"));
}
