//! F-1756, ADR 1812, check U6: the replies about a project run in time whose steps used up their passes say so. It needs `rcfd` and
//! `rcfd-runner` next to `rcfd-mcp`. The case is that of `loose_tolerance_f1644` with two passes for a step and a tolerance of its own.

mod common;

use common::*;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const CASE: &str = r#"[mesh]
generator = "box_2d"
nx = 4
ny = 10
lx = 0.004
ly = 0.01
[fluid]
density = "ideal_gas"
gas_constant = 287.0
viscosity = 1.8e-5
conductivity = 0.026
inner_iterations = 2
inner_tolerance = 1e-9
[energy]
enabled = true
viscous_heating = true
[initial]
velocity_expression_x = "100 [m/s] * y / 0.01 [m]"
temperature = 300.0
pressure = 101325.0
[boundaries.xmin]
velocity = "fixed"
velocity_expression_x = "100 [m/s] * y / 0.01 [m]"
[boundaries.xmax]
velocity = "fixed"
velocity_expression_x = "100 [m/s] * y / 0.01 [m]"
[boundaries.ymin]
velocity = "fixed"
temperature = "fixed"
temperature_value = 300.0
[boundaries.ymax]
velocity = "fixed"
velocity_value = [100.0, 0.0, 0.0]
temperature = "fixed"
temperature_value = 300.0
[solver]
algorithm = "pimple"
dt = 5e-4
end_time = 0.01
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
fn u6_the_replies_about_a_project_run_say_it() {
    binaries();
    let dir = project("f1756");
    let _runner = Runner(dir.clone());
    std::fs::write(dir.join("cases/couette.toml"), CASE).unwrap();
    let d = dir.to_string_lossy().to_string();
    let mut m = Mcp::start(&["--project", &d, "--root", &d]);
    let id = ok(&m.call("start_run", json!({"case": "cases/couette.toml"})))["run"]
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
    println!("U6 {}", status["unsettled_steps"]);
    let field = &status["unsettled_steps"];
    assert_eq!(
        (&field["unsettled"], &field["steps"]),
        (&json!(20), &json!(20)),
        "{status}"
    );
    let tells = "20 of 20 time steps did not settle";
    let has = |v: &serde_json::Value| v.as_str().unwrap_or_default().contains(tells);
    assert!(has(&field["message"]), "{status}");
    assert!(has(&metrics["metrics"][&id]["reason"]), "{metrics}");
    let notices = &metrics["value_states"][&id]["notices"];
    let of_it = |n: &serde_json::Value| n["kind"] == "unsettled_steps" && has(&n["says"]);
    assert!(
        notices.as_array().is_some_and(|n| n.iter().any(of_it)),
        "no notice of the values: {metrics}"
    );
}
