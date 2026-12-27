//! F-1523 (ADR 1627), part 1: prism layers around whole closed shells. Every shape is written as an ASCII STL with one named
//! solid for each region and read back; the checks measure the mesh and not the report, but for R1.

use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, unit, Vec3};
use rcfd_io::stl::{read_bytes, write_ascii, StlSolid};
use rcfd_mesh::boundary_layers::{tetrahedralize_with_layers, LayerLimit, LayeredMesh, RegionLayers, WallLayers};
use rcfd_mesh::quality::{check_mesh, compute_metrics};
use rcfd_mesh::surface::{box_surface, icosphere, TriSurface};
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::Mesh;
use std::collections::{BTreeMap, BTreeSet};

type Soup = Vec<[Vec3; 3]>;

/// A closed surface read from an STL text, with the names of its regions.
struct Shape {
    surface: TriSurface,
    names: BTreeMap<u32, String>,
}

impl Shape {
    fn new(parts: &[(&str, Soup)]) -> Shape {
        let text: String = parts
            .iter()
            .map(|(name, soup)| {
                write_ascii(&StlSolid {
                    name: name.to_string(),
                    triangles: soup.clone(),
                    stored_normals: vec![[0.0; 3]; soup.len()],
                })
                .unwrap()
            })
            .collect();
        let solids = read_bytes(text.as_bytes()).unwrap();
        assert_eq!(solids.len(), parts.len());
        let soup: Soup = solids.iter().flat_map(|s| s.triangles.clone()).collect();
        let mut surface = TriSurface::from_soup(&soup, 0.0);
        surface.tags = (0u32..)
            .zip(&solids)
            .flat_map(|(i, s)| vec![i; s.triangles.len()])
            .collect();
        let names = (0u32..).zip(solids).map(|(i, s)| (i, s.name)).collect();
        Shape { surface, names }
    }

    fn tags(&self, names: &[&str]) -> BTreeSet<u32> {
        let tag = |n: &&str| *self.names.iter().find(|(_, x)| x == n).unwrap().0;
        names.iter().map(tag).collect()
    }

    fn mesh(&self, regions: &[&str], layers: WallLayers) -> LayeredMesh {
        let opt = TetOptions::default();
        let made = tetrahedralize_with_layers(&self.surface, &self.tags(regions), layers, &opt, &self.names).unwrap();
        let r = &made.report;
        println!(
            "asked {:?}: {} tetrahedra, {} layer cells",
            r.asked, r.tets, r.layer_cells
        );
        for g in &r.regions {
            println!("  {}: {g:?}", self.names[&g.tag]);
        }
        made
    }

    fn refused(&self, tags: &BTreeSet<u32>, layers: WallLayers) -> String {
        let made = tetrahedralize_with_layers(&self.surface, tags, layers, &TetOptions::default(), &self.names);
        made.unwrap_err().to_string()
    }
}

fn soup(s: &TriSurface) -> Soup {
    (0..s.n_tris()).map(|i| s.tri_points(i)).collect()
}

fn hole(s: Soup) -> Soup {
    s.into_iter().map(|[a, b, c]| [a, c, b]).collect()
}

fn layers(first: f64, growth: f64, count: usize) -> WallLayers {
    WallLayers { first, growth, count }
}

fn sphere() -> Shape {
    Shape::new(&[
        ("far", soup(&box_surface([-2.0; 3], [2.0; 3], [8; 3]))),
        ("ball", hole(soup(&icosphere(0.5, 3)))),
    ])
}
const SPHERE: WallLayers = WallLayers {
    first: 0.002,
    growth: 1.2,
    count: 8,
};

