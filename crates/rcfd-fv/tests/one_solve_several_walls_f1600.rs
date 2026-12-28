//! F-1600 (ADR 1685, amendment 1), row C11: with two walls that move by laws of their own (F-1554), the fields of the laws add up to
//! the points of a solve at every step.

#[allow(dead_code)]
#[path = "../../rcfd-api/examples/moving_compressible_bench.rs"]
mod bench;

use bench::{technique, tet_box};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::motion_mesh::{MovingMesh, RigidMap};
use rcfd_fv::smoothing::{PatchClass, SmoothingMethod};
use rcfd_mesh::motion::patch_points;

/// Distance of a point over the largest displacement of a wall point.
const PLACE: f64 = 1e-9;

fn law(angle: f64, translation: Vec3) -> RigidMap {
    RigidMap::AxisAngle {
        origin: [0.7, 0.3, 0.6],
        axis: [1.0, -0.5, 0.4],
        angle,
        translation,
    }
}

/// `xmax` moves by the pose, `xmin` by a motion of its own.
fn two_walls(once: bool) -> MovingMesh {
    let mesh = tet_box(9);
    let mut tech = technique(&mesh, SmoothingMethod::InverseDistance(1.0));
    let i = mesh.patches().iter().position(|p| p.name == "xmin").unwrap();
    tech.classes[i] = PatchClass::Prescribed;
    tech.moving.push("xmin".into());
    tech.set_one_solve_per_motion(once);
    tech
}

#[test]
fn c11_the_laws_of_two_walls_add_up() {
    let (mut each, mut one) = (two_walls(false), two_walls(true));
    let p0 = each.mesh0.points().to_vec();
    let walls: Vec<usize> = ["xmin", "xmax"]
        .iter()
        .flat_map(|n| patch_points(&each.mesh0, n).unwrap())
        .collect();
    let gap = |a: &Vec3, b: &Vec3| vec3::norm(vec3::sub(*a, *b));
    for (a, s) in [(0.1, 0.05), (-0.4, 0.2), (1.2, -0.1)] {
        let (pose, own) = (law(a, [s, -s, 0.5 * s]), law(0.0, [0.0, 0.7 * s, 0.0]));
        for tech in [&mut each, &mut one] {
            tech.own = vec![(vec!["xmin".into()], own)];
        }
        let (x, y) = (each.points(&pose).unwrap(), one.points(&pose).unwrap());
        let far = x.iter().zip(&y).map(|(a, b)| gap(a, b)).fold(0.0, f64::max);
        let moved = walls.iter().map(|&q| gap(&x[q], &p0[q])).fold(0.0, f64::max);
        println!("C11: {:.2e} of {moved:.3} m", far / moved);
        assert!(far <= PLACE * moved, "C11: {far:.3e} m of {moved:.3} m");
        for &q in &walls {
            assert_eq!(x[q].map(f64::to_bits), y[q].map(f64::to_bits), "C11: a wall point");
        }
    }
    // five fields of the pose, one of the other wall
    assert_eq!(one.unit_solves(), 6);
}
