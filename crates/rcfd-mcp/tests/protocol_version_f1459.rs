//! F-1459 (ADR 1598): `initialize` answers with the asked protocol revision only if the server speaks it, else with the newest it
//! speaks (V1 to V3); a session of an older revision is what it was, byte for byte (B1); the tool list has a fixed order (O1).
//! Every check speaks to the program over its pipes, without and with a project.

mod common;
#[path = "project_golden/mod.rs"]
mod project_golden;

use common::project;
use project_golden::{default_names, project_names, HIDDEN};
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};

const SPOKEN: [&str; 4] = ["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25"];

/// The answer lines of one process to `lines`; with a project when `dir` is given.
fn exchange(dir: Option<&str>, lines: &[String]) -> Vec<String> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rcfd-mcp"))
        .args(dir.iter().flat_map(|d| ["--project", d]))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("rcfd-mcp starts");
    // the answers can fill the pipe before the last request is written
    let mut stdin = child.stdin.take().unwrap();
    let text = lines.join("\n") + "\n";
    let writer = std::thread::spawn(move || stdin.write_all(text.as_bytes()).unwrap());
    let out = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(out.status.success(), "rcfd-mcp exit {:?}", out.status);
    let out = String::from_utf8(out.stdout).unwrap();
    out.lines().map(String::from).collect()
}

fn request(id: u64, method: &str, params: Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
}

fn initialize(params: Value) -> String {
    request(1, "initialize", params)
}

/// The whole answer line of `initialize` with `version`, as the server of main 00097b207 writes it.
fn answer(dir: Option<&str>, version: &str, got: &str) -> String {
    let instructions = match dir {
        None => json!(
            "Clean-room open source CFD solver. create_case, adjust settings, check_mesh, run, then inspect residuals, fields and images."
        ),
        // the text of the project mode is held by `tool_list_f275.rs`; here it is whatever the server says
        Some(_) => serde_json::from_str::<Value>(got).unwrap()["result"]["instructions"].clone(),
    };
    format!(
        "{{\"id\":1,\"jsonrpc\":\"2.0\",\"result\":{{\"capabilities\":{{\"tools\":{{\"listChanged\":false}}}},\"instructions\":{instructions},\
         \"protocolVersion\":\"{version}\",\"serverInfo\":{{\"name\":\"rcfd\",\"version\":\"{}\"}}}}}}",
        env!("CARGO_PKG_VERSION")
    )
}

/// `params` of `initialize` is answered with `version`, without and with a project.
fn is_answered(name: &str, params: Value, version: &str) {
    let dir = project(name).to_string_lossy().to_string();
    for dir in [None, Some(dir.as_str())] {
        let got = exchange(dir, &[initialize(params.clone())]);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0], answer(dir, version, &got[0]), "{params}");
    }
}

#[test]
fn v1_a_revision_the_server_speaks_is_repeated() {
    for v in SPOKEN {
        is_answered("f1459-v1", json!({ "protocolVersion": v }), v);
    }
}

#[test]
fn v2_any_other_revision_gets_the_newest_the_server_speaks() {
    // the newest published one, which has no handshake; an old one; four invented ones
    for v in ["2026-07-28", "2024-10-07", "2025-06-19", "2099-01-01", "1.0.0", ""] {
        is_answered("f1459-v2", json!({ "protocolVersion": v }), "2025-11-25");
    }
}

#[test]
fn v3_a_request_without_a_revision_is_answered_as_before() {
    for params in [json!({}), json!({"protocolVersion": 3})] {
        is_answered("f1459-v3", params, "2025-06-18");
    }
}

#[test]
fn b1_a_session_is_the_same_in_every_revision_the_server_speaks() {
    let dir = project("f1459-b1").to_string_lossy().to_string();
    for (dir, tool) in [(None, "status"), (Some(dir.as_str()), "list_runs")] {
        let sessions = SPOKEN.map(|v| {
            let lines = [
                initialize(
                    json!({"protocolVersion": v, "capabilities": {}, "clientInfo": {"name": "t", "version": "0"}}),
                ),
                json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
                request(2, "ping", json!({})),
                request(3, "nope", json!({})),
                request(4, "server/discover", json!({})),
                request(5, "tools/call", json!({"name": "nope"})),
                request(6, "tools/call", json!({})),
                request(7, "tools/call", json!({"name": tool, "arguments": {}})),
                request(8, "tools/list", json!({})),
                "not json".to_string(),
            ];
            let mut got = exchange(dir, &lines);
            assert_eq!(
                got.len(),
                9,
                "{v}: nothing for the notification, one line for every other"
            );
            assert_eq!(got[0], answer(dir, v, &got[0]));
            got.remove(0);
            got
        });
        let short = [
            r#"{"id":2,"jsonrpc":"2.0","result":{}}"#,
            r#"{"error":{"code":-32601,"message":"unknown method 'nope'"},"id":3,"jsonrpc":"2.0"}"#,
            r#"{"error":{"code":-32601,"message":"unknown method 'server/discover'"},"id":4,"jsonrpc":"2.0"}"#,
            r#"{"error":{"code":-32602,"message":"unknown tool 'nope'"},"id":5,"jsonrpc":"2.0"}"#,
            r#"{"error":{"code":-32602,"message":"tools/call needs a tool name"},"id":6,"jsonrpc":"2.0"}"#,
        ];
        for (v, s) in SPOKEN.iter().zip(&sessions) {
            assert_eq!(s[..5], short, "{v}");
            assert!(
                s[5].starts_with(r#"{"id":7,"jsonrpc":"2.0","result":"#),
                "{v}: {}",
                s[5]
            );
            assert!(s[7].contains("-32700"), "{v}: {}", s[7]);
            assert!(*s == sessions[0], "{v}: the session differs from that of {}", SPOKEN[0]);
        }
    }
}

#[test]
fn o1_the_tool_list_has_one_order_in_every_process() {
    let dir = project("f1459-o1").to_string_lossy().to_string();
    // `create_project` is the last tool without a project (ADR 0731 P3)
    let mut without = default_names();
    without.push("create_project".into());
    let mut with: Vec<String> = default_names();
    with.retain(|n| !HIDDEN.contains(&n.as_str()));
    with.extend(project_names());
    for (dir, tool, want) in [(None, "status", without), (Some(dir.as_str()), "list_runs", with)] {
        let mut texts = Vec::new();
        for _ in 0..5 {
            let lines = [
                request(1, "tools/list", json!({})),
                request(2, "tools/call", json!({"name": tool, "arguments": {}})),
                request(1, "tools/list", json!({})),
            ];
            let mut got = exchange(dir, &lines);
            assert_eq!(got.len(), 3);
            got.remove(1);
            texts.extend(got);
        }
        let list: Value = serde_json::from_str(&texts[0]).unwrap();
        let tools = list["result"]["tools"].as_array().unwrap();
        let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
        if dir.is_none() {
            assert_eq!(names, want);
        } else {
            // the project golden keeps later tools at its end, so it has the names and not the order (ADR 1598, amendment 1)
            let sorted = |mut n: Vec<&str>| {
                n.sort_unstable();
                n.join(" ")
            };
            assert_eq!(sorted(names.clone()), sorted(want.iter().map(String::as_str).collect()));
        }
        assert!(texts.iter().all(|t| *t == texts[0]), "two lists differ");
        println!("O1 {} tools, {} bytes, ten times the same", names.len(), texts[0].len());
    }
}
