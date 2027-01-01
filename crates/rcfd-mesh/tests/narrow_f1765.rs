//! F-1765 (ADR 1821): ledges, grooves, bevels, rims and short edges that are narrow for a cell size. The rows N1 to N8.

use rcfd_mesh::narrow::{narrow_places, Bounds, Narrow, NarrowKind, NarrowPlace};
use rcfd_mesh::surface::{box_surface, TriSurface};
use std::f64::consts::FRAC_PI_2;

type Vec3 = [f64; 3];
type Soup = Vec<[Vec3; 3]>;

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [0, 1, 2].map(|d| a[d] - b[d])
}

fn cross2(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// A simple polygon, counter-clockwise, as triangles of its corners: ears cut off one by one.
fn ears(p: &[[f64; 2]]) -> Vec<[usize; 3]> {
    let mut left: Vec<usize> = (0..p.len()).collect();
    let mut out = Vec::new();
    while left.len() > 2 {
        let n = left.len();
        let ear = (0..n).find(|&i| {
            let [a, b, c] = [left[(i + n - 1) % n], left[i], left[(i + 1) % n]];
            let inside = |&&q: &&usize| {
                ![a, b, c].contains(&q)
                    && cross2(p[a], p[b], p[q]) >= 0.0
                    && cross2(p[b], p[c], p[q]) >= 0.0
                    && cross2(p[c], p[a], p[q]) >= 0.0
            };
            cross2(p[a], p[b], p[c]) > 1e-15 && !left.iter().any(|q| inside(&q))
        });
        let i = ear.expect("a simple polygon");
        out.push([left[(i + n - 1) % n], left[i], left[(i + 1) % n]]);
        left.remove(i);
    }
    out
}

/// The profile `p` in x and y, counter-clockwise, drawn from z = 0 to 1. Region 0 `ends`, 1 `sides`.
fn drawn(p: &[[f64; 2]]) -> TriSurface {
    let at = |i: usize, z: f64| [p[i % p.len()][0], p[i % p.len()][1], z];
    let mut all: Soup = Vec::new();
    for [a, b, c] in ears(p) {
        all.push([at(a, 0.0), at(c, 0.0), at(b, 0.0)]);
        all.push([at(a, 1.0), at(b, 1.0), at(c, 1.0)]);
    }
    let ends = all.len();
    for i in 0..p.len() {
        let [a, b, c, d] = [at(i, 0.0), at(i + 1, 0.0), at(i + 1, 1.0), at(i, 1.0)];
        all.extend([[a, b, c], [a, c, d]]);
    }
    let mut s = TriSurface::from_soup(&all, 0.0);
    s.tags = (0..all.len()).map(|i| (i >= ends) as u32).collect();
    s
}

/// The step: 2 x 1 x 1, its upper half set back by 0.05.
fn step() -> TriSurface {
    drawn(&[[0.0, 0.0], [2.0, 0.0], [2.0, 0.5], [1.95, 0.5], [1.95, 1.0], [0.0, 1.0]])
}

fn look(s: &TriSurface, bounds: Bounds, size: f64) -> Narrow {
    let names = ["ends", "sides"].map(String::from);
    let n = narrow_places(s, &names, bounds, size, 40.0);
    for p in &n.places {
        println!("{}", p.say("m"));
    }
    assert_eq!(n.total, n.places.len());
    n
}

/// The one place of `n`, its kind, width and length checked.
fn one(n: &Narrow, kind: NarrowKind, width: f64, length: f64, what: &str) -> NarrowPlace {
    assert_eq!(n.places.len(), 1, "{what}: {:?}", n.places);
    let p = &n.places[0];
    assert_eq!(p.kind, kind, "{what}");
    assert!((p.width / width - 1.0).abs() < 1e-9, "{what}: width {}", p.width);
    assert!((p.length / length - 1.0).abs() < 1e-9, "{what}: length {}", p.length);
    p.clone()
}

#[test]
fn n1_a_ledge_is_named_with_place_width_and_group() {
    let n = look(&step(), Bounds::Part, 0.25);
    let p = one(&n, NarrowKind::Ledge, 0.05, 1.0, "N1");
    assert_eq!(p.groups, ["sides"], "N1");
    let [x, y, z] = p.at;
    assert!((1.95..=2.0).contains(&x) && (y - 0.5).abs() < 1e-9, "N1 {:?}", p.at);
    assert!((z - 0.5).abs() < 0.1, "N1: near the middle, {:?}", p.at);
    assert!(p.warns() && n.worst() == Some(&p), "N1");
}

#[test]
fn n2_a_clean_fillet_is_not_named() {
    for r in [0.05, 0.2] {
        for k in [3, 6, 24] {
            let mut p = vec![[0.0, 0.0], [2.0, 0.0]];
            p.extend((0..=k).map(|i| {
                let (s, c) = (FRAC_PI_2 * i as f64 / k as f64).sin_cos();
                [2.0 - r + r * c, 1.0 - r + r * s]
            }));
            p.push([0.0, 1.0]);
            let n = look(&drawn(&p), Bounds::Part, 1.0);
            assert!(n.places.is_empty(), "N2, radius {r}, {k} facets: {:?}", n.places);
        }
    }
}

/// N3: four rims 0.05 wide, and no warning.
fn rims(n: &Narrow, what: &str) {
    assert_eq!(n.places.len(), 4, "{what}: {:?}", n.places);
    for p in &n.places {
        assert_eq!(p.kind, NarrowKind::Thickness, "{what}");
        assert!((p.width / 0.05 - 1.0).abs() < 1e-9, "{what}: {}", p.width);
        assert!((p.length - 1.0).abs() < 1e-9, "{what}: {}", p.length);
    }
    assert!(n.worst().is_none(), "{what}: no warning");
}

#[test]
fn n3_the_rim_of_a_plate_is_a_thickness() {
    let plate = box_surface([0.0; 3], [1.0, 1.0, 0.05], [1, 1, 1]);
    rims(&look(&plate, Bounds::Part, 0.25), "N3, the part");
    // the plate as a hole in a box of fluid
    let mut flow = box_surface([-2.0; 3], [3.0; 3], [1, 1, 1]);
    let mut hole = plate;
    hole.flip_all();
    flow.append(&hole);
    rims(&look(&flow, Bounds::Fluid, 0.25), "N3, the flow");
}

#[test]
fn n4_the_limit_is_a_quarter_of_the_size() {
    assert_eq!(look(&step(), Bounds::Part, 0.21).places.len(), 1, "N4");
    assert!(look(&step(), Bounds::Part, 0.19).places.is_empty(), "N4");
}

/// Each triangle as four, by the middles of its edges.
fn split(s: &TriSurface) -> TriSurface {
    let mid = |a: Vec3, b: Vec3| [0, 1, 2].map(|d| 0.5 * (a[d] + b[d]));
    let mut all: Soup = Vec::new();
    for i in 0..s.n_tris() {
        let [a, b, c] = s.tri_points(i);
        let (d, e, f) = (mid(a, b), mid(b, c), mid(c, a));
        all.extend([[a, d, f], [d, b, e], [f, e, c], [d, e, f]]);
    }
    let mut out = TriSurface::from_soup(&all, 0.0);
    out.tags = (0..all.len()).map(|i| s.tags[i / 4]).collect();
    out
}

#[test]
fn n5_turned_small_and_split_gives_the_same() {
    let fine = split(&split(&step()));
    one(
        &look(&fine, Bounds::Part, 0.25),
        NarrowKind::Ledge,
        0.05,
        1.0,
        "N5, split",
    );
    for mut s in [step(), fine] {
        let ((a, b), (c, d)) = (0.7f64.sin_cos(), 0.4f64.sin_cos());
        for p in &mut s.points {
            let [x, y, z] = *p;
            let (x, y) = (b * x - a * y, a * x + b * y);
            *p = [x, d * y - c * z, c * y + d * z].map(|x| 1e-3 * x);
        }
        one(
            &look(&s, Bounds::Part, 0.25e-3),
            NarrowKind::Ledge,
            0.05e-3,
            1e-3,
            "N5, turned",
        );
    }
}

#[test]
fn n6_the_corners_of_a_face_are_no_strips() {
    // corners of 45, 60 and 75 degrees
    let (a, b) = (45f64.to_radians(), 60f64.to_radians());
    let h = a.tan() * b.tan() / (a.tan() + b.tan());
    let n = look(&drawn(&[[0.0, 0.0], [1.0, 0.0], [h / a.tan(), h]]), Bounds::Part, 0.5);
    assert!(n.places.is_empty(), "N6: {:?}", n.places);
}

#[test]
fn n7_a_corner_cut_off_is_a_short_edge() {
    let c = 0.05;
    // the cube as the three faces away from the corner at the origin, and three with the corner cut off
    let turn = |p: Vec3, k: usize| [p[(3 - k) % 3], p[(4 - k) % 3], p[(5 - k) % 3]];
    let mut all: Soup = Vec::new();
    for k in 0..3 {
        // the face z = 1, outward, and the face z = 0 without the corner, each turned to all three axes
        let far: Soup = vec![
            [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0]],
            [[0.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0]],
        ];
        let cut: Soup = vec![
            [[c, 0.0, 0.0], [0.0, c, 0.0], [1.0, 1.0, 0.0]],
            [[0.0, c, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
            [[c, 0.0, 0.0], [1.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
        ];
        all.extend(far.into_iter().chain(cut).map(|t| t.map(|p| turn(p, k))));
    }
    all.push([[c, 0.0, 0.0], [0.0, 0.0, c], [0.0, c, 0.0]]);
    let s = TriSurface::from_soup(&all, 0.0);
    let whole = 1.0 - c * c * c / 6.0;
    assert!(
        (s.enclosed_volume() - whole).abs() < 1e-12,
        "the shape: {}",
        s.enclosed_volume()
    );
    let l = c * 2f64.sqrt();
    let p = one(&look(&s, Bounds::Part, 1.0), NarrowKind::Edge, l, 3.0 * l, "N7");
    assert!(sub(p.at, [0.0; 3]).iter().all(|x| x.abs() <= c), "N7 {:?}", p.at);
}

#[test]
fn n8_a_slot_and_a_bevel() {
    let slot = [
        [0.0, 0.0],
        [2.0, 0.0],
        [2.0, 1.0],
        [1.05, 1.0],
        [1.05, 0.6],
        [1.0, 0.6],
        [1.0, 1.0],
        [0.0, 1.0],
    ];
    one(
        &look(&drawn(&slot), Bounds::Part, 0.25),
        NarrowKind::Groove,
        0.05,
        1.0,
        "N8, the slot",
    );
    // the same slot as part of a channel: the block is the material beside the fluid
    let fluid = [
        [0.0, 0.0],
        [2.0, 0.0],
        [2.0, 1.0],
        [1.05, 1.0],
        [1.05, 1.4],
        [1.0, 1.4],
        [1.0, 1.0],
        [0.0, 1.0],
    ];
    // its floor, and the two ends of the fluid in it, which are as narrow and as long as it is deep
    let n = look(&drawn(&fluid), Bounds::Fluid, 0.25);
    assert_eq!(n.places.len(), 3, "N8, the slot of a flow: {:?}", n.places);
    for p in &n.places {
        assert_eq!(p.kind, NarrowKind::Groove, "N8, the slot of a flow");
        assert!(
            (p.width / 0.05 - 1.0).abs() < 1e-9,
            "N8, the slot of a flow: {}",
            p.width
        );
        let long = if p.groups == ["sides"] { 1.0 } else { 0.4 };
        assert!(
            (p.length / long - 1.0).abs() < 1e-9,
            "N8, the slot of a flow: {}",
            p.length
        );
    }
    let a = 0.05 / 2f64.sqrt();
    let bevel = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0 - a], [2.0 - a, 1.0], [0.0, 1.0]];
    one(
        &look(&drawn(&bevel), Bounds::Part, 0.25),
        NarrowKind::Bevel,
        0.05,
        1.0,
        "N8, the bevel",
    );
}

/// The time for a large surface, which is told and not judged.
#[test]
fn a_large_surface_takes_this_long() {
    let s = box_surface([0.0; 3], [1.0; 3], [130; 3]);
    let t = std::time::Instant::now();
    let n = look(&s, Bounds::Part, 0.01);
    println!("{} triangles: {:.2} s", s.n_tris(), t.elapsed().as_secs_f64());
    assert!(n.places.is_empty());
}
