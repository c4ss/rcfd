//! ADR 1433 (F-1355): the time between the stop of a cancelled `mesh.check` and the answer to the next request, in
//! `rcfd serve`. A record: ten cancels of a check of 640 000 cells, meant for Linux with nothing else running.

#[path = "../../rcfd-mcp/tests/common/session.rs"]
mod session;

use serde_json::json;
use session::*;
use std::process::Command;
use std::time::{Duration, Instant};

const BY: (&str, &str) = ("$/cancelRequest", "id");
const TIMES: usize = 10;
/// The registered limit of ADR 1433 L2, in ms.
const GAP_MS: f64 = 250.0;

fn case(n: usize) -> String {
    format!(
        "[mesh]\ngenerator = \"cavity_2d\"\nnx = {n}\nny = {n}\n[physics]\nnu = 0.01\n[boundaries.lid]\nvelocity = \"fixed\"\n\
         velocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\n\
         convection = \"upwind\"\nmax_iterations = 30\n"
    )
}

#[test]
#[ignore = "ADR 1433 D1, L1, L2, a record: ten cancels of a check of 640 000 cells"]
fn d1_the_next_answer_after_a_cancelled_mesh_check() {
    let mut s = Session::stdio(Command::new(env!("CARGO_BIN_EXE_rcfd")).args(["serve", "--stdio"]), BY);
    s.send(&json!("create"), "session.create", json!({"toml": case(800)}));
    let session = s.answer(&json!("create"), LONG).expect("a session").1["result"]["session"].clone();
    let check = json!({"session": session});
    let t0 = Instant::now();
    s.send(&json!("whole"), "mesh.check", check.clone());
    let (at, _) = s.answer(&json!("whole"), LONG).expect("an answer");
    let mut whole = at.duration_since(t0).as_secs_f64();
    println!("mesh.check: {whole:.2} s uncancelled");
    let (mut gaps, mut within, mut early) = (Vec::new(), 0, 0);
    while gaps.len() < TIMES {
        let i = gaps.len() + early;
        let (id, after) = (json!(format!("cut {i}")), json!(format!("after {i}")));
        let t0 = Instant::now();
        s.send(&id, "mesh.check", check.clone());
        std::thread::sleep(Duration::from_secs_f64(0.3 * whole));
        s.cancel(&id);
        let sent = Instant::now();
        s.send(&after, "service.info", json!({}));
        let (at, _) = s.answer(&after, LONG).expect("the next request is answered");
        if s.answered(&id) {
            early += 1;
            assert!(early <= 3, "the check answers before its cancel");
            whole = at.duration_since(t0).as_secs_f64();
            println!("  {i}: answered before its cancel; taken again");
            continue;
        }
        let next = at.duration_since(sent).as_secs_f64() * 1e3;
        let rec = s.record(&id);
        let stopped = rec[0]["stopped_after_ms"].as_f64().unwrap();
        let ok = rec.len() == 1 && rec[0]["state"] == "running" && stopped <= STOP_MS && next <= STOP_MS;
        within += ok as usize;
        gaps.push(next - stopped);
        println!(
            "  {i}: stopped after {stopped:.1} ms, the next answer after {next:.1} ms, between {:.1} ms",
            next - stopped
        );
        // what a cancel hands to other threads is gone before the next one
        std::thread::sleep(Duration::from_secs(3));
    }
    gaps.sort_by(f64::total_cmp);
    let (median, longest) = (0.5 * (gaps[4] + gaps[5]), gaps[TIMES - 1]);
    println!("D1: between, median {median:.1} ms, longest {longest:.1} ms");
    println!("L1: {within} of {TIMES} within {STOP_MS} ms; L2: longest {longest:.1} ms (limit {GAP_MS})");
    assert!(within == TIMES && longest <= GAP_MS);
}
