//! F-1812 (ADR 1868): `rcfd solid` with a cycle of states that does not repeat. D: exit 5 with its files. E: a stop file ends
//! it after the pass in hand with exit 7 and its files, a second stop at once without.

#[path = "../../rcfd-api/tests/creeping_bar/mod.rs"]
mod creeping_bar;

use creeping_bar::{bar, never};
use rcfd_api::solid_case::NOT_REPEATED;
use rcfd_io::vtk::field_number;
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn folder(tag: &str, text: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1812_cli").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("case.toml"), text).unwrap();
    dir
}

fn rcfd(dir: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    c.current_dir(dir)
        .args(["solid", "case.toml", "--out", "out", "--json", "--stop-file", "stop"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    c
}

/// The report and the mark of the `.vtu` in the folder of a run.
fn files(dir: &Path) -> (Value, Option<f64>) {
    let read = |name: &str| std::fs::read_to_string(dir.join("out").join(name)).unwrap();
    (
        serde_json::from_str(&read("r.json")).unwrap(),
        field_number(&read("r.vtu"), NOT_REPEATED),
    )
}

#[test]
fn d_a_cycle_that_does_not_repeat_ends_with_exit_5_and_its_files() {
    let dir = folder("d", &bar(22, &never(2)));
    let o = rcfd(&dir).output().unwrap();
    let v: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(o.status.code(), Some(5));
    assert_eq!((&v["ok"], &v["exit_code"]), (&false.into(), &5.into()));
    assert!(v["warnings"][0].as_str().unwrap().starts_with("NOT REPEATED"));
    let (report, mark) = files(&dir);
    assert_eq!(report["passes"], v["report"]["passes"]);
    assert_eq!(mark, report["passes"]["change"].as_f64());
}

/// A run with a stop file in its first pass, and a second one when `twice`: its exit code, answer and last pass line.
fn stopped(tag: &str, twice: bool) -> (PathBuf, Option<i32>, Value, usize) {
    let dir = folder(tag, &bar(220, &never(1000)));
    // a file, since nobody reads the answer before the lines have ended
    let answer = dir.join("stdout.json");
    let mut run = rcfd(&dir)
        .stdout(std::fs::File::create(&answer).unwrap())
        .spawn()
        .unwrap();
    let (mut begun, mut pass) = (false, 0);
    for line in BufReader::new(run.stderr.take().unwrap()).lines().map_while(Result::ok) {
        if let Some(rest) = line.split("pass ").nth(1) {
            let number = rest.split(|c: char| !c.is_ascii_digit()).next().unwrap();
            pass = number.parse().unwrap_or(pass);
            if !begun {
                std::fs::write(dir.join("stop"), "").unwrap();
                begun = true;
            }
        }
        if twice && line.starts_with("stop: the run ends after the pass") {
            // the first one has to be complete
            std::thread::sleep(std::time::Duration::from_millis(400));
            std::fs::write(dir.join("stop"), "again").unwrap();
        }
    }
    let code = run.wait().unwrap().code();
    assert!(begun, "{tag}: no pass");
    let v = serde_json::from_slice(&std::fs::read(&answer).unwrap()).unwrap();
    (dir, code, v, pass)
}

#[test]
fn e_a_stop_ends_after_the_pass_in_hand() {
    let (dir, code, v, pass) = stopped("e_once", false);
    assert_eq!(code, Some(7));
    assert_eq!((&v["ok"], &v["stopped"]), (&false.into(), &true.into()));
    let (report, mark) = files(&dir);
    let p = &report["passes"];
    println!("E stopped in pass {pass}: {p:#}");
    assert_eq!(
        (&p["verdict"], &p["ended"]),
        (&"not repeated".into(), &"stopped".into())
    );
    assert_eq!(p["number"], pass);
    assert_eq!(p["changes"].as_array().unwrap().len(), pass - 1);
    assert_eq!(mark, Some(p["change"].as_f64().unwrap_or(-1.0)));
    assert_eq!(report["states"].as_array().unwrap().len(), 2);
}

#[test]
fn e_a_second_stop_ends_at_once() {
    let (dir, code, v, pass) = stopped("e_twice", true);
    println!("E stopped twice in pass {pass}: {v}");
    assert_eq!(code, Some(7));
    assert!(v["report"].is_null());
    assert!(!dir.join("out").join("r.json").exists() && !dir.join("out").join("r.vtu").exists());
}
