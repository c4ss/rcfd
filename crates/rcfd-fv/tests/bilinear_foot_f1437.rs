//! ADR 1569 (F-1437): the bilinear projection finds the foot inside a quadrilateral that is small against its coordinates,
//! in every order of the corners. The checks F1 (the blade of the default rotor head, ADR 1564), F2 (small rectangles far
//! from the origin), F3 (points beside a patch still go to its edge) and F4 (points just inside it) of the registration.

use rcfd_core::vec3::{add, cross, norm, scale, sub, unit, Vec3};
use rcfd_fv::cosim::{interface_rows, MapMethod, MapSettings, Unmapped};
use rcfd_mesh::rotor_head::{build, HeadSpec};

const EPS: f64 = f64::EPSILON;

/// The plain rows of the bilinear map: every point is mapped, without the offset correction.
fn settings() -> MapSettings {
    MapSettings {
        method: MapMethod::BilinearProjection { correct_offset: false },
        max_distance: 0.0,
        unmapped: Unmapped::Nearest,
    }
}

/// Order `o` of the corners: from each of the four, in both directions.
fn order(o: usize) -> [usize; 4] {
    std::array::from_fn(|k| if o < 4 { (o + k) % 4 } else { (o + 4 - k) % 4 })
}

/// A measured value against its limit; the largest share of the limit and where it was.
struct Row(&'static str, f64, String, usize);

impl Row {
    fn new(id: &'static str) -> Row {
        Row(id, 0.0, String::new(), 0)
    }
    fn at_most(&mut self, value: f64, limit: f64, place: impl Fn() -> String) {
        let share = value / limit;
        if share.is_nan() || share > 1.0 {
            self.3 += 1;
        }
        if share.is_nan() || share > self.1 {
            self.1 = share;
            self.2 = format!("{value:e} of {limit:e} at {}", place());
        }
    }
    fn end(self) -> bool {
        let ok = self.3 == 0;
        println!(
            "{}: largest share of the limit {:.3e} ({}), {} over it: {}",
            self.0,
            self.1,
            self.2,
            self.3,
            if ok { "met" } else { "MISSED" }
        );
        ok
    }
}

#[test]
fn f1_the_centres_of_the_blade_faces_are_mapped_inside_their_faces() {
    let (m, _) = build(&HeadSpec::default()).unwrap();
    let patch = m.patches().iter().find(|p| p.name == "blade").unwrap();
    let faces: Vec<&[usize]> = patch.faces().map(|f| m.face_points(f)).collect();
    assert_eq!(faces.len(), 768);
    let centres: Vec<Vec3> = faces
        .iter()
        .map(|f| std::array::from_fn(|k| f.iter().map(|&i| m.points()[i][k]).sum::<f64>() / 4.0))
        .collect();
    let (mut far, mut weight) = (Row::new("F1 distance"), Row::new("F1 weights"));
    for o in 0..8 {
        let elements: Vec<Vec<usize>> = faces.iter().map(|f| order(o).map(|k| f[k]).to_vec()).collect();
        let (rows, report) = interface_rows(m.points(), &elements, &centres, &settings()).unwrap();
        let off = report.distances.iter().filter(|d| **d > 1e-9).count();
        println!("F1: order {o}: {off} of 768 centres farther than 1e-9 m");
        for (p, row) in rows.iter().enumerate() {
            let place = || format!("order {o}, face {p}");
            far.at_most(report.distances[p], 1e-12, place);
            for &i in faces[p] {
                let w = row.iter().find(|r| r.0 == i).map_or(0.0, |r| r.1);
                weight.at_most((w - 0.25).abs(), 1e-11, place);
            }
        }
    }
    assert!(far.end() & weight.end(), "a row is missed");
}

/// Numbers in `[0, 1)` from a linear congruence.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn direction(&mut self) -> Vec3 {
        unit(std::array::from_fn(|_| self.next() - 0.5))
    }
}

/// A quadrilateral of shorter side 1 near `far` times a random direction, its corners rounded as a mesh file has them.
struct Quad {
    exact: [Vec3; 4],
    /// The place of corner 0; the corners of `exact` are relative to it.
    origin: Vec3,
    sides: [f64; 2],
    axes: [Vec3; 3],
}

impl Quad {
    fn new(rng: &mut Lcg, far: f64, long: f64, raised: f64) -> Quad {
        let e1 = rng.direction();
        let n = unit(cross(e1, rng.direction()));
        let e2 = cross(n, e1);
        let (a, b) = (scale(e1, long), e2);
        Quad {
            exact: [[0.0; 3], a, add(add(a, b), scale(n, raised)), b],
            origin: scale(rng.direction(), far),
            sides: [long, 1.0],
            axes: [e1, e2, n],
        }
    }