/// An L-shaped room of cubes of 0.25.
fn corner() -> Shape {
    let solid = |c: [i32; 3]| {
        (0..8).contains(&c[0]) && (0..8).contains(&c[1]) && (0..4).contains(&c[2]) && (c[0] < 4 || c[1] < 4)
    };
    let mut parts: [Soup; 3] = Default::default();
    for i in 0..8 {
        for j in 0..8 {
            for k in 0..4 {
                let c = [i, j, k];
                for a in 0..3 {
                    for side in 0..2 {
                        let mut other = c;
                        other[a] += 2 * side - 1;
                        if !solid(c) || solid(other) {
                            continue;
                        }
                        let (b, d) = ((a + 1) % 3, (a + 2) % 3);
                        let q = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(u, v)| {
                            let mut p = c;
                            p[a] += side;
                            p[b] += u;
                            p[d] += v;
                            p.map(|x| 0.25 * x as f64)
                        });
                        let two = vec![[q[0], q[1], q[2]], [q[0], q[2], q[3]]];
                        let region = match (a, side) {
                            (2, 0) => 0,
                            (2, _) => 1,
                            _ => 2,
                        };
                        parts[region].extend(if side == 1 { two } else { hole(two) });
                    }
                }
            }
        }
    }
    let [floor, ceiling, sides] = parts;
    Shape::new(&[("floor", floor), ("ceiling", ceiling), ("sides", sides)])
}
const CORNER: WallLayers = WallLayers {
    first: 0.005,
    growth: 1.2,
    count: 6,
};
const ROOM: [&str; 3] = ["floor", "ceiling", "sides"];

/// A closed box 28 x 28 x 7.
fn gap() -> Shape {
    let s = soup(&box_surface([0.0; 3], [28.0, 28.0, 7.0], [14, 14, 4]));
    let part = |f: &dyn Fn(&[Vec3; 3]) -> bool| s.iter().filter(|t| f(t)).copied().collect::<Soup>();
    let low = |t: &[Vec3; 3]| t.iter().all(|p| p[2] == 0.0);
    let high = |t: &[Vec3; 3]| t.iter().all(|p| p[2] == 7.0);
    Shape::new(&[
        ("low", part(&low)),
        ("high", part(&high)),
        ("sides", part(&|t| !low(t) && !high(t))),
    ])
}
const GAP: [&str; 3] = ["low", "high", "sides"];

/// A wedge with one edge of 30 degrees at x = 1 and two of 75 at x = -1, in a box.
fn wedge() -> Shape {
    const N: usize = 8;
    let b = 2.0 * (2.0 - 3f64.sqrt());
    let at = |i: usize, j: usize, k: usize| -> Vec3 {
        let (u, v) = (i as f64 / N as f64, j as f64 / N as f64);
        [1.0 - 2.0 * u, b * u - 2.0 * b * v, -0.5 + 0.25 * k as f64]
    };
    let out = |t: [Vec3; 3]| {
        let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
        let centre = scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0);
        // the wedge is convex and is a hole of the domain
        if dot(n, sub(centre, [-0.3, 0.0, 0.0])) > 0.0 {
            [t[0], t[2], t[1]]
        } else {
            t
        }
    };
    let (mut upper, mut lower, mut base, mut ends): (Soup, Soup, Soup, Soup) = Default::default();
    for i in 0..N {
        for k in 0..4 {
            let sides = [
                (&mut upper, (i, 0), (i + 1, 0)),
                (&mut lower, (i, i), (i + 1, i + 1)),
                (&mut base, (N, i), (N, i + 1)),
            ];
            for (part, p, q) in sides {
                let [a, b, c, d] = [
                    at(p.0, p.1, k),
                    at(q.0, q.1, k),
                    at(q.0, q.1, k + 1),
                    at(p.0, p.1, k + 1),
                ];
                part.extend([out([a, b, c]), out([a, c, d])]);
            }
        }
        for j in 0..=i {
            for k in [0, 4] {
                ends.push(out([at(i, j, k), at(i + 1, j, k), at(i + 1, j + 1, k)]));
                if j < i {
                    ends.push(out([at(i, j, k), at(i + 1, j + 1, k), at(i, j + 1, k)]));
                }
            }
        }
    }
    Shape::new(&[
        (
            "far",
            soup(&box_surface([-3.0, -2.0, -2.0], [3.0, 2.0, 2.0], [12, 8, 8])),
        ),
        ("upper", upper),
        ("lower", lower),
        ("base", base),
        ("ends", ends),
    ])
}
const WEDGE: WallLayers = WallLayers {
    first: 0.004,
    growth: 1.2,
    count: 6,
};
const BODY: [&str; 4] = ["upper", "lower", "base", "ends"];

