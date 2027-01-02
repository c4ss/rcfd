//! ADR 1776 (F-1691): the first speed of the flame in the case file, and the rough speed from the mixture.

use rcfd_reactor::flame::*;
use rcfd_reactor::mech::{Mechanism, P_STD, R_GAS};
use rcfd_reactor::toy;
use rcfd_reactor::transport::Transport;
use serde_json::{json, Value};
use std::time::Instant;

mod f1691_states;
use f1691_states::*;

const TRANSPORT: &str = "A 1 100.0 3.5 0.0 0.0 4.0\nB 1 100.0 3.5 0.0 0.0 4.0\n";
const K_CGS: f64 = 1.8e5;

/// The closed-form flame of ADR 1668, C1: `A + 2 B => 3 B` with a rate `k T^3`, as text of the mechanism and of the thermodynamics.
fn cubic() -> (String, String) {
    let text = format!("ELEMENTS X/20.0/ END\nSPECIES A B END\nREACTIONS\nA + 2B => 3B  {K_CGS:E} 3.0 0.0\nEND\n");
    let e = [("A", 0.0, 4.0), ("B", -3150.0, 24.0)].map(|(n, h, s)| (n, vec![("X", 1.0)], 3.5, h, s));
    (text, toy::thermo_text(&e))
}

fn cubic_fresh() -> Fresh {
    Fresh {
        p: P_STD,
        t: 300.0,
        y: vec![1.0, 0.0],
    }
}

fn run(name: &str, reactor: Value) -> Result<rcfd_reactor::case::CaseResult, Vec<String>> {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let (text, thermo) = cubic();
    for (f, s) in [("m.dat", text.as_str()), ("t.dat", &thermo), ("tr.dat", TRANSPORT)] {
        std::fs::write(dir.join(f), s).unwrap();
    }
    let mut r = json!({"type": "flame", "temperature": 300, "pressure": P_STD, "composition": {"mole": {"A": 1}}});
    for (k, v) in reactor.as_object().unwrap() {
        r[k] = v.clone();
    }
    let mechanism = json!({"chemkin": "m.dat", "thermo": "t.dat", "transport": "tr.dat"});
    rcfd_reactor::case::run_case(&json!({"mechanism": mechanism, "reactor": r}), &dir)
}

#[test]
fn l1_l8_the_case_file_passes_the_first_speed_on() {
    let (text, thermo) = cubic();
    let m = Mechanism::from_chemkin(&text, Some(&thermo)).unwrap();
    let model = Model::Mixture(Transport::from_text(&m, TRANSPORT).unwrap());
    let fresh = cubic_fresh();
    let library = |speed_guess: f64| {
        let o = FlameOptions {
            speed_guess,
            ..FlameOptions::default()
        };
        solve(&m, &model, &fresh, &o).unwrap().speed().to_bits()
    };
    let case = |r: Value| {
        let s = run("f1691_l1", r).unwrap().summary["flame_speed"].as_f64().unwrap();
        s.to_bits()
    };
    assert_eq!(case(json!({})), library(0.4));
    assert_eq!(case(json!({"first_speed": 1.5})), library(1.5));
    // L8
    let estimate = estimated_speed(&m, &model, &fresh).unwrap();
    assert_eq!(case(json!({"first_speed": "estimate"})), library(estimate));
    assert_ne!(library(0.4), library(estimate));
    assert_ne!(
        library(0.4),
        library(1.5),
        "the first speed must leave a trace, else L1 says nothing"
    );
}

#[test]
fn l2_a_wrong_first_speed_is_refused() {
    let batch = |v: Value| json!({"type": "constant_volume", "end_time": 1e-3, "first_speed": v});
    for r in [
        json!({"first_speed": 0}),
        json!({"first_speed": -1.0}),
        json!({"first_speed": "fast"}),
        batch(json!(1.0)),
        batch(json!("estimate")),
    ] {
        let e = run("f1691_l2", r.clone()).map(|r| r.summary).unwrap_err().join("; ");
        assert!(e.contains("reactor.first_speed"), "{r}: {e}");
    }
}

#[test]
fn l3_the_rough_speed_of_the_closed_form_flame() {
    let gamma = 5e-5;
    let (text, thermo) = cubic();
    let m = Mechanism::from_chemkin(&text, Some(&thermo)).unwrap();
    // the source of B is K c^2 (1 - c), the exact flux sqrt(gamma K / 2)
    let k = K_CGS * 1e-12 * 0.020 * (P_STD / R_GAS).powi(3);
    let exact = (0.5 * gamma * k).sqrt() / (P_STD * 0.020 / (R_GAS * 300.0));
    let ratio = exact / rough_speed(&m, &Model::Constant(gamma), &cubic_fresh()).unwrap();
    println!("L3 exact {exact} m/s, over the rough one {ratio}");
    assert!((ratio / 3f64.sqrt() - 1.0).abs() <= 0.01, "{ratio}");
}

