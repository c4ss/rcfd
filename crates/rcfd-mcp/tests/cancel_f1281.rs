//! ADR 1370 (F-1281): `notifications/cancelled` in `rcfd-mcp`. M1 reads stop, M2 writes stop with the folder as before,
//! M3 a cancelled wait leaves its run, M4 cancels that come late, twice, for unknown and for waiting requests, M5 the
//! instant of the point of no return, M6 a closed stdin, M7 a dead client, M8 the one start that writes before its check;
//! N1 (in M1 and M2) the same calls uncancelled answer; D1 the list of docs/mcp-tools.md of the tools that can be
//! cancelled only while they wait. Needs `rcfd` and `rcfd-runner` next to `rcfd-mcp`.

mod common;
#[path = "common/session.rs"]
mod session;

use common::{binaries, cavity, scratch};
use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use serde_json::{json, Value};
use session::*;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Cells per side of the big case: 640 000 cells (ADR 1370 amendment 4: chosen from a timing, before the run).
const BIG: usize = 800;
const BY: (&str, &str) = ("notifications/cancelled", "requestId");

/// The checks measure times: one at a time.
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

fn command(args: &[&str]) -> Command {
    let mut c = Command::new(binaries());
    c.args(args);
    c
}

fn open(dir: &Path) -> Session {
    let d = dir.to_string_lossy().to_string();
    Session::stdio(&mut command(&["--project", &d, "--root", &d]), BY)
}

/// A project with a small case, a big one and one that is big when refined.
fn project(name: &str) -> PathBuf {
    let dir = scratch(name).join("proj");
    Project::create(&dir, "f1281", "test").unwrap();
    for (f, n) in [("small", 12), ("big", BIG), ("half", BIG / 2)] {
        std::fs::write(dir.join(format!("cases/{f}.toml")), cavity(n, 30)).unwrap();
    }
    dir
}

/// Ends the project's runner on drop.
struct Runner(PathBuf);

impl Drop for Runner {
    fn drop(&mut self) {
        // not `binaries()`: its assertion here, while a failed test unwinds, would end the program without a result
        let mcp = PathBuf::from(env!("CARGO_BIN_EXE_rcfd-mcp"));
        let exe = mcp.with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
        let _ = rcfd_runner::client::Client::new(&self.0, exe).shutdown(Duration::from_secs(10));
    }
}

fn hash(dir: &Path, rel: &str) -> String {
    hash_bytes(&std::fs::read(dir.join(rel)).unwrap())
}

/// The uncancelled time of a tool call in seconds, and its result (N1).
fn whole(s: &mut Session, name: &str, args: Value) -> (f64, Value) {
    let id = json!(format!("whole {name}"));
    let t0 = Instant::now();
    s.tool(&id, name, args);
    let (at, v) = s.answer(&id, LONG).expect("an uncancelled call answers");
    assert_eq!(v["result"]["isError"], false, "{name}: {v}");
    (
        at.duration_since(t0).as_secs_f64(),
        v["result"]["structuredContent"].clone(),
    )
}

fn ping() -> (&'static str, Value) {
    ("ping", json!({}))
}

