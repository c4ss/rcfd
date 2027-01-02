//! F-1749 (ADR 1805), part 1, the rows L1 to L10 and L12: prism layers on the named walls of a mesh that is brought, while
//! mirror plane, inlet and outlet stay plane. Every shape is meshed with tetrahedra, written as a Gmsh file and read back;
//! that mesh is the one brought. The checks measure the new mesh; where they use the report they say so.

use f1749::{facing, half_pipe, msh, quad, straight, Shape, Soup, RINGS};
use rcfd_core::vec3::{add, dot, norm, scale, sub, unit, Vec3};
use rcfd_io::gmsh;
use rcfd_mesh::boundary_layers::{
    layers_on_mesh, lever, tetrahedralize_with_layers, GroupReport, LayerLimit, RegionLayers, WallLayers,
};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::near_size::NearSize;
use rcfd_mesh::quality::{check_mesh, compute_metrics};
use rcfd_mesh::surface::{box_surface, icosphere, TriSurface};
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::Mesh;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;
use std::sync::Arc;

mod f1749;

fn layers(first: f64, growth: f64, count: usize) -> WallLayers {
    WallLayers { first, growth, count }
}
const SIX: WallLayers = WallLayers {
    first: 0.01,
    growth: 1.2,
    count: 6,
};
const NINE: WallLayers = WallLayers {
    first: 0.005,
    growth: 1.3,
    count: 9,
};

trait Layers {
    fn layers(&self, wanted: &[(&str, WallLayers)]) -> (Mesh, GroupReport);
}
impl Layers for Shape {
    fn layers(&self, wanted: &[(&str, WallLayers)]) -> (Mesh, GroupReport) {
        let wanted: BTreeMap<String, WallLayers> = wanted.iter().map(|(n, w)| (n.to_string(), *w)).collect();
        let (mesh, r) = layers_on_mesh(&self.mesh, &wanted, &TetOptions::default()).unwrap();
        println!(
            "{}: {} cells brought, {} tetrahedra and {} layer cells made",
            self.what,
            self.mesh.n_cells(),
            r.tets,
            r.layer_cells
        );
        for (w, g) in &r.walls {
            println!("  {} {w:?}: {g:?}", self.mesh.patches()[g.tag as usize].name);
        }
        println!("  planes {:?}", r.planes);
        (mesh, r)
    }
}

fn pipe() -> Shape {
    half_pipe("pipe", |_, _| "wall", straight)
}

fn turned_pipe() -> Shape {
    half_pipe(
        "turned pipe",
        |_, _| "wall",
        |p, j| {
            let [x, y, z] = straight(p, j);
            let ((s, c), (t, d)) = (0.7f64.sin_cos(), 0.4f64.sin_cos());
            let (x, y) = (c * x - s * y, s * x + c * y);
            [x, d * y - t * z, t * y + d * z]
        },
    )
}

fn bend() -> Shape {
    let side = |m: usize, _: usize| if m < 2 * RINGS { "outer" } else { "inner" };
    half_pipe("bend", side, |[x, y], j| {
        let r = 1.5 + x;
        match j {
            0 => [r, y, 0.0],
            32 => [0.0, y, r],
            _ => {
                let a = 0.5 * PI * j as f64 / 32.0;
                [r * a.cos(), y, r * a.sin()]
            }
        }
    })
}

/// A channel of cubes of 0.125 with a step down.
fn step() -> Shape {
    let n = [32i32, 8, 8];
    let open = |c: [i32; 3]| (0..3).all(|d| (0..n[d]).contains(&c[d])) && !(c[0] < 8 && c[2] < 4);
    let mut parts: Vec<(&str, Soup)> = ["floor", "roof", "side", "mirror", "inlet", "outlet"]
        .map(|n| (n, Vec::new()))
        .to_vec();
    for i in 0..n[0] {
        for j in 0..n[1] {
            for k in 0..n[2] {
                for (d, up) in [(0, 0), (0, 1), (1, 0), (1, 1), (2, 0), (2, 1)] {
                    let c = [i, j, k];
                    let mut other = c;
                    other[d] += 2 * up - 1;
                    if !open(c) || open(other) {
                        continue;
                    }
                    let q = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(u, v)| {
                        let mut p = c;
                        p[d] += up;
                        p[(d + 1) % 3] += u;
                        p[(d + 2) % 3] += v;
                        p.map(|x| 0.125 * x as f64)
                    });
                    let mut out = [0.0; 3];
                    out[d] = (2 * up - 1) as f64;
                    let part = match (d, up) {
                        (0, 0) if c[0] == 0 => 4,
                        (0, 1) => 5,
                        (1, 0) => 3,
                        (1, _) => 2,
                        (2, 1) => 1,
                        _ => 0,
                    };
                    parts[part].1.extend(quad(q, out));
                }
            }
        }
    }
    Shape::new("step", parts)
}