/// The share of the inner faces above 70 degrees, and the largest angle of all faces.
fn angles(m: &Mesh) -> (f64, f64) {
    let q = compute_metrics(m).non_orthogonality;
    let inner = &q[..m.n_internal_faces()];
    let steep = inner.iter().filter(|&&a| a > 70.0).count();
    (steep as f64 / inner.len() as f64, q.iter().copied().fold(0.0, f64::max))
}

/// V1, V2, V3 and H3.
fn verify(what: &str, shape: &Shape, made: &LayeredMesh) {
    let (m, s) = (&made.mesh, &shape.surface);
    let volume: f64 = m.cell_volumes().iter().sum();
    let off = (volume / s.enclosed_volume() - 1.0).abs();
    let names: Vec<&str> = m.patches().iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, shape.names.values().map(String::as_str).collect::<Vec<_>>());
    let mut worst = 0.0f64;
    for (p, &tag) in m.patches().iter().zip(shape.names.keys()) {
        let area: f64 = p.faces().map(|f| norm(m.face_area_vectors()[f])).sum();
        let given = (0..s.n_tris()).filter(|&i| s.tags[i] == tag);
        let given: f64 = given.map(|i| norm(s.tri_area_vector(i))).sum();
        worst = worst.max((area / given - 1.0).abs());
    }
    let q = check_mesh(m);
    let (share, angle) = angles(m);
    let plain = tetrahedralize(s, &TetOptions::default()).unwrap();
    let (bare, bare_angle) = angles(&plain.to_mesh(&shape.names).unwrap());
    println!(
        "{what}: {} cells, volume off {off:.2e}, area off {worst:.2e}, smallest cell {:.3e}, angle {angle:.3} (without layers \
         {bare_angle:.3}), above 70 degrees {share:.5} (without layers {bare:.5})",
        m.n_cells(),
        q.min_volume
    );
    check_columns(made);
    assert!(off <= 1e-10, "V1 {what}: volume off by {off:.3e}");
    assert!(worst <= 1e-10, "V1 {what}: area off by {worst:.3e}");
    assert!(q.is_ok() && q.min_volume > 0.0, "V2 {what}: {:?}", q.errors);
    assert!(angle <= 85.0, "V2 {what}: {angle:.3} degrees");
    assert!(share <= bare.max(0.01), "V3 {what}: {share:.5} against {bare:.5}");
}

/// H3: over every wall face with layers the asked number of cells, each with a face to the next and the last to a tetrahedron;
/// one cell over a wall face with a point that has no layers (amendment 1).
fn check_columns(made: &LayeredMesh) {
    let (m, r) = (&made.mesh, &made.report);
    let n = r.asked.count;
    let mut next: BTreeSet<(usize, usize)> = BTreeSet::new();
    for (f, &nb) in m.neighbour().iter().enumerate() {
        next.insert((m.owner()[f], nb));
    }
    let below: BTreeSet<usize> = (0..r.tets)
        .flat_map(|c| m.cell_faces(c).iter().flat_map(|&f| m.face_points(f).iter().copied()))
        .collect();
    let (mut columns, mut cells) = (0, 0);
    for f in m.n_internal_faces()..m.n_faces() {
        let c = m.owner()[f];
        if c < r.tets {
            continue;
        }
        let n = if m.face_points(f).iter().any(|p| below.contains(p)) {
            1
        } else {
            n
        };
        assert!(
            (c..c + n - 1).all(|k| next.contains(&(k, k + 1))),
            "H3: a gap over face {f}"
        );
        let last = (0..r.tets).rev().find(|&t| next.contains(&(t, c + n - 1)));
        assert!(last.is_some(), "H3: no tetrahedron above face {f}");
        columns += 1;
        cells += n;
    }
    assert!(columns > 0);
    assert_eq!(cells, r.layer_cells, "H3: cells of the layers");
}

