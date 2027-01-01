//! F-1571 (ADR 1675, amendments 3 and 4): inner radius and roundness against closed forms. V13 the inner radius of an
//! angle, V14 that of a hollow, V15 a sharp inner edge, V16 the roundness of a bore with harmonics, V17 the same after a
//! turn and a move.

use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, Vec3};
use rcfd_mesh::shape_report::{shape_report, ShapeOptions, ShapeReport};
use rcfd_mesh::surface::{icosphere, TriSurface};
use std::f64::consts::PI;

fn report(s: &TriSurface, names: &[&str], opt: &ShapeOptions) -> ShapeReport {
    let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    shape_report(s, &names, opt).unwrap()
}

/// `|value / exact - 1|` is at most `limit`.
fn near(what: &str, value: f64, exact: f64, limit: f64) {
    println!("{what}: {value} against {exact}, limit {limit}");
    assert!((value / exact - 1.0).abs() <= limit, "{what}: {value} against {exact}");
}

const RADIUS: f64 = 3.0;

/// Two walls of 10, 40 by 40 by 40, with an inner radius of 3 whose facets end at the `parts` of the quarter circle.
fn angle(parts: &[f64]) -> TriSurface {
    let mut c = vec![[0.0, 0.0], [40.0, 0.0], [40.0, 10.0]];
    let middle = 10.0 + RADIUS;
    c.extend(parts.iter().map(|p| {
        let a = -0.5 * PI - 0.5 * PI * p;
        [middle + RADIUS * a.cos(), middle + RADIUS * a.sin()]
    }));
    c.extend([[10.0, 40.0], [0.0, 40.0]]);
    let n = c.len();
    let mut points: Vec<Vec3> = c.iter().map(|c| [c[0], 0.0, c[1]]).collect();
    points.extend(c.iter().map(|c| [c[0], 40.0, c[1]]));
    let mut s = TriSurface::new(points, Vec::new());
    for k in 1..n - 1 {
        // the whole section is seen from the outer corner
        s.tris.extend([[0, k, k + 1], [k + 1 + n, k + n, n]]);
    }
    for a in 0..n {
        let b = (a + 1) % n;
        s.tris.extend([[b, a, a + n], [b, a + n, b + n]]);
    }
    s.tags = vec![0; s.tris.len()];
    s
}

fn even(n: usize) -> Vec<f64> {
    (0..=n).map(|k| k as f64 / n as f64).collect()
}

#[test]
fn v13_the_inner_radius_of_an_angle() {
    // facets of 3 to 12 degrees, a wide one beside a narrow one
    let wide = [12.0, 3.0, 11.0, 4.0, 10.0, 5.0, 12.0, 3.0, 9.0, 6.0, 8.0, 7.0];
    let uneven: Vec<f64> = (0..=12).map(|k| wide[..k].iter().sum::<f64>() / 90.0).collect();
    for (what, parts) in [("3 facets", even(3)), ("12 facets", even(12)), ("12 uneven", uneven)] {
        let r = report(&angle(&parts), &["angle"], &ShapeOptions::default())
            .total
            .inner_radius;
        let least = r.least.unwrap();
        near(&format!("V13 {what}"), least.value, RADIUS, 0.02);
        let off = (least.at[0] - 13.0).hypot(least.at[2] - 13.0);
        near(&format!("V13 {what}, place"), off, RADIUS, 1e-9);
        assert_eq!(r.sharp_edge_length, 0.0);
        assert_eq!(r.least_round, r.least);
    }
}

#[test]
fn v14_the_inner_radius_of_a_hollow() {
    let mut s = icosphere(50.0, 5);
    let mut inner = icosphere(40.0, 5);
    inner.points.iter_mut().for_each(|p| p[0] += 5.0);
    inner.flip_all();
    inner.set_tag(1);
    s.append(&inner);
    let r = report(&s, &["outer", "inner"], &ShapeOptions::default());
    near("V14 whole", r.total.inner_radius.least.unwrap().value, 40.0, 0.02);
    near("V14 hollow", r.regions[1].inner_radius.least.unwrap().value, 40.0, 0.02);
    assert_eq!(r.regions[0].inner_radius.least, None, "the outside has no inner radius");
}

