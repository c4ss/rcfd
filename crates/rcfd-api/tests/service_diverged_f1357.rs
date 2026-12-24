//! F-1357 (ADR 1436): a run of the service that diverged is reported as diverged: state `failed` with the message, `diverged: true`
//! in the status and in the `error` event. Rows V1 to V6, with the limits registered in ADR 1436 before this file existed. The
//! cases are templates, so `rules_w19c` E2 does not evaluate them.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

/// The lid-driven cavity of `divergence_guard_w32c.rs` with the lines `solver`.
fn cavity(solver: &str) -> String {
    format!(
        r#"[mesh]
generator = "cavity_2d"
nx = 12
ny = 12
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
convection = "upwind"
{solver}"#
    )
}

/// PISO to `end` in steps of 0.05; with `accelerating` the lid gets faster and faster from step 4 on until the Courant guard trips.
fn piso(end: f64, accelerating: bool) -> String {
    let text = cavity(&format!(
        "algorithm = \"piso\"\ndivergence_courant_limit = 50.0\ndt = 0.05\nend_time = {end:?}\n"
    ));
    if !accelerating {
        return text;
    }
    text.replace(
        "velocity_value = [1.0, 0.0, 0.0]",
        "velocity_expression_x = \"1 [m/s] * (1 + 1e4 * max(t / 1 [s] - 0.16, 0))\"",
    )
}

/// A turning rotor, with the lines `more` at the end of the solver table.
fn annulus(more: &str) -> String {
    format!(
        r#"[mesh]
generator = "annulus_3d_cylindrical_interface"
nx = 48
nx_right = 40
ny = 6
ny_right = 6
nz = 1
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
[mesh.sliding]
angular_velocity = 0.5
[physics]
nu = 0.01
[initial]
velocity_expression_x = "-0.2 [1/s] * y"
velocity_expression_y = "0.2 [1/s] * x"
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
algorithm = "piso"
dt = 0.02
end_time = 0.1
{more}"#
    )
}

/// The steady cavity with an iteration limit it does not converge within.
fn steady(iterations: usize, more: &str) -> String {
    cavity(&format!(
        "algorithm = \"simplec\"\nmax_iterations = {iterations}\ntolerance_u = 1e-14\ntolerance_p = 1e-14\n{more}"
    ))
}

fn service() -> Arc<Service> {
    Service::new(ServiceConfig::default())
}

fn call(svc: &Arc<Service>, m: &str, p: Value) -> Value {
    svc.call(m, &p).unwrap_or_else(|e| panic!("{m}: {e:?}"))
}

fn open(svc: &Arc<Service>, text: &str) -> Value {
    call(svc, "session.create", json!({ "toml": text }))["session"].clone()
}

fn wait(svc: &Arc<Service>, s: &Value) -> Value {
    call(svc, "run.wait", json!({"session": s, "timeout_ms": 120_000}))
}

fn events(svc: &Arc<Service>, s: &Value) -> Vec<Value> {
    let r = call(svc, "events.poll", json!({"after": 0, "session": s, "limit": 5000}));
    r["events"].as_array().unwrap().clone()
}

