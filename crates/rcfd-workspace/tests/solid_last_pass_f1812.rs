//! F-1812 (ADR 1868) check F: a project run of a cycle of states that does not repeat ends as not converged with its files; a
//! stopped one ends after its pass, with its files and a reason that names the pass.

#[path = "../../rcfd-api/tests/creeping_bar/mod.rs"]
mod creeping_bar;

use creeping_bar::{bar, never};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn folder(tag: &str, text: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1812").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("case.snapshot"), text).unwrap();
    dir
}

fn start(dir: &Path) -> std::process::Child {
    Command::new(env!("CARGO_BIN_EXE_rcfd-solid-run"))
        .current_dir(dir)
        .args(["run", "case.snapshot", "--case-dir", ".", "--out", "output"])
        .args(["--status-file", "status.jsonl", "--stop-file", "cancel"])
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

fn events(dir: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(dir.join("status.jsonl")).unwrap_or_default();
    text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

fn passes(dir: &Path) -> Value {
    let text = std::fs::read_to_string(dir.join("output").join("r.json")).unwrap();
    serde_json::from_str::<Value>(&text).unwrap()["passes"].clone()
}

#[test]
fn f_a_run_that_does_not_repeat_is_not_converged() {
    let dir = folder("never", &bar(22, &never(2)));
    let code = start(&dir).wait().unwrap().code();
    let all = events(&dir);
    let end = all.last().unwrap();
    println!("F {end}");
    assert_eq!(code, Some(5));
    assert_eq!((&end["state"], &end["exit_code"]), (&"not_converged".into(), &5.into()));
    assert!(end["reason"].as_str().unwrap().contains("NOT REPEATED"));
    assert_eq!(passes(&dir)["ended"], "max_passes");
}

#[test]
fn f_a_stopped_run_has_the_files_of_its_pass() {
    let dir = folder("stopped", &bar(220, &never(1000)));
    let mut run = start(&dir);
    let begun = Instant::now();
    let in_pass = |e: &Value| e["stage"].as_str().is_some_and(|s| s.starts_with("pass "));
    while !events(&dir).iter().any(in_pass) {
        assert!(
            run.try_wait().unwrap().is_none(),
            "ended early: {:?}",
            events(&dir).last()
        );
        assert!(begun.elapsed() < Duration::from_secs(600), "no pass");
        std::thread::sleep(Duration::from_millis(10));
    }
    std::fs::write(dir.join("cancel"), "").unwrap();
    let code = run.wait().unwrap().code();
    let all = events(&dir);
    let (end, p) = (all.last().unwrap(), passes(&dir));
    println!("F {end}\n{p:#}");
    assert_eq!(code, Some(7));
    assert_eq!(end["state"], "interrupted");
    assert!(all.iter().any(|e| e["event"] == "stopping"));
    assert_eq!(p["ended"], "stopped");
    let reason = format!("stop requested; the files of pass {} are written", p["number"]);
    assert!(end["reason"].as_str().unwrap().starts_with(&reason));
}
