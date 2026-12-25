// ADR 1395: the record of this file, the primary ADR of its tests.
//! F-1317 (ADR 1395), row S2: a chained study on the runner whose second condition continued from a restart file without the
//! state between iterations (written by an rcfd before that ADR) says so for each such run, also when a repeated call adopts it.
//! Needs `rcfd` and `rcfd-runner` next to `rcfd-mcp` (one cargo build profile).

mod common;

use common::*;
use rcfd_io::container::Container;
use rcfd_project::Project;
use serde_json::{json, Value};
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

/// The built-in cavity (`simplec`) with a body force.
fn case() -> String {
    let t = rcfd_mcp::LID_DRIVEN_CAVITY;
    assert!(t.contains("[physics]\n") && t.contains("simplec") && t.contains("max_iterations = 600"));
    t.replace("[physics]\n", "[physics]\nbody_force = [0.0, -1.0, 0.0]\n")
        .replace("max_iterations = 600", "max_iterations = 3000")
}

/// The chained study in folder `dir`: two viscosities, two conditions.
fn study(dir: &str) -> Value {
    json!({
        "dir": dir, "base": "cases/small.toml", "name": "two",
        "parameters": [{"name": "nu", "lo": 0.01, "hi": 0.02, "path": "physics.nu"}],
        "conditions": [
            {"label": "base"},
            {"label": "slow", "set": {"boundaries.lid.velocity_value": [0.5, 0.0, 0.0]}}
        ],
        "objectives": [{"metric": "lid_drag", "sense": "min"}],
        "method": {"type": "factorial", "levels": [2]},
        "workers": 1
    })
}

fn runs(v: &Value) -> Vec<Value> {
    v["runs"].as_array().unwrap_or_else(|| panic!("{v}")).clone()
}

/// The file without the sections of ADR 1395, as an older rcfd writes it.
fn make_old(file: &Path) {
    let c = Container::read_file(file).unwrap();
    let mut old = Container::new();
    let kept: Vec<&str> = c.names().into_iter().filter(|n| !n.starts_with("lagged.")).collect();
    assert!(kept.len() < c.names().len(), "{:?}", c.names());
    kept.iter().for_each(|n| old.put(n, c.get(n).unwrap().to_vec()));
    old.write_file(file).unwrap();
}

#[test]
fn s2_an_adopted_run_says_what_it_started_without() {
    binaries();
    let dir = scratch("f1317-s2").join("proj");
    Project::create(&dir, "f1317", "test").unwrap();
    std::fs::create_dir_all(dir.join("cases")).unwrap();
    std::fs::write(dir.join("cases/small.toml"), case()).unwrap();
    let _runner = Runner(dir.clone());
    let mut m = Mcp::start(&["--project", &dir.to_string_lossy()]);
    m.request("initialize", json!({"protocolVersion": "2025-06-18"}));
    ok(&m.call("design_create_study", study("designs/two")));
    let first = ok(&m.call("design_run_study", json!({"dir": "designs/two"})));
    let made = runs(&first);
    assert_eq!(made.len(), 4, "{first}");
    assert!(!first.to_string().contains("start_lacks"), "{first}");

    // one of the two start files becomes one of an older rcfd; the call is repeated without its records
    let continued: Vec<&Value> = made.iter().filter(|r| r.get("continue_from").is_some()).collect();
    assert_eq!(continued.len(), 2, "{first}");
    let (old_run, from) = (&continued[0]["run"], continued[0]["continue_from"].as_str().unwrap());
    make_old(&dir.join("runs").join(from).join("output/restart.rcfd"));
    std::fs::remove_dir_all(dir.join("designs/two")).unwrap();
    ok(&m.call("design_create_study", study("designs/two")));
    let again = ok(&m.call("design_run_study", json!({"dir": "designs/two"})));
    println!("S2: {again}");
    assert_eq!(again["runs_adopted"], 4, "{again}");
    for r in runs(&again) {
        let want = (r["run"] == *old_run).then(|| json!(["the wall pressure terms of the last iteration"]));
        assert_eq!(r.get("start_lacks"), want.as_ref(), "{r}");
    }
    // the record of that point says it in its message
    let points =
        [0, 1].map(|i| ok(&m.call("design_get_metrics", json!({"dir": "designs/two", "index": i}))).to_string());
    let said = points
        .iter()
        .filter(|p| p.contains("continued without the wall pressure terms"))
        .count();
    assert_eq!(said, 1, "{points:?}");
}
