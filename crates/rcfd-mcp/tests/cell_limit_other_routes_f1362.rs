//! ADR 1443 (F-1362), D1: `design_create_variant` does not build the mesh of a candidate over the cell limit; a variant that
//! builds no mesh is written at any size. Every mesh has at most 110 cells.

mod common;

use common::*;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::project::ProjectTools;
use rcfd_mcp::McpServer;
use rcfd_project::Project;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::path::Path;

/// The names of the files in `dir`, sorted.
fn files(dir: &Path) -> Vec<String> {
    let all = std::fs::read_dir(dir).unwrap().flatten();
    let mut v: Vec<String> = all.map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

#[test]
fn d1_a_variant_over_the_limit_builds_and_writes_nothing() {
    let dir = scratch("f1362-d1").join("proj");
    Project::create(&dir, "d1", "test").unwrap();
    std::fs::create_dir_all(dir.join("cases")).unwrap();
    Workspace::open(&dir)
        .unwrap()
        .build_mesh(
            &json!({"name": "cavity", "family": "cavity_2d", "params": {"nx": 8, "ny": 10, "lx": 1.0, "ly": 1.0}}),
        )
        .unwrap_or_else(|e| panic!("{}", e.message));
    for (name, mesh) in [
        ("g.toml", "generator = \"cavity_2d\"\nnx = 8\nny = 10"),
        ("c.toml", "source = \"file\"\nfile = \"../meshes/cavity.rcfdmesh\""),
    ] {
        let text = cavity(8, 30).replace("generator = \"cavity_2d\"\nnx = 8\nny = 8", mesh);
        assert!(text.contains(mesh));
        std::fs::write(dir.join("cases").join(name), text).unwrap();
    }
    let cfg = ServiceConfig {
        root: Some(dir.clone()),
        max_cells: 100,
        ..Default::default()
    };
    let s = McpServer::new(Service::new(cfg), Policy::default()).with_project(ProjectTools::open(&dir).unwrap());
    for (study, base, path) in [
        ("designs/c", "cases/c.toml", "recipe:cavity.nx"),
        ("designs/g", "cases/g.toml", "mesh.nx"),
    ] {
        let a = json!({"dir": study, "base": base, "name": "nx",
            "parameters": [{"name": "nx", "lo": 9.0, "hi": 11.0, "path": path}],
            "objectives": [{"metric": "lid_drag", "sense": "min"}],
            "method": {"type": "factorial", "levels": [3]}});
        ok(&call(&s, "design_create_study", a));
    }
    let variant = |study: &str, nx: u64, path: &str| -> Value {
        call(
            &s,
            "design_create_variant",
            json!({"dir": study, "params": {"nx": nx}, "path": path}),
        )
    };
    let (cases, meshes) = (dir.join("cases"), dir.join("meshes"));
    let before = (files(&cases), files(&meshes));

    let over = variant("designs/c", 11, "cases/v11.toml");
    println!("D1 over {}", over["structuredContent"]);
    let want = json!({"code": 1004, "message": "mesh has 110 cells, limit is 100"});
    assert_eq!(
        (&over["isError"], &over["structuredContent"]["error"]),
        (&json!(true), &want),
        "D1"
    );
    assert_eq!((files(&cases), files(&meshes)), before, "D1: nothing written");

    ok(&variant("designs/g", 11, "cases/g11.toml"));
    assert_eq!(files(&meshes), before.1, "D1: no mesh for a generator case");
    ok(&variant("designs/c", 10, "cases/v10.toml"));
    assert!(
        files(&meshes).len() > before.1.len(),
        "D1: at the limit the mesh is built"
    );
    assert_eq!(files(&cases).len(), before.0.len() + 2, "D1");
}
