//! F-1777, ADR 1833: the fit of the `linear_upwind` gradient over the point neighbours reaches through periodic sides. P1 and P4 a shift,
//! P2 and P3 a turn, P7 the same after the mesh has moved.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::gradient::{point_neighbour_gradient, turned_component};
use rcfd_fv::FvGeometry;
use rcfd_mesh::gen::{annulus_3d_sector, Grading};
use rcfd_mesh::mesh::{BoundarySpec, Mesh};
use rcfd_mesh::PatchKind;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const N: [usize; 3] = [4, 3, 3];

/// Bricks of a unit box, periodic in x and y, whose corners `bend` moves; the sides of the box lie `first` cells further on.
fn box_from(first: [usize; 2], bend: impl Fn(Vec3) -> Vec3) -> FvGeometry {
    let id = |i: usize, j: usize, k: usize| i + (N[0] + 1) * (j + (N[1] + 1) * k);
    let mut points = Vec::new();
    for k in 0..=N[2] {
        for j in 0..=N[1] {
            for i in 0..=N[0] {
                let at = |i: usize, n: usize| i as f64 / n as f64;
                points.push(bend([at(i + first[0], N[0]), at(j + first[1], N[1]), at(k, N[2])]));
            }
        }
    }
    let mut cells = Vec::new();
    let mut sides: [Vec<Vec<usize>>; 4] = Default::default();
    for k in 0..N[2] {
        for j in 0..N[1] {
            for i in 0..N[0] {
                let p = |a: usize, b: usize, c: usize| id(i + a, j + b, k + c);
                let faces = vec![
                    vec![p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)],
                    vec![p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
                    vec![p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
                    vec![p(0, 1, 0), p(0, 1, 1), p(1, 1, 1), p(1, 1, 0)],
                    vec![p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), p(1, 0, 0)],
                    vec![p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
                ];
                for (s, on) in [i == 0, i + 1 == N[0], j == 0, j + 1 == N[1]].into_iter().enumerate() {
                    if on {
                        sides[s].push(faces[s].clone());
                    }
                }
                cells.push(faces);
            }
        }
    }
    let names = ["xmin", "xmax", "ymin", "ymax"];
    let specs: Vec<BoundarySpec> = (names.iter().zip(sides))
        .map(|(name, faces)| BoundarySpec {
            name: name.to_string(),
            kind: PatchKind::Patch,
            faces,
        })
        .collect();
    let mut mesh = Mesh::from_cell_faces(points, &cells, &specs).unwrap();
    for (a, b) in [(0, 1), (1, 0), (2, 3), (3, 2)] {
        mesh.set_periodic(names[a], names[b]).unwrap();
    }
    FvGeometry::new(Arc::new(mesh)).unwrap().with_point_fit()
}

/// The slopes of component `k` of `field`, the face values of the field on the sides.
fn slopes(g: &FvGeometry, field: impl Fn(Vec3) -> Vec3 + Sync, k: usize) -> Vec<Vec3> {
    let x = g.mesh.cell_centres();
    let cells: Vec<f64> = x.iter().map(|&x| field(x)[k]).collect();
    let bounds: Vec<f64> = g.mesh.face_centres()[g.n_internal..]
        .iter()
        .map(|&x| field(x)[k])
        .collect();
    let turned = turned_component(g, |c| field(x[c]), k);
    point_neighbour_gradient(g, ConvScheme::LinearUpwind, &cells, &bounds, &turned).unwrap()
}

/// The largest distance between slopes in cells of `a` and `b` with the same centre, modulo `period` in x and y, over the largest slope,
/// and the number of cells compared.
fn apart(a: (&FvGeometry, &[Vec3]), b: (&FvGeometry, &[Vec3]), period: Option<f64>) -> (f64, usize) {
    let (mut far, mut largest, mut met) = (0.0f64, 0.0f64, 0);
    for (x, ga) in a.0.mesh.cell_centres().iter().zip(a.1) {
        let same = |y: &Vec3| {
            (0..3).all(|i| {
                let d = y[i] - x[i];
                let d = match period {
                    Some(l) if i < 2 => d - l * (d / l).round(),
                    _ => d,
                };
                d.abs() < 1e-9
            })
        };
        let Some(j) = b.0.mesh.cell_centres().iter().position(same) else {
            continue;
        };
        met += 1;
        far = far.max(vec3::norm(vec3::sub(*ga, b.1[j])));
        largest = largest.max(vec3::norm(*ga));
    }
    (far / largest, met)
}

#[test]
fn p1_the_place_of_the_sides_does_not_change_the_slopes() {
    // a bend with the period of the box
    let bend = |x: Vec3| {
        let (s, c) = ((TAU * x[0]).sin(), (TAU * x[1]).cos());
        [
            x[0] + 0.04 * c + 0.05 * x[2],
            x[1] + 0.05 * s,
            x[2] + 0.03 * s * c * x[2] * (1.0 - x[2]),
        ]
    };
    let wave = |x: Vec3| {
        [
            (TAU * x[0]).sin() * (TAU * x[1] + 0.4).cos() * (1.0 + x[2] * x[2]),
            0.0,
            0.0,
        ]
    };
    let here = box_from([0, 0], bend);
    let there = box_from([2, 1], bend);
    let (a, b) = (slopes(&here, wave, 0), slopes(&there, wave, 0));
    let (far, met) = apart((&here, &a), (&there, &b), Some(1.0));
    println!("P1: {far:.2e} over {met} cells");
    assert_eq!(met, here.n_cells());
    assert!(far <= 1e-11, "{far:.2e}");
}

#[test]
fn p4_a_profile_across_the_flow_has_no_slope_along_it() {
    let g = box_from([0, 0], |x| x);
    // periodic in y too, so the curved direction is z
    let s = slopes(&g, |x| [0.5 * x[2] * x[2], 0.0, 0.0], 0);
    let along = s.iter().map(|s| s[0].abs().max(s[1].abs())).fold(0.0, f64::max);
    println!("P4: {along:.2e}");
    assert!(along <= 1e-13, "{along:.2e}");
}

fn ring(cells: usize, angle: f64) -> FvGeometry {
    let mesh = annulus_3d_sector(cells, 3, 3, 0.4, 1.0, 0.5, angle, Grading::Uniform).unwrap();
    FvGeometry::new(Arc::new(mesh)).unwrap().with_point_fit()
}

fn p2_linear(g: &FvGeometry) {
    // the same after any turn about z
    let m = [[0.7, -1.3, 0.0], [1.3, 0.7, 0.0], [0.0, 0.0, 2.1]];
    let field = |x: Vec3| m.map(|r| vec3::dot(r, x));
    for (k, exact) in m.iter().enumerate() {
        let far = (slopes(g, field, k).iter())
            .map(|s| vec3::norm(vec3::sub(*s, *exact)))
            .fold(0.0, f64::max);
        let far = far / vec3::norm(*exact);
        println!("P2, component {k}: {far:.2e}");
        assert!(far <= 1e-11, "component {k}: {far:.2e}");
    }
}

fn p3_curved(quarter: &FvGeometry, half: &FvGeometry) {
    let field = |x: Vec3| {
        let r2 = x[0] * x[0] + x[1] * x[1];
        let (along, out) = (r2 * (1.0 + x[2]), (3.0 * r2).sin());
        [out * x[0] - along * x[1], out * x[1] + along * x[0], r2 * x[2]]
    };
    for k in 0..3 {
        let (a, b) = (slopes(quarter, field, k), slopes(half, field, k));
        let (far, met) = apart((quarter, &a), (half, &b), None);
        println!("P3, component {k}: {far:.2e} over {met} cells");
        assert_eq!(met, quarter.n_cells());
        assert!(far <= 1e-11, "component {k}: {far:.2e}");
    }
}

#[test]
fn p2_a_linear_velocity_is_met_in_a_sector() {
    p2_linear(&ring(4, 0.5 * PI));
}

#[test]
fn p3_a_sector_gives_the_slopes_of_two() {
    p3_curved(&ring(4, 0.5 * PI), &ring(8, PI));
}

#[test]
fn p7_the_images_follow_a_moved_mesh() {
    // wider, twisted and turned out of the place of the first mesh
    let moved = |g: &FvGeometry| {
        let to = |x: &Vec3| {
            let (s, c) = (0.3 + 0.4 * x[2]).sin_cos();
            let r = 1.0 + 0.2 * (x[0] * x[0] + x[1] * x[1]);
            [r * (c * x[0] - s * x[1]), r * (s * x[0] + c * x[1]), 1.1 * x[2]]
        };
        let points = g.mesh.points().iter().map(to).collect();
        rcfd_fv::ale::move_mesh(g, points, 0.1).unwrap().geom
    };
    let (quarter, half) = (moved(&ring(4, 0.5 * PI)), moved(&ring(8, PI)));
    p2_linear(&quarter);
    p3_curved(&quarter, &half);
}
