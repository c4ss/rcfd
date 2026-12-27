//! F-1600 (ADR 1685, amendment 2), row C15: the fields of a mesh are not used for the mesh that takes its place, nor those of
//! projected wall points for held ones.

#[allow(dead_code)]
#[path = "../../rcfd-api/examples/moving_compressible_bench.rs"]
mod bench;

use bench::{technique, tet_box};
use rcfd_core::vec3::Vec3;
use rcfd_fv::motion_mesh::{MovingMesh, RigidMap};
use rcfd_fv::smoothing::SmoothingMethod;
use rcfd_fv::FvGeometry;
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::Mesh;
use std::sync::Arc;

/// A box whose sliding walls `ymin` and `ymax` are curved.
fn curved(by: f64) -> Mesh {
    let mesh = tet_box(5);
    let bend = |p: &Vec3| [p[0], p[1] + by * (3.0 * p[0] + p[2]).sin(), p[2]];
    let points = mesh.points().iter().map(bend).collect();
    moved_mesh(&mesh, points).unwrap()
}

fn new(mesh: &Mesh, hold: bool) -> MovingMesh {
    let mut tech = technique(mesh, SmoothingMethod::Laplacian);
    tech.set_one_solve_per_motion(true);
    tech.watch_walls(Vec::new()).unwrap();
    tech.hold = hold;
    tech
}

fn bits(points: &[Vec3]) -> Vec<u64> {
    points.iter().flatten().map(|x| x.to_bits()).collect()
}

#[test]
fn c15_a_new_mesh_and_held_points_are_solved_anew() {
    let map = RigidMap::AxisAngle {
        origin: [0.7, 0.3, 0.6],
        axis: [1.0, -0.5, 0.4],
        angle: 0.2,
        translation: [0.1, -0.07, 0.04],
    };
    let (first, second) = (curved(0.05), curved(0.08));
    let mut used = new(&first, true);
    let before = used.points(&map).unwrap();
    used.start_from(FvGeometry::new(Arc::new(second.clone())).unwrap())
        .unwrap();
    let after = used.points(&map).unwrap();
    assert_ne!(bits(&before), bits(&after));
    assert_eq!(
        bits(&after),
        bits(&new(&second, true).points(&map).unwrap()),
        "C15: another mesh"
    );
    assert_eq!(used.unit_solves(), 10, "C15: another mesh is not solved anew");

    let mut used = new(&first, false);
    let projected = used.points(&map).unwrap();
    used.hold = true;
    let held = used.points(&map).unwrap();
    assert_ne!(bits(&projected), bits(&held));
    assert_eq!(bits(&held), bits(&before), "C15: held points");
    assert_eq!(used.unit_solves(), 10, "C15: held points are not solved anew");
}
