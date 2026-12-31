//! F-1661 (ADR 1743), K11: a project run of a solid case with contacts is cancelled, leaves its state and no result, and
//! `start_run` with `continue_from` ends it, through the real runner.

#[path = "../../rcfd-api/tests/f1643/cases.rs"]
mod cases;
mod f834;

use f834::{call, RunnerProject};
use rcfd_project::RunState;
use serde_json::{json, Value};
use std::time::Duration;

const SAME: f64 = 1e-10;
const WAIT: Duration = Duration::from_secs(300);

#[test]
fn k11_a_cancelled_project_run_is_continued() {
    let mut p = RunnerProject::new("f1661", 3);
    let text = cases::case("F", cases::cells("1"), "condense = \"off\"\nsteps = 2");
    std::fs::write(p.dir.join("cases/joint.toml"), text).unwrap();
    p.serve();
    let ws = p.workspace();
    let run = |args: Value| call(&ws, "start_run", args)["run"].as_str().unwrap().to_string();
    let ended = |id: &str| {
        assert!(
            f834::wait_until(WAIT, || p.status(id).is_some_and(|s| s.state.is_terminal())),
            "run {id} did not end"
        );
        p.status(id).unwrap().state
    };
    let log = |id: &str| std::fs::read_to_string(p.run_dir(id).join("log.txt")).unwrap_or_default();
    let answer = |id: &str| -> Vec<f64> {
        let file = p.run_dir(id).join("output/case.json");
        let r: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        let of = &r["contacts"]["split"];
        let values = [
            &r["displacement"]["max_magnitude"],
            &of["normal_force"],
            &of["largest_slip"],
            &r["preloads"]["bolt"]["force"],
        ];
        values.iter().map(|v| v.as_f64().unwrap()).collect()
    };

    let whole = run(json!({"case": "cases/joint.toml"}));
    assert_eq!(ended(&whole), RunState::Finished, "{}", log(&whole));

    let first = run(json!({"case": "cases/joint.toml"}));
    // within the loads, so that the tightening is taken over whole
    assert!(f834::wait_until(WAIT, || log(&first).contains("under load: load step 1")));
    call(&ws, "cancel_run", json!({"run": first}));
    assert_eq!(ended(&first), RunState::Cancelled, "{}", log(&first));
    let output = p.run_dir(&first).join("output");
    assert!(output.join("restart.rcfd").is_file(), "no state");
    assert!(!output.join("case.json").exists() && !output.join("case.vtu").exists());

    let rest = run(json!({"case": "cases/joint.toml", "continue_from": first}));
    assert_eq!(ended(&rest), RunState::Finished, "{}", log(&rest));
    assert!(
        !log(&rest).contains("tightening: load step"),
        "the tightening was solved again"
    );
    for (k, (a, b)) in answer(&whole).iter().zip(answer(&rest)).enumerate() {
        let off = ((a - b) / a).abs();
        println!("K11 value {k}: {off:.3e} (limit <= {SAME:e})");
        assert!(off <= SAME, "value {k}: {a} and {b}");
    }
}
