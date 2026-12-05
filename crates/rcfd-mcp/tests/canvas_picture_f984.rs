//! ADR 0854 (F-984): derived pictures and a mesh picture as panels of Claude's canvas, through the `rcfd-mcp` binary.
//! B5: the picture view P (an iso-surface, a slice, a cut with arrows, streamlines and the picture of a mesh of
//! `meshes/`), shown from a client to an `rcfd-mcp --project --canvas` process (the Studio's reading server), is the
//! canvas's `read_view` view, with F-976's reply keys and nothing more. B6: an iso level outside the field's range and a
//! mesh file that does not read are refused at their keys, and the shown view and the journal are unchanged. B7:
//! `export_view` of P is refused at `panels[0].kind` and writes nothing.

mod common;

use common::Mcp;
use rcfd_workspace::view::CURRENT;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const FAN: &str = "r-20261030T223519-0489";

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

/// The test project of ADR 0854: a copy of example-projects/axial-fan with `meshes/hex.msh` and `meshes/box.msh`.
fn project(tag: &str) -> (PathBuf, PathBuf) {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = common::scratch(&format!("f984-{tag}")).join("axial-fan");
    copy_dir(&repo.join("example-projects/axial-fan"), &dir);
    std::fs::copy(
        repo.join("crates/rcfd-io/tests/data/hex_v2.2_ascii.msh"),
        dir.join("meshes/hex.msh"),
    )
    .unwrap();
    std::fs::write(dir.join("meshes/box.msh"), "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n").unwrap();
    let root = Workspace::open(&dir).unwrap().root().to_path_buf();
    (dir, root)
}

/// The picture view P of the registration.
fn picture_view() -> Value {
    json!({"version": 1, "layout": {"columns": 2}, "panels": [
        {"kind": "picture", "run": FAN, "field": "p", "picture": "iso", "level": 0},
        {"kind": "picture", "run": FAN, "field": "p", "picture": "slice", "axis": "z", "at": 0.2},
        {"kind": "picture", "run": FAN, "field": "p", "picture": "cut_surface", "axis": "z", "at": 0.2, "keep": "below", "vectors": true},
        {"kind": "picture", "run": FAN, "field": "p", "picture": "streamlines", "seeds": 10},
        {"kind": "mesh_picture", "mesh": "meshes/hex.msh"}
    ]})
}

fn d(dir: &Path) -> String {
    dir.display().to_string()
}

fn canvas(dir: &Path) -> Mcp {
    let mut c = Mcp::start(&["--project", &d(dir), "--client", "studio", "--read-only", "--canvas"]);
    c.request("tools/list", json!({}));
    c
}

fn journal(dir: &Path) -> Vec<u8> {
    std::fs::read(dir.join(".rcfd/edits.jsonl")).unwrap_or_default()
}

fn ok(r: &Value) -> Value {
    assert_eq!(r["isError"], false, "{r}");
    r["structuredContent"].clone()
}

/// The error of a refused call: code 1003 and the key of its first error.
fn refused_at(r: &Value, key: &str, what: &str) {
    assert_eq!(r["isError"], true, "{what}: not refused: {r}");
    let e = r["structuredContent"]["error"].clone();
    eprintln!("{what}: {e}");
    assert_eq!(e["code"], 1003, "{what}: {e}");
    assert_eq!(e["data"]["errors"][0]["key"], key, "{what}: {e}");
}

