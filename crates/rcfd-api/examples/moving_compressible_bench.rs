//! The compressible solver on a mesh that stretches (F-1594, ADR 1679 D6), in the form of `large_mesh_bench` (ADR 1096): a
//! warped box of tetrahedra whose end wall moves. Prints one line of JSON with the digest of the state, the seconds of the
//! run and the milliseconds a step of its parts. The number of threads is `RAYON_NUM_THREADS`.
//!
//! `cargo run -p rcfd-api --release --example moving_compressible_bench -- <id>`, `<id>` one of `small`, `large` or `list`.
//! It uses only API that 56ed41d39 has, so the same file builds at the base of ADR 1679.

use rcfd_core::vec3::Vec3;
use rcfd_fv::compressible::{CompBc, CompSettings, CompressibleSolver, Gas, Prim};
use rcfd_fv::fsi::WallPressure;
use rcfd_fv::motion_mesh::{MovingMesh, RigidMap};
use rcfd_fv::smoothing::{PatchClass, SmoothingMethod};
use rcfd_fv::FvGeometry;
use rcfd_linalg::SolveControl;
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use std::sync::Arc;
use std::time::Instant;

/// (id, cubes along an edge of the box, steps), fixed in ADR 1679: 4374 and 105 456 cells.
pub const SET: [(&str, usize, usize); 2] = [("small", 9, 60), ("large", 26, 5)];

/// The unit box of `n^3` cubes, each cut into six tetrahedra round a diagonal, the inner points shifted; patches `xmin` to
/// `zmax`.
pub fn tet_box(n: usize) -> Mesh {
    let id = |i: [usize; 3]| i[0] + (n + 1) * (i[1] + (n + 1) * i[2]);
    let mut points = Vec::new();
    for k in 0..=n {
        for j in 0..=n {
            for i in 0..=n {
                let x = [i, j, k].map(|a| a as f64 / n as f64);
                // zero on the walls, which stay flat
                let s: f64 = x.iter().map(|a| (2.0 * std::f64::consts::PI * a).sin()).product();
                let inside = [i, j, k].iter().all(|&a| a > 0 && a < n);
                let s = if inside { s } else { 0.0 };
                points.push([x[0] + 0.04 * s, x[1] - 0.03 * s, x[2] + 0.02 * s]);
            }
        }
    }
    let orders = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    let mut cells = Vec::new();
    let mut walls: Vec<Vec<Vec<usize>>> = vec![Vec::new(); 6];
    for cube in 0..n * n * n {
        let from = [cube % n, cube / n % n, cube / (n * n)];
        for order in orders {
            let mut corner = from;
            let mut corners = vec![corner];
            for axis in order {
                corner[axis] += 1;
                corners.push(corner);
            }
            let faces = (0..4).map(|out| (0..4).filter(|&c| c != out).map(|c| corners[c]).collect::<Vec<_>>());
            let mut cell = Vec::new();
            for face in faces {
                let ids: Vec<usize> = face.iter().map(|&c| id(c)).collect();
                for axis in 0..3 {
                    for (side, at) in [0, n].into_iter().enumerate() {
                        if face.iter().all(|c| c[axis] == at) {
                            walls[2 * axis + side].push(ids.clone());
                        }
                    }
                }
                cell.push(ids);
            }
            cells.push(cell);
        }
    }
    let names = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
    let boundary: Vec<BoundarySpec> = names
        .iter()
        .zip(walls)
        .map(|(name, faces)| BoundarySpec {
            name: name.to_string(),
            kind: PatchKind::Wall,
            faces,
        })
        .collect();
    Mesh::from_cell_faces(points, &cells, &boundary).expect("a valid box")
}

/// The mesh of `tet_box` with the wall `xmax` moving, `xmin` fixed and the other walls sliding.
pub fn technique(mesh: &Mesh, method: SmoothingMethod) -> MovingMesh {
    let classes = mesh
        .patches()
        .iter()
        .map(|p| match p.name.as_str() {
            "xmax" => PatchClass::Prescribed,
            "xmin" => PatchClass::Fixed,
            _ => PatchClass::Slip,
        })
        .collect();
    let control = SolveControl {
        tol_abs: 1e-16,
        tol_rel: 1e-12,
        max_iter: 5000,
    };
    MovingMesh::new(
        mesh.clone(),
        FvGeometry::new(Arc::new(mesh.clone())).expect("a geometry"),
        false,
        vec!["xmax".into()],
        Vec::new(),
        Vec::new(),
        classes,
        method,
        control,
        Vec::new(),
        1.0,
        0.0,
        WallPressure::Extrapolated,
    )
}

