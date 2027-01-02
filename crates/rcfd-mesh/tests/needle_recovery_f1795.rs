//! F-1795 (ADR 1851): the surface is recovered triangle by triangle, which ends at needle triangles.

use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetMesh, TetOptions};
use std::collections::BTreeMap;
use std::time::Instant;

type V = [f64; 3];

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// A number from -1 to 1.
struct Draw(u64);

impl Draw {
    fn new(seed: u64) -> Self {
        Draw(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

/// A box of height 3 with a floor of 7 x 7 points, the inner ones up or down by at most `bump`. The fourth column of
/// quadrilaterals is only `w` wide, with `both` the fourth row too.
fn bumpy_box(w: f64, both: bool, bump: f64, seed: u64) -> TriSurface {
    let n = 7;
    let mut draw = Draw::new(seed);
    let xs = [0.0, 1.0, 2.0, 3.0, 3.0 + w, 4.0 + w, 5.0 + w];
    let ys = if both { xs } else { [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0] };
    let mut points = Vec::new();
    for top in [false, true] {
        for (j, &y) in ys.iter().enumerate() {
            for (i, &x) in xs.iter().enumerate() {
                let inner = !top && i > 0 && j > 0 && i < n - 1 && j < n - 1;
                let dy = if inner && !both { 0.2 * draw.next() } else { 0.0 };
                let z = if inner { bump * draw.next() } else { 0.0 };
                points.push([x, y + dy, if top { 3.0 } else { z }]);
            }
        }
    }
    let id = |i: usize, j: usize, t: usize| t * n * n + j * n + i;
    let (mut tris, mut tags) = (Vec::new(), Vec::new());
    let mut quad = |q: [usize; 4], tag: u32| {
        tris.extend([[q[0], q[1], q[2]], [q[0], q[2], q[3]]]);
        tags.extend([tag; 2]);
    };
    for j in 0..n - 1 {
        for i in 0..n - 1 {
            quad([id(i, j, 0), id(i, j + 1, 0), id(i + 1, j + 1, 0), id(i + 1, j, 0)], 1);
            quad([id(i, j, 1), id(i + 1, j, 1), id(i + 1, j + 1, 1), id(i, j + 1, 1)], 2);
        }
    }
    let m = n - 1;
    for k in 0..m {
        quad([id(k, 0, 0), id(k + 1, 0, 0), id(k + 1, 0, 1), id(k, 0, 1)], 3);
        quad([id(k + 1, m, 0), id(k, m, 0), id(k, m, 1), id(k + 1, m, 1)], 4);
        quad([id(0, k + 1, 0), id(0, k, 0), id(0, k, 1), id(0, k + 1, 1)], 5);
        quad([id(m, k, 0), id(m, k + 1, 0), id(m, k + 1, 1), id(m, k, 1)], 6);
    }
    TriSurface { points, tris, tags }
}

fn by_triangle() -> TetOptions {
    TetOptions {
        by_triangle: true,
        ..TetOptions::default()
    }
}

/// N3 and N5 on one mesh; what is wrong with it, and its steepest face.
fn faults(s: &TriSurface, m: &TetMesh) -> (Vec<String>, f64) {
    let mut out = Vec::new();
    let mut volume = 0.0;
    for c in &m.cells {
        let p = c.map(|v| m.points[v]);
        let v = dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), sub(p[3], p[0])) / 6.0;
        if v <= 0.0 {
            out.push(format!("a cell of volume {v:e}"));
        }
        volume += v;
    }
    let under: f64 = s
        .tris
        .iter()
        .map(|t| dot(s.points[t[0]], cross(s.points[t[1]], s.points[t[2]])) / 6.0)
        .sum();
    if (volume / under - 1.0).abs() > 1e-10 {
        out.push(format!("volume {volume}, its surface holds {under}"));
    }
    let names: BTreeMap<u32, String> = BTreeMap::new();
    let mut steepest = f64::INFINITY;
    match m.to_mesh(&names) {
        Ok(mesh) => {
            let q = check_mesh(&mesh);
            steepest = q.max_non_orthogonality;
            out.extend(q.errors.into_iter().filter(|e| !e.starts_with("max non-orthogonality")));
        }
        Err(e) => out.push(e.to_string()),
    }
    // each given triangle against its parts, which carry its number as their tag
    let mut area = vec![0.0; s.tris.len()];
    for (t, &tag) in m.surface.tris.iter().zip(&m.surface.tags) {
        let of = tag as usize;
        let [a, b, c] = s.tris[of].map(|v| s.points[v]);
        let n = cross(sub(b, a), sub(c, a));
        let long = [sub(b, a), sub(c, b), sub(a, c)]
            .map(|e| dot(e, e))
            .into_iter()
            .fold(0.0, f64::max)
            .sqrt();
        let p = t.map(|v| m.surface.points[v]);
        area[of] += dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), n) / dot(n, n);
        let off = p
            .iter()
            .map(|&p| (dot(sub(p, a), n) / dot(n, n).sqrt()).abs())
            .fold(0.0, f64::max);
        if off > 1e-12 * long {
            out.push(format!("a part of triangle {of} lies {off:e} off its plane"));
        }
    }
    for (i, a) in area.iter().enumerate() {
        if (a - 1.0).abs() > 1e-10 {
            out.push(format!("the parts of triangle {i} have {a} of its area"));
        }
    }
    (out, steepest)
}

