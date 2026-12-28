//! ADR 1655 (F-1549): the partner faces of a periodic pair are found through a grid of cubes. Checks E1 to E3 and T1 of the
//! registration; the search over all faces that it replaces is written out here as the comparison.

use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use rcfd_fv::geometry::{nearest_within, FvGeometry};
use rcfd_mesh::gen::{annulus_sector, box_mesh, Grading};
use rcfd_mesh::{BoundarySpec, Mesh, Patch, PatchKind};
use std::sync::Arc;
use std::time::Instant;

/// The search before F-1549, word for word but for its arguments.
fn old_map(mesh: &Mesh, p: &Patch) -> Result<Vec<usize>> {
    let (patch, partner) = (p.name.as_str(), p.periodic_with.as_deref().unwrap());
    let rotation = p.rotation.as_ref();
    let q = mesh.patch(partner).unwrap();
    if p.size != q.size {
        return Err(Error::Mesh(format!(
            "periodic patches {patch}/{partner} differ in face count"
        )));
    }
    let cf = mesh.face_centres();
    let mean = |r: std::ops::Range<usize>| {
        let mut m = [0.0; 3];
        let n = r.len() as f64;
        for f in r {
            vec3::axpy(&mut m, 1.0 / n, cf[f]);
        }
        m
    };
    let shift = if rotation.is_some() {
        [0.0; 3]
    } else {
        vec3::sub(mean(q.faces()), mean(p.faces()))
    };
    let scale = (vec3::norm(shift)).max(1e-30);
    let mut used = vec![false; q.size];
    let mut out = Vec::with_capacity(p.size);
    for f in p.faces() {
        let target = match rotation {
            Some(r) => r.apply_point(cf[f]),
            None => vec3::add(cf[f], shift),
        };
        let (mut best, mut best_d) = (usize::MAX, f64::INFINITY);
        for g in q.faces() {
            let d = vec3::norm(vec3::sub(cf[g], target));
            if d < best_d {
                best_d = d;
                best = g;
            }
        }
        let tol = 1e-6 * scale.max(mesh.total_volume().cbrt());
        if best_d > tol || used[best - q.start] {
            return Err(Error::Mesh(format!(
                "periodic patches {patch}/{partner} are not matched by the periodic transform"
            )));
        }
        used[best - q.start] = true;
        out.push(best);
    }
    Ok(out)
}

/// The maps of all periodic patches by the old search, or the text of the first error, as `FvGeometry::new` goes through them.
fn old_maps(mesh: &Mesh) -> std::result::Result<Vec<Option<Vec<usize>>>, String> {
    let of = |p: &Patch| p.periodic_with.is_some().then(|| old_map(mesh, p)).transpose();
    mesh.patches()
        .iter()
        .map(|p| of(p).map_err(|e| e.to_string()))
        .collect()
}

fn new_maps(mesh: &Mesh) -> std::result::Result<Vec<Option<Vec<usize>>>, String> {
    let g = FvGeometry::new(Arc::new(mesh.clone())).map_err(|e| e.to_string())?;
    Ok(g.periodic_partner)
}

/// How a mesh is bent: `x` goes along the box, or around z from the radius 1 to 2 by this angle.
#[derive(Clone, Copy)]
enum Shape {
    Box,
    Sector(f64),
}

/// Six tetrahedra in each cell of an `n` grid over the unit box, with the patches `xmin` and `xmax`; opposite sides are divided
/// alike.
fn tetrahedra(n: [usize; 3], shape: Shape) -> Mesh {
    let id = |i: usize, j: usize, k: usize| (i * (n[1] + 1) + j) * (n[2] + 1) + k;
    let mut points = Vec::new();
    for i in 0..=n[0] {
        for j in 0..=n[1] {
            for k in 0..=n[2] {
                let [x, y, z] = [i as f64 / n[0] as f64, j as f64 / n[1] as f64, k as f64 / n[2] as f64];
                points.push(match shape {
                    Shape::Box => [x, y, z],
                    Shape::Sector(a) => [(1.0 + y) * (a * x).cos(), (1.0 + y) * (a * x).sin(), z],
                });
            }
        }
    }
    let mut cells = Vec::new();
    for i in 0..n[0] {
        for j in 0..n[1] {
            for k in 0..n[2] {
                // from the lower to the upper corner of the cell, one axis after the other
                for o in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                    let mut at = [i, j, k];
                    let mut t = vec![id(i, j, k)];
                    for d in o {
                        at[d] += 1;
                        t.push(id(at[0], at[1], at[2]));
                    }
                    let faces = [[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]];
                    cells.push(faces.map(|f| f.map(|v| t[v]).to_vec()).to_vec());
                }
            }
        }
    }
    let layer = (n[1] + 1) * (n[2] + 1);
    let side = |name: &str, i: usize| BoundarySpec {
        name: name.into(),
        kind: PatchKind::Wall,
        faces: (cells.iter().flatten())
            .filter(|f| f.iter().all(|v| v / layer == i))
            .cloned()
            .collect(),
    };
    let sides = [side("xmin", 0), side("xmax", n[0])];
    Mesh::from_cell_faces(points, &cells, &sides).unwrap()
}

