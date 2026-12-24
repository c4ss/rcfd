//! ADR 1434 (F-1304): a cancel ends a running `run_headless` at its next step, as its `stop_file` does. H1 to H4 a cancel
//! between two steps, the steps after it, the files and the way on; H5 a cancel during the set-up; H6 cancels at any time.

#[path = "common/session.rs"]
mod session;

use serde_json::{json, Value};
use session::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

const BY: (&str, &str) = ("notifications/cancelled", "requestId");
/// Steps between two snapshots and between two restart files.
const EVERY: u64 = 10;

fn alone() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// A steady cavity of `n` x `n` cells that does not converge within a test.
fn case(n: usize) -> String {
    format!(
        "[mesh]\ngenerator = \"cavity_2d\"\nnx = {n}\nny = {n}\n[physics]\nnu = 0.01\n[boundaries.lid]\nvelocity = \"fixed\"\n\
         velocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\n\
         convection = \"upwind\"\nmax_iterations = 100000\ntolerance_u = 1e-14\ntolerance_p = 1e-14\n\
         [output]\nwrite_interval = {EVERY}\n"
    )
}

/// A server on a new root; every run has a session and a folder of its own.
struct Place {
    root: PathBuf,
    s: Session,
    n: usize,
}

type Files = BTreeMap<String, Option<Vec<u8>>>;

impl Place {
    fn new(name: &str) -> Place {
        let root = std::env::temp_dir().join(format!("rcfd-f1304-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd-mcp"));
        c.args(["--root", &root.to_string_lossy()]);
        let s = Session::stdio(&mut c, BY);
        Place { root, s, n: 0 }
    }

    /// Send a run of `cells` x `cells` in a new session: its id and its folder.
    fn send(&mut self, cells: usize, steps: u64, more: Value) -> (Value, PathBuf) {
        self.n += 1;
        let made = json!(format!("case {}", self.n));
        self.s.tool(&made, "create_case", json!({"toml": case(cells)}));
        let v = self.s.answer(&made, LONG).expect("a session").1;
        assert_eq!(v["result"]["isError"], false, "{v}");
        self.go_on(steps, more)
    }

    /// Send a run of the current session.
    fn go_on(&mut self, steps: u64, more: Value) -> (Value, PathBuf) {
        self.n += 1;
        let dir = self.root.join(format!("run{}", self.n));
        std::fs::create_dir(&dir).unwrap();
        let mut args = json!({
            "max_steps": steps, "status_path": dir.join("status.jsonl"), "status_every": 1, "out_dir": dir.join("out"),
            "checkpoint": dir.join("end.rcfd"), "checkpoint_every": EVERY,
        });
        for (k, v) in more.as_object().unwrap() {
            args[k] = v.clone();
        }
        let id = json!(self.n);
        self.s.tool(&id, "run_headless", args);
        (id, dir)
    }

    fn answer(&mut self, id: &Value) -> Value {
        let v = self.s.answer(id, LONG).expect("an answer").1;
        assert_eq!(v["result"]["isError"], false, "{v}");
        v["result"]["structuredContent"]["outcome"].clone()
    }

