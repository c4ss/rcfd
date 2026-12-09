//! ADR 0951, F-1036: `import_mesh` and `inspect_mesh` read an Exodus II file and list its blocks, side sets and node sets.
//!
//! Row W1 of the registration. The samples are those of `crates/rcfd-io/tests/data` written by `gen_exodus_samples.py`
//! (ADR 0951 D9). The test prints its numbers and `met` or `MISSED` per part before its one assertion.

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
    let dir = std::env::temp_dir().join(format!("rcfd-ws-f1036-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, name, "test").unwrap();
    let ws = Workspace::open(&dir).unwrap();
    let root = ws.root().to_path_buf();
    for f in [
        "exodus_cantilever_hex8.exo",
        "exodus_cantilever_hex8.msh",
        "exodus_netcdf4_signature.exo",
    ] {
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
fn w1_import_and_inspect_list_exodus_regions() {
    let (root, ws) = project("w1");
    let mut ok = true;

    // import_mesh of the Exodus file
    let v = call(
        &ws,
        "import_mesh",
        json!({"path": "incoming/exodus_cantilever_hex8.exo"}),
    )
    .unwrap_or_else(|e| panic!("import_mesh: {}", e.message));
    let patches: Vec<String> = v["patches"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|p| p["name"].as_str().unwrap_or_default().to_string())
                .collect()
        })
        .unwrap_or_default();
    let zones: Vec<String> = v["zones"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|p| p["name"].as_str().unwrap_or_default().to_string())
                .collect()
        })
        .unwrap_or_default();
    let met = v["path"] == "meshes/exodus_cantilever_hex8.exo"
        && v["format"] == "exodus"
        && v["cells"] == 80
        && zones == ["solid"]
        && patches == ["xmin", "xmax", "defaultFaces"]
        && root.join("meshes/exodus_cantilever_hex8.exo").is_file();
    ok &= met;
    println!(
        "W1 import_mesh: path {}, format {}, cells {}, zones {zones:?}, patches {patches:?}: {}",
        v["path"],
        v["format"],
        v["cells"],
        row(met)
    );

    // inspect_mesh of it
    let (whole, list) = regions(&ws, "meshes/exodus_cantilever_hex8.exo");
    let tag = |e: &str, n: &str| find(&list, e, n).map(|r| (r["tag"].clone(), r["tag_source"].clone()));
    let nodes = |n: &str| find(&list, "node_set", n).map(|r| r["counts"]["nodes"].clone());
    let src = json!("exodus_id");
    let met = whole["source"]["format"] == "exodus"
        && tag("cell_zone", "solid") == Some((json!(1), src.clone()))
        && tag("patch", "xmin") == Some((json!(1), src.clone()))
        && tag("patch", "xmax") == Some((json!(2), src.clone()))
        && tag("node_set", "root_n0") == Some((json!(1), src.clone()))
        && tag("node_set", "root_n1") == Some((json!(2), src.clone()))
        && nodes("root_n0") == Some(json!(1))
        && nodes("root_n1") == Some(json!(1))
        && whole["node_sets_note"] == "node sets are listed as regions of entity node_set";
    ok &= met;
    let summary: Vec<String> = list
        .iter()
        .map(|r| format!("{} {} (tag {}, {})", r["entity"], r["name"], r["tag"], r["tag_source"]))
        .collect();
    println!(
        "W1 inspect_mesh: format {}, regions {summary:?}, node_sets_note {}: {}",
        whole["source"]["format"],
        whole["node_sets_note"],
        row(met)
    );

    // the Gmsh twin: no node set regions, the old note
    call(
        &ws,
        "import_mesh",
        json!({"path": "incoming/exodus_cantilever_hex8.msh"}),
    )
    .unwrap_or_else(|e| panic!("import_mesh twin: {}", e.message));
    let (whole, list) = regions(&ws, "meshes/exodus_cantilever_hex8.msh");
    let n_sets = list.iter().filter(|r| r["entity"] == "node_set").count();
    let note = whole["node_sets_note"].as_str().unwrap_or_default().to_string();
    let met = n_sets == 0 && note.starts_with("the mesh carries no node sets") && whole["source"]["format"] == "gmsh";
    ok &= met;
    println!(
        "W1 the Gmsh twin: format {}, {n_sets} node set regions, note \"{note}\": {}",
        whole["source"]["format"],
        row(met)
    );

    // a netCDF-4 (HDF5) file is refused and nothing is written
    let before = root.join("meshes/exodus_netcdf4_signature.exo").exists();
    let r = call(
        &ws,
        "import_mesh",
        json!({"path": "incoming/exodus_netcdf4_signature.exo"}),
    );
    let msg = r
        .as_ref()
        .err()
        .map(|e| e.message.clone())
        .unwrap_or_else(|| "imported".into());
    let after = root.join("meshes/exodus_netcdf4_signature.exo").exists();
    let met = msg.contains("ADR 0048 D7") && !before && !after;
    ok &= met;
    println!("W1 netCDF-4 signature: \"{msg}\", written {after}: {}", row(met));

    let _ = std::fs::remove_dir_all(&root);
    assert!(ok, "W1 missed");
}
