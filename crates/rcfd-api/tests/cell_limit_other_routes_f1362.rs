//! ADR 1443 (F-1362): `settings.validate` and `mesh.check` judge the cell limit before they build a mesh, and `case.facts`
//! accepts a case with excluded zones that a run accepts. V1, C1, C2 and F1 of the registration.
//!
//! No case here has more than 352 cells. The canary is just above a small limit and has an option its generator does not
//! use, which the build names first: an answer that names the limit shows that the build was not entered.

use rcfd_api::service::{Service, ServiceConfig};
use serde_json::{json, Value};
use std::fmt::Write;
use std::sync::Arc;

const OVER: &str = "mesh has 110 cells, limit is 100";

fn service(max_cells: usize) -> Arc<Service> {
    let s = Service::new(ServiceConfig {
        max_cells,
        ..Default::default()
    });
    s.enable_ui();
    s
}

/// `method` on a session of `toml`; an error as `<code> <message>`.
fn ask(svc: &Arc<Service>, toml: &str, method: &str) -> Result<Value, String> {
    let s = svc.call("session.create", &json!({"toml": toml}));
    let s = s.unwrap_or_else(|e| panic!("{}: {:?}", e.message, e.data));
    svc.call(method, &json!({"session": s["session"]}))
        .map_err(|e| format!("{} {}", e.code, e.message))
}

fn cavity(nx: u64, extra: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"cavity_2d\"\nnx = {nx}\nny = 10\n{extra}\n[physics]\nnu = 0.1\n\
         [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n"
    )
}

const CANARY: &str = "wall_layers = 3";

#[test]
fn v1_settings_validate_names_the_limit_and_builds_nothing() {
    let svc = service(100);
    let limit = json!({"path": "mesh", "message": OVER});
    let brief = |v: &Value| -> Vec<Value> {
        let all = v["diagnostics"].as_array().unwrap().iter();
        all.map(|d| json!({"path": d["path"], "message": d["message"]}))
            .collect()
    };
    let v = ask(&svc, &cavity(11, CANARY), "settings.validate").unwrap();
    println!("V1 canary {v}");
    assert_eq!((&v["ok"], brief(&v)), (&json!(false), vec![limit.clone()]), "V1");

    let s = svc
        .call("session.create", &json!({"toml": cavity(11, CANARY)}))
        .unwrap()["session"]
        .clone();
    let set = json!({"session": s, "path": "initial.velocity", "value": [1.0, 0.0]});
    svc.call("settings.set", &set)
        .unwrap_or_else(|e| panic!("{}", e.message));
    let v = svc.call("settings.validate", &json!({"session": s})).unwrap();
    println!("V1 with a fault {v}");
    let got = brief(&v);
    assert_eq!((got.len(), &got[0]["path"]), (2, &json!("initial.velocity")), "V1 {v}");
    assert_eq!(got[1], limit, "V1");

    let v = ask(&svc, &cavity(10, ""), "settings.validate").unwrap();
    assert_eq!(v, json!({"ok": true, "diagnostics": []}), "V1 at the limit");
    let v = ask(&svc, &cavity(10, CANARY), "settings.validate").unwrap();
    assert_eq!(
        brief(&v)[0]["path"],
        "mesh.wall_layers",
        "V1: the canary's own fault {v}"
    );
}

#[test]
fn c1_mesh_check_refuses_before_the_build() {
    let svc = service(100);
    let got = ask(&svc, &cavity(11, CANARY), "mesh.check");
    println!("C1 {got:?}");
    assert_eq!(got, Err(format!("1004 {OVER}")), "C1");
    let v = ask(&svc, &cavity(10, ""), "mesh.check").unwrap();
    assert_eq!(v["ok"], true, "C1 at the limit");
}

/// The mesh that is checked is the 20 x 16 box; the run has the slider's 160 cells and `stator_nx` x 8 more.
fn planar(stator_nx: u64) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 16\nperiodic_x = true\n[mesh.sliding]\nrotor_walls = \"rest\"\n\
         [mesh.sliding.planar]\nslide_velocity = 1.0\nstator_nx = {stator_nx}\n[physics]\nnu = 0.1\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n\
         [solver]\nalgorithm = \"piso\"\ndt = 0.005\nend_time = 1.0\n"
    )
}

#[test]
fn c2_mesh_check_counts_the_mesh_it_checks() {
    let wide = ask(&service(320), &planar(24), "mesh.check");
    let narrow = ask(&service(319), &planar(16), "mesh.check");
    println!(
        "C2 run 352, limit 320: {}; run 288, limit 319: {narrow:?}",
        wide.is_ok()
    );
    assert!(wide.is_ok(), "C2 {wide:?}");
    assert_eq!(narrow, Err("1004 mesh has 320 cells, limit is 319".into()), "C2");
}

/// A row of 7 unit hexahedra as a Gmsh 2.2 file, the first in the zone `block`.
fn hex_row() -> String {
    let mut t = String::from(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n2\n3 1 \"block\"\n3 2 \"fluid\"\n$EndPhysicalNames\n$Nodes\n32\n",
    );
    for i in 0..8 {
        for (c, (y, z)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
            writeln!(t, "{} {i} {y} {z}", 1 + 4 * i + c).unwrap();
        }
    }
    t.push_str("$EndNodes\n$Elements\n7\n");
    for i in 0..7 {
        let zone = if i == 0 { 1 } else { 2 };
        let nodes: Vec<String> = (1..=8).map(|k| (4 * i + k).to_string()).collect();
        writeln!(t, "{} 5 2 {zone} {zone} {}", i + 1, nodes.join(" ")).unwrap();
    }
    t.push_str("$EndElements\n");
    t
}

#[test]
fn f1_case_facts_counts_the_cells_of_the_run() {
    let dir = std::env::temp_dir().join(format!("rcfd_f1362_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("row.msh");
    std::fs::write(&file, hex_row()).unwrap();
    let case = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{}\"\n[mesh.exclude]\nzones = [\"block\"]\n[physics]\nnu = 0.1\n\
         [boundaries.defaultFaces]\nvelocity = \"fixed\"\n[boundaries.block]\nvelocity = \"fixed\"\n",
        file.to_string_lossy().replace('\\', "/")
    );
    let facts = |limit| ask(&service(limit), &case, "case.facts").map(|f| f["cells"].clone());
    let (at, over) = (facts(6), facts(5));
    let _ = std::fs::remove_dir_all(&dir);
    println!("F1 limit 6: {at:?}; limit 5: {over:?}");
    assert_eq!(at, Ok(json!(6)), "F1");
    assert_eq!(over, Err("1004 mesh has 6 cells, limit is 5".into()), "F1");
}