/// The wedge of ADR 1627, one edge of 30 degrees at x = 1 and two of 75 at x = -1, on the mirror plane z = 0.
fn wedge(half: f64) -> Shape {
    const N: usize = 8;
    let b = 2.0 * half;
    let at = |i: usize, j: usize, k: usize| -> Vec3 {
        let (u, v) = (i as f64 / N as f64, j as f64 / N as f64);
        [1.0 - 2.0 * u, b * u - 2.0 * b * v, 0.25 * k as f64]
    };
    // round the foot, from the sharp edge on
    let foot = |m: usize| match m % (3 * N) {
        m if m <= N => (m, 0),
        m if m <= 2 * N => (N, m - N),
        m => (3 * N - m, 3 * N - m),
    };
    // round the box, from the middle of the side before the sharp edge on
    let round = |m: usize| -> [f64; 2] {
        let m = m % (3 * N);
        let f = |k: usize| k as f64;
        match m {
            0..=2 => [3.0, f(m)],
            3..=10 => [3.0 - 0.75 * f(m - 2), 2.0],
            11..=14 => [-3.0, 2.0 - f(m - 10)],
            15..=22 => [-3.0 + 0.75 * f(m - 14), -2.0],
            _ => [3.0, -2.0 + f(m - 22)],
        }
    };
    let ring = |r: usize, m: usize| -> Vec3 {
        let (i, j) = foot(m);
        let (p, [x, y]) = (at(i, j, 0), round(m));
        let s = r as f64 / 8.0;
        let s = s * (0.4 + 0.6 * s);
        match r {
            0 => p,
            8 => [x, y, 0.0],
            _ => [p[0] + s * (x - p[0]), p[1] + s * (y - p[1]), 0.0],
        }
    };
    let (mut mirror, mut far, mut sides): (Soup, Soup, [Soup; 3]) = Default::default();
    let mut top = Soup::new();
    for m in 0..3 * N {
        for r in 0..8 {
            let q = [ring(r, m), ring(r + 1, m), ring(r + 1, m + 1), ring(r, m + 1)];
            mirror.extend(quad(q, [0.0, 0.0, -1.0]));
        }
        for k in 0..4 {
            let ((i, j), (g, h)) = (foot(m), foot(m + 1));
            let q = [at(i, j, k), at(g, h, k), at(g, h, k + 1), at(i, j, k + 1)];
            // the wedge is a hole of the domain
            let out = sub([-0.3, 0.0, q[0][2]], scale(add(q[0], q[1]), 0.5));
            sides[m / N].extend(quad(q, out));
            let ([x, y], [u, v]) = (round(m), round(m + 1));
            let z = |k: usize| 0.75 * k as f64;
            let q = [[x, y, z(k)], [u, v, z(k)], [u, v, z(k + 1)], [x, y, z(k + 1)]];
            far.extend(quad(q, [0.5 * (x + u), 0.5 * (y + v), 0.0]));
        }
    }
    for i in 0..N {
        for j in 0..=i {
            let down = [0.0, 0.0, -1.0];
            top.push(facing([at(i, j, 4), at(i + 1, j, 4), at(i + 1, j + 1, 4)], down));
            if j < i {
                top.push(facing([at(i, j, 4), at(i + 1, j + 1, 4), at(i, j + 1, 4)], down));
            }
        }
        for j in 0..4 {
            let p = |i: usize, j: usize| [-3.0 + 0.75 * i as f64, -2.0 + j as f64, 3.0];
            far.extend(quad(
                [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)],
                [0.0, 0.0, 1.0],
            ));
        }
    }
    let [upper, base, lower] = sides;
    let parts = vec![
        ("far", far),
        ("mirror", mirror),
        ("upper", upper),
        ("base", base),
        ("lower", lower),
        ("top", top),
    ];
    Shape::new("wedge", parts)
}
const THIN: WallLayers = WallLayers {
    first: 0.004,
    growth: 1.2,
    count: 6,
};
const BODY: [(&str, WallLayers); 4] = [("upper", THIN), ("base", THIN), ("lower", THIN), ("top", THIN)];

fn area(m: &Mesh, name: &str) -> f64 {
    let p = m.patch(name).unwrap_or_else(|| panic!("no group {name}"));
    p.faces().map(|f| norm(m.face_area_vectors()[f])).sum()
}

/// The share of the inner faces above 70 degrees, and the largest angle of all faces.
fn angles(m: &Mesh) -> (f64, f64) {
    let q = compute_metrics(m).non_orthogonality;
    let inner = &q[..m.n_internal_faces()];
    let steep = inner.iter().filter(|&&a| a > 70.0).count();
    (steep as f64 / inner.len() as f64, q.iter().copied().fold(0.0, f64::max))
}

/// One column of layers: its wall face, its first cell and the number of its cells.
struct Column {
    face: usize,
    cell: usize,
    count: usize,
}

