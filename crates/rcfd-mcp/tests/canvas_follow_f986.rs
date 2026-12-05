//! ADR 0859 (F-986): plot and field panels that name a case, through the `rcfd-mcp` binary. B8: the follow view F (a
//! field and a plot panel of `cases/cavity-re100.toml`, a field and a plot panel of its run), shown from a client to an
//! `rcfd-mcp --project --canvas` process (the Studio's reading server), is the canvas's `read_view` view, with F-976's
//! reply keys and nothing more. B9: a field the case does not store, a snapshot on a field panel of a case, and a plot
//! panel with both a run and a case are refused at their keys, and the shown view and the journal are unchanged. B10:
//! `export_view` of F is refused at `panels[0].case` and writes nothing; a plot panel of the case is exported as the plot
//! of its newest run.

mod common;

use common::Mcp;
use rcfd_workspace::view::CURRENT;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const RE100: &str = "cases/cavity-re100.toml";
const FIXED: &str = "r-20261028T152641-f8c2";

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

/// The test project of ADR 0859: a copy of example-projects/quick-start.
fn project(tag: &str) -> (PathBuf, PathBuf) {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = common::scratch(&format!("f986-{tag}")).join("quick-start");
    copy_dir(&repo.join("example-projects/quick-start"), &dir);
    let root = Workspace::open(&dir).unwrap().root().to_path_buf();
    (dir, root)
}

