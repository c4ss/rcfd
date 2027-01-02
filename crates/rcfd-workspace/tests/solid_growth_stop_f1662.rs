//! F-1662 (ADR 1744) S3: a project run of `[growth]` that is stopped ends after a round, with its files and a reason that
//! names the round.

#[path = "../../rcfd-api/tests/holed_plate/mod.rs"]
mod holed_plate;

use holed_plate::{case, folder, WIDE};
use serde_json::Value;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn s3_a_stopped_project_run_has_its_files() {
    let dir = folder("project", WIDE);
    let more = "[growth]\nsurface = \"hole\"\nrounds = 1000\neven_within = 1e-6\n";
    std::fs::write(dir.join("case.snapshot"), case([2.0e6, 1.0e6], more)).unwrap();
    let mut run = Command::new(env!("CARGO_BIN_EXE_rcfd-solid-run"))
        .current_dir(&dir)
        .args(["run", "case.snapshot", "--case-dir", ".", "--out", "output"])
        .args(["--status-file", "status.jsonl", "--stop-file", "cancel"])
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let events = || -> Vec<Value> {
        let text = std::fs::read_to_string(dir.join("status.jsonl")).unwrap_or_default();
        text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
    };
    let begun = Instant::now();
    let told = |e: &Value| e["event"] == "solve" && e["stage"] == "growth" && e["round"].as_u64() >= Some(2);
    while !events().iter().any(told) {
        assert!(run.try_wait().unwrap().is_none(), "ended early: {:?}", events().last());
        assert!(begun.elapsed() < Duration::from_secs(600), "no second round");
        std::thread::sleep(Duration::from_millis(20));
    }
    std::fs::write(dir.join("cancel"), "").unwrap();
    let code = run.wait().unwrap().code();
    let all = events();
    let end = all.last().unwrap();
    println!("S3 {end}");
    assert_eq!(code, Some(i32::from(rcfd_api::runctl::exit::INTERRUPTED)));
    let read = |name: &str| std::fs::read(dir.join("output").join(name)).unwrap();
    let report: Value = serde_json::from_slice(&read("r.json")).unwrap();
    let round = report["growth"]["rounds"].as_u64().unwrap();
    assert_eq!(report["growth"]["ended"], "stopped");
    assert_eq!(end["state"], "interrupted");
    let reason = format!("stop requested; the files of round {round} of 1000 are written");
    assert_eq!(end["reason"], reason.as_str());
    let state = read("growth.state");
    let line = state.iter().position(|&b| b == b'\n').unwrap();
    let head: Value = serde_json::from_slice(&state[..line]).unwrap();
    assert_eq!(head["round"], round);
    assert_eq!(state.len() - line - 1, 24 * head["nodes"].as_u64().unwrap() as usize);
    assert!(String::from_utf8(read("r.vtu"))
        .unwrap()
        .trim_end()
        .ends_with("</VTKFile>"));
    assert!(!read("growth.rcfdmesh").is_empty());
}
