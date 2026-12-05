//! ADR 1075 (F-1006, under ADR 1070 and ADR 1040): U3 with a second run of the case. The f1006 project of ADR 1070 with
//! a second, later run of `cases/cavity-re100.toml` (a copy of r-20261028T152641-f8c2 as r-20261205T120000-f106, created
//! 2026-12-05T12:00:00Z), so the case's oldest and newest runs differ. Through an `rcfd-mcp --project` process: S, the
//! set-up guard (two runs of the case, `list_runs`); U3, each field panel of a case in the exported page is the field
//! panel of the case's newest run, byte for byte, and a case with no run draws no picture.

mod common;

use common::Mcp;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const FAN: &str = "r-20261030T223519-0489";
const OLD: &str = "r-20261028T152641-f8c2";
const NEW: &str = "r-20261205T120000-f106";
const NEW_CREATED: &str = "2026-12-05T12:00:00.000000000Z";
const RE100: &str = "cases/cavity-re100.toml";
const FAN_CASE: &str = "cases/fan01-passage-upwind.toml";
const NORUN: &str = "cases/norun.toml";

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

/// ADR 1070's f1006 project, with ADR 1075's second run of RE100.
fn project() -> PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = common::scratch("f1006-u3").join("quick-start");
    copy_dir(&repo.join("example-projects/quick-start"), &dir);
    let fan = repo.join("example-projects/axial-fan");
    std::fs::copy(fan.join(FAN_CASE), dir.join(FAN_CASE)).unwrap();
    copy_dir(&fan.join("runs").join(FAN), &dir.join("runs").join(FAN));
    std::fs::copy(
        repo.join("crates/rcfd-io/tests/data/hex_v2.2_ascii.msh"),
        dir.join("meshes/hex.msh"),
    )
    .unwrap();
    std::fs::copy(dir.join(RE100), dir.join(NORUN)).unwrap();
    // ADR 1075: the second, later run of RE100
    let new = dir.join("runs").join(NEW);
    copy_dir(&dir.join("runs").join(OLD), &new);
    for f in ["run.json", "events.jsonl", "log.txt"] {
        let t = std::fs::read_to_string(new.join(f)).unwrap();
        std::fs::write(new.join(f), t.replace(OLD, NEW)).unwrap();
    }
    let mut run: Value = serde_json::from_str(&std::fs::read_to_string(new.join("run.json")).unwrap()).unwrap();
    run["created"] = json!(NEW_CREATED);
    std::fs::write(new.join("run.json"), serde_json::to_string_pretty(&run).unwrap()).unwrap();
    Workspace::open(&dir).unwrap().root().to_path_buf()
}

fn ok(r: &Value) -> Value {
    assert_eq!(r["isError"], false, "{r}");
    r["structuredContent"].clone()
}

/// `followed_run`'s rule on `list_runs`'s reply: the run of `case` with the newest `created`, then the greatest id.
fn want(runs: &[Value], case: &str) -> String {
    let mut of: Vec<&Value> = runs.iter().filter(|r| r["case"] == json!(case)).collect();
    of.sort_by(|a, b| (a["created"].as_str(), a["id"].as_str()).cmp(&(b["created"].as_str(), b["id"].as_str())));
    of.last().unwrap()["id"].as_str().unwrap().to_string()
}

fn page(c: &mut Mcp, root: &Path, view: Value) -> String {
    let out = ok(&c.call("export_view", json!({"view": view, "reason": "F-1006 U3 (ADR 1075)"})));
    std::fs::read_to_string(root.join(out["path"].as_str().unwrap())).unwrap()
}

/// The `field` arm's glance in a page: from `<div class="xv-field"` to the end of its line, newline included.
fn field_glances(page: &str) -> Vec<String> {
    page.match_indices("<div class=\"xv-field\"")
        .map(|(at, _)| {
            let end = at + page[at..].find('\n').unwrap() + 1;
            page[at..end].to_string()
        })
        .collect()
}

/// The text of each `xv-follow` wrapper in a page, up to the end of its line.
fn follows(page: &str) -> Vec<String> {
    page.match_indices("<div class=\"xv-follow\"")
        .map(|(at, _)| {
            // a wrapper of a run ends its first line with the field glance's newline, then `</div>\n`; one of no run
            // is one line
            let line_end = at + page[at..].find('\n').unwrap() + 1;
            let close = if page[line_end..].starts_with("</div>\n") {
                line_end + 7
            } else {
                line_end
            };
            page[at..close].to_string()
        })
        .collect()
}

fn attr(s: &str, k: &str) -> Option<String> {
    let at = s.find(&format!(" {k}=\""))? + k.len() + 3;
    Some(s[at..at + s[at..].find('"')?].to_string())
}

