//! F-1571 (ADR 1675): the report of the shape of a closed surface against closed forms. V1 a shell of two spheres that do
//! not share a centre, V2 the gap of two spheres, V3 the draft of a frustum, V4 a thick plate beside a thin one, V5 area
//! and volume far from the origin, V6 the ball in the corner of two walls, V7 the least way through a drafted part, V8
//! the undercut of a channel, V9 the same numbers after a turn and a move, V10 a surface that is not closed.

use rcfd_core::vec3::{add, dot, norm, scale, sub, Vec3};
use rcfd_mesh::shape_report::{shape_report, ShapeOptions, ShapeReport};
use rcfd_mesh::surface::{cube, icosphere, TriSurface};
use std::f64::consts::PI;

const UP: Vec3 = [0.0, 0.0, 1.0];

fn report(s: &TriSurface, names: &[&str], opt: &ShapeOptions) -> ShapeReport {
    let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    shape_report(s, &names, opt).unwrap()
}

/// `|value / exact - 1|` is at most `limit`.
fn near(what: &str, value: f64, exact: f64, limit: f64) {
    println!("{what}: {value} against {exact}, limit {limit}");
    assert!((value / exact - 1.0).abs() <= limit, "{what}: {value} against {exact}");
}

/// A polygon of the x-z plane drawn along y from 0 to `depth`. The side of the edge from corner `k` has the tag that
/// `tag` gives; the ends have 0.
fn prism(corners: &[[f64; 2]], faces: &[[usize; 3]], depth: f64, tag: impl Fn(usize) -> u32) -> TriSurface {
    let n = corners.len();
    let mut points: Vec<Vec3> = corners.iter().map(|c| [c[0], 0.0, c[1]]).collect();
    points.extend(corners.iter().map(|c| [c[0], depth, c[1]]));
    let mut s = TriSurface::new(points, Vec::new());
    for &[a, b, c] in faces {
        s.tris.extend([[a, b, c], [c + n, b + n, a + n]]);
        s.tags.extend([0, 0]);
    }
    for a in 0..n {
        let b = (a + 1) % n;
        s.tris.extend([[b, a, a + n], [b, a + n, b + n]]);
        s.tags.extend([tag(a), tag(a)]);
    }
    if s.enclosed_volume() < 0.0 {
        s.flip_all();
    }
    s
}

/// The polygon seen from its corner `from`.
fn fan(n: usize, from: usize) -> Vec<[usize; 3]> {
    (1..n - 1).map(|k| [from, (from + k) % n, (from + k + 1) % n]).collect()
}

/// A plate of 10 beside one of 4, flat below, 60 long each and 40 deep; region 1 is its thin end.
fn stepped_plate() -> TriSurface {
    let c = [
        [0.0, 0.0],
        [120.0, 0.0],
        [120.0, 4.0],
        [60.0, 4.0],
        [60.0, 10.0],
        [0.0, 10.0],
    ];
    prism(&c, &fan(6, 3), 40.0, |k| u32::from(k == 1))
}

/// Outer 50 by 30, a slot of 8 from the right to 35 deep, 40 long.
fn channel() -> TriSurface {
    let c = [
        [0.0, 0.0],
        [50.0, 0.0],
        [50.0, 10.0],
        [15.0, 10.0],
        [15.0, 18.0],
        [50.0, 18.0],
        [50.0, 30.0],
        [0.0, 30.0],
    ];
    let faces = [[1, 2, 3], [0, 1, 3], [0, 3, 4], [0, 4, 7], [4, 5, 6], [4, 6, 7]];
    prism(&c, &faces, 40.0, |_| 0)
}

const SIDES: usize = 96;
const DRAFT: f64 = 1.5;
const FOOT: f64 = 20.0;
const HEIGHT: f64 = 50.0;

fn top_radius() -> f64 {
    FOOT - HEIGHT * DRAFT.to_radians().tan()
}

/// A frustum standing on its wide end: region 0 the ends, region 1 the side.
fn frustum() -> TriSurface {
    let ring = |r: f64, z: f64| {
        (0..SIDES).map(move |k| {
            let a = 2.0 * PI * k as f64 / SIDES as f64;
            [r * a.cos(), r * a.sin(), z]
        })
    };
    let mut points: Vec<Vec3> = ring(FOOT, 0.0).chain(ring(top_radius(), HEIGHT)).collect();
    points.extend([[0.0, 0.0, 0.0], [0.0, 0.0, HEIGHT]]);
    let mut s = TriSurface::new(points, Vec::new());
    let n = SIDES;
    for a in 0..n {
        let b = (a + 1) % n;
        s.tris.extend([
            [2 * n, b, a],
            [2 * n + 1, a + n, b + n],
            [a, b, b + n],
            [a, b + n, a + n],
        ]);
        s.tags.extend([0, 0, 1, 1]);
    }
    s
}

/// A sphere of 40 inside one of 50, its centre 5 further along x.
fn shell() -> TriSurface {
    let mut s = icosphere(50.0, 5);
    let mut inner = icosphere(40.0, 5);
    inner.points.iter_mut().for_each(|p| p[0] += 5.0);
    inner.flip_all();
    inner.set_tag(1);
    s.append(&inner);
    s
}