/// A gas not at rest, with a pressure outlet at `xmin` and slip walls elsewhere.
pub fn solver(geom: FvGeometry, settings: CompSettings) -> CompressibleSolver {
    let start = |x: Vec3| Prim {
        rho: 1.0 + 0.2 * (3.0 * x[0] + x[1]).sin(),
        u: [0.2 * x[1], -0.1 * x[2], 0.1 * x[0]],
        p: 1.0 + 0.1 * (2.0 * x[2] - x[0]).cos(),
    };
    let mut s = CompressibleSolver::new(geom, Gas { gamma: 1.4 }, settings, start).expect("a solver");
    s.set_bc("xmin", CompBc::PressureOutlet { p: 1.0 }).expect("a patch");
    s
}

/// The wall's place at the time `t`.
pub fn pose(t: f64) -> RigidMap {
    RigidMap::AxisAngle {
        origin: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        angle: 0.0,
        translation: [-0.1 * (1.0 - (6.0 * t).cos()), 0.0, 0.0],
    }
}

/// `steps` steps as a run of the case tree makes them: the seconds of the stable step, the points, the moved mesh, its
/// geometry and the ALE step.
pub fn run(s: &mut CompressibleSolver, tech: &MovingMesh, steps: usize) -> [f64; 5] {
    let mut spent = [0.0; 5];
    for _ in 0..steps {
        let mut at = Instant::now();
        let mut lap = |part: usize| {
            spent[part] += at.elapsed().as_secs_f64();
            at = Instant::now();
        };
        let dt = s.max_dt();
        lap(0);
        let points = tech.points(&pose(s.time + dt)).expect("points");
        lap(1);
        let mesh = moved_mesh(&tech.mesh0, points).expect("a mesh");
        lap(2);
        let geom = FvGeometry::new(Arc::new(mesh)).expect("a geometry");
        lap(3);
        s.step_ale(geom, dt).expect("a step");
        lap(4);
    }
    spent
}

/// FNV-1a 64 over the bits of the state, the points and the time.
pub fn digest(s: &CompressibleSolver) -> u64 {
    let numbers = s.u.iter().flatten().chain(s.geom.mesh.points().iter().flatten());
    let mut acc = 0xcbf2_9ce4_8422_2325_u64;
    for x in numbers.chain([&s.time]) {
        for b in x.to_bits().to_le_bytes() {
            acc = (acc ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    acc
}

fn main() {
    let id = std::env::args().nth(1).unwrap_or_else(|| "list".into());
    if id == "list" {
        println!("{}", SET.map(|s| s.0).join(" "));
        return;
    }
    let (_, n, steps) = *SET
        .iter()
        .find(|s| s.0 == id)
        .unwrap_or_else(|| panic!("unknown benchmark {id}"));
    let t0 = Instant::now();
    let mesh = tet_box(n);
    let tech = technique(&mesh, SmoothingMethod::Laplacian);
    let mut s = solver(tech.geom0.clone(), CompSettings::default());
    let setup = t0.elapsed().as_secs_f64();
    let spent = run(&mut s, &tech, steps);
    let parts = ["max_dt", "points", "moved_mesh", "geometry", "step_ale"]
        .iter()
        .zip(spent)
        .map(|(name, t)| format!("\"{name}\": {:.4}", 1e3 * t / steps as f64))
        .collect::<Vec<_>>()
        .join(", ");
    println!(
        "{{\"id\": \"{id}\", \"options\": \"\", \"steps\": {steps}, \"cells\": {}, \"digest\": \"{:016x}\", \"setup_s\": {setup:.6}, \"run_s\": {:.6}, \"parts_ms\": {{{parts}}}}}",
        mesh.n_cells(),
        digest(&s),
        spent.iter().sum::<f64>()
    );
}
