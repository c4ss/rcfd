//! ADR 1631 (F-1527): B1, the search tree gives the bits of a pass over all triangles; J2, joining the vertices of a sliver
//! leaves the surface closed; H1 to H3, heavy: large surfaces and one million cells, the time of each stage.

use rcfd_core::vec3::{add, scale, Vec3};
use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::surface::{box_surface, cube, cylinder, icosphere, torus, TriSurface};
use rcfd_mesh::surface_remesh::{remesh, RemeshOptions, SizeBox, SizeField, SurfaceQuery};
use rcfd_mesh::surface_volume::{join_vertices, surface_faults, volume_mesh, VolumeOptions};
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use std::collections::BTreeMap;
use std::time::Instant;

/// Numbers in [0, 1) by a linear congruential generator (Knuth's MMIX constants).
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn point(&mut self, half: f64) -> Vec3 {
        [0; 3].map(|_| half * (2.0 * self.next() - 1.0))
    }
}

/// A sphere with triangles whose height is 1e-9 of their length, and some without any, beside it.
fn with_needles() -> TriSurface {
    let mut s = icosphere(1.0, 3);
    let mut r = Numbers(7);
    for i in 0..200 {
        let (a, d) = (r.point(1.5), r.point(1.0));
        let mut c = add(a, scale(d, 0.5));
        c[i % 3] += if i % 4 == 0 { 0.0 } else { 1e-9 };
        let n = s.points.len();
        s.points.extend([a, add(a, d), c]);
        s.tris.push([n, n + 1, n + 2]);
        s.tags.push(0);
    }
    s
}

/// B1: near, far, on vertices and on edges, and at places that are as far from many triangles.
#[test]
fn b1_the_tree_gives_the_bits_of_a_pass_over_all() {
    let shapes = [
        ("sphere", icosphere(1.0, 4)),
        ("torus", torus(1.0, 0.3, 64, 24)),
        ("cube", cube(2.0, 12)),
        ("cylinder", cylinder(0.5, 2.0, 400, 1)),
        ("needles", with_needles()),
    ];
    let mut wrong = 0;
    for (name, s) in shapes {
        let q = SurfaceQuery::new(&s);
        let mut r = Numbers(1);
        let mut places: Vec<Vec3> = vec![[0.0; 3]];
        for i in 0..600 {
            let t = s.tri_points((r.next() * s.n_tris() as f64) as usize);
            let mid = scale(add(t[0], t[1]), 0.5);
            places.extend([r.point(1.5), r.point(100.0), t[0], mid]);
            // on an axis and near the surface
            places.push(match i % 2 {
                0 => [0.0, 0.0, 3.0 * r.next() - 1.5],
                _ => add(mid, r.point(1e-3)),
            });
        }
        let bits = |(p, t, w): (Vec3, usize, [f64; 3])| (p.map(f64::to_bits), t, w.map(f64::to_bits));
        let differ = places
            .iter()
            .filter(|p| bits(q.closest(**p)) != bits(q.closest_of_all(**p)))
            .count();
        println!(
            "B1 {name}: {} triangles, {differ} of {} differ",
            s.n_tris(),
            places.len()
        );
        assert!(places.len() >= 3000);
        wrong += differ;
    }
    assert_eq!(wrong, 0);
}

/// J2: a box with one vertex doubled at a distance of 1e-7 and the gap filled by a sliver.
#[test]
fn j2_a_sliver_is_dropped_and_the_surface_stays_closed() {
    let mut s = box_surface([0.0; 3], [1.0; 3], [2; 3]);
    let clean = s.clone();
    // cut edge (a, b) open and fill the gap with the two triangles over a doubled middle vertex
    let [a, b, _] = s.tris[0];
    let mid = scale(add(s.points[a], s.points[b]), 0.5);
    let (m, n) = (s.points.len(), s.points.len() + 1);
    s.points.extend([mid, [mid[0] + 1e-7, mid[1], mid[2]]]);
    let split = |s: &mut TriSurface, t: usize, u: usize, v: usize, x: usize| {
        let (mut p, mut q) = (s.tris[t], s.tris[t]);
        for k in 0..3 {
            p[k] = if p[k] == v { x } else { p[k] };
            q[k] = if q[k] == u { x } else { q[k] };
        }
        s.tris[t] = p;
        s.tris.push(q);
        s.tags.push(0);
    };
    let other = (1..clean.n_tris())
        .find(|&t| s.tris[t].contains(&a) && s.tris[t].contains(&b))
        .unwrap();
    split(&mut s, 0, a, b, m);
    split(&mut s, other, a, b, n);
    // seen from triangle 0 the edge runs a, m, b; the filling runs the other way
    s.tris.extend([[m, a, n], [b, m, n]]);
    s.tags.extend([0, 0]);
    assert!(surface_faults(&s).is_empty(), "{:?}", surface_faults(&s));
    let j = join_vertices(&mut s, 1e-6);
    println!("J2: {j:?}");
    assert_eq!((j.vertices, j.triangles), (1, 2));
    assert!((j.largest - 1e-7).abs() <= 1e-15);
    assert!(surface_faults(&s).is_empty());
    assert_eq!(s.n_tris(), clean.n_tris() + 2);
    assert!((s.enclosed_volume() - 1.0).abs() <= 1e-12);
}