#[test]
fn v15_a_sharp_inner_edge_is_zero_with_its_place() {
    let c = 13.0 - RADIUS * (0.25 * PI).cos();
    // the corners of the section at which the edges are sharp
    let cases: [(&str, TriSurface, &[[f64; 2]]); 3] = [
        ("sharp", sharp_angle(), &[[10.0, 10.0]]),
        ("two facets", angle(&even(2)), &[[c, c]]),
        ("chamfer", angle(&even(1)), &[[13.0, 10.0], [10.0, 13.0]]),
    ];
    for (what, s, corners) in cases {
        let r = report(&s, &["angle"], &ShapeOptions::default()).total.inner_radius;
        println!("V15 {what}: {r:?}");
        let least = r.least.unwrap();
        assert_eq!(least.value, 0.0);
        let near_corner = |c: &[f64; 2]| (least.at[0] - c[0]).hypot(least.at[2] - c[1]) <= 1e-9;
        assert!(corners.iter().any(near_corner), "{what}: {:?}", least.at);
        assert!((0.0..=40.0).contains(&least.at[1]));
        near(
            &format!("V15 {what}, length"),
            r.sharp_edge_length,
            40.0 * corners.len() as f64,
            1e-9,
        );
        match r.least_round {
            None => assert_ne!(what, "two facets"),
            Some(round) => assert!(what == "two facets" && round.value >= RADIUS, "{what}: {round:?}"),
        }
    }
}

/// The angle with a sharp inner corner.
fn sharp_angle() -> TriSurface {
    let c = [
        [0.0, 0.0],
        [40.0, 0.0],
        [40.0, 10.0],
        [10.0, 10.0],
        [10.0, 40.0],
        [0.0, 40.0],
    ];
    let n = c.len();
    let mut points: Vec<Vec3> = c.iter().map(|c| [c[0], 0.0, c[1]]).collect();
    points.extend(c.iter().map(|c| [c[0], 40.0, c[1]]));
    let mut s = TriSurface::new(points, Vec::new());
    for k in 1..n - 1 {
        s.tris.extend([[0, k, k + 1], [k + 1 + n, k + n, n]]);
    }
    for a in 0..n {
        let b = (a + 1) % n;
        s.tris.extend([[b, a, a + n], [b, a + n, b + n]]);
    }
    s.tags = vec![0; s.tris.len()];
    s
}

const TURN: usize = 180;
const RINGS: usize = 5;
const BORE: f64 = 20.0;
const SECOND: f64 = 0.05;
const THIRD: f64 = 0.03;

fn harmonics(a: f64) -> f64 {
    SECOND * (2.0 * a).cos() + THIRD * (3.0 * a).cos()
}

/// Peak to valley of [`harmonics`]. Its slope is 0 at sin a = 0 and where 12 T c^2 + 4 S c - 3 T = 0, c = cos a.
fn peak_to_valley() -> f64 {
    let (a, b, c) = (12.0 * THIRD, 4.0 * SECOND, -3.0 * THIRD);
    let root = (b * b - 4.0 * a * c).sqrt();
    let mut at = vec![0.0, PI];
    let flat = [(-b + root) / (2.0 * a), (-b - root) / (2.0 * a)];
    at.extend(flat.iter().filter(|c| c.abs() <= 1.0).map(|c| c.acos()));
    let v: Vec<f64> = at.into_iter().map(harmonics).collect();
    v.iter().copied().fold(f64::MIN, f64::max) - v.iter().copied().fold(f64::MAX, f64::min)
}

/// A round block of 35 and a height of 50 with the bore through it: region 0 the outside and the ends, 1 the bore.
fn bored() -> TriSurface {
    let mut points = Vec::new();
    let polar = |r: f64, a: f64, z: f64| [r * a.cos(), r * a.sin(), z];
    for n in 0..2 * RINGS {
        let (outside, k) = (n >= RINGS, n % RINGS);
        let z = 50.0 * k as f64 / (RINGS - 1) as f64;
        points.extend((0..TURN).map(|j| {
            let a = 2.0 * PI * j as f64 / TURN as f64;
            polar(if outside { 35.0 } else { BORE + harmonics(a) }, a, z)
        }));
    }
    let id = |wall: usize, ring: usize, j: usize| (wall * RINGS + ring) * TURN + j % TURN;
    let mut s = TriSurface::new(points, Vec::new());
    for j in 0..TURN {
        for k in 0..RINGS - 1 {
            let (a, b) = (id(0, k, j), id(0, k, j + 1));
            let (c, d) = (id(0, k + 1, j + 1), id(0, k + 1, j));
            s.tris.extend([[a, c, b], [a, d, c]]);
            s.tags.extend([1, 1]);
            let (a, b) = (id(1, k, j), id(1, k, j + 1));
            let (c, d) = (id(1, k + 1, j + 1), id(1, k + 1, j));
            s.tris.extend([[a, b, c], [a, c, d]]);
            s.tags.extend([0, 0]);
        }
        let top = RINGS - 1;
        let (a, b, c, d) = (id(0, 0, j), id(0, 0, j + 1), id(1, 0, j + 1), id(1, 0, j));
        s.tris.extend([[a, b, c], [a, c, d]]);
        let (a, b, c, d) = (id(0, top, j), id(0, top, j + 1), id(1, top, j + 1), id(1, top, j));
        s.tris.extend([[a, c, b], [a, d, c]]);
        s.tags.extend([0; 4]);
    }
    s
}