/// `mesh` with the pair `a`, `b`: by a shift, or by a rotation about z.
fn paired(mut mesh: Mesh, a: &str, b: &str, turn: Option<f64>) -> Mesh {
    match turn {
        Some(t) => mesh.set_periodic_rotation(a, b, [0.0; 3], [0.0, 0.0, 1.0], t).unwrap(),
        None => {
            mesh.set_periodic(a, b).unwrap();
            mesh.set_periodic(b, a).unwrap();
        }
    }
    mesh
}

/// `mesh` with its points moved by `f`.
fn moved(mesh: &Mesh, f: impl Fn(Vec3) -> Vec3) -> Mesh {
    let mut t = mesh.topology().clone();
    for p in t.points.iter_mut() {
        *p = f(*p);
    }
    Mesh::from_topology(t).unwrap()
}

/// The patches of a box whose faces look along -x and +x.
fn ends(mesh: &Mesh) -> [String; 2] {
    [-1.0, 1.0].map(|s| {
        let along = |p: &&Patch| vec3::unit(mesh.face_area_vectors()[p.start])[0] * s > 0.9;
        mesh.patches().iter().find(along).unwrap().name.clone()
    })
}

fn hexahedra(n: [usize; 3], grading: Grading) -> Mesh {
    let m = box_mesh(n, [1.0; 3], [Grading::Uniform, grading, grading]).unwrap();
    let [a, b] = ends(&m);
    paired(m, &a, &b, None)
}

const ANGLE: f64 = std::f64::consts::FRAC_PI_3;

#[test]
fn e1_meshes_that_match_keep_their_map() {
    let sector = |around: usize| annulus_sector(around, 7, 1.0, 2.0, ANGLE, Grading::Expansion(5.0), 0.1).unwrap();
    for (what, mesh) in [
        ("hexahedra, box", hexahedra([4, 6, 5], Grading::Uniform)),
        ("hexahedra, graded box", hexahedra([4, 9, 8], Grading::Expansion(50.0))),
        ("hexahedra, sector", sector(6)),
        ("hexahedra, sector of one cell", sector(1)),
        (
            "tetrahedra, box",
            paired(tetrahedra([3, 5, 4], Shape::Box), "xmin", "xmax", None),
        ),
        (
            "tetrahedra, sector",
            paired(tetrahedra([3, 5, 4], Shape::Sector(ANGLE)), "xmin", "xmax", Some(ANGLE)),
        ),
    ] {
        let (old, new) = (old_maps(&mesh).unwrap(), new_maps(&mesh).unwrap());
        assert_eq!(new, old, "{what}");
        let faces: Vec<usize> = new.iter().flatten().map(Vec::len).collect();
        println!("E1 {what}: {faces:?} faces");
        assert_eq!(faces.len(), 2, "{what}");
        for (p, map) in mesh.patches().iter().zip(&new) {
            if let Some(map) = map {
                let mut all = map.clone();
                all.sort_unstable();
                let q = mesh.patch(p.periodic_with.as_deref().unwrap()).unwrap();
                assert!(all.into_iter().eq(q.faces()), "{what}: a face twice or never");
            }
        }
    }
}

#[test]
fn e2_faults_are_refused_with_the_same_text() {
    let tet = |shape, turn| paired(tetrahedra([3, 5, 4], shape), "xmin", "xmax", turn);
    let hex = hexahedra([4, 6, 5], Grading::Uniform);
    // an inner point of the side at x = 1
    let out = |p: Vec3| {
        let inner = p[0] > 0.999 && p[1] > 0.01 && p[1] < 0.25 && p[2] > 0.01 && p[2] < 0.3;
        [p[0], p[1] + if inner { 1e-3 } else { 0.0 }, p[2]]
    };
    // the layers of the side at x = 1 shrink to 1e-7 together, those at x = 0 stay
    let thin = |p: Vec3| [p[0], if p[0] > 0.999 { 0.5 + 1e-7 * p[1] } else { p[1] }, p[2]];
    // both sides, but for the shift of one layer of points, so that two faces have one nearest partner within the tolerance
    let twice = |p: Vec3| {
        let y = 1e-8 * p[1];
        let odd = p[0] < 0.001 && p[1] > 0.1 && p[1] < 0.9;
        [p[0], if odd { 0.02 * y } else { y }, p[2]]
    };
    let mut counts = hex.clone();
    let other = (counts.patches().iter())
        .find(|p| p.periodic_with.is_none() && p.size != counts.patch(&ends(&hex)[0]).unwrap().size)
        .map(|p| p.name.clone())
        .unwrap();
    counts.set_periodic(&ends(&hex)[0], &other).unwrap();
    let too_far = Some(ANGLE + 0.1f64.to_radians());
    for (what, says, mesh) in [
        ("hexahedra, a point out", "not matched", moved(&hex, out)),
        (
            "tetrahedra, a point out",
            "not matched",
            moved(&tet(Shape::Box, None), out),
        ),
        (
            "hexahedra, turned too far",
            "not matched",
            paired(
                annulus_sector(6, 7, 1.0, 2.0, ANGLE, Grading::Uniform, 0.1).unwrap(),
                "theta_min",
                "theta_max",
                too_far,
            ),
        ),
        (
            "tetrahedra, turned too far",
            "not matched",
            tet(Shape::Sector(ANGLE), too_far),
        ),
        ("hexahedra, thin layers on one side", "not matched", moved(&hex, thin)),
        (
            "tetrahedra, thin layers on one side",
            "not matched",
            moved(&tet(Shape::Box, None), thin),
        ),
        ("hexahedra, a partner twice", "not matched", moved(&hex, twice)),
        ("hexahedra, other counts", "differ in face count", counts),
    ] {
        let (old, new) = (old_maps(&mesh).unwrap_err(), new_maps(&mesh).unwrap_err());
        println!("E2 {what}: {new}");
        assert_eq!(new, old, "{what}");
        assert!(new.contains(says), "{what}: {new}");
    }
}

