//! ADR 1559 (follow-up of F-1102) M5: `validate_case` and `start_run` through the `rcfd-mcp` binary, with the real runner,
//! for the solid case files whose only materials are orthotropic, viscoelastic or creep materials, and the check that is
//! kept with their revision. Needs `rcfd`, `rcfd-runner` and `rcfd-solid-run` next to `rcfd-mcp`.

mod common;

use common::*;
use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The files, and whether the solid driver of a project run solves them (all of them since F-1472, ADR 1605).
const FILES: [(&str, bool); 4] = [
    ("ortho_off_axis_30", true),
    ("creep_arrhenius_cube", true),
    ("creep_rotating_bar", true),
    ("visco_relaxation_cube", true),
];

fn source(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../rcfd-api/tests/solid_cases_si/{name}.toml"))
}

/// The report of the project run in `run` against the library's own run of the file: equal but for the paths under
/// `outputs`.
fn same_report(name: &str, run: &Path) -> bool {
    let own = scratch("a1559-own");
    let case = own.join("own.toml");
    std::fs::copy(source(name), &case).unwrap();
    let ran = rcfd_api::solid_case::run_solid_case_any(&case, Some(&own)).unwrap();
    let mut want = ran.analysis().1.clone();
    want.as_object_mut().unwrap().remove("outputs");
    let text = std::fs::read(run.join("output/report.json")).unwrap();
    let mut got: Value = serde_json::from_slice(&text).unwrap();
    got.as_object_mut().unwrap().remove("outputs");
    // a report of [time_stepping] has the displacement in each step: the last one counts
    let largest = match got["steps"].as_array() {
        Some(steps) => &steps.last().unwrap()["displacement"]["magnitude"],
        None => &got["displacement"]["max_magnitude"],
    };
    println!("M5 {name}: largest displacement {largest}, equal {}", got == want);
    got == want && largest.as_f64() > Some(0.0)
}

/// Ends the project's runner on drop.
struct Runner(PathBuf);

impl Drop for Runner {
    fn drop(&mut self) {
        let exe = binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
        let _ = rcfd_runner::client::Client::new(&self.0, &exe).shutdown(Duration::from_secs(10));
    }
}

#[test]
fn m5_they_start_as_solid_runs_and_their_kept_check_says_so() {
    let dir = scratch("a1559").join("proj");
    Project::create(&dir, "a1559", "test").unwrap();
    std::fs::create_dir_all(dir.join("cases")).unwrap();
    let _runner = Runner(dir.clone());
    let d = dir.to_string_lossy().to_string();
    let mut c = Mcp::start(&["--project", &d, "--root", &d]);
    let mut good = 0;
    for (name, solved) in FILES {
        let case = format!("cases/{name}.toml");
        std::fs::copy(source(name), dir.join(&case)).unwrap();
        let v = c.call("validate_case", json!({"case": case, "limit": 3}));
        let v = &v["structuredContent"];
        println!("M5 {name}: validate_case kind {}, ok {}", v["kind"], v["ok"]);
        let r = c.call("start_run", json!({"case": case, "reason": "ADR 1559 M5"}));
        let hash = hash_bytes(&std::fs::read(source(name)).unwrap());
        let kept = dir
            .join(".rcfd/revisions")
            .join(format!("{}.validation.json", hash.trim_start_matches("fnv64:")));
        let kept: Value = std::fs::read(&kept)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        println!("M5 {name}: the kept check: kind {}, ok {}", kept["kind"], kept["ok"]);
        if r["isError"] == true {
            let said: String = r["structuredContent"]["error"].to_string().chars().take(500).collect();
            println!("M5 {name}: start_run refused: {said}");
            continue;
        }
        let id = r["structuredContent"]["run"].as_str().unwrap().to_string();
        let mut state = String::new();
        let t0 = Instant::now();
        while t0.elapsed().as_secs() < 90 {
            let w = c.call("wait_run", json!({"run": id, "timeout_s": 10}));
            state = w["structuredContent"]["state"].as_str().unwrap_or("").to_string();
            if w["structuredContent"]["terminal"] == true {
                break;
            }
        }
        let run = dir.join("runs").join(&id);
        let log = std::fs::read_to_string(run.join("log.txt")).unwrap_or_default();
        let status = std::fs::read_to_string(run.join("status.json")).unwrap_or_default();
        println!("M5 {name}: run {state}; log: {}; status: {status}", log.trim());
        let ended = if solved {
            state == "finished" && same_report(name, &run)
        } else {
            state == "failed" && (log + &status).contains("run_solid_case_any")
        };
        good += usize::from(ended && kept["kind"] == "solid" && kept["ok"] == true && v["kind"] == "solid");
    }
    println!("M5: {good} of 4 as registered");
    assert_eq!(good, 4, "M5");
}