/// S and U3 of ADR 1075.
#[test]
#[ignore = "ADR 1075 amendment 1: list_runs was asked for limit 1000, above its maximum 100 (a set-up defect)"]
fn u3_f1006_a_case_field_panel_is_the_newest_of_two_runs() {
    let root = project();
    let mut c = Mcp::start(&["--project", &root.display().to_string()]);
    let listed = ok(&c.call("list_runs", json!({"limit": 1000})));
    let runs = listed["runs"].as_array().cloned().unwrap_or_default();
    let of_re100: Vec<(String, String)> = runs
        .iter()
        .filter(|r| r["case"] == json!(RE100))
        .map(|r| {
            (
                r["id"].as_str().unwrap_or_default().to_string(),
                r["created"].to_string(),
            )
        })
        .collect();
    let (w_re, w_fan) = (want(&runs, RE100), want(&runs, FAN_CASE));
    eprintln!("S: runs of {RE100}: {of_re100:?}; want {w_re}; want of the fan case {w_fan}");
    let z = json!({"version": 1, "panels": [
        {"kind": "field", "case": RE100, "field": "p"},
        {"kind": "field", "case": FAN_CASE, "field": "p"},
        {"kind": "field", "case": NORUN, "field": "p"}
    ]});
    let w = json!({"version": 1, "panels": [
        {"kind": "field", "run": w_re, "field": "p"},
        {"kind": "field", "run": w_fan, "field": "p"}
    ]});
    let (pz, pw) = (page(&mut c, &root, z), page(&mut c, &root, w));
    drop(c);
    let _ = std::fs::remove_dir_all(root.parent().unwrap());
    let (fz, gw) = (follows(&pz), field_glances(&pw));
    for (i, f) in fz.iter().enumerate() {
        eprintln!(
            "U3 panel {i}: data-case {:?}, data-follow-run {:?}, {} bytes, svg {}",
            attr(f, "data-case"),
            attr(f, "data-follow-run"),
            f.len(),
            f.contains("<svg")
        );
    }
    // S
    assert_eq!(of_re100.len(), 2, "S: two runs of {RE100}");
    assert_ne!(of_re100[0].1, of_re100[1].1, "S: their created differ");
    assert_eq!(w_re, NEW, "S: the newest run of {RE100}");
    // U3
    assert_eq!(fz.len(), 3, "U3: three wrappers");
    assert_eq!(gw.len(), 2, "U3: two field glances of W");
    for (i, (case, run)) in [(RE100, &w_re), (FAN_CASE, &w_fan)].into_iter().enumerate() {
        assert_eq!(
            attr(&fz[i], "data-follow-run").as_deref(),
            Some(run.as_str()),
            "U3 panel {i}"
        );
        let whole = format!(
            "<div class=\"xv-follow\" data-case=\"{case}\" data-follow-run=\"{run}\">{}</div>\n",
            gw[i]
        );
        eprintln!(
            "U3 panel {i}: equal to the field arm's glance of {run} byte for byte: {}",
            fz[i] == whole
        );
        assert_eq!(fz[i], whole, "U3 panel {i}: the field arm's glance");
    }
    assert_eq!(attr(&fz[2], "data-follow-run").as_deref(), Some(""), "U3 norun");
    assert!(!fz[2].contains("<svg"), "U3 norun: no picture");
}

/// S and U3 of ADR 1075, corrected by its amendment 1 (`list_runs` limit 100).
#[test]
fn u3_f1006_a_case_field_panel_is_the_newest_of_two_runs_a1() {
    let root = project();
    let mut c = Mcp::start(&["--project", &root.display().to_string()]);
    let listed = ok(&c.call("list_runs", json!({"limit": 100})));
    let runs = listed["runs"].as_array().cloned().unwrap_or_default();
    let of_re100: Vec<(String, String)> = runs
        .iter()
        .filter(|r| r["case"] == json!(RE100))
        .map(|r| {
            (
                r["id"].as_str().unwrap_or_default().to_string(),
                r["created"].to_string(),
            )
        })
        .collect();
    let (w_re, w_fan) = (want(&runs, RE100), want(&runs, FAN_CASE));
    eprintln!("S: runs of {RE100}: {of_re100:?}; want {w_re}; want of the fan case {w_fan}");
    let z = json!({"version": 1, "panels": [
        {"kind": "field", "case": RE100, "field": "p"},
        {"kind": "field", "case": FAN_CASE, "field": "p"},
        {"kind": "field", "case": NORUN, "field": "p"}
    ]});
    let w = json!({"version": 1, "panels": [
        {"kind": "field", "run": w_re, "field": "p"},
        {"kind": "field", "run": w_fan, "field": "p"}
    ]});
    let (pz, pw) = (page(&mut c, &root, z), page(&mut c, &root, w));
    drop(c);
    let _ = std::fs::remove_dir_all(root.parent().unwrap());
    let (fz, gw) = (follows(&pz), field_glances(&pw));
    for (i, f) in fz.iter().enumerate() {
        eprintln!(
            "U3 panel {i}: data-case {:?}, data-follow-run {:?}, {} bytes, svg {}",
            attr(f, "data-case"),
            attr(f, "data-follow-run"),
            f.len(),
            f.contains("<svg")
        );
    }
    // S
    assert_eq!(of_re100.len(), 2, "S: two runs of {RE100}");
    assert_ne!(of_re100[0].1, of_re100[1].1, "S: their created differ");
    assert_eq!(w_re, NEW, "S: the newest run of {RE100}");
    // U3
    assert_eq!(fz.len(), 3, "U3: three wrappers");
    assert_eq!(gw.len(), 2, "U3: two field glances of W");
    for (i, (case, run)) in [(RE100, &w_re), (FAN_CASE, &w_fan)].into_iter().enumerate() {
        assert_eq!(
            attr(&fz[i], "data-follow-run").as_deref(),
            Some(run.as_str()),
            "U3 panel {i}"
        );
        let whole = format!(
            "<div class=\"xv-follow\" data-case=\"{case}\" data-follow-run=\"{run}\">{}</div>\n",
            gw[i]
        );
        eprintln!(
            "U3 panel {i}: equal to the field arm's glance of {run} byte for byte: {}",
            fz[i] == whole
        );
        assert_eq!(fz[i], whole, "U3 panel {i}: the field arm's glance");
    }
    assert_eq!(attr(&fz[2], "data-follow-run").as_deref(), Some(""), "U3 norun");
    assert!(!fz[2].contains("<svg"), "U3 norun: no picture");
}