/// The nearest of `points`, of equal distances the first, if within `tol`: the old search for points.
fn old_nearest(t: Vec3, points: &[Vec3], tol: f64) -> Option<usize> {
    let (mut best, mut best_d) = (usize::MAX, f64::INFINITY);
    for (g, p) in points.iter().enumerate() {
        let d = vec3::norm(vec3::sub(*p, t));
        if d < best_d {
            best_d = d;
            best = g;
        }
    }
    (best_d <= tol).then_some(best)
}

/// Compare for all targets: how many have a partner.
fn compare(what: &str, targets: &[Vec3], points: &[Vec3], tol: f64) -> usize {
    let new = nearest_within(targets, points, tol);
    assert_eq!(new.len(), targets.len());
    for (t, n) in targets.iter().zip(&new) {
        assert_eq!(*n, old_nearest(*t, points, tol), "{what}: {t:?}");
    }
    new.iter().flatten().count()
}

#[test]
fn e3_points_alone() {
    // numbers in 0..1 from a fixed start (Knuth's 64-bit linear congruence, as in MMIX)
    let mut x = 1549u64;
    let mut random = || {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (x >> 11) as f64 / (1u64 << 53) as f64
    };
    for tol in [1e-12, 1e-6, 1.0] {
        // the origin of the points in tolerances: beside zero, and so far out that rounding counts
        for far in [0.0, -7.0, 1e6, -1e13] {
            let mut cloud = |n: usize| -> Vec<Vec3> {
                let one = |_| [0; 3].map(|_| tol * (far + 6.0 * random()));
                (0..n).map(one).collect()
            };
            let (points, targets) = (cloud(300), cloud(600));
            let n = compare(&format!("tolerance {tol:e}, {far:e} out"), &targets, &points, tol);
            println!("E3 tolerance {tol:e}, {far:e} out: {n} of 600 with a partner");
            assert!(n > 0);
        }
    }
    // a lattice in an order of its own; targets halfway between two, four and eight of its points, and on them
    let spread = |n: usize, h: f64| -> Vec<Vec3> {
        let at = |i: usize| [i % n, i / n % n, i / (n * n)].map(|c| c as f64 * h);
        (0..n * n * n).map(|i| at(i * 37 % (n * n * n))).collect()
    };
    let (points, targets) = (spread(5, 1.0), spread(9, 0.5));
    let equal = targets.iter().filter(|t| {
        let d: Vec<f64> = points.iter().map(|p| vec3::norm(vec3::sub(*p, **t))).collect();
        let least = d.iter().copied().fold(f64::INFINITY, f64::min);
        d.iter().filter(|x| **x == least).count() > 1
    });
    assert_eq!(equal.count(), 9 * 9 * 9 - 125);
    for tol in [0.4, 0.5, 0.75, 1.0, 3.0] {
        println!(
            "E3 lattice, tolerance {tol}: {}",
            compare("lattice", &targets, &points, tol)
        );
    }
    // each point three times
    let threefold = [points.clone(), points.clone(), points].concat();
    assert_eq!(compare("coincident", &targets, &threefold, 1.0), 729);
    assert_eq!(nearest_within(&targets, &[], 1.0), vec![None; 729]);
}

/// T1 has no limit: a machine that has other work must not fail it.
#[test]
fn t1_the_time_for_5000_faces_a_side() {
    let mesh = hexahedra([200, 100, 50], Grading::Uniform);
    let timed = |f: &dyn Fn() -> Vec<Option<Vec<usize>>>| {
        let t = Instant::now();
        (f(), t.elapsed().as_secs_f64())
    };
    let (old, old_time) = timed(&|| old_maps(&mesh).unwrap());
    let shared = Arc::new(mesh.clone());
    let (new, whole) = timed(&|| FvGeometry::new(shared.clone()).unwrap().periodic_partner);
    assert_eq!(new, old);
    println!(
        "T1, {} cells, 5000 faces a side: the old search alone {old_time:.3} s, the whole new geometry {whole:.3} s",
        mesh.n_cells()
    );
}
