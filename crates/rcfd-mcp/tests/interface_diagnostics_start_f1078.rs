//! F-1078 (ADR 1329), V7: `start_run` refuses a case whose solid turns about another axis than its motion (CP007) and queues
//! nothing; the same case with one axis starts. Through the `rcfd-mcp` binary with the real runner; needs `rcfd` and
//! `rcfd-runner` next to it (one cargo build profile).

mod common;

use common::*;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::Duration;

/// Ends the project's runner on drop.
struct Runner(PathBuf, PathBuf);

impl Drop for Runner {
    fn drop(&mut self) {
        let _ = rcfd_runner::client::Client::new(&self.0, &self.1).shutdown(Duration::from_secs(10));
    }
}

/// A solved rotor on the generated annulus with the inertia of `solids/<file>`.
fn flow(file: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"annulus_3d_cylindrical_interface\"\nnx = 48\nnx_right = 40\nny = 3\nnz = 1\nny_right = 3\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n\n[mesh.sliding]\nmotion = \"rotor\"\nrotor_walls = \"rotating\"\n\n[physics]\nnu = 1.0\n\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n[boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n[solver]\nalgorithm = \"piso\"\ndt = 0.005\nend_time = {:?}\n\n[motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\n\n[motions.rotor.initial]\nangular_velocity = 1.0\n\n[motions.rotor.inertia_from]\nsolid_case = \"{file}\"\nset = \"all\"\n",
        0.02
    )
}

/// A bar that turns about `axis`.
fn bar(axis: [f64; 3]) -> String {
    format!(
        "[mesh]\nelement = \"hex8\"\norigin = [0.0, 0.0, 0.0]\nlengths = [0.5, 0.1, 0.08]\ndivisions = [8, 2, 2]\n\n[materials.steel]\nyoungs_modulus = 2.1e11\npoisson_ratio = 0.3\ndensity = 7.85\n\n[constraints.c]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n[loads.spin]\nkind = \"centrifugal\"\naxis = {axis:?}\nspeed = 1.0\n"
    )
}

fn errors(d: &Value) -> Vec<String> {
    d["diagnostics"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|x| x["severity"] == "error")
        .map(|x| {
            format!(
                "{} {}",
                x["code"].as_str().unwrap_or(""),
                x["path"].as_str().unwrap_or("")
            )
        })
        .collect()
}

#[test]
fn v7_start_run_refuses_two_axes() {
    let dir = scratch("f1078-v7").join("proj");
    Project::create(&dir, "f1078-v7", "test").unwrap();
    let runner = binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
    let _runner = Runner(dir.clone(), runner);
    for (name, text) in [
        ("bar_z", bar([0.0, 0.0, 1.0])),
        ("bar_tilted", bar([1e-3, 0.0, 1.0])),
        ("clean", flow("bar_z.toml")),
        ("tilted", flow("bar_tilted.toml")),
    ] {
        std::fs::write(dir.join(format!("cases/{name}.toml")), text).unwrap();
    }
    let d = dir.to_string_lossy().to_string();
    let mut m = Mcp::start(&["--project", &d, "--root", &d]);
    let want = ["CP007 motions.rotor.axis"];
    let seen = errors(&ok(&m.call("validate_case", json!({"case": "cases/tilted.toml"}))));
    let r = m.call("start_run", json!({"case": "cases/tilted.toml"}));
    let e = &r["structuredContent"]["error"];
    let (code, given) = (e["code"].clone(), errors(&e["data"]));
    let folders = std::fs::read_dir(dir.join("runs")).map_or(0, |x| x.count());
    let journal = std::fs::read_to_string(dir.join(".rcfd/edits.jsonl")).unwrap_or_default();
    let queued = folders + journal.lines().filter(|l| l.contains("\"run_submitted\"")).count();
    let refused = seen == want && r["isError"] == true && code == 1003 && given == want && queued == 0;
    let control = m.call("start_run", json!({"case": "cases/clean.toml"}));
    let started = control["isError"] == false;
    if started {
        // a run that has ended already refuses the request; either way it is over
        let _ = m.call("cancel_run", json!({"run": control["structuredContent"]["run"]}));
    }
    let met = refused && started;
    println!(
        "V7: validate_case {seen:?}; start_run code {code} with {given:?}, queued {queued} (limit 1003, {want:?}, 0); with one axis started: {started}: {}",
        if met { "met" } else { "MISSED" }
    );
    assert!(met, "V7: {r} {control}");
}
