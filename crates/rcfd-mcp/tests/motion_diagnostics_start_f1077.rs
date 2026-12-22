//! F-1077 (ADR 1319), check G1: `start_run` refuses a case whose motions the case parser refuses (MO001's condition) with
//! code 1003 and makes no run, and a case with the warnings MO102 and MO104 and the info MO201 runs to its end. Through the
//! `rcfd-mcp` binary with the real runner; it needs `rcfd` and `rcfd-runner` next to it. The case text is a template, so
//! `rules_w19c` does not read it.

mod common;

use common::*;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const CASE: &str = r#"[mesh]
generator = "@GEN@"
nx = 6
ny = 4
nz = 2
lx = 1.0
ly = 0.5
lz = 0.25

[physics]
nu = 0.1

[boundaries.xmin]
velocity = "fixed"

[boundaries.xmax]
velocity = "fixed"

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "fixed"

[boundaries.zmin]
velocity = "fixed"

[boundaries.zmax]
velocity = "fixed"

[solver]
algorithm = "pimple"
convection = "central"
dt = 0.005
end_time = 0.02
"#;

/// `[motions.<name>]`, a solved rotation about z of the inertia `inertia`.
fn motor(name: &str, inertia: f64) -> String {
    format!("\n[motions.{name}]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = {inertia:?}\n")
}

/// `[connectors.<name>]` of `kind` on `a` with the lines `more`.
fn on(name: &str, kind: &str, a: &str, more: &str) -> String {
    format!("\n[connectors.{name}]\ntype = \"{kind}\"\na = \"{a}.rotation\"\n{more}\n")
}

fn exe(name: &str) -> PathBuf {
    let dir = binaries().parent().unwrap().to_path_buf();
    dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
}

/// Ends the project's runner on drop.
struct Runner(PathBuf);

impl Drop for Runner {
    fn drop(&mut self) {
        let _ = rcfd_runner::client::Client::new(&self.0, exe("rcfd-runner")).shutdown(Duration::from_secs(10));
    }
}

fn run_folders(dir: &Path) -> usize {
    std::fs::read_dir(dir.join("runs")).map_or(0, |rd| rd.count())
}

#[test]
fn g1_an_error_blocks_start_run_and_a_warning_does_not() {
    let dir = scratch("f1077-g1").join("proj");
    Project::create(&dir, "f1077-g1", "test").unwrap();
    let base = CASE.replace("@GEN@", "box_3d");
    let floats = format!("{base}{}", motor("motor", 0.0));
    let two = "stiffness = 1.0\nb = \"b.rotation\"";
    let warned = [
        base,
        motor("motor", 1.0),
        on("drive", "constant", "motor", "value = 1.0"),
        motor("a", 1.0),
        motor("b", 1.0),
        on("one", "spring", "a", two),
        on("two", "spring", "a", two),
    ]
    .concat();
    std::fs::write(dir.join("cases/floats.toml"), floats).unwrap();
    std::fs::write(dir.join("cases/warned.toml"), warned).unwrap();
    let _runner = Runner(dir.clone());
    let d = dir.to_string_lossy().to_string();
    let mut m = Mcp::start(&["--project", &d, "--root", &d]);

    let r = m.call("start_run", json!({"case": "cases/floats.toml"}));
    let e = &r["structuredContent"]["error"];
    let first = &e["data"]["diagnostics"][0];
    let made = run_folders(&dir);
    println!(
        "G1 error: code {} {} at {}; run folders {made}",
        e["code"], first["code"], first["path"]
    );
    let blocked = r["isError"] == true && e["code"] == 1003 && first["path"] == "motions.motor" && made == 0;

    let v = ok(&m.call("validate_case", json!({"case": "cases/warned.toml"})));
    let list: Vec<&Value> = v["diagnostics"].as_array().unwrap().iter().collect();
    let mut codes: Vec<&str> = list.iter().filter_map(|d| d["code"].as_str()).collect();
    codes.retain(|c| c.starts_with("MO"));
    codes.sort_unstable();
    let run = ok(&m.call("start_run", json!({"case": "cases/warned.toml"})))["run"].clone();
    let t0 = Instant::now();
    let state = loop {
        let w = ok(&m.call("wait_run", json!({"run": run, "timeout_s": 60})));
        if w["terminal"] == true || t0.elapsed() > Duration::from_secs(300) {
            break w["state"].clone();
        }
    };
    println!("G1 warnings: {codes:?}, ok {}; the run is {state}", v["ok"]);
    let ran = v["ok"] == true && codes == ["MO102", "MO102", "MO104", "MO201"] && state == "finished";
    println!("G1: {}", if blocked && ran { "met" } else { "MISSED" });
    assert!(blocked && ran);
}