/// Turned about (1, 2, 3) by 40 degrees and moved.
fn turned(p: Vec3, shift: Vec3) -> Vec3 {
    let k = scale([1.0, 2.0, 3.0], 1.0 / 14f64.sqrt());
    let (s, c) = 40f64.to_radians().sin_cos();
    let across = rcfd_core::vec3::cross(k, p);
    let v = add(add(scale(p, c), scale(across, s)), scale(k, dot(k, p) * (1.0 - c)));
    add(v, shift)
}

#[test]
fn v1_a_shell_of_two_centres() {
    let r = report(&shell(), &["outer", "inner"], &ShapeOptions::default());
    let least = r.total.least_thickness.unwrap();
    let greatest = r.total.greatest_thickness.unwrap();
    near("V1 least", least.value, 5.0, 0.01);
    near("V1 greatest", greatest.value, 15.0, 0.01);
    for (what, p, side) in [("least", least.at, 1.0), ("greatest", greatest.at, -1.0)] {
        let off = p[1].hypot(p[2]);
        println!("V1 the place of the {what} is {p:?}, {off} from the line of centres, limit 6");
        assert!(off <= 6.0 && p[0] * side > 0.0, "{what} at {p:?}");
    }
    assert!(r.notes.is_empty(), "{:?}", r.notes);
    // each sphere is closed by itself; the inner one is a hole
    assert!(r.regions[0].volume.unwrap() > 0.0 && r.regions[1].volume.unwrap() < 0.0);
}

#[test]
fn v2_the_gap_of_two_spheres() {
    let mut s = icosphere(10.0, 5);
    let mut other = icosphere(6.0, 5);
    let along = scale([2.0, -1.0, 2.0], 6.0);
    other.points.iter_mut().for_each(|p| *p = add(*p, along));
    other.set_tag(1);
    s.append(&other);
    let opt = ShapeOptions {
        between: vec![(0, 1)],
        ..Default::default()
    };
    let r = report(&s, &["a", "b"], &opt);
    let gap = &r.between[0];
    near("V2 gap", gap.distance, 2.0, 0.01);
    near("V2 places", norm(sub(gap.at_a, gap.at_b)), gap.distance, 1e-12);
    assert_eq!((gap.a.as_str(), gap.b.as_str()), ("a", "b"));
}

#[test]
fn v3_the_draft_of_a_frustum() {
    let opt = ShapeOptions {
        pull: Some([0.0, 0.0, 7.0]),
        ..Default::default()
    };
    let r = report(&frustum(), &["ends", "side"], &opt);
    let (ends, side) = (r.regions[0].draft.unwrap(), r.regions[1].draft.unwrap());
    let least = side.least_deg.unwrap();
    println!("V3 draft {least} against {DRAFT}, limit 0.01");
    assert!((least - DRAFT).abs() <= 0.01);
    assert!((ends.least_deg.unwrap() - 90.0).abs() <= 0.01);
    assert_eq!(r.total.draft.unwrap().undercut_area, 0.0);
    // the foot faces away from the direction, the rest does not
    near(
        "V3 one way",
        r.total.draft.unwrap().one_way_undercut_area,
        0.5 * SIDES as f64 * FOOT * FOOT * (2.0 * PI / SIDES as f64).sin(),
        0.01,
    );
}

#[test]
fn v4_a_thick_plate_beside_a_thin_one() {
    let opt = ShapeOptions {
        within: Some(20.0),
        ..Default::default()
    };
    let r = report(&stepped_plate(), &["plate", "thin end"], &opt);
    let ratio = r.total.ratio.unwrap();
    near("V4 least", r.total.least_thickness.unwrap().value, 4.0, 0.01);
    near("V4 greatest", r.total.greatest_thickness.unwrap().value, 10.0, 0.01);
    near("V4 ratio", ratio.value, 2.5, 0.01);
    let apart = norm(sub(ratio.thick.at, ratio.thin.at));
    assert!(apart <= 20.0, "the two places are {apart} apart");
    // negative control: straight through from the end is the length of the plate, the ball there is not
    let end = &r.regions[1];
    near("V4 way at the end", end.least_thickness.unwrap().value, 120.0, 1e-9);
    near("V4 ball at the end", end.greatest_thickness.unwrap().value, 4.0, 0.01);
}

#[test]
fn v5_area_and_volume_far_from_the_origin() {
    let s = shell();
    let (area, volume) = (s.area(), s.enclosed_volume());
    let mut far = s.clone();
    far.points.iter_mut().for_each(|p| *p = add(*p, [1000.0; 3]));
    let opt = ShapeOptions {
        spacing: Some(20.0),
        ..Default::default()
    };
    let r = report(&far, &["outer", "inner"], &opt);
    near("V5 area", r.total.area, area, 1e-9);
    near("V5 volume", r.total.volume.unwrap(), volume, 1e-9);
    let parts: f64 = r.regions.iter().map(|e| e.volume.unwrap()).sum();
    near("V5 volume of the regions", parts, volume, 1e-9);
}

