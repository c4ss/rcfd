//! ADR 0865 (F-997, clause a): a runner started detached inherits no handle of its caller but its own standard streams.
//! * H1: a parent `rcfd-runner ensure` with its stdout and stderr piped starts a runner and exits 0; both pipes reach EOF
//!   at most 3.0 s after its exit, and the runner lives at the return (lock held, `runner.json`'s pid alive). Its
//!   control H1c is this test on the code before the change (held at 3.0 s on Windows).
//! * H2: the same with `ensure --stdout`: the runner is given the caller's stdout and stderr, so stdout is still pending
//!   3.0 s after the parent's exit, and both EOFs come at most 5.0 s after the teardown's shutdown request.
//!
//! The file uses only what exists before the change (the CLI, the capture harness, `sys::lock_held`, `sys::pid_alive`,
//! `sys::kill`). Every test has its own project folder (`<temp>/rcfd_runner_h997_<pid>_<name>`); its runner is ended by
//! a `Drop` guard that runs when the test fails too: a shutdown request, a kill of the recorded pid if it still lives
//! 10 s later, then the folder's removal.

mod capture;

use rcfd_workspace::runner::sys;
use serde_json::Value;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const RUNNER: &str = env!("CARGO_BIN_EXE_rcfd-runner");

struct Proj {
    dir: PathBuf,
    pid: Option<u32>,
}

impl Proj {
    fn new(name: &str) -> Proj {
        let dir = std::env::temp_dir().join(format!("rcfd_runner_h997_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".rcfd")).unwrap();
        std::fs::write(
            dir.join(".rcfd/runner-config.json"),
            r#"{"max_runs": 1, "poll_ms": 50}"#,
        )
        .unwrap();
        Proj { dir, pid: None }
    }

    fn dot(&self) -> PathBuf {
        self.dir.join(".rcfd")
    }

    /// The pid of `runner.json`, read until it parses (at most 10 s); kept for the teardown.
    fn record(&mut self) -> Option<u32> {
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(10) {
            let pid = std::fs::read_to_string(self.dot().join("runner.json"))
                .ok()
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                .and_then(|v| v["pid"].as_u64())
                .and_then(|p| u32::try_from(p).ok());
            if pid.is_some() {
                self.pid = pid;
                return pid;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        None
    }

    /// End this project's runner (idempotent): a shutdown request, then a kill of the recorded pid after 10 s.
    fn end(&mut self) {
        let alive = |p: u32| sys::pid_alive(p, "rcfd-runner");
        if self.pid.is_none() {
            self.record();
        }
        if let Some(pid) = self.pid.filter(|p| alive(*p)) {
            let _ = std::fs::create_dir_all(self.dot());
            let _ = std::fs::write(self.dot().join("shutdown"), b"");
            let t0 = Instant::now();
            while alive(pid) && t0.elapsed() < Duration::from_secs(10) {
                std::thread::sleep(Duration::from_millis(50));
            }
            if alive(pid) {
                sys::kill(pid);
            }
        }
    }
}

impl Drop for Proj {
    fn drop(&mut self) {
        self.end();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// `rcfd-runner ensure --project <p> <extra>` with stdin null, stdout and stderr piped.
fn ensure(p: &Proj, extra: &[&str]) -> capture::Capture {
    let mut cmd = Command::new(RUNNER);
    cmd.args(["ensure", "--project", &p.dir.display().to_string()])
        .args(extra)
        .stdin(Stdio::null());
    capture::Capture::start(cmd)
}

/// ADR 0865 H1 (and H1c, the same test on the code before the change).
#[test]
fn h1_a_capturing_parent_of_ensure_reaches_eof_within_3_s_while_the_runner_lives() {
    let mut p = Proj::new("h1");
    let mut cap = ensure(&p, &[]);
    let exit = cap.wait_exit(Duration::from_secs(30));
    let code = cap.code();
    let pid = p.record();
    let returned = cap.until(exit + Duration::from_secs(3));
    let eof = [cap.eof_after(0, exit), cap.eof_after(1, exit)];
    let lock = sys::lock_held(&p.dot().join("runner.lock"));
    let alive = pid.is_some_and(|q| sys::pid_alive(q, "rcfd-runner"));
    let t_end = Instant::now();
    p.end();
    let after_end = cap.until(Instant::now() + Duration::from_secs(5));
    eprintln!(
        "H1: ensure exit {code:?} at {:?} s; EOFs (stdout, stderr) {eof:?} s after the exit (returned within 3.0 s: \
         {returned}); at the return the lock held {lock}, runner {pid:?} alive {alive}; after the teardown's shutdown: \
         returned {after_end}, stdout EOF {:?} s after the shutdown request",
        cap.exit_s(),
        cap.eof_after(0, t_end)
    );
    assert_eq!(code, Some(0), "set-up: ensure failed: {}", cap.text(1));
    assert!(
        returned,
        "H1: the parent's pipes did not reach EOF within 3.0 s of its exit"
    );
    assert!(eof.iter().all(|e| e.is_some_and(|s| s <= 3.0)), "H1: EOFs {eof:?} s");
    assert!(lock && alive, "H1: the runner did not live at the return");
}

/// ADR 0865 H2: the handles the runner is given reach it.
#[test]
fn h2_a_runner_given_the_callers_stdout_holds_it() {
    let mut p = Proj::new("h2");
    let mut cap = ensure(&p, &["--stdout"]);
    let exit = cap.wait_exit(Duration::from_secs(30));
    let code = cap.code();
    let pid = p.record();
    cap.until(exit + Duration::from_secs(3));
    let pending = cap.eof_after(0, exit).is_none();
    let alive = pid.is_some_and(|q| sys::pid_alive(q, "rcfd-runner"));
    let t_end = Instant::now();
    p.end();
    let after_end = cap.until(t_end + Duration::from_secs(5));
    let eof_end = [cap.eof_after(0, t_end), cap.eof_after(1, t_end)];
    eprintln!(
        "H2: ensure --stdout exit {code:?} at {:?} s; stdout pending 3.0 s after the exit {pending} (runner {pid:?} \
         alive {alive}); after the teardown's shutdown request: returned {after_end}, EOFs {eof_end:?} s",
        cap.exit_s()
    );
    assert_eq!(code, Some(0), "set-up: ensure --stdout failed: {}", cap.text(1));
    assert!(
        pending,
        "H2: the runner given the caller's stdout did not hold it 3.0 s after the parent's exit"
    );
    assert!(
        after_end && eof_end.iter().all(|e| e.is_some_and(|s| s <= 5.0)),
        "H2: EOFs {eof_end:?} s after the shutdown request"
    );
}
