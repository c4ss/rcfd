// ADR 1365: the record of this file, the primary ADR of its tests.
//! F-1266 (ADR 1365) N3: `build_mesh` takes `span_grading` as a parameter of the family `axial_fan_sector` and builds the mesh
//! of the case that names it.

use rcfd_api::case::Case;
use rcfd_project::Project;
use rcfd_workspace::Workspace;
use serde_json::json;

#[test]
fn n3_build_mesh_takes_the_key() {
    let dir = std::env::temp_dir().join(format!("rcfd-f1266-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, "f1266", "test").unwrap();
    let ws = Workspace::open(Project::open(&dir).unwrap().root()).unwrap();
    let mut hashes = Vec::new();
    for grading in ["geometric", "capped"] {
        let fan = json!({
            "n_up": 8, "n_chord": 12, "n_down": 8, "n_side": 10, "n_mid": 1, "n_span": 16, "n_gap": 7, "n_bl": 2,
            "first_cell_height": 1e-3, "span_grading": grading
        });
        let r = ws
            .build_mesh(&json!({"family": "axial_fan_sector", "params": fan, "name": grading}))
            .unwrap_or_else(|e| panic!("{}: {:?}", e.message, e.data));
        let c = Case::from_json(&json!({"mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": fan}}))
            .unwrap();
        let want = format!("{:016x}", rcfd_api::sim::build_mesh(&c).unwrap().content_hash());
        println!("N3 {grading}: {} against {want}", r["content_hash"]);
        assert_eq!(r["content_hash"], want);
        hashes.push(want);
    }
    assert_ne!(hashes[0], hashes[1]);
    let _ = std::fs::remove_dir_all(&dir);
}