/// Turned about (1, 2, 3) by 40 degrees.
fn turned(p: Vec3) -> Vec3 {
    let k = scale([1.0, 2.0, 3.0], 1.0 / 14f64.sqrt());
    let (s, c) = 40f64.to_radians().sin_cos();
    add(add(scale(p, c), scale(cross(k, p), s)), scale(k, dot(k, p) * (1.0 - c)))
}

/// The checks of V16 on the bore about the axis through `at` along `axis`; the roundness of each section.
fn bore(what: &str, s: &TriSurface, at: Vec3, axis: Vec3) -> Vec<f64> {
    let opt = ShapeOptions {
        round: vec![1],
        ..Default::default()
    };
    let r = report(s, &["block", "bore"], &opt);
    let b = &r.round[0];
    assert_eq!((b.name.as_str(), b.sections.len()), ("bore", RINGS));
    let tilt = norm(cross(b.axis, axis)).asin().to_degrees();
    let way = sub(b.axis_at, at);
    let off = norm(sub(way, scale(axis, dot(way, axis))));
    println!("{what}: axis {tilt} degrees and {off} off, limits 0.01 and 0.01");
    assert!(tilt <= 0.01 && off <= 0.01);
    near(&format!("{what} diameter"), b.diameter, 2.0 * BORE, 0.01);
    for (k, q) in b.sections.iter().enumerate() {
        near(&format!("{what} section {k} diameter"), q.diameter, 2.0 * BORE, 0.01);
        near(
            &format!("{what} section {k} roundness"),
            q.roundness,
            peak_to_valley(),
            0.01,
        );
        assert_eq!(q.points, TURN);
        near(&format!("{what} section {k} gap"), q.largest_gap_deg, 2.0, 0.01);
        let high = sub(q.high_at, at);
        let far = norm(sub(high, scale(axis, dot(high, axis))));
        near(&format!("{what} section {k} high"), far, BORE + SECOND + THIRD, 1e-6);
    }
    near(&format!("{what} whole"), b.roundness, peak_to_valley(), 0.01);
    b.sections.iter().map(|q| q.roundness).collect()
}

#[test]
fn v16_v17_the_roundness_of_a_bore_and_of_the_bore_turned_and_moved() {
    let s = bored();
    let up = [0.0, 0.0, 1.0];
    let still = bore("V16", &s, [0.0; 3], up);
    let shift = [300.0, -200.0, 100.0];
    let mut t = s;
    t.points.iter_mut().for_each(|p| *p = add(turned(*p), shift));
    let axis = turned(up);
    let mut moved = bore("V17", &t, shift, axis);
    // the axis may point the other way, and the sections follow it
    moved.sort_by(f64::total_cmp);
    let mut still = still;
    still.sort_by(f64::total_cmp);
    for (a, b) in still.iter().zip(&moved) {
        near("V17 against V16", *b, *a, 0.01);
    }
}

#[test]
fn a_flat_region_and_a_wrong_number_of_sections_are_refused() {
    let names = ["block".to_string(), "bore".to_string()];
    let ask = |s: &TriSurface, sections: usize| {
        let opt = ShapeOptions {
            round: vec![1],
            sections,
            ..Default::default()
        };
        shape_report(s, &names, &opt).unwrap_err().to_string()
    };
    let mut flat = angle(&even(3));
    // the wall under the angle
    let under = |t: &[usize; 3]| t.iter().all(|&v| flat.points[v][2] == 0.0);
    flat.tags = flat.tris.iter().map(|t| u32::from(under(t))).collect();
    let e = ask(&flat, 5);
    println!("{e}");
    assert!(e.contains("region 'bore' is not a round one: it is flat"), "{e}");
    assert!(ask(&bored(), 0).contains("sections"));
}
