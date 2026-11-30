//! ADR 0934 (F-1021): the tool counts that `docs/mcp-tools.md` states for `--project` are the counts of the project golden
//! `golden/tools_list_project_f270.json` and of `SESSION_ONLY` (C1, C2, D1), and F-118's proposed title, `docs/mesh-import.md`
//! and the Fluent reader agree that HDF5 `.cas.h5` is refused (C4). The expected numbers are computed from the goldens,
//! never written here.

use serde_json::Value;
use std::collections::BTreeSet;

const DOCS: &str = include_str!("../../../docs/mcp-tools.md");
const MESH_IMPORT: &str = include_str!("../../../docs/mesh-import.md");
const PROPOSAL: &str = include_str!("../../../docs/roadmap/proposals/0934-F-1021.json");
const GOLDEN: &str = include_str!("golden/tools_list_project_f270.json");
const DEFAULT: &str = include_str!("golden/tools_list_default.json");

/// The title of F-118 that the proposal file asks the lead for (ADR 0934, design 3).
const F118_TITLE: &str = "Fluent case/mesh import (.cas/.msh, ASCII and binary mesh sections; HDF5 .cas.h5 refused) from public file-structure documentation";

fn names(golden: &str) -> Vec<String> {
    let v: Value = serde_json::from_str(golden).expect("golden is JSON");
    v["tools"]
        .as_array()
        .expect("golden has tools")
        .iter()
        .map(|t| t["name"].as_str().expect("tool has a name").to_string())
        .collect()
}

/// The section "## Project tools (`--project`)" of the page, to the next level-two heading.
fn project_section() -> &'static str {
    let head = "## Project tools (`--project`)";
    assert_eq!(DOCS.matches(head).count(), 1, "the page has one section {head:?}");
    let start = DOCS.find(head).unwrap() + head.len();
    let rest = &DOCS[start..];
    &rest[..rest.find("\n## ").unwrap_or(rest.len())]
}

/// The integer between `before` and `after`, where `before` occurs exactly once in `text`.
fn stated(text: &str, before: &str, after: &str) -> usize {
    assert_eq!(text.matches(before).count(), 1, "the phrase {before:?} occurs once");
    let rest = &text[text.find(before).unwrap() + before.len()..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    assert!(!digits.is_empty(), "a number follows {before:?}");
    assert!(
        rest[digits.len()..].starts_with(after),
        "{before:?} <n> is followed by {after:?}"
    );
    digits.parse().unwrap()
}

fn project() -> Vec<String> {
    let p = names(GOLDEN);
    assert_eq!(
        p.iter().collect::<BTreeSet<_>>().len(),
        p.len(),
        "the project golden names each tool once"
    );
    p
}

#[test]
fn c1_stated_added_count_equals_golden() {
    let default: BTreeSet<String> = names(DEFAULT).into_iter().collect();
    let added = project().iter().filter(|n| !default.contains(*n)).count();
    let doc = stated(project_section(), "`rcfd-mcp --project <dir>` adds ", " tools");
    println!(
        "C1 stated added {doc}, golden added {added}: {}",
        if doc == added { "met" } else { "MISSED" }
    );
    assert_eq!(doc, added);
}

#[test]
fn c2_stated_listed_count_equals_golden_minus_session_only() {
    let p = project();
    for s in rcfd_mcp::SESSION_ONLY {
        assert!(
            p.iter().any(|n| n == s),
            "SESSION_ONLY name {s} is in the project golden"
        );
    }
    let listed = p
        .iter()
        .filter(|n| !rcfd_mcp::SESSION_ONLY.contains(&n.as_str()))
        .count();
    let doc = stated(project_section(), "so it lists ", ".");
    println!(
        "C2 stated listed {doc}, golden less SESSION_ONLY {listed}: {}",
        if doc == listed { "met" } else { "MISSED" }
    );
    assert_eq!(doc, listed);
}

#[test]
fn d1_stated_left_out_and_kept_counts_equal_session_only() {
    let left = stated(project_section(), "leaves out ", " session tools");
    let kept = names(DEFAULT)
        .iter()
        .filter(|n| !rcfd_mcp::SESSION_ONLY.contains(&n.as_str()))
        .count();
    let doc_kept = stated(DOCS, "the other ", " are.");
    let ok = left == rcfd_mcp::SESSION_ONLY.len() && doc_kept == kept;
    println!(
        "D1 stated left out {left}, SESSION_ONLY {}; stated kept {doc_kept}, default golden less SESSION_ONLY {kept}: {}",
        rcfd_mcp::SESSION_ONLY.len(),
        if ok { "met" } else { "MISSED" }
    );
    assert_eq!(left, rcfd_mcp::SESSION_ONLY.len());
    assert_eq!(doc_kept, kept);
}

#[test]
fn c4_f118_title_mesh_import_and_reader_agree_on_hdf5() {
    let proposal: Value = serde_json::from_str(PROPOSAL).expect("the proposal file is JSON");
    let note = proposal["note"].as_str().expect("the proposal has a note");
    let in_note = note.contains(&format!("\"{F118_TITLE}\""));
    let title = F118_TITLE.contains("HDF5 .cas.h5 refused") && !F118_TITLE.contains("mesh only");
    let page = MESH_IMPORT.contains("and HDF5 files (`.cas.h5`)") && MESH_IMPORT.contains("- HDF5 `.cas.h5`");
    let err = rcfd_io::fluent::read_bytes(b"\x89HDF\r\n\x1a\n", &rcfd_io::fluent::Options::default())
        .err()
        .map(|e| e.to_string());
    let reader = err.as_deref().is_some_and(|m| m.contains("HDF5"));
    println!("C4 note {in_note}, title {title}, mesh-import {page}, reader {reader} ({err:?})");
    assert!(in_note, "the proposal's note asks for the new title of F-118");
    assert!(title, "the new title says HDF5 is refused");
    assert!(page, "docs/mesh-import.md lists HDF5 .cas.h5 as refused and not done");
    assert!(reader, "the Fluent reader refuses HDF5 naming it");
}
