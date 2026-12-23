//! F-1239, ADR 1244 addendum 7: `Client::ensure_runner_pid` and the record of a runner it did not start.
//! H1: a runner that holds the lock and has not written `.rcfd/runner.json` yet is waited for. H2: the same with the
//! record of a killed runner in place. H3: a start that lost the race waits for the winner's record and does not take the
//! killed runner's. H4: a holder that never writes is an error after 10 s. H5: a holder that dies is replaced.
//!
//! The delay is made here: the holder is this test program under the name `rcfd-runner` (the name the liveness query asks
//! for), which takes the sign and the lock as `runner::serve` does and writes the record after a given time. Processes are
//! killed only through the handles the test holds, or by the pid a start returned.

use rcfd_runner::client::{Client, RunnerOutput};
use rcfd_runner::sys;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const RUNNER: &str = env!("CARGO_BIN_EXE_rcfd-runner");
const HOLDER: &str = "F1239_HOLDER";
/// From the lock to the record, ms.
const DELAY: u64 = 700;

/// Not a check: the holder's process. `F1239_HOLDER` = `<project>|<ms to the record>|<file to wait for, or empty>`.
#[test]
fn holder_process() {
    let Ok(arg) = std::env::var(HOLDER) else { return };
    let mut it = arg.split('|');
    let dot = Path::new(it.next().unwrap()).join(".rcfd");
    let ms: u64 = it.next().unwrap().parse().unwrap();
    let after = it.next().unwrap();
    while !after.is_empty() && !Path::new(after).exists() {
        std::hint::spin_loop();
    }
    let _sign = sys::RunnerSign::hold(&dot);
    let _lock = sys::acquire_lock(&dot.join("runner.lock"))
        .unwrap()
        .expect("the lock is free");
    std::thread::sleep(Duration::from_millis(ms));
    let new = dot.join("new.json");
    std::fs::write(&new, json!({"pid": std::process::id()}).to_string()).unwrap();
    std::fs::rename(&new, dot.join("runner.json")).unwrap();
    std::thread::sleep(Duration::from_secs(60));
}

struct Proj {
    dir: PathBuf,
    client: Client,
    holder: Option<Child>,
    started: Option<u32>,
}

