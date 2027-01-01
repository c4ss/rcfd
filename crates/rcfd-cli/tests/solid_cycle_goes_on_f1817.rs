//! F-1817 (ADR 1873), check B4: `rcfd solid` is stopped in the third pass of a cycle and goes on from the file that it left.
//! The result has the bytes of a run without a stop.

#[path = "../../rcfd-api/tests/creeping_bar/mod.rs"]
mod creeping_bar;

use creeping_bar::{bar, never};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn folder() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1817_cli");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn rcfd(dir: &Path, out: &str, more: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    c.current_dir(dir).args(["solid", "case.toml", "--out", out]).args(more);
    c
}

#[test]
fn b4_a_stop_in_pass_3_and_on_to_pass_6() {
    let dir = folder();
    std::fs::write(dir.join("case.toml"), bar(220, &never(6))).unwrap();
    let whole = rcfd(&dir, "whole", &[]).output().unwrap();
    assert_eq!(whole.status.code(), Some(5));
    let mut run = rcfd(&dir, "stopped", &["--stop-file", "stop"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = Vec::new();
    for line in BufReader::new(run.stderr.take().unwrap()).lines().map_while(Result::ok) {
        if line.contains("pass 3, state") && !dir.join("stop").exists() {
            std::fs::write(dir.join("stop"), "").unwrap();
        }
        lines.push(line);
    }
    let code = run.wait().unwrap().code();
    let said = lines.last().unwrap();
    println!("B4 {said}");
    assert_eq!(code, Some(7));
    assert!(lines
        .iter()
        .any(|l| l.contains("NOT REPEATED") && l.contains("--continue-from")));
    let state = dir.join("stopped").join("restart.rcfd");
    let more = rcfd(&dir, "more", &["--continue-from", state.to_str().unwrap()])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&more.stderr).into_owned();
    assert_eq!(more.status.code(), Some(5), "{said}");
    let begun = said.lines().find(|l| l.contains("goes on after pass")).unwrap();
    println!("B4 {begun}");
    // the pass may end before the file is seen
    assert!(
        ["pass 3 ", "pass 4 ", "pass 5 "].iter().any(|p| begun.contains(p)),
        "stopped too late"
    );
    let vtu = |out: &str| std::fs::read(dir.join(out).join("r.vtu")).unwrap();
    assert!(vtu("more") == vtu("whole"), "other bytes");
    let every = rcfd(&dir, "every", &["--checkpoint", "state", "--checkpoint-every", "5"])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&every.stderr).into_owned();
    println!("B6 {said}");
    assert!(every.status.code() == Some(2) && said.contains("after every pass"));
}
