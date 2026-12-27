//! ADR 1644 (F-1539): a body that meets sides of its box. C1 to C3: the surface of the box less the body, against exact
//! geometry; C4: the flat fill of a region with holes.

use rcfd_core::vec3::{norm, Vec3};
use rcfd_mesh::predicates::orient3d;
use rcfd_mesh::surface::{box_surface, icosphere, torus, TriSurface};
use rcfd_mesh::surface_cut::{box_less_body, fill};
use rcfd_mesh::surface_volume::surface_faults;

/// The tag of the first side; the body has 0.
const FIRST: u32 = 1;

fn area_of(s: &TriSurface, tag: u32) -> f64 {
    let of = |i: usize| {
        if s.tags[i] == tag {
            norm(s.tri_area_vector(i))
        } else {
            0.0
        }
    };
    (0..s.n_tris()).map(of).sum()
}

/// C3: closed, and every triangle of a side in its plane and turned outward by the exact predicate.
fn is_clean(s: &TriSurface, lo: Vec3, hi: Vec3) {
    assert!(surface_faults(s).is_empty(), "{:?}", surface_faults(s));
    for i in 0..s.n_tris() {
        if s.tags[i] < FIRST {
            continue;
        }
        let side = (s.tags[i] - FIRST) as usize;
        let k = side / 2;
        let [a, b, c] = s.tri_points(i);
        let plane = if side % 2 == 0 { lo[k] } else { hi[k] };
        assert!(
            [a, b, c].iter().all(|p| p[k] == plane),
            "side {side}: {a:?} {b:?} {c:?}"
        );
        let mut out = a;
        out[k] += if side % 2 == 0 { -1.0 } else { 1.0 };
        assert_eq!(orient3d(a, b, c, out), 1, "side {side}: {a:?} {b:?} {c:?}");
    }
}

/// C1: a block of 1 x 1 x 0.6 m in a box of 4 x 3 x 2 m.
#[test]
fn c1_a_block_on_sides_leaves_the_exact_box() {
    let (lo, hi) = ([0.0; 3], [4.0, 3.0, 2.0]);
    for (name, a, b, sides) in [
        ("on the ground", [1.0, 1.0, 0.0], [2.0, 2.0, 0.6], vec![4]),
        ("sunk", [1.0, 1.0, -0.2], [2.0, 2.0, 0.4], vec![4]),
        ("at an edge", [1.0, -0.3, -0.2], [2.0, 0.7, 0.4], vec![2, 4]),
        ("at a corner", [3.5, -0.3, -0.2], [4.5, 0.7, 0.4], vec![1, 2, 4]),
        ("at a corner, flush", [3.0, 0.0, 0.0], [4.0, 1.0, 0.6], vec![1, 2, 4]),
        ("through", [1.0, 1.0, -0.2], [2.0, 2.0, 2.3], vec![4, 5]),
    ] {
        let (s, report) = box_less_body(&box_surface(a, b, [3, 4, 2]), (lo, hi), FIRST, 0.3, 0.05).unwrap();
        assert_eq!((report.sides, report.moved), (sides, 0), "{name}");
        is_clean(&s, lo, hi);
        // the part of the block inside the box, along each axis
        let part = [0, 1, 2].map(|k| b[k].min(hi[k]) - a[k].max(lo[k]));
        let volume = 24.0 - part[0] * part[1] * part[2];
        let got = s.enclosed_volume();
        println!("C1 {name}: {} triangles, volume {got} of {volume}", s.n_tris());
        assert!((got / volume - 1.0).abs() <= 1e-12, "{name}: {got} {volume}");
        for side in 0..6 {
            let k = side / 2;
            let (u, v) = ((k + 1) % 3, (k + 2) % 3);
            let meets = if side % 2 == 0 { a[k] <= lo[k] } else { b[k] >= hi[k] };
            let hole = if meets { part[u] * part[v] } else { 0.0 };
            let area = (hi[u] - lo[u]) * (hi[v] - lo[v]) - hole;
            let got = area_of(&s, FIRST + side as u32);
            assert!((got / area - 1.0).abs() <= 1e-12, "{name}, side {side}: {got} {area}");
        }
    }
}

