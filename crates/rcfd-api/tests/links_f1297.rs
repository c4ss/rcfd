//! ADR 1374 (F-1297). L1: `rcfd_project::paths::parent` against the system. U1: the check of an analysis set-up judges its case's mesh
//! file where the system opens it.

#[path = "links_f1297/mod.rs"]
mod links;

use links::base::{flow, report};
use links::Links;
use rcfd_api::analysis_setup::{self, Input};
use rcfd_project::paths::{parent, resolve_in};
use std::path::{Path, PathBuf};

fn new(tag: &str) -> Links {
    Links::new(Path::new(env!("CARGO_TARGET_TMPDIR")), tag)
}

#[test]
fn l1_the_parent_is_the_folder_the_system_takes() {
    let l = new("l1");
    let root = l.f.root();
    let at = |s: &str| s.split('/').fold(root.clone(), |p, x| p.join(x));
    let mut rows = Vec::new();
    for name in [
        "cases",
        "cases/far",
        "cases/near",
        "cases/near/far",
        "back",
        "meshes/far",
        "meshes/sub",
        "cases/gone",
        "cases/lk",
    ] {
        let p = at(name);
        // as text: `Path::join` keeps the `..`
        let system = p.join("..").canonicalize().ok();
        let got = parent(&p);
        let real = got.as_ref().and_then(|g| g.canonicalize().ok());
        let ok = real == system;
        rows.push((format!("{name}: {}", l.f.plain(&serde_json::json!(got))), ok));
    }
    // a name that is not there, and what has no name to take away
    let some = |s: &str| Some(PathBuf::from(s));
    for (given, want) in [
        ("none/there", some("none")),
        ("none", some("")),
        ("", None),
        ("..", None),
        ("a/..", None),
        ("/", some("/")),
        ("/a", some("/")),
    ] {
        let got = parent(Path::new(given));
        rows.push((format!("{given:?}: {got:?}"), got == want));
    }
    if cfg!(windows) {
        for (given, want) in [("E:", None), ("E:a", some("E:")), ("E:/", some("E:/"))] {
            let got = parent(Path::new(given));
            rows.push((format!("{given:?}: {got:?}"), got == want));
        }
    }
    report("L1", &rows);
}

#[test]
fn u1_a_set_up_checks_the_mesh_the_system_opens() {
    let l = new("u1");
    let root = l.f.root();
    let setup = "meshes = [\"m.msh\"]\n\n[analysis]\nmode = \"cfd\"\n\n[flow]\ncase = \"k.toml\"\n";
    let mut rows = Vec::new();
    let mesh = root.join("meshes/m.msh").canonicalize().unwrap();
    for (id, p) in l.seeds() {
        l.f.put("a/b/proj/cases/k.toml", &flow(&format!("{p}m.msh"), ""));
        let confine = |key: &str, rel: &str| resolve_in(&root, rel).map(|_| ()).map_err(|e| format!("{key}: {e}"));
        let r = analysis_setup::check(&Input {
            text: setup,
            file: "cases/k.setup.toml",
            root: &root,
            confine: &confine,
        });
        let want = l.cases().join(format!("{p}m.msh")).canonicalize().ok().as_ref() == Some(&mesh);
        let said = format!("{:?}", r.diagnostics);
        rows.push((
            format!(
                "{id}, the system opens {}: ok {}, {}",
                l.says(&p),
                r.ok(),
                l.f.plain(&serde_json::json!(r.diagnostics))
            ),
            r.ok() == want && !said.contains("leaked"),
        ));
    }
    report("U1", &rows);
}