/// For every wall face with layers: its centre and the smallest and largest distance of the other points of its cell from the
/// plane of the face.
fn first_heights(made: &LayeredMesh) -> Vec<(Vec3, f64, f64)> {
    let m = &made.mesh;
    let mut out = Vec::new();
    for f in m.n_internal_faces()..m.n_faces() {
        let c = m.owner()[f];
        if c < made.report.tets {
            continue;
        }
        let (n, x) = (unit(m.face_area_vectors()[f]), m.face_centres()[f]);
        let wall = m.face_points(f);
        let points = m.cell_faces(c).iter().flat_map(|&g| m.face_points(g));
        let far = points
            .filter(|p| !wall.contains(p))
            .map(|&p| dot(sub(x, m.points()[p]), n));
        let (lo, hi) = far.fold((f64::INFINITY, 0.0f64), |(a, b), d| (a.min(d), b.max(d)));
        out.push((x, lo, hi));
    }
    out
}

fn check_first(what: &str, made: &LayeredMesh, h: f64, at: impl Fn(Vec3) -> bool) {
    let all: Vec<_> = first_heights(made).into_iter().filter(|f| at(f.0)).collect();
    assert!(!all.is_empty());
    let lo = all.iter().map(|f| f.1).fold(f64::INFINITY, f64::min);
    let hi = all.iter().map(|f| f.2).fold(0.0, f64::max);
    println!(
        "{what}: first height {lo:.6e} to {hi:.6e} over {} faces, expected {h:.6e}",
        all.len()
    );
    assert!(
        lo >= 0.99 * h && hi <= 1.01 * h,
        "{what}: first height {lo:.5e} to {hi:.5e}, expected {h:.5e}"
    );
}

/// Faces of the two large walls of the gap away from its sides.
fn middle(x: Vec3) -> bool {
    (x[2] == 0.0 || x[2] == 7.0) && (x[0] - 14.0).abs() < 6.0 && (x[1] - 14.0).abs() < 6.0
}

/// V4.
fn layer_angles(what: &str, made: &LayeredMesh) {
    let m = &made.mesh;
    let q = compute_metrics(m).non_orthogonality;
    let inside = (0..m.n_internal_faces()).filter(|&f| m.owner()[f] >= made.report.tets);
    let (steep, worst) = inside.fold((0, 0.0f64), |(n, w), f| (n + (q[f] > 70.0) as usize, w.max(q[f])));
    println!("{what}: largest angle between layer cells {worst:.3}");
    assert_eq!(steep, 0, "V4 {what}: {steep} faces above 70 degrees, worst {worst:.3}");
}

#[test]
fn v_sphere() {
    let s = sphere();
    verify("sphere", &s, &s.mesh(&["ball"], SPHERE));
}

#[test]
fn v_corner() {
    let s = corner();
    verify("corner", &s, &s.mesh(&ROOM, CORNER));
}

#[test]
fn v_gap_a() {
    let s = gap();
    verify("gap (a)", &s, &s.mesh(&GAP, layers(0.29, 1.2, 5)));
}

#[test]
fn v_gap_b() {
    let s = gap();
    verify("gap (b)", &s, &s.mesh(&GAP, layers(0.01, 1.2, 24)));
}

#[test]
fn v_gap_c() {
    let s = gap();
    verify("gap (c)", &s, &s.mesh(&GAP, layers(0.1, 1.2, 40)));
}

#[test]
fn v_wedge() {
    let s = wedge();
    verify("wedge", &s, &s.mesh(&BODY, WEDGE));
}

#[test]
fn v4_layers_of_sphere_and_corner_below_70_degrees() {
    layer_angles("sphere", &sphere().mesh(&["ball"], SPHERE));
    layer_angles("corner", &corner().mesh(&ROOM, CORNER));
}

#[test]
fn h1_first_height_sphere() {
    check_first("H1 sphere", &sphere().mesh(&["ball"], SPHERE), SPHERE.first, |_| true);
}

#[test]
fn h1_first_height_corner() {
    check_first("H1 corner", &corner().mesh(&ROOM, CORNER), CORNER.first, |_| true);
}

