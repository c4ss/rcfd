//! ADR 1070 (F-1006; ADR 1040): `export_view` writes the panel kinds `picture` and `mesh_picture` and a `field` panel
//! that names a case into its page, through the `rcfd-mcp` binary. B1: the view Y of the registration (four pictures of
//! the axial-fan run, a mesh picture, two field panels of cases and a 2D cut picture) is exported: 8 panels in Y's
//! order, a page that refers to nothing outside it, the CSP of `EXPORT_CSP` and one `view_exported` journal line. B2
//! (negative control): Y with an iso level outside the field's range is still refused at `panels[0].level`, nothing
//! written and the journal unchanged.

mod common;

use common::Mcp;
use rcfd_workspace::view::{page_references, EXPORT_CSP, VIEW_EXPORTED};
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const FAN: &str = "r-20261030T223519-0489";
const RUN: &str = "r-20261028T152641-3900";
const RE100: &str = "cases/cavity-re100.toml";
const FAN_CASE: &str = "cases/fan01-passage-upwind.toml";

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let t = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &t);
        } else {
            std::fs::copy(e.path(), t).unwrap();
        }
    }
}

/// The f1006 project of ADR 1070: quick-start with the axial fan's case and run, `meshes/hex.msh` and
/// `cases/norun.toml`.
fn project(tag: &str) -> PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = common::scratch(&format!("f1006-{tag}")).join("quick-start");
    copy_dir(&repo.join("example-projects/quick-start"), &dir);
    let fan = repo.join("example-projects/axial-fan");
    std::fs::copy(fan.join(FAN_CASE), dir.join(FAN_CASE)).unwrap();
    copy_dir(&fan.join("runs").join(FAN), &dir.join("runs").join(FAN));
    std::fs::copy(
        repo.join("crates/rcfd-io/tests/data/hex_v2.2_ascii.msh"),
        dir.join("meshes/hex.msh"),
    )
    .unwrap();
    std::fs::copy(dir.join(RE100), dir.join("cases/norun.toml")).unwrap();
    Workspace::open(&dir).unwrap().root().to_path_buf()
}

/// The view Y of ADR 1070.
fn view_y() -> Value {
    json!({"version": 1, "layout": {"columns": 2}, "panels": [
        {"kind": "picture", "run": FAN, "field": "p", "picture": "iso", "level": 0},
        {"kind": "picture", "run": FAN, "field": "p", "picture": "slice", "axis": "z", "at": 0.2},
        {"kind": "picture", "run": FAN, "field": "p", "picture": "cut_surface", "axis": "z", "at": 0.2, "keep": "below", "vectors": true},
        {"kind": "picture", "run": FAN, "field": "p", "picture": "streamlines", "seeds": 10},
        {"kind": "mesh_picture", "mesh": "meshes/hex.msh"},
        {"kind": "field", "case": RE100, "field": "p"},
        {"kind": "field", "case": FAN_CASE, "field": "p"},
        {"kind": "picture", "run": RUN, "field": "p", "picture": "cut_surface", "vectors": true}
    ]})
}

fn journal(dir: &Path) -> Vec<u8> {
    std::fs::read(dir.join(".rcfd/edits.jsonl")).unwrap_or_default()
}

fn exports(root: &Path) -> usize {
    std::fs::read_dir(root.join("exports")).map(|d| d.count()).unwrap_or(0)
}

/// B1: Y is exported.
#[test]
fn b1_the_view_y_is_exported() {
    let root = project("b1");
    let before = journal(&root);
    let mut c = Mcp::start(&["--project", &root.display().to_string()]);
    let r = c.call("export_view", json!({"view": view_y(), "reason": "F-1006 B1"}));
    assert_eq!(r["isError"], false, "B1: refused: {r}");
    let out = r["structuredContent"].clone();
    eprintln!("B1 export_view: {out}");
    let page = std::fs::read_to_string(root.join(out["path"].as_str().unwrap())).unwrap();
    let kinds: Vec<String> = page
        .split("data-kind=\"")
        .skip(1)
        .map(|s| s[..s.find('"').unwrap()].to_string())
        .collect();
    let want: Vec<String> = view_y()["panels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["kind"].as_str().unwrap().to_string())
        .collect();
    let refs = page_references(&page);
    let csp = format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{EXPORT_CSP}\">");
    let after = journal(&root);
    let new: Vec<Value> = String::from_utf8_lossy(&after[before.len()..])
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .filter(|l: &Value| l["kind"] == VIEW_EXPORTED)
        .collect();
    eprintln!(
        "B1: {} bytes; kinds {kinds:?}; references {refs:?}; csp {}; view_exported lines {}",
        page.len(),
        page.contains(&csp),
        new.len()
    );
    drop(c);
    let _ = std::fs::remove_dir_all(root.parent().unwrap());
    assert_eq!(out["exported"], true);
    assert_eq!(out["panels"], 8);
    assert_eq!(kinds, want, "B1: the panels' kinds in Y's order");
    assert!(refs.is_empty(), "B1: the page refers to {refs:?}");
    assert!(page.contains(&csp), "B1: the CSP");
    assert_eq!(new.len(), 1, "B1: one view_exported line");
}

/// B2 (negative control): an invalid picture is still refused, nothing written.
#[test]
fn b2_an_invalid_picture_is_still_refused() {
    let root = project("b2");
    let before = journal(&root);
    let mut y = view_y();
    y["panels"][0]["level"] = json!(500);
    let mut c = Mcp::start(&["--project", &root.display().to_string()]);
    let r = c.call("export_view", json!({"view": y, "reason": "F-1006 B2"}));
    let e = r["structuredContent"]["error"].clone();
    eprintln!("B2 export_view: {e}");
    let (n, after) = (exports(&root), journal(&root));
    drop(c);
    let _ = std::fs::remove_dir_all(root.parent().unwrap());
    assert_eq!(r["isError"], true, "B2: not refused: {r}");
    assert_eq!(e["code"], 1003, "B2: {e}");
    assert_eq!(e["data"]["errors"][0]["key"], "panels[0].level", "B2: {e}");
    assert_eq!(n, 0, "B2: a file was written");
    assert_eq!(after, before, "B2: the journal changed");
}