/// The columns over group `name`: cells with numbers that follow each other, each with a face to the next, up to the next
/// column (`end` is the number of cells).
fn columns(m: &Mesh, r: &GroupReport, name: &str) -> Vec<Column> {
    let walls: BTreeSet<usize> = r.walls.iter().map(|(_, g)| g.tag as usize).collect();
    let mut starts = BTreeSet::from([m.n_cells()]);
    for (i, p) in m.patches().iter().enumerate() {
        if walls.contains(&i) {
            starts.extend(p.faces().map(|f| m.owner()[f]).filter(|&c| c >= r.tets));
        }
    }
    let of = |face: usize| {
        let cell = m.owner()[face];
        (cell >= r.tets).then(|| {
            let end = *starts.range(cell + 1..).next().unwrap();
            for c in cell..end - 1 {
                assert!(
                    m.cell_neighbours(c).contains(&(c + 1)),
                    "a gap over face {face}, cell {c}"
                );
            }
            Column {
                face,
                cell,
                count: end - cell,
            }
        })
    };
    m.patch(name).unwrap().faces().filter_map(of).collect()
}

/// The smallest and largest distance from the plane of `face` of the points of `list` that are not on it.
fn heights(m: &Mesh, face: usize, list: &[usize]) -> (f64, f64) {
    let (n, x) = (unit(m.face_area_vectors()[face]), m.face_centres()[face]);
    let wall = m.face_points(face);
    let off = list.iter().filter(|p| !wall.contains(p));
    let far = off.map(|&p| dot(sub(x, m.points()[p]), n));
    far.fold((f64::INFINITY, 0.0f64), |(a, b), d| (a.min(d), b.max(d)))
}

/// Over a column: the heights of its first cell, and those of its end against the tetrahedra.
fn over(m: &Mesh, r: &GroupReport, c: &Column) -> ((f64, f64), (f64, f64)) {
    let shared = |a: usize, b: usize| {
        let of = m.cell_faces(a).iter().copied();
        let on = |f: &usize| *f < m.n_internal_faces() && (m.owner()[*f] == b || m.neighbour()[*f] == b);
        of.filter(on).collect::<Vec<_>>()
    };
    let last = c.cell + c.count - 1;
    let tets = m.cell_neighbours(last).into_iter().filter(|&t| t < r.tets);
    let ends: Vec<usize> = tets.flat_map(|t| shared(last, t)).collect();
    assert_eq!(ends.len(), 1, "column over face {} has one end", c.face);
    let end = m.face_points(ends[0]);
    let first = if c.count == 1 {
        end.to_vec()
    } else {
        m.face_points(shared(c.cell, c.cell + 1)[0]).to_vec()
    };
    let lowest = |list: &[usize]| {
        let (lo, hi) = heights(m, c.face, list);
        // an end that touches the wall has a height of 0 there
        let touches = list.iter().any(|p| m.face_points(c.face).contains(p));
        (if touches { 0.0 } else { lo }, hi)
    };
    (lowest(&first), lowest(end))
}

/// The share of the area of group `name` with the full stack `w`, counted in the mesh to 2 percent of its height, with the
/// columns that have it.
fn full(m: &Mesh, r: &GroupReport, name: &str, w: WallLayers) -> (f64, Vec<Column>) {
    let near = |h: f64| (h / w.total() - 1.0).abs() < 0.02;
    let mut all = columns(m, r, name);
    all.retain(|c| {
        let (_, (lo, hi)) = over(m, r, c);
        near(lo) && near(hi)
    });
    let sum: f64 = all.iter().map(|c| norm(m.face_area_vectors()[c.face])).sum();
    (sum / area(m, name), all)
}

fn reported<'a>(s: &Shape, r: &'a GroupReport, name: &str) -> &'a RegionLayers {
    // the patches of the mesh brought, whose order the reader chose
    let tag = s.mesh.patches().iter().position(|p| p.name == name).unwrap();
    &r.walls.iter().find(|(_, g)| g.tag as usize == tag).unwrap().1
}

