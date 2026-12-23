//! F-1315 (ADR 1387): a steady run whose residuals have grown says so. A1 and A2 on the recorded histories of ADR 1377
//! (ignored, the files are not in the repository), A5 and A6 on a small ramp of 60 degrees: `face_flux` takes it to a
//! residual of 1e-7, then the run goes on with `gradient`, which leaves the solution (ADR 0084). The case is a template,
//! so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::residual_growth::GrowthWatch;
use rcfd_api::runctl::{self, exit, RunOptions};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;

const CASE: &str = r#"[mesh]
generator = "@GEN@"
nx = 40
ny = 20
lx = 4.0
ly = 4.46
ramp_angle = 60.0
ramp_start = 2.0

[physics]
nu = 0.5

[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "fixed"

[solver]
algorithm = "simplec"
convection = "upwind"
velocity_correction = "face_flux"
max_iterations = 600
tolerance_u = 1e-7
tolerance_p = 1e-7
"#;

/// The case that settles, and the one that goes on from it; `guard`: `solver.steady_divergence_guard`.
fn settles() -> String {
    CASE.replace("@GEN@", "wedge_2d")
}

fn drifts(guard: &str) -> String {
    settles()
        .replace(
            "\"face_flux\"",
            &format!("\"gradient\"\nsteady_divergence_guard = \"{guard}\""),
        )
        .replace("1e-7", "1e-12")
}

/// A folder with the checkpoint `settled.rcfd`.
fn settled(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rcfd_f1315_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut sim = Simulation::new(&Case::parse_toml(&settles()).unwrap()).unwrap();
    sim.run(600);
    assert!(sim.is_converged() && sim.residual_growth().is_none());
    sim.save_checkpoint(&dir.join("settled.rcfd")).unwrap();
    dir
}

/// Every part of the sentence at the end of the run.
fn said(name: &str, text: &str) {
    for part in [
        "residual has grown: lowest",
        "at iteration",
        "times",
        "are not a solution",
        "solver.velocity_correction = \"face_flux\"",
    ] {
        assert!(text.contains(part), "{name}: no '{part}' in: {text}");
    }
}

fn drive(name: &str, guard: &str) -> (runctl::RunOutcome, Vec<Value>, Simulation) {
    let dir = settled(name);
    let mut sim = Simulation::new(&Case::parse_toml(&drifts(guard)).unwrap()).unwrap();
    sim.load_checkpoint(&dir.join("settled.rcfd")).unwrap();
    let sim = Mutex::new(sim);
    let mut events = Vec::new();
    let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| events.push(e.clone()));
    let _ = std::fs::remove_dir_all(&dir);
    (out, events, sim.into_inner().unwrap())
}

#[test]
fn a5_the_message_is_the_default_and_the_early_stop_an_option() {
    let (out, events, sim) = drive("on", "on");
    println!("A6 drive: {} after {}: {}", out.state, out.iterations, out.reason);
    assert_eq!(
        (out.state, out.exit_code, out.iterations),
        ("not_converged", exit::NOT_CONVERGED, 600)
    );
    said("reason", &out.reason);
    let grown: Vec<&Value> = events.iter().filter(|e| e["kind"] == "residual_growth").collect();
    assert_eq!(grown.len(), 1);
    assert_eq!(grown[0]["event"], "warning");
    let fin = events.last().unwrap();
    let record = &fin["residual_growth"];
    assert_eq!(fin["reason"], json!(out.reason));
    said("record", record["message"].as_str().unwrap());
    assert!(record["factor"].as_f64().unwrap() > 10.0, "{record}");
    said("report page", &sim.html_report().replace("&quot;", "\""));

    let (stop, events, _) = drive("stop", "residual_growth");
    println!("A5: {} after {}: {}", stop.state, stop.iterations, stop.reason);
    assert_eq!((stop.state, stop.exit_code), ("diverged", exit::DIVERGED));
    assert_eq!(json!(stop.iterations), grown[0]["found_at"]);
    said("stop", &stop.reason);
    let d = &events.last().unwrap()["divergence"];
    assert_eq!(
        (&d["kind"], &d["iteration"]),
        (&json!("residual_growth"), &json!(stop.iterations))
    );
    assert!(events.iter().all(|e| e["event"] != "warning"));
}

#[test]
fn a6_the_answers_of_the_service_hold_the_sentence() {
    let dir = settled("service");
    let svc = Service::new(ServiceConfig {
        root: Some(dir.clone()),
        ..ServiceConfig::default()
    });
    let call = |m: &str, p: Value| svc.call(m, &p).unwrap_or_else(|e| panic!("{m}: {e:?}"));
    let open = || call("session.create", json!({"toml": drifts("on")}))["session"].clone();
    // run.headless is the MCP tool run_headless, status.read is read_status_stream
    let s = open();
    let r = call(
        "run.headless",
        json!({"session": s, "continue_from": "settled.rcfd", "status_path": "st.jsonl"}),
    );
    said("run_headless", r["outcome"]["reason"].as_str().unwrap());
    said(
        "its status",
        r["status"]["simulation"]["residual_growth"]["message"]
            .as_str()
            .unwrap(),
    );
    let r = call("status.read", json!({"path": "st.jsonl"}));
    said("read_status_stream", r["reason"].as_str().unwrap());
    // a background run of a session: one step from the checkpoint, then on by itself
    let s = open();
    let r = call(
        "run.headless",
        json!({"session": s, "continue_from": "settled.rcfd", "max_steps": 1}),
    );
    assert!(r["status"]["simulation"].get("residual_growth").is_none(), "{r}");
    call("run.start", json!({"session": s}));
    let r = call("run.wait", json!({"session": s, "timeout_ms": 120_000}));
    assert_eq!(r["state"], "finished", "{r}");
    said(
        "run_status",
        r["simulation"]["residual_growth"]["message"].as_str().unwrap(),
    );
    let log = call("log.tail", json!({"session": s, "lines": 2000})).to_string();
    assert_eq!(log.matches("residual has grown").count(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// `F1315_RECORDS`: a folder of `grown_<run>.csv` and `not_<run>.csv`, lines of iteration, velocity and pressure residual.
#[test]
#[ignore = "record: the residual histories of ADR 1377, which are not in the repository (ADR 1387 A1, A2)"]
fn a1_a2_the_recorded_histories_of_adr_1377() {
    let dir = std::env::var("F1315_RECORDS").expect("F1315_RECORDS");
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    let (mut n, mut wrong) = ([0, 0], Vec::new());
    for f in files {
        let name = f.file_stem().unwrap().to_string_lossy().to_string();
        let (mut watch, mut found) = (GrowthWatch::default(), None);
        for l in std::fs::read_to_string(&f).unwrap().lines() {
            let v: Vec<f64> = l.split(',').map(|x| x.parse().unwrap()).collect();
            if watch.observe(v[0] as usize, v[1], v[2]) {
                let g = watch.found().unwrap();
                found.get_or_insert((g.found_at, g.lowest.1));
            }
        }
        let want = name.starts_with("grown_");
        println!(
            "{name}: found {found:?}; at its end: {:?}",
            watch.found().map(|g| g.message(true))
        );
        n[usize::from(want)] += 1;
        let late = name == "grown_G" && found.is_some_and(|(at, low)| at > low + 300);
        if found.is_some() != want || watch.found().is_some() != want || late {
            wrong.push(name);
        }
    }
    assert_eq!(n, [12, 12]);
    assert!(wrong.is_empty(), "{wrong:?}");
}