    fn shape(s: f64, t: f64) -> [f64; 4] {
        [(1.0 - s) * (1.0 - t), s * (1.0 - t), s * t, (1.0 - s) * t]
    }

    /// The point `(s, t)` of the patch, lifted along its normal.
    fn at(&self, s: f64, t: f64, lift: f64) -> Vec3 {
        let c = &self.exact;
        let n = Quad::shape(s, t);
        let p = (0..4).fold([0.0; 3], |a, k| add(a, scale(c[k], n[k])));
        let xs = add(scale(sub(c[1], c[0]), 1.0 - t), scale(sub(c[2], c[3]), t));
        let xt = add(scale(sub(c[3], c[0]), 1.0 - s), scale(sub(c[2], c[1]), s));
        add(p, scale(unit(cross(xs, xt)), lift))
    }

    /// The weights by corner and the distance of the point `p` (relative to corner 0) in corner order `o`, and the largest
    /// coordinate.
    fn map(&self, p: Vec3, o: usize) -> ([f64; 4], f64, f64) {
        let nodes: Vec<Vec3> = self.exact.iter().map(|c| add(self.origin, *c)).collect();
        let x = add(self.origin, p);
        let largest = nodes.iter().chain([&x]).flatten().fold(0.0, |a: f64, v| a.max(v.abs()));
        let (rows, report) = interface_rows(&nodes, &[order(o).to_vec()], &[x], &settings()).unwrap();
        let mut w = [0.0; 4];
        for &(i, v) in &rows[0] {
            w[i] = v;
        }
        (w, report.distances[0], largest)
    }
}

const FAR: [f64; 5] = [1.0, 1e2, 1e4, 1e6, 1e9];

#[test]
fn f2_a_foot_inside_a_small_patch_far_from_the_origin_is_found() {
    let mut rng = Lcg(1437);
    let (mut far, mut weight) = (Row::new("F2 distance"), Row::new("F2 weights"));
    for place in FAR {
        for (long, raised) in [(1.0, 0.0), (4.0, 0.0), (1.0, 0.1), (4.0, 0.1)] {
            let q = Quad::new(&mut rng, place, long, raised);
            for i in 0..25 {
                let (s, t) = ([0.1, 0.3, 0.5, 0.7, 0.9][i % 5], [0.1, 0.3, 0.5, 0.7, 0.9][i / 5]);
                for lift in [0.0, 0.05] {
                    for o in 0..8 {
                        let (w, d, largest) = q.map(q.at(s, t, lift), o);
                        let text = || {
                            format!("M/h {place:e}, side {long}, raised {raised}, ({s}, {t}), lift {lift}, order {o}")
                        };
                        far.at_most((d - lift).abs(), 32.0 * EPS * largest, text);
                        let n = Quad::shape(s, t);
                        let e = (0..4).map(|k| (w[k] - n[k]).abs()).fold(0.0, f64::max);
                        weight.at_most(e, 64.0 * EPS * largest, text);
                    }
                }
            }
        }
    }
    assert!(far.end() & weight.end(), "a row is missed");
}

#[test]
fn f3_f4_a_point_beside_the_patch_goes_to_its_edge_and_one_inside_does_not() {
    let mut rng = Lcg(1569);
    let (mut edge, mut far, mut inside) = (
        Row::new("F3 far corners"),
        Row::new("F3 distance"),
        Row::new("F4 weights"),
    );
    for place in FAR {
        for long in [1.0, 4.0] {
            let q = Quad::new(&mut rng, place, long, 0.0);
            for side in 0..4 {
                // the side runs from corner `side` to the next; the two others are far from it
                let (a, b) = (side, (side + 1) % 4);
                let across = q.sides[(side + 1) % 2];
                let outward = scale(q.axes[(side + 1) % 2], if side == 0 || side == 3 { -1.0 } else { 1.0 });
                let on = add(scale(q.exact[a], 0.7), scale(q.exact[b], 0.3));
                for gap in [0.5, 1e-3, 64.0 * EPS * norm(q.origin).max(1.0)] {
                    for o in 0..8 {
                        let text = || format!("M/h {place:e}, long side {long}, side {side}, gap {gap:e}, order {o}");
                        let (w, d, largest) = q.map(add(on, scale(outward, gap)), o);
                        let sum = w[(side + 2) % 4].abs() + w[(side + 3) % 4].abs();
                        edge.at_most(sum, f64::MIN_POSITIVE, text);
                        far.at_most((d - gap).abs(), 32.0 * EPS * largest, text);
                        let (w, _, largest) = q.map(add(on, scale(outward, -gap)), o);
                        let sum = w[(side + 2) % 4] + w[(side + 3) % 4];
                        inside.at_most((sum - gap / across).abs(), 64.0 * EPS * largest, text);
                    }
                }
            }
        }
    }
    assert!(edge.end() & far.end() & inside.end(), "a row is missed");
}
