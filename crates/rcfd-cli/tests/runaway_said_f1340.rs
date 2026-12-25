//! F-1340 (ADR 1534), rows P1 and Y1: `rcfd study` and `rcfd map` name the point whose turbulence quantities ran away and keep
//! their exit codes, and the Python package has the record of the run. The annulus of ADR 1415 runs away at step 23 with
//! `linear_upwind` for the turbulence; with `tvd_van_leer` it ends well.

use std::path::PathBuf;
use std::process::{Command, Output};

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

/// A fresh folder and in it the annulus with the lines `more` at its end.
fn setup(name: &str, more: &str) -> (PathBuf, String) {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("f1340_said").join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let case = d.join("annulus.toml");
    let text = include_str!("../../rcfd-api/tests/turbulence_runaway_said_f1340/annulus.in");
    std::fs::write(&case, text.replace("@SCHEME@", "upwind") + more).unwrap();
    let case = case.to_str().unwrap().to_string();
    (d, case)
}

/// Point 0 is named with the sentence and point 1 is not.
fn names_point_0(what: &str, o: &Output, table: &str) {
    let err = String::from_utf8_lossy(&o.stderr);
    println!("{what}: {:?}\n{err}\n{table}", o.status.code());
    assert_eq!(o.status.code(), Some(0), "{what}: the exit code is what it was");
    let said: Vec<&str> = err.lines().filter(|l| l.contains("has run away")).collect();
    assert_eq!(said.len(), 1, "{what}");
    assert!(
        said[0].starts_with("warning: point 0: omega has run away: "),
        "{what}: {}",
        said[0]
    );
    let rows: Vec<bool> = table
        .lines()
        .skip(1)
        .map(|l| l.contains("omega has run away"))
        .collect();
    assert_eq!(rows, [true, false], "{what}");
}

#[test]
fn p1_a_study_and_a_map_name_the_point_that_ran_away() {
    let more =
        "[study.parameters.scheme]\npath = \"turbulence.convection\"\nstrings = [\"linear_upwind\", \"tvd_van_leer\"]\n";
    let (d, case) = setup("study", more);
    let out = d.join("out");
    let o = rcfd(&["study", &case, "--out", out.to_str().unwrap(), "--no-fields"]);
    names_point_0("study", &o, &std::fs::read_to_string(out.join("table.csv")).unwrap());

    let (d, case) = setup("map", "");
    let out = d.join("out");
    let axis = "turbulence.convection=linear_upwind,tvd_van_leer";
    let o = rcfd(&["map", &case, "--axis", axis, "--out", out.to_str().unwrap()]);
    names_point_0("map", &o, &std::fs::read_to_string(out.join("map.csv")).unwrap());
}

const PY: &str = r#"
import sys
sys.path.insert(0, sys.argv[1])
from rcfd.case import RunResult
def of(*events):
    return RunResult(0, "finished", 30, ".", list(events), []).turbulence_runaway
record = {"quantity": "omega", "message": "omega has run away"}
assert of({"event": "start"}, {"event": "finish", "turbulence_runaway": record}) == record
assert of({"event": "finish"}) is None
assert of() is None
chain = {"event": "chain_finish", "turbulence_runaway": dict(record, stage="a")}
assert of({"event": "finish"}, chain)["stage"] == "a"
print("four asserts held")
"#;

#[test]
fn y1_the_python_result_has_the_record() {
    let package = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("python");
    let run = |py: &str| Command::new(py).args(["-I", "-c", PY]).arg(&package).output().ok();
    // on Windows `python3` can be the shop's stub, which starts and fails
    let works = |py: &&str| {
        Command::new(py)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
    };
    let Some(py) = ["python", "python3", "py"].into_iter().find(works) else {
        eprintln!("SKIPPED: no python interpreter found");
        return;
    };
    let o = run(py).unwrap();
    let text = String::from_utf8_lossy(&o.stdout);
    assert!(
        text.contains("four asserts held"),
        "{text}{}",
        String::from_utf8_lossy(&o.stderr)
    );
}
