//! F-1369 (ADR 1456), row L2: `list_runs` has `diverged: true` in the row of a run whose solver ended diverged and no such
//! member in any other row: runs of the project's runner, and records written by hand. It needs `rcfd` and `rcfd-runner`
//! next to `rcfd-mcp`. The case is a template, so `rules_w19c` E2 does not evaluate it.

mod common;

use common::*;
use rcfd_mcp::policy::Policy;
use rcfd_project::{atomic, Project, RunState};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const PISO: &str = r#"[mesh]
generator = "cavity_2d"
nx = 12
ny = 12
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "piso"
convection = "upwind"
dt = 0.05
end_time = 0.2
divergence_courant_limit = 1e-3
"#;

/// The rows of `list_runs` as (id, state, the member `diverged`).
fn rows(dir: &Path) -> Vec<(String, String, Option<Value>)> {
    let list = ok(&call(&server(dir, Policy::default()), "list_runs", json!({})));
    let text = |v: &Value| v.as_str().unwrap().to_string();
    list["runs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (text(&r["id"]), text(&r["state"]), r.get("diverged").cloned()))
        .collect()
}

struct Runner(PathBuf, PathBuf);

impl Runner {
    fn cli(&self, args: &[&str]) -> String {
        let out = Command::new(&self.0)
            .args(args)
            .arg("--project")
            .arg(&self.1)
            .current_dir(&self.1)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        let _ = rcfd_runner::client::Client::new(&self.1, self.0.clone()).shutdown(Duration::from_secs(10));
    }
}

#[test]
fn l2_only_the_row_of_a_diverged_run_says_diverged() {
    binaries();
    let dir = project("f1369");
    std::fs::write(dir.join("cases/diverging.toml"), PISO).unwrap();
    let exe = Path::new(env!("CARGO_BIN_EXE_rcfd-mcp"))
        .with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
    let runner = Runner(exe, dir.clone());
    let start = |case: &str, set: &[&str]| {
        let mut args = vec!["start", case, "--no-runner"];
        set.iter().for_each(|s| args.extend(["--set", s]));
        runner.cli(&args)
    };
    let diverged = start("cases/diverging.toml", &[]);
    let refused = start("cases/cavity.toml", &["mesh.nx=0"]);
    let finished = start("cases/cavity.toml", &[]);
    let status = Command::new(&runner.0)
        .args(["ensure", "--quiet", "--project"])
        .arg(&dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());
    let t0 = Instant::now();
    let listed = loop {
        let r = rows(&dir);
        if r.iter().all(|(_, s, _)| s == "failed" || s == "finished") {
            break r;
        }
        assert!(t0.elapsed() < Duration::from_secs(300), "{r:?}");
        std::thread::sleep(Duration::from_millis(100));
    };
    println!("{listed:?}");
    let of = |id: &str| {
        listed
            .iter()
            .find(|r| r.0 == id)
            .map(|r| (r.1.as_str(), r.2.clone()))
            .unwrap()
    };
    assert_eq!(of(&diverged), ("failed", Some(json!(true))));
    assert_eq!(of(&refused), ("failed", None));
    assert_eq!(of(&finished), ("finished", None));
}

#[test]
fn l2_records_written_by_hand() {
    let dir = project("f1369-records");
    let p = Project::open(&dir).unwrap();
    let made = |state: RunState, metrics: Option<Value>| {
        let id = p.create_run("cases/cavity.toml", None, "test", json!({})).unwrap().id;
        let mut st = p.read_status(&id).unwrap();
        st.state = state;
        st.reason = Some("by hand".into());
        p.write_status(&id, &st).unwrap();
        if let Some(m) = metrics {
            atomic::write_json(&dir.join("runs").join(&id).join("metrics.json"), &m).unwrap();
        }
        id
    };
    let finish = |s: &str| Some(json!({"solver_finish": {"state": s}, "reports": {}}));
    let yes = made(RunState::Failed, finish("diverged"));
    for (state, metrics) in [
        (RunState::Cancelled, finish("diverged")),
        (RunState::Failed, finish("failed")),
        (RunState::Failed, Some(json!({"solver_finish": null, "reports": {}}))),
        (RunState::Failed, None),
        (RunState::Finished, finish("converged")),
    ] {
        made(state, metrics);
    }
    let listed = rows(&dir);
    assert_eq!(listed.len(), 6);
    for (id, state, said) in listed {
        assert_eq!(said, (id == yes).then_some(json!(true)), "{id} {state}");
    }
}
