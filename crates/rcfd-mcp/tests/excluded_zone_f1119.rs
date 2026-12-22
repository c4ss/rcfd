//! F-1119 (ADR 1281): a cell zone that `[mesh.exclude]` removes from the flow, in the replies of `validate_case` (V1),
//! `inspect_mesh` (V2) and `list_features` (V3), and its role (H1, held: the row of `ROLE_FEATURES` is not in the code, so
//! the check is ignored until it is). Every case text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

mod common;

use common::*;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::gen::{box_mesh, Grading};
use serde_json::{json, Value};

/// Mesh A of ADR 1281 with the zone `block`, and the project of the cases.
fn cases(tag: &str) -> McpServer {
    let dir = scratch(tag).join("proj");
    rcfd_project::Project::create(&dir, tag, "test").unwrap();
    let (n, l) = ([12, 8, 6], [0.9, 0.5, 0.4]);
    let mut m = box_mesh(n, l, [Grading::Uniform; 3]).unwrap();
    let mut ids = Vec::new();
    for k in 2..4 {
        for j in 3..5 {
            ids.extend((4..7).map(|i| i + n[0] * (j + n[1] * k)));
        }
    }
    m.add_cell_zone("block", ids).unwrap();
    std::fs::create_dir_all(dir.join("meshes")).unwrap();
    let native = NativeMesh {
        mesh: Some(m),
        ..Default::default()
    };
    write_file(dir.join("meshes/a.rcfdmesh"), &native).unwrap();
    let flow = |tables: &str| {
        let walls: String = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax", "block"]
            .iter()
            .map(|w| format!("\n[boundaries.{w}]\nvelocity = \"fixed\"\n"))
            .collect();
        format!("[mesh]\nsource = \"file\"\nfile = \"../meshes/a.rcfdmesh\"\n\n[mesh.exclude]\nzones = [\"block\"]\n\n[physics]\nnu = 0.1\n{walls}\n{tables}")
    };
    let simple = "[solver]\nalgorithm = \"simple\"\n";
    let porous =
        "\n[sources.p]\ntype = \"porous\"\nzone = \"cell_zone\"\ncell_zone = \"block\"\nparticle_diameter = 0.001\n";
    let solid = "\n[solids.s]\nzone = \"cell_zone\"\ncell_zone = \"block\"\nconductivity = 1.0\ndensity = 1.0\nspecific_heat = 1.0\n";
    for (name, tables) in [
        ("plain", simple.to_string()),
        ("porous", format!("{simple}{porous}")),
        ("moving", format!("{simple}\n[dynamic_mesh]\nenabled = true\n")),
        (
            "solid",
            format!("{simple}frozen_flow = true\n\n[energy]\nenabled = true\n{solid}"),
        ),
    ] {
        std::fs::write(dir.join(format!("cases/{name}.toml")), flow(&tables)).unwrap();
    }
    server(&dir, Policy::default())
}

fn validate(s: &McpServer, case: &str, limit: usize) -> Value {
    ok(&call(
        s,
        "validate_case",
        json!({"case": format!("cases/{case}.toml"), "limit": limit}),
    ))
}

fn inspect(s: &McpServer, case: &str) -> Vec<Value> {
    let v = ok(&call(s, "inspect_mesh", json!({"case": format!("cases/{case}.toml")})));
    assert!(v["next_offset"].is_null());
    v["regions"].as_array().unwrap().clone()
}

/// The (code, path) of the diagnostics of a reply.
fn codes(v: &Value) -> Vec<(String, String)> {
    let list = v["diagnostics"].as_array().unwrap().iter();
    list.map(|d| (d["code"].as_str().unwrap().into(), d["path"].as_str().unwrap().into()))
        .collect()
}

fn node(v: &Value, id: &str) -> Value {
    let nodes = v["setup_graph"]["nodes"].as_array().unwrap();
    let mut found = nodes.iter().filter(|n| n["id"] == id);
    let n = found.next().cloned().unwrap_or(Value::Null);
    assert!(found.next().is_none(), "{id} twice");
    n
}

