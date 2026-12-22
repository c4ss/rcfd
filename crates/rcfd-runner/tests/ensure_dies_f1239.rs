//! F-1239, ADR 1244 addendum 5: a runner that takes the project's lock and dies before it has written
//! `.rcfd/runner.json` is reported by `Client::ensure_runner_pid` at once, with its exit code; the start does not hang and
//! does not answer that a runner is there. The runner dies by itself: a folder stands where it writes the record.

use rcfd_runner::client::Client;
use serde_json::json;
use std::time::{Duration, Instant};

/// Starts, each in a fresh project: the lock is held for a moment only, and a start that took it for ready would see it
/// in some of them.
const STARTS: usize = 10;

#[test]
fn a_runner_that_dies_between_its_lock_and_its_record_is_an_error_at_once() {
    let mut wrong = Vec::new();
    let mut slowest = Duration::ZERO;
    for i in 0..STARTS {
        let dir = std::env::temp_dir().join(format!("rcfd_runner_f1239d_{}_{i}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".rcfd/runner.json/in-the-way")).unwrap();
        let cfg = json!({"max_runs": 1, "cpu_threads": 8, "mem_budget_mb": 100_000, "poll_ms": 100});
        std::fs::write(dir.join(".rcfd/runner-config.json"), cfg.to_string()).unwrap();
        let client = Client::new(&dir, env!("CARGO_BIN_EXE_rcfd-runner"));
        let t0 = Instant::now();
        let r = client.ensure_runner_pid();
        slowest = slowest.max(t0.elapsed());
        // the premise: it got past the lock (the runner's first line in the log is written under it)
        let log = std::fs::read_to_string(dir.join(".rcfd/runner.log")).unwrap_or_default();
        assert!(
            log.contains("started"),
            "start {i}: the runner never held the lock: {log:?}"
        );
        if !matches!(&r, Err(e) if e.contains("exit code 1")) || client.runner_running() {
            wrong.push((i, r));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    eprintln!("F-1239: {STARTS} runners that die before the record: slowest answer {slowest:?}, wrong {wrong:?}");
    assert!(wrong.is_empty(), "not reported as a failed start: {wrong:?}");
    assert!(slowest < Duration::from_secs(5), "{slowest:?}");
}
