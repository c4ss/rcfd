//! ADR 1370 (F-1281): `$/cancelRequest` in `rcfd serve`. S1 `mesh.check` and `run.check` stop, over stdio and over TCP,
//! and a waiting, a late and an unknown cancel do what the protocol says; S2 a request that changes the session is dropped
//! while it waits and finishes once it runs; N1 (in S1) the same calls uncancelled answer.

#[path = "../../rcfd-mcp/tests/common/session.rs"]
mod session;

use serde_json::{json, Value};
use session::*;
use std::io::{BufRead, BufReader};
use std::net::TcpStream;
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

const BY: (&str, &str) = ("$/cancelRequest", "id");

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

/// The lid-driven cavity of `n` x `n` cells.
fn cavity(n: usize, steps: u64) -> String {
    format!(
        "[mesh]\ngenerator = \"cavity_2d\"\nnx = {n}\nny = {n}\n[physics]\nnu = 0.01\n[boundaries.lid]\nvelocity = \"fixed\"\n\
         velocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\n\
         convection = \"upwind\"\nmax_iterations = {steps}\ntolerance_u = 1e-14\ntolerance_p = 1e-14\n"
    )
}

fn serve(args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    c.arg("serve").args(args);
    c
}

/// `rcfd serve` on a port of its own, one connection.
fn tcp() -> Session {
    let mut child = serve(&["--addr", "127.0.0.1:0"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let addr = line.trim().rsplit(' ').next().unwrap().to_string();
    let stream = TcpStream::connect(&addr).unwrap_or_else(|e| panic!("{line}: {e}"));
    stream.set_nodelay(true).unwrap();
    let from = lines(stream.try_clone().unwrap());
    Session::over(child, Some(Box::new(stream)), from, BY)
}

/// The uncancelled time of a request in seconds, and its result.
fn whole(s: &mut Session, method: &str, params: Value) -> (f64, Value) {
    let id = json!(format!("whole {method}"));
    let t0 = Instant::now();
    s.send(&id, method, params);
    let (at, v) = s.answer(&id, LONG).expect("an uncancelled request answers");
    assert!(v["error"].is_null(), "{method}: {v}");
    (at.duration_since(t0).as_secs_f64(), v["result"].clone())
}

#[test]
fn s1_the_two_checks_stop_over_stdio_and_tcp() {
    let _one = alone();
    let mut good = 0;
    for (kind, mut s) in [("stdio", Session::stdio(&mut serve(&["--stdio"]), BY)), ("tcp", tcp())] {
        let info = whole(&mut s, "service.info", json!({})).1;
        let big = whole(&mut s, "session.create", json!({"toml": cavity(800, 30)})).1["session"].clone();
        let small = whole(&mut s, "session.create", json!({"toml": cavity(8, 30)})).1["session"].clone();
        let mut met = true;
        for method in ["mesh.check", "run.check"] {
            let t = whole(&mut s, method, json!({"session": big})).0;
            let ping = ("service.info", json!({}));
            let c = cut_again(&mut s, &format!("{kind} {method}"), t, ping, |s, id| {
                s.send(id, method, json!({"session": big}))
            });
            met &= c.met;
        }
        // a waiting one, one after its answer, an unknown one
        s.send(&json!("long"), "mesh.check", json!({"session": big}));
        s.send(&json!("waits"), "mesh.check", json!({"session": small}));
        s.cancel(&json!("waits"));
        std::thread::sleep(Duration::from_millis(200));
        s.cancel(&json!("long"));
        s.send(&json!("done"), "mesh.check", json!({"session": small}));
        let done = s.answer(&json!("done"), LONG).is_some();
        let n = s.records();
        s.cancel(&json!("done"));
        s.cancel(&json!("never sent"));
        let same = whole(&mut s, "service.info", json!({})).1 == info;
        let rec = s.record(&json!("waits"));
        let waiting = rec.len() == 1 && rec[0]["state"] == "waiting" && !s.answered(&json!("waits"));
        let quiet = s.records() == n && !s.answered(&json!("long"));
        met &= done && same && waiting && quiet;
        println!(
            "  {kind}: a waiting request dropped: {waiting}; a late and an unknown cancel without effect: {quiet}; the \
             session goes on: {done}, {same}: {}",
            verdict(met)
        );
        good += met as usize;
    }
    println!("S1: {good} of 2 connections: {}", verdict(good == 2));
    assert_eq!(good, 2);
}

#[test]
fn s2_a_change_is_dropped_while_it_waits_and_finishes_once_it_runs() {
    let _one = alone();
    let mut s = Session::stdio(&mut serve(&["--stdio"]), BY);
    let a = whole(&mut s, "session.create", json!({"toml": cavity(96, 200)})).1["session"].clone();
    let run = json!({"session": a, "max_steps": 200});
    s.send(&json!("run"), "run.headless", run);
    let set = json!({"session": a, "path": "physics.nu", "value": 0.5});
    s.send(&json!("set"), "settings.set", set);
    s.cancel(&json!("set"));
    std::thread::sleep(Duration::from_millis(50));
    s.cancel(&json!("run"));
    let ran = s
        .answer(&json!("run"), LONG)
        .map(|v| v.1["result"]["outcome"]["iterations"].clone());
    let nu = whole(&mut s, "settings.get", json!({"session": a, "path": "physics.nu"})).1;
    let rec = s.record(&json!("set"));
    let dropped = rec.len() == 1 && rec[0]["state"] == "waiting" && !s.answered(&json!("set"));
    let met = ran == Some(json!(200)) && dropped && nu["value"] == 0.01 && s.records() == 1;
    println!(
        "S2: the run answered with {ran:?} iterations (200); the waiting change dropped: {dropped}, nu {nu} (0.01): {}",
        verdict(met)
    );
    assert!(met);
}
