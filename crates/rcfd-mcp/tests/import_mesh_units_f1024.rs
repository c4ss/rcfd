//! ADR 0990 (F-1024), check C9: `import_mesh`'s input schema gains the optional `length_unit` and nothing else; the
//! descriptor without it is the project golden's entry without it, and a call through the server records the unit or is
//! refused with nothing written.

mod common;

use common::*;
use rcfd_mcp::policy::Policy;
use serde_json::{json, Value};

const PROJECT_GOLDEN: &str = include_str!("golden/tools_list_project_f270.json");

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn import_entry(list: &Value) -> Value {
    list["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "import_mesh")
        .cloned()
        .unwrap_or(Value::Null)
}

fn without_unit(t: &Value) -> Value {
    let mut t = t.clone();
    if let Some(p) = t["inputSchema"]["properties"].as_object_mut() {
        p.remove("length_unit");
    }
    t
}

/// Every file under `dir` with its bytes.
fn files(dir: &std::path::Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                stack.push(p);
            } else {
                out.push((p.to_string_lossy().into_owned(), std::fs::read(&p).unwrap_or_default()));
            }
        }
    }
    out.sort();
    out
}

#[test]
fn c9_import_mesh_schema_gains_length_unit_only() {
    let dir = project("f1024c9");
    let s = server(&dir, Policy::default());
    let live = import_entry(&s.tool_list());
    let gold = import_entry(&serde_json::from_str(PROJECT_GOLDEN).unwrap());
    let unit = &live["inputSchema"]["properties"]["length_unit"];
    let prop_ok = unit["type"] == "string" && unit["enum"] == json!(["m", "cm", "mm", "in", "unknown"]);
    // compared as text: equal values give equal bytes
    let (live_text, gold_text) = (without_unit(&live).to_string(), without_unit(&gold).to_string());
    let rest_ok = live_text == gold_text;
    let req_ok = live["inputSchema"]["required"] == json!(["path"]);
    println!(
        "C9 length_unit {unit}: {}; the descriptor without it equals the golden's without it: {}; required {}: {}",
        met(prop_ok),
        met(rest_ok),
        live["inputSchema"]["required"],
        met(req_ok)
    );
    std::fs::create_dir_all(dir.join("incoming")).unwrap();
    std::fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/hex_v4.1_ascii.msh"),
        dir.join("incoming/h.msh"),
    )
    .unwrap();
    let r = call(
        &s,
        "import_mesh",
        json!({"path": "incoming/h.msh", "length_unit": "mm"}),
    );
    let side = dir.join("meshes/h.msh.import.json");
    let written: Value = std::fs::read_to_string(&side)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null);
    let call_ok = r["isError"] == false && written["length_unit"] == "mm";
    println!(
        "C9 call with mm: isError {}, sidecar length_unit {}: {}",
        r["isError"],
        written["length_unit"],
        met(call_ok)
    );
    let before = files(&dir);
    let bad = rpc_call(
        &s,
        "import_mesh",
        json!({"path": "incoming/h.msh", "name": "h2.msh", "length_unit": "km"}),
    );
    let refused = bad.get("error").is_some() || bad["result"]["isError"] == true;
    let same = files(&dir) == before;
    let bad_ok = refused && same;
    println!(
        "C9 call with km: refused {refused} ({bad}), files unchanged {same}: {}",
        met(bad_ok)
    );
    let ok = prop_ok && rest_ok && req_ok && call_ok && bad_ok;
    println!("C9: {}", met(ok));
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    assert!(ok, "C9 missed");
}
