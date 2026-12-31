//! F-1623, ADR 1704 amendments 3 and 4: a run in time with `fluid.convective_diagonal = "kept"` says when its steps lag. Checks H1
//! to H6, H8 and H9 with the limits registered there before the code; H7 is in `rcfd-mcp`, `kept_in_time_f1623`. The case is the
//! Couette flow of `transient_variable_density.rs`, whose ends take gas in at a zero-gradient temperature. The planted fault is the
//! mutation patch beside this file.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::sync::Mutex;

const TELLS: &str = "The values in time are not to be used until this is gone";

/// `inner` iterations a step at most, steps of `dt` up to `end`.
fn couette(diagonal: &str, inner: usize, tolerance: f64, dt: f64, end: f64) -> String {
    format!(
        r#"
[mesh]
generator = "box_2d"
nx = 4
ny = 40
lx = 0.004
ly = 0.01
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = 1.4
viscosity = 1.8e-5
conductivity = 0.026
reference_pressure = 101325.0
{diagonal}
inner_iterations = {inner}
inner_tolerance = {tolerance:e}
[energy]
enabled = true
relax = 1.0
viscous_heating = true
[initial]
velocity_expression_x = "100 [m/s] * y / 0.01 [m]"
temperature = 300.0
pressure = 101325.0
[boundaries.xmin]
velocity = "fixed"
velocity_expression_x = "100 [m/s] * y / 0.01 [m]"
[boundaries.xmax]
velocity = "fixed"
velocity_expression_x = "100 [m/s] * y / 0.01 [m]"
[boundaries.ymin]
velocity = "fixed"
temperature = "fixed"
temperature_value = 300.0
[boundaries.ymax]
velocity = "fixed"
velocity_value = [100.0, 0.0, 0.0]
temperature = "fixed"
temperature_value = 300.0
[solver]
algorithm = "pimple"
time_scheme = "bdf2"
dt = {dt:e}
end_time = {end:e}
alpha_u = 0.9
alpha_p = 1.0
momentum_rel_tol = 1e-10
momentum_max_iter = 2000
pressure_rel_tol = 1e-10
pressure_max_iter = 20000
"#
    )
}

const KEPT: &str = "convective_diagonal = \"kept\"";

struct Run {
    out: RunOutcome,
    events: Vec<Value>,
    sim: Simulation,
}

impl Run {
    fn new(text: &str) -> Run {
        let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
        let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}")));
        let mut events = Vec::new();
        let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| events.push(e.clone()));
        Run {
            out,
            events,
            sim: sim.into_inner().unwrap(),
        }
    }

    fn said(&self) -> Vec<&Value> {
        let held = |e: &&Value| e["event"] == "warning" && e["kind"] == "held_back";
        self.events.iter().filter(held).collect()
    }

    /// Largest rise of the temperature above the wall, K.
    fn rise(&self) -> f64 {
        self.sim.field("T").unwrap().iter().fold(f64::MIN, |a, &t| a.max(t)) - 300.0
    }

    /// Nothing said anywhere.
    fn quiet(&self) -> bool {
        let finish = self.events.iter().find(|e| e["event"] == "finish").unwrap();
        self.said().is_empty()
            && finish.get("held_back").is_none()
            && self.sim.status_json().get("held_back").is_none()
            && !self.out.reason.contains(TELLS)
    }
}

#[test]
fn h1_a_run_that_lags_says_so_once_and_counts_at_the_end() {
    let r = Run::new(&couette(KEPT, 40, 1e-10, 0.5, 20.0));
    let said = r.said();
    println!(
        "H1 {}\nH1 {}\nH1 rise {:.4}",
        said[0]["message"],
        r.out.reason,
        r.rise()
    );
    assert_eq!(said.len(), 1, "H1: {said:?}");
    assert_eq!(said[0]["first_step"], 1);
    let finish = r.events.iter().find(|e| e["event"] == "finish").unwrap();
    let status = r.sim.status_json();
    for v in [&finish["held_back"], &status["held_back"]] {
        assert!(v["steps"].as_u64().unwrap() >= 10, "H1: {v}");
        assert_eq!((&v["quantity"], &v["unit"]), (&json!("temperature"), &json!("K")));
        assert!(
            r.out.reason.contains(v["message"].as_str().unwrap()),
            "H1: {}",
            r.out.reason
        );
    }
    assert!(r.out.reason.contains(TELLS) && r.out.reason.contains("fluid.inner_iterations"));
    assert_eq!((r.out.state, r.out.exit_code), ("finished", 0));
}