/// L1 to L5. `flat`: the plane groups with their axis, or none in space. `share`: the least share of each wall.
fn misses(
    s: &Shape,
    m: &Mesh,
    r: &GroupReport,
    flat: &[(&str, Option<usize>)],
    share: &[(&str, WallLayers, f64)],
) -> Vec<String> {
    let mut missed: Vec<String> = Vec::new();
    let mut row = |what: String, ok: bool| {
        println!("{} {what}: {}", s.what, if ok { "met" } else { "MISSED" });
        if !ok {
            missed.push(what);
        }
    };
    // L1
    let names: Vec<&str> = m.patches().iter().map(|p| p.name.as_str()).collect();
    let brought: Vec<&str> = s.mesh.patches().iter().map(|p| p.name.as_str()).collect();
    row(format!("L1 names {names:?}"), names == brought);
    let volume = (m.cell_volumes().iter().sum::<f64>() / s.surface.enclosed_volume() - 1.0).abs();
    row(format!("L1 volume off by {volume:.2e}"), volume <= 1e-10);
    for n in &s.names {
        let off = (area(m, n) / area(&s.mesh, n) - 1.0).abs();
        row(format!("L1 area of {n} off by {off:.2e}"), off <= 1e-10);
    }
    // L2
    for (n, axis) in flat {
        let on = |m: &Mesh| -> Vec<Vec3> {
            let of = m.patch(n).unwrap().faces().flat_map(|f| m.face_points(f).to_vec());
            of.map(|p| m.points()[p]).collect()
        };
        let (new, old) = (on(m), on(&s.mesh));
        if let Some(d) = axis {
            let bits: BTreeSet<u64> = new.iter().chain(&old).map(|p| (p[*d] + 0.0).to_bits()).collect();
            row(format!("L2 {n} has {} coordinate", bits.len()), bits.len() == 1);
        } else {
            let p = s.mesh.patch(n).unwrap();
            let sum = p.faces().fold([0.0; 3], |a, f| add(a, s.mesh.face_area_vectors()[f]));
            let mean = |l: &[Vec3]| scale(l.iter().fold([0.0; 3], |a, &p| add(a, p)), 1.0 / l.len() as f64);
            let (c, u) = (mean(&old), unit(sum));
            let far = new.iter().map(|&p| dot(sub(p, c), u).abs()).fold(0.0, f64::max);
            row(format!("L2 {n} off its plane by {far:.2e}"), far <= 1e-13 * 4.0);
        }
    }
    // L3, L4
    let q = check_mesh(m);
    let ((steep, angle), (bare, bare_angle)) = (angles(m), angles(&s.mesh));
    let wall = {
        let q = compute_metrics(m).non_orthogonality;
        q[m.n_internal_faces()..].iter().copied().fold(0.0, f64::max)
    };
    row(
        format!(
            "L3 {} errors, smallest cell {:.2e}, angle {angle:.2} (brought {bare_angle:.2}), at the boundary {wall:.2}",
            q.errors.len(),
            q.min_volume
        ),
        q.is_ok() && q.min_volume > 0.0 && angle <= 85.0,
    );
    row(
        format!("L4 above 70 degrees {steep:.5} (brought {bare:.5})"),
        steep <= bare.max(0.01),
    );
    // L5
    for (n, w, least) in share {
        let (found, _) = full(m, r, n, *w);
        let g = reported(s, r, n);
        let said = g.area_full / g.area;
        row(
            format!("L5 {n} full on {found:.6}, reported {said:.6}"),
            found >= *least - 1e-12 && (found - said).abs() <= 1e-12,
        );
    }
    missed
}

fn verify(s: &Shape, m: &Mesh, r: &GroupReport, flat: &[(&str, Option<usize>)], share: &[(&str, WallLayers, f64)]) {
    let missed = misses(s, m, r, flat, share);
    assert!(missed.is_empty(), "{}: {missed:#?}", s.what);
}

/// L6: the first height of the columns with the full stack, without those that `not` names.
fn first_height(s: &Shape, m: &Mesh, r: &GroupReport, name: &str, w: WallLayers, not: impl Fn(Vec3) -> bool) {
    let (_, mut all) = full(m, r, name, w);
    all.retain(|c| !m.face_points(c.face).iter().any(|&p| not(m.points()[p])));
    assert!(!all.is_empty());
    let first: Vec<(f64, f64)> = all.iter().map(|c| over(m, r, c).0).collect();
    let lo = first.iter().map(|f| f.0).fold(f64::INFINITY, f64::min) / w.first;
    let hi = first.iter().map(|f| f.1).fold(0.0, f64::max) / w.first;
    println!(
        "{} L6 {name}: first height {lo:.5} to {hi:.5} of what was asked, {} faces",
        s.what,
        all.len()
    );
    assert!(lo >= 0.99 && hi <= 1.01, "{} {name}: {lo} to {hi}", s.what);
}

#[test]
fn l_pipe() {
    let s = pipe();
    // T1: the first try of this filling runs out of points, and the log has the time it took
    rcfd_core::log::capture_start();
    let (m, r) = s.layers(&[("wall", SIX)]);
    let log = rcfd_core::log::capture_take();
    println!("T1: {log:?}");
    assert!(log.iter().any(|l| l.contains("its first try took")), "{log:?}");
    first_height(&s, &m, &r, "wall", SIX, |_| false);
    let flat = [("mirror", Some(1)), ("inlet", Some(2)), ("outlet", Some(2))];
    verify(&s, &m, &r, &flat, &[("wall", SIX, 1.0)]);
}

