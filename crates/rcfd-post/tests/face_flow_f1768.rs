//! ADR 1824 (F-1768), checks A to C: the flow through a cut from the fluxes through the faces.

use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use rcfd_mesh::polydual::tet_to_polydual;
use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::tetmesh::{TetMesh, TetReport};
use rcfd_mesh::Mesh;
use rcfd_post::face_flow::through;
use rcfd_post::section::{duct_section, section};
use std::collections::{BTreeMap, HashSet};
use std::f64::consts::PI;

const SAME: f64 = 1e-9;

/// A number from -1 to 1 without order.
fn noise(i: usize) -> f64 {
    (i as f64 * 12.9898 + 0.7).sin() * 43758.5453 % 1.0
}

/// `n^3` cubes in the unit cube, each cut in six about the same diagonal.
fn tetrahedra(n: usize) -> TetMesh {
    let id = |i: usize, j: usize, k: usize| i + (n + 1) * (j + (n + 1) * k);
    let points: Vec<Vec3> = (0..(n + 1).pow(3))
        .map(|at| [at % (n + 1), at / (n + 1) % (n + 1), at / (n + 1).pow(2)].map(|x| x as f64 / n as f64))
        .collect();
    let mut cells = Vec::new();
    for at in 0..n.pow(3) {
        let (i, j, k) = (at % n, at / n % n, at / n.pow(2));
        let h = |b: usize| id(i + (b & 1), j + (b >> 1 & 1), k + (b >> 2));
        for (a, b) in [(1, 3), (3, 2), (2, 6), (6, 4), (4, 5), (5, 1)] {
            let mut t = [h(0), h(a), h(b), h(7)];
            let e = [1, 2, 3].map(|i| vec3::sub(points[t[i]], points[t[0]]));
            if vec3::dot(e[0], vec3::cross(e[1], e[2])) < 0.0 {
                t.swap(1, 2);
            }
            cells.push(t);
        }
    }
    let mut outside: BTreeMap<[usize; 3], [usize; 3]> = BTreeMap::new();
    for t in &cells {
        for f in [[1, 2, 3], [0, 3, 2], [0, 1, 3], [0, 2, 1]].map(|f| f.map(|k: usize| t[k])) {
            let mut key = f;
            key.sort_unstable();
            if outside.remove(&key).is_none() {
                outside.insert(key, f);
            }
        }
    }
    TetMesh {
        surface: TriSurface::new(points.clone(), outside.into_values().collect()),
        points,
        cells,
        report: TetReport::default(),
    }
}

/// The unit cube in four kinds of cells; the inner points of the second and third are off their places.
fn meshes() -> Vec<(&'static str, Mesh)> {
    let moved = |m: &Mesh| {
        let bump = |p: Vec3| p.iter().map(|x| (PI * x).sin()).product::<f64>();
        let way = |p: Vec3, k: usize| 0.05 * bump(p) * (9.0 * p[(k + 1) % 3] + k as f64).sin();
        warp(m, |p| [0, 1, 2].map(|k| p[k] + way(p, k))).unwrap()
    };
    let names = BTreeMap::new();
    let boxes = box_mesh([8, 7, 6], [1.0; 3], [Grading::Uniform; 3]).unwrap();
    let tets = tetrahedra(6);
    vec![
        ("warped boxes", moved(&boxes)),
        ("boxes", boxes),
        ("moved tetrahedra", moved(&tets.to_mesh(&names).unwrap())),
        ("tetrahedra", tets.to_mesh(&names).unwrap()),
        ("polyhedra", tet_to_polydual(&tets, &names).unwrap()),
    ]
}

/// The sum of `edge(a, b)` round each face, `a < b` its ends, so that what enters a cell also leaves it.
fn round(m: &Mesh, edge: impl Fn(usize, usize) -> f64) -> Vec<f64> {
    let of = |f: usize| {
        let p = m.face_points(f);
        let side = |i: usize| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            if a < b {
                edge(a, b)
            } else {
                -edge(b, a)
            }
        };
        (0..p.len()).map(side).sum()
    };
    (0..m.n_faces()).map(of).collect()
}

fn uniform(m: &Mesh, u: Vec3) -> Vec<f64> {
    m.face_area_vectors().iter().map(|a| vec3::dot(*a, u)).collect()
}

#[test]
fn a_a_uniform_velocity_through_any_plane() {
    let u = [1.3, -0.4, 0.7];
    let planes = [
        ([0.37, 0.5, 0.5], [1.0, 0.0, 0.0]),
        ([0.5, 0.5, 0.5], [1.0, 0.0, 0.0]),
        ([0.5, 0.5, 0.5], [0.0, 0.0, -2.0]),
        ([0.45, 0.4, 0.6], [1.0, 0.3, -0.2]),
        ([0.1, 0.5, 0.5], [1.0, 0.8, 0.1]),
        ([0.9, 0.9, 0.8], [0.5, 0.6, 0.7]),
        ([0.5, 0.5, 0.5], [1.0, 1.0, 1.0]),
    ];
    for (name, m) in meshes() {
        let phi = uniform(&m, u);
        for (place, normal) in planes {
            let cut = section(&m, place, normal).unwrap().unwrap();
            let exact: f64 = cut.surface.area_vectors().iter().map(|a| vec3::dot(*a, u)).sum();
            let off = through(&m, &phi, (place, normal), &cut.cells()) - exact;
            println!("A {name} {place:?} {normal:?}: {exact:.4}, off by {off:.1e}");
            assert!(off.abs() <= SAME * exact.abs(), "{name} {place:?} {normal:?}: {off:e}");
        }
    }
}