/// C2: a curved body cut from both sides at one height: the parts make the whole.
#[test]
fn c2_two_halves_make_the_whole() {
    for (name, body) in [("sphere", icosphere(0.5, 3)), ("torus", torus(1.0, 0.3, 48, 16))] {
        for i in 0..7 {
            // heights across the torus along its ring plane, so that some cuts have two loops
            let at = -0.41 + 0.137 * f64::from(i);
            let (lo, hi) = ([-2.0; 3], [2.0; 3]);
            let half = |lo: Vec3, hi: Vec3| {
                let (s, _) = box_less_body(&body, (lo, hi), FIRST, 0.4, 1e-3).unwrap();
                is_clean(&s, lo, hi);
                let sum = (0..s.n_tris()).fold([0.0; 3], |t, i| {
                    let a = s.tri_area_vector(i);
                    [t[0] + a[0], t[1] + a[1], t[2] + a[2]]
                });
                assert!(norm(sum) <= 1e-12 * s.area(), "{name} at {at}: {sum:?}");
                s.enclosed_volume()
            };
            let both = half([at, lo[1], lo[2]], hi) + half(lo, [at, hi[1], hi[2]]);
            let whole = 64.0 - body.enclosed_volume();
            println!("C2 {name} at {at:.3}: {both} of {whole}");
            assert!((both / whole - 1.0).abs() <= 1e-12, "{name} at {at}: {both} {whole}");
        }
    }
}

/// C4: `loops` filled: the area, and the number of triangles by Euler's formula.
fn filled(name: &str, loops: &[Vec<[f64; 2]>], parts: usize, area: f64) {
    let points: Vec<[f64; 2]> = loops.concat();
    let mut n = 0;
    let numbers: Vec<Vec<usize>> = loops
        .iter()
        .map(|l| {
            n += l.len();
            (n - l.len()..n).collect()
        })
        .collect();
    let tris = fill(&numbers, &|i| points[i]).unwrap();
    let twice = |t: &[usize; 3]| {
        let [a, b, c] = t.map(|i| points[i]);
        (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
    };
    let got: f64 = tris.iter().map(|t| 0.5 * twice(t)).sum();
    // no two overlap: the centre of each lies in one only
    let holds = |t: &[usize; 3], x: [f64; 2]| {
        (0..3).all(|i| {
            let (a, b) = (points[t[i]], points[t[(i + 1) % 3]]);
            (b[0] - a[0]) * (x[1] - a[1]) - (x[0] - a[0]) * (b[1] - a[1]) > 0.0
        })
    };
    for t in &tris {
        let x = [0, 1].map(|k| t.iter().map(|&i| points[i][k]).sum::<f64>() / 3.0);
        assert_eq!(tris.iter().filter(|t| holds(t, x)).count(), 1, "{name}: at {x:?}");
    }
    println!("C4 {name}: {} triangles, area {got} of {area}", tris.len());
    assert!(tris.iter().all(|t| twice(t) > 0.0), "{name}");
    assert!((got / area - 1.0).abs() <= 1e-12, "{name}: {got} {area}");
    let holes = loops.len() - parts;
    assert_eq!(tris.len(), points.len() + 2 * holes - 2 * parts, "{name}");
}

fn square(x: f64, y: f64, w: f64) -> Vec<[f64; 2]> {
    vec![[x, y], [x + w, y], [x + w, y + w], [x, y + w]]
}

fn back(mut l: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    l.reverse();
    l
}

#[test]
fn c4_a_flat_region_with_holes_is_filled() {
    // 40 teeth of width 1 and height 9 on a bar of height 1, with gaps of 1
    let mut comb = vec![[0.0, 0.0], [79.0, 0.0]];
    for i in (0..40).rev() {
        let x = 2.0 * f64::from(i);
        comb.extend([[x + 1.0, 10.0], [x, 10.0]]);
        if i > 0 {
            comb.extend([[x, 1.0], [x - 1.0, 1.0]]);
        }
    }
    filled("comb", &[comb], 1, 79.0 + 360.0);

    let mut grid = vec![square(0.0, 0.0, 11.0)];
    for i in 0..25 {
        grid.push(back(square(
            1.0 + 2.0 * f64::from(i % 5),
            1.0 + 2.0 * f64::from(i / 5),
            1.0,
        )));
    }
    filled("holes", &grid, 1, 121.0 - 25.0);

    let nested = [
        square(0.0, 0.0, 9.0),
        back(square(1.0, 1.0, 7.0)),
        square(3.0, 3.0, 2.0),
    ];
    filled("a part inside a hole", &nested, 2, 81.0 - 49.0 + 4.0);

    let along =
        |a: [f64; 2], b: [f64; 2]| (0..10).map(move |i| [0, 1].map(|k| a[k] + (b[k] - a[k]) * f64::from(i) / 10.0));
    let c = square(0.0, 0.0, 10.0);
    let row: Vec<[f64; 2]> = (0..4).flat_map(|i| along(c[i], c[(i + 1) % 4])).collect();
    filled("vertices in a row", &[row, back(square(2.0, 3.0, 4.0))], 1, 84.0);
}
