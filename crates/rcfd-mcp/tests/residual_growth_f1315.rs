//! F-1315 (ADR 1387), check A6: the answers of the project tools on a steady run whose residuals have grown say so. The
//! words travel in the reason of the solver's `finish` event. It needs `rcfd` and `rcfd-runner` next to `rcfd-mcp`. The
//! case is that of `rcfd-api`'s `residual_growth_f1315` as a chain, a template, so `rules_w19c` E2 does not evaluate it.

mod common;

use common::*;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const CASE: &str = r#"[mesh]
generator = "@GEN@"
nx = 40
ny = 20
lx = 4.0
ly = 4.46
ramp_angle = 60.0
ramp_start = 2.0

[physics]
nu = 0.5

[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "fixed"

[solver]
algorithm = "simplec"
convection = "upwind"
velocity_correction = "face_flux"
max_iterations = 600
tolerance_u = 1e-7
tolerance_p = 1e-7

[chain]
sequence = ["settle", "drift"]

[chain.stages.settle]

[chain.stages.drift]
set = ["solver.velocity_correction=\"gradient\"", "solver.tolerance_u=1e-12", "solver.tolerance_p=1e-12"]
"#;

/// Ends the project's runner (it outlives the server otherwise).
struct Runner(PathBuf);

impl Drop for Runner {
    fn drop(&mut self) {
        let exe = Path::new(env!("CARGO_BIN_EXE_rcfd-mcp"))
            .with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
        let _ = rcfd_runner::client::Client::new(&self.0, exe).shutdown(Duration::from_secs(10));
    }
}

#[test]
fn a6_the_answers_of_the_project_tools_hold_the_sentence() {
    binaries();
    let dir = project("f1315");
    let _runner = Runner(dir.clone());
    std::fs::write(dir.join("cases/drift.toml"), CASE.replace("@GEN@", "wedge_2d")).unwrap();
    let d = dir.to_string_lossy().to_string();
    let mut m = Mcp::start(&["--project", &d, "--root", &d]);
    let r = m.call("start_run", json!({"case": "cases/drift.toml"}));
    let id = ok(&r)["run"].as_str().unwrap().to_string();
    let t0 = Instant::now();
    loop {
        let w = ok(&m.call("wait_run", json!({"run": id, "timeout_s": 30})));
        if w["terminal"] == true {
            assert_eq!(
                (&w["state"], &w["status"]["exit_code"]),
                (&json!("finished"), &json!(5)),
                "{w}"
            );
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(300), "run {id} did not end: {w}");
    }
    let metrics = ok(&m.call("read_metrics", json!({ "runs": [id] })))["metrics"][&id].clone();
    let status = ok(&m.call("run_status", json!({ "run": id })));
    println!("A6: {}", metrics["reason"]);
    for (name, text) in [
        ("read_metrics", metrics["reason"].to_string()),
        (
            "its finish record",
            metrics["solver_finish"]["residual_growth"]["message"].to_string(),
        ),
        ("run_status", status.to_string()),
    ] {
        for part in [
            "residual has grown: lowest",
            "at iteration",
            "times",
            "are not a solution",
            "face_flux",
        ] {
            assert!(text.contains(part), "{name}: no '{part}' in: {text}");
        }
    }
}
