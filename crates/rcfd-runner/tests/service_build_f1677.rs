//! ADR 1761 (F-1677): a run service of another build of `rcfd` is named, and hands over when nothing runs or waits.
//! A1 the hand-over of an idle service; A2, A3 a service with a run at work stays, `run.json` names its solver, at the
//! latest from the launch on, and the warning says so; A4, A5 no going back and forth, and the user's word; A6 a service
//! of before this record; A7 the same bytes elsewhere; A8 the adoption of a run at work by the service of another build.
//! A9 is in `src/service.rs`.
//!
//! Two builds from one: folder B's `rcfd` has 16 more bytes at its end. One test, because a program that was copied a
//! moment ago cannot be started on Linux while another thread of the copier starts a process.

use rcfd_runner::client::Client;
use rcfd_runner::records::{RunSettings, RunState};
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const RUNNER: &str = env!("CARGO_BIN_EXE_rcfd-runner");
const LIMIT: Duration = Duration::from_secs(120);

/// A cavity of 10 by 10 cells that only its step cap ends.
const CASE: &str = r#"
title = "f1677 cavity"
[mesh]
generator = "cavity_2d"
nx = 10
ny = 10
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
max_iterations = 30
tolerance_u = 1e-14
tolerance_p = 1e-14
"#;

fn exe(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
}

/// `rcfd` and `rcfd-runner` in `to`; `more` is written behind the last byte of `rcfd`.
fn build(to: &Path, more: &[u8]) {
    let from = Path::new(RUNNER).parent().unwrap();
    assert!(exe(from, "rcfd").is_file(), "build rcfd-cli first");
    std::fs::create_dir_all(to).unwrap();
    for name in ["rcfd", "rcfd-runner"] {
        std::fs::copy(exe(from, name), exe(to, name)).unwrap();
    }
    let mut f = std::fs::OpenOptions::new().append(true).open(exe(to, "rcfd")).unwrap();
    f.write_all(more).unwrap();
}

fn hash(bin: &Path) -> Value {
    json!(rcfd_project::records::hash_bytes(
        &std::fs::read(exe(bin, "rcfd")).unwrap()
    ))
}

/// What a command of `rcfd-runner` gave.
#[derive(Debug)]
struct Said {
    code: Option<i32>,
    out: String,
    err: String,
}

struct Proj {
    dir: PathBuf,
    bins: Vec<PathBuf>,
}

impl Proj {
    fn client(&self, bin: usize) -> Client {
        Client::new(&self.dir, exe(&self.bins[bin], "rcfd-runner"))
    }

    /// The output goes to files: on Windows a service that `ensure` starts holds the pipes of its caller (ADR 0146), so a
    /// reader would wait for the end of the service.
    fn cli(&self, bin: usize, args: &[&str]) -> Said {
        let file = |name: &str| self.dir.with_file_name(name);
        let status = Command::new(exe(&self.bins[bin], "rcfd-runner"))
            .args(args)
            .arg("--project")
            .arg(&self.dir)
            .stdin(Stdio::null())
            .stdout(std::fs::File::create(file("out.txt")).unwrap())
            .stderr(std::fs::File::create(file("err.txt")).unwrap())
            .status()
            .unwrap();
        Said {
            code: status.code(),
            out: std::fs::read_to_string(file("out.txt")).unwrap(),
            err: std::fs::read_to_string(file("err.txt")).unwrap(),
        }
    }

    fn json(&self, rel: &str) -> Value {
        serde_json::from_slice(&std::fs::read(self.dir.join(rel)).unwrap()).unwrap()
    }

    /// The pid of the live service and which of the builds it is.
    fn serving(&self) -> (u64, usize) {
        let v = self.json(".rcfd/runner.json");
        let bin = PathBuf::from(v["rcfd_bin"].as_str().unwrap());
        let at = self.bins.iter().position(|b| exe(b, "rcfd") == bin).unwrap();
        (v["pid"].as_u64().unwrap(), at)
    }

