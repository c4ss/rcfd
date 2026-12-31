//! F-1639 (ADR 1720 D4), C5 and C4 of a run: the solid driver writes one `solve` event for each iteration of a contact solve
//! into its status stream, and a contact solve without a solution leaves its last state under a name that says so.

use rcfd_workspace::solid_run::main_args;
use serde_json::Value;
use std::path::{Path, PathBuf};

const CASE: &str = r#"
[output]
vtu = "blocks.vtu"
report = "blocks.json"

[bodies.low]
lengths = [0.02, 0.02, 0.01]
divisions = [3, 3, 2]

[bodies.high]
origin = [0.0, 0.0, 0.01]
lengths = [0.02, 0.02, 0.01]
divisions = [2, 2, 2]

[materials.steel]
youngs_modulus = 2.0e11
poisson_ratio = 0.3

[constraints.floor]
set = "low.zmin"
components = ["x", "y", "z"]

[constraints.guide_x]
set = "high.xmin"
components = ["x"]

[constraints.guide_y]
set = "high.ymin"
components = ["y"]

[contacts.between]
surfaces = ["low.zmax", "high.zmin"]
interference = 1e-7

[loads.press]
kind = "traction"
set = "high.zmax"
traction = [2.0e6, 0.0, -1.0e7]
"#;

/// The exit code, the folder and the events of a run of `text`.
fn run(name: &str, text: &str) -> (i32, PathBuf, Vec<Value>) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1639").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let case = dir.join("case.toml");
    std::fs::write(&case, text).unwrap();
    let (out, status) = (dir.join("out"), dir.join("status.jsonl"));
    let mut args = vec!["run".to_string(), case.display().to_string()];
    for (key, path) in [("--case-dir", &dir), ("--out", &out), ("--status-file", &status)] {
        args.extend([key.to_string(), path.display().to_string()]);
    }
    let code = main_args(&args);
    let events = std::fs::read_to_string(&status).unwrap();
    let events = events.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    (code, out, events)
}

#[test]
fn c5_every_iteration_is_an_event_of_the_run() {
    let (code, out, events) = run("ends", CASE);
    println!("{events:#?}");
    assert_eq!(code, 0);
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("blocks.json")).unwrap()).unwrap();
    let step = &report["contact_steps"][0];
    let want = step["iterations"].as_u64().unwrap() + step["solves"].as_u64().unwrap();
    let solves: Vec<&Value> = events.iter().filter(|e| e["event"] == "solve").collect();
    assert_eq!(solves.len() as u64, want);
    let last = solves.last().unwrap();
    assert!(last["residual"].as_f64().unwrap() <= 1e-10, "{last}");
    assert!(last["changed"]["between"]["other_face"].is_u64(), "{last}");
    assert_eq!(events.last().unwrap()["event"], "finish");
}

#[test]
fn c4_a_run_without_a_solution_names_its_last_state() {
    let (code, out, events) = run("fails", &format!("{CASE}\n[contact_solver]\nmax_iterations = 1\n"));
    let reason = events.last().unwrap()["reason"].as_str().unwrap().to_string();
    println!("{reason}");
    assert_eq!(code, 1);
    assert!(reason.contains("not converged in 1 iterations"), "{reason}");
    assert!(reason.contains("NOT a solution"), "{reason}");
    assert!(out.join("blocks.not-a-solution.vtu").exists());
    assert!(!out.join("blocks.vtu").exists() && !out.join("blocks.json").exists());
}