#[test]
fn m1_a_cancelled_read_stops() {
    let _one = alone();
    let dir = project("f1281-m1");
    let mut cuts = Vec::new();
    {
        let root = dir.to_string_lossy().to_string();
        let mut s = Session::stdio(&mut command(&["--root", &root]), BY);
        whole(&mut s, "create_case", json!({"toml": cavity(BIG, 30)}));
        for (name, args) in [
            ("check_mesh", json!({})),
            ("check_case_headless", json!({"path": dir.join("cases/big.toml")})),
        ] {
            let t = whole(&mut s, name, args.clone()).0;
            cuts.push(cut_again(&mut s, name, t, ping(), |s, id| {
                s.tool(id, name, args.clone())
            }));
        }
    }
    let run = Project::open(&dir)
        .unwrap()
        .create_run("cases/small.toml", None, "test", json!({}))
        .unwrap()
        .id;
    let file = dir.join("runs").join(&run).join("residuals.jsonl");
    let mut w = std::io::BufWriter::new(std::fs::File::create(&file).unwrap());
    let (mut bytes, mut i) = (0, 0u64);
    while bytes < 200_000_000 {
        i += 1;
        let l = format!(
            "{{\"step\":{i},\"residuals\":{{\"continuity\":1.25e-3,\"momentum\":2.5e-4}},\"monitors\":{{\"lid_drag\":{i}.5}}}}\n"
        );
        bytes += l.len();
        w.write_all(l.as_bytes()).unwrap();
    }
    w.into_inner().unwrap();
    let mut s = open(&dir);
    for (name, args) in [
        ("check_case_mesh", json!({"case": "cases/big.toml"})),
        ("validate_case", json!({"case": "cases/big.toml"})),
        ("read_residuals", json!({"run": run})),
    ] {
        let t = whole(&mut s, name, args.clone()).0;
        cuts.push(cut_again(&mut s, name, t, ping(), |s, id| {
            s.tool(id, name, args.clone())
        }));
    }
    let good = cuts.iter().filter(|c| c.met).count();
    let worst = cuts.iter().map(|c| c.stopped_ms).fold(0.0, f64::max);
    println!("M1: {good} of 5; the longest stop {worst} ms: {}", verdict(good == 5));
    assert_eq!(good, 5);
}

#[test]
fn m2_a_cancelled_write_leaves_the_folder_as_it_was() {
    let _one = alone();
    // the uncancelled calls in one project, the cancelled ones in another with the same files
    let (a, mut b) = (project("f1281-m2a"), project("f1281-m2b"));
    let (_ra, mut _rb) = (Runner(a.clone()), Runner(b.clone()));
    let (mut sa, mut sb) = (open(&a), open(&b));
    let (big, half) = (hash(&b, "cases/big.toml"), hash(&b, "cases/half.toml"));
    let mut good = 0;
    for (what, name, args) in [
        (
            "edit_case",
            "edit_case",
            json!({"path": "cases/big.toml", "base_hash": big, "set": {"mesh.lx": 1.5}}),
        ),
        ("start_run case", "start_run", json!({"case": "cases/big.toml"})),
        (
            "start_run new_case",
            "start_run",
            json!({"new_case": {"name": "made", "toml": cavity(BIG, 30)}}),
        ),
        (
            "build_mesh",
            "build_mesh",
            json!({"family": "cavity_2d", "name": "square", "params": {"nx": BIG, "ny": BIG}}),
        ),
        (
            "refine_case_mesh",
            "refine_case_mesh",
            json!({"case": "cases/half.toml", "factor": 2, "base_hash": half}),
        ),
    ] {
        let (mut t, r) = whole(&mut sa, name, args.clone());
        if let Some(run) = r["run"].as_str() {
            // the run itself is not wanted, and must not take the machine from the next call
            whole(&mut sa, "cancel_run", json!({"run": run}));
            whole(
                &mut sa,
                "wait_run",
                json!({"run": run, "timeout_s": 60, "from": "running"}),
            );
        }
        let mut before = tree(&b);
        let mut c = cut(&mut sb, what, t, ping(), |s, id| s.tool(id, name, args.clone()));
        for n in 1..=RETAKES {
            // it answered before its cancel, so it has written: again in a new project with the same files
            let Some(took) = c.early else { break };
            t = took;
            b = project(&format!("f1281-m2b-{}-{n}", what.replace(' ', "-")));
            sb = open(&b);
            _rb = Runner(b.clone());
            before = tree(&b);
            c = cut(&mut sb, what, t, ping(), |s, id| s.tool(id, name, args.clone()));
        }
        let changed = differ(&before, &tree(&b));
        println!("    paths changed by the cancelled call: {changed:?} (limit none)");
        good += (c.met && changed.is_empty()) as usize;
    }
    println!("M2: {good} of 5: {}", verdict(good == 5));
    assert_eq!(good, 5);
}

