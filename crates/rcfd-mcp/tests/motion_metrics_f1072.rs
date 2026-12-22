//! F-1072 (ADR 1260), check Q1: `read_metrics` of a project run with motions returns the summary of its motions, and a run
//! without motions has the keys it had. It needs `rcfd` and `rcfd-runner` next to `rcfd-mcp`. The case is ADR 1241's E4
//! (the sector pair of ADR 1233 with a table torque against time, a speed limit and a brake), a template, so
//! `rules_w19c` E2 does not evaluate it.

mod common;

use common::*;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const CASE: &str = r#"[mesh]
generator = "@GEN@"
nx = 24
nx_right = 20
sector_angle = 60.0
ny = 16
nz = 1
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
motion = "rotor"
rotor_walls = "rotating"

[physics]
nu = 1.0

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "piso"
convection = "central"
component_diagonal = "corrected"
non_orthogonal_correctors = 6
dt = 0.005
end_time = 1.0

[motions.rotor]
region = "rotor"
kind = "solved"
axis = [0.0, 0.0, 1.0]
inertia = 1.0

[connectors.drive]
type = "table"
a = "rotor.rotation"
against = "time"
points = [[0.0, 2.0], [0.2, 2.0], [0.4, 0.0]]
extrapolation = "hold"

[connectors.governor]
type = "limit"
a = "rotor.rotation"
against = "speed"
max = 0.15
action = "stop"

[connectors.brake]
type = "brake"
a = "rotor.rotation"
torque = 0.5

[connectors.brake.engage]
at_time = 0.5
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

fn keys(v: &Value) -> Vec<&str> {
    let mut k: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
    k.sort_unstable();
    k
}

#[test]
fn q1_read_metrics_holds_the_summary_of_the_motions() {
    binaries();
    let dir = project("f1072");
    let _runner = Runner(dir.clone());
    let text = CASE.replace("@GEN@", "annulus_3d_sector_cylindrical_interface");
    std::fs::write(dir.join("cases/governed.toml"), text).unwrap();
    let d = dir.to_string_lossy().to_string();
    let mut m = Mcp::start(&["--project", &d, "--root", &d]);
    let (a, b) = (run(&mut m, "cases/governed.toml"), run(&mut m, "cases/cavity.toml"));
    let r = ok(&m.call("read_metrics", json!({ "runs": [a, b] })));
    let (with, without) = (&r["metrics"][&a], &r["metrics"][&b]);
    let today = [
        "exit_code",
        "last_residuals",
        "reports",
        "solver_finish",
        "state",
        "steps",
        "time",
    ];
    let mut all = today.to_vec();
    all.extend(["motions", "reason"]);
    all.sort_unstable();
    println!("Q1: with motions {:?}; without {:?}", keys(with), keys(without));
    assert_eq!(keys(with), all);
    all.retain(|k| *k != "motions");
    assert_eq!(keys(without), all);
    let out = dir.join("runs").join(&a).join("output/motions");
    let file: Value = serde_json::from_str(&std::fs::read_to_string(out.join("summary.json")).unwrap()).unwrap();
    println!("Q1: {}", with["motions"]);
    assert_eq!(with["motions"], file);
    assert_eq!(with["motions"]["rotor"]["fired"], json!(["overspeed"]));
    assert_eq!(with["motions"]["rotor"]["rows"], 201);
    let csv = std::fs::read_to_string(out.join("rotor.csv")).unwrap();
    assert_eq!(csv.lines().count(), 202);
    assert!(!dir.join("runs").join(&b).join("output/motions").exists());
}
