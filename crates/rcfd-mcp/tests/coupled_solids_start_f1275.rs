//! F-1275 (ADR 1348): `start_run` starts the three cases with solids and the coupled algorithm that it refused, and they finish
//! (S1), the cavity with the Nusselt number of ADR 0029 (S2, S3); it still refuses five cases that cannot run (R4). Through the
//! `rcfd-mcp` binary with the real runner; it needs `rcfd` and `rcfd-runner` next to it.

mod common;

#[path = "../../rcfd-api/tests/coupled_solids_f1275/cases.rs"]
#[allow(dead_code)]
mod cases;

use cases::{algorithm, duct, split, three, MRF};
use common::*;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Ends the project's runner on drop.
struct Runner(PathBuf);

impl Drop for Runner {
    fn drop(&mut self) {
        let exe = binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
        let _ = rcfd_runner::client::Client::new(&self.0, exe).shutdown(Duration::from_secs(10));
    }
}

fn open(name: &str) -> (PathBuf, Runner, Mcp) {
    binaries();
    let dir = scratch(name).join("proj");
    Project::create(&dir, name, "test").unwrap();
    let d = dir.to_string_lossy().to_string();
    let m = Mcp::start(&["--project", &d, "--root", &d]);
    (dir.clone(), Runner(dir), m)
}

fn start(m: &mut Mcp, dir: &Path, name: &str, text: &str) -> Value {
    std::fs::write(dir.join(format!("cases/{name}.toml")), text).unwrap();
    m.call("start_run", json!({"case": format!("cases/{name}.toml")}))
}

fn row(ok: &mut bool, id: &str, holds: bool, measured: &str) {
    println!("{id}: {measured} {}", if holds { "met" } else { "MISSED" });
    *ok &= holds;
}

#[test]
fn s1_s2_s3_the_three_cases_start_and_finish() {
    let (dir, _runner, mut m) = open("f1275-s");
    let mut runs = Vec::new();
    for (name, text) in three() {
        let r = start(&mut m, &dir, name, &text);
        assert!(r["isError"] != true, "{name}: {}", r["structuredContent"]);
        runs.push((name, ok(&r)["run"].clone()));
    }
    let mut all = true;
    for (name, run) in &runs {
        let t0 = Instant::now();
        let state = loop {
            let w = ok(&m.call("wait_run", json!({"run": run, "timeout_s": 60})));
            if w["terminal"] == true || t0.elapsed() > Duration::from_secs(900) {
                break w["state"].clone();
            }
        };
        row(
            &mut all,
            &format!("S1 {name}"),
            state == "finished",
            &format!("{state}"),
        );
    }
    let cavity = runs[0].1.as_str().unwrap();
    let metrics = ok(&m.call("read_metrics", json!({"runs": [cavity]})));
    let reports = &metrics["metrics"][cavity]["reports"];
    println!("reports of the cavity: {reports}");
    let value = |n: &str| {
        let v = &reports[n];
        v.as_f64().or(v["value"].as_f64()).unwrap_or(f64::NAN)
    };
    let (q_in, q_out) = (value("q_in"), value("q_out"));
    let nusselt = -q_in / (1.2 / 60.0);
    let error = (nusselt / 1.118 - 1.0).abs();
    row(
        &mut all,
        "S2",
        error <= 2e-2,
        &format!("Nu {nusselt:.4} against 1.118, {error:.2e} (limit <= 2e-2)"),
    );
    let balance = (q_in + q_out).abs() / q_in.abs();
    row(
        &mut all,
        "S3",
        balance <= 1e-9,
        &format!("heat balance {balance:.2e} (limit <= 1e-9)"),
    );
    assert!(all);
}

#[test]
fn r4_what_cannot_run_is_not_started() {
    let (dir, _runner, mut m) = open("f1275-r");
    let list = [
        ("simple", algorithm(&duct(8), "simple"), "solver.frozen_flow"),
        ("pimple", algorithm(&duct(8), "pimple"), "solver.frozen_flow"),
        ("reference_cell", cases::cavity(60, 50, 0), "solver.p_ref_cell"),
        ("split", split(), "solids.slab.zone"),
        ("mrf", duct(8) + MRF, "sources.rotor.type"),
    ];
    let mut all = true;
    for (name, text, key) in list {
        let r = start(&mut m, &dir, name, &text);
        let e = &r["structuredContent"]["error"];
        let found = e["data"]["diagnostics"].as_array().cloned().unwrap_or_default();
        let paths: Vec<&str> = found.iter().filter_map(|d| d["path"].as_str()).collect();
        let folders = std::fs::read_dir(dir.join("runs")).map_or(0, |rd| rd.count());
        let holds = r["isError"] == true && e["code"] == 1003 && paths.contains(&key) && folders == 0;
        let measured = format!("code {}, at {paths:?}, {folders} run folders", e["code"]);
        row(&mut all, &format!("R4 {name}"), holds, &measured);
    }
    assert!(all);
}