#[test]
fn m3_a_cancelled_wait_leaves_its_run() {
    let _one = alone();
    let dir = project("f1281-m3");
    let _r = Runner(dir.clone());
    std::fs::write(dir.join("cases/run.toml"), cavity(64, 1500)).unwrap();
    let mut s = open(&dir);
    let run = whole(&mut s, "start_run", json!({"case": "cases/run.toml", "store": "none"})).1["run"].clone();
    whole(
        &mut s,
        "wait_run",
        json!({"run": run, "from": "queued", "timeout_s": 60}),
    );
    let journal = || {
        std::fs::read_to_string(dir.join(".rcfd/edits.jsonl"))
            .unwrap()
            .lines()
            .count()
    };
    let before = journal();
    let id = json!("wait");
    s.tool(&id, "wait_run", json!({"run": run, "from": "running", "timeout_s": 60}));
    std::thread::sleep(Duration::from_millis(300));
    s.cancel(&id);
    s.send(&json!("after"), "ping", json!({}));
    s.answer(&json!("after"), LONG).unwrap();
    let rec = s.record(&id);
    let stopped = rec
        .first()
        .and_then(|r| r["stopped_after_ms"].as_f64())
        .unwrap_or(f64::NAN);
    let folder = dir.join("runs").join(run.as_str().unwrap());
    let quiet = !s.answered(&id) && !folder.join("cancel").exists() && journal() == before;
    let mut state = json!("running");
    while state == "running" {
        state = whole(
            &mut s,
            "wait_run",
            json!({"run": run, "from": "running", "timeout_s": 60}),
        )
        .1["state"]
            .clone();
    }
    let met = rec.len() == 1 && rec[0]["state"] == "running" && stopped <= STOP_MS && quiet && state == "finished";
    println!(
        "M3: the wait stopped after {stopped} ms (limit {STOP_MS}); no answer, no cancel file and no journal line: {quiet}; \
         the run ended {state}: {}",
        verdict(met)
    );
    assert!(met);
}

#[test]
fn m4_late_double_unknown_and_waiting_cancels() {
    let _one = alone();
    let dir = project("f1281-m4");
    let mut s = open(&dir);
    let get = |s: &mut Session, id: Value| s.answer(&id, LONG).map(|a| a.1);
    // initialize is never cancelled
    s.send(&json!(0), "initialize", json!({}));
    s.cancel(&json!(0));
    let init = get(&mut s, json!(0)).is_some_and(|v| v["result"]["serverInfo"]["name"] == "rcfd");
    // after the answer, twice, an unknown id, no id, no params
    let args = json!({"path": "cases/small.toml"});
    s.tool(&json!(1), "read_project_file", args.clone());
    let first = get(&mut s, json!(1)).unwrap();
    s.cancel(&json!(1));
    s.cancel(&json!(1));
    s.cancel(&json!("never sent"));
    s.line(&json!({"jsonrpc": "2.0", "method": BY.0, "params": {}}));
    s.line(&json!({"jsonrpc": "2.0", "method": BY.0}));
    s.tool(&json!(1), "read_project_file", args);
    let again = get(&mut s, json!(1)) == Some(first);
    let none = s.records() == 0;
    // two requests that wait behind a long one, cancelled (one of them twice); then the long one
    let before = tree(&dir);
    s.tool(&json!("long"), "check_case_mesh", json!({"case": "cases/big.toml"}));
    let edit =
        json!({"path": "cases/small.toml", "base_hash": hash(&dir, "cases/small.toml"), "set": {"physics.nu": 0.02}});
    s.tool(&json!("write"), "edit_case", edit);
    s.tool(&json!("read"), "list_meshes", json!({}));
    s.send(&json!("last"), "ping", json!({}));
    for id in ["write", "read", "read"] {
        s.cancel(&json!(id));
    }
    std::thread::sleep(Duration::from_millis(200));
    s.cancel(&json!("long"));
    let last = get(&mut s, json!("last")).is_some();
    let waiting = ["write", "read"]
        .iter()
        .filter(|id| {
            let r = s.record(&json!(id));
            r.len() == 1 && r[0]["state"] == "waiting" && !s.answered(&json!(id))
        })
        .count();
    let same = differ(&before, &tree(&dir)).is_empty();
    let met = init && again && none && last && waiting == 2 && same;
    println!(
        "M4: initialize answered: {init}; the same answer after a late, a double, an unknown and two malformed cancels: \
         {again}, and no record: {none}; of 2 waiting requests dropped with their record: {waiting}; the folder as before: \
         {same}; the session goes on: {last}: {}",
        verdict(met)
    );
    assert!(met);
}

