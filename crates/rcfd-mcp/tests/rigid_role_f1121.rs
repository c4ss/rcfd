//! F-1121 (ADR 1284 D7, D8): the role `rigid` of an element set that `rigid_sets.<name>.element_set` names, in the replies of
//! `validate_case` and `inspect_mesh` (P1), and its conflict with `mesh.excluded_sets` (P2). The case texts are assembled here,
//! so no sweep over case files reads them.

mod common;

use common::*;
use rcfd_mcp::policy::Policy;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Two hexahedra along x on the unit square, volumes `core` and `tip`, surfaces `root` (x = 0) and `end` (x = 2).
fn two_hexes() -> String {
    let mut s = String::from(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n4\n2 1 \"root\"\n2 2 \"end\"\n3 3 \"core\"\n3 4 \"tip\"\n\
         $EndPhysicalNames\n$Nodes\n12\n",
    );
    for i in 0..3 {
        for (j, (y, z)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
            s += &format!("{} {i} {y} {z}\n", 4 * i + j + 1);
        }
    }
    s + "$EndNodes\n$Elements\n4\n1 3 2 1 1 1 2 3 4\n2 3 2 2 2 9 10 11 12\n\
         3 5 2 3 3 1 2 3 4 5 6 7 8\n4 5 2 4 4 5 6 7 8 9 10 11 12\n$EndElements\n"
}

const EXCLUDED: &str = "excluded_sets = [\"tip\"]\n";

fn text(key: &str, tables: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"../meshes/t.msh\"\n{key}\n[materials.m]\nyoungs_modulus = 2.0e11\n\
         poisson_ratio = 0.3\ndensity = 7800.0\n\n[constraints.held]\nset = \"root\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n{tables}"
    )
}

fn with_case(name: &str, text: &str) -> PathBuf {
    let dir = project(name);
    for d in ["meshes", "cases"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    std::fs::write(dir.join("meshes/t.msh"), two_hexes()).unwrap();
    std::fs::write(dir.join("cases/c.toml"), text).unwrap();
    dir
}

type Roles = BTreeMap<(String, String), String>;

/// (the reply of `validate_case`, its roles, the regions of `inspect_mesh`, their roles)
fn replies(name: &str, text: &str) -> (Value, Roles, Vec<Value>, Roles) {
    let dir = with_case(name, text);
    let s = server(&dir, Policy::default());
    let v = ok(&call(&s, "validate_case", json!({"case": "cases/c.toml"})));
    let m = ok(&call(&s, "inspect_mesh", json!({"case": "cases/c.toml"})));
    let word = |v: &Value| v.as_str().unwrap_or("none").to_string();
    let nodes = v["setup_graph"]["nodes"].as_array().expect("nodes").iter();
    let graph = nodes
        .filter(|n| n["type"] == "region" && n["state"] == "mesh")
        .map(|n| ((word(&n["kind"]), word(&n["name"])), word(&n["roles"]["solid"])))
        .collect();
    let regions = m["regions"].as_array().expect("regions").clone();
    let listed = regions
        .iter()
        .map(|r| ((word(&r["entity"]), word(&r["name"])), word(&r["roles"]["solid"])))
        .collect();
    (v, graph, regions, listed)
}

fn codes<'a>(v: &'a Value, code: &str) -> Vec<&'a Value> {
    let all = v["diagnostics"].as_array().expect("diagnostics").iter();
    all.filter(|d| d["code"] == code).collect()
}

const RIGID: &str = "[rigid_sets.r]\nelement_set = \"tip\"\n";

#[test]
fn p1_the_role_of_a_rigid_element_set() {
    let tip = ("element_set".to_string(), "tip".to_string());
    for (name, tables, want) in [("key", RIGID, "rigid"), ("no-key", "", "deformable")] {
        let (v, graph, _, listed) = replies(&format!("f1121-p1-{name}"), &text("", tables));
        println!("P1 {name}: {graph:?}");
        assert_eq!(graph, listed, "{name}: the two replies");
        assert!(graph.contains_key(&tip) && graph.len() >= 6, "{name}: {graph:?}");
        for (region, role) in &graph {
            let expected = if *region == tip { want } else { "deformable" };
            assert_eq!(role, expected, "{name}: {region:?}");
        }
        assert!(codes(&v, "VC260").is_empty() && codes(&v, "VS110").is_empty(), "{v}");
    }
}

#[test]
fn p2_rigid_and_excluded_are_two_roles() {
    let t = text(EXCLUDED, RIGID);
    let (v, graph, regions, listed) = replies("f1121-p2", &t);
    println!("P2: {graph:?}");
    assert_eq!(graph, listed);
    let line = t.lines().position(|l| l == "element_set = \"tip\"").map(|i| i + 1);
    let paths = json!(["rigid_sets.r.element_set", "mesh.excluded_sets"]);
    let found = codes(&v, "VC260");
    println!("P2 VC260: {found:?}");
    assert_eq!(found.len(), 1);
    assert_eq!((&found[0]["region"], &found[0]["paths"]), (&json!("tip"), &paths));
    assert_eq!(found[0]["roles"], json!(["rigid", "excluded"]));
    assert_eq!(found[0]["line"], json!(line));
    let with_error: Vec<&Value> = regions.iter().filter(|r| r.get("role_error").is_some()).collect();
    assert_eq!(with_error.len(), 1);
    assert_eq!(
        (&with_error[0]["name"], &with_error[0]["role_error"]["paths"]),
        (&json!("tip"), &paths)
    );
    let refused = codes(&v, "VS110");
    println!("P2 VS110: {refused:?}");
    assert_eq!(refused.len(), 1);
    assert_eq!(
        (&refused[0]["path"], &refused[0]["line"]),
        (&json!("rigid_sets.r.element_set"), &json!(line))
    );
    assert_eq!(v["ok"], false);
}
