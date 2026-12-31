//! ADR 1796 (F-1740), checks A to G: slopes of a cell field where the cells across the faces lie nearly in one plane, as
//! beside tetrahedra at an edge of a body, and the same bits as before everywhere else.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::FvGeometry;
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use rcfd_mesh::polydual::tet_to_polydual;
use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetMesh, TetOptions, TetReport};
use rcfd_mesh::Mesh;
use rcfd_post::interpolate::{InterpMode, Interpolator};
use rcfd_post::slopes::poorly_surrounded;
use rcfd_post::structural::node_values;
use rcfd_post::surfaces::{cell_gradients, cut_plane, PointCloud};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

const SAME: f64 = 1e-9;
/// The slope of the linear field.
const SLOPE: Vec3 = [1.0, 2.0, -3.0];

fn linear(p: Vec3) -> f64 {
    0.5 + vec3::dot(SLOPE, p)
}

fn wave(p: Vec3) -> f64 {
    (3.0 * p[0]).sin() * (2.0 * p[1]).cos() + p[2] * p[2]
}

fn at_cells(m: &Mesh, f: impl Fn(Vec3) -> f64) -> Vec<f64> {
    m.cell_centres().iter().map(|c| f(*c)).collect()
}

/// `n^3` cubes in the unit cube, each cut in six about the same diagonal; `moved`: with the inner points off the grid.
fn grid(n: usize, moved: bool) -> TetMesh {
    let id = |i: usize, j: usize, k: usize| i + (n + 1) * (j + (n + 1) * k);
    let mut points = Vec::new();
    for at in 0..(n + 1).pow(3) {
        let q = [at % (n + 1), at / (n + 1) % (n + 1), at / (n + 1).pow(2)].map(|x| x as f64 / n as f64);
        let inner = q.iter().all(|x| *x > 0.0 && *x < 1.0);
        let w = 91.7 * q[0] + 47.3 * q[1] + 23.9 * q[2];
        let off = |d: usize| {
            if moved && inner {
                0.12 * (w + d as f64).sin() / n as f64
            } else {
                0.0
            }
        };
        points.push([0, 1, 2].map(|d| q[d] + off(d)));
    }
    let volume = |t: &[usize; 4]| {
        let e = [1, 2, 3].map(|i| vec3::sub(points[t[i]], points[t[0]]));
        vec3::dot(e[0], vec3::cross(e[1], e[2]))
    };
    let mut cells = Vec::new();
    for at in 0..n.pow(3) {
        let (i, j, k) = (at % n, at / n % n, at / n.pow(2));
        let h = |b: usize| id(i + (b & 1), j + (b >> 1 & 1), k + (b >> 2));
        for (a, b) in [(1, 3), (3, 2), (2, 6), (6, 4), (4, 5), (5, 1)] {
            let mut t = [h(0), h(a), h(b), h(7)];
            if volume(&t) < 0.0 {
                t.swap(1, 2);
            }
            cells.push(t);
        }
    }
    let mut outside: BTreeMap<[usize; 3], [usize; 3]> = BTreeMap::new();
    for t in &cells {
        for f in [
            [t[1], t[2], t[3]],
            [t[0], t[3], t[2]],
            [t[0], t[1], t[3]],
            [t[0], t[2], t[1]],
        ] {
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

/// rcfd's own tetrahedra of `size` in the unit cube.
fn meshed(size: f64) -> TetMesh {
    let points = (0..8).map(|i| [0, 1, 2].map(|d| f64::from(i >> d & 1))).collect();
    let sides = [
        [0, 4, 6, 2],
        [1, 3, 7, 5],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 2, 3, 1],
        [4, 5, 7, 6],
    ];
    let half = |q: &[usize; 4]| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]];
    let options = TetOptions {
        size: Some(size),
        ..TetOptions::default()
    };
    tetrahedralize(
        &TriSurface::new(points, sides.iter().flat_map(half).collect()),
        &options,
    )
    .unwrap()
}

/// The six meshes, and whether each has poorly surrounded cells.
fn meshes() -> Vec<(&'static str, Mesh, bool)> {
    let names = BTreeMap::new();
    let tets = |t: TetMesh| t.to_mesh(&names).unwrap();
    vec![
        ("tetrahedra of a grid", tets(grid(8, false)), true),
        ("the same, moved", tets(grid(8, true)), true),
        ("own tetrahedra of 0.15", tets(meshed(0.15)), true),
        ("own tetrahedra of 0.08", tets(meshed(0.08)), true),
        ("polyhedra", tet_to_polydual(&grid(8, true), &names).unwrap(), false),
        (
            "hexahedra",
            box_mesh([12; 3], [1.0; 3], [Grading::Uniform; 3]).unwrap(),
            false,
        ),
    ]
}