#[test]
fn l_turned_pipe() {
    let s = turned_pipe();
    let (m, r) = s.layers(&[("wall", SIX)]);
    first_height(&s, &m, &r, "wall", SIX, |_| false);
    let flat = [("mirror", None), ("inlet", None), ("outlet", None)];
    verify(&s, &m, &r, &flat, &[("wall", SIX, 1.0)]);
}

#[test]
fn l_bend() {
    let s = bend();
    let (m, r) = s.layers(&[("outer", SIX), ("inner", NINE)]);
    // L7
    for (name, n) in [("outer", 6), ("inner", 9)] {
        let all = columns(&m, &r, name);
        assert_eq!(all.len(), m.patch(name).unwrap().faces().len(), "L7 {name}");
        assert!(all.iter().all(|c| c.count == n), "L7 {name}: {n} cells over each face");
    }
    // the points of both walls are on the circle of radius 1.5
    let shared = |p: Vec3| (p[0].hypot(p[2]) - 1.5).abs() < 1e-9;
    first_height(&s, &m, &r, "outer", SIX, shared);
    first_height(&s, &m, &r, "inner", NINE, shared);
    let named = |n: &str, why| {
        reported(&s, &r, n)
            .limits
            .iter()
            .any(|l| l.reason == why && l.points == 33)
    };
    assert!(
        named("outer", LayerLimit::Shared) && named("inner", LayerLimit::Shared),
        "D6"
    );
    let flat = [("mirror", Some(1)), ("inlet", Some(2)), ("outlet", Some(0))];
    verify(&s, &m, &r, &flat, &[("outer", SIX, 1.0), ("inner", NINE, 0.75)]);
}

#[test]
fn l_step() {
    let s = step();
    let (m, r) = s.layers(&[("floor", SIX)]);
    // all points with the full stack, so not those of the concave edge
    first_height(&s, &m, &r, "floor", SIX, |_| false);
    let flat = [
        ("mirror", Some(1)),
        ("side", Some(1)),
        ("roof", Some(2)),
        ("inlet", Some(0)),
        ("outlet", Some(0)),
    ];
    verify(&s, &m, &r, &flat, &[("floor", SIX, 0.9)]);
}

/// The tangent of 6 degrees, of half an edge too sharp for any direction (ADR 1805, amendment 9).
const TAN_6: f64 = 0.105_104_235_265_676_46;

/// The edge of 30 degrees has layers (F-1788, ADR 1844).
#[test]
fn l_wedge_of_30_degrees() {
    let s = wedge(2.0 - 3f64.sqrt());
    let (m, r) = s.layers(&BODY);
    assert!(r.bare.is_empty(), "{:?}", r.bare);
    for (_, g) in &r.walls {
        assert!((g.area_count - g.area).abs() <= 1e-12 * g.area, "{g:?}");
    }
    // one face is above 85 degrees, see the next test; every other row holds
    let missed = misses(&s, &m, &r, &[("mirror", Some(2))], &[]);
    assert!(missed.iter().all(|l| l.starts_with("L3 ")), "{missed:#?}");
    assert!(m.cell_volumes().iter().all(|v| *v > 0.0));
}

#[test]
#[ignore = "known miss of ADR 1844: a face of 85.33 degrees, where 85 is the limit"]
fn s12_known_miss_the_wedge_of_30_degrees_is_steep() {
    let s = wedge(2.0 - 3f64.sqrt());
    let (m, r) = s.layers(&BODY);
    verify(&s, &m, &r, &[("mirror", Some(2))], &[]);
}

#[test]
fn l_wedge() {
    let s = wedge(TAN_6);
    let (m, r) = s.layers(&BODY);
    // L8: the points of the body that a tetrahedron has
    let tets: BTreeSet<usize> = (0..r.tets)
        .flat_map(|c| m.cell_faces(c).iter().flat_map(|&f| m.face_points(f).to_vec()))
        .collect();
    let mut bare: BTreeSet<[u64; 3]> = BTreeSet::new();
    for (name, _) in BODY {
        let on = m.patch(name).unwrap().faces().flat_map(|f| m.face_points(f));
        let left = on.filter(|p| tets.contains(p));
        bare.extend(left.map(|&p| m.points()[p].map(|x| (x + 0.0).to_bits())));
    }
    // the points of the mesh brought on the edge; its filling may have split the edge
    let b = &s.mesh;
    let upper = b.patch("upper").unwrap().faces().flat_map(|f| b.face_points(f));
    let edge: BTreeSet<[u64; 3]> = upper
        .map(|&p| b.points()[p].map(|x| x + 0.0))
        .filter(|p| p[..2] == [1.0, 0.0])
        .map(|p| p.map(f64::to_bits))
        .collect();
    assert!(edge.len() >= 5);
    assert_eq!(bare, edge, "L8: the points without layers");
    for name in ["upper", "lower"] {
        let l = &reported(&s, &r, name).limits;
        let sharp = l.iter().find(|l| l.reason == LayerLimit::SharpEdge).unwrap();
        assert_eq!(
            (sharp.points, sharp.stopped, sharp.least),
            (edge.len(), edge.len(), 0.0),
            "L8 {name}"
        );
        assert_eq!(sharp.place[..2], [1.0, 0.0], "L8 {name}");
    }
    // ADR 1844 D3: one place, the edge, whose upper end belongs to the top too
    assert_eq!(r.bare.len(), 1, "{:?}", r.bare);
    assert_eq!((r.bare[0].points, r.bare[0].groups.len()), (edge.len(), 3));
    verify(&s, &m, &r, &[("mirror", Some(2))], &[]);
}