#[test]
fn h2_a_run_whose_end_looks_right_warns_when_its_time_is_wrong() {
    let kept = Run::new(&couette(KEPT, 40, 1e-10, 5e-3, 0.5));
    let net = Run::new(&couette("", 40, 1e-10, 5e-3, 0.5));
    println!("H2 rise {:.4}, net {:.4}; {}", kept.rise(), net.rise(), kept.out.reason);
    assert_eq!(kept.said().len(), 1);
    assert!(kept.rise() < 0.5 * net.rise(), "H2: {} {}", kept.rise(), net.rise());
}

#[test]
fn h3_a_run_that_is_right_in_time_is_quiet() {
    for (inner, dt, end) in [(40, 5e-5, 0.02), (400, 5e-4, 0.1)] {
        let kept = Run::new(&couette(KEPT, inner, 1e-10, dt, end));
        let net = Run::new(&couette("", inner, 1e-10, dt, end));
        let off = (kept.rise() / net.rise() - 1.0).abs();
        println!("H3 {inner} {dt}: off by {off:.2e} (limit 5e-3); {}", kept.out.reason);
        assert!(kept.quiet(), "H3 {inner} {dt}: {}", kept.out.reason);
        assert!(off <= 5e-3, "H3 {inner} {dt}: {off:e}");
    }
}

#[test]
fn h4_net_says_nothing() {
    let r = Run::new(&couette("convective_diagonal = \"net\"", 40, 1e-10, 0.5, 20.0));
    println!("H4 {}, rise {:.4}", r.out.reason, r.rise());
    assert!(r.quiet(), "H4: {}", r.out.reason);
}

#[test]
fn h5_a_session_says_it_too() {
    let svc = Service::new(ServiceConfig::default());
    let call = |method: &str, p: Value| {
        svc.call(method, &p)
            .unwrap_or_else(|e| panic!("{method}: {}", e.message))
    };
    let id = call("session.create", json!({"toml": couette(KEPT, 40, 1e-10, 0.5, 2.0)}))["session"].clone();
    let status = call("run.step", json!({"session": id, "count": 4}));
    let held = &status["simulation"]["held_back"];
    println!("H5 {held}");
    assert_eq!(held["steps"], 4, "H5: {status}");
    assert!(held["message"].as_str().unwrap().contains(TELLS));
    let events = call("events.poll", json!({"session": id, "since": 0}));
    let list = events["events"].as_array().unwrap_or_else(|| panic!("{events}"));
    let n = list.iter().filter(|e| e.to_string().contains("\"held_back\"")).count();
    assert_eq!(n, 1, "H5: {events}");
}

#[test]
fn h6_the_inner_loop_does_not_stop_on_a_small_change() {
    let kept = Run::new(&couette(KEPT, 400, 1e-7, 5e-4, 0.1));
    let net = Run::new(&couette("", 400, 1e-10, 5e-4, 0.1));
    let off = (kept.rise() / net.rise() - 1.0).abs();
    println!("H6 off by {off:.2e} (limit 1e-2); {}", kept.out.reason);
    assert!(off <= 1e-2, "H6: {off:e}");
}

#[test]
fn h8_a_loose_tolerance_does_not_hide_the_lag() {
    let r = Run::new(&couette(KEPT, 40, 1e-5, 5e-4, 0.1));
    println!("H8 rise {:.4}; {}", r.rise(), r.out.reason);
    assert_eq!(r.said().len(), 1, "H8: {}", r.out.reason);
}

#[test]
fn h9_a_steady_state_is_quiet() {
    let text = couette(KEPT, 400, 1e-8, 5e-4, 0.05).replace("viscous_heating = true", "viscous_heating = false");
    let r = Run::new(&text);
    println!("H9 {}, rise {:.1e}", r.out.reason, r.rise());
    assert!(r.quiet(), "H9: {}", r.out.reason);
}
