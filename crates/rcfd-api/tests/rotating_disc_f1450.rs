//! F-1450 (ADR 1589): three sliding meshes of the enclosed rotating disc, judged from committed records of the hosted runs, no
//! solver runs here. Checks G1 (order and GCI), C1 (against the control), V1 (against the measured value), S1, S2 (settled),
//! O1 (outer iterations, where L3 took 5) and Y1 (y+, printed). L1, L2 and the control on L3 are the records of F-1049
//! (ADR 1571), L3 is that of this item; all are compared at the last whole turn of the run on L3. G1, C1 and O1 are missed
//! (addendum 2 of ADR 1589): Cm goes up from L1 to L2 and down from L2 to L3, so there is no order and no GCI.

use serde_json::Value;
use std::path::Path;

/// The measured value and the standard deviation of its points (ADR 1571).
const MEASURED: f64 = 0.003836;
const SCATTER: f64 = 0.058;

/// The records of an item's file with `kind`, `level` and, where the record names it, `outer`.
fn record(item: &str, kind: &str, level: &str, outer: Option<u64>) -> Value {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/investigations")
        .join(item)
        .join("results.json");
    let all: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    let hits: Vec<Value> = all["runs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["kind"] == kind && r["level"] == level && r["outer"].as_u64() == outer)
        .cloned()
        .collect();
    assert_eq!(hits.len(), 1, "{kind} on {level}");
    hits[0].clone()
}

fn finest() -> Value {
    let hit = |o| std::panic::catch_unwind(|| record("f1450-disc-mesh-study", "sliding", "L3", Some(o))).ok();
    hit(3).or_else(|| hit(5)).expect("the run on L3")
}

fn turns(r: &Value) -> Vec<f64> {
    let c = r["cm_each_turn"].as_array().unwrap();
    c.iter().map(|x| x.as_f64().unwrap()).collect()
}

/// The judge of G1 on made-up numbers: it finds the order of a series that has one, and refuses the same series with the
/// finest value lowered by 3 percent.
#[test]
fn the_gci_finds_a_known_order_and_refuses_a_series_that_turns() {
    let c = [2.25, 1.5, 1.0].map(|h: f64| 0.0037 * (1.0 - 0.01 * h));
    let (p, g) = gci(c).unwrap();
    assert!(
        (p - 1.0).abs() < 1e-9 && (g / (1.25 * 0.0037 * 0.01) - 1.0).abs() < 1e-9,
        "{p} {g}"
    );
    assert!(gci([c[0], c[1], 0.97 * c[2]]).is_none());
}

/// Cm of the sliding runs on L1, L2 and L3 at turn T, the turn before it, and T.
fn study() -> ([f64; 3], [f64; 3], usize) {
    let all = [
        turns(&record("f1049-rotating-disc", "sliding", "L1", None)),
        turns(&record("f1049-rotating-disc", "sliding", "L2", None)),
        turns(&finest()),
    ];
    let t = all[2].len();
    assert!((12..=16).contains(&t), "{t} turns");
    ([0, 1, 2].map(|i| all[i][t - 1]), [0, 1, 2].map(|i| all[i][t - 2]), t)
}

/// The observed order and the absolute GCI of the finest mesh; `None` when the three are not monotone or do not converge.
fn gci(c: [f64; 3]) -> Option<(f64, f64)> {
    let (a, b) = (c[1] - c[0], c[2] - c[1]);
    if a * b <= 0.0 {
        return None;
    }
    let p = (a / b).ln() / 1.5f64.ln();
    (p > 0.0).then(|| (p, 1.25 * b.abs() / (1.5f64.powf(p.min(1.0)) - 1.0)))
}

/// 0.0036935, 0.0037476, 0.0037362 at turn 16.
#[test]
#[ignore = "known miss, ADR 1589 addendum 2: Cm is not monotone over L1, L2 and L3, so there is no GCI"]
fn g1_three_meshes_known_miss() {
    let (c, _, t) = study();
    let g = gci(c).map(|(p, g)| (p, g / c[2]));
    println!("G1 at turn {t}: Cm {c:?}, order and relative GCI {g:?} (limit {SCATTER})");
    assert!(g.is_some_and(|(_, g)| g <= SCATTER));
}

/// The difference is 1.5e-6, 0.04 % of Cm; without a GCI there is no limit to hold it against.
#[test]
#[ignore = "known miss, ADR 1589 addendum 2: Cm is not monotone over L1, L2 and L3, so there is no GCI"]
fn c1_against_the_control_known_miss() {
    let c = study().0;
    let control = record("f1049-rotating-disc", "control", "L3", None)["cm"]
        .as_f64()
        .unwrap();
    let (d, g) = ((c[2] - control).abs(), gci(c).map(|g| g.1));
    println!(
        "C1: difference {d:.3e}, {:.2} %, 1.5 GCI {:?}",
        100.0 * d / control,
        g.map(|g| 1.5 * g)
    );
    assert!(g.is_some_and(|g| d <= 1.5 * g));
}

#[test]
fn v1_against_the_measured_value() {
    let e = study().0[2] / MEASURED - 1.0;
    println!("V1: {:+.2} % (limit {:.1} %)", 100.0 * e, 100.0 * SCATTER);
    assert!(e.abs() <= SCATTER);
}

#[test]
fn s1_s2_settled() {
    let (c, before, t) = study();
    let d = [0, 1, 2].map(|i| (c[i] / before[i] - 1.0).abs());
    let r = finest();
    let sum = r["torque_sum_over_disc"].as_f64().unwrap();
    println!("S1: change over turn {t} {d:?} (limit 1e-3)");
    println!("S2: torques on L3 {sum:.3e} (limit 1e-2)");
    println!("Y1: {}", r["y_plus"]);
    assert!(d.iter().all(|d| *d <= 1e-3) && sum <= 1e-2);
}

/// Cm on L1 moves by 1.15e-5, 0.31 %; without a GCI there is no limit to hold it against.
#[test]
#[ignore = "known miss, ADR 1589 addendum 2: Cm is not monotone over L1, L2 and L3, so there is no GCI"]
fn o1_outer_iterations_known_miss() {
    if finest()["outer"] == 3 {
        println!("O1: does not apply, L3 ran with 3 outer iterations like L1 and L2");
        return;
    }
    let (c, _, t) = study();
    let five = turns(&record("f1450-disc-mesh-study", "sliding", "L1", Some(5)))[t - 1];
    let (d, g) = ((five - c[0]).abs(), gci(c).map(|g| g.1));
    println!(
        "O1: Cm on L1 moves by {d:.3e}, a third of the GCI {:?}",
        g.map(|g| g / 3.0)
    );
    assert!(g.is_some_and(|g| d <= g / 3.0));
}
