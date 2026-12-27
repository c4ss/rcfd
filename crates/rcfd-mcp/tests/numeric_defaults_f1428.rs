//! F-1428 (ADR 1565, addendum 2): a design study does not take a run that an earlier version made of a closed case with a force.
//! That version left `solver.simplec_wall_compensation` off by default, so its result holds a false flow; the case text and the
//! version string are the same, and only the counter of numerical defaults in `run.json` tells the two apart.
//! Needs `rcfd` and `rcfd-runner` next to `rcfd-mcp` (one cargo build profile).

mod common;

use common::*;
use rcfd_project::records::NUMERIC_DEFAULTS;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Stops the project's runner on drop.
struct Runner(PathBuf);

impl Drop for Runner {
    fn drop(&mut self) {
        let exe = binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
        let _ = rcfd_runner::client::Client::new(&self.0, exe).shutdown(Duration::from_secs(10));
    }
}

/// A closed box, its fluid pushed down: rest is right.
fn closed_box(solver: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 16\nny = 16\nlx = 1.0\nly = 1.0\n[physics]\nrho = 1.0\nnu = 0.01\nbody_force = [0.0, -1.0, 0.0]\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.ymin]\nvelocity = \"fixed\"\n\
         [boundaries.ymax]\nvelocity = \"fixed\"\n[reports.speed]\ntype = \"maximum\"\nfield = \"speed\"\n[solver]\nalgorithm = \"simplec\"\n\
         convection = \"upwind\"\nmax_iterations = 3000\n{solver}"
    )
}

fn read(p: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))).unwrap()
}

/// Writes `v`; the operating system can hold a new file for some seconds (ADR 0773).
fn write(p: &Path, v: &Value) {
    for _ in 0..100 {
        if std::fs::write(p, v.to_string()).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("{} cannot be written", p.display());
}

/// The run folders of the study `study` by variant.
fn runs(dir: &Path, study: &str) -> BTreeMap<String, PathBuf> {
    let all = std::fs::read_dir(dir.join("runs")).unwrap().map(|e| e.unwrap().path());
    all.filter(|p| p.join("run.json").is_file())
        .map(|p| (read(&p.join("run.json")), p))
        .filter(|(r, _)| r["study"] == study)
        .map(|(r, p)| (r["variant"].as_str().unwrap().to_string(), p))
        .collect()
}

/// Makes the study `dir` of `base` anew and runs it: the runs it adopted, and the largest speed of each of its two points.
fn study(m: &mut Mcp, root: &Path, dir: &str, base: &str) -> (Value, Vec<f64>) {
    let _ = std::fs::remove_dir_all(root.join(dir));
    ok(&m.call(
        "design_create_study",
        json!({"dir": dir, "base": base, "name": "s", "method": {"type": "factorial", "levels": [2]},
            "parameters": [{"name": "nu", "lo": 0.01, "hi": 0.0101, "path": "physics.nu"}],
            "objectives": [{"metric": "speed", "sense": "min"}]}),
    ));
    let v = ok(&m.call("design_run_study", json!({"dir": dir})));
    let text = std::fs::read_to_string(root.join(dir).join("evaluations.jsonl")).unwrap();
    // one line per candidate, in any order, after the header
    let mut speeds: Vec<(u64, f64)> = text
        .lines()
        .skip(1)
        .map(|l| {
            let r: Value = serde_json::from_str(l).unwrap();
            let speed = r["conditions"][0]["metrics"]["speed"].as_f64();
            (r["index"].as_u64().unwrap(), speed.unwrap_or_else(|| panic!("{l}")))
        })
        .collect();
    speeds.sort_by_key(|s| s.0);
    (v["runs_adopted"].clone(), speeds.into_iter().map(|s| s.1).collect())
}

#[test]
fn a_study_takes_no_run_made_under_the_old_default() {
    binaries();
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("f1428_defaults");
    let _ = std::fs::remove_dir_all(&root);
    let dir = root.join("proj");
    std::fs::create_dir_all(&dir).unwrap();
    Project::create(&dir, "p", "test").unwrap();
    std::fs::create_dir_all(dir.join("cases")).unwrap();
    std::fs::create_dir_all(dir.join(".rcfd")).unwrap();
    std::fs::write(
        dir.join(".rcfd/runner-config.json"),
        r#"{"max_runs": 2, "cpu_threads": 2, "mem_budget_mb": 65536}"#,
    )
    .unwrap();
    std::fs::write(dir.join("cases/box.toml"), closed_box("")).unwrap();
    let old = "simplec_wall_compensation = false\n";
    std::fs::write(dir.join("cases/old.toml"), closed_box(old)).unwrap();
    let _runner = Runner(dir.clone());
    let mut m = Mcp::start(&["--project", &dir.to_string_lossy()]);
    m.request("initialize", json!({"protocolVersion": "2025-06-18"}));

    let (adopted, now) = study(&mut m, &dir, "designs/s", "cases/box.toml");
    assert_eq!(adopted, 0);
    let (_, false_flow) = study(&mut m, &dir, "designs/old", "cases/old.toml");
    println!("largest speed now {now:?}, under the old default {false_flow:?}");
    assert!(now.len() == 2 && now.iter().all(|u| *u < 1e-9));
    assert!(false_flow.len() == 2 && false_flow.iter().all(|u| *u > 1e-3));

    // the runs of the study as the version before made them: the same case and key, its result and its counter
    let (mine, theirs) = (runs(&dir, "designs/s"), runs(&dir, "designs/old"));
    assert_eq!(mine.keys().collect::<Vec<_>>(), theirs.keys().collect::<Vec<_>>());
    let made_under = |n: u64| {
        for (variant, run) in &mine {
            write(&run.join("metrics.json"), &read(&theirs[variant].join("metrics.json")));
            let mut rec = read(&run.join("run.json"));
            rec["settings"]["numeric_defaults"] = json!(n);
            write(&run.join("run.json"), &rec);
        }
    };
    // control: only the counter stands between the study and the false flow
    made_under(NUMERIC_DEFAULTS);
    let (adopted, got) = study(&mut m, &dir, "designs/s", "cases/box.toml");
    println!("counter {NUMERIC_DEFAULTS}: adopted {adopted}, {got:?}");
    assert_eq!((adopted, &got), (json!(2), &false_flow));
    // the version before wrote 1
    made_under(1);
    let (adopted, got) = study(&mut m, &dir, "designs/s", "cases/box.toml");
    println!("counter 1: adopted {adopted}, {got:?}");
    assert_eq!((adopted, got), (json!(0), now));
}
