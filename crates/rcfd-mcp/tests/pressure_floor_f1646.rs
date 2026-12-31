//! F-1646, ADR 1727, check P9: the replies about a project run in time whose `solver.pressure_abs_tol` ended its pressure solves too early
//! have the floor to set. It needs `rcfd` and `rcfd-runner` next to `rcfd-mcp`. The case is that of `rcfd-api`'s `pressure_floor_f1646`.

mod common;

use common::*;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const CASE: &str = r#"[mesh]
generator = "box_2d"
nx = 16
ny = 16
lx = 1.0
ly = 1.0
[physics]
nu = 0.01
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[solver]
algorithm = "piso"
time_scheme = "bdf2"
dt = 0.02
end_time = 0.4
pressure_abs_tol = 1e-4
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
fn p9_the_replies_about_a_project_run_say_it() {
    binaries();
    let dir = project("f1646");
    let _runner = Runner(dir.clone());
    std::fs::write(dir.join("cases/lid.toml"), CASE).unwrap();
    let d = dir.to_string_lossy().to_string();
    let mut m = Mcp::start(&["--project", &d, "--root", &d]);
    let id = ok(&m.call("start_run", json!({"case": "cases/lid.toml"})))["run"]
        .as_str()
        .unwrap()
        .to_string();
    let t0 = Instant::now();
    loop {
        let w = ok(&m.call("wait_run", json!({"run": id, "timeout_s": 30})));
        if w["terminal"] == true {
            assert_eq!(w["state"], "finished", "{w}");
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(300), "run {id} did not end: {w}");
    }
    let status = ok(&m.call("run_status", json!({ "run": id })));
    let metrics = ok(&m.call("read_metrics", json!({ "runs": [id] })));
    println!("P9 {}", status["pressure_floor"]);
    let tells = "set solver.pressure_abs_tol = 1e-";
    assert!(
        status["pressure_floor"]["message"]
            .as_str()
            .unwrap_or_default()
            .contains(tells),
        "{status}"
    );
    assert!(
        metrics["metrics"][&id]["reason"]
            .as_str()
            .unwrap_or_default()
            .contains(tells),
        "{metrics}"
    );
    let state = &metrics["value_states"][&id];
    let notices = state["notices"].as_array().cloned().unwrap_or_default();
    let of_it = |n: &serde_json::Value| n["kind"] == "pressure_floor" && n["says"].to_string().contains(tells);
    assert!(notices.iter().any(of_it), "no notice of the values: {metrics}");
}