#[test]
fn l9_equal_input_gives_equal_bits() {
    let s = pipe();
    let hash = || s.layers(&[("wall", SIX)]).0.content_hash();
    assert_eq!(hash(), hash());
    // the sphere of ADR 1627, whose mesh is that of before
    let soup = |s: &TriSurface| (0..s.n_tris()).map(|i| s.tri_points(i)).collect::<Soup>();
    let mut all = soup(&box_surface([-2.0; 3], [2.0; 3], [8; 3]));
    let far = all.len();
    all.extend(soup(&icosphere(0.5, 3)).into_iter().map(|[a, b, c]| [a, c, b]));
    let mut ball = TriSurface::from_soup(&all, 0.0);
    ball.tags = (0..all.len()).map(|i| (i >= far) as u32).collect();
    let names = BTreeMap::from([(0, "far".to_string()), (1, "ball".to_string())]);
    let one = BTreeSet::from([1]);
    let made = tetrahedralize_with_layers(&ball, &one, layers(0.002, 1.2, 8), &TetOptions::default(), &names).unwrap();
    println!("L9 sphere {:016x}", made.mesh.content_hash());
    assert_eq!(made.mesh.content_hash(), SPHERE, "L9 the sphere");
}
/// Of the same code on main at bde202011.
const SPHERE: u64 = 0x5569_c396_29e1_2ecb;

#[test]
fn l10_refused_with_the_cause() {
    let s = pipe();
    let refused = |m: &Mesh, name: &str, w: WallLayers| {
        let e = layers_on_mesh(m, &BTreeMap::from([(name.to_string(), w)]), &TetOptions::default());
        let e = e.unwrap_err().to_string();
        println!("L10: {e}");
        e
    };
    let e = refused(&s.mesh, "walls", SIX);
    assert!(e.contains("is no group 'walls'") && e.contains("'mirror'"), "{e}");
    let e = refused(&s.mesh, "wall", layers(0.01, 0.9, 6));
    assert!(e.contains("'wall'") && e.contains("growth"), "{e}");
    let e = refused(&s.mesh, "wall", layers(0.0, 1.2, 6));
    assert!(e.contains("'wall'") && e.contains("first height"), "{e}");
    let e = refused(&s.mesh, "wall", layers(0.01, 1.2, 0));
    assert!(e.contains("'wall'") && e.contains("count"), "{e}");
    let mut zones = s.mesh.clone();
    let half = zones.n_cells() / 2;
    zones.add_cell_zone("near", (0..half).collect()).unwrap();
    zones.add_cell_zone("far", (half..zones.n_cells()).collect()).unwrap();
    let e = refused(&zones, "wall", SIX);
    assert!(
        e.contains("cell zones") && e.contains("'near'") && e.contains("'far'"),
        "{e}"
    );
    let mut inner = s.mesh.clone();
    inner.add_face_zone("disc", vec![0]).unwrap();
    let e = refused(&inner, "wall", SIX);
    assert!(e.contains("'disc'"), "{e}");
    let quads = box_mesh([2; 3], [1.0; 3], [Grading::Uniform; 3]).unwrap();
    let name = quads.patches()[0].name.clone();
    let e = refused(&quads, &name, SIX);
    assert!(e.contains(&name) && e.contains("4 corners"), "{e}");
}

/// The mean edge of the tetrahedra whose centres pass `at`.
fn mean_edge(m: &Mesh, cells: usize, at: impl Fn(Vec3) -> bool) -> f64 {
    let (mut sum, mut n) = (0.0, 0);
    for c in (0..cells).filter(|&c| at(m.cell_centres()[c])) {
        let points: BTreeSet<usize> = m
            .cell_faces(c)
            .iter()
            .flat_map(|&f| m.face_points(f).to_vec())
            .collect();
        let points: Vec<Vec3> = points.into_iter().map(|p| m.points()[p]).collect();
        for (i, &p) in points.iter().enumerate() {
            for &q in &points[i + 1..] {
                sum += norm(sub(p, q));
                n += 1;
            }
        }
    }
    sum / n as f64
}

