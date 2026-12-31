//! F-1580 (ADR 1666), checks P1 to P5 on the run path: the field store of a run whose mesh moves, against a second simulation
//! of the same case that is stepped beside it without a store. The store keys are set after the case is read, since the case
//! check refused them with `dynamic_mesh.enabled` when this was written (D6).

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_mesh::Mesh;
use rcfd_tsstore::{Reader, STORE_FILE};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;

/// The piston of `dynamic_mesh.rs`: 40 cells, laminar, piso, 20 steps.
const STRETCHED: &str = r#"
[mesh]
generator = "box_2d"
nx = 20
ny = 2
lx = 1.0
ly = 0.2
[physics]
nu = 0.01
rho = 1.0
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "zero_gradient"
[boundaries.ymax]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = 0.005
end_time = 0.1
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
deformation = "smoothing"
displacement_expression_x = "1 [m/s^2] * t^2"
fixed_patches = ["xmax"]
"#;

const GAS: &str = r#"
[solver]
algorithm = "compressible"
end_time = END
[compressible]
flux = "hllc"
reconstruction = "tvd_van_leer"
rk_order = 3
cfl = 0.4
gamma = 1.4
[compressible.initial.left]
density = 1.0
pressure = 1.0
velocity = [0.0, 0.0, 0.0]
"#;

/// The whole mesh turned and shifted (P-C of ADR 0191).
fn rigid() -> String {
    let mut t = String::from("[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 4\nlx = 1.0\nly = 0.2\n");
    t.push_str(&GAS.replace("END", "0.2"));
    for p in ["xmin", "xmax", "ymin", "ymax"] {
        t.push_str(&format!(
            "[boundaries.{p}]\ncompressible_bc = \"fixed\"\ndensity_value = 1.0\nvelocity_value = [0.0, 0.0, 0.0]\npressure_value = 1.0\n"
        ));
    }
    t + r#"
[dynamic_mesh]
enabled = true
deformation = "rigid"
displacement_expression_x = "0.05 [m] * sin(2 * pi * t / 1 [s])"
rotation_angle_expression = "0.1 * sin(2 * pi * t / 1 [s])"
rotation_origin = [0.5, 0.1, 0.0]
"#
}

/// The layered piston (P-T of ADR 0191): layers go as the end wall comes in.
fn layered() -> String {
    String::from("[mesh]\ngenerator = \"box_3d\"\nnx = 40\nny = 2\nnz = 2\nlx = 1.0\nly = 0.1\nlz = 0.1\n")
        + &GAS.replace("END", "0.5")
        + r#"
[dynamic_mesh]
enabled = true
deformation = "layering"
moving_patches = ["xmax"]
displacement_expression_x = "-0.3 [m] * (1 - cos(pi * t / 1 [s]))"
"#
}

/// A ring whose inner half slides along the outer one (CL of ADR 0637, coarser, 12 steps).
const SLIDING: &str = r#"
[mesh]
generator = "annulus_3d_cylindrical_interface"
nx = 36
ny = 3
nz = 1
nx_right = 30
ny_right = 3
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
[mesh.sliding]
angular_velocity = 1.0
rotor_walls = "rest"
[physics]
nu = 0.01
[initial]
velocity_expression_x = "0.5 [1/s] * x"
velocity_expression_y = "-0.5 [1/s] * y"
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
algorithm = "piso"
convection = "central"
non_orthogonal_correctors = 2
dt = 0.02
end_time = 0.24
"#;

const NAMES: [&str; 4] = ["ux", "uy", "uz", "p"];

/// The points and the fields as bits, the content hash and the cells.
type State = (Vec<u64>, Vec<Vec<u64>>, u64, usize);

fn state(m: &Mesh, field: impl FnMut(&str) -> Vec<f64>) -> State {
    let bits = |v: Vec<f64>| v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
    (
        m.points().iter().flatten().map(|x| x.to_bits()).collect(),
        NAMES.iter().copied().map(field).map(bits).collect(),
        m.content_hash(),
        m.n_cells(),
    )
}

fn stored(r: &mut Reader, i: usize) -> State {
    let m = r.mesh_at(i).unwrap_or_else(|e| panic!("mesh of snapshot {i}: {e}"));
    state(&m, |n| r.read_field(i, n).unwrap())
}

