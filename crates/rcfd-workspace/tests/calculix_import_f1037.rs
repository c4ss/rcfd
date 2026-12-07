//! ADR 0954, F-1037: `import_mesh` and `inspect_mesh` read a CalculiX input deck and list its element sets, surfaces and
//! node sets.
//!
//! Row W1 of the registration. The decks are those of `crates/rcfd-io/tests/data` written by `gen_calculix_samples.py`
//! (ADR 0954 D9). The test prints its numbers and `met` or `MISSED` per part before its one assertion.

use rcfd_workspace::project::Project;
use rcfd_workspace::{Answer, RpcError, Workspace};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn sample(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../rcfd-io/tests/data")
        .join(name)
}

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn project(name: &str) -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-ws-f1037-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, name, "test").unwrap();
    let ws = Workspace::open(&dir).unwrap();
    let root = ws.root().to_path_buf();
    for f in ["calculix_cantilever_hex8.inp", "calculix_c3d10.inp"] {
        let to = root.join("incoming").join(f);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(sample(f), to).unwrap();
    }
    (root, ws)
}

fn call(ws: &Workspace, name: &str, args: Value) -> Result<Value, RpcError> {
    match ws.call(name, &args).expect("a workspace command")? {
        Answer::Value(v) => Ok(v),
        other => panic!("{name}: not a value: {other:?}"),
    }
}

/// The regions of `inspect_mesh` for a project path, all pages.
fn regions(ws: &Workspace, path: &str) -> (Value, Vec<Value>) {
    let v = ws
        .inspect_mesh(&json!({"path": path, "limit": 500}))
        .unwrap_or_else(|e| panic!("inspect_mesh {path}: {}", e.message));
    let list = v["regions"].as_array().cloned().unwrap_or_default();
    (v, list)
}

fn find<'a>(list: &'a [Value], entity: &str, name: &str) -> Option<&'a Value> {
    list.iter().find(|r| r["entity"] == entity && r["name"] == name)
}

#[test]
fn w1_import_and_inspect_list_inp_regions() {
    let (root, ws) = project("w1");
    let mut ok = true;

    // import_mesh of the deck
    let v = call(
        &ws,
        "import_mesh",
        json!({"path": "incoming/calculix_cantilever_hex8.inp"}),
    )
    .unwrap_or_else(|e| panic!("import_mesh: {}", e.message));
    let names = |key: &str| -> Vec<String> {
        v[key]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|p| p["name"].as_str().unwrap_or_default().to_string())
                    .collect()
            })
            .unwrap_or_default()
    };
    let (patches, zones) = (names("patches"), names("zones"));
    let notes = v["notes"].to_string();
    let met = v["path"] == "meshes/calculix_cantilever_hex8.inp"
        && v["format"] == "calculix"
        && v["cells"] == 80
        && zones == ["solid"]
        && patches == ["xmin", "xmax", "defaultFaces"]
        && notes.contains("*MATERIAL")
        && root.join("meshes/calculix_cantilever_hex8.inp").is_file();
    ok &= met;
    println!(
        "W1 import_mesh: path {}, format {}, cells {}, zones {zones:?}, patches {patches:?}, notes {notes}: {}",
        v["path"],
        v["format"],
        v["cells"],
        row(met)
    );

    // inspect_mesh of it
    let (whole, list) = regions(&ws, "meshes/calculix_cantilever_hex8.inp");
    let nodes = |n: &str| find(&list, "node_set", n).map(|r| r["counts"]["nodes"].clone());
    let met = whole["source"]["format"] == "calculix"
        && find(&list, "cell_zone", "solid").is_some()
        && find(&list, "patch", "xmin").is_some()
        && find(&list, "patch", "xmax").is_some()
        && nodes("Nall") == Some(json!(189))
        && nodes("root_n0") == Some(json!(1))
        && nodes("root_n1") == Some(json!(1))
        && whole["node_sets_note"] == "node sets are listed as regions of entity node_set";
    ok &= met;
    let summary: Vec<String> = list
        .iter()
        .map(|r| format!("{} {} (tag {})", r["entity"], r["name"], r["tag"]))
        .collect();
    println!(
        "W1 inspect_mesh: format {}, regions {summary:?}, node_sets_note {}: {}",
        whole["source"]["format"],
        whole["node_sets_note"],
        row(met)
    );

    // a C3D10 deck is refused and nothing is written
    let r = call(&ws, "import_mesh", json!({"path": "incoming/calculix_c3d10.inp"}));
    let msg = r
        .as_ref()
        .err()
        .map(|e| e.message.clone())
        .unwrap_or_else(|| "imported".into());
    let after = root.join("meshes/calculix_c3d10.inp").exists();
    let met = msg.contains("C3D10") && msg != "imported" && !after;
    ok &= met;
    println!("W1 calculix_c3d10.inp: \"{msg}\", written {after}: {}", row(met));

    let _ = std::fs::remove_dir_all(&root);
    assert!(ok, "W1 missed");
}