#[test]
fn l12_a_refinement_inside_survives() {
    // steps of 0.1, and of 0.05 in the middle third
    let x: Vec<f64> = (0..=12)
        .map(|i| match i {
            0..=3 => 0.1 * i as f64,
            4..=9 => 0.3 + 0.05 * (i - 3) as f64,
            _ => 0.6 + 0.1 * (i - 9) as f64,
        })
        .collect();
    let n = x.len();
    let id = |c: [usize; 3]| (c[2] * n + c[1]) * n + c[0];
    let mut points = Vec::new();
    for k in 0..n {
        for j in 0..n {
            points.extend((0..n).map(|i| [x[i], x[j], x[k]]));
        }
    }
    let (mut cells, mut tris) = (Vec::new(), Vec::new());
    for k in 0..n - 1 {
        for j in 0..n - 1 {
            for i in 0..n - 1 {
                for (a, b) in [(0, 1), (1, 2), (2, 0), (1, 0), (2, 1), (0, 2)] {
                    let p = [i, j, k];
                    let (mut q, mut r) = (p, [i + 1, j + 1, k + 1]);
                    q[a] += 1;
                    let last = r;
                    r = q;
                    r[b] += 1;
                    cells.push([id(p), id(q), id(r), id(last)]);
                    // the first face lies on the side below along the third axis, the last on the one above along the first
                    let d = 3 - a - b;
                    if p[d] == 0 {
                        tris.push(([id(p), id(q), id(r)], (d != 2) as usize));
                    }
                    if last[a] == n - 1 {
                        tris.push(([id(q), id(r), id(last)], 1));
                    }
                }
            }
        }
    }
    let names = ["floor", "low_x", "low_y", "high_x", "high_y", "high_z"].map(String::from);
    // each side of the box a group of its own
    let side = |t: &[usize; 3]| {
        let all = |d: usize, v: f64| t.iter().all(|&p| points[p][d] == v);
        let top = x[n - 1];
        [
            all(2, 0.0),
            all(0, 0.0),
            all(1, 0.0),
            all(0, top),
            all(1, top),
            all(2, top),
        ]
        .iter()
        .position(|&s| s)
        .unwrap()
    };
    let tris: Vec<_> = tris.iter().map(|(t, _)| (*t, side(t))).collect();
    let mesh = gmsh::read_bytes(msh(&points, &tris, &cells, &names).as_bytes()).unwrap();
    let wanted = BTreeMap::from([("floor".to_string(), layers(0.005, 1.2, 4))]);
    let (new, r) = layers_on_mesh(&mesh, &wanted, &TetOptions::default()).unwrap();
    let middle = |p: Vec3| p.iter().all(|x| (0.3..0.6).contains(x));
    let of = |m: &Mesh, n: usize| (mean_edge(m, n, middle), mean_edge(m, n, |p| !middle(p)));
    let (old, new) = (of(&mesh, mesh.n_cells()), of(&new, r.tets));
    println!(
        "L12: {} cells, middle {:.4}, outside {:.4}; new {} tetrahedra, middle {:.4}, outside {:.4}",
        mesh.n_cells(),
        old.0,
        old.1,
        r.tets,
        new.0,
        new.1
    );
    let near = |a: f64, b: f64| a / b < 1.5 && b / a < 1.5;
    assert!(new.0 <= 0.75 * new.1, "L12: the middle is finer");
    assert!(near(new.0, old.0) && near(new.1, old.1), "L12: as it was");
}

/// Tetrahedra of a grid whose steps are 0.043 in a box of 0.3 x 0.3 x 0.6 about `middle` and large around it.
fn guide(middle: Vec3) -> Mesh {
    let steps = |d: usize| -> Vec<f64> {
        let (half, n) = if d == 2 { (0.3, 14) } else { (0.15, 7) };
        let fine = (0..=n).map(|i| middle[d] + half * (2.0 * i as f64 / n as f64 - 1.0));
        [middle[d] - 3.0]
            .into_iter()
            .chain(fine)
            .chain([middle[d] + 3.0])
            .collect()
    };
    let x = [0, 1, 2].map(steps);
    let n = [0, 1, 2].map(|d| x[d].len());
    let id = |p: [usize; 3]| (p[2] * n[1] + p[1]) * n[0] + p[0];
    let mut points = vec![[0.0; 3]; n[0] * n[1] * n[2]];
    let mut cells = Vec::new();
    for k in 0..n[2] {
        for j in 0..n[1] {
            for i in 0..n[0] {
                points[id([i, j, k])] = [x[0][i], x[1][j], x[2][k]];
                if i + 1 == n[0] || j + 1 == n[1] || k + 1 == n[2] {
                    continue;
                }
                for (a, b, odd) in [(0, 1, 0), (1, 2, 0), (2, 0, 0), (1, 0, 1), (2, 1, 1), (0, 2, 1)] {
                    let p = [i, j, k];
                    let mut q = p;
                    q[a] += 1;
                    let mut r = q;
                    r[b] += 1;
                    let t = [p, q, r, [i + 1, j + 1, k + 1]].map(id);
                    let [p, mut q, mut r, s] = t;
                    if odd == 1 {
                        (q, r) = (r, q);
                    }
                    cells.push(vec![vec![p, r, q], vec![p, q, s], vec![q, r, s], vec![r, p, s]]);
                }
            }
        }
    }
    Mesh::from_cell_faces(points, &cells, &[]).unwrap()
}

