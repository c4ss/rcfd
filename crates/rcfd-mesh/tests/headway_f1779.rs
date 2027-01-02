//! F-1779 (ADR 1835, amendment 1): a try of the refinement whose new points fall on old ones ends, and no mesh of today
//! changes by it. Checks E1, E2, E3 and E6; the shapes are general ones.

use rcfd_mesh::surface::{box_surface, cube, cylinder, icosphere, torus, TriSurface};
use rcfd_mesh::tetmesh::{tetrahedralize, TetMesh, TetOptions};
use std::f64::consts::PI;

type Vec3 = [f64; 3];

/// Half of a pipe of radius 0.5 and length 4 with `4 k` edges round and along; `turned` in space.
fn half_pipe(k: usize, turned: bool) -> TriSurface {
    let n = 4 * k;
    let disc = |ring: usize, m: usize| -> [f64; 2] {
        let r = 0.5 * ring as f64 / k as f64;
        match m {
            0 => [r, 0.0],
            m if m == 4 * ring => [-r, 0.0],
            m => {
                let a = PI * m as f64 / (4 * ring) as f64;
                [r * a.cos(), r * a.sin()]
            }
        }
    };
    let at = |[x, y]: [f64; 2], j: usize| -> Vec3 {
        let z = 4.0 * j as f64 / n as f64;
        if !turned {
            return [x, y, z];
        }
        let ((s, c), (t, d)) = (0.7f64.sin_cos(), 0.4f64.sin_cos());
        let (x, y) = (c * x - s * y, s * x + c * y);
        [x, d * y - t * z, t * y + d * z]
    };
    // each triangle looks away from a point inside
    let mut soup: Vec<[Vec3; 3]> = Vec::new();
    let mut put = |t: [Vec3; 3], inside: Vec3| {
        let less = |a: Vec3, b: Vec3| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let (u, v, w) = (less(t[1], t[0]), less(t[2], t[0]), less(t[0], inside));
        let volume = w[0] * (u[1] * v[2] - u[2] * v[1])
            + w[1] * (u[2] * v[0] - u[0] * v[2])
            + w[2] * (u[0] * v[1] - u[1] * v[0]);
        soup.push(if volume < 0.0 { [t[0], t[2], t[1]] } else { t });
    };
    let inside = at([0.0, 0.2], n / 2);
    let rim: Vec<[f64; 2]> = (0..=4 * k).map(|m| disc(k, m)).collect();
    let flat: Vec<[f64; 2]> = (0..=k)
        .rev()
        .map(|r| disc(r, 4 * r))
        .chain((1..=k).map(|r| disc(r, 0)))
        .collect();
    for line in [&rim, &flat] {
        for w in line.windows(2) {
            for j in 0..n {
                let q = [at(w[0], j), at(w[1], j), at(w[1], j + 1), at(w[0], j + 1)];
                put([q[0], q[1], q[2]], inside);
                put([q[0], q[2], q[3]], inside);
            }
        }
    }
    for j in [0, n] {
        for r in 0..k {
            for s in 0..4 {
                for i in 0..=r {
                    let far = |i: usize| at(disc(r + 1, s * (r + 1) + i), j);
                    let near = |i: usize| at(disc(r, s * r + i), j);
                    put([far(i), far(i + 1), near(i)], inside);
                    if i < r {
                        put([near(i), far(i + 1), near(i + 1)], inside);
                    }
                }
            }
        }
    }
    TriSurface::from_soup(&soup, 0.0)
}

/// Equal to the last bit.
fn equal(a: &TetMesh, b: &TetMesh) -> bool {
    let bits = |m: &TetMesh| -> Vec<[u64; 3]> { m.points.iter().map(|p| p.map(f64::to_bits)).collect() };
    bits(a) == bits(b) && a.cells == b.cells && a.surface.tris == b.surface.tris && a.surface.tags == b.surface.tags
}

/// The mesh with the ending, which has to be that without it.
fn same(what: &str, s: &TriSurface, opt: &TetOptions) -> TetMesh {
    let without = TetOptions {
        stop_without_headway: false,
        ..opt.clone()
    };
    let (a, b) = (tetrahedralize(s, opt), tetrahedralize(s, &without));
    let a = a.unwrap_or_else(|e| panic!("{what}: {e}"));
    let b = b.unwrap_or_else(|e| panic!("{what}, without the ending: {e}"));
    println!("{what}: {} cells, first try: {:?}", a.cells.len(), a.report.first_try);
    assert!(equal(&a, &b), "{what}: the mesh has changed");
    a
}

