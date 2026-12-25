//! F-1340 (ADR 1534), row M1: the project tools have `turbulence_runaway` for a run whose turbulence quantities ran away and no
//! such member for any other run. A real runner and four real runs: the annulus of ADR 1415, which runs away at step 23 and ends
//! as finished with exit code 0; the same with `tvd_van_leer`; a cavity at its iteration cap; and one that converges. It needs
//! `rcfd` and `rcfd-runner` next to `rcfd-mcp`.

mod common;

use common::*;
use rcfd_mcp::policy::Policy;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

const FIELD: &str = "turbulence_runaway";

struct Runner(PathBuf, PathBuf);

impl Drop for Runner {
    fn drop(&mut self) {
        let _ = rcfd_runner::client::Client::new(&self.1, self.0.clone()).shutdown(Duration::from_secs(10));
    }
}

#[test]
fn m1_only_the_run_that_ran_away_has_the_record() {
    binaries();
    let dir = project("f1340");
    let annulus = include_str!("../../rcfd-api/tests/turbulence_runaway_said_f1340/annulus.in");
    for (file, scheme) in [("away", "linear_upwind"), ("good", "tvd_van_leer")] {
        let text = annulus.replace("@SCHEME@", scheme);
        std::fs::write(dir.join(format!("cases/{file}.toml")), text).unwrap();
    }
    let exe = Path::new(env!("CARGO_BIN_EXE_rcfd-mcp"))
        .with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
    let runner = Runner(exe, dir.clone());
    let start = |case: &str, set: &[&str]| {
        let mut c = Command::new(&runner.0);
        c.args(["start", case, "--no-runner"]).arg("--project").arg(&dir);
        set.iter().for_each(|s| {
            c.args(["--set", s]);
        });
        let out = c.current_dir(&dir).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let runs = [
        (start("cases/away.toml", &[]), 0, "finished"),
        (start("cases/good.toml", &[]), 0, "finished"),
        (start("cases/cavity.toml", &[]), 5, "not_converged"),
        (
            start(
                "cases/cavity.toml",
                &[
                    "solver.max_iterations=2000",
                    "solver.tolerance_u=1e-4",
                    "solver.tolerance_p=1e-4",
                ],
            ),
            0,
            "converged",
        ),
    ];
    let status = Command::new(&runner.0)
        .args(["ensure", "--quiet", "--project"])
        .arg(&dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());

    let s = server(&dir, Policy::default());
    let tool = |name: &str, args: Value| ok(&call(&s, name, args));
    let ids: Vec<&String> = runs.iter().map(|r| &r.0).collect();
    let mut waited = Vec::new();
    for id in &ids {
        waited.push(loop {
            let w = tool("wait_run", json!({"run": id, "timeout_s": 30}));
            if w["terminal"] == true {
                break w;
            }
            assert!(w.get(FIELD).is_none(), "{w}");
        });
    }
    let list = tool("list_runs", json!({}));
    let compared = tool("compare_runs", json!({ "runs": ids }));
    for ((id, code, solver), wait) in runs.iter().zip(&waited) {
        let row = |v: &Value| {
            let rows = v["runs"].as_array().unwrap();
            rows.iter().find(|r| r["id"] == json!(id)).unwrap().clone()
        };
        let status = tool("run_status", json!({ "run": id }));
        let metrics = tool("read_metrics", json!({ "runs": [id] }));
        let finish = &metrics["metrics"][id]["solver_finish"];
        // state and exit code are what they were
        assert_eq!(status["status"]["state"], "finished", "{status}");
        assert_eq!(
            (&status["status"]["exit_code"], &finish["state"]),
            (&json!(code), &json!(solver))
        );
        let places = [
            ("wait_run", wait.clone()),
            ("run_status", status.clone()),
            ("list_runs", row(&list)),
            ("compare_runs", row(&compared)),
        ];
        for (place, v) in places {
            if *id == runs[0].0 {
                assert_eq!(v[FIELD], finish[FIELD], "{place}: {v}");
                assert_eq!(
                    (&v[FIELD]["quantity"], &v[FIELD]["step"]),
                    (&json!("omega"), &json!(23)),
                    "{place}"
                );
            } else {
                assert!(v.get(FIELD).is_none(), "{place} {solver}: {v}");
            }
        }
        let reason = status["status"]["reason"].as_str().unwrap();
        assert_eq!(reason.contains("has run away"), *id == runs[0].0, "{reason}");
    }
}
