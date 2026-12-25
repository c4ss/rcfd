// ADR 1466: the record of this file, the primary ADR of its tests.
//! F-1375 (ADR 1466), row C1: `mesh.fan.c_grid_construction = "offset_seam_settled"` in a case file.

use rcfd_api::case::Case;
use rcfd_api::fan_case::{cgrid_spec_of, fan_of};
use rcfd_api::mesh_preview::cell_estimate;
use rcfd_api::sim::build_mesh;
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::fan_offset::build_settled_offset_seam_mesh;
use serde_json::json;

#[test]
fn c1_a_case_file_builds_the_settled_mesh() {
    let f = ComputerFan::default().axial_fan(0, 0.03, 0.04);
    let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
    let mut mesh = json!({"source": "generator", "generator": "axial_fan_sector", "fan": {
        "topology": "c_grid", "c_grid_construction": "offset_seam_settled",
        "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
        "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
        "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
        "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
        "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
        "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean),
        "n_up": 10, "n_chord": 21, "n_down": 14, "n_side": 10, "n_nose": 3, "n_core": 1, "n_span": 21, "n_gap": 8, "n_bl": 3,
        "growth": 1.2, "first_cell_height": 7.07e-5
    }});
    let case = Case::from_json(&json!({"mesh": mesh})).unwrap_or_else(|e| panic!("{e:?}"));
    let again = Case::parse_toml(&case.to_toml()).unwrap();
    assert_eq!(again.to_toml(), case.to_toml());
    let built = build_mesh(&again).unwrap_or_else(|e| panic!("{e:?}"));
    let library = build_settled_offset_seam_mesh(&fan_of(&case), &cgrid_spec_of(&case))
        .unwrap()
        .mesh;
    assert_eq!(built.content_hash(), library.content_hash());
    assert_eq!(cell_estimate(&case), Some(built.n_cells() as u64));
    // another grading is refused as for the other two
    mesh["fan"]["c_grid_grading"] = json!("wake_geometric");
    let case = Case::from_json(&json!({"mesh": mesh})).unwrap_or_else(|e| panic!("{e:?}"));
    let e = format!("{:?}", build_mesh(&case).unwrap_err());
    assert!(
        e.contains("mesh.fan.c_grid_grading") && e.contains("offset_seam_settled"),
        "{e}"
    );
}