/// ADR 0854 B5, B6, B7.
#[test]
fn b5_b6_b7_picture_panels_are_shown_refused_at_their_key_and_not_exported() {
    let (dir, root) = project("b5");
    let mut studio = canvas(&dir);
    let mut c = Mcp::start(&["--project", &d(&dir)]);
    // B5
    let shown = ok(&c.call("show_view", json!({"view": picture_view(), "reason": "F-984 B5"})));
    eprintln!("B5 show_view: {shown}");
    assert_eq!(shown["shown"], true);
    assert_eq!(shown["studios"], 1);
    assert_eq!(shown["panels"], 5);
    let read = ok(&studio.call("read_view", json!({})));
    assert_eq!(read["view"], picture_view(), "B5: read_view's view");
    let mut keys: Vec<&String> = read.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        ["actor", "exists", "hash", "id", "path", "reason", "shown", "view"],
        "B5: read_view's keys"
    );
    // B6: refused at their keys; nothing changes
    let file = std::fs::read(root.join(CURRENT)).unwrap();
    let before = journal(&dir);
    let mut level = picture_view();
    level["panels"][0]["level"] = json!(500);
    refused_at(
        &c.call("show_view", json!({"view": level})),
        "panels[0].level",
        "B6 level 500",
    );
    let bad = json!({"version": 1, "panels": [{"kind": "mesh_picture", "mesh": "meshes/box.msh"}]});
    refused_at(
        &c.call("show_view", json!({"view": bad})),
        "panels[0].mesh",
        "B6 box.msh",
    );
    assert_eq!(
        std::fs::read(root.join(CURRENT)).unwrap(),
        file,
        "B6: the shown view changed"
    );
    assert_eq!(journal(&dir), before, "B6: the journal changed");
    // B7 (ADR 1070, F-1006): P is exported; the refusal it asserted before is the ignored record below (`_retired`)
    let out = ok(&c.call("export_view", json!({"view": picture_view()})));
    eprintln!("B7 export_view: {out}");
    assert_eq!(out["exported"], true, "B7: P is exported");
    assert_eq!(out["panels"], 5, "B7: the panels");
    drop(c);
    drop(studio);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

/// ADR 0854 B5, B6, B7.
#[test]
#[ignore = "retired by ADR 1070 (F-1006): B7 asserted the refusal F-1006 removes"]
fn b5_b6_b7_picture_panels_are_shown_refused_at_their_key_and_not_exported_retired() {
    let (dir, root) = project("b5");
    let mut studio = canvas(&dir);
    let mut c = Mcp::start(&["--project", &d(&dir)]);
    // B5
    let shown = ok(&c.call("show_view", json!({"view": picture_view(), "reason": "F-984 B5"})));
    eprintln!("B5 show_view: {shown}");
    assert_eq!(shown["shown"], true);
    assert_eq!(shown["studios"], 1);
    assert_eq!(shown["panels"], 5);
    let read = ok(&studio.call("read_view", json!({})));
    assert_eq!(read["view"], picture_view(), "B5: read_view's view");
    let mut keys: Vec<&String> = read.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        ["actor", "exists", "hash", "id", "path", "reason", "shown", "view"],
        "B5: read_view's keys"
    );
    // B6: refused at their keys; nothing changes
    let file = std::fs::read(root.join(CURRENT)).unwrap();
    let before = journal(&dir);
    let mut level = picture_view();
    level["panels"][0]["level"] = json!(500);
    refused_at(
        &c.call("show_view", json!({"view": level})),
        "panels[0].level",
        "B6 level 500",
    );
    let bad = json!({"version": 1, "panels": [{"kind": "mesh_picture", "mesh": "meshes/box.msh"}]});
    refused_at(
        &c.call("show_view", json!({"view": bad})),
        "panels[0].mesh",
        "B6 box.msh",
    );
    assert_eq!(
        std::fs::read(root.join(CURRENT)).unwrap(),
        file,
        "B6: the shown view changed"
    );
    assert_eq!(journal(&dir), before, "B6: the journal changed");
    // B7: not exported, nothing written
    refused_at(
        &c.call("export_view", json!({"view": picture_view()})),
        "panels[0].kind",
        "B7 export_view",
    );
    assert!(
        !root.join("exports").exists() || std::fs::read_dir(root.join("exports")).unwrap().next().is_none(),
        "B7: a file was written"
    );
    assert_eq!(journal(&dir), before, "B7: the journal changed");
    drop(c);
    drop(studio);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}
