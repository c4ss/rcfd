//! ADR 0860 (F-1005): show_view's description in the project-mode tool list names the panel kinds `picture` and
//! `mesh_picture` of ADR 0854 (F-984) with their keys, as `docs/mcp-tools.md` gives them. d1 the phrases, d2 the rest of
//! the description as at 44dfba15 byte for byte, d3 the keys in `docs/mcp-tools.md`, n1 the negative control: the text
//! at 44dfba15 lacks every phrase of d1. The project golden's show_view entry is re-recorded by the lead (ADR 0860 D5).

mod common;

use common::{project, Mcp};
use rcfd_workspace::view::{KINDS_F984, PICTURES};
use serde_json::{json, Value};

/// show_view's description at 44dfba15, before F-1005.
const OLD: &str = "Show a view in the Studio that has this project open (Claude's canvas). view is a view specification, in one of two forms: {version: 1, title?, layout?: {columns: 1-4}, panels: [1 to 8 panels]}, or {version: 1, run, title?, layout?} without panels, a view of a run that takes the layout of its case's category (the panels chosen for the category of the run's case). Each panel is {kind, title?} with, by kind: case {case: a file under cases/}, run {run}, field {run, field: a stored field, snapshot?: index, default the last} or field {case, field: a field the case stores, no snapshot} (the latest snapshot of the case's newest run), mesh {mesh: an entry of list_meshes} or mesh {case} (the mesh of a case under cases/), plot {run} (the residuals) or plot {case} (the residuals of the case's newest run), monitor {run, monitor: a name of the run's monitors.<name>} or monitor {case, monitor: a report of the case, reports.<name>} (followed in the case's newest run), table {runs: 1 to 10 run ids}, setting {case, setting: a dotted setting path of the case, as edit_case takes it} (its value, which read_view gives under settings), process {case} (the case's steps from its creation to its last result, which read_view gives as process; each step names the view of its state). Checked against the project first: an invalid view is refused (error 1003) with every key and reason in data.errors, and nothing changes. With no Studio open, error 1002 says so and nothing is written. Otherwise the view is written to .rcfd/views/current.json with one journal line (view_shown), which every open Studio reads from the change feed and shows with its own views; returns its id and how many Studios have the project open.";

/// ADR 0860 D1: the text inserted after the process panel.
const T: &str = ", picture {run, field: a stored field, snapshot?: index, default the last, picture: one of iso {level: a value inside the field's range}, slice {axis: x, y or z, at: the plane's coordinate}, cut_surface {axis?, at? (a cut plane, the two together), keep?: below or above, vectors?: true for arrows; a cut or vectors: true} or streamlines {axis?, seeds?: 1 to 1000}} (a derived picture of derive_picture, drawn by the Studio's field view), mesh_picture {mesh: an entry of list_meshes that reads as a mesh} (the picture of that mesh)";

/// `docs/mcp-tools.md`, whose show_view section gives the keys.
const DOCS: &str = include_str!("../../../docs/mcp-tools.md");

/// ADR 0860 D4: the 14 registered phrases of the description.
fn phrases() -> Vec<String> {
    let mut p: Vec<String> = KINDS_F984
        .iter()
        .chain(PICTURES.iter())
        .map(|k| format!("{k} {{"))
        .collect();
    for s in [
        "picture {run, field: a stored field",
        "iso {level",
        "slice {axis: x, y or z, at",
        "cut_surface {axis?, at?",
        "keep?: below or above",
        "vectors?: true",
        "streamlines {axis?, seeds?: 1 to 1000}",
        "mesh_picture {mesh: an entry of list_meshes",
    ] {
        p.push(s.to_string());
    }
    p
}

/// The registered phrases `desc` does not contain, in order.
fn missing(desc: &str) -> Vec<String> {
    phrases().into_iter().filter(|p| !desc.contains(p.as_str())).collect()
}

/// show_view's description in the live project-mode list.
fn show_view_description(name: &str) -> String {
    let dir = project(name);
    let d = dir.to_string_lossy().to_string();
    let mut m = Mcp::start(&["--project", &d]);
    let list = m.request("tools/list", json!({}));
    let tools: &Vec<Value> = list["result"]["tools"].as_array().unwrap();
    let e = tools
        .iter()
        .find(|t| t["name"] == "show_view")
        .expect("show_view listed");
    e["description"].as_str().unwrap().to_string()
}

/// d1: 0 of the 14 phrases missing.
#[test]
fn d1_show_view_description_names_picture_and_mesh_picture() {
    assert_eq!(phrases().len(), 14);
    let desc = show_view_description("f1005d1");
    let miss = missing(&desc);
    eprintln!("d1: {} of {} phrases missing {miss:?}", miss.len(), phrases().len());
    assert!(miss.is_empty(), "missing {miss:?}");
}

/// d2: T once, and the description without it is the text at 44dfba15.
#[test]
fn d2_show_view_description_otherwise_as_before() {
    let desc = show_view_description("f1005d2");
    assert_eq!(desc.matches(T).count(), 1, "T occurs once");
    let rest = desc.replacen(T, "", 1);
    eprintln!("d2: {} bytes, {} without T, OLD {}", desc.len(), rest.len(), OLD.len());
    assert_eq!(rest, OLD);
}

/// d3: `docs/mcp-tools.md` gives the two kinds with the same keys.
#[test]
fn d3_docs_give_the_keys() {
    let docs = [
        "`picture` {`run`, `field`",
        "`iso` {`level`",
        "`slice` {`axis`",
        "`cut_surface` {`axis`?, `at`?",
        "`keep`? (`below` or `above`)",
        "`streamlines` {`axis`?, `seeds`?",
        "`mesh_picture` {`mesh`",
    ];
    let miss: Vec<&str> = docs.iter().copied().filter(|p| !DOCS.contains(p)).collect();
    eprintln!("d3: {} of {} missing {miss:?}", miss.len(), docs.len());
    assert!(miss.is_empty(), "docs/mcp-tools.md misses {miss:?}");
}

/// n1: the text at 44dfba15 misses all 14 phrases.
#[test]
fn n1_old_description_misses_every_phrase() {
    let miss = missing(OLD);
    eprintln!("n1: {} of {} missing", miss.len(), phrases().len());
    assert_eq!(miss, phrases());
}
