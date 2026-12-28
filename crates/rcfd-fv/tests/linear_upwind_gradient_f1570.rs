//! F-1570, ADR 1670 amendments 3 and 4: the fit of the `linear_upwind` gradient over all cells that share a point. K1 a linear
//! field, K2 the number of threads, K3 against a fit written here, K5 no sight past a thin wall, K6 a moved mesh.

mod tetrahedra_box;

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::gradient::{least_squares, point_neighbour_gradient};
use rcfd_fv::FvGeometry;
use rcfd_mesh::mesh::{BoundarySpec, Mesh};
use std::sync::Arc;
use tetrahedra_box::tetrahedra;

const SLOPE: Vec3 = [0.3, -1.7, 2.1];

fn geometry(n: usize) -> FvGeometry {
    FvGeometry::new(Arc::new(tetrahedra(n))).unwrap().with_point_fit()
}

/// Cell and boundary values of `f`.
fn sample(g: &FvGeometry, f: impl Fn(Vec3) -> f64) -> (Vec<f64>, Vec<f64>) {
    let cells = g.mesh.cell_centres().iter().map(|&x| f(x)).collect();
    let bounds = g.mesh.face_centres()[g.n_internal..].iter().map(|&x| f(x)).collect();
    (cells, bounds)
}

fn wavy(x: Vec3) -> f64 {
    (3.0 * x[0]).sin() + x[1] * x[2] - (2.0 * x[2]).cos()
}

fn wide(g: &FvGeometry, v: &(Vec<f64>, Vec<f64>)) -> Vec<Vec3> {
    point_neighbour_gradient(g, ConvScheme::LinearUpwind, &v.0, &v.1, &[]).unwrap()
}

/// The largest distance of `a` from `b`.
fn apart(a: &[Vec3], b: &[Vec3]) -> f64 {
    assert_eq!(a.len(), b.len());
    let far = a.iter().zip(b).map(|(a, b)| vec3::norm(vec3::sub(*a, *b)));
    far.fold(0.0, f64::max)
}

fn meets_linear(g: &FvGeometry) {
    let v = sample(g, |x| 0.4 + vec3::dot(SLOPE, x));
    let e = apart(&wide(g, &v), &vec![SLOPE; g.n_cells()]) / vec3::norm(SLOPE);
    println!("linear field: {e:.2e}");
    assert!(e < 1e-10);
}

#[test]
fn k1_a_linear_field_is_met_and_other_schemes_do_not_take_it() {
    let g = geometry(4);
    meets_linear(&g);
    let v = sample(&g, wavy);
    assert!(point_neighbour_gradient(&g, ConvScheme::Quick, &v.0, &v.1, &[]).is_none());
    let plain = FvGeometry::new(g.mesh.clone()).unwrap();
    assert!(point_neighbour_gradient(&plain, ConvScheme::LinearUpwind, &v.0, &v.1, &[]).is_none());
}

#[test]
fn k2_the_threads_do_not_change_the_bits() {
    let on = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let g = geometry(18);
            assert!(g.n_cells() > rcfd_linalg::vecops::SERIAL_LEN);
            wide(&g, &sample(&g, wavy))
        })
    };
    assert!(on(1) == on(4));
}

