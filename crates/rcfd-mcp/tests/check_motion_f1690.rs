//! F-1690 (ADR 1775) M6: `check_case_mesh` says what the worst cell of a stretched mesh has left on its way.

mod common;

use common::{call, ok, project, server};
use rcfd_mcp::policy::Policy;
use serde_json::json;

const PISTON: &str = r#"[mesh]
generator = "box_3d"
nx = 8
ny = 2
nz = 2
lx = 1.0
ly = 0.2
lz = 0.2
[solver]
algorithm = "compressible"
end_time = 1.0
[compressible.initial.left]
density = 1.4
pressure = 1.0
[dynamic_mesh]
enabled = true
deformation = "smoothing"
moving_patches = ["xmax"]
fixed_patches = ["xmin"]
displacement_expression_x = "-0.6 [m/s] * t"
"#;

#[test]
fn m6_the_mesh_check_of_a_case_moves_its_mesh() {
    let dir = project("f1690-m6");
    let still = PISTON.replace("enabled = true", "enabled = false");
    std::fs::write(dir.join("cases/piston.toml"), PISTON).unwrap();
    std::fs::write(dir.join("cases/still.toml"), still).unwrap();
    let s = server(&dir, Policy::default());

    let v = ok(&call(&s, "check_case_mesh", json!({"case": "cases/piston.toml"})));
    let m = &v["motion"];
    println!("M6: {m}");
    assert_eq!(m["ok"], true, "{v}");
    assert_eq!(m["times"].as_array().unwrap().len(), 20);
    assert_eq!(m["case"]["method"], "laplacian");
    assert_eq!(m["others"].as_array().unwrap().len(), 2);
    assert!(m["best"]["method"].is_string() && m["meaning"].is_string());
    assert!((m["case"]["worst"]["ratio"].as_f64().unwrap() - 0.4).abs() <= 1e-9);
    assert!(v["patches"].is_array() && v["report"].is_object(), "{v}");

    let v = ok(&call(&s, "check_case_mesh", json!({"case": "cases/still.toml"})));
    assert!(v.get("motion").is_none(), "{v}");
}
