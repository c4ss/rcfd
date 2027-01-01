//! F-1662 (ADR 1744): `rcfd_mesh::reshape`, the points around a surface that moves. Checks R1 to R3 and Q1.

use rcfd_core::vec3::{dot, norm, sub, unit, Vec3};
use rcfd_mesh::reshape::{follow, Hold, Patch};

const N: usize = 7;

/// A uniform grid of `N^3` points and its edges.
fn grid() -> (Vec<Vec3>, Vec<[usize; 2]>) {
    let id = |i: usize, j: usize, k: usize| i + N * (j + N * k);
    let (mut points, mut edges) = (Vec::new(), Vec::new());
    for k in 0..N {
        for j in 0..N {
            for i in 0..N {
                points.push([0.1 * i as f64, 0.1 * j as f64, 0.1 * k as f64]);
                let own = id(i, j, k);
                if i + 1 < N {
                    edges.push([own, id(i + 1, j, k)]);
                }
                if j + 1 < N {
                    edges.push([own, id(i, j + 1, k)]);
                }
                if k + 1 < N {
                    edges.push([own, id(i, j, k + 1)]);
                }
            }
        }
    }
    (points, edges)
}

fn outside(p: &Vec3) -> bool {
    let end = 0.1 * (N - 1) as f64;
    p.iter().any(|&x| x < 1e-9 || x > end - 1e-9)
}

fn largest(v: &[Vec3]) -> f64 {
    v.iter().map(|&v| norm(v)).fold(0.0, f64::max)
}

/// R1: a move linear in the place, given on the outside, is found inside.
#[test]
fn r1_a_linear_move_is_found_inside() {
    let (points, edges) = grid();
    let linear = |p: &Vec3| -> Vec3 {
        [
            0.02 + 0.3 * p[0] - 0.1 * p[2],
            0.2 * p[1] + 0.05 * p[0],
            -0.1 * p[2] + 0.07 * p[1],
        ]
    };
    let given: Vec<(usize, Vec3)> = points
        .iter()
        .enumerate()
        .filter(|(_, p)| outside(p))
        .map(|(i, p)| (i, linear(p)))
        .collect();
    let u = follow(&points, &edges, &vec![Hold::Free; points.len()], &given).unwrap();
    let off: Vec<Vec3> = u.iter().zip(&points).map(|(u, p)| sub(*u, linear(p))).collect();
    let (off, size) = (largest(&off), largest(&u));
    assert!(off <= 1e-10 * size, "{off} of {size}");
}

/// R2: a point that is held keeps its bits, one on a skew plane stays in it, one on two planes on their line.
#[test]
fn r2_held_points_stay_where_they_may_be() {
    let (points, edges) = grid();
    let skew = unit([1.0, 2.0, -0.5]);
    let other = unit([0.3, -1.0, 0.8]);
    let line = Hold::of(&[skew, other, skew]);
    let mut hold = vec![Hold::Free; points.len()];
    let middle = |i: usize| i / 3;
    for (i, h) in hold.iter_mut().enumerate() {
        *h = match middle(i) % 4 {
            0 => Hold::Fixed,
            1 => Hold::of(&[skew, skew]),
            2 => line,
            _ => Hold::Free,
        };
    }
    let given = [(171, [0.03, -0.02, 0.05])];
    let u = follow(&points, &edges, &hold, &given).unwrap();
    let size = largest(&u);
    assert_eq!(u[171], [0.03, -0.02, 0.05]);
    let mut moved = [0; 3];
    for (i, (u, h)) in u.iter().zip(&hold).enumerate().filter(|(i, _)| *i != 171) {
        match h {
            Hold::Fixed => assert_eq!(*u, [0.0; 3], "point {i}"),
            Hold::Plane(n) => {
                assert!(dot(*n, *u).abs() <= 1e-12 * size, "point {i}");
                moved[0] += usize::from(norm(*u) > 0.0);
            }
            Hold::Line(_) => {
                assert!(
                    dot(skew, *u).abs() <= 1e-12 * size && dot(other, *u).abs() <= 1e-12 * size,
                    "point {i}"
                );
                moved[1] += usize::from(norm(*u) > 0.0);
            }
            Hold::Free => moved[2] += usize::from(norm(*u) > 0.0),
        }
    }
    assert!(moved.iter().all(|&n| n > 10), "points of every kind follow: {moved:?}");
    assert_eq!(Hold::of(&[skew, other, [0.0, 0.0, 1.0]]), Hold::Fixed);
    assert_eq!(Hold::of(&[]), Hold::Free);
}

/// R3: no move leaves every point.
#[test]
fn r3_no_move_moves_nothing() {
    let (points, edges) = grid();
    let u = follow(&points, &edges, &vec![Hold::Free; points.len()], &[(5, [0.0; 3])]).unwrap();
    assert!(u.iter().flatten().all(|x| x.to_bits() == 0));
}

/// Triangles of a surface over the parameters `0..=a` and `0..=b`, outwards by the order of the two.
fn sheet(a: usize, b: usize, at: impl Fn(f64, f64) -> Vec3) -> (Vec<Vec3>, Patch) {
    let mut points = Vec::new();
    for j in 0..=b {
        for i in 0..=a {
            points.push(at(i as f64 / a as f64, j as f64 / b as f64));
        }
    }
    let id = |i: usize, j: usize| i + (a + 1) * j;
    let mut tris = Vec::new();
    for j in 0..b {
        for i in 0..a {
            tris.push([id(i, j), id(i + 1, j), id(i + 1, j + 1)]);
            tris.push([id(i, j), id(i + 1, j + 1), id(i, j + 1)]);
        }
    }
    (points, Patch::new(tris))
}

fn check_radius(points: &[Vec3], patch: &Patch, exact: f64) {
    let radii = patch.radii(points);
    for (n, r) in patch.nodes().iter().zip(&radii) {
        let r = r.expect("the rings tell the radius");
        assert!((r / exact - 1.0).abs() <= 0.03, "point {n}: {r} for {exact}");
    }
    let least = patch.least(&radii).unwrap();
    assert!(radii.iter().flatten().all(|r| *r >= least.value));
}

/// Q1: the fitted radius of a cylinder and of a sphere, also at their rims, bulging and hollow.
#[test]
fn q1_the_radius_of_a_cylinder_and_a_sphere() {
    use std::f64::consts::PI;
    let cylinder = |side: f64| {
        move |s: f64, t: f64| {
            let a = 0.5 * PI * s;
            [2.0 * a.cos(), side * 2.0 * a.sin(), 0.3 * t]
        }
    };
    for side in [1.0, -1.0] {
        let (points, patch) = sheet(48, 2, cylinder(side));
        check_radius(&points, &patch, 2.0);
    }
    let (points, patch) = sheet(24, 24, |s, t| {
        let (a, b) = (0.5 * PI * s, 0.4 * PI * (t - 0.5));
        [3.0 * a.cos() * b.cos(), 3.0 * a.sin() * b.cos(), 3.0 * b.sin()]
    });
    check_radius(&points, &patch, 3.0);
}