/// The fit from its definition, by its normal equations and Cramer's rule.
#[test]
fn k3_it_is_the_fit_to_all_cells_that_share_a_point() {
    let g = geometry(4);
    let mesh = &g.mesh;
    let v = sample(&g, wavy);
    let points: Vec<Vec<usize>> = (0..g.n_cells())
        .map(|c| {
            let faces = mesh.cell_faces(c).iter();
            faces.flat_map(|&f| mesh.face_points(f).iter().copied()).collect()
        })
        .collect();
    let x = mesh.cell_centres();
    let expected: Vec<Vec3> = (0..g.n_cells())
        .map(|c| {
            let near = (0..g.n_cells()).filter(|&o| o != c && points[o].iter().any(|p| points[c].contains(p)));
            let mut from: Vec<(Vec3, f64)> = near.map(|o| (vec3::sub(x[o], x[c]), v.0[o] - v.0[c])).collect();
            for &f in mesh.cell_faces(c).iter().filter(|&&f| f >= g.n_internal) {
                from.push((g.delta[f], v.1[f - g.n_internal] - v.0[c]));
            }
            let (mut m, mut b) = ([[0.0; 3]; 3], [0.0; 3]);
            for (d, dv) in from {
                let w = 1.0 / vec3::dot(d, d);
                for i in 0..3 {
                    b[i] += w * d[i] * dv;
                    for j in 0..3 {
                        m[i][j] += w * d[i] * d[j];
                    }
                }
            }
            let det = |a: Vec3, b: Vec3, c: Vec3| vec3::dot(a, vec3::cross(b, c));
            let whole = det(m[0], m[1], m[2]);
            [det(b, m[1], m[2]), det(m[0], b, m[2]), det(m[0], m[1], b)].map(|d| d / whole)
        })
        .collect();
    let size = expected.iter().map(|v| vec3::norm(*v)).fold(0.0, f64::max);
    let got = wide(&g, &v);
    assert!(
        apart(&got, &expected) < 1e-10 * size,
        "{:e}",
        apart(&got, &expected) / size
    );
    // the control: the fit over the faces is another one
    assert!(apart(&least_squares(&g, &v.0, &v.1), &expected) > 1e-3 * size);
}

/// Two bricks that touch along one edge, with no way from one to the other through a face.
#[test]
fn k5_cells_without_a_way_between_them_do_not_see_each_other() {
    let mut points: Vec<Vec3> = Vec::new();
    for z in 0..2 {
        for y in 0..3 {
            for x in 0..3 {
                points.push([x as f64, y as f64, z as f64]);
            }
        }
    }
    let brick = |i: usize, j: usize| {
        let a = i + 3 * j;
        let p = [a, a + 1, a + 4, a + 3, a + 9, a + 10, a + 13, a + 12];
        let quads = [
            [0, 1, 2, 3],
            [4, 5, 6, 7],
            [0, 1, 5, 4],
            [1, 2, 6, 5],
            [2, 3, 7, 6],
            [3, 0, 4, 7],
        ];
        quads.map(|q| q.map(|k| p[k]).to_vec()).to_vec()
    };
    let build = |at: &[[usize; 2]]| {
        let cells: Vec<Vec<Vec<usize>>> = at.iter().map(|b| brick(b[0], b[1])).collect();
        let none: [BoundarySpec; 0] = [];
        let mesh = Mesh::from_cell_faces(points.clone(), &cells, &none).unwrap();
        FvGeometry::new(Arc::new(mesh)).unwrap().with_point_fit()
    };
    let apart = build(&[[0, 0], [1, 1]]);
    let fit = apart.point_fit.as_ref().unwrap();
    assert!(fit.of(0).is_empty() && fit.of(1).is_empty());
    // the control: with a third brick beside both there is a way around the edge
    let joined = build(&[[0, 0], [1, 1], [1, 0]]);
    assert_eq!(joined.point_fit.as_ref().unwrap().of(0), [1, 2]);
}

#[test]
fn k6_the_fit_follows_the_moved_cells() {
    let g = geometry(4);
    let bend = |x: Vec3| [x[0] + 0.1 * x[1] * x[1], x[1] * (1.0 + 0.2 * x[2]), x[2]];
    let points = g.mesh.points().iter().map(|&x| bend(x)).collect();
    let moved = rcfd_fv::ale::move_mesh(&g, points, 0.1).unwrap().geom;
    meets_linear(&moved);
    let v = sample(&moved, wavy);
    let fresh = FvGeometry::new(moved.mesh.clone()).unwrap().with_point_fit();
    assert!(wide(&moved, &v) == wide(&fresh, &v));
    // a mesh without the choice stays without it
    let plain = FvGeometry::new(g.mesh.clone()).unwrap();
    let step = rcfd_fv::ale::move_mesh(&plain, g.mesh.points().to_vec(), 0.1).unwrap();
    assert!(step.geom.point_fit.is_none());
}