#[test]
fn m5_at_the_point_of_no_return_a_write_is_whole_or_absent() {
    let _one = alone();
    let dir = project("f1281-m5");
    let mut s = open(&dir);
    let rel = "cases/small.toml";
    let edit =
        |i: usize| json!({"path": rel, "base_hash": hash(&dir, rel), "set": {"physics.nu": 0.01 + i as f64 * 1e-6}});
    let median = |s: &mut Session, from: usize| {
        let mut t: Vec<f64> = (1..=9).map(|i| whole(s, "edit_case", edit(from + i)).0).collect();
        t.sort_by(f64::total_cmp);
        t[4]
    };
    let mut one = median(&mut s, 900);
    let state = || {
        let journal = std::fs::read(dir.join(".rcfd/edits.jsonl")).unwrap();
        let revisions = std::fs::read_dir(dir.join(".rcfd/revisions")).unwrap().count();
        (std::fs::read(dir.join(rel)).unwrap(), journal, revisions)
    };
    let (mut absent, mut written, mut torn) = (0, 0, 0);
    for i in 1..=200 * (1 + RETAKES) {
        if i % 200 == 1 && i > 1 {
            // the load changed, so that the cancels lay on one side of the write: 200 again with a new time
            if absent >= 10 && written >= 10 {
                break;
            }
            println!("  of 200 cancels {absent} came before and {written} after the write of {one} s; taken again");
            one = median(&mut s, 900 + i);
            (absent, written) = (0, 0);
        }
        let before = state();
        let (id, after) = (json!(i), json!(format!("p{i}")));
        let args = edit(i);
        s.tool(&id, "edit_case", args);
        let t0 = Instant::now();
        while t0.elapsed().as_secs_f64() < 2.0 * one * ((i - 1) % 200) as f64 / 199.0 {
            std::hint::spin_loop();
        }
        s.cancel(&id);
        s.send(&after, "ping", json!({}));
        s.answer(&after, LONG).unwrap();
        let now = state();
        let answered = s.answered(&id);
        if !answered && now == before {
            absent += 1;
        } else if answered && now.0 != before.0 && now.1.len() > before.1.len() && now.2 == before.2 + 1 {
            written += 1;
        } else {
            torn += 1;
        }
    }
    let locks = std::fs::read_dir(dir.join(".rcfd/locks")).map_or(0, |d| d.count());
    let met = torn == 0 && absent >= 10 && written >= 10;
    println!(
        "M5: an edit takes {:.2} ms; of 200 cancelled: {absent} absent without an answer (at least 10), {written} written \
         and answered (at least 10), {torn} neither (limit 0); lock files left {locks}: {}",
        one * 1e3,
        verdict(met)
    );
    assert!(met);
}

#[test]
fn m6_a_closed_stdin_ends_the_server_after_its_work() {
    let _one = alone();
    let dir = project("f1281-m6");
    let mut s = open(&dir);
    s.tool(&json!(1), "check_case_mesh", json!({"case": "cases/big.toml"}));
    s.send(&json!(2), "ping", json!({}));
    s.tool(&json!(3), "write_note", json!({"path": "notes/a.md", "text": "a"}));
    s.tool(&json!(4), "list_meshes", json!({}));
    s.send(&json!(5), "ping", json!({}));
    let (answers, code) = s.close();
    let ids: Vec<&Value> = answers.iter().map(|v| &v["id"]).collect();
    let met = ids == [1, 2, 3, 4, 5] && code == Some(0) && dir.join("notes/a.md").is_file();
    println!(
        "M6: answers {ids:?} (limit 1 to 5 in order), exit code {code:?}: {}",
        verdict(met)
    );
    assert!(met);
}

