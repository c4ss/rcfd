//! F-1686 (ADR 1770, amendment 3): after a change of mesh (`[dynamic_mesh.meshes]`) the warning of a squeezed cell measures
//! against the new mesh. M6.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{box_mesh, Grading};
use serde_json::Value;
use std::sync::Mutex;

/// Gas in a box of length 0.1. The end `xmax` comes in by 4.5 percent of the length in each of twenty steps.
const CASE: &str = r#"[mesh]
generator = "box_3d"
nx = 12
ny = 3
nz = 3
lx = 0.1
ly = 0.03
lz = 0.03
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = 1.4
mode = "compressible"
reference_pressure = 1e5
inner_iterations = 30
[energy]
enabled = true
[initial]
temperature = 300.0
pressure = 1e5
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "symmetry"
[boundaries.ymax]
velocity = "symmetry"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = 1e-3
end_time = 0.02
[dynamic_mesh]
enabled = true
deformation = "smoothing"
[dynamic_mesh.wall_motions.end]
patches = ["xmax"]
displacement_expression_x = "-0.09 [m] * t / 0.02 [s]"
"#;

/// The warnings of a squeezed cell of a whole run, as time and share.
fn warnings(text: &str) -> Vec<(f64, f64)> {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}")));
    let mut said = Vec::new();
    let number = |v: &Value| v.as_f64().unwrap();
    let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| {
        if e["event"] == "warning" && e["kind"] == "squeezed_cell" {
            said.push((number(&e["time"]), number(&e["ratio"])));
        }
    });
    println!("{} after {}: {}; {said:?}", out.state, out.iterations, out.reason);
    assert_eq!((out.exit_code, out.iterations), (0, 20), "{}", out.reason);
    said
}

#[test]
fn m6_after_a_change_of_mesh_the_share_is_that_of_the_new_mesh() {
    let is = |said: &[(f64, f64)], time: f64, share: f64| {
        assert_eq!(said.len(), 1, "{said:?}");
        let (t, s) = said[0];
        assert!((t - time).abs() < 1e-9 && (s - share).abs() < 1e-3, "{said:?}");
    };
    // one mesh: 0.235 of its size is left after 17 steps and 0.19 after 18
    is(&warnings(CASE), 0.018, 0.19);

    // another mesh after ten steps, 0.55 of the length and as many cells: 0.264 of its size is left after 19 steps
    let dir = std::env::temp_dir().join(format!("rcfd-f1686-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("short.rcfdmesh");
    let native = NativeMesh {
        mesh: Some(box_mesh([12, 3, 3], [0.055, 0.03, 0.03], [Grading::Uniform; 3]).unwrap()),
        ..NativeMesh::default()
    };
    write_file(&file, &native).unwrap();
    let said = warnings(&format!(
        "{CASE}[dynamic_mesh.meshes.short]\ntime = 0.01\nfile = \"{}\"\n",
        file.display().to_string().replace('\\', "/")
    ));
    std::fs::remove_dir_all(&dir).unwrap();
    is(&said, 0.02, 0.1 / 0.55);
}
