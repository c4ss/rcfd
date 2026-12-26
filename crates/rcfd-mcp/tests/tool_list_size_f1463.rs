//! F-1463 (ADR 1599): the tool list with a project stays small enough to be read and found. Its size (S1), the length of a
//! description (S2) and of its opening (S3) have a limit; near tools name each other (N1, a known miss); the list of plain
//! requests that is run by hand with a model fits the live tools (R1). A limit is raised by a new record only, which says
//! what the room is for: first shorten or replace something.

mod common;
#[path = "project_golden/mod.rs"]
mod project_golden;

use common::{project, server};
use rcfd_mcp::policy::Policy;
use serde_json::Value;

const LIST_BYTES: usize = 99_200;
const DESCRIPTION_CHARS: usize = 3_200;
const OPENING_CHARS: usize = 400;

const REQUESTS: &str = include_str!("data/tool_choice_f1463.tsv");

/// Tools that a reader can take for each other (ADR 1599 D4).
const NEAR: [(&str, &str); 23] = [
    ("run_status", "wait_run"),
    ("read_metrics", "compare_runs"),
    ("field_summary", "sample_field"),
    ("render_field", "open_window"),
    ("render_field", "show_view"),
    ("show_view", "open_window"),
    ("derive_picture", "open_window"),
    ("list_changes", "read_feed"),
    ("check_case_headless", "validate_case"),
    ("solid_check", "validate_case"),
    ("solid_run", "start_run"),
    ("design_evaluate", "design_record"),
    ("design_get_metrics", "design_list_study"),
    ("design_create_variant", "new_case"),
    ("check_case_mesh", "inspect_mesh"),
    ("check_case_mesh", "preview_mesh"),
    ("import_mesh", "build_mesh"),
    ("set_feature", "edit_case"),
    ("trash_results", "trash_run"),
    ("list_windows", "read_view"),
    ("read_status_stream", "run_status"),
    ("design_ledger_append", "design_record"),
    ("design_uq", "design_sobol"),
];

/// The `result` of `tools/list` with a project, and its entries.
fn list(name: &str) -> (Value, Vec<Value>) {
    let result = server(&project(name), Policy::default()).tool_list();
    let tools = result["tools"].as_array().unwrap().clone();
    assert_eq!(
        tools.len(),
        project_golden::listed_count(),
        "the list is that of a project"
    );
    (result, tools)
}

fn text<'a>(tool: &'a Value, key: &str) -> &'a str {
    tool[key].as_str().unwrap()
}

/// The largest `length` of the descriptions, with the name of its tool.
fn longest(tools: &[Value], length: impl Fn(&str) -> usize) -> (usize, &str) {
    let of = |t| (length(text(t, "description")), text(t, "name"));
    tools.iter().map(of).max().unwrap()
}

/// The characters up to the first full stop or colon that a space or the end follows.
fn opening(description: &str) -> usize {
    let c: Vec<char> = description.chars().collect();
    let ends = |i: &usize| matches!(c[*i], '.' | ':') && c.get(i + 1).is_none_or(|n| n.is_whitespace());
    (0..c.len()).find(ends).map_or(c.len(), |i| i + 1)
}

#[test]
fn s1_the_list_is_at_most_its_registered_size() {
    let (result, tools) = list("f1463-s1");
    let bytes = result.to_string().len();
    println!("S1 {} tools, {bytes} bytes, limit {LIST_BYTES}", tools.len());
    assert!(
        bytes <= LIST_BYTES,
        "the tool list has {bytes} bytes, the limit of ADR 1599 is {LIST_BYTES}: shorten or replace something, or raise it by a new record"
    );
}

#[test]
fn s2_a_description_is_at_most_its_registered_length() {
    let (_, tools) = list("f1463-s2");
    let (n, name) = longest(&tools, |d| d.chars().count());
    println!("S2 longest description {name}, {n} characters, limit {DESCRIPTION_CHARS}");
    assert!(n <= DESCRIPTION_CHARS, "the description of {name} has {n} characters");
}

#[test]
fn s3_an_opening_is_at_most_its_registered_length() {
    let (_, tools) = list("f1463-s3");
    let (n, name) = longest(&tools, opening);
    println!("S3 longest opening {name}, {n} characters, limit {OPENING_CHARS}");
    assert!(n <= OPENING_CHARS, "the opening of {name} has {n} characters");
}

#[test]
#[ignore = "known miss of ADR 1599: most near tools do not name each other; the descriptions are in the project golden"]
fn n1_near_tools_name_each_other_known_miss() {
    let (_, tools) = list("f1463-n1");
    let names = |a: &str, b: &str| {
        let tool = tools
            .iter()
            .find(|t| t["name"] == a)
            .unwrap_or_else(|| panic!("no tool {a}"));
        let whole = tool.to_string();
        let mut words = whole.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
        words.any(|w| w == b)
    };
    let both = NEAR.iter().flat_map(|&(a, b)| [(a, b), (b, a)]);
    let silent: Vec<_> = both.filter(|(a, b)| !names(a, b)).collect();
    println!(
        "N1 {} of {} name the other",
        2 * NEAR.len() - silent.len(),
        2 * NEAR.len()
    );
    assert!(silent.is_empty(), "do not name the other: {silent:?}");
}

#[test]
fn r1_the_requests_fit_the_live_tools() {
    let (_, tools) = list("f1463-r1");
    let known = |n: &str| tools.iter().any(|t| t["name"] == n);
    let mut lines = REQUESTS.lines();
    assert_eq!(lines.next(), Some("id\trequest\tright\talso"));
    let mut rows = 0;
    for line in lines {
        rows += 1;
        let c: Vec<&str> = line.split('\t').collect();
        let [id, request, right, also] = c[..] else {
            panic!("four columns: {line}")
        };
        assert_eq!(id, rows.to_string(), "numbered without a gap");
        assert!(known(right), "request {id}: no tool {right}");
        assert!(
            also.is_empty() || known(also) && also != right,
            "request {id}: no other tool {also}"
        );
        assert!(
            !request.is_empty() && !request.contains(right),
            "request {id} names its tool"
        );
    }
    println!("R1 {rows} requests");
    assert!(rows >= 60, "{rows} requests");
}
