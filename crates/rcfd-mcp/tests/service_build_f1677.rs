//! ADR 1761 (F-1677): the project tools name the solver of the project's run service. B1 the service of another build has
//! a run at work: `start_run`, its dry run and `runner_config` name that solver and warn. B2 with a service of the tools'
//! own build `start_run` answers as before, and the other two name the solver without a warning.
//!
//! The other build is a copy of `rcfd` and `rcfd-runner` whose `rcfd` has 16 more bytes at its end.

mod common;

use common::*;
use rcfd_runner::client::Client;
use rcfd_runner::records::{RunSettings, RunState};
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(120);

fn exe(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
}

/// Ends the runs that are not over and the service, and removes the project and the other build.
struct Clean(PathBuf, PathBuf);

impl Drop for Clean {
    fn drop(&mut self) {
        let c = Client::new(&self.0, exe(&self.1, "rcfd-runner"));
        for (id, s) in c.list().unwrap_or_default() {
            if !s.state.is_terminal() {
                let _ = c.cancel(&id);
                let _ = c.wait(&id, Duration::from_secs(20));
            }
        }
        let _ = c.shutdown(Duration::from_secs(20));
        let root = self.0.parent().unwrap();
        let t0 = Instant::now();
        while std::fs::remove_dir_all(root).is_err() && t0.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

fn tool(m: &mut Mcp, name: &str, args: Value) -> Value {
    let r = m.call(name, args);
    assert_eq!(r["isError"], false, "{name}: {r}");
    r["structuredContent"].clone()
}

fn keys(v: &Value) -> Vec<&str> {
    v.as_object().unwrap().keys().map(String::as_str).collect()
}

#[test]
fn the_tools_name_the_solver_of_the_service() {
    binaries();
    let dir = project("f1677");
    let own = Path::new(env!("CARGO_BIN_EXE_rcfd-mcp")).parent().unwrap();
    let other = dir.parent().unwrap().join("other-build");
    let _clean = Clean(dir.clone(), other.clone());
    std::fs::create_dir_all(&other).unwrap();
    for name in ["rcfd", "rcfd-runner"] {
        std::fs::copy(exe(own, name), exe(&other, name)).unwrap();
    }
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .open(exe(&other, "rcfd"))
        .unwrap();
    f.write_all(b"sixteen bytes...").unwrap();
    drop(f);
    let hash = |bin: &Path| {
        json!(rcfd_project::records::hash_bytes(
            &std::fs::read(exe(bin, "rcfd")).unwrap()
        ))
    };
    let d = dir.to_string_lossy().to_string();
    let case = json!({"case": "cases/cavity.toml"});
    let dry = json!({"case": "cases/cavity.toml", "dry_run": true});

    // B2 with no service yet, and with the tools' own
    let mut m = Mcp::start(&["--project", &d, "--root", &d]);
    let r = tool(&mut m, "start_run", dry.clone())["runner"].clone();
    assert_eq!((&r["running"], &r["would_start"]), (&json!(false), &json!(true)), "{r}");
    assert_eq!(r["solver"]["build"]["exe_hash"], hash(own));
    let r = tool(&mut m, "start_run", case.clone());
    assert_eq!(keys(&r), ["case", "run", "state", "store"], "{r}");
    let c = Client::new(&dir, exe(own, "rcfd-runner"));
    assert!(c.wait(r["run"].as_str().unwrap(), LIMIT).unwrap().state.is_terminal());
    for s in [
        tool(&mut m, "start_run", dry.clone())["runner"].clone(),
        tool(&mut m, "runner_config", json!({}))["service"].clone(),
    ] {
        eprintln!("B2: {s}");
        assert_eq!(s["running"], true);
        assert_eq!(s["same_build"], true);
        assert_eq!(s["warning"], Value::Null);
        assert_eq!(s["solver"]["path"], json!(exe(own, "rcfd")));
        assert_eq!(s["solver"]["build"]["exe_hash"], hash(own));
    }

    // B1: the service of the other build, with a run at work
    // (as after an update: the tools' build has not served this project yet)
    c.shutdown(LIMIT).unwrap();
    std::fs::remove_file(dir.join(".rcfd/service-order.json")).unwrap();
    let o = Client::new(&dir, exe(&other, "rcfd-runner"));
    let settings = RunSettings {
        mem_mb: Some(10),
        set: vec!["solver.max_iterations=10000000".into()],
        ..RunSettings::default()
    };
    let long = o.start(&dir.join("cases/cavity.toml"), &settings).unwrap();
    let t0 = Instant::now();
    while o.status(&long).unwrap().state != RunState::Running {
        assert!(t0.elapsed() < LIMIT, "no run at work");
        std::thread::sleep(Duration::from_millis(20));
    }
    for s in [
        tool(&mut m, "start_run", dry)["runner"].clone(),
        tool(&mut m, "runner_config", json!({}))["service"].clone(),
        tool(&mut m, "start_run", case)["service"].clone(),
    ] {
        eprintln!("B1: {s}");
        assert_eq!(s["running"], true);
        assert_eq!(s["same_build"], false);
        assert_eq!(s["solver"]["path"], json!(exe(&other, "rcfd")));
        assert_eq!(s["solver"]["build"]["exe_hash"], hash(&other));
        assert_eq!(s["tools"]["build"]["exe_hash"], hash(own));
        let w = s["warning"].as_str().unwrap();
        assert!(w.contains("run(s)") && w.contains("rcfd-runner ensure"), "{w}");
    }
}
