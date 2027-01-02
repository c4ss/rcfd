//! F-1732 (ADR 1788): building a case with a large joint and estimating its memory, which is what `rcfd solid --check` does,
//! takes seconds. T1: a contact with 14 641 points on each side; T2: a tie by nodes with a tolerance of 7 cells.

use rcfd_api::solid_case::cost::Cost;
use rcfd_api::solid_case::SolidCase;
use std::path::Path;
use std::time::Instant;

/// Two boxes of 60 by 1 by 60 cells on each other, the upper one shifted by 4.5 cells.
fn boxes(joint: &str) -> String {
    let body = |name: &str, x: f64, y: f64| {
        format!(
            "[bodies.{name}]\nelement = \"tet10\"\norigin = [{x:?}, {y:?}, 0.0]\nlengths = [0.4, 0.05, 0.1]\n\
             divisions = [60, 1, 60]\n\n[materials.{name}]\nelement_set = \"{name}.all\"\nyoungs_modulus = 2.0e11\n\
             poisson_ratio = 0.3\n\n"
        )
    };
    let held = |name: &str, set: &str| {
        format!("[constraints.{name}]\nset = \"{set}\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n")
    };
    body("low", 0.0, 0.0) + &body("up", 0.03, 0.05) + &held("bottom", "low.ymin") + &held("top", "up.ymax") + joint
}

fn check(name: &str, joint: &str, limit: f64) {
    let joint = joint.replace("BOTH", "surfaces = [\"low.ymax\", \"up.ymin\"]");
    let text = boxes(&joint);
    let start = Instant::now();
    let case = SolidCase::parse_toml_in(&text, Path::new(".")).unwrap();
    let setup = case.build().unwrap_or_else(|d| panic!("{d:#?}"));
    let built = start.elapsed().as_secs_f64();
    let cost = Cost::counted(&setup).unwrap();
    let time = start.elapsed().as_secs_f64();
    let nodes = setup.model.mesh().nodes().len();
    println!("{name}: {nodes} nodes, built in {built:.1} s, with the estimate {time:.1} s (limit {limit} s)");
    println!("{} bytes", cost.memory_bytes);
    assert_eq!(nodes, 87_846);
    assert!(cfg!(debug_assertions) || time <= limit, "{name}: {time:.1} s");
}

#[test]
fn t1_a_contact() {
    check("T1", "[contacts.j]\nBOTH\ninterference = 1.0e-6\n", 30.0);
}

#[test]
fn t2_a_tie_with_a_wide_tolerance() {
    let tie = "[ties.j]\nBOTH\nmethod = \"node_to_surface\"\ntolerance = 0.05\n";
    check("T2", tie, 15.0);
}