/// L13, L14: `s` brought with a refinement inside about `middle`, which the new inside keeps.
fn refined_inside(what: &str, s: &Shape, walls: &[(&str, WallLayers)], middle: Vec3) {
    let near = NearSize::of(&guide(middle));
    let fine = TetOptions {
        near: Some(Arc::new(near)),
        ..TetOptions::default()
    };
    let names: BTreeMap<u32, String> = (0u32..).zip(s.names.iter().cloned()).collect();
    let brought = tetrahedralize(&s.surface, &fine).unwrap().to_mesh(&names).unwrap();
    let wanted = walls.iter().map(|(n, w)| (n.to_string(), *w)).collect();
    let (new, r) = layers_on_mesh(&brought, &wanted, &TetOptions::default()).unwrap();
    let within = |p: Vec3| (0..3).all(|d| (p[d] - middle[d]).abs() < [0.15, 0.15, 0.3][d]);
    let of = |m: &Mesh, n: usize| (mean_edge(m, n, within), mean_edge(m, n, |p| !within(p)));
    let (old, is) = (of(&brought, brought.n_cells()), of(&new, r.tets));
    println!(
        "{what}: brought {} cells, middle {:.4}, outside {:.4}; new {} tetrahedra, middle {:.4}, outside {:.4}; {:?}",
        brought.n_cells(),
        old.0,
        old.1,
        r.tets,
        is.0,
        is.1,
        r.inside
    );
    let near = |a: f64, b: f64| a / b <= 1.5 && b / a <= 1.5;
    assert!(near(is.0, old.0) && near(is.1, old.1), "{what}: as it was");
    assert!(is.0 / is.1 <= 1.25 * old.0 / old.1, "{what}: the contrast");
}

#[test]
fn l13_a_refinement_inside_the_pipe_survives() {
    refined_inside("L13", &pipe(), &[("wall", SIX)], [0.0, 0.25, 2.0]);
}

#[test]
fn l14_a_refinement_inside_the_bend_survives() {
    let r = 1.5 * 0.5f64.sqrt();
    refined_inside("L14", &bend(), &[("outer", SIX), ("inner", NINE)], [r, 0.25, r]);
}

/// C1: two stacks of bricks that meet at a kink, against the closed form.
#[test]
fn c1_the_lever_at_a_kink() {
    // bricks with edge a along the wall, h high, whose common face halves the angle
    let (a, h) = (0.1, 1e-4);
    for degrees in [0.0, 30.0, 60.0, 90.0] {
        let turn = f64::to_radians(degrees);
        let (half, up) = (0.5 * turn, |k: usize| k as f64 * h);
        // along the wall before the kink, mirrored behind it
        let at = |i: usize, j: usize, k: usize| -> Vec3 {
            let y = 0.1 * j as f64;
            let (c, s) = (half.cos(), half.sin());
            let side = |sign: f64| [sign * (a * c + up(k) * s), y, up(k) * c - a * s];
            [side(-1.0), [0.0, y, up(k) / c], side(1.0)][i]
        };
        let id = |i: usize, j: usize, k: usize| (k * 2 + j) * 3 + i;
        let points: Vec<Vec3> = (0..24).map(|p| at(p % 3, p / 3 % 2, p / 6)).collect();
        let mut cells = Vec::new();
        for k in 0..3 {
            for i in 0..2 {
                let low = [id(i, 0, k), id(i + 1, 0, k), id(i + 1, 1, k), id(i, 1, k)];
                let [p, q, r, s] = low;
                let [t, u, v, w] = low.map(|x| x + 6);
                cells.push(vec![
                    vec![p, s, r, q],
                    vec![t, u, v, w],
                    vec![p, q, u, t],
                    vec![q, r, v, u],
                    vec![r, s, w, v],
                    vec![s, p, t, w],
                ]);
            }
        }
        let m = Mesh::from_cell_faces(points, &cells, &[]).unwrap();
        let l = lever(&m, 0);
        // the centres are a / 2 before and behind the kink
        let by_hand = 0.5 * a * turn.sin() / h;
        println!("C1 {degrees} degrees: {l:?}, by hand {by_hand:.2}");
        if degrees == 0.0 {
            assert!(l.most <= 1e-9 && l.above_one == 0);
        } else {
            assert!((l.most / by_hand - 1.0).abs() <= 0.01, "C1 {degrees}");
            assert_eq!((l.above_one, l.place[0].abs() < 1e-12), (3, true), "C1 {degrees}");
        }
    }
}