#[test]
fn v6_the_ball_where_two_walls_meet() {
    let c = [
        [0.0, 0.0],
        [40.0, 0.0],
        [40.0, 10.0],
        [10.0, 10.0],
        [10.0, 40.0],
        [0.0, 40.0],
    ];
    let r = report(
        &prism(&c, &fan(6, 3), 40.0, |_| 0),
        &["angle"],
        &ShapeOptions::default(),
    );
    let root = 2f64.sqrt();
    near(
        "V6 greatest",
        r.total.greatest_thickness.unwrap().value,
        20.0 * root / (1.0 + root),
        0.01,
    );
    near("V6 least", r.total.least_thickness.unwrap().value, 10.0, 0.01);
}

#[test]
fn v7_the_least_way_through_a_drafted_part() {
    let d = DRAFT.to_radians();
    let across = 2.0 * top_radius() * (PI / SIDES as f64).cos();
    let exact = across * d.cos() / (2.0 * d).cos();
    let r = report(&frustum(), &["ends", "side"], &ShapeOptions::default());
    near("V7 least", r.total.least_thickness.unwrap().value, exact, 0.01);
    // negative control: with every wall taken as opposite, the way through the foot counts
    let any = ShapeOptions {
        opposite_deg: 180.0,
        ..Default::default()
    };
    let without = report(&frustum(), &["ends", "side"], &any);
    let least = without.total.least_thickness.unwrap().value;
    println!("V7 without the rule {least}, below 1");
    assert!(least < 1.0);
}

#[test]
fn v8_the_undercut_of_a_channel() {
    let opt = ShapeOptions {
        pull: Some(UP),
        ..Default::default()
    };
    let d = report(&channel(), &["channel"], &opt).total.draft.unwrap();
    // the two faces of the slot and its back
    let slot = 2.0 * 35.0 * 40.0 + 8.0 * 40.0;
    near("V8 undercut", d.undercut_area, slot, 0.01);
    near("V8 one way", d.one_way_undercut_area, slot + 50.0 * 40.0, 0.01);
    let p = d.undercut_at.unwrap();
    assert!(p[0] >= 15.0 && (10.0..=18.0).contains(&p[2]), "{p:?} is in the slot");
}

#[test]
fn v9_the_same_after_a_turn_and_a_move() {
    let shift = [300.0, -200.0, 100.0];
    for (what, s) in [("plate", stepped_plate()), ("channel", channel())] {
        let opt = |pull: Vec3| ShapeOptions {
            within: Some(20.0),
            pull: Some(pull),
            ..Default::default()
        };
        let names = ["body", "end"];
        let a = report(&s, &names, &opt(UP)).total;
        let mut t = s.clone();
        t.points.iter_mut().for_each(|p| *p = turned(*p, shift));
        let b = report(&t, &names, &opt(turned(UP, [0.0; 3]))).total;
        let limit = 0.01;
        let least = |e: &rcfd_mesh::shape_report::ShapeEntry| e.least_thickness.unwrap().value;
        near(&format!("V9 {what} least"), least(&b), least(&a), limit);
        near(
            &format!("V9 {what} greatest"),
            b.greatest_thickness.unwrap().value,
            a.greatest_thickness.unwrap().value,
            limit,
        );
        near(
            &format!("V9 {what} ratio"),
            b.ratio.unwrap().value,
            a.ratio.unwrap().value,
            limit,
        );
        let (da, db) = (a.draft.unwrap(), b.draft.unwrap());
        assert!((da.least_deg.unwrap() - db.least_deg.unwrap()).abs() <= 0.01);
        println!("V9 {what} undercut {} and {}", da.undercut_area, db.undercut_area);
        assert!((da.undercut_area - db.undercut_area).abs() <= limit * a.area);
    }
}

#[test]
fn v10_a_surface_that_is_not_closed_is_refused_with_the_place() {
    let whole = cube(10.0, 2);
    let corners = whole.tri_points(7);
    let mut open = whole.clone();
    open.tris.remove(7);
    open.tags.remove(7);
    let mut wrong = whole.clone();
    wrong.tris[7].swap(0, 1);
    for (what, s) in [("missing", open), ("turned", wrong)] {
        let e = shape_report(&s, &["cube".to_string()], &ShapeOptions::default())
            .unwrap_err()
            .to_string();
        println!("V10 {what}: {e}");
        assert!(e.contains("3 edges") && e.contains("region 'cube'"), "{e}");
        let place = |p: Vec3| format!("from ({}, {}, {})", p[0], p[1], p[2]);
        assert!(corners.iter().any(|&p| e.contains(&place(p))), "{e}");
    }
    let mut inside_out = whole;
    inside_out.flip_all();
    let r = report(&inside_out, &["cube"], &ShapeOptions::default());
    near("V10 inside out", r.total.volume.unwrap(), 1000.0, 1e-9);
    assert_eq!(r.notes.len(), 1, "{:?}", r.notes);
}
