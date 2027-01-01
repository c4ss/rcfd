//! F-1762, ADR 1818, F1: the value of a symmetry plane at the centre of its face is exact for a change along the plane, on
//! tetrahedra, on prisms and on a tilted plane.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile, Symmetry, ZeroGradient};
use rcfd_fv::gradient::least_squares;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use std::sync::Arc;

const SIDES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
const N: usize = 4;

/// The six tetrahedra of a brick, or its two prisms that stand on the y side: each cell by its faces, each point by its place.
fn cells_of_brick(prisms: bool) -> Vec<Vec<Vec<[usize; 3]>>> {
    if prisms {
        let cut = [[[0, 0], [1, 0], [1, 1]], [[0, 0], [1, 1], [0, 1]]];
        return cut
            .iter()
            .map(|t| {
                let p = |i: usize, y: usize| [t[i % 3][0], y, t[i % 3][1]];
                let mut faces = vec![vec![p(0, 0), p(1, 0), p(2, 0)], vec![p(0, 1), p(1, 1), p(2, 1)]];
                faces.extend((0..3).map(|i| vec![p(i, 0), p(i + 1, 0), p(i + 1, 1), p(i, 1)]));
                faces
            })
            .collect();
    }
    [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]]
        .iter()
        .map(|order| {
            let mut at = [0; 3];
            let mut tet = vec![at];
            for &d in order {
                at[d] = 1;
                tet.push(at);
            }
            (0..4)
                .map(|skip| (0..4).filter(|i| *i != skip).map(|i| tet[i]).collect())
                .collect()
        })
        .collect()
}

/// A box of 1 x 1 x 1, `N` bricks a side, each cut into tetrahedra or prisms; the inner points moved by up to 0.1 of a brick
/// (tetrahedra only, prisms keep flat sides), every point put through `map`.
fn cut_box(prisms: bool, map: &dyn Fn(Vec3) -> Vec3) -> Arc<FvGeometry> {
    let id = |p: [usize; 3]| p[0] + (N + 1) * (p[1] + (N + 1) * p[2]);
    let mut seed = 1u64;
    let mut points = Vec::new();
    for i in 0..(N + 1).pow(3) {
        let at = [i % (N + 1), i / (N + 1) % (N + 1), i / (N + 1) / (N + 1)];
        let inside = !prisms && at.iter().all(|a| (1..N).contains(a));
        points.push(map(at.map(|a| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let random = 2.0 * (seed >> 11) as f64 / (1u64 << 53) as f64 - 1.0;
            (a as f64 + if inside { 0.1 * random } else { 0.0 }) / N as f64
        })));
    }
    let mut cells = Vec::new();
    let mut sides = vec![Vec::new(); 6];
    for b in 0..N.pow(3) {
        let brick = [b % N, b / N % N, b / N / N];
        for cell in cells_of_brick(prisms) {
            let faces = cell.iter().map(|face| {
                let places: Vec<[usize; 3]> = face.iter().map(|p| [0, 1, 2].map(|d| brick[d] + p[d])).collect();
                let ids: Vec<usize> = places.iter().map(|p| id(*p)).collect();
                for d in 0..3 {
                    for (end, v) in [0, N].into_iter().enumerate() {
                        if places.iter().all(|p| p[d] == v) {
                            sides[2 * d + end].push(ids.clone());
                        }
                    }
                }
                ids
            });
            cells.push(faces.collect::<Vec<_>>());
        }
    }
    let specs: Vec<BoundarySpec> = SIDES
        .iter()
        .zip(sides)
        .map(|(name, faces)| BoundarySpec {
            name: name.to_string(),
            kind: PatchKind::Generic,
            faces,
        })
        .collect();
    let mesh = Mesh::from_cell_faces(points, &cells, &specs).unwrap();
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
}

/// Turn by `angle` about the unit vector `k`.
fn turn(k: Vec3, angle: f64, x: Vec3) -> Vec3 {
    let (s, c) = angle.sin_cos();
    let across = vec3::cross(k, x);
    let along = vec3::dot(k, x) * (1.0 - c);
    [0, 1, 2].map(|i| c * x[i] + s * across[i] + along * k[i])
}