#[test]
fn a_a_linear_field_has_its_slope_in_every_cell() {
    for (name, m, poor) in meshes() {
        let n = poorly_surrounded(&m).len();
        assert_eq!(n > 0, poor, "{name}: {n}");
        let g = cell_gradients(&m, &at_cells(&m, linear));
        let off = g.iter().map(|g| vec3::norm(vec3::sub(*g, SLOPE))).fold(0.0, f64::max);
        println!(
            "A {name}: {n} of {} cells poorly surrounded, slope off by {off:.1e}",
            m.n_cells()
        );
        assert!(off <= SAME * vec3::norm(SLOPE), "{name}: {off:e}");
    }
}

#[test]
fn b_a_slice_and_points_show_a_linear_field() {
    for (name, m, _) in meshes() {
        let v = at_cells(&m, linear);
        let cut = cut_plane(&m, [0.0, 0.0, 0.03], [0.0, 0.0, 1.0]).unwrap();
        let near = |values: &[f64], points: &[Vec3]| {
            for (v, p) in values.iter().zip(points) {
                assert!((v - linear(*p)).abs() <= SAME * 6.5, "{name} {p:?}: {v}");
            }
        };
        near(&cut.facet_scalar(&m, &v).unwrap(), &cut.centroids());
        near(&cut.vertex_scalar(&m, &v).unwrap(), &cut.points);
        let cloud = PointCloud::rake([0.01, 0.02, 0.01], [0.99, 0.985, 0.99], 200).unwrap();
        let (values, inside) = cloud.sample(&FvGeometry::new(Arc::new(m)).unwrap(), &v).unwrap();
        assert!(inside.iter().all(|i| *i));
        near(&values, &cloud.points);
    }
}

/// D3: 30 times the steepest slope to a cell of the fit.
#[test]
fn c_the_slope_is_bounded_for_any_values() {
    for (name, m, poor) in meshes() {
        let v: Vec<f64> = (0..m.n_cells())
            .map(|c| (c as f64 * 12.9898).sin() * 43758.5453 % 1.0)
            .collect();
        let g = cell_gradients(&m, &v);
        let mut worst: f64 = 0.0;
        for fit in poorly_surrounded(&m) {
            let c = fit.cell;
            let way = |o: usize| vec3::norm(vec3::sub(m.cell_centres()[o], m.cell_centres()[c]));
            let steepest = fit
                .weights
                .iter()
                .map(|(o, _)| (v[*o] - v[c]).abs() / way(*o))
                .fold(0.0, f64::max);
            worst = worst.max(vec3::norm(g[c]) / steepest);
        }
        println!("C {name}: slope at most {worst:.2} times the steepest");
        assert!(worst <= 30.0 && (worst > 0.0) == poor, "{name}: {worst}");
    }
}

/// `cell_gradients` as it was before F-1740.
fn before(mesh: &Mesh, values: &[f64]) -> Vec<Vec3> {
    let cc = mesh.cell_centres();
    let mut m = vec![[[0.0; 3]; 3]; mesh.n_cells()];
    let mut rhs = vec![[0.0; 3]; mesh.n_cells()];
    for f in 0..mesh.n_internal_faces() {
        let (o, nb) = (mesh.owner()[f], mesh.neighbour()[f]);
        for (a, b) in [(o, nb), (nb, o)] {
            let d = vec3::sub(cc[b], cc[a]);
            for i in 0..3 {
                for j in 0..3 {
                    m[a][i][j] += d[i] * d[j];
                }
                rhs[a][i] += d[i] * (values[b] - values[a]);
            }
        }
    }
    let solved = |(m, b): (&[[f64; 3]; 3], &Vec3)| {
        let tr = (m[0][0] + m[1][1] + m[2][2]).max(1e-300);
        let mut a = *m;
        for (k, row) in a.iter_mut().enumerate() {
            if row[k] <= 1e-9 * tr {
                row[k] += tr;
            }
        }
        let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
        if det.abs() < 1e-300 {
            return [0.0; 3];
        }
        let cof = |i: usize, j: usize| {
            let (i1, i2) = ((i + 1) % 3, (i + 2) % 3);
            let (j1, j2) = ((j + 1) % 3, (j + 2) % 3);
            a[i1][j1] * a[i2][j2] - a[i1][j2] * a[i2][j1]
        };
        let mut x = [0.0; 3];
        for (i, xi) in x.iter_mut().enumerate() {
            for (j, bj) in b.iter().enumerate() {
                *xi += cof(j, i) / det * bj;
            }
        }
        x
    };
    m.iter().zip(&rhs).map(solved).collect()
}

