//! F-1239, ADR 1244: `Client::ensure_runner_pid` returns once the runner it started has written `.rcfd/runner.json`,
//! so a caller can read the record at once. Before, it returned when the lock was held, a moment before the record
//! (the runner writes it after it takes the lock), and the Studio's tests `runner-lifetime.spec.ts:240` and `:259`
//! read no file, or no pid, now and then. Processes are killed only by pids the test recorded.

use rcfd_runner::client::Client;
use rcfd_runner::sys;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

const RUNNER: &str = env!("CARGO_BIN_EXE_rcfd-runner");

/// Starts of a runner in a fresh project, each read at once.
const STARTS: usize = 10;

fn project(i: usize) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rcfd_runner_f1239_{}_{i}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join(".rcfd")).unwrap();
    let cfg = json!({"max_runs": 1, "cpu_threads": 8, "mem_budget_mb": 100_000, "poll_ms": 100,
                     "adopt_probe_ms": 500, "cancel_grace_ms": 10_000});
    std::fs::write(dir.join(".rcfd/runner-config.json"), cfg.to_string()).unwrap();
    dir
}

/// The pid in `runner.json`, read once (no waiting: that is the claim).
fn record_now(dir: &Path) -> Option<u32> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(".rcfd/runner.json")).ok()?).ok()?;
    v["pid"].as_u64().and_then(|p| u32::try_from(p).ok())
}

struct Cleanup {
    dirs: Vec<PathBuf>,
    pids: Vec<u32>,
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        for d in &self.dirs {
            let _ = Client::new(d, RUNNER).shutdown(Duration::from_secs(10));
        }
        for &p in &self.pids {
            if sys::pid_alive(p, "rcfd-runner") {
                sys::kill(p);
            }
        }
        std::thread::sleep(Duration::from_millis(200));
        for d in &self.dirs {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}

/// The record is there, and is the started runner's, in the one reading made as soon as the start returns.
#[test]
fn the_record_is_written_when_ensure_returns() {
    let mut clean = Cleanup {
        dirs: Vec::new(),
        pids: Vec::new(),
    };
    let mut missing = Vec::new();
    for i in 0..STARTS {
        let p = project(i);
        clean.dirs.push(p.clone());
        let started = Client::new(&p, RUNNER).ensure_runner_pid();
        let record = record_now(&p);
        let pid = started.clone().ok().flatten();
        clean.pids.extend(pid);
        assert!(pid.is_some(), "start {i}: {started:?}");
        if record != pid {
            missing.push((i, pid, record));
        }
    }
    eprintln!("F-1239: {STARTS} starts, record not the started runner's at the return: {missing:?}");
    assert!(
        missing.is_empty(),
        "runner.json not written when ensure_runner_pid returned: {missing:?}"
    );
}
