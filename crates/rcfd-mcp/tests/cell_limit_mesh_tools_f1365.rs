//! ADR 1448 (F-1365): the project tools judge the server's cell limit before they build a mesh. P1, P2 and P3 of the
//! registration. No mesh built here has more than 110 cells.

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_api::mesh_preview::cell_estimate;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::project::ProjectTools;
use rcfd_mcp::McpServer;
use rcfd_project::records::hash_bytes;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

const OVER: &str = "mesh has 110 cells, limit is 100";

fn server(dir: &Path, max_cells: usize) -> McpServer {
    let cfg = ServiceConfig {
        root: Some(dir.to_path_buf()),
        max_cells,
        ..Default::default()
    };
    McpServer::new(Service::new(cfg), Policy::default()).with_project(ProjectTools::open(dir).unwrap())
}

/// `<code> <message>` of a refused call, or `answered`.
fn refusal(s: &McpServer, tool: &str, args: Value) -> String {
    let r = call(s, tool, args);
    let e = &r["structuredContent"]["error"];
    let got = match r["isError"].as_bool() {
        Some(true) => format!("{} {}", e["code"], e["message"].as_str().unwrap_or_default()),
        _ => "answered".into(),
    };
    println!("{tool}: {got}");
    got
}

/// The files of `cases/` and `meshes/` with their hashes.
fn files(dir: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for folder in ["cases", "meshes"] {
        for e in std::fs::read_dir(dir.join(folder)).into_iter().flatten().flatten() {
            let name = format!("{folder}/{}", e.file_name().to_string_lossy());
            out.insert(name, hash_bytes(&std::fs::read(e.path()).unwrap()));
        }
    }
    out
}

/// The cavity of `nx` x 10 cells with `extra` mesh lines.
fn case(nx: u64, extra: &str) -> String {
    let text = cavity(8, 30).replace("nx = 8\nny = 8", &format!("nx = {nx}\nny = 10{extra}"));
    assert!(text.contains("ny = 10"));
    text
}

#[test]
fn p1_the_case_tools_refuse_the_canary_by_its_count() {
    let dir = project("f1365-p1");
    std::fs::write(dir.join("cases/over.toml"), case(11, "\nwall_layers = 3")).unwrap();
    std::fs::write(dir.join("cases/at.toml"), case(10, "")).unwrap();
    let base = hash_bytes(case(10, "").as_bytes());
    let s = server(&dir, 100);
    let before = files(&dir);
    let over = format!("1004 cases/over.toml: {OVER}");
    assert_eq!(
        refusal(&s, "check_case_mesh", json!({"case": "cases/over.toml"})),
        over,
        "P1"
    );
    assert_eq!(
        refusal(&s, "preview_mesh", json!({"case": "cases/over.toml"})),
        over,
        "P1"
    );
    let edit = json!({"path": "cases/at.toml", "base_hash": base, "set": {"mesh.nx": 11, "mesh.wall_layers": 3}});
    assert_eq!(
        refusal(&s, "edit_case", edit),
        format!("1004 cases/at.toml: {OVER}"),
        "P1"
    );
    let refine = json!({"case": "cases/at.toml", "base_hash": base, "factor": 2});
    assert_eq!(
        refusal(&s, "refine_case_mesh", refine),
        "1004 cases/at.toml: mesh has 400 cells, limit is 100",
        "P1"
    );
    assert_eq!(files(&dir), before, "P1: no file changed");
    ok(&call(&s, "check_case_mesh", json!({"case": "cases/at.toml"})));
}

#[test]
fn p2_build_mesh_refuses_the_canaries_by_their_count() {
    let dir = project("f1365-p2");
    let made = json!({"name": "made", "family": "cavity_2d", "params": {"nx": 11, "ny": 10}});
    Workspace::open(&dir)
        .unwrap()
        .build_mesh(&made)
        .unwrap_or_else(|e| panic!("{}", e.message));
    let s = server(&dir, 100);
    let before = files(&dir);
    let fan = Case::from_json(&json!({"mesh": {"generator": "axial_fan_sector", "fan": {"tip_chord": 5.0}}})).unwrap();
    let fan = cell_estimate(&fan).unwrap();
    let step = json!({"n": [5, 6, 5, 5], "l_in": 1.0, "l_out": 1.0, "h_in": 1.0, "step": -1.0, "depth": 1.0});
    let mut met = 0;
    for (family, params, cells) in [
        ("box_2d", json!({"nx": 11, "ny": 10, "wall_layers": 3}), 110),
        ("axial_fan_sector", json!({"tip_chord": 5.0}), fan),
        (
            "registry_cavity_2d",
            json!({"n": [4, 11], "level": 1, "size": -1.0}),
            121,
        ),
        (
            "registry_channel",
            json!({"n": [11, 10, 1], "l": [1.0, -1.0, 1.0], "two_d": true}),
            110,
        ),
        ("registry_box", json!({"n": [11, 5, 2], "l": [1.0, -1.0, 1.0]}), 110),
        // 5 x 5 upstream and 6 x 10 downstream of the step
        ("registry_backward_step", step, 85),
    ] {
        let s = if cells == 85 { &server(&dir, 84) } else { &s };
        let limit = if cells == 85 { 84 } else { 100 };
        let got = refusal(
            s,
            "build_mesh",
            json!({"name": "new", "family": family, "params": params}),
        );
        met += usize::from(got == format!("1004 build_mesh: mesh has {cells} cells, limit is {limit}"));
    }
    let got = refusal(&s, "build_mesh", json!({"name": "made", "verify": true}));
    met += usize::from(got == format!("1004 build_mesh: verify: {OVER}"));
    assert_eq!(met, 7, "P2");
    assert_eq!(files(&dir), before, "P2: no new file");
}

#[test]
fn p3_the_registry_families_are_counted_as_they_are_built() {
    let dir = project("f1365-p3");
    let step = json!({"n": [2, 3, 4, 5], "l_in": 1.0, "l_out": 1.0, "h_in": 1.0, "step": 1.0, "depth": 1.0});
    let mut met = 0;
    for (family, params, cells) in [
        ("registry_cavity_2d", json!({"n": [4, 6], "level": 1}), 36),
        (
            "registry_channel",
            json!({"n": [4, 3, 1], "l": [1.0, 1.0, 1.0], "two_d": true}),
            12,
        ),
        ("registry_box", json!({"n": [4, 3, 2], "l": [1.0, 1.0, 1.0]}), 24),
        ("registry_backward_step", step, 35),
    ] {
        let args = json!({"name": family, "family": family, "params": params});
        let below = refusal(&server(&dir, cells - 1), "build_mesh", args.clone());
        let built = call(&server(&dir, cells), "build_mesh", args);
        println!("P3 {family}: built {}", built["structuredContent"]["cells"]);
        let limit = cells - 1;
        met += usize::from(
            below == format!("1004 build_mesh: mesh has {cells} cells, limit is {limit}")
                && built["structuredContent"]["cells"] == json!(cells),
        );
    }
    assert_eq!(met, 4, "P3");
}