/// What `runctl::drive` says of the same text: state, reason and steps.
fn driven(text: &str) -> (String, String, usize) {
    let sim = Simulation::new(&Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"))).unwrap();
    let out = runctl::drive(&Mutex::new(sim), &RunOptions::default(), &|| false, &mut |_| {});
    (out.state.to_string(), out.reason, out.iterations as usize)
}

/// The session ended with the error `message`, diverged or not, and says so once in the state, in the status and in an event.
fn ended(svc: &Arc<Service>, s: &Value, r: &Value, message: &str, diverged: bool) {
    println!("{} diverged {}: {}", r["state"], r["diverged"], r["error"]);
    let flag = if diverged { json!(true) } else { Value::Null };
    assert_eq!((&r["state"], &r["error"]), (&json!("failed"), &json!(message)), "{r}");
    assert_eq!((&r["diverged"], &r["converged"]), (&flag, &Value::Null), "{r}");
    let all = events(svc, s);
    let last = all.last().unwrap();
    assert_eq!(
        (&last["kind"], &last["data"]["message"]),
        (&json!("error"), &json!(message))
    );
    assert_eq!(last["data"]["diverged"], flag, "{last}");
    let of = |k: &str| all.iter().filter(|e| e["kind"] == k).count();
    assert_eq!((of("error"), of("finished"), of("chunk_done")), (1, 0, 0), "{all:?}");
}

fn tripping() -> [String; 2] {
    [piso(1.0, true), annulus("divergence_courant_limit = 1e-3\n")]
}

#[test]
fn v1_a_run_whose_guard_trips_is_diverged() {
    for text in tripping() {
        let (state, reason, steps) = driven(&text);
        assert!(
            state == "diverged" && reason.contains("divergence guard"),
            "{state}: {reason}"
        );
        println!("guard after {steps}");
        let svc = service();
        let s = open(&svc, &text);
        call(&svc, "run.start", json!({ "session": s }));
        ended(&svc, &s, &wait(&svc, &s), &reason, true);
        assert_eq!(call(&svc, "session.list", json!({}))["sessions"][0]["state"], "failed");
    }
}

#[test]
fn v2_also_in_the_last_step_allowed_and_step_by_step() {
    for text in tripping() {
        let (_, reason, steps) = driven(&text);
        let svc = service();
        let s = open(&svc, &text);
        call(&svc, "run.start", json!({"session": s, "max_steps": steps}));
        ended(&svc, &s, &wait(&svc, &s), &reason, true);
        let s = open(&svc, &text);
        let r = call(&svc, "run.step", json!({"session": s, "count": steps + 3}));
        ended(&svc, &s, &r, &reason, true);
    }
}

#[test]
fn v3_the_steady_guard_and_run_headless() {
    let svc = service();
    // relaxation factors at which a steady run blows up
    let wild = steady(400, "alpha_u = 1.0\nalpha_p = 1.0\n")
        .replace("\"simplec\"", "\"simple\"")
        .replace("nu = 0.01", "nu = 1e-5");
    let (state, reason, _) = driven(&wild);
    assert!(
        state == "diverged" && reason.contains("steady divergence guard"),
        "{state}: {reason}"
    );
    let s = open(&svc, &wild);
    call(&svc, "run.start", json!({ "session": s }));
    ended(&svc, &s, &wait(&svc, &s), &reason, true);
    let text = &tripping()[0];
    let (_, reason, _) = driven(text);
    let s = open(&svc, text);
    let r = call(&svc, "run.headless", json!({ "session": s }));
    assert_eq!(
        (&r["outcome"]["state"], &r["outcome"]["exit_code"]),
        (&json!("diverged"), &json!(6))
    );
    ended(&svc, &s, &r["status"], &reason, true);
}

#[test]
fn v4_a_failure_that_is_no_divergence_is_failed_only() {
    // the light free rotor of `approved_keys_f1306.rs` row C3, whose coupling does not converge within its cap
    let motion = "[motions.rotor]\nkind = \"solved\"\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\ninertia = 0.01\n\
                  [motions.rotor.initial]\nangular_velocity = 1.0\n[motions.rotor.coupling]\nscheme = \"implicit\"\n\
                  torque_scale = 1.0\nrelaxation = \"fixed\"\nfirst_factor = 1.0\nmax_iterations = 5\n";
    let text = annulus(motion)
        .replace(
            "angular_velocity = 0.5\n",
            "motion = \"rotor\"\nrotor_walls = \"rotating\"\n",
        )
        .replace("nu = 0.01", "nu = 1.0")
        .replace("dt = 0.02", "dt = 0.005");
    let (state, reason, _) = driven(&text);
    assert_eq!(state, "failed", "{reason}");
    let svc = service();
    let s = open(&svc, &text);
    call(&svc, "run.start", json!({ "session": s }));
    ended(&svc, &s, &wait(&svc, &s), &reason, false);
    let s = open(&svc, &text);
    let r = call(&svc, "run.step", json!({"session": s, "count": 5}));
    ended(&svc, &s, &r, &reason, false);
}

/// 200 runs each of a case that finishes and one that diverges: the event is there when `run.wait` returns, and the state is the
/// new one when the event comes.
#[test]
fn v5_the_state_and_its_event_change_together() {
    let mut misses = [0; 2];
    for (text, kind, state) in [
        (piso(0.05, false), "finished", "finished"),
        (
            piso(0.05, false).replace("limit = 50.0", "limit = 1e-3"),
            "error",
            "failed",
        ),
    ] {
        let svc = service();
        for _ in 0..200 {
            let s = open(&svc, &text);
            let from = call(&svc, "events.poll", json!({"after": 0, "session": s, "limit": 5000}))["next"].clone();
            let (watcher, id) = (svc.clone(), s.clone());
            let seen = std::thread::spawn(move || {
                let mut after = from;
                loop {
                    let p = json!({"after": after, "session": id, "timeout_ms": 10_000});
                    let r = call(&watcher, "events.poll", p);
                    if r["events"].as_array().unwrap().iter().any(|e| e["kind"] == kind) {
                        return call(&watcher, "run.status", json!({ "session": id }))["state"].clone();
                    }
                    after = r["next"].clone();
                }
            });
            call(&svc, "run.start", json!({ "session": s }));
            assert_eq!(wait(&svc, &s)["state"], state);
            misses[0] += usize::from(events(&svc, &s).last().unwrap()["kind"] != kind);
            misses[1] += usize::from(seen.join().unwrap() != state);
            call(&svc, "session.close", json!({ "session": s }));
        }
    }
    println!(
        "V5 misses: no event at the state {}, old state at the event {}",
        misses[0], misses[1]
    );
    assert_eq!(misses, [0, 0]);
}

/// Six runs that end well: status, events and log.
#[test]
fn v6_a_run_that_ends_well_keeps_its_answer() {
    let mut table = String::new();
    let converging = steady(2000, "").replace("1e-14", "1e-4");
    let end = |state: &str, converged: Value| (json!(state), converged);
    for (what, text, method, p, want) in [
        (
            "end time",
            piso(0.2, false),
            "run.start",
            json!({}),
            end("finished", json!(true)),
        ),
        (
            "rotor",
            annulus(""),
            "run.start",
            json!({}),
            end("finished", json!(true)),
        ),
        (
            "converged",
            converging,
            "run.start",
            json!({}),
            end("finished", json!(true)),
        ),
        (
            "limit",
            steady(5, ""),
            "run.start",
            json!({}),
            end("finished", json!(false)),
        ),
        (
            "chunk",
            steady(9, ""),
            "run.start",
            json!({"max_steps": 4}),
            end("ready", Value::Null),
        ),
        (
            "by step",
            piso(0.2, false),
            "run.step",
            json!({"count": 9}),
            end("finished", json!(true)),
        ),
    ] {
        let svc = service();
        let s = open(&svc, &text);
        let mut p = p;
        p["session"] = s.clone();
        call(&svc, method, p);
        let r = wait(&svc, &s);
        assert_eq!((r["state"].clone(), r["converged"].clone()), want, "{what}: {r}");
        assert!(r["diverged"].is_null() && r["error"].is_null(), "{what}: {r}");
        // one moment for the last event of a program that sends it after the state
        std::thread::sleep(std::time::Duration::from_millis(50));
        let log = call(&svc, "log.tail", json!({"session": s, "lines": 2000}));
        table += &format!("{what}\n{r}\n{}\n{log}\n", json!(events(&svc, &s)));
    }
    // F1357_DUMP=<file> writes the answers, for the comparison with another build
    if let Ok(f) = std::env::var("F1357_DUMP") {
        std::fs::write(f, table).unwrap();
    }
}