    /// Cancel `id` and wait for the answer of the next request: whether `id` was answered before it.
    fn cancel(&mut self, id: &Value) -> bool {
        self.s.cancel(id);
        let after = json!(format!("after {id}"));
        self.s.send(&after, "ping", json!({}));
        self.s.answer(&after, LONG).expect("the next request is answered");
        self.s.answered(id)
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// The whole lines of a status file.
fn events(dir: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(dir.join("status.jsonl")).unwrap_or_default();
    text.split_inclusive('\n')
        .filter(|l| l.ends_with('\n'))
        .map(|l| serde_json::from_str(l).expect("a JSON line"))
        .collect()
}

fn last_step(dir: &Path) -> u64 {
    let of = |e: &Value| (e["event"] == "iteration").then(|| e["index"].as_u64().unwrap());
    events(dir).iter().rev().find_map(of).unwrap_or(0)
}

/// Wait until the status file has step `k`: the last step it has then.
fn reach(dir: &Path, k: u64) -> u64 {
    let t0 = Instant::now();
    loop {
        let at = last_step(dir);
        if at >= k {
            return at;
        }
        assert!(t0.elapsed() < LONG, "step {k} does not come");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The `finish` event.
fn finish(dir: &Path) -> Value {
    let e = events(dir).pop().expect("a status file");
    assert_eq!(e["event"], "finish", "{e}");
    e
}

/// The files that two equal runs do not have with equal bytes: those that state a time.
fn timed(a: &Files, b: &Files) -> BTreeSet<String> {
    assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
    differ(a, b).into_iter().collect()
}

#[test]
fn h1_to_h4_a_cancel_ends_the_run_at_its_next_step_as_the_stop_file_does() {
    let _one = alone();
    let mut p = Place::new("h1");
    let (mut steps, mut retake) = (2000, 0);
    let (id, dir, seen) = loop {
        let (id, dir) = p.send(160, steps, json!({}));
        let seen = reach(&dir, 20);
        if !p.cancel(&id) || retake == 3 {
            break (id, dir, seen);
        }
        (steps, retake) = (2 * steps, retake + 1);
        println!("  H1: answered; retake {retake} with {steps} steps");
    };
    let rec = p.s.record(&id);
    let end = finish(&dir);
    let took = end["iterations"].as_u64().unwrap();
    let h1 = !p.s.answered(&id) && rec.len() == 1 && rec[0]["state"] == "running" && end["state"] == "interrupted";
    println!(
        "H1: records {}, stopped after {} ms, finish {} ({}): {}",
        rec.len(),
        rec.first().map_or(Value::Null, |r| r["stopped_after_ms"].clone()),
        end["state"],
        end["reason"],
        verdict(h1)
    );
    let h2 = took >= seen && took - seen <= 2;
    println!(
        "H2: step {seen} when the cancel was sent, {took} at the end (limit 2 more): {}",
        verdict(h2)
    );

    // the same steps uncancelled, twice, and a run ended by its stop file
    let cut = tree(&dir);
    let mut same = Vec::new();
    for _ in 0..2 {
        let (id, d) = p.send(160, took, json!({}));
        assert_eq!(p.answer(&id)["iterations"], took);
        same.push(tree(&d));
    }
    let time = timed(&same[0], &same[1]);
    let other: Vec<String> = differ(&cut, &same[0])
        .into_iter()
        .filter(|f| !time.contains(f))
        .collect();
    let (id, d) = p.send(160, steps, json!({"stop_file": p.root.join("stop")}));
    reach(&d, 20);
    std::fs::write(p.root.join("stop"), "").unwrap();
    let stopped = p.answer(&id);
    let plain = |t: &Files| -> BTreeSet<String> { t.keys().filter(|k| !k.contains("snapshot_")).cloned().collect() };
    let shots = |t: &Files, n: u64| t.keys().filter(|k| k.contains("snapshot_")).count() as u64 == n / EVERY;
    let by_file = tree(&d);
    let names = stopped["state"] == "interrupted"
        && plain(&by_file) == plain(&cut)
        && shots(&by_file, stopped["iterations"].as_u64().unwrap())
        && shots(&cut, took);
    let h3 = names && other.is_empty() && cut.len() > 5 && cut.contains_key("end.rcfd") && !time.contains("end.rcfd");
    println!(
        "H3: {} files and folders; names as with a stop file: {names}; other bytes than the uncancelled run: {other:?}; \
         these state a time: {time:?}: {}",
        cut.len(),
        verdict(h3)
    );

    // the way on, from the restart file of the cancelled run
    let (id, _) = p.go_on(5, json!({"continue_from": dir.join("end.rcfd")}));
    let on = p.answer(&id);
    let h4 = on["iterations"] == took + 5;
    println!("H4: the session goes on to step {}: {}", on["iterations"], verdict(h4));
    assert!(h1 && h2 && h3 && h4);
}

#[test]
fn h5_a_cancel_during_the_set_up_ends_the_run_before_its_first_step() {
    let _one = alone();
    let mut p = Place::new("h5");
    let (id, dir) = p.send(400, 1000, json!({}));
    // the server has taken the call, and the set-up has not reached the status file
    std::thread::sleep(Duration::from_millis(100));
    let set_up = !dir.join("status.jsonl").exists();
    let quiet = !p.cancel(&id);
    let rec = p.s.record(&id);
    let running = rec.len() == 1 && rec[0]["state"] == "running";
    assert!(set_up && running, "not cancelled during the set-up: {rec:?}");
    std::fs::write(p.root.join("stop"), "").unwrap();
    let mut by_file = Vec::new();
    for _ in 0..2 {
        let (id, d) = p.send(400, 1000, json!({"stop_file": p.root.join("stop")}));
        let v = p.answer(&id);
        assert!(v["iterations"] == 0 && v["state"] == "interrupted", "{v}");
        by_file.push(tree(&d));
    }
    let end = finish(&dir);
    let cut = tree(&dir);
    let time = timed(&by_file[0], &by_file[1]);
    let names = cut.keys().eq(by_file[0].keys());
    let other: Vec<String> = differ(&cut, &by_file[0])
        .into_iter()
        .filter(|f| !time.contains(f))
        .collect();
    let met = quiet && end["iterations"] == 0 && end["state"] == "interrupted" && names && other.is_empty();
    println!(
        "H5: no answer: {quiet}; {} steps, {}; {} names equal: {names}; other bytes: {other:?}; these state a time: \
         {time:?}: {}",
        end["iterations"],
        end["state"],
        cut.len(),
        verdict(met)
    );
    assert!(met);
}

#[test]
fn h6_a_cancel_at_any_time_gives_an_answer_or_an_end_and_always_the_files() {
    let _one = alone();
    let mut p = Place::new("h6");
    let (id, _) = p.send(32, 40, json!({}));
    let t0 = Instant::now();
    p.answer(&id);
    let whole = t0.elapsed().as_secs_f64();
    let (mut good, mut answered, mut unbegun, mut ended) = (0, 0, 0, BTreeMap::<String, usize>::new());
    for k in 0..60 {
        let (id, dir) = p.send(32, 40, json!({}));
        std::thread::sleep(Duration::from_secs_f64(1.3 * whole * k as f64 / 59.0));
        let got = p.cancel(&id);
        if !got && tree(&dir).is_empty() {
            // cancelled while it waited, before the run began: nothing is started (ADR 1370)
            unbegun += 1;
            continue;
        }
        let end = finish(&dir);
        let state = end["state"].as_str().unwrap().to_string();
        let steps = end["iterations"].as_u64().unwrap();
        let files = dir.join("out/solution.vtu").is_file() && dir.join("out/report.html").is_file();
        // a cancel that crosses the last step finds the run at its limit
        let ok = files && (state == "step_limit" && steps == 40 || !got && state == "interrupted" && steps < 41);
        if !ok {
            println!(
                "  {k}: answered {got}, {state} after {steps} steps, files {files}: {}",
                end["reason"]
            );
        }
        good += ok as usize;
        answered += got as usize;
        *ended.entry(format!("{state}, answered {got}")).or_default() += 1;
    }
    let begun = 60 - unbegun;
    let met = good == begun && begun >= 50 && answered >= 5 && begun - answered >= 5;
    println!(
        "H6: {good} of {begun} that began (at least 50 of 60); {answered} answered (at least 5 each way); {ended:?}: {}",
        verdict(met)
    );
    assert!(met);
}
