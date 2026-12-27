// ADR 1601: the record of this file, the primary ADR of its tests.
//! F-1455 (ADR 1601), row R5: a run in time with an outlet in radial equilibrium that the command line stops after 12 steps and
//! continues ends in the files and the report values of the run that was not stopped.

#[path = "../../rcfd-api/tests/f1455/mod.rs"]
mod f1455;

use std::path::{Path, PathBuf};
use std::process::Command;

struct Tmp(PathBuf);

impl Drop for Tmp {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            eprintln!("{}: {e}", self.0.display());
        }
    }
}

/// The result files that hold fields.
fn solution(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let files = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path());
    let mut out: Vec<_> = files
        .filter(|p| p.extension().is_some_and(|x| x == "vtu" || x == "vtk"))
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read(&p).unwrap())
        })
        .collect();
    out.sort();
    out
}

#[test]
fn r5_the_command_line_goes_on_with_a_run_in_time() {
    let d = Tmp(std::env::temp_dir().join(format!("rcfd_f1455_cli_{}", std::process::id())));
    std::fs::create_dir_all(&d.0).unwrap();
    let case = d.0.join("case.toml");
    std::fs::write(&case, f1455::passage().2).unwrap();
    let run = |out: &str, more: &[&str]| {
        let dir = d.0.join(out);
        let o = Command::new(env!("CARGO_BIN_EXE_rcfd"))
            .args(["run", case.to_str().unwrap(), "--quiet", "--out", dir.to_str().unwrap()])
            .args(more)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&o.stderr).into_owned();
        assert!(dir.join("restart.rcfd").exists(), "{said}");
        dir
    };
    let whole = run("whole", &["--max-steps", "24"]);
    let half = run("half", &["--max-steps", "12"]).join("restart.rcfd");
    let rest = run(
        "rest",
        &["--max-steps", "12", "--continue-from", half.to_str().unwrap()],
    );
    let last = |dir: &Path| {
        let t = std::fs::read_to_string(dir.join("monitors.csv")).unwrap();
        (
            t.lines().next().unwrap().to_string(),
            t.lines().last().unwrap().to_string(),
        )
    };
    let (a, b) = (solution(&whole), solution(&rest));
    let files = [&whole, &rest].map(|x| std::fs::read(x.join("restart.rcfd")).unwrap());
    println!(
        "R5: {} solution files, equal {}; restart file equal {}; last row equal {}",
        a.len(),
        a == b,
        files[0] == files[1],
        last(&whole) == last(&rest)
    );
    assert!(!a.is_empty() && a == b && files[0] == files[1]);
    assert_eq!(last(&whole), last(&rest));
}
