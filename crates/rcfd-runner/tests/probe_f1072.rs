//! ADR 1269 (F-1072): is a solver that reads as "dead" really gone, or did the query of the process list fail? Checks D
//! (an ignored record of 20 trials), A1, B0/B1 and B2. The independent look at a solver is its liveness file, which it
//! alone holds for as long as it lives (ADR 0229 D3), so the file is for Windows. Processes are stopped only by pids that
//! the test recorded.
#![cfg(windows)]

use rcfd_runner::client::Client;
use rcfd_runner::records::{RunSettings, RunState, RunStatus};
use rcfd_runner::sys;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant, SystemTime};

const RUNNER: &str = env!("CARGO_BIN_EXE_rcfd-runner");
/// The steps of `runner_w47b`'s S4a.
const STEPS: u64 = if cfg!(debug_assertions) { 1250 } else { 4000 };
const SHORT: u64 = 60;
/// `runner_w47b`'s case.
const CASE: &str = r#"
title = "run-service cavity"
[mesh]
generator = "cavity_2d"
nx = 12
ny = 12
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 400
tolerance_u = 1e-14
tolerance_p = 1e-14
"#;

fn wait_until(timeout: Duration, mut f: impl FnMut() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed() < timeout {
        if f() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    f()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rcfd_probe_f1072_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Project {
    dir: PathBuf,
    client: Client,
    ids: Vec<String>,
}

impl Project {
    /// S4a's project: one long run and two short ones, one at a time.
    fn new(name: &str) -> Project {
        let dir = scratch(name);
        std::fs::create_dir_all(dir.join("cases")).unwrap();
        std::fs::create_dir_all(dir.join(".rcfd")).unwrap();
        std::fs::write(dir.join("cases/cavity.toml"), CASE).unwrap();
        let config = json!({"max_runs": 1, "cpu_threads": 8, "mem_budget_mb": 100_000, "poll_ms": 100,
                            "adopt_probe_ms": 500, "cancel_grace_ms": 10_000});
        std::fs::write(dir.join(".rcfd/runner-config.json"), config.to_string()).unwrap();
        let client = Client::new(&dir, RUNNER);
        let ids = [STEPS, SHORT, SHORT].map(|n| {
            let s = RunSettings {
                set: vec![format!("solver.max_iterations={n}")],
                ..RunSettings::default()
            };
            client.submit(&dir.join("cases/cavity.toml"), &s).unwrap()
        });
        Project {
            dir,
            client,
            ids: ids.to_vec(),
        }
    }

    fn wait_state(&self, pred: impl Fn(&RunStatus) -> bool) -> RunStatus {
        let mut last = None;
        let ok = wait_until(Duration::from_secs(60), || {
            last = self.client.status(&self.ids[0]).ok();
            last.as_ref().is_some_and(&pred)
        });
        assert!(ok, "condition not met; last status {last:?}");
        last.unwrap()
    }

    fn runner_pid(&self) -> u32 {
        let text = std::fs::read_to_string(self.dir.join(".rcfd/runner.json")).unwrap();
        serde_json::from_str::<Value>(&text).unwrap()["pid"].as_u64().unwrap() as u32
    }

    /// Kill the runner and wait until its lock is free, as S4a does.
    fn kill_runner(&self) {
        assert!(sys::kill(self.runner_pid()));
        assert!(wait_until(Duration::from_secs(5), || !self.client.runner_running()));
    }

    /// The independent look at the first run's solver.
    fn held(&self) -> Option<bool> {
        sys::held(&self.dir.join(".rcfd/alive").join(&self.ids[0]))
    }

    /// The solver's finish event, and when its stream was last written.
    fn finish(&self) -> Option<(Value, SystemTime)> {
        let p = self.dir.join("runs").join(&self.ids[0]).join("solver-status.jsonl");
        let last: Value = serde_json::from_str(std::fs::read_to_string(&p).ok()?.lines().last()?).ok()?;
        (last["event"] == "finish").then(|| (last, std::fs::metadata(&p).unwrap().modified().unwrap()))
    }

    fn events(&self) -> String {
        std::fs::read_to_string(self.dir.join("runs").join(&self.ids[0]).join("events.jsonl")).unwrap_or_default()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = self.client.shutdown(Duration::from_secs(10));
        // the solver ends by itself; one that is held is killed by the pid its status names while its file says it lives
        if self.held() == Some(true) {
            if let Some(p) = self.client.status(&self.ids[0]).ok().and_then(|s| s.pid) {
                sys::kill(p);
            }
        }
        std::thread::sleep(Duration::from_millis(200));
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The query of `sys::pid_alive`, with everything it answers.
fn tasklist(pid: u32) -> Output {
    Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn has_pid(o: &Output, pid: u32) -> bool {
    let want = format!("\"rcfd.exe\",\"{pid}\"");
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .any(|l| l.to_ascii_lowercase().starts_with(&want))
}

fn show(o: &Output) -> String {
    let t = |b: &[u8]| String::from_utf8_lossy(b).trim().to_string();
    format!("{}, stdout [{}], stderr [{}]", o.status, t(&o.stdout), t(&o.stderr))
}

fn started(s: &RunStatus) -> bool {
    s.state == RunState::Running && s.step >= 5
}

/// D: S4a up to its assertion, 20 times. Nothing is asserted on the answers: this is a record.
#[test]
#[ignore = "ADR 1269 D: a record of 20 trials, run in batches"]
fn d_s4a_up_to_its_assertion() {
    for n in 0..20 {
        let p = Project::new(&format!("d{n}"));
        p.client.ensure_runner().unwrap();
        let st = p.wait_state(started);
        let pid = st.pid.unwrap();
        let (seen, t0) = (Instant::now(), Instant::now());
        p.kill_runner();
        let to_probe = t0.elapsed().as_secs_f64();
        let before = p.held();
        let (at, t1) = (SystemTime::now(), Instant::now());
        let o = tasklist(pid);
        let took = t1.elapsed().as_secs_f64();
        let after = p.held();
        let had_finish = p.finish().is_some();
        let alive = has_pid(&o, pid);
        let class = match (alive, after) {
            (true, _) => "alive",
            (_, Some(false)) if had_finish && o.status.success() && !o.stdout.is_empty() => "DEAD A",
            (_, Some(true)) => "DEAD B",
            _ => "DEAD C",
        };
        assert!(wait_until(Duration::from_secs(60), || p.held() == Some(false)));
        let margin = p.finish().map(|(_, m)| match m.duration_since(at) {
            Ok(d) => d.as_secs_f64(),
            Err(e) => -e.duration().as_secs_f64(),
        });
        println!(
            "D {n}: {class}; step {} seen, kill and lock {to_probe:.3} s, probe {took:.3} s; file held {before:?} then \
             {after:?}; finish event at the probe's end {had_finish}; finish less probe start {margin:.3?} s; life after \
             the kill began {:.3} s; {}",
            st.step,
            seen.elapsed().as_secs_f64(),
            if alive { String::new() } else { show(&o) }
        );
    }
}

/// A1: a solver that has ended by itself is what `s4a`'s assertion calls "died with the runner".
#[test]
fn a1_a_solver_that_has_ended_reads_as_gone() {
    let p = Project::new("a1");
    p.client.ensure_runner().unwrap();
    let pid = p.wait_state(started).pid.unwrap();
    p.kill_runner();
    assert!(wait_until(Duration::from_secs(60), || p.held() == Some(false)));
    let o = tasklist(pid);
    let finish = p.finish();
    println!("A1: {}; finish event {:?}", show(&o), finish.as_ref().map(|f| &f.0));
    assert!(finish.is_some() && o.status.success() && !o.stdout.is_empty() && !has_pid(&o, pid));
    assert!(!sys::pid_alive(pid, "rcfd"));
}

/// A folder where the first `tasklist` that std finds (the folder of the calling program) refuses its arguments.
fn failing_folder(name: &str) -> PathBuf {
    let dir = scratch(name);
    std::fs::copy(RUNNER, dir.join("tasklist.exe")).unwrap();
    let o = Command::new(dir.join("tasklist.exe"))
        .args(["/FI", "PID eq 4", "/FO", "CSV", "/NH"])
        .output()
        .unwrap();
    assert!(!o.status.success() && o.stdout.is_empty(), "set-up: {}", show(&o));
    dir
}

/// Not a test: `sys::pid_alive` in the process that B1 starts.
#[test]
#[ignore = "started by b1_a_failed_query_is_not_a_death"]
fn child_asks() {
    let Ok(pid) = std::env::var("F1072_PID") else { return };
    let name = std::env::var("F1072_NAME").unwrap();
    println!("answer={}", sys::pid_alive(pid.parse().unwrap(), &name));
}

fn asked_from(dir: &Path, pid: u32, name: &str) -> bool {
    let exe = dir.join("asks.exe");
    if !exe.exists() {
        std::fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
    }
    let o = Command::new(exe)
        .args(["child_asks", "--exact", "--ignored", "--nocapture"])
        .env("F1072_PID", pid.to_string())
        .env("F1072_NAME", name)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    match (text.contains("answer=true"), text.contains("answer=false")) {
        (true, false) => true,
        (false, true) => false,
        _ => panic!("no answer: {text}"),
    }
}

/// B0 on the code before the correction (fails), B1 after it: a query that fails says nothing about the process.
#[test]
fn b1_a_failed_query_is_not_a_death() {
    let me = std::env::current_exe().unwrap();
    let name = me.file_stem().unwrap().to_string_lossy().into_owned();
    let mut ended = Command::new(RUNNER)
        .arg("--help")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    ended.wait().unwrap();
    let (real, failing) = (scratch("b1real"), failing_folder("b1"));
    let control = (
        asked_from(&real, std::process::id(), &name),
        asked_from(&real, ended.id(), "rcfd-runner"),
    );
    let got = asked_from(&failing, std::process::id(), &name);
    println!("B1: with tasklist (live, ended) {control:?}; with a failing one, live: {got}");
    for d in [real, failing] {
        let _ = std::fs::remove_dir_all(d);
    }
    assert_eq!(control, (true, false), "B1 controls");
    assert!(got, "B1: a live process reads as dead when the query fails");
}

/// B2: a runner whose `tasklist` always fails still adopts and finishes a live run that holds its liveness file.
#[test]
fn b2_a_runner_without_a_process_list_keeps_a_live_run() {
    let bin = failing_folder("b2bin");
    let solver = Path::new(RUNNER).with_file_name("rcfd.exe");
    std::fs::copy(RUNNER, bin.join("rcfd-runner.exe")).unwrap();
    std::fs::copy(solver, bin.join("rcfd.exe")).unwrap();
    let mut p = Project::new("b2");
    p.client = Client::new(&p.dir, bin.join("rcfd-runner.exe"));
    p.client.ensure_runner().unwrap();
    p.wait_state(started);
    // held between two steps, so that it cannot end before the new runner looks
    p.client.pause(&p.ids[0]).unwrap();
    p.wait_state(|s| s.state == RunState::Paused || s.state.is_terminal());
    p.kill_runner();
    assert_eq!(p.held(), Some(true), "set-up: the solver ended before it was held");
    p.client.ensure_runner().unwrap();
    assert!(wait_until(Duration::from_secs(10), || p
        .events()
        .contains("\"adopted\"")));
    std::thread::sleep(Duration::from_millis(2500)); // five probe periods
    let during = p.client.status(&p.ids[0]).unwrap().state;
    p.client.resume(&p.ids[0]).unwrap();
    let end = p.client.wait(&p.ids[0], Duration::from_secs(60)).unwrap();
    println!(
        "B2: {during:?} after five probe periods, then {:?} {:?}",
        end.state, end.reason
    );
    assert_eq!((during, end.state), (RunState::Paused, RunState::Finished));
    drop(p);
    let _ = std::fs::remove_dir_all(bin);
}
