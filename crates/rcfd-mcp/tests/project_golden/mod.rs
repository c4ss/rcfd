#![allow(dead_code)]
//! ADR 0998 (F-1143) D1: the project tool list and its counts, read from the tool-list golden
//! `golden/tools_list_project_f270.json`, so that a new project tool needs only its golden entry. The golden holds the
//! tools of the list without `--project` (`golden/tools_list_default.json`) first, then the project tools.

use serde_json::Value;
use std::collections::BTreeSet;

/// The project golden (ADR 0185 A2, entries added since by additive edits).
pub const GOLDEN: &str = include_str!("../golden/tools_list_project_f270.json");

/// The list without `--project` (ADR 0135 F1, never re-recorded).
pub const DEFAULT: &str = include_str!("../golden/tools_list_default.json");

/// ADR 0195 P1: the session tools not listed with `--project` (the same 16 as `tool_list_f275.rs` and
/// `project_list_f270.rs`; held here rather than read from `rcfd_mcp::SESSION_ONLY`, the code under test).
pub const HIDDEN: [&str; 16] = [
    "create_case",
    "set_setting",
    "get_setting",
    "load_mesh",
    "check_mesh",
    "run",
    "status",
    "get_residuals",
    "get_field_stats",
    "export_vtk",
    "list_workflow_tasks",
    "create_workflow",
    "edit_workflow",
    "run_workflow_task",
    "run_headless",
    "render_image",
];

fn entries(text: &str) -> Vec<Value> {
    let v: Value = serde_json::from_str(text).expect("a golden is JSON");
    v["tools"].as_array().expect("a golden has tools").clone()
}

fn name(t: &Value) -> String {
    t["name"].as_str().expect("a tool has a name").to_string()
}

/// The names of the list without `--project`.
pub fn default_names() -> Vec<String> {
    entries(DEFAULT).iter().map(name).collect()
}

/// The project golden's entries, each name once, the default list's names first and in its order.
pub fn golden_tools() -> Vec<Value> {
    let g = entries(GOLDEN);
    let names: Vec<String> = g.iter().map(name).collect();
    assert_eq!(
        names.iter().collect::<BTreeSet<_>>().len(),
        names.len(),
        "the project golden names each tool once"
    );
    let d = default_names();
    assert_eq!(
        names[..d.len()],
        d[..],
        "the golden starts with the list without --project"
    );
    g
}

/// The project tools: the golden's entries whose name is not in the list without `--project`, in the golden's order.
pub fn project_tools() -> Vec<Value> {
    let d = default_names();
    golden_tools().into_iter().filter(|t| !d.contains(&name(t))).collect()
}

/// The names of [`project_tools`].
pub fn project_names() -> Vec<String> {
    project_tools().iter().map(name).collect()
}

/// The project tools of the access class `read`.
pub fn read_names() -> BTreeSet<String> {
    project_tools()
        .iter()
        .filter(|t| t["_meta"]["rcfd/access"] == "read")
        .map(name)
        .collect()
}

/// The number of tools listed under `--project`: the list without it less the 16 of ADR 0195 P1, then the project tools.
pub fn listed_count() -> usize {
    let kept = default_names().iter().filter(|n| !HIDDEN.contains(&n.as_str())).count();
    kept + project_names().len()
}