/// The follow view F of the registration.
fn follow_view() -> Value {
    json!({"version": 1, "layout": {"columns": 2}, "panels": [
        {"kind": "field", "case": RE100, "field": "p"},
        {"kind": "plot", "case": RE100},
        {"kind": "field", "run": FIXED, "field": "p"},
        {"kind": "plot", "run": FIXED}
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

fn exports(root: &Path) -> usize {
    std::fs::read_dir(root.join("exports")).map(|r| r.count()).unwrap_or(0)
}

/// ADR 0859 B8, B9, B10.
#[test]
fn b8_b9_b10_follow_panels_are_shown_refused_at_their_key_and_exported_as_registered() {
    let (dir, root) = project("b8");
    let mut studio = canvas(&dir);
    let mut c = Mcp::start(&["--project", &d(&dir)]);
    // B8
    let shown = ok(&c.call("show_view", json!({"view": follow_view(), "reason": "F-986 B8"})));
    eprintln!("B8 show_view: {shown}");
    assert_eq!(shown["shown"], true);
    assert_eq!(shown["studios"], 1);
    assert_eq!(shown["panels"], 4);
    let read = ok(&studio.call("read_view", json!({})));
    assert_eq!(read["view"], follow_view(), "B8: read_view's view");
    let mut keys: Vec<&String> = read.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        ["actor", "exists", "hash", "id", "path", "reason", "shown", "view"],
        "B8: read_view's keys"
    );
    // B9: refused at their keys; nothing changes
    let file = std::fs::read(root.join(CURRENT)).unwrap();
    let before = journal(&dir);
    let one = |p: Value| json!({"view": {"version": 1, "panels": [p]}});
    refused_at(
        &c.call(
            "show_view",
            one(json!({"kind": "field", "case": RE100, "field": "vorticity"})),
        ),
        "panels[0].field",
        "B9 vorticity",
    );
    refused_at(
        &c.call(
            "show_view",
            one(json!({"kind": "field", "case": RE100, "field": "p", "snapshot": 0})),
        ),
        "panels[0].snapshot",
        "B9 snapshot 0",
    );
    refused_at(
        &c.call("show_view", one(json!({"kind": "plot", "case": RE100, "run": FIXED}))),
        "panels[0].case",
        "B9 plot with run and case",
    );
    assert_eq!(
        std::fs::read(root.join(CURRENT)).unwrap(),
        file,
        "B9: the shown view changed"
    );
    assert_eq!(journal(&dir), before, "B9: the journal changed");
    // B10 (ADR 1070, F-1006): F is exported (the refusal it asserted before is the ignored record below, `_retired`); a
    // plot of the case is exported as the plot of its newest run
    let out_f = ok(&c.call("export_view", json!({"view": follow_view()})));
    eprintln!("B10 export_view of F: {out_f}");
    assert_eq!(out_f["exported"], true, "B10: F is exported");
    let plots = json!({"version": 1, "panels": [{"kind": "plot", "case": RE100}, {"kind": "plot", "run": FIXED}]});
    let out = ok(&c.call("export_view", json!({"view": plots})));
    eprintln!("B10 export_view of the plots: {out}");
    assert_eq!(out["exported"], true);
    let page = std::fs::read_to_string(root.join(out["path"].as_str().unwrap())).unwrap();
    let glance = format!("<div class=\"xv-series\" data-run=\"{FIXED}\"");
    assert_eq!(page.matches(&glance).count(), 2, "B10: the plot glances of {FIXED}");
    drop(c);
    drop(studio);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

/// ADR 0859 B8, B9, B10.
#[test]
#[ignore = "retired by ADR 1070 (F-1006): B10 asserted the refusal F-1006 removes"]
fn b8_b9_b10_follow_panels_are_shown_refused_at_their_key_and_exported_as_registered_retired() {
    let (dir, root) = project("b8");
    let mut studio = canvas(&dir);
    let mut c = Mcp::start(&["--project", &d(&dir)]);
    // B8
    let shown = ok(&c.call("show_view", json!({"view": follow_view(), "reason": "F-986 B8"})));
    eprintln!("B8 show_view: {shown}");
    assert_eq!(shown["shown"], true);
    assert_eq!(shown["studios"], 1);
    assert_eq!(shown["panels"], 4);
    let read = ok(&studio.call("read_view", json!({})));
    assert_eq!(read["view"], follow_view(), "B8: read_view's view");
    let mut keys: Vec<&String> = read.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        ["actor", "exists", "hash", "id", "path", "reason", "shown", "view"],
        "B8: read_view's keys"
    );
    // B9: refused at their keys; nothing changes
    let file = std::fs::read(root.join(CURRENT)).unwrap();
    let before = journal(&dir);
    let one = |p: Value| json!({"view": {"version": 1, "panels": [p]}});
    refused_at(
        &c.call(
            "show_view",
            one(json!({"kind": "field", "case": RE100, "field": "vorticity"})),
        ),
        "panels[0].field",
        "B9 vorticity",
    );
    refused_at(
        &c.call(
            "show_view",
            one(json!({"kind": "field", "case": RE100, "field": "p", "snapshot": 0})),
        ),
        "panels[0].snapshot",
        "B9 snapshot 0",
    );
    refused_at(
        &c.call("show_view", one(json!({"kind": "plot", "case": RE100, "run": FIXED}))),
        "panels[0].case",
        "B9 plot with run and case",
    );
    assert_eq!(
        std::fs::read(root.join(CURRENT)).unwrap(),
        file,
        "B9: the shown view changed"
    );
    assert_eq!(journal(&dir), before, "B9: the journal changed");
    // B10: F is not exported, nothing written; a plot of the case is exported as the plot of its newest run
    refused_at(
        &c.call("export_view", json!({"view": follow_view()})),
        "panels[0].case",
        "B10 export_view of F",
    );
    assert_eq!(exports(&root), 0, "B10: a file was written");
    assert_eq!(journal(&dir), before, "B10: the journal changed");
    let plots = json!({"version": 1, "panels": [{"kind": "plot", "case": RE100}, {"kind": "plot", "run": FIXED}]});
    let out = ok(&c.call("export_view", json!({"view": plots})));
    eprintln!("B10 export_view of the plots: {out}");
    assert_eq!(out["exported"], true);
    let page = std::fs::read_to_string(root.join(out["path"].as_str().unwrap())).unwrap();
    let glance = format!("<div class=\"xv-series\" data-run=\"{FIXED}\"");
    assert_eq!(page.matches(&glance).count(), 2, "B10: the plot glances of {FIXED}");
    drop(c);
    drop(studio);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}
