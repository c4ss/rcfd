//! ADR 1384 (F-1303), records: A1 and A2, cancels spread over the steady and the transient check of 1.5 million cells
//! stop within 1 s by the server's own record; A6, the replies of uncancelled checks have the bytes of the base
//! (2ebcb16e6), whose `rcfd-mcp` lies in the folder F1303_BASE_BIN.

mod common;
#[path = "common/session.rs"]
mod session;

use common::{binaries, scratch};
use rcfd_project::Project;
use serde_json::{json, Value};
use session::{Session, LONG, STOP_MS};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const BY: (&str, &str) = ("notifications/cancelled", "requestId");
const SIDE: usize = 1225;
const STEADY: &str = "algorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 30\n";

fn cavity(n: usize, solver: &str) -> String {
    format!(
        "title = \"f1303\"\n[mesh]\ngenerator = \"cavity_2d\"\nnx = {n}\nny = {n}\n[physics]\nnu = 0.01\n\
         [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\n\
         velocity = \"fixed\"\n[solver]\n{solver}"
    )
}

fn transient(algorithm: &str, n: usize, more: &str) -> String {
    let dt = 0.002 * 160.0 / n as f64;
    cavity(
        n,
        &format!("algorithm = \"{algorithm}\"\nn_correctors = 2\ndt = {dt}\nend_time = 1.0\n{more}"),
    )
}

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// 20 cancels spread over the check of `toml`. A check that has answered before its cancel was sent tells nothing about a stop:
/// with `retakes` it gives the new uncancelled time, and the same place is tried again, that many times at most.
fn spread(row: &str, toml: &str, retakes: usize) {
    let dir = scratch(&format!("f1303-{row}"));
    let case = dir.join("big.toml");
    std::fs::write(&case, toml).unwrap();
    let mut s = Session::stdio(Command::new(binaries()).arg("--root").arg(&dir), BY);
    let args = json!({"path": case});
    let t0 = Instant::now();
    s.tool(&json!("whole"), "check_case_headless", args.clone());
    let whole = s.answer(&json!("whole"), 4 * LONG).expect("answers").1;
    let mut t = t0.elapsed().as_secs_f64();
    let first = t;
    assert_eq!(whole["result"]["isError"], false, "{whole}");
    let (mut good, mut longest) = (0, 0.0f64);
    let (mut k, mut taken) = (0, 0);
    while k < 20 {
        let (id, after) = (json!(format!("{k} {taken}")), json!(format!("after {k} {taken}")));
        let began = Instant::now();
        s.tool(&id, "check_case_headless", args.clone());
        std::thread::sleep(Duration::from_secs_f64(t * (k as f64 + 0.5) / 20.0));
        let sent = Instant::now();
        s.cancel(&id);
        s.send(&after, "ping", json!({}));
        s.answer(&after, 4 * LONG).unwrap();
        let answered = s.answered(&id).then(|| s.answer(&id, LONG).unwrap().0);
        if let Some(at) = answered.filter(|at| taken < retakes && *at < sent) {
            let was = std::mem::replace(&mut t, at.duration_since(began).as_secs_f64());
            println!("  answered before its cancel: the check takes {t:.1} s now, not {was:.1} s; taken again");
            taken += 1;
            continue;
        }
        let r = s.record(&id);
        let stop = r
            .first()
            .and_then(|r| r["stopped_after_ms"].as_f64())
            .unwrap_or(f64::NAN);
        let ok = r.len() == 1 && r[0]["state"] == "running" && answered.is_none() && stop <= STOP_MS;
        println!(
            "  cancelled at {:.1} s: stopped after {stop} ms, answered {}: {}",
            t * (k as f64 + 0.5) / 20.0,
            answered.is_some(),
            verdict(ok)
        );
        good += ok as usize;
        longest = longest.max(stop);
        (k, taken) = (k + 1, 0);
        // what was set aside is freed before the next one
        std::thread::sleep(Duration::from_secs(3));
    }
    println!(
        "{row}: {first:.1} s uncancelled; {good} of 20 without an answer and within {STOP_MS} ms, the longest {longest} ms: {}",
        verdict(good == 20)
    );
    assert_eq!(good, 20);
}

#[test]
#[ignore = "ADR 1384 A1, a heavy record: 21 checks of 1.5 million cells, about 10 minutes"]
fn a1_a_steady_check_of_a_large_case_stops_anywhere() {
    spread("A1", &cavity(SIDE, STEADY), 0);
}

