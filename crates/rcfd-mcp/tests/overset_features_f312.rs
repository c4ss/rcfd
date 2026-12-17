//! ADR 1163, F-312: T1, the tool surface lists the overset component: the MCP tool `list_features` (ADR 0989) holds the
//! entry `overset` of `[mesh.overset]`. The limits are those registered in ADR 1163 before this code ran.

mod common;

use common::*;
use rcfd_mcp::policy::Policy;
use serde_json::{json, Value};

#[test]
fn t1_list_features_lists_overset() {
    let dir = project("f312-t1");
    let s = server(&dir, Policy::default());
    let mut all: Vec<Value> = Vec::new();
    let mut offset = 0u64;
    loop {
        let v = ok(&call(&s, "list_features", json!({"case": "flow", "offset": offset})));
        all.extend(v["features"].as_array().expect("features").iter().cloned());
        match v["next_offset"].as_u64() {
            Some(n) => offset = n,
            None => break,
        }
        assert!(offset < 100_000, "pages do not end");
    }
    let found: Vec<&Value> = all.iter().filter(|e| e["name"] == "overset").collect();
    let mut rows: Vec<(&str, bool)> = vec![("listed once", found.len() == 1)];
    if let Some(e) = found.first() {
        println!("T1 entry: {e}");
        rows.push(("case_path mesh.overset", e["case_path"] == "mesh.overset"));
        rows.push(("switch off absent", e["switch"]["off"] == "absent"));
        rows.push((
            "validation partial, F-134 and F-312",
            e["validation"] == json!({"status": "partial", "items": ["F-134", "F-312"]}),
        ));
        rows.push((
            "a mesh need naming box_2d, checked by sim/overset.rs::check",
            e["mesh_needs"].as_array().into_iter().flatten().any(|n| {
                n["need"].as_str().is_some_and(|t| t.contains("box_2d")) && n["checked_by"] == "sim/overset.rs::check"
            }),
        ));
    }
    let n = rows.iter().filter(|r| r.1).count();
    for (what, okk) in &rows {
        println!("T1 {what}: {}", if *okk { "as stated" } else { "NOT AS STATED" });
    }
    let okk = n == 5;
    println!(
        "T1: {} flow entries; {n} of 5 as stated: {}",
        all.len(),
        if okk { "met" } else { "MISSED" }
    );
    assert!(okk, "T1");
}