#[test]
fn b_each_cut_of_a_duct_has_the_same_flow() {
    for (name, m) in meshes() {
        let outer: HashSet<(usize, usize)> = (m.n_internal_faces()..m.n_faces())
            .flat_map(|f| {
                let p = m.face_points(f);
                (0..p.len()).map(move |i| (p[i], p[(i + 1) % p.len()]))
            })
            .map(|(a, b)| (a.min(b), a.max(b)))
            .collect();
        let size = 1.0 / 36.0;
        let wild = round(&m, |a, b| {
            if outer.contains(&(a, b)) {
                0.0
            } else {
                size * noise(a * 7919 + b)
            }
        });
        let phi: Vec<f64> = uniform(&m, [1.0, 0.0, 0.0])
            .iter()
            .zip(&wild)
            .map(|(a, b)| a + b)
            .collect();
        let most = wild.iter().fold(0.0, |a: f64, b| a.max(b.abs()));
        let mut worst: f64 = 0.0;
        for i in 0..12 {
            let place = [0.3 + 0.4 * i as f64 / 11.0, 0.5, 0.5];
            for normal in [[1.0, 0.0, 0.0], [1.0, 0.25, -0.2], [1.0, -0.1, 0.3]] {
                let cut = duct_section(&m, place, normal).unwrap().unwrap();
                worst = worst.max((through(&m, &phi, (place, normal), &cut.cells()) - 1.0).abs());
            }
        }
        println!("B {name}: one face of {size:.3} m2 has up to {most:.3} more; the flow is off by {worst:.1e}");
        assert!(most >= size && worst <= SAME, "{name}: {most} {worst:e}");
    }
}

/// `nx` x `ny` unit cubes, without those at `holes`.
fn cubes(nx: usize, ny: usize, holes: impl Fn(usize, usize) -> bool) -> Mesh {
    let point = |i: usize, j: usize, k: usize| i + (nx + 1) * (j + (ny + 1) * k);
    let n = (nx + 1) * (ny + 1);
    let points = (0..2 * n).map(|v| [v % (nx + 1), v / (nx + 1) % (ny + 1), v / n].map(|x| x as f64));
    let mut cells = Vec::new();
    for (i, j) in (0..nx * ny).map(|c| (c % nx, c / nx)).filter(|c| !holes(c.0, c.1)) {
        let p = |v: usize| point(i + (v & 1), j + (v >> 1 & 1), v >> 2);
        let sides = [
            [0, 4, 6, 2],
            [1, 3, 7, 5],
            [0, 1, 5, 4],
            [2, 6, 7, 3],
            [0, 2, 3, 1],
            [4, 5, 7, 6],
        ];
        cells.push(sides.map(|s| s.map(p).to_vec()).to_vec());
    }
    Mesh::from_cell_faces(points.collect(), &cells, &[]).unwrap()
}

/// The fluxes of a plane flow with the stream function `psi`: between two points flows the difference of their values.
fn stream(m: &Mesh, psi: impl Fn(Vec3) -> f64) -> Vec<f64> {
    let p = m.points();
    round(m, |a, b| psi(p[a]) * (p[b][2] - p[a][2]))
}

#[test]
fn c_only_the_duct_of_the_cut_counts() {
    // two legs between y = 0 to 2 and 3 to 5, joined beyond x = 6
    let m = cubes(7, 5, |i, j| j == 2 && i < 6);
    let phi = stream(&m, |p| match p[1] as usize {
        0 => 0.0,
        2 | 3 if p[0] <= 6.0 => 3.0,
        5 => 1.0,
        _ => noise((p[0] + 8.0 * p[1]) as usize),
    });
    for x in [1.3, 2.0, 3.7] {
        for (y, normal, exact) in [(0.9, [1.0, 0.1, 0.0], 3.0), (4.2, [-1.0, 0.1, 0.0], 2.0)] {
            let place = [x, y, 0.5];
            let cut = duct_section(&m, place, normal).unwrap().unwrap();
            assert_eq!((cut.parts, cut.taken), (2, 1), "{place:?}");
            let q = through(&m, &phi, (place, normal), &cut.cells());
            println!("C leg at {place:?}: {q}");
            assert!((q - exact).abs() <= SAME * exact, "{place:?}: {q}");
        }
    }
    // a bar right across the duct, with more flow on one side of it
    let m = cubes(7, 3, |i, j| (i, j) == (3, 1));
    let phi = stream(&m, |p| match p[1] as usize {
        0 => 0.0,
        3 => 2.0,
        _ if (3.0..=4.0).contains(&p[0]) => 1.7,
        _ => noise((p[0] + 8.0 * p[1]) as usize),
    });
    for (x, taken) in [(1.5, 1), (3.5, 2), (3.8, 2), (5.2, 1)] {
        let (place, normal) = ([x, 1.5, 0.5], [1.0, 0.0, 0.0]);
        let cut = duct_section(&m, place, normal).unwrap().unwrap();
        assert_eq!(cut.taken, taken, "{x}");
        let q = through(&m, &phi, (place, normal), &cut.cells());
        println!("C bar at x = {x}: {q}");
        assert!((q - 2.0).abs() <= SAME * 2.0, "{x}: {q}");
    }
}