/// The largest errors of the velocity and of a scalar at the faces of the plane `zmin`, and of the gradient of its cells; the
/// fields are linear, change by about 1 over the box and keep to the symmetry: along the plane they do not change with the
/// distance from it, and the speed normal to it grows with the distance.
fn errors(prisms: bool, turned: bool, face_centre: bool) -> [f64; 3] {
    let k = vec3::unit([1.0, 2.0, -1.5]);
    let angle = if turned { 31f64.to_radians() } else { 0.0 };
    let there = move |x: Vec3| turn(k, angle, x);
    let back = move |x: Vec3| turn(k, -angle, x);
    let g = cut_box(prisms, &there);
    let u_of = move |x: Vec3| {
        let y = back(x);
        there([
            0.3 + 0.9 * y[1] - 0.4 * y[0],
            -0.2 + 0.7 * y[0] + 0.1 * y[1],
            0.8 * y[2],
        ])
    };
    let t_of = move |x: Vec3| {
        let y = back(x);
        0.5 + 0.6 * y[0] - 0.8 * y[1]
    };
    let mut u = VectorField::from_fn("U", &g, u_of);
    let mut t = ScalarField::from_fn("T", &g, t_of);
    for p in g.mesh.patches() {
        let centres = g.mesh.face_centres()[p.faces()].iter();
        if p.name == "zmin" {
            u.set_bc(&g, &p.name, Box::new(Symmetry)).unwrap();
            t.set_bc(&g, &p.name, Box::new(ZeroGradient)).unwrap();
        } else {
            let (us, ts) = (centres.clone().map(|x| u_of(*x)), centres.map(|x| [t_of(*x), 0.0, 0.0]));
            u.set_bc(&g, &p.name, Box::new(FixedValue(Profile::PerFace(us.collect()))))
                .unwrap();
            t.set_bc(&g, &p.name, Box::new(FixedValue(Profile::PerFace(ts.collect()))))
                .unwrap();
        }
    }
    if face_centre {
        u.value_at_face_centre(&g, &["zmin".into()]).unwrap();
        t.value_at_face_centre(&g, &["zmin".into()]).unwrap();
        for fit in [u.planes().unwrap(), t.planes().unwrap()] {
            let largest = fit.sums().map(|(_, s)| s).fold(0.0, f64::max);
            assert!(largest > 0.1 && largest <= 1.0, "sum of the weights {largest}");
        }
    }
    let (ub, tb) = (u.boundary_values(&g), t.boundary_values(&g));
    let gradient = |k: usize| {
        let cells: Vec<f64> = u.values.iter().map(|v| v[k]).collect();
        let faces: Vec<f64> = ub.iter().map(|v| v[k]).collect();
        least_squares(&g, &cells, &faces)
    };
    let gradients = [gradient(0), gradient(1), gradient(2)];
    let mut worst = [0.0f64; 3];
    for f in g.mesh.patch("zmin").unwrap().faces() {
        let (x, i, c) = (g.mesh.face_centres()[f], f - g.n_internal, g.mesh.owner()[f]);
        worst[0] = worst[0].max(vec3::norm(vec3::sub(ub[i], u_of(x))));
        worst[1] = worst[1].max((tb[i] - t_of(x)).abs());
        for d in 0..3 {
            let mut e = [0.0; 3];
            e[d] = 1.0;
            let exact = vec3::sub(u_of(vec3::add(x, e)), u_of(x));
            for k in 0..3 {
                worst[2] = worst[2].max((gradients[k][c][d] - exact[k]).abs());
            }
        }
    }
    worst
}

#[test]
fn f1_a_change_along_the_plane_is_exact() {
    for (prisms, turned) in [(false, false), (false, true), (true, false), (true, true)] {
        let (cell, centre) = (errors(prisms, turned, false), errors(prisms, turned, true));
        println!("F1 prisms {prisms} turned {turned}: cell {cell:.2e?}, face_centre {centre:.2e?}");
        assert!(centre.iter().all(|e| *e <= 1e-11), "F1 {centre:?}");
        assert!(
            cell.iter().all(|e| *e >= 1e-3),
            "F1, with the value of the cell: {cell:?}"
        );
    }
}
