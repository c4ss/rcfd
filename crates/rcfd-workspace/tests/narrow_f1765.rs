//! F-1765 (ADR 1821), row N10: a ledge that is narrow for the cells is named in the replies of `build_mesh` and `inspect_mesh`,
//! and the replies for a plain block have no new key.

use rcfd_project::Project;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::PathBuf;

fn setup() -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-f1765-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, "narrow", "test").unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
}

/// A profile in x and y that is seen whole from its first corner, drawn from z = 0 to 1, as STL with the solids `ends` and
/// `sides`.
fn stl(p: &[[f64; 2]]) -> String {
    let n = p.len();
    let at = |i: usize, z: usize| [p[i % n][0], p[i % n][1], z as f64];
    let mut ends = Vec::new();
    for i in 1..n - 1 {
        ends.push([at(0, 0), at(i + 1, 0), at(i, 0)]);
        ends.push([at(0, 1), at(i, 1), at(i + 1, 1)]);
    }
    let mut sides = Vec::new();
    for i in 0..n {
        sides.push([at(i, 0), at(i + 1, 0), at(i + 1, 1)]);
        sides.push([at(i, 0), at(i + 1, 1), at(i, 1)]);
    }
    let mut out = String::new();
    for (name, tris) in [("ends", ends), ("sides", sides)] {
        writeln!(out, "solid {name}").unwrap();
        for t in tris {
            writeln!(out, "facet normal 0 0 0\nouter loop").unwrap();
            for [x, y, z] in t {
                writeln!(out, "vertex {x} {y} {z}").unwrap();
            }
            writeln!(out, "endloop\nendfacet").unwrap();
        }
        writeln!(out, "endsolid {name}").unwrap();
    }
    out
}

fn is_the_ledge(n: &Value, what: &str) {
    let p = &n["places"][0];
    assert_eq!(p["kind"], "ledge", "{what}: {n}");
    assert!((p["width"].as_f64().unwrap() - 0.05).abs() < 1e-9, "{what}: {n}");
    assert!((p["length"].as_f64().unwrap() - 1.0).abs() < 1e-9, "{what}: {n}");
    assert_eq!(p["groups"], json!(["sides"]), "{what}: {n}");
}

#[test]
fn n10_the_replies_name_the_ledge() {
    let (root, ws) = setup();
    // seen from the corner at the origin the step's profile is whole
    let step = [[0.0, 0.0], [2.0, 0.0], [2.0, 0.5], [1.95, 0.5], [1.95, 1.0], [0.0, 1.0]];
    let block = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]];
    for (name, profile) in [("step", &step[..]), ("block", &block[..])] {
        std::fs::write(root.join(format!("{name}.stl")), stl(profile)).unwrap();
        let params = json!({"file": format!("{name}.stl"), "unit": "m", "size": 0.5});
        let built = ws
            .build_mesh(&json!({"name": name, "family": "surface", "params": params}))
            .unwrap();
        let seen = ws
            .inspect_mesh(&json!({"path": format!("meshes/{name}.rcfdmesh")}))
            .unwrap();
        println!("{name}: {}\n{}", built["surface"]["narrow"], seen["narrow"]);
        if name == "step" {
            is_the_ledge(&built["surface"]["narrow"], "build_mesh");
            is_the_ledge(&seen["narrow"], "inspect_mesh");
        } else {
            assert!(built["surface"].get("narrow").is_none(), "{built}");
            assert!(seen.get("narrow").is_none(), "{seen}");
        }
    }
    let _ = std::fs::remove_dir_all(&root);
}