impl Proj {
    fn new(name: &str) -> Proj {
        let dir = std::env::temp_dir().join(format!("rcfd_runner_f1239h_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".rcfd")).unwrap();
        std::fs::write(
            dir.join(".rcfd/runner-config.json"),
            r#"{"max_runs": 1, "poll_ms": 50}"#,
        )
        .unwrap();
        let client = Client::new(&dir, RUNNER).with_output(RunnerOutput::File(dir.join("out.log")));
        Proj {
            dir,
            client,
            holder: None,
            started: None,
        }
    }

    /// Start the holder; its pid.
    fn hold(&mut self, ms: u64, after: &str) -> u32 {
        let exe = self.dir.join(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
        let this = std::env::current_exe().unwrap();
        // Unix: a link, not a copy: a copy cannot be started while a process another test starts still holds it open for
        // writing ("Text file busy")
        #[cfg(unix)]
        std::os::unix::fs::symlink(this, &exe).unwrap();
        #[cfg(not(unix))]
        std::fs::copy(this, &exe).unwrap();
        let c = Command::new(exe)
            .args(["--exact", "holder_process"])
            .env(HOLDER, format!("{}|{ms}|{after}", self.dir.display()))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        self.holder.insert(c).id()
    }

    fn until_held(&self) {
        let t0 = Instant::now();
        while !self.client.runner_running() {
            assert!(t0.elapsed() < Duration::from_secs(20), "set-up: the lock is not held");
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(self.record() != self.holder.as_ref().map(Child::id), "set-up: too late");
    }

    /// The record of a runner that was killed: the pid of a process that has ended.
    fn plant_old(&self) -> u32 {
        let mut c = Command::new(RUNNER)
            .arg("--help")
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        c.wait().unwrap();
        std::fs::write(self.dir.join(".rcfd/runner.json"), json!({"pid": c.id()}).to_string()).unwrap();
        c.id()
    }

    /// The pid in the record, read once.
    fn record(&self) -> Option<u32> {
        let v: Value = serde_json::from_slice(&std::fs::read(self.dir.join(".rcfd/runner.json")).ok()?).ok()?;
        v["pid"].as_u64().and_then(|p| u32::try_from(p).ok())
    }

    /// The start's answer, the record at its return, and its time.
    fn ensure(&mut self) -> (Result<Option<u32>, String>, Option<u32>, Duration) {
        let t0 = Instant::now();
        let r = self.client.ensure_runner_pid();
        let (record, took) = (self.record(), t0.elapsed());
        self.started = r.clone().ok().flatten();
        (r, record, took)
    }
}

impl Drop for Proj {
    fn drop(&mut self) {
        if let Some(c) = &mut self.holder {
            let _ = c.kill();
            let _ = c.wait();
        }
        if let Some(p) = self.started.filter(|&p| sys::pid_alive(p, "rcfd-runner")) {
            sys::kill(p);
        }
        std::thread::sleep(Duration::from_millis(200));
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn h1_a_live_runner_without_its_record_is_waited_for() {
    let mut p = Proj::new("h1");
    let pid = p.hold(DELAY, "");
    p.until_held();
    let (r, record, took) = p.ensure();
    eprintln!("H1: holder {pid}: {r:?} after {took:?}, record {record:?}");
    assert_eq!((r, record), (Ok(None), Some(pid)));
    // with its record there, the answer is at once
    let (r, record, took) = p.ensure();
    eprintln!("H1: again {r:?} after {took:?}");
    assert_eq!((r, record), (Ok(None), Some(pid)));
    assert!(took < Duration::from_millis(500), "{took:?}");
}

#[test]
fn h2_the_record_of_a_killed_runner_is_not_the_live_ones() {
    let mut p = Proj::new("h2");
    let old = p.plant_old();
    let pid = p.hold(DELAY, "");
    p.until_held();
    let (r, record, took) = p.ensure();
    eprintln!("H2: old {old}, holder {pid}: {r:?} after {took:?}, record {record:?}");
    assert_eq!((r, record), (Ok(None), Some(pid)));
}

#[test]
fn h3_a_start_that_lost_the_race_waits_for_the_winners_record() {
    let mut p = Proj::new("h3");
    let old = p.plant_old();
    // the started runner reads its budgets before it asks for the lock: a long file lets the holder be first
    let mut cfg = " ".repeat(64 << 20);
    cfg.push_str(r#"{"max_runs": 1, "poll_ms": 50}"#);
    std::fs::write(p.dir.join(".rcfd/runner-config.json"), cfg).unwrap();
    // the start opens its output file just before it starts the runner
    let out = p.dir.join("out.log").display().to_string();
    let pid = p.hold(3000, &out);
    std::thread::sleep(Duration::from_millis(500));
    assert!(!p.client.runner_running(), "set-up: the holder did not wait");
    let (r, record, took) = p.ensure();
    eprintln!("H3: old {old}, holder {pid}: {r:?} after {took:?}, record {record:?}");
    let lost = r
        .clone()
        .unwrap()
        .expect("set-up: the holder came before the start looked");
    assert_ne!(record, Some(lost), "set-up: the started runner won");
    assert_eq!(
        record,
        Some(pid),
        "the start took the record of the killed runner {old}"
    );
}

#[test]
fn h4_a_live_runner_that_never_writes_its_record_is_an_error() {
    let mut p = Proj::new("h4");
    p.hold(40_000, "");
    p.until_held();
    let (r, record, took) = p.ensure();
    eprintln!("H4: {r:?} after {took:?}, record {record:?}");
    let e = r.expect_err("a runner without a record was taken as ready");
    assert!(e.contains("runner.json") && e.contains("was not written"), "{e}");
    assert!((10.0..13.0).contains(&took.as_secs_f64()), "{took:?}");
}

#[test]
fn h5_a_live_runner_that_dies_before_its_record_is_replaced() {
    let mut p = Proj::new("h5");
    let old = p.hold(40_000, "");
    p.until_held();
    let mut c = p.holder.take().unwrap();
    let killer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        let _ = c.kill();
        let _ = c.wait();
    });
    let (r, record, took) = p.ensure();
    killer.join().unwrap();
    eprintln!("H5: holder {old} killed: {r:?} after {took:?}, record {record:?}");
    let new = r.unwrap().expect("no runner was started");
    assert_eq!(record, Some(new));
    assert!(took < Duration::from_secs(5), "{took:?}");
}