fn curved(size: f64) -> SizeField {
    SizeField::Curvature {
        theta: 0.5,
        h_min: size / 10.0,
        h_max: size,
    }
}

/// H1: large surfaces to a mesh.
#[test]
#[ignore = "heavy record (ADR 1631 H1): minutes on a hosted machine"]
fn h1_large_surfaces() {
    for (level, triangles, minutes) in [(6, 81_920, 5.0), (7, 327_680, 20.0)] {
        let s = icosphere(1.0, level);
        assert_eq!(s.n_tris(), triangles);
        let start = Instant::now();
        let opt = RemeshOptions {
            refuse_collinear: true,
            ..RemeshOptions::default()
        };
        let (r, _) = remesh(&s, &curved(0.1), &opt).unwrap();
        let remeshed = start.elapsed().as_secs_f64();
        println!("H1 {triangles}: remesh {remeshed:.1} s, {} triangles", r.n_tris());
        let tm = tetrahedralize(&r, &TetOptions::default()).unwrap();
        let filled = start.elapsed().as_secs_f64();
        let q = check_mesh(&tm.to_mesh(&BTreeMap::new()).unwrap());
        let all = start.elapsed().as_secs_f64();
        println!(
            "H1 {triangles}: fill {:.1} s, mesh and check {:.1} s, {} cells, {:.2} degrees, all {all:.1} s",
            filled - remeshed,
            all - filled,
            q.n_cells,
            q.max_non_orthogonality
        );
        assert!(q.is_ok(), "{:?}", q.errors);
        assert!(all <= 60.0 * minutes, "{all} s");
    }
}

/// H2: one million cells.
#[test]
#[ignore = "heavy record (ADR 1631 H2): minutes on a hosted machine"]
fn h2_one_million_cells() {
    let s = box_surface([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]);
    let mut opt = VolumeOptions::new(curved(0.25));
    opt.regions.push(SizeBox {
        lo: [0.0; 3],
        hi: [2.0, 1.0, 1.0],
        h: 0.027,
        growth: 0.5,
    });
    let start = Instant::now();
    let mut all = vec![opt.size.clone()];
    all.extend(opt.regions.iter().map(|b| SizeField::Graded(*b)));
    let (r, _) = remesh(&s, &SizeField::Min(all), &opt.remesh).unwrap();
    println!(
        "H2: remesh alone {:.1} s, {} triangles",
        start.elapsed().as_secs_f64(),
        r.n_tris()
    );
    let start = Instant::now();
    let v = volume_mesh(&s, &BTreeMap::new(), &opt).unwrap();
    let made = start.elapsed().as_secs_f64();
    println!("H2: {} cells in {made:.1} s, {:?}", v.mesh.n_cells(), v.tet);
    let q = check_mesh(&v.mesh);
    println!(
        "H2: check {:.1} s, {:.2} degrees, {:?}",
        start.elapsed().as_secs_f64() - made,
        q.max_non_orthogonality,
        q.errors
    );
    assert!(q.is_ok(), "{:?}", q.errors);
    assert!(q.n_cells >= 1_000_000, "{}", q.n_cells);
    assert!(made <= 1800.0, "{made} s");
}

/// H3: the tree against a pass over all triangles.
#[test]
#[ignore = "heavy record (ADR 1631 H3): a time, for a machine without other work"]
fn h3_the_tree_is_faster() {
    let s = icosphere(1.0, 7);
    let start = Instant::now();
    let q = SurfaceQuery::new(&s);
    let built = start.elapsed().as_secs_f64();
    let mut r = Numbers(3);
    let places: Vec<Vec3> = (0..200).map(|_| r.point(1.2)).collect();
    let time = |f: &dyn Fn(Vec3) -> usize| {
        let start = Instant::now();
        let sum: usize = places.iter().map(|p| f(*p)).sum();
        (start.elapsed().as_secs_f64(), sum)
    };
    let (all, a) = time(&|p| q.closest_of_all(p).1);
    let (tree, b) = time(&|p| q.closest(p).1);
    println!(
        "H3: tree built in {built:.3} s; 200 queries {tree:.6} s, over all {all:.3} s: {:.0} times",
        all / tree
    );
    assert_eq!(a, b);
    assert!(all / tree >= 100.0);
}