#[test]
fn h1_first_height_gap() {
    let s = gap();
    check_first("H1 gap (a)", &s.mesh(&GAP, layers(0.29, 1.2, 5)), 0.29, middle);
    check_first("H1 gap (b)", &s.mesh(&GAP, layers(0.01, 1.2, 24)), 0.01, |_| true);
}

#[test]
fn h2_the_first_height_gives_way_last() {
    let made = gap().mesh(&GAP, layers(0.1, 1.2, 40));
    check_first("H2 gap (c)", &made, 7.0 / 120.0, middle);
}

fn has(r: &RegionLayers, why: LayerLimit) -> bool {
    r.limits.iter().any(|l| l.reason == why)
}

#[test]
fn r1_the_report_names_the_sharp_edge() {
    let made = wedge().mesh(&BODY, WEDGE);
    // the edge x = 1 has five points; the two ends hold one of them each
    for (g, points) in made.report.regions.iter().zip([5, 5, 0, 2]) {
        let stopped: usize = g.limits.iter().map(|l| l.stopped).sum();
        assert_eq!(stopped, points, "{g:?}");
        assert!(g.limits.iter().all(|l| l.reason == LayerLimit::SharpEdge), "{g:?}");
        assert!(
            g.limits.iter().all(|l| l.points == points && l.place[0] == 1.0),
            "{g:?}"
        );
        let full = if points == 0 { 1.0 } else { 0.85 };
        assert!(
            g.area_full >= full * g.area && (points == 0 || g.area_full < g.area),
            "{g:?}"
        );
    }
    let away = |x: Vec3| x[0] < 0.74;
    check_first("R1 wedge", &made, WEDGE.first, away);
}

#[test]
fn r1_the_report_names_the_gap_and_the_full_sphere() {
    let s = gap();
    for l in [layers(0.01, 1.2, 24), layers(0.1, 1.2, 40)] {
        let made = s.mesh(&GAP, l);
        assert!(made.report.regions[..2].iter().all(|g| has(g, LayerLimit::Gap)));
    }
    let ball = &sphere().mesh(&["ball"], SPHERE).report.regions[0];
    assert!(ball.area_full == ball.area && ball.limits.is_empty(), "{ball:?}");
}

#[test]
fn d1_equal_bits_on_a_second_run() {
    for (s, regions, l) in [(sphere(), &["ball"][..], SPHERE), (wedge(), &BODY[..], WEDGE)] {
        let (a, b) = (s.mesh(regions, l), s.mesh(regions, l));
        assert_eq!(a.mesh.content_hash(), b.mesh.content_hash());
        assert_eq!(a.report, b.report);
    }
}

#[test]
fn d2_without_regions_the_mesh_of_today() {
    let s = sphere();
    let today = tetrahedralize(&s.surface, &TetOptions::default()).unwrap();
    let today = today.to_mesh(&s.names).unwrap();
    let made = s.mesh(&[], SPHERE);
    assert_eq!(made.mesh.content_hash(), today.content_hash());
    assert_eq!(made.report.layer_cells, 0);
}

#[test]
fn f1_refused_with_the_cause() {
    let expect = |text: String, part: &str| {
        println!("{text}");
        assert!(text.contains(part), "'{part}' is not in: {text}");
    };
    let one = |tag: u32| BTreeSet::from([tag]);
    let cube = |lo: f64| soup(&box_surface([lo; 3], [lo + 1.0; 3], [2; 3]));
    let mut open = cube(0.0);
    open.pop();
    expect(Shape::new(&[("open", open)]).refused(&one(0), CORNER), "3 free");
    let two = Shape::new(&[("one", cube(0.0)), ("two", cube(0.7))]);
    expect(two.refused(&one(0), CORNER), "crosses itself");
    expect(
        gap().refused(&one(0), CORNER),
        "'low' (with layers) and 'high' (without)",
    );
    expect(gap().refused(&one(7), CORNER), "no region 'tag 7'");
    expect(gap().refused(&one(0), layers(0.01, 0.9, 5)), "growth");
    expect(gap().refused(&one(0), layers(0.0, 1.2, 5)), "first height");
    expect(gap().refused(&one(0), layers(0.01, 1.2, 0)), "count");
}
