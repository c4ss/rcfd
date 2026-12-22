//! F-1298 (ADR 1363), Q1: `read_metrics` of a project run whose dynamic mesh is moved by a solved motion returns the summary
//! of the motion. It needs `rcfd` and `rcfd-runner` next to `rcfd-mcp`. The case is the turning box of ADR 1363, a template,
//! so `rules_w19c` E2 does not evaluate it.

mod common;

use common::*;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const CASE: &str = r#"
[mesh]
generator = "@GEN@"
nx = 20
ny = 2
lx = 1.0
ly = 0.2
[physics]
nu = 0.01
rho = 1.0
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "zero_gradient"
[boundaries.ymax]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = 0.005
end_time = 0.3
momentum_rel_tol = 1e-13
momentum_max_iter = 5000
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
pressure_max_iter = 5000
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
deformation = "rigid"
region_motion = "box"
[motions.box]
kind = "solved"
axis = [0.0, 0.0, 1.0]
origin = [0.5, 0.1, 0.0]
inertia = 0.5
[connectors.drive]
type = "constant"
a = "box.rotation"
value = 0.5
[connectors.damper]
type = "damper"
a = "box.rotation"
damping = 5.0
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

/// Start `case` and wait for its end; the run id.
fn run(m: &mut Mcp, case: &str) -> String {
    let r = m.call("start_run", json!({ "case": case }));
    let id = ok(&r)["run"].as_str().unwrap().to_string();
    let t0 = Instant::now();
    loop {
        let w = ok(&m.call("wait_run", json!({"run": id, "timeout_s": 30})));
        if w["terminal"] == true {
            assert_eq!(w["state"], "finished", "{w}");
            return id;
        }
        assert!(t0.elapsed() < Duration::from_secs(300), "run {id} did not end: {w}");
    }
}

#[test]
fn q1_read_metrics_holds_the_summary_of_a_motion_on_a_dynamic_mesh() {
    binaries();
    let dir = project("f1298");
    let _runner = Runner(dir.clone());
    std::fs::write(dir.join("cases/box.toml"), CASE.replace("@GEN@", "box_2d")).unwrap();
    let d = dir.to_string_lossy().to_string();
    let mut m = Mcp::start(&["--project", &d, "--root", &d]);
    let id = run(&mut m, "cases/box.toml");
    let r = ok(&m.call("read_metrics", json!({ "runs": [id] })));
    let motions = &r["metrics"][&id]["motions"];
    println!("Q1: {motions}");
    let out = dir.join("runs").join(&id).join("output/motions");
    let file: Value = serde_json::from_str(&std::fs::read_to_string(out.join("summary.json")).unwrap()).unwrap();
    assert_eq!(*motions, file);
    assert_eq!(motions["box"]["fired"], json!(["spin_up"]));
    assert_eq!(motions["box"]["kind"], "solved");
    let csv = std::fs::read_to_string(out.join("box.csv")).unwrap();
    assert_eq!(json!(csv.lines().count() - 1), motions["box"]["rows"]);
}