#[test]
fn e1_the_meshes_of_today_stay() {
    let shapes = [
        ("box", box_surface([0.0; 3], [2.0, 1.0, 0.5], [4, 2, 1])),
        ("plate", box_surface([0.0; 3], [1.0, 1.0, 0.02], [8, 8, 1])),
        ("cube", cube(1.0, 4)),
        ("ball", icosphere(1.0, 2)),
        ("torus", torus(1.0, 0.3, 24, 12)),
        ("cylinder", cylinder(0.5, 2.0, 16, 8)),
        ("long cylinder", cylinder(0.5, 2.0, 24, 2)),
        ("half pipe", half_pipe(4, false)),
        ("half pipe, turned", half_pipe(4, true)),
        ("half pipe, finer", half_pipe(8, false)),
        ("half pipe, finer, turned", half_pipe(8, true)),
    ];
    for (name, s) in &shapes {
        same(name, s, &TetOptions::default());
        let size = TetOptions {
            size: Some(0.2),
            ..TetOptions::default()
        };
        same(&format!("{name}, with a size"), s, &size);
        let swept = TetOptions {
            quality_sweeps: 2,
            ..TetOptions::default()
        };
        same(&format!("{name}, with sweeps"), s, &swept);
    }
}

/// The place that a message names.
fn place(message: &str) -> Vec3 {
    let inner = message.split(['(', ')']).nth(1).unwrap();
    let x: Vec<f64> = inner.split(", ").map(|x| x.parse().unwrap()).collect();
    [x[0], x[1], x[2]]
}

/// The distance that a message names.
fn distance(message: &str) -> f64 {
    let rest = message.split("would lie ").nth(1).unwrap();
    rest.split(' ').next().unwrap().parse().unwrap()
}

/// The length of the shortest edge.
fn shortest(s: &TriSurface) -> f64 {
    let edges = s.tris.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]);
    let length = |(a, b): (usize, usize)| {
        let (p, q) = (s.points[a], s.points[b]);
        (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>().sqrt()
    };
    edges.map(length).fold(f64::INFINITY, f64::min)
}

/// E2: the first try runs away and ends with its place, and the second gives the mesh. E6: it ends at a distance that is
/// nothing beside the edges, not before.
fn straight(k: usize, points: usize) {
    let clock = std::time::Instant::now();
    let opt = TetOptions {
        max_steiner_factor: points,
        ..TetOptions::default()
    };
    let pipe = half_pipe(k, false);
    let m = tetrahedralize(&pipe, &opt).unwrap();
    let why = m.report.first_try.clone().expect("the first try gave no mesh").why;
    println!(
        "E2 {} edges: {:.1} s, {} cells, {why}",
        4 * k,
        clock.elapsed().as_secs_f64(),
        m.cells.len()
    );
    assert!(why.contains("no headway"), "{why}");
    // the message has two digits
    let (d, least) = (distance(&why), 1e-6 * shortest(&pipe));
    assert!(
        d <= 1.05 * least,
        "E6: ended at {d:e}, and only below {least:e} it may: {why}"
    );
    let [x, y, z] = place(&why);
    assert!(
        x.abs() <= 0.5 && (0.0..=0.5).contains(&y) && (0.0..=4.0).contains(&z),
        "{why}"
    );
    assert!(m.to_mesh(&Default::default()).is_ok());
}

#[test]
fn e2_a_first_try_that_runs_away_ends_with_its_place() {
    // the small limit of points is for the planted fault, which would else take ten minutes
    straight(10, 10);
}

#[test]
#[ignore = "minutes; run for ADR 1835"]
fn e2_finer() {
    straight(12, 100);
    straight(16, 100);
}

#[test]
fn e3_turned_40() {
    same("E3, 40 edges", &half_pipe(10, true), &TetOptions::default());
}

#[test]
#[ignore = "minutes; run for ADR 1835"]
fn e3_finer() {
    same("E3, 48 edges", &half_pipe(12, true), &TetOptions::default());
    same("E3, 64 edges", &half_pipe(16, true), &TetOptions::default());
}
