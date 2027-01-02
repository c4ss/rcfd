//! F-1838 (ADR 1894): a surface that no size can help is refused after the first try, with the place and what to do.
//! Checks F1, F2 and F3 on a box of 2 x 1 x 1 m; numbers and places are by hand.

use rcfd_mesh::surface::{box_surface, TriSurface};
use rcfd_mesh::surface_remesh::SizeField;
use rcfd_mesh::surface_volume::{volume_mesh, Volume, VolumeOptions};
use std::collections::BTreeMap;

type Vec3 = [f64; 3];

fn a_box() -> TriSurface {
    box_surface([0.0; 3], [2.0, 1.0, 1.0], [2, 1, 1])
}

fn made(s: &TriSurface) -> Result<Volume, String> {
    volume_mesh(s, &BTreeMap::new(), &VolumeOptions::new(SizeField::Uniform(0.5))).map_err(|e| e.to_string())
}

/// The triangles with all corners at `x[k] = at`.
fn side(s: &TriSurface, k: usize, at: f64) -> Vec<usize> {
    let on = |i: &usize| s.tri_points(*i).iter().all(|p| p[k] == at);
    (0..s.n_tris()).filter(on).collect()
}

/// The refusal, which has `words` and the advice `cure`, names a place for which `on` holds, and tells of one try.
fn refused(s: &TriSurface, words: &str, cure: &str, on: impl Fn(Vec3) -> bool) {
    let said = made(s).expect_err("no mesh");
    println!("{said}");
    assert!(
        said.contains("no mesh after 1 try, and a smaller size cannot help: "),
        "{said}"
    );
    assert!(said.contains(words) && said.contains(cure), "{said}");
    assert!(!said.contains("give a smaller size"), "{said}");
    let place = said.split(words).nth(1).unwrap().split(['(', ')']).nth(1).unwrap();
    let x: Vec<f64> = place.split(", ").map(|x| x.parse().unwrap()).collect();
    assert!(on([x[0], x[1], x[2]]), "{said}");
}

fn near(a: Vec3, b: Vec3) -> bool {
    (0..3).all(|k| (a[k] - b[k]).abs() <= 1e-4)
}

/// The middles of the edges of triangle `t`.
fn middles(s: &TriSurface, t: usize) -> Vec<Vec3> {
    let p = s.tri_points(t);
    let middle = |i: usize| [0, 1, 2].map(|k| 0.5 * (p[i][k] + p[(i + 1) % 3][k]));
    (0..3).map(middle).collect()
}

const TURNED: &str = "edges lie between triangles that point to different sides";

#[test]
fn f1_one_triangle_turned() {
    let mut s = a_box();
    let t = side(&s, 0, 0.0)[0];
    let at = middles(&s, t);
    s.tris[t].swap(1, 2);
    refused(&s, &format!("3 {TURNED}"), "turn the piece on one side", |x| {
        at.iter().any(|&m| near(x, m))
    });
}

#[test]
fn f1_one_triangle_missing() {
    let mut s = a_box();
    let t = side(&s, 0, 0.0)[0];
    let p = s.tri_points(t);
    let middle = [0, 1, 2].map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.0);
    s.tris.remove(t);
    s.tags.remove(t);
    refused(&s, "a hole of 3 edges", "close it there", |x| near(x, middle));
}

#[test]
fn f1_a_fin() {
    let mut s = a_box();
    let t = s.tris[0];
    let edge = [0, 1, 2].map(|k| 0.5 * (s.points[t[0]][k] + s.points[t[1]][k]));
    s.points.push([3.0, 3.0, 3.0]);
    s.tris.push([t[0], t[1], s.points.len() - 1]);
    s.tags.push(0);
    refused(&s, "1 edges have more than two triangles", "leave one skin", |x| {
        near(x, edge)
    });
}

#[test]
fn f1_two_boxes_that_share_a_corner() {
    let mut s = a_box();
    let n = s.points.len();
    s.append(&box_surface([2.0, 1.0, 1.0], [3.0, 2.0, 2.0], [1; 3]));
    let corner = [2.0, 1.0, 1.0];
    let of = |from: usize, to: usize| (from..to).find(|&i| s.points[i] == corner).unwrap();
    let (a, b) = (of(0, n), of(n, s.points.len()));
    for t in &mut s.tris {
        *t = t.map(|v| if v == b { a } else { v });
    }
    refused(&s, "two sheets touch in 1 points", "part them", |x| near(x, corner));
}

#[test]
fn f1_inside_out() {
    let mut s = a_box();
    s.flip_all();
    let said = made(&s).expect_err("no mesh");
    println!("{said}");
    assert!(
        said.contains(
            "no mesh after 1 try, and a smaller size cannot help: the surface is inside out; turn all its triangles"
        ),
        "{said}"
    );
}

#[test]
fn f2_one_side_turned() {
    let mut s = a_box();
    for t in side(&s, 0, 0.0) {
        s.tris[t].swap(1, 2);
    }
    refused(&s, &format!("4 {TURNED}"), "turn the piece on one side", |[x, y, z]| {
        x == 0.0 && [(0.5, 0.0), (0.5, 1.0), (0.0, 0.5), (1.0, 0.5)].contains(&(y, z))
    });
}

#[test]
fn f3_the_box_has_a_mesh() {
    let v = made(&a_box()).unwrap();
    assert_eq!(v.tries, 1);
    assert!((v.mesh.total_volume() - 2.0).abs() <= 1e-12);
}
