//! F-1117 (ADR 1325): the role of a cell zone that `[mesh.exclude]` removes, in the replies of `validate_case` and
//! `inspect_mesh` (P1), and no such role where nothing is excluded (P2).

mod common;

use common::*;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::gen::{box_mesh, Grading};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const ZONES: [&str; 3] = ["left", "core", "rest"];
const N: [usize; 3] = [6, 4, 4];

/// The zone of a cell: `left` the first two layers in x, `core` the inner block of the others, `rest` what is left.
fn zone_of(c: usize) -> usize {
    let (i, j, k) = (c % N[0], c / N[0] % N[1], c / (N[0] * N[1]));
    match i {
        0 | 1 => 0,
        3 | 4 if (1..3).contains(&j) && (1..3).contains(&k) => 1,
        _ => 2,
    }
}

/// A project with one mesh and the four cases of ADR 1325.
fn cases(tag: &str) -> McpServer {
    let dir = scratch(tag).join("proj");
    rcfd_project::Project::create(&dir, tag, "test").unwrap();
    let mut m = box_mesh(N, [0.6, 0.4, 0.4], [Grading::Uniform; 3]).unwrap();
    for (z, name) in ZONES.into_iter().enumerate() {
        let ids = (0..m.n_cells()).filter(|&c| zone_of(c) == z).collect();
        m.add_cell_zone(name, ids).unwrap();
    }
    std::fs::create_dir_all(dir.join("meshes")).unwrap();
    let native = NativeMesh {
        mesh: Some(m),
        ..Default::default()
    };
    write_file(dir.join("meshes/z.rcfdmesh"), &native).unwrap();
    let solid = "frozen_flow = true\n\n[energy]\nenabled = true\n\n[solids.s]\nzone = \"cell_zone\"\ncell_zone = \"left\"\nconductivity = 1.0\ndensity = 1.0\nspecific_heat = 1.0\n";
    for (name, exclude, tables) in [
        ("core", "\n[mesh.exclude]\nzones = [\"core\"]\n", ""),
        ("core_and_solid", "\n[mesh.exclude]\nzones = [\"core\"]\n", solid),
        ("no_table", "", ""),
        ("empty_list", "\n[mesh.exclude]\nzones = []\n", ""),
    ] {
        let cut = if exclude.contains("core") { "core" } else { "" };
        let walls: String = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax", cut]
            .iter()
            .filter(|w| !w.is_empty())
            .map(|w| format!("\n[boundaries.{w}]\nvelocity = \"fixed\"\n"))
            .collect();
        let text = format!(
            "[mesh]\nsource = \"file\"\nfile = \"../meshes/z.rcfdmesh\"\n{exclude}\n[physics]\nnu = 0.1\n{walls}\n[solver]\nalgorithm = \"simple\"\n{tables}"
        );
        std::fs::write(dir.join(format!("cases/{name}.toml")), text).unwrap();
    }
    server(&dir, Policy::default())
}

/// The regions of the graph of `validate_case`, and its diagnostics.
fn validate(s: &McpServer, case: &str) -> (Vec<Value>, Vec<Value>) {
    let v = ok(&call(
        s,
        "validate_case",
        json!({"case": format!("cases/{case}.toml"), "limit": 1}),
    ));
    let nodes = v["setup_graph"]["nodes"].as_array().unwrap().iter();
    let regions = nodes.filter(|n| n["type"] == "region").cloned().collect();
    (regions, v["diagnostics"].as_array().unwrap().clone())
}

fn inspect(s: &McpServer, case: &str) -> Vec<Value> {
    let v = ok(&call(s, "inspect_mesh", json!({"case": format!("cases/{case}.toml")})));
    assert!(v["next_offset"].is_null());
    v["regions"].as_array().unwrap().clone()
}

/// The role in the flow of every cell zone; `kind` is the key that holds the kind of a region in the reply.
fn roles(regions: &[Value], kind: &str) -> BTreeMap<String, Value> {
    let zones = regions.iter().filter(|r| r[kind] == "cell_zone");
    let out: Vec<(String, Value)> = zones
        .map(|r| (r["name"].as_str().unwrap().to_string(), r["roles"].clone()))
        .collect();
    let map: BTreeMap<String, Value> = out.iter().cloned().collect();
    assert_eq!(map.len(), out.len(), "a zone twice: {out:?}");
    map
}

/// The roles of `left`, `core` and `rest`.
fn expected(of: [&str; 3]) -> BTreeMap<String, Value> {
    let role = |(z, r): (&str, &str)| (z.to_string(), json!({ "flow": r }));
    ZONES.into_iter().zip(of).map(role).collect()
}

#[test]
fn p1_an_excluded_zone_has_its_role_in_both_replies() {
    let s = cases("f1117-excluded-p1");
    for (case, want) in [
        ("core", expected(["fluid", "excluded", "fluid"])),
        ("core_and_solid", expected(["solid", "excluded", "fluid"])),
    ] {
        let (graph, diagnostics) = validate(&s, case);
        let (v, i) = (roles(&graph, "kind"), roles(&inspect(&s, case), "entity"));
        println!("P1 {case}: validate_case {v:?}; inspect_mesh {i:?}");
        assert_eq!(v, want, "{case}: validate_case");
        assert_eq!(i, want, "{case}: inspect_mesh");
        assert!(diagnostics.iter().all(|d| d["code"] != "VC260"), "{diagnostics:?}");
    }
}

#[test]
fn p2_no_zone_has_the_role_where_nothing_is_excluded() {
    let s = cases("f1117-excluded-p2");
    for case in ["no_table", "empty_list"] {
        let (graph, inventory) = (validate(&s, case).0, inspect(&s, case));
        let (v, i) = (roles(&graph, "kind"), roles(&inventory, "entity"));
        println!("P2 {case}: validate_case {v:?}; inspect_mesh {i:?}");
        assert_eq!(v, expected(["fluid"; 3]), "{case}: validate_case");
        assert_eq!(i, expected(["fluid"; 3]), "{case}: inspect_mesh");
        for r in graph.iter().chain(&inventory) {
            assert!(!r.to_string().contains("excluded"), "{case}: {r}");
        }
    }
}
