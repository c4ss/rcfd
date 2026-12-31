//! F-1590 (ADR 1672): `simple` with `solver.alpha_p` at its default of 1. The warning SV319 (W1), its silence where the evidence
//! ends (W2), its truth (W3) and the way out that it names (W4). S1 only prints. The case is a template, so `rules_w19c` E2 does not
//! evaluate it.

use rcfd_api::case::Case;
use rcfd_api::rules::{check_case, RuleDiagnostic, Severity};
use rcfd_api::sim::Simulation;

const LID: &str = "velocity_value = [1.0, 0.0, 0.0]";
const REST: &str = "velocity_value = [0.0, 0.0, 0.0]";
const PAIR: &str = "algorithm = \"simple\"\nalpha_u = 0.7\nalpha_p = 0.3\n";

/// The lid cavity S2 of ADR 0077.
fn cavity(lid: &str, solver: &str, tables: &str) -> Case {
    let text = format!(
        r#"
[mesh]
generator = "cavity_2d"
nx = 12
ny = 12
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
{lid}
[boundaries.walls]
velocity = "fixed"
[solver]
convection = "upwind"
max_iterations = 3000
{solver}
{tables}
"#
    );
    Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// The uniform stream of ADR 0042 between walls that move with `wall`.
fn stream(wall: f64) -> Case {
    let text = format!(
        r#"
[mesh]
generator = "channel_2d"
nx = 12
ny = 4
[physics]
nu = 0.001
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.inlet]
velocity = "fixed"
{LID}
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "fixed"
velocity_value = [{wall:?}, 0.0, 0.0]
[solver]
algorithm = "simple"
"#
    );
    Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn found(case: &Case) -> Vec<RuleDiagnostic> {
    let mut d = check_case(case, None);
    d.retain(|d| d.id == "SV319");
    d
}

const SIMPLE: &str = "algorithm = \"simple\"\n";
const TURNING: &str = "[sources.f]\ntype = \"rotating_frame\"\nangular_velocity = 1.0\n";

#[test]
fn w1_simple_at_the_defaults_warns() {
    let rows = [
        ("defaults", cavity(LID, SIMPLE, "")),
        ("written", cavity(LID, &format!("{SIMPLE}alpha_p = 1.0"), "")),
        ("alpha_u 1", cavity(LID, &format!("{SIMPLE}alpha_u = 1.0"), "")),
        ("expression", cavity("velocity_expression_x = \"1 [m/s]\"", SIMPLE, "")),
        ("source", cavity(REST, SIMPLE, TURNING)),
        ("walls at rest", stream(0.0)),
    ];
    for (name, case) in rows {
        let d = found(&case);
        assert_eq!(d.len(), 1, "W1 {name}: {d:?}");
        println!("W1 {name}: {}", d[0].message);
        assert_eq!(
            (d[0].severity, d[0].path.as_str()),
            (Severity::Warning, "solver.alpha_p")
        );
        for word in ["solver.alpha_u = 0.7", "solver.alpha_p = 0.3", "\"simplec\""] {
            assert!(d[0].message.contains(word), "W1 {name}: {word}");
        }
    }
}

#[test]
fn w2_silent_where_nothing_is_known_against_it() {
    let with = |more: &str| cavity(LID, &format!("{SIMPLE}{more}"), "");
    let rows = [
        ("alpha_p 0.3", with("alpha_p = 0.3")),
        ("alpha_u 0.7", with("alpha_u = 0.7")),
        (
            "frozen",
            cavity(
                LID,
                &format!("{SIMPLE}frozen_flow = true"),
                "[energy]\nenabled = true\nbuoyancy = false",
            ),
        ),
        ("pseudo-time", with("pseudo_mode = \"physical\"\npseudo_dt = 0.1")),
        ("simplec", cavity(LID, "algorithm = \"simplec\"", "")),
        (
            "piso",
            cavity(LID, "algorithm = \"piso\"\ndt = 0.01\nend_time = 0.1", ""),
        ),
        ("at rest", cavity(REST, SIMPLE, "")),
        ("uniform stream", stream(1.0)),
    ];
    for (name, case) in rows {
        let d = found(&case);
        assert!(d.is_empty(), "W2 {name}: {d:?}");
    }
}

/// The run after at most `n` iterations; ends when the guard says that it diverged.
fn run(solver: &str, n: usize) -> Simulation {
    let mut s = Simulation::new(&cavity(LID, solver, "")).unwrap_or_else(|e| panic!("{e:?}"));
    while s.iteration() < n && !s.diverged() && !s.is_converged() {
        s.step();
    }
    println!(
        "{solver:?}: {} iterations, converged {}, diverged {}",
        s.iteration(),
        s.is_converged(),
        s.diverged()
    );
    s
}

#[test]
fn w3_it_does_run_away() {
    assert!(
        run(SIMPLE, 60).diverged(),
        "simple settles at the defaults now: SV319 and ADR 1672 need another look"
    );
}

#[test]
fn w4_the_pair_of_the_message_settles() {
    assert!(run(PAIR, 3000).is_converged());
}

#[test]
fn s1_a_lower_alpha_u_is_only_printed() {
    for alpha_u in [0.8, 0.7, 0.6, 0.5] {
        run(&format!("{SIMPLE}alpha_u = {alpha_u:?}\n"), 400);
    }
}