#[test]
#[ignore = "ADR 1384 A2, a heavy record: 21 checks of 1.5 million cells, about 45 minutes"]
fn a2_a_transient_check_of_a_large_case_stops_anywhere() {
    spread("A2", &transient("piso", SIDE, ""), 0);
}

#[test]
#[ignore = "ADR 1384 amendment 5, A2b, a heavy record: 21 checks of 1.5 million cells, about 45 minutes"]
fn a2b_a_transient_check_stops_anywhere_at_a_changing_load() {
    spread("A2b", &transient("piso", SIDE, ""), 3);
}

fn copy(from: &Path, to: &Path, cases: &mut Vec<PathBuf>) {
    std::fs::create_dir_all(to).unwrap();
    let mut all: Vec<_> = std::fs::read_dir(from).unwrap().flatten().map(|e| e.path()).collect();
    all.sort();
    for p in all {
        let t = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy(&p, &t, cases);
        } else {
            std::fs::copy(&p, &t).unwrap();
            let name = t.to_string_lossy();
            if name.ends_with(".toml") && !name.ends_with(".recipe.toml") {
                cases.push(t);
            }
        }
    }
}

#[test]
#[ignore = "ADR 1384 A6, a record: needs the programs of the base in the folder F1303_BASE_BIN"]
fn a6_uncancelled_checks_answer_the_bytes_of_the_base() {
    let base = PathBuf::from(std::env::var_os("F1303_BASE_BIN").expect("F1303_BASE_BIN"));
    let base = base.join(binaries().file_name().unwrap());
    let dir = scratch("f1303-a6");
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut cases = Vec::new();
    // the example projects are projects of their own, the repository's cases get one
    let home = dir.join("home");
    Project::create(&home, "f1303", "test").unwrap();
    copy(&top.join("cases"), &home.join("cases"), &mut cases);
    copy(&top.join("example-projects"), &dir.join("example-projects"), &mut cases);
    assert_eq!(cases.len(), 24);
    for (name, text) in [
        ("steady", cavity(64, STEADY)),
        ("piso", transient("piso", 64, "")),
        (
            "pimple",
            transient("pimple", 48, "time_scheme = \"bdf2\"\nn_outer = 3\n"),
        ),
        (
            "consistent",
            transient("piso", 48, "[solver.consistent_correctors]\nenabled = true\n"),
        ),
        (
            "refused",
            transient("piso", 16, "").replace("[boundaries.lid]", "[boundaries.roof]"),
        ),
    ] {
        let p = home.join(format!("cases/{name}.toml"));
        std::fs::write(&p, text).unwrap();
        cases.push(p);
    }
    let project = |c: &Path| {
        let mut up = c.ancestors();
        up.find(|d| d.join("rcfd-project.json").is_file())
            .expect("a project")
            .to_path_buf()
    };
    let replies = [base.as_path(), &binaries()].map(|exe| {
        let mut all: Vec<Value> = Vec::new();
        for c in &cases {
            let root = project(c);
            let rel = c.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
            let mut server = Command::new(exe);
            server.arg("--project").arg(&root).arg("--root").arg(&dir);
            let mut s = Session::stdio(&mut server, BY);
            for (id, name, args) in [
                (1, "check_case_headless", json!({"path": c})),
                (2, "check_case_mesh", json!({"case": rel})),
            ] {
                s.tool(&json!(id), name, args);
                all.push(s.answer(&json!(id), LONG).expect("answers").1);
            }
        }
        all
    });
    let equal = replies[0]
        .iter()
        .zip(&replies[1])
        .filter(|(a, b)| a.to_string() == b.to_string())
        .count();
    let (mut sound, mut meshes, mut lag) = (0, 0, 0);
    for (c, r) in cases.iter().zip(replies[1].chunks(2)) {
        let ok = [0, 1].map(|i| r[i]["result"]["structuredContent"]["ok"] == true);
        (sound, meshes) = (sound + ok[0] as usize, meshes + ok[1] as usize);
        lag += r[0].to_string().contains("SV301") as usize;
        println!("  {}: checks passed {ok:?}", c.strip_prefix(&dir).unwrap().display());
    }
    let met = equal == 2 * cases.len();
    println!(
        "A6: {equal} of {} replies equal; {sound} case checks and {meshes} mesh checks passed, {lag} replies carry SV301: {}",
        2 * cases.len(),
        verdict(met)
    );
    assert!(met);
}