const AT: &str = "mesh.exclude.zones";

#[test]
#[ignore = "ADR 1281 amendment 1: defective set-up, 500 settings a page leave no room for setup_graph; v1_corrected replaces it"]
fn v1_validate_case_takes_the_key() {
    takes_the_key("f1119-v1", 500);
}

#[test]
fn v1_corrected() {
    takes_the_key("f1119-v1c", 1);
}

fn takes_the_key(tag: &str, limit: usize) {
    let s = cases(tag);
    let v = validate(&s, "plain", limit);
    let c = codes(&v);
    println!("V1 plain: {c:?}");
    assert_eq!(v["ok"], true);
    assert!(c.iter().all(|(code, path)| code != "VC200" && path != AT));
    let n = node(&v, "cell_zone:block");
    println!("V1 node: {n}");
    assert_eq!(
        (&n["type"], &n["kind"], &n["state"]),
        (&json!("region"), &json!("cell_zone"), &json!("excluded"))
    );
    assert_eq!(node(&v, "patch:block")["state"], "mesh");

    let c = codes(&validate(&s, "porous", limit));
    println!("V1 porous: {c:?}");
    let named = |code: &str| c.contains(&(code.to_string(), "sources.p.cell_zone".to_string()));
    assert!(named("VC200") || named("VC220"));

    let c = codes(&validate(&s, "moving", limit));
    println!("V1 moving: {c:?}");
    assert!(c.contains(&("VC250".into(), "mesh.exclude".into())) && c.contains(&("VC101".into(), AT.into())));
}

#[test]
fn v2_inspect_mesh_lists_the_zone_and_its_patch() {
    let s = cases("f1119-v2");
    let regions = inspect(&s, "plain");
    let blocks: Vec<&Value> = regions.iter().filter(|r| r["name"] == "block").collect();
    println!("V2: {blocks:?}");
    assert_eq!(blocks.len(), 2);
    let of = |e: &str| *blocks.iter().find(|r| r["entity"] == e).unwrap();
    assert_eq!(
        (&of("cell_zone")["state"], &of("cell_zone")["size"]),
        (&json!("excluded"), &json!(0))
    );
    assert_eq!(of("patch")["counts"]["faces"], 32);
}

#[test]
fn v3_list_features_holds_the_feature() {
    let s = cases("f1119-v3");
    let mut found = Vec::new();
    let mut offset = json!(0);
    while !offset.is_null() {
        let v = ok(&call(&s, "list_features", json!({"case": "flow", "offset": offset})));
        let list = v["features"].as_array().unwrap().iter();
        found.extend(list.filter(|f| f["name"] == "excluded_zones").cloned());
        offset = v["next_offset"].clone();
    }
    println!("V3: {found:?}");
    assert_eq!(found.len(), 1);
    let text = found[0].to_string();
    assert!(found[0]["switch"]["path"] == "mesh.exclude" && text.contains(AT) && text.contains("cell_zone"));
}

#[test]
#[ignore = "ADR 1281 D9, H1: held; needs the row (\"excluded_zones\", \"excluded\") of ROLE_FEATURES, which e2_every_role_feature_is_in_the_registry counts"]
fn h1_the_zone_has_the_role_excluded() {
    let s = cases("f1119-h1");
    let excluded = json!({"flow": "excluded"});
    assert_eq!(node(&validate(&s, "plain", 1), "cell_zone:block")["roles"], excluded);
    let zone = |case: &str| {
        let r = inspect(&s, case).into_iter();
        r.filter(|r| r["entity"] == "cell_zone").collect::<Vec<_>>()
    };
    assert_eq!(zone("plain")[0]["roles"], excluded);
    let v = validate(&s, "solid", 1);
    let d: Vec<&Value> = v["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["code"] == "VC260")
        .collect();
    println!("H1: {d:?}");
    assert_eq!(d.len(), 1);
    assert_eq!(d[0]["paths"], json!(["solids.s.cell_zone", AT]));
    assert_eq!(zone("solid")[0]["roles"], json!({"flow": "conflict"}));
}
