//! F-1191 (ADR 1143, B2): the text that D1 of `solid_nl_transient_f1144.rs` (F-1144, ADR 1016) hashes for the MCP tools,
//! printed for two cases (`solid_cases/bar_hex8`, `solid_cases_si/direct_harmonic_bar`): the `solid_check` and `solid_run`
//! results with the root replaced by `<root>` as D1 does it, between marker lines, with D1's tool digest. It asserts only
//! that each text is not empty; the existing test is not edited (its helpers are copied).

use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn rpc(s: &McpServer, tool: &str, args: Value) -> Value {
    s.handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": args}}))
        .unwrap()
}

fn scrub(v: &Value, r: &str) -> Value {
    let escaped = serde_json::to_string(r).unwrap();
    let escaped = &escaped[1..escaped.len() - 1];
    match v {
        Value::String(s) => Value::String(s.replace(escaped, "<root>").replace(r, "<root>")),
        Value::Array(a) => Value::Array(a.iter().map(|x| scrub(x, r)).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), scrub(x, r))).collect()),
        other => other.clone(),
    }
}

#[test]
fn tool_texts_of_two_cases_printed() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1191").join("b2");
    let _ = std::fs::remove_dir_all(&root);
    for (folder, name, record) in [
        ("solid_cases", "bar_hex8", 0xa010_32e0_2a6a_5b6bu64),
        ("solid_cases_si", "direct_harmonic_bar", 0x930c_c34a_762c_5705),
    ] {
        let rel = format!("rcfd-api/tests/{folder}/{name}.toml");
        std::fs::create_dir_all(root.join(&rel).parent().unwrap()).unwrap();
        std::fs::copy(crates().join(&rel), root.join(&rel)).unwrap();
        let s = McpServer::new(
            Service::new(ServiceConfig {
                root: Some(root.clone()),
                ..Default::default()
            }),
            Policy::default(),
        );
        let r = root.to_string_lossy().into_owned();
        let mut tool = Vec::new();
        for (tname, args) in [
            ("solid_check", json!({"path": rel})),
            ("solid_run", json!({"path": rel, "out_dir": "out"})),
        ] {
            let text = serde_json::to_string(&scrub(&rpc(&s, tname, args)["result"], &r)).unwrap();
            println!("F1191-TEXT-BEGIN {name} {tname}\n{text}\nF1191-TEXT-END {name} {tname}");
            assert!(!text.is_empty());
            tool.extend(text.into_bytes());
            tool.push(0);
            let _ = std::fs::remove_dir_all(root.join("out"));
        }
        println!(
            "B2 {folder}/{name}: tool digest {:#018x} (Windows record of D1 {record:#018x})",
            fnv(tool)
        );
    }
}
