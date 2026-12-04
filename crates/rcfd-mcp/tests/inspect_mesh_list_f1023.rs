//! ADR 0945 (F-1023): check C11 of ADR 0938 run again against the project tool-list golden that now holds
//! `inspect_mesh` (the lead's additive edit of 2026-11-30), in the corrected form of ADR 0938's amendment 1: project mode
//! hides the 16 session tools of `rcfd_mcp::SESSION_ONLY`, and the list without a project adds `create_project`. The
//! golden's entries of the list of 7c960bb carry changes of earlier ADRs that `project_list_f270.rs` takes off one by
//! one; that test is part of C11 and runs beside this one.

mod common;

use common::*;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::Value;
use std::collections::BTreeSet;

const PROJECT_GOLDEN: &str = include_str!("golden/tools_list_project_f270.json");
const DEFAULT_GOLDEN: &str = include_str!("golden/tools_list_default.json");

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

#[test]
fn c11_tool_list_gains_only_inspect_mesh_against_the_golden() {
    let dir = project("f1023c11r");
    let s = server(&dir, Policy::default());
    let live = s.tool_list();
    let tools = live["tools"].as_array().unwrap();
    let gold: Value = serde_json::from_str(PROJECT_GOLDEN).unwrap();
    let gold = gold["tools"].as_array().unwrap();

    // C11a: listed once, right after list_meshes, read, readOnlyHint true
    let at: Vec<usize> = (0..tools.len())
        .filter(|&i| tools[i]["name"] == "inspect_mesh")
        .collect();
    let a_ok = at.len() == 1 && {
        let i = at[0];
        let t = &tools[i];
        i > 0
            && tools[i - 1]["name"] == "list_meshes"
            && t["_meta"]["rcfd/access"] == "read"
            && t["annotations"]["readOnlyHint"] == true
    };
    println!(
        "C11a inspect_mesh listed at {at:?}, after {}, access {}, readOnlyHint {}: {}",
        at.first().map_or(Value::Null, |&i| if i > 0 {
            tools[i - 1]["name"].clone()
        } else {
            Value::Null
        }),
        at.first()
            .map_or(Value::Null, |&i| tools[i]["_meta"]["rcfd/access"].clone()),
        at.first()
            .map_or(Value::Null, |&i| tools[i]["annotations"]["readOnlyHint"].clone()),
        met(a_ok)
    );

    // C11b: the live entry is the golden's byte for byte
    let g_entry = gold.iter().find(|g| g["name"] == "inspect_mesh");
    let l_entry = tools.iter().find(|t| t["name"] == "inspect_mesh");
    let b_ok = match (g_entry, l_entry) {
        (Some(g), Some(l)) => serde_json::to_string(g).unwrap() == serde_json::to_string(l).unwrap(),
        _ => false,
    };
    println!(
        "C11b inspect_mesh entry equals the golden's byte for byte (golden holds it: {}): {}",
        g_entry.is_some(),
        met(b_ok)
    );

    // C11c: names equal the golden's less SESSION_ONLY; the entries after export_view byte for byte
    let names: BTreeSet<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    let gvisible: Vec<&Value> = gold
        .iter()
        .filter(|g| !rcfd_mcp::SESSION_ONLY.contains(&g["name"].as_str().unwrap()))
        .collect();
    let gnames: BTreeSet<&str> = gvisible.iter().map(|g| g["name"].as_str().unwrap()).collect();
    let only_live: Vec<&&str> = names.difference(&gnames).collect();
    let only_gold: Vec<&&str> = gnames.difference(&names).collect();
    let ev = gold
        .iter()
        .position(|g| g["name"] == "export_view")
        .expect("export_view in the golden");
    let mut differing = Vec::new();
    for g in &gold[ev + 1..] {
        match tools.iter().find(|t| t["name"] == g["name"]) {
            Some(l) if serde_json::to_string(l).unwrap() == serde_json::to_string(g).unwrap() => {}
            _ => differing.push(g["name"].clone()),
        }
    }
    let c_ok = only_live.is_empty() && only_gold.is_empty() && tools.len() == gvisible.len() && differing.is_empty();
    println!(
        "C11c live {} tools against the golden's {} less SESSION_ONLY ({}); only live {only_live:?}, only golden {only_gold:?}; of the golden's {} entries after export_view, differing {differing:?}: {}",
        tools.len(),
        gold.len(),
        gvisible.len(),
        gold.len() - ev - 1,
        met(c_ok)
    );

    // C11d: the list without a project less create_project is the default golden byte for byte
    let plain = McpServer::new(Service::new(ServiceConfig::default()), Policy::default());
    let mut list = plain.tool_list();
    let n_before = list["tools"].as_array().unwrap().len();
    list["tools"]
        .as_array_mut()
        .unwrap()
        .retain(|t| t["name"] != "create_project");
    let d_ok = serde_json::to_string(&list).unwrap() == DEFAULT_GOLDEN.trim_end();
    println!(
        "C11d list without a project ({n_before} tools) less create_project equals tools_list_default.json byte for byte: {}",
        met(d_ok)
    );
    assert!(a_ok && b_ok && c_ok && d_ok);
}
