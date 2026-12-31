//! F-1663 (ADR 1745) R3: a project run of `[layout]` that is stopped ends after a round, with its files written and a reason
//! that names the round; a second run goes on from its state.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const CASE: &str = r#"
[mesh]
lengths = [0.024, 0.012, 0.012]
divisions = [24, 12, 12]

[materials.steel]
youngs_modulus = 200e9
poisson_ratio = 0.3

[constraints.wall]
set = "xmin"
components = ["x", "y", "z"]

[loads.push]
kind = "surface_force"
set = "xmax"
force = [0.0, 0.0, -100.0]

[layout]
volume_share = 0.4
smallest_wall = 0.003
rounds = 1000
"#;

fn launch(dir: &Path, case_dir: &Path, text: &str) -> Child {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("case.snapshot"), text).unwrap();
    Command::new(env!("CARGO_BIN_EXE_rcfd-solid-run"))
        .arg("run")
        .arg(dir.join("case.snapshot"))
        .arg("--case-dir")
        .arg(case_dir)
        .arg("--out")
        .arg(dir.join("output"))
        .arg("--status-file")
        .arg(dir.join("status.jsonl"))
        .arg("--stop-file")
        .arg(dir.join("cancel"))
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

/// Stops the run once its events tell of `round`; its exit code and its events.
fn stop_after(mut run: Child, dir: &Path, round: u64) -> (i32, Vec<Value>) {
    let events = || -> Vec<Value> {
        let text = std::fs::read_to_string(dir.join("status.jsonl")).unwrap_or_default();
        text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
    };
    let begun = Instant::now();
    while !events().iter().any(|e| e["round"].as_u64() >= Some(round)) {
        assert!(run.try_wait().unwrap().is_none(), "ended early: {:?}", events().last());
        assert!(begun.elapsed() < Duration::from_secs(600), "no round {round}");
        std::thread::sleep(Duration::from_millis(20));
    }
    std::fs::write(dir.join("cancel"), "").unwrap();
    let code = run.wait().unwrap().code().unwrap();
    (code, events())
}

/// The round of the report, after a look at the files and the reason.
fn whole(dir: &Path, code: i32, events: &[Value]) -> u64 {
    assert_eq!(code, i32::from(rcfd_api::runctl::exit::INTERRUPTED));
    let end = events.last().unwrap();
    let out = dir.join("output");
    let read = |name: &str| std::fs::read(out.join(name)).unwrap();
    let report: Value = serde_json::from_slice(&read("report.json")).unwrap();
    let round = report["layout"]["rounds"].as_u64().unwrap();
    println!("R3 {} {}", end["state"], end["reason"]);
    assert_eq!(report["layout"]["ended"], "stopped");
    assert_eq!(end["state"], "interrupted");
    let reason = format!("stop requested; the files of round {round} of 1000 are written");
    assert_eq!(end["reason"], reason.as_str());
    let warnings = report["warnings"].to_string();
    assert!(
        warnings.contains(&format!("stopped after round {round} of 1000")),
        "{warnings}"
    );
    let state = read("layout.state");
    let line = state.iter().position(|&b| b == b'\n').unwrap();
    let head: Value = serde_json::from_slice(&state[..line]).unwrap();
    assert_eq!(head["round"], round);
    assert_eq!(state.len() - line - 1, 8 * (24 * 12 * 12 + 3 * 25 * 13 * 13));
    assert!(String::from_utf8(read("result.vtu"))
        .unwrap()
        .trim_end()
        .ends_with("</VTKFile>"));
    round
}

#[test]
fn r3_a_stopped_run_keeps_its_last_round() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1663-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let first = root.join("first");
    let (code, events) = stop_after(launch(&first, &root, CASE), &first, 3);
    let kept = whole(&first, code, &events);
    assert!(kept >= 3);

    std::fs::copy(first.join("output/layout.state"), root.join("kept.state")).unwrap();
    let on = CASE.replace("rounds = 1000", "rounds = 1000\ncontinue_from = \"kept.state\"");
    let second = root.join("second");
    let (code, events) = stop_after(launch(&second, &root, &on), &second, kept + 2);
    let first_round = events
        .iter()
        .find_map(|e| e["compliance"].as_f64().and(e["round"].as_u64()));
    assert_eq!(first_round, Some(kept + 1), "the first round of the second run");
    assert!(whole(&second, code, &events) >= kept + 2);
}
