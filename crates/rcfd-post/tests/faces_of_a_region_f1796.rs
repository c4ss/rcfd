//! F-1796 (ADR 1852), row G3: the faces of a patch in a box, a cylinder and a zone, against geometry.

use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::Mesh;
use rcfd_post::region::{Faces, Region};
use std::f64::consts::PI;

const SIDE: [f64; 3] = [2.0, 1.0, 1.0];

/// A box of bricks with the floor `zmin` and the cell zone `left`, the cells with `x < 1`.
fn duct() -> Mesh {
    let mut m = box_mesh([14, 9, 3], SIDE, [Grading::Uniform; 3]).unwrap();
    let left = (0..m.n_cells()).filter(|&c| m.cell_centres()[c][0] < 1.0).collect();
    m.add_cell_zone("left", left).unwrap();
    m
}

fn brick(min: Vec3, max: Vec3) -> Region {
    Region::Box { min, max }
}

fn area(m: &Mesh, r: &Region) -> f64 {
    r.faces(m, "zmin").unwrap().area()
}

#[test]
fn g3_areas_of_a_box_a_cylinder_and_a_zone() {
    let m = duct();
    let cut = brick([0.23, 0.31, -1.0], [1.37, 0.77, 1.0]);
    let off = (area(&m, &cut) / (1.14 * 0.46) - 1.0).abs();
    // the floor lies in the side of the box
    let flush = brick([0.23, 0.31, 0.0], [1.37, 0.77, 1.0]);
    let in_side = (area(&m, &flush) / (1.14 * 0.46) - 1.0).abs();
    let zone = (area(&m, &Region::Zone("left".into())) - 1.0).abs();
    println!("G3 box {off:.2e}, box with the patch in its side {in_side:.2e}, zone {zone:.2e}, limit 1e-12");
    let round = Region::Cylinder {
        start: [0.9, 0.5, -0.5],
        end: [0.9, 0.5, 0.5],
        radius: 0.37,
    };
    let circle = (area(&m, &round) / (PI * 0.37 * 0.37) - 1.0).abs();
    println!("G3 cylinder {circle:.2e}, limit 1e-6");
    assert!(off <= 1e-12 && in_side <= 1e-12 && zone <= 1e-12);
    assert!(circle <= 1e-6, "{circle}");
}

#[test]
fn g3_the_parts_of_a_patch_add_up() {
    let m = duct();
    let first = m.n_internal_faces();
    let values: Vec<f64> = (first..m.n_faces())
        .map(|f| 1.0 + vec3::dot(m.face_centres()[f], [0.7, -0.3, 0.2]).sin())
        .collect();
    let all = Faces::all(&m, "zmin").unwrap();
    for x in [0.613, 1.0, 1.0 + 1e-15, 2.0 / 14.0] {
        let part = |lo: f64, hi: f64| brick([lo, -1.0, -1.0], [hi, 2.0, 1.0]).faces(&m, "zmin").unwrap();
        let (a, b) = (part(-1.0, x), part(x, 3.0));
        let sum = a.integral(first, &values) + b.integral(first, &values);
        let off = (sum / all.integral(first, &values) - 1.0).abs();
        println!(
            "G3 cut at {x}: {} and {} faces, off by {off:.2e}, limit 1e-12",
            a.0.len(),
            b.0.len()
        );
        assert!(off <= 1e-12, "{off}");
    }
}

#[test]
fn g3_a_region_without_a_face_is_an_error() {
    let m = duct();
    let above = brick([0.0, 0.0, 0.4], [1.0, 1.0, 0.9]);
    let e = above.faces(&m, "zmin").unwrap_err().to_string();
    assert!(e.contains("no face of the patch 'zmin'"), "{e}");
    assert!(above.faces(&m, "lid").is_err());
    assert!(Region::Zone("right".into()).faces(&m, "zmin").is_err());
}