/// Runs the case with the store, compares every snapshot with the run's own state at that step, reads the snapshots again in
/// mixed order, and gives the snapshots' states and the number of mesh frames in the file.
fn run(tag: &str, text: &str, key: &str, value: Value) -> (Vec<State>, usize) {
    let dir: PathBuf = std::env::temp_dir().join(format!("rcfd-f1580-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let plain = Case::parse_toml(text).unwrap_or_else(|e| panic!("{tag}: {e:?}"));
    let mut case = plain.clone();
    case.set(key, value).unwrap();
    let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{tag}: {e:?}")));
    let opts = RunOptions {
        out_dir: Some(dir.clone()),
        ..Default::default()
    };
    let mut warnings = Vec::new();
    let o = runctl::drive(&sim, &opts, &|| false, &mut |e| {
        if e.to_string().contains("field store") {
            warnings.push(e.clone());
        }
    });
    assert_eq!(o.exit_code, 0, "{tag}: {o:?}");
    assert!(warnings.is_empty(), "{tag}: {warnings:?}");

    let mut r = Reader::open(&dir.join("fields")).unwrap();
    assert!(r.moves(), "{tag}");
    r.verify().unwrap();
    let mut own = Simulation::new(&plain).unwrap();
    let snaps = r.snapshots().to_vec();
    assert!(snaps.len() >= 4, "{tag}: {} snapshots", snaps.len());
    let mut all = Vec::new();
    for (i, s) in snaps.iter().enumerate() {
        while (own.iteration() as u64) < s.step {
            own.step();
            assert!(own.failure().is_none(), "{tag}: {:?}", own.failure());
        }
        assert_eq!(own.time().to_bits(), s.time.to_bits(), "{tag}: time of snapshot {i}");
        let got = stored(&mut r, i);
        let want = state(&own.geom.mesh, |n| own.field(n).unwrap());
        assert!(
            got == want,
            "{tag}: snapshot {i} at step {} is not the run's state",
            s.step
        );
        all.push(got);
    }
    // P5: backwards, then every third, each from a fresh reader
    let n = all.len();
    for i in (0..n).rev().chain((0..n).map(|k| k * 3 % n)) {
        let mut r = Reader::open(&dir.join("fields")).unwrap();
        assert!(stored(&mut r, i) == all[i], "{tag}: a jump to snapshot {i}");
    }
    drop(r);
    // the mesh frames, by the lengths of the frame heads (28 bytes, after a header of 20; a trailer of 20)
    let b = std::fs::read(dir.join("fields").join(STORE_FILE)).unwrap();
    let (mut at, mut meshes) = (20, 0);
    while at + 28 < b.len() - 20 {
        meshes += usize::from(matches!(&b[at..at + 4], b"MOVE" | b"NEXT"));
        at += 28 + u64::from_le_bytes(b[at + 4..at + 12].try_into().unwrap()) as usize;
    }
    let _ = std::fs::remove_dir_all(&dir);
    (all, meshes)
}

/// P1 and P2: one mesh in the file, and points that move.
fn moved_only(tag: &str, text: &str) {
    for (k, (key, value)) in [
        ("output.store_interval", json!(3)),
        ("output.store_time_interval", json!(0.02)),
    ]
    .into_iter()
    .enumerate()
    {
        let (all, meshes) = run(&format!("{tag}{k}"), text, key, value);
        assert_eq!(meshes, 1, "{tag}: the mesh is stored once");
        assert!(all[0].0 != all[all.len() - 1].0, "{tag}: the points move");
    }
}

#[test]
fn p1_a_stretched_mesh_reads_back_as_the_run_had_it() {
    moved_only("stretched", STRETCHED);
}

#[test]
fn p1_a_rigidly_moved_mesh_reads_back_as_the_run_had_it() {
    moved_only("rigid", &rigid());
}

#[test]
fn p3_a_sliding_mesh_reads_back_as_the_run_had_it() {
    let (_, meshes) = run("sliding", SLIDING, "output.store_interval", json!(2));
    assert!(meshes >= 3, "the joints at the interface change: {meshes} meshes");
}

#[test]
fn p4_a_mesh_whose_number_of_cells_changes_reads_back_as_the_run_had_it() {
    let (all, meshes) = run("layered", &layered(), "output.store_time_interval", json!(0.05));
    let mut cells: Vec<usize> = all.iter().map(|s| s.3).collect();
    cells.dedup();
    assert!(cells.len() >= 2 && meshes >= 2, "cells {cells:?}, {meshes} meshes");
}
