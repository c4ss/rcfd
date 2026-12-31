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
fn l1_the_case_file_passes_the_first_speed_on() {
    let (text, thermo) = cubic();
    let m = Mechanism::from_chemkin(&text, Some(&thermo)).unwrap();
    let model = Model::Mixture(Transport::from_text(&m, TRANSPORT).unwrap());
    let library = |speed_guess: f64| {
        let o = FlameOptions {
            speed_guess,
            ..FlameOptions::default()
        };
        solve(&m, &model, &cubic_fresh(), &o).unwrap().speed().to_bits()
    };
    let case = |r: Value| {
        let s = run("f1691_l1", r).unwrap().summary["flame_speed"].as_f64().unwrap();
        s.to_bits()
    };
    assert_eq!(case(json!({})), library(0.4));
    assert_eq!(case(json!({"first_speed": 1.5})), library(1.5));
    assert_ne!(
        library(0.4),
        library(1.5),
        "the first speed must leave a trace, else L1 says nothing"
    );
}

#[test]
fn l2_a_wrong_first_speed_is_refused() {
    let batch = json!({"type": "constant_volume", "end_time": 1e-3, "first_speed": 1.0});
    for r in [
        json!({"first_speed": 0}),
        json!({"first_speed": -1.0}),
        json!({"first_speed": "fast"}),
        batch,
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

#[test]
#[ignore = "thirteen flames, several minutes; ADR 1776 says how it is run"]
fn l4_the_rough_speed_of_real_mixtures() {
    let Some((m, model)) = gri() else { return };
    let mut missed = Vec::new();
    for s in STATES {
        let fresh = fresh(&m, s);
        let rough = rough_speed(&m, &model, &fresh).unwrap();
        // the start does not matter here (L6), so the quicker one is taken
        let o = FlameOptions {
            speed_guess: if s.0 == "H2" { 2.5 } else { 0.4 },
            ..FlameOptions::default()
        };
        let v = solve(&m, &model, &fresh, &o).unwrap().speed();
        println!(
            "L4 {s:?}: rough {rough:.4} m/s, computed {v:.4}, ratio {:.3}",
            rough / v
        );
        if !(0.25..=4.0).contains(&(rough / v)) {
            missed.push(s);
        }
    }
    assert!(missed.is_empty(), "L4 missed at {missed:?}");
}

#[test]
fn l6_hydrogen_from_the_default_first_speed_in_time() {
    let Some((m, model)) = gri() else { return };
    let fresh = fresh(&m, ("H2", 1.0, 300.0, 1.0));
    let mut o = FlameOptions::default();
    let start = Instant::now();
    let v = solve(&m, &model, &fresh, &o).unwrap().speed();
    let time = start.elapsed().as_secs_f64();
    o.speed_guess = 2.5;
    let better = solve(&m, &model, &fresh, &o).unwrap().speed();
    println!("L6 {v} m/s after {time:.0} s, from 2.5 m/s {better}");
    assert!((v / better - 1.0).abs() <= 1e-3, "{v} against {better}");
    // the time is a matter of the computer: the limit of 120 s is read from the hosted run
}