#[test]
fn d_well_surrounded_cells_keep_every_bit() {
    let mut all = meshes();
    let fine = Grading::Expansion(1000.0);
    let box_of = |n, l, g| box_mesh(n, l, g).unwrap();
    all.push((
        "one layer",
        box_of([20, 15, 1], [2.0, 1.0, 0.1], [Grading::Uniform; 3]),
        false,
    ));
    all.push((
        "one row",
        box_of([1, 15, 1], [0.1, 1.0, 0.1], [Grading::Uniform; 3]),
        false,
    ));
    all.push(("one cell", box_of([1, 1, 1], [1.0; 3], [Grading::Uniform; 3]), false));
    let thin = box_of([10, 20, 6], [1.0; 3], [Grading::Uniform, fine, Grading::Uniform]);
    all.push((
        "stretched, bent",
        warp(&thin, |p| {
            let (r, a) = (2.0 - p[1], 1.2 * p[0]);
            [r * a.cos(), r * a.sin(), p[2]]
        })
        .unwrap(),
        false,
    ));
    for (name, m, poor) in all {
        let changed: BTreeSet<usize> = poorly_surrounded(&m).iter().map(|f| f.cell).collect();
        assert_eq!(!changed.is_empty(), poor, "{name}: {}", changed.len());
        let v = at_cells(&m, wave);
        let (now, old) = (cell_gradients(&m, &v), before(&m, &v));
        for c in (0..m.n_cells()).filter(|c| !changed.contains(c)) {
            assert_eq!(now[c].map(f64::to_bits), old[c].map(f64::to_bits), "{name}, cell {c}");
        }
    }
}

#[test]
fn e_one_layer_oblique_to_the_axes() {
    let flat = box_mesh([10, 8, 1], [1.0, 1.0, 0.1], [Grading::Uniform; 3]).unwrap();
    // turned about x, then about z
    let turn = |p: Vec3| {
        let ((s, c), (t, d)) = (0.5f64.sin_cos(), 0.7f64.sin_cos());
        let q = [p[0], c * p[1] - s * p[2], s * p[1] + c * p[2]];
        [d * q[0] - t * q[1], t * q[0] + d * q[1], q[2]]
    };
    let across = turn([0.0, 0.0, 1.0]);
    let m = warp(&flat, turn).unwrap();
    let within = vec3::sub(SLOPE, vec3::scale(across, vec3::dot(SLOPE, across)));
    for g in cell_gradients(&m, &at_cells(&m, linear)) {
        let off = vec3::norm(vec3::sub(g, within));
        assert!(off <= SAME * vec3::norm(SLOPE), "{g:?} {within:?}");
    }
}

/// The field on another mesh as `interpolate.rs` had it before F-1740: with the slopes of [`before`], clipped to the values of
/// the source cell and its neighbours.
fn put_before(m: &Mesh, v: &[f64], nearest: &[usize], target: &Mesh) -> Vec<f64> {
    let g = before(m, v);
    let one = |(&c, x): (&usize, &Vec3)| {
        let (mut lo, mut hi) = (v[c], v[c]);
        for n in m.cell_neighbours(c) {
            (lo, hi) = (lo.min(v[n]), hi.max(v[n]));
        }
        (v[c] + vec3::dot(g[c], vec3::sub(*x, m.cell_centres()[c]))).clamp(lo, hi)
    };
    nearest.iter().zip(target.cell_centres()).map(one).collect()
}

#[test]
fn f_a_field_on_another_mesh() {
    let target = box_mesh([17; 3], [1.0; 3], [Grading::Uniform; 3]).unwrap();
    for (name, m, _) in meshes() {
        let v = at_cells(&m, wave);
        let on = Interpolator::new(&m, &target).unwrap();
        let now = on.scalar(&v, InterpMode::NonConservative).unwrap();
        let old = put_before(&m, &v, on.nearest_cells(), &target);
        let changed: BTreeSet<usize> = poorly_surrounded(&m).iter().map(|f| f.cell).collect();
        let mut worst = [0.0f64; 2];
        for (i, x) in target.cell_centres().iter().enumerate() {
            if changed.contains(&on.nearest_cells()[i]) {
                worst = [
                    worst[0].max((now[i] - wave(*x)).abs()),
                    worst[1].max((old[i] - wave(*x)).abs()),
                ];
            } else {
                assert_eq!(now[i].to_bits(), old[i].to_bits(), "{name} {i}");
            }
        }
        println!("F {name}: error {:.3}, before {:.3}", worst[0], worst[1]);
        if name == "own tetrahedra of 0.08" {
            assert!(worst[0] < 0.41 && worst[0] < worst[1], "{worst:?}");
        }
    }
}

#[test]
fn g_node_values_of_a_linear_field() {
    for (name, m, _) in meshes() {
        for (v, p) in node_values(&m, &at_cells(&m, linear)).unwrap().iter().zip(m.points()) {
            assert!((v - linear(*p)).abs() <= SAME * 6.5, "{name} {p:?}: {v}");
        }
    }
}