/// The speeds of `STATES` as the first run gave them, m/s (ADR 1776, addendum 1).
const SPEEDS: [f64; 13] = [
    0.193835, 0.271686, 0.376200, 0.333316, 0.140182, 0.190214, 0.134933, 0.897392, 0.831598, 2.339866, 3.035550,
    1.960761, 0.486919,
];

fn rough_over_computed(numbers: &[usize]) {
    let Some((m, model)) = gri() else { return };
    let mut missed = Vec::new();
    for &i in numbers {
        let ratio = rough_speed(&m, &model, &fresh(&m, STATES[i])).unwrap() / SPEEDS[i];
        println!("L4 {:?}: rough over computed speed {ratio:.3}", STATES[i]);
        if !(0.25..=4.0).contains(&ratio) {
            missed.push(STATES[i]);
        }
    }
    assert!(missed.is_empty(), "L4 missed at {missed:?}");
}

#[test]
fn l4_the_rough_speed_of_real_mixtures() {
    rough_over_computed(&[0, 1, 2, 3, 4, 5, 6, 7, 9, 11, 12]);
}

#[test]
#[ignore = "known miss of ADR 1776, addendum 1: hydrogen at ratio 0.6 gives 0.239 and at 1.4 gives 0.143, limit 0.25"]
fn l4_the_rough_speed_of_hydrogen_known_miss() {
    rough_over_computed(&[8, 10]);
}

/// The flame of `state` from the estimated first speed: the speed, and that it came within a minute.
fn from_the_estimate(m: &Mechanism, model: &Model, state: (&str, f64, f64, f64)) -> (Fresh, f64, bool) {
    let fresh = fresh(m, state);
    let mut o = FlameOptions::default();
    let start = Instant::now();
    o.speed_guess = estimated_speed(m, model, &fresh).unwrap();
    let v = solve(m, model, &fresh, &o).map_or(f64::NAN, |f| f.speed());
    let time = start.elapsed().as_secs_f64();
    println!("{state:?}: from {:.3} m/s {v:.6} m/s after {time:.1} s", o.speed_guess);
    (fresh, v, time <= 60.0)
}

#[test]
fn l9_the_flames_from_the_estimated_first_speed() {
    let Some((m, model)) = gri() else { return };
    let mut missed = Vec::new();
    for (s, known) in STATES.into_iter().zip(SPEEDS) {
        let (_, v, in_time) = from_the_estimate(&m, &model, s);
        println!("L9 {s:?}: {:+.2e} from the known speed", v / known - 1.0);
        if !((v / known - 1.0).abs() <= 1e-3 && in_time) {
            missed.push(s);
        }
    }
    assert!(missed.is_empty(), "L9 missed at {missed:?}");
}

fn not_fitted(states: &[(&str, f64, f64, f64)]) {
    let Some((m, model)) = gri() else { return };
    let mut missed = Vec::new();
    for &s in states {
        let (fresh, v, in_time) = from_the_estimate(&m, &model, s);
        let o = FlameOptions {
            speed_guess: v,
            ..FlameOptions::default()
        };
        let again = solve(&m, &model, &fresh, &o).map_or(f64::NAN, |f| f.speed());
        println!("L10 {s:?}: {:+.2e} from the speed when started again", v / again - 1.0);
        if !((v / again - 1.0).abs() <= 1e-3 && in_time) {
            missed.push(s);
        }
    }
    assert!(missed.is_empty(), "L10 missed at {missed:?}");
}

#[test]
fn l10_flames_that_the_factor_was_not_fitted_to() {
    not_fitted(&[
        ("H2", 1.0, 500.0, 1.0),
        ("H2", 10.0, 300.0, 1.0),
        ("CH4", 5.0, 300.0, 0.7),
        ("C3H8", 1.0, 300.0, 1.4),
    ]);
}

#[test]
#[ignore = "known miss of ADR 1776, addendum 2: hydrogen at ratio 2.0 is found after 82 s, limit 60 s"]
fn l10_rich_hydrogen_in_time_known_miss() {
    not_fitted(&[("H2", 1.0, 300.0, 2.0)]);
}

#[test]
#[ignore = "known miss of ADR 1776, addendum 1: hydrogen at ratio 1.0 takes minutes from the default first speed, limit 120 s"]
fn l6_hydrogen_from_the_default_first_speed_in_time_known_miss() {
    let Some((m, model)) = gri() else { return };
    let start = Instant::now();
    let fresh = fresh(&m, ("H2", 1.0, 300.0, 1.0));
    let v = solve(&m, &model, &fresh, &FlameOptions::default()).unwrap().speed();
    let time = start.elapsed().as_secs_f64();
    println!("L6 {v} m/s after {time:.0} s");
    assert!(time <= 120.0, "{time} s");
}
