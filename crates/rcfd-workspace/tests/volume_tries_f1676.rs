//! ADR 1760 (F-1676): the pipe of ADR 1639 at the size where the mesher of the volume gave up. Checks G1 and R1 of the
//! registration. The triangles are those that Gmsh 4.15.2 wrote from `fixtures/cad/pipe_mm.step`, in metres.

use rcfd_io::native_mesh;
use rcfd_project::Project;
use rcfd_workspace::Workspace;
use serde_json::json;
use std::path::Path;

#[test]
fn g1_r1_the_pipe_at_the_registered_size() {
    let dir = std::env::temp_dir().join(format!("rcfd-f1676-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, "pipe", "test").unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    let cad = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cad");
    for (name, from) in [("pipe", "pipe_mm.step.stl"), ("box", "box_mm.step.stl")] {
        std::fs::copy(cad.join(from), root.join(format!("{name}.stl"))).unwrap();
    }
    let build = |name: &str| {
        let p = json!({"file": format!("{name}.stl"), "unit": "m", "size": 0.02, "curvature_angle": 1.05});
        ws.build_mesh(&json!({"name": name, "family": "surface", "params": p}))
            .unwrap_or_else(|e| panic!("{name}: {e:?}"))
    };

    let r = build("pipe");
    let mesh = native_mesh::read_file(root.join("meshes/pipe.rcfdmesh"))
        .unwrap()
        .mesh
        .unwrap();
    let exact = std::f64::consts::PI * (0.02f64.powi(2) - 0.01f64.powi(2)) * 0.05;
    let short = 1.0 - mesh.total_volume() / exact;
    println!("volume short by {short:e}, {}", r["surface"]["refined"]);
    assert!(short > 0.0 && short <= 0.1, "{short:e}");
    assert!(r["surface"]["refined"]["tries"].as_u64().unwrap() > 1, "{r}");
    let edge = r["surface"]["refined"]["smallest_edge"].as_f64().unwrap();
    assert!(edge > 0.0 && edge < 0.02, "{edge}");
    let v = ws.build_mesh(&json!({"name": "pipe", "verify": true})).unwrap();
    assert_eq!(v["equal"], true, "{v}");

    assert!(build("box")["surface"].get("refined").is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}