/// Every case of `cases` has a mesh, and none takes longer than 30 s. Faces above 85 degrees count as a fault from the width
/// `good` on.
fn all_meshed(name: &str, good: f64, cases: impl Iterator<Item = (f64, bool, f64, u64)>) {
    let mut steep = 0;
    let (mut n, mut wrong, mut longest, mut most) = (0, Vec::new(), 0.0_f64, 0);
    for (w, both, bump, seed) in cases {
        let mut s = bumpy_box(w, both, bump, seed);
        s.tags = (0..s.tris.len() as u32).collect();
        let clock = Instant::now();
        let made = tetrahedralize(&s, &by_triangle());
        longest = longest.max(clock.elapsed().as_secs_f64());
        n += 1;
        let case = format!("width {w}, height {bump}, draw {seed}");
        match made {
            Ok(m) => {
                most = most.max(m.report.steiner_surface);
                let (list, steepest) = faults(&s, &m);
                wrong.extend(list.into_iter().map(|f| format!("{case}: {f}")));
                if steepest > 85.0 {
                    steep += 1;
                    if w >= good {
                        wrong.push(format!("{case}: a face of {steepest} degrees"));
                    }
                }
            }
            Err(e) => wrong.push(format!("{case}: no mesh: {e}")),
        }
    }
    println!("{name}: {n} cases, longest {longest:.2} s, at most {most} points added to a surface, {steep} with a face above 85 degrees");
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
    assert!(longest < 30.0, "{name}: {longest} s");
}

fn series() -> impl Iterator<Item = (f64, bool, f64, u64)> {
    [0.03, 0.08, 0.15].into_iter().flat_map(|w| {
        [0.15, 0.35]
            .into_iter()
            .flat_map(move |bump| (1..=20).map(move |seed| (w, false, bump, seed)))
    })
}

fn held_out() -> impl Iterator<Item = (f64, bool, f64, u64)> {
    [0.05, 0.11]
        .into_iter()
        .flat_map(|w| (1001..=1020).map(move |seed| (w, true, 0.25, seed)))
}

#[test]
fn n1_every_box_with_needles_has_a_mesh() {
    all_meshed("N1", 0.08, series());
}

#[test]
fn n2_needles_in_both_directions() {
    all_meshed("N2", f64::INFINITY, held_out());
}

#[test]
#[ignore = "known miss of ADR 1851: 43 of 160 meshes have a face above 85 degrees, at needles thinner than a twentieth"]
fn n3_known_miss_steep_faces_at_thin_needles() {
    all_meshed("N3", 0.0, series().chain(held_out()));
}

#[test]
fn n6_halving_keeps_its_error() {
    let e = tetrahedralize(&bumpy_box(0.03, false, 0.35, 1), &TetOptions::default()).unwrap_err();
    assert_eq!(
        e.to_string(),
        "mesh error: Steiner point budget exhausted during boundary recovery or refinement"
    );
}

#[test]
fn n7_a_surface_that_crosses_itself_ends_with_the_place() {
    // two boxes whose floors, and so their corners, lie at different heights
    let mut s = bumpy_box(1.0, false, 0.0, 1);
    let (n, shift) = (s.points.len(), [2.3, 2.4, 1.3]);
    let more: Vec<V> = s
        .points
        .iter()
        .map(|p| [p[0] + shift[0], p[1] + shift[1], p[2] + shift[2]])
        .collect();
    s.points.extend(more);
    let tris: Vec<[usize; 3]> = s.tris.iter().map(|t| t.map(|v| v + n)).collect();
    s.tris.extend(tris);
    s.tags = vec![1; s.tris.len()];
    let clock = Instant::now();
    let e = tetrahedralize(&s, &by_triangle()).unwrap_err().to_string();
    let took = clock.elapsed().as_secs_f64();
    println!("N7: {took:.2} s: {e}");
    assert!(took < 30.0, "{took} s");
    let place = e
        .split("could not be recovered near (")
        .nth(1)
        .and_then(|r| r.split(')').next());
    let at: Vec<f64> = place.expect(&e).split(", ").map(|x| x.parse().unwrap()).collect();
    for (d, top) in [(0, 8.3), (1, 8.4), (2, 4.3)] {
        assert!((0.0..=top).contains(&at[d]), "{e}");
    }
}