#[test]
fn m7_a_dead_client_leaves_no_server() {
    let _one = alone();
    let dir = project("f1281-m7");
    let run = Project::open(&dir)
        .unwrap()
        .create_run("cases/small.toml", None, "test", json!({}))
        .unwrap()
        .id;
    let d = dir.to_string_lossy().to_string();
    let mut child = command(&["--project", &d, "--root", &d])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let call = |id: u32, name: &str, args: Value| json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": name, "arguments": args}});
    let mut to = child.stdin.take().unwrap();
    writeln!(to, "{}", call(1, "wait_run", json!({"run": run, "timeout_s": 3}))).unwrap();
    writeln!(
        to,
        "{}",
        call(2, "write_note", json!({"path": "notes/late.md", "text": "late"}))
    )
    .unwrap();
    std::thread::sleep(Duration::from_millis(300));
    drop((to, child.stdout.take(), child.stderr.take()));
    let t0 = Instant::now();
    let mut ended = None;
    while ended.is_none() && t0.elapsed() < Duration::from_secs(20) {
        ended = child.try_wait().unwrap().map(|_| t0.elapsed().as_secs_f64());
        std::thread::sleep(Duration::from_millis(10));
    }
    if ended.is_none() {
        let _ = child.kill();
    }
    let _ = child.wait();
    let note = dir.join("notes/late.md").exists();
    let met = ended.is_some_and(|t| t <= 4.0) && !note;
    println!(
        "M7: the server ended {ended:?} s after its client died (limit 4); the waiting note written: {note}: {}",
        verdict(met)
    );
    assert!(met);
}

#[test]
fn m8_a_start_that_writes_first_is_whole_or_absent() {
    let _one = alone();
    let mut good = 0;
    for (name, late) in [("at once", false), ("after its case is written", true)] {
        let dir = project(&format!("f1281-m8-{late}"));
        let _r = Runner(dir.clone());
        let mut s = open(&dir);
        let before = tree(&dir);
        let id = json!("start");
        s.tool(
            &id,
            "start_run",
            json!({"new_case": {"name": "made", "example": "channel/profile_inlet.toml"}}),
        );
        let case = dir.join("cases/made.toml");
        let t0 = Instant::now();
        while late && !case.exists() && t0.elapsed() < Duration::from_secs(30) {
            std::hint::spin_loop();
        }
        s.cancel(&id);
        s.send(&json!("after"), "ping", json!({}));
        s.answer(&json!("after"), LONG).unwrap();
        let answer = s.answer(&id, Duration::ZERO).map(|a| a.1);
        let run = answer.as_ref().map(|v| v["result"]["structuredContent"]["run"].clone());
        let changed = differ(&before, &tree(&dir));
        let data = changed.iter().filter(|p| p.starts_with("cases/")).count();
        let whole = run.as_ref().is_some_and(Value::is_string) && case.is_file() && data >= 2;
        let absent = answer.is_none() && changed.is_empty();
        let met = whole || (absent && !late);
        println!(
            "  {name}: whole {whole}, absent {absent}, files under cases/ {data}: {}",
            verdict(met)
        );
        if let Some(run) = run.filter(Value::is_string) {
            s.tool(&json!("c"), "cancel_run", json!({"run": run}));
            s.answer(&json!("c"), LONG);
        }
        good += met as usize;
    }
    println!("M8: {good} of 2: {}", verdict(good == 2));
    assert_eq!(good, 2);
}

/// Amendment 3, D1: a tool that is not `read` and not of the project counts as writing from its start.
#[test]
fn d1_the_page_lists_the_tools_that_are_cancelled_only_while_they_wait() {
    let dir = scratch("f1281-d1");
    let mut s = Session::stdio(&mut command(&["--root", &dir.to_string_lossy()]), BY);
    s.send(&json!(1), "tools/list", json!({}));
    let v = s.answer(&json!(1), LONG).unwrap().1;
    let mut writing: Vec<&str> = v["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["_meta"]["rcfd/access"] != "read")
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    writing.sort_unstable();
    let page = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/mcp-tools.md")).unwrap();
    let list = page
        .split("Cancelled only while they\n  wait:")
        .nth(1)
        .unwrap()
        .split('.')
        .next()
        .unwrap();
    let mut listed: Vec<&str> = list.split('`').skip(1).step_by(2).collect();
    listed.sort_unstable();
    println!(
        "D1: {} tools, listed {}: {}",
        writing.len(),
        listed.len(),
        verdict(listed == writing)
    );
    assert_eq!(listed, writing);
}