    /// No service, no memory of hand-overs, and the service of `bin` alive.
    fn fresh(&self, bin: usize) -> (u64, usize) {
        self.client(bin).shutdown(LIMIT).unwrap();
        let _ = std::fs::remove_file(self.dir.join(".rcfd/service-order.json"));
        self.client(bin).ensure_runner().unwrap();
        let s = self.serving();
        assert_eq!(s.1, bin);
        s
    }

    fn submit(&self, bin: usize, steps: u32) -> String {
        let settings = RunSettings {
            mem_mb: Some(10),
            set: vec![format!("solver.max_iterations={steps}")],
            ..RunSettings::default()
        };
        self.client(bin)
            .submit(&self.dir.join("cases/cavity.toml"), &settings)
            .unwrap()
    }

    /// A run at work that ends only by a cancel.
    fn at_work(&self, bin: usize) -> String {
        let id = self.submit(bin, 10_000_000);
        self.until("a run at work", || {
            let s = self.client(bin).status(&id).unwrap();
            s.state == RunState::Running && s.step >= 5
        });
        id
    }

    fn until(&self, what: &str, done: impl Fn() -> bool) {
        let t0 = Instant::now();
        while !done() {
            assert!(t0.elapsed() < LIMIT, "{what}: not in {LIMIT:?}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn end(&self, id: &str) {
        let c = self.client(0);
        c.cancel(id).unwrap();
        assert_eq!(c.wait(id, LIMIT).unwrap().state, RunState::Cancelled);
    }

    /// The hash of the solver that the launch record of `id` names.
    fn launched_by(&self, id: &str) -> Value {
        self.client(0).launch(id).unwrap().expect("launched")["solver"]["build"]["exe_hash"].clone()
    }
}

impl Drop for Proj {
    fn drop(&mut self) {
        let c = self.client(0);
        for (id, s) in c.list().unwrap_or_default() {
            if !s.state.is_terminal() {
                let _ = c.cancel(&id);
                let _ = c.wait(&id, Duration::from_secs(20));
            }
        }
        let _ = c.shutdown(Duration::from_secs(20));
        // Windows lets go of an ended program's file a moment later
        let t0 = Instant::now();
        while std::fs::remove_dir_all(self.dir.parent().unwrap()).is_err() && t0.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

const A: usize = 0;
const B: usize = 1;
/// The bytes of A in another folder.
const A2: usize = 2;

#[test]
fn a_service_of_another_build_is_named_and_hands_over() {
    let root = std::env::temp_dir().join(format!("rcfd_runner_f1677_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let p = Proj {
        dir: root.join("proj"),
        bins: ["a", "b", "a2"].map(|n| root.join(n)).to_vec(),
    };
    for (bin, more) in p.bins.iter().zip([&b""[..], b"sixteen bytes...", b""]) {
        build(bin, more);
    }
    std::fs::create_dir_all(p.dir.join("cases")).unwrap();
    std::fs::create_dir_all(p.dir.join(".rcfd")).unwrap();
    std::fs::write(p.dir.join("cases/cavity.toml"), CASE).unwrap();
    std::fs::write(
        p.dir.join(".rcfd/runner-config.json"),
        r#"{"max_runs": 1, "cpu_threads": 8, "mem_budget_mb": 100000, "poll_ms": 50}"#,
    )
    .unwrap();
    let (hash_a, hash_b) = (hash(&p.bins[A]), hash(&p.bins[B]));
    assert_ne!(hash_a, hash_b);

    a1_an_idle_service_hands_over(&p, &hash_b);
    a2_a3_a_run_at_work_keeps_the_service(&p, &hash_a, &hash_b);
    a4_a5_one_direction_and_the_users_word(&p);
    a6_a_service_of_before(&p, &hash_b);
    a7_the_same_bytes_elsewhere(&p);
    a8_a_run_at_work_is_adopted(&p, &hash_a);
}

fn a1_an_idle_service_hands_over(p: &Proj, hash_b: &Value) {
    let old = p.fresh(A);
    let said = p.client(B).service();
    eprintln!("A1: before the start {said}");
    assert_eq!(said["same_build"], false);
    assert!(said["warning"].as_str().unwrap().contains("hands over"), "{said}");
    let id = p.submit(B, 30);
    let new = p.serving();
    assert!(new.1 == B && new.0 != old.0, "{old:?} {new:?}");
    p.client(B).ensure_runner().unwrap();
    assert_eq!(p.serving(), new);
    assert!(p.client(B).wait(&id, LIMIT).unwrap().state.is_terminal());
    assert_eq!(p.launched_by(&id), *hash_b);
    assert_eq!(p.client(B).service()["warning"], Value::Null);
    eprintln!("A1: {old:?} -> {new:?}, run {id} calculated by B");
}

fn a2_a3_a_run_at_work_keeps_the_service(p: &Proj, hash_a: &Value, hash_b: &Value) {
    let old = p.fresh(A);
    let first = p.at_work(A);
    // the version text of both builds is the same: the service's own word is made another one
    let file = p.dir.join(".rcfd/service-solver.json");
    let mut said = p.json(".rcfd/service-solver.json");
    assert_eq!(said["pid"], json!(old.0));
    said["version"] = json!("rcfd 0.0.0-other");
    std::fs::write(&file, said.to_string()).unwrap();
    let second = p.submit(B, 30);
    std::fs::remove_file(&file).unwrap();
    let third = p.submit(B, 30);
    let version = |id: &str| p.json(&format!("runs/{id}/run.json"))["solver_version"].clone();
    assert_eq!(version(&second), "rcfd 0.0.0-other");
    assert_eq!(version(&third), "unknown");
    let record = |id: &str| std::fs::read_to_string(p.dir.join(format!("runs/{id}/run.json"))).unwrap();
    let queued = [&second, &third].map(|id| record(id));
    // A3: one run at work and two in the queue
    let c = p.client(B);
    let o = p.cli(B, &["ensure"]);
    let warned = o.err;
    assert_eq!(o.code, Some(0), "{warned}");
    assert_eq!(p.serving(), old);
    let s = c.service();
    let config: Value = serde_json::from_str(&p.cli(B, &["config"]).out).unwrap();
    eprintln!("A3: {warned}\n    {s}");
    assert_eq!(config["service"], s);
    assert_eq!(s["running"], true);
    assert_eq!(s["same_build"], false);
    assert_eq!(s["solver"]["path"], json!(exe(&p.bins[A], "rcfd")));
    assert_eq!(s["solver"]["build"]["exe_hash"], *hash_a);
    assert_eq!(s["tools"]["build"]["exe_hash"], *hash_b);
    let w = s["warning"].as_str().unwrap();
    assert!(w.contains("3 run(s)") && w.contains("rcfd-runner ensure"), "{w}");
    assert_eq!(warned.trim(), format!("rcfd-runner: warning: {w}"));
    p.end(&first);
    // A2: calculated by A, whose own version text is in run.json from the launch on
    for (id, was) in [&second, &third].into_iter().zip(queued) {
        assert!(c.wait(id, LIMIT).unwrap().state.is_terminal());
        assert_eq!(p.launched_by(id), *hash_a);
        let text = &c.launch(id).unwrap().unwrap()["solver"]["version"];
        assert!(text.is_string() && version(id) == *text, "{text} {}", version(id));
        let now = record(id);
        let differ: Vec<_> = was.lines().zip(now.lines()).filter(|(a, b)| a != b).collect();
        assert!(
            was.lines().count() == now.lines().count() && differ.len() == 1,
            "{differ:?}"
        );
    }
    let o = p.cli(B, &["ensure"]);
    assert!(o.code == Some(0) && o.err.is_empty(), "{o:?}");
    assert_eq!(p.serving().1, B);
}

fn a4_a5_one_direction_and_the_users_word(p: &Proj) {
    p.fresh(A);
    p.client(B).ensure_runner().unwrap();
    let held = p.serving();
    assert_eq!(held.1, B);
    for _ in 0..5 {
        p.client(A).ensure_runner().unwrap();
        assert_eq!(p.serving(), held);
        p.client(B).ensure_runner().unwrap();
        assert_eq!(p.serving(), held);
    }
    let w = p.client(A).service()["warning"].as_str().unwrap().to_string();
    eprintln!("A4: {w}");
    assert!(w.contains("--take-over"), "{w}");
    // A5: refused while a run is open, done when none is, and then it stays
    let id = p.at_work(B);
    let o = p.cli(A, &["ensure", "--take-over"]);
    assert!(o.code == Some(1) && o.err.contains("1 run(s)"), "{o:?}");
    assert_eq!(p.serving(), held);
    p.end(&id);
    let o = p.cli(A, &["ensure", "--take-over"]);
    assert_eq!(o.code, Some(0), "{o:?}");
    let back = p.serving();
    assert_eq!(back.1, A);
    p.client(B).ensure_runner().unwrap();
    assert_eq!(p.serving(), back);
}

fn a6_a_service_of_before(p: &Proj, hash_b: &Value) {
    p.fresh(A);
    std::fs::remove_file(p.dir.join(".rcfd/service-solver.json")).unwrap();
    let s = p.client(B).service();
    assert_eq!(s["same_build"], false);
    assert_eq!(s["solver"]["version"], Value::Null);
    let id = p.submit(B, 30);
    assert_eq!(p.serving().1, B);
    assert!(p.client(B).wait(&id, LIMIT).unwrap().state.is_terminal());
    assert_eq!(p.launched_by(&id), *hash_b);
}

fn a7_the_same_bytes_elsewhere(p: &Proj) {
    let old = p.fresh(A);
    let id = p.submit(A2, 30);
    p.client(A2).ensure_runner().unwrap();
    assert_eq!(p.serving(), old);
    let s = p.client(A2).service();
    assert_eq!((&s["same_build"], &s["warning"]), (&json!(true), &Value::Null), "{s}");
    assert!(p.client(A2).other_service().is_none());
    assert!(p.client(A).wait(&id, LIMIT).unwrap().state.is_terminal());
}

fn a8_a_run_at_work_is_adopted(p: &Proj, hash_a: &Value) {
    p.fresh(A);
    let steps = if cfg!(debug_assertions) { 10_000 } else { 50_000 };
    let id = p.submit(A, steps);
    let c = p.client(B);
    p.until("a run at work", || {
        let s = c.status(&id).unwrap();
        s.state == RunState::Running && s.step >= 5
    });
    p.client(A).shutdown(LIMIT).unwrap();
    assert!(
        !c.status(&id).unwrap().state.is_terminal(),
        "set-up: the run is too short"
    );
    c.ensure_runner().unwrap();
    assert_eq!(p.serving().1, B);
    let end = c.wait(&id, LIMIT).unwrap();
    let text = std::fs::read_to_string(p.dir.join("runs").join(&id).join("events.jsonl")).unwrap();
    let count = |kind: &str| {
        let is = |l: &&str| serde_json::from_str::<Value>(l).is_ok_and(|v| v["kind"] == kind);
        text.lines().filter(is).count()
    };
    eprintln!(
        "A8: {end:?}; launched {}, adopted {}",
        count("launched"),
        count("adopted")
    );
    assert_eq!((end.state, end.step), (RunState::Finished, u64::from(steps)));
    assert_eq!((count("launched"), count("adopted")), (1, 1));
    assert_eq!(p.launched_by(&id), *hash_a);
}
