//! The shape of a closed surface in numbers (F-1571, ADR 1675): least and greatest wall thickness, their ratio within a
//! distance, the least distance of two regions, draft and undercut against a direction, inner radius, area and volume, for
//! the whole and for each region, with the place of each extreme; and the roundness of a round region.
//!
//! Lengths go in and come out in the unit of the surface; nothing here knows which one it is. The definitions are those
//! of ADR 1675:
//! * the **least thickness** is the way from a surface point along the inward normal to an opposite wall (D4);
//! * the **greatest thickness** is the diameter of the largest ball inside that touches at a surface point (D5);
//! * a point is **undercut** when the half of the mould that makes it cannot leave along the direction (D8);
//! * **inner radius** (D11) and **roundness** (D12) are in [`crate::shape_round`].

use crate::box_tree::BoxTree;
use crate::shape_round::{inner_radii, round_region, InnerRadius, RoundRegion, MIN_SECTION_POINTS};
use crate::surface::{edge_groups, TriSurface};
use crate::surface_remesh::closest_on_triangle;
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, unit, Vec3};
use rcfd_core::{Error, Result};
use serde::Serialize;

/// The most surface points of one report.
pub const MAX_POINTS: usize = 5_000_000;
/// The default spacing is the diagonal of the bounding box divided by this.
pub const SPACINGS_IN_DIAGONAL: f64 = 150.0;
/// The most sections of a round region.
pub const MAX_SECTIONS: usize = 50;
/// A wall is opposite when its outward normal is within this angle of the way to it, degrees.
pub const OPPOSITE_DEG: f64 = 45.0;
/// A wall nearer than this to the direction counts as along it, degrees.
pub const ALONG_DEG: f64 = 1e-3;

/// A facet that cuts a ball counts as part of the same round face within this angle, degrees.
const SAME_FACE_DEG: f64 = 30.0;
/// The number of balls of an entry whose centre is moved uphill.
const MOVED_BALLS: usize = 32;
/// A moved ball stays within this part of its radius of its point.
const TOUCH: f64 = 0.02;

/// What to measure.
#[derive(Debug, Clone)]
pub struct ShapeOptions {
    /// Longest edge of the pieces that the points stand for; `None`: 1/150 of the diagonal of the bounding box.
    pub spacing: Option<f64>,
    /// Give the ratio of thicknesses whose points are at most this far apart.
    pub within: Option<f64>,
    /// Give draft and undercut against this direction (any length but zero).
    pub pull: Option<Vec3>,
    /// Give the least distance of these pairs of region tags.
    pub between: Vec<(u32, u32)>,
    /// Give axis, size and roundness of these region tags.
    pub round: Vec<u32>,
    /// The number of bands of height for them, 1 to [`MAX_SECTIONS`].
    pub sections: usize,
    /// See [`OPPOSITE_DEG`].
    pub opposite_deg: f64,
}

impl Default for ShapeOptions {
    fn default() -> Self {
        ShapeOptions {
            spacing: None,
            within: None,
            pull: None,
            between: Vec::new(),
            round: Vec::new(),
            sections: 5,
            opposite_deg: OPPOSITE_DEG,
        }
    }
}

/// A length, with the surface point it was found at and the point it leads to.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Way {
    /// The length.
    pub value: f64,
    /// The surface point.
    pub at: Vec3,
    /// The point on the opposite wall.
    pub to: Vec3,
}

/// The diameter of a ball inside the part, with the surface point it touches and its centre.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Ball {
    /// The diameter.
    pub value: f64,
    /// The surface point.
    pub at: Vec3,
    /// The centre.
    pub centre: Vec3,
}

/// A thick place beside a thin one.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Ratio {
    /// `thick / thin`.
    pub value: f64,
    /// The thick place.
    pub thick: Ball,
    /// The thin place.
    pub thin: Way,
}

/// Draft and undercut against the direction.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Draft {
    /// Least angle between the direction and the walls that are not undercut, degrees; `None` if all are.
    pub least_deg: Option<f64>,
    /// Where it is.
    pub least_at: Option<Vec3>,
    /// The area that neither half of a mould parted along the direction can leave.
    pub undercut_area: f64,
    /// A point of that area.
    pub undercut_at: Option<Vec3>,
    /// The area that a single tool leaving along the direction cannot leave: it faces away or is blocked.
    pub one_way_undercut_area: f64,
}

/// The numbers of the whole surface or of one region.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ShapeEntry {
    /// The region; `None` for the whole.
    pub name: Option<String>,
    /// Triangles.
    pub triangles: usize,
    /// Area.
    pub area: f64,
    /// Enclosed volume; `None` for a region that is not closed by itself.
    pub volume: Option<f64>,
    /// Lowest corner of the bounding box.
    pub low: Vec3,
    /// Highest corner of the bounding box.
    pub high: Vec3,
    /// Least thickness; `None` where no point has an opposite wall.
    pub least_thickness: Option<Way>,
    /// Greatest thickness.
    pub greatest_thickness: Option<Ball>,
    /// The area of the points without an opposite wall.
    pub area_without_opposite_wall: f64,
    /// The largest ratio, if a distance was given.
    pub ratio: Option<Ratio>,
    /// The inner radii.
    pub inner_radius: InnerRadius,
    /// Draft and undercut, if a direction was given.
    pub draft: Option<Draft>,
}

/// The least distance of two regions.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Between {
    /// The first region.
    pub a: String,
    /// The second region.
    pub b: String,
    /// The distance; zero where they touch or cross.
    pub distance: f64,
    /// The nearest point of the first.
    pub at_a: Vec3,
    /// The nearest point of the second.
    pub at_b: Vec3,
}

/// The report.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ShapeReport {
    /// The spacing that was used.
    pub spacing: f64,
    /// The number of surface points.
    pub points: usize,
    /// The whole surface.
    pub total: ShapeEntry,
    /// Each region, in the order of the names.
    pub regions: Vec<ShapeEntry>,
    /// The distances asked for.
    pub between: Vec<Between>,
    /// The round regions asked for.
    pub round: Vec<RoundRegion>,
    /// What the reader has to know.
    pub notes: Vec<String>,
}

/// Edges that are not walked as often in one direction as in the other, in the order of their points.
fn open_edges(tris: &[[usize; 3]]) -> Vec<((usize, usize), usize)> {
    let balance = |uses: &[(usize, bool)]| uses.iter().map(|u| if u.1 { 1i64 } else { -1 }).sum::<i64>();
    edge_groups(tris)
        .into_iter()
        .filter(|(_, uses)| balance(uses) != 0)
        .map(|(e, uses)| (e, uses[0].0))
        .collect()
}

/// Refuses a surface that is not closed, with the place (ADR 1675 D2).
pub fn check_closed(s: &TriSurface, names: &[String]) -> Result<()> {
    let open = open_edges(&s.tris);
    let Some(&((a, b), t)) = open.first() else {
        return Ok(());
    };
    let name = names.get(s.tags[t] as usize).map_or("", String::as_str);
    let (p, q) = (s.points[a], s.points[b]);
    Err(Error::Mesh(format!(
        "the surface is not closed: {} edges have no matching neighbour; the first is from ({}, {}, {}) to ({}, {}, {}) in region '{name}' (a triangle is missing or turned round there, or its points differ slightly from its neighbour's: then join them with a weld length)",
        open.len(), p[0], p[1], p[2], q[0], q[1], q[2]
    )))
}

/// Volume about a point near the surface, so that a part far from the origin loses no digits.
fn volume(s: &TriSurface, tris: &[usize], about: Vec3) -> f64 {
    tris.iter()
        .map(|&i| {
            let [a, b, c] = s.tri_points(i).map(|p| sub(p, about));
            dot(a, cross(b, c)) / 6.0
        })
        .sum()
}

/// The `t > t_min` at which the ray `o + t d` meets a triangle.
pub(crate) fn ray_triangle(o: Vec3, d: Vec3, [a, b, c]: [Vec3; 3], t_min: f64) -> Option<f64> {
    let (e1, e2) = (sub(b, a), sub(c, a));
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det.abs() <= 1e-12 * norm(e1) * norm(e2) * norm(d) {
        return None;
    }
    let s = sub(o, a);
    let u = dot(s, p) / det;
    let q = cross(s, e1);
    let v = dot(d, q) / det;
    // a ray through an edge must not slip between two triangles
    if u < -1e-9 || v < -1e-9 || u + v > 1.0 + 1e-9 {
        return None;
    }
    let t = dot(e2, q) / det;
    (t > t_min).then_some(t)
}

/// The nearest points of two segments.
fn segment_segment([p1, q1]: [Vec3; 2], [p2, q2]: [Vec3; 2]) -> (Vec3, Vec3) {
    let (d1, d2, r) = (sub(q1, p1), sub(q2, p2), sub(p1, p2));
    let (a, e, f) = (dot(d1, d1), dot(d2, d2), dot(d2, r));
    let (b, c) = (dot(d1, d2), dot(d1, r));
    let part = |x: f64, y: f64| if y > 0.0 { (x / y).clamp(0.0, 1.0) } else { 0.0 };
    let mut s = part(b * f - c * e, a * e - b * b);
    let mut t = if e > 0.0 { (b * s + f) / e } else { 0.0 };
    if !(0.0..=1.0).contains(&t) {
        t = t.clamp(0.0, 1.0);
        s = part(b * t - c, a);
    }
    (add(p1, scale(d1, s)), add(p2, scale(d2, t)))
}

/// Squared distance and nearest points of two triangles.
fn triangle_triangle(a: [Vec3; 3], b: [Vec3; 3]) -> (f64, (Vec3, Vec3)) {
    let mut best = (f64::INFINITY, (a[0], b[0]));
    let mut take = |p: Vec3, q: Vec3| {
        let d = sub(p, q);
        if dot(d, d) < best.0 {
            best = (dot(d, d), (p, q));
        }
    };
    for i in 0..3 {
        take(a[i], closest_on_triangle(a[i], b[0], b[1], b[2]).0);
        take(closest_on_triangle(b[i], a[0], a[1], a[2]).0, b[i]);
        let ea = [a[i], a[(i + 1) % 3]];
        for j in 0..3 {
            let (p, q) = segment_segment(ea, [b[j], b[(j + 1) % 3]]);
            take(p, q);
        }
        let eb = [b[i], b[(i + 1) % 3]];
        for (e, t) in [(ea, b), (eb, a)] {
            let d = sub(e[1], e[0]);
            if let Some(x) = ray_triangle(e[0], d, t, -1e-12).filter(|x| *x <= 1.0) {
                let p = add(e[0], scale(d, x));
                take(p, p);
            }
        }
    }
    best
}

/// A surface point: the centroid of a piece of a triangle, with the area of the piece.
struct Point {
    at: Vec3,
    triangle: usize,
    area: f64,
}

/// Halves triangles across the longest edge until no edge is longer than `spacing` (ADR 1675 D3).
fn surface_points(s: &TriSurface, solid: &[usize], spacing: f64) -> Result<Vec<Point>> {
    let third = |t: [Vec3; 3]| scale(add(t[0], add(t[1], t[2])), 1.0 / 3.0);
    let mut out = Vec::new();
    let mut stack = Vec::new();
    for &i in solid {
        let whole = s.tri_points(i);
        stack.push((whole, norm(s.tri_area_vector(i))));
        let mut pieces = 0;
        while let Some((t, area)) = stack.pop() {
            let edge = |k: usize| norm(sub(t[(k + 1) % 3], t[k]));
            let k = (0..3).max_by(|&a, &b| edge(a).total_cmp(&edge(b))).unwrap_or(0);
            if edge(k) > spacing {
                let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
                let m = scale(add(a, b), 0.5);
                stack.extend([([a, m, c], 0.5 * area), ([m, b, c], 0.5 * area)]);
                continue;
            }
            pieces += 1;
            out.push(Point {
                at: third(t),
                triangle: i,
                area,
            });
            if out.len() + stack.len() > MAX_POINTS {
                let area: f64 = solid.iter().map(|&i| norm(s.tri_area_vector(i))).sum();
                return Err(Error::Mesh(format!(
                    "a spacing of {spacing} needs more than {MAX_POINTS} surface points; take one of {:.3e} or more",
                    (8.0 * area / MAX_POINTS as f64).sqrt().max(2.0 * spacing)
                )));
            }
        }
        if pieces > 1 {
            let c = third(whole);
            out.extend(whole.map(|p| Point {
                at: add(p, scale(sub(c, p), 1e-3)),
                triangle: i,
                area: 0.0,
            }));
        }
    }
    Ok(out)
}

/// What was measured at one surface point.
#[derive(Clone, Copy, Default)]
struct Measured {
    /// Length of the way inside to the first triangle, whatever it is.
    reach: f64,
    /// The way ends at an opposite wall.
    opposite: bool,
    /// Radius of the ball touching here.
    radius: f64,
    /// A facet of the same round face cut the ball.
    cut_by_neighbour: bool,
    undercut: bool,
    one_way_undercut: bool,
}

struct Part<'a> {
    s: &'a TriSurface,
    normals: Vec<Vec3>,
    tree: BoxTree,
    size: f64,
}

fn tri_tree(s: &TriSurface, tris: Vec<usize>, pad: f64) -> BoxTree {
    BoxTree::new(tris, |i| {
        let t = s.tri_points(i);
        let end = |f: fn(f64, f64) -> f64, by: f64| std::array::from_fn(|k| f(f(t[0][k], t[1][k]), t[2][k]) + by);
        (end(f64::min, -pad), end(f64::max, pad))
    })
}

impl Part<'_> {
    /// Whether the way from `o` along `d` meets the part, but for one triangle.
    fn meets(&self, o: Vec3, d: Vec3, but: usize) -> bool {
        let hit = |i: usize| ray_triangle(o, d, self.s.tri_points(i), 1e-9 * self.size);
        let hit = |i: usize| if i == but { None } else { hit(i) };
        self.tree.first_hit(o, d, hit).is_some()
    }

    /// The nearest surface point to `p`, if it is nearer than `limit`.
    fn nearest(&self, p: Vec3, limit: f64) -> Option<(f64, usize, Vec3)> {
        self.tree.nearest(p, limit * limit, |i| {
            let [a, b, c] = self.s.tri_points(i);
            let q = closest_on_triangle(p, a, b, c).0;
            let d = sub(p, q);
            (dot(d, d), q)
        })
    }

    /// The largest ball inside that touches at `p`, its centre on the inward normal (ADR 1675 D5): its radius, and whether
    /// a facet of the same round face cut it.
    fn ball(&self, p: Vec3, n: Vec3, reach: f64) -> (f64, bool) {
        let mut r = 0.5 * reach;
        let mut cut = false;
        for _ in 0..100 {
            let centre = sub(p, scale(n, r));
            let Some((_, i, q)) = self.nearest(centre, r * (1.0 - 1e-9)) else {
                break;
            };
            let v = sub(q, p);
            let deep = -dot(v, n);
            let next = if deep > 0.0 { dot(v, v) / (2.0 * deep) } else { r };
            if next >= r {
                break;
            }
            r = next;
            cut = dot(self.normals[i], n) > SAME_FACE_DEG.to_radians().cos();
        }
        (r, cut)
    }

    /// Moves the centre of a ball uphill in the distance to the surface while it still touches near `p`.
    fn grown(&self, p: Vec3, triangle: usize, radius: f64) -> Ball {
        let n = self.normals[triangle];
        let [a, b, _] = self.s.tri_points(triangle);
        let t1 = unit(sub(b, a));
        let t2 = cross(n, t1);
        let (mut centre, mut r) = (sub(p, scale(n, radius)), radius);
        let mut step = 0.1 * radius;
        for _ in 0..200 {
            if step < 1e-4 * radius {
                break;
            }
            let mut best = (r * (1.0 + 1e-9), None);
            for code in 0..27 {
                let w = [code % 3 - 1, code / 3 % 3 - 1, code / 9 - 1].map(f64::from);
                let long = norm(w);
                if long == 0.0 {
                    continue;
                }
                let way = add(scale(n, w[0]), add(scale(t1, w[1]), scale(t2, w[2])));
                let c = add(centre, scale(way, step / long));
                let Some((d2, _, _)) = self.nearest(c, r + 2.0 * step) else {
                    continue;
                };
                let d = d2.sqrt();
                if d > best.0 && norm(sub(c, p)) <= (1.0 + TOUCH) * d {
                    best = (d, Some(c));
                }
            }
            match best {
                (d, Some(c)) => (r, centre) = (d, c),
                _ => step *= 0.5,
            }
        }
        Ball {
            value: 2.0 * r,
            at: p,
            centre,
        }
    }

    fn measure(&self, p: &Point, opt: &ShapeOptions, pull: Option<Vec3>) -> (Measured, bool) {
        let n = self.normals[p.triangle];
        let mut m = Measured::default();
        let mut wrong_side = false;
        // the first wall that the way leaves through; one it enters before that belongs to another part. Where two parts
        // share a face, both are met at the same place, and the one that is left counts.
        let mut entered = f64::INFINITY;
        let (o, d) = (p.at, scale(n, -1.0));
        let hit = self.tree.first_hit(o, d, |i| {
            let t = ray_triangle(o, d, self.s.tri_points(i), 1e-9 * self.size)?;
            if dot(self.normals[i], d) < 0.0 {
                entered = entered.min(t);
                return None;
            }
            (i != p.triangle).then_some(t)
        });
        if let Some((t, i)) = hit {
            wrong_side = entered < t - 1e-6 * self.size;
            if !wrong_side {
                m.reach = t;
                m.opposite = dot(self.normals[i], d) >= opt.opposite_deg.to_radians().cos();
                (m.radius, m.cut_by_neighbour) = self.ball(p.at, n, t);
            }
        }
        if let Some(d) = pull {
            let o = add(p.at, scale(n, 1e-7 * self.size));
            let blocked = |way: f64| self.meets(o, scale(d, way), p.triangle);
            let up = dot(n, d);
            let along = up.abs() < ALONG_DEG.to_radians().sin();
            let forward = (along || up > 0.0) && blocked(1.0);
            m.one_way_undercut = forward || (!along && up < 0.0);
            m.undercut = match (along, up > 0.0) {
                (true, _) => forward && blocked(-1.0),
                (false, true) => forward,
                (false, false) => blocked(-1.0),
            };
        }
        (m, wrong_side)
    }

    /// The largest ratio of a ball and a way at most `within` apart, over the points of `set`.
    fn ratio(&self, points: &[Point], m: &[Measured], set: &[usize], within: f64) -> Option<Ratio> {
        let thin: Vec<usize> = set.iter().copied().filter(|&i| m[i].opposite).collect();
        let tree = BoxTree::new(thin, |i| (points[i].at, points[i].at));
        let least = tree.least_values(|i| m[i].reach);
        let floor = *least.first()?;
        // a ball that touches near its point is not wider than the way there, but for the part TOUCH leaves open
        let bound = |i: usize| (1.0 + 2.0 * TOUCH) * m[i].reach;
        let mut order: Vec<usize> = set.iter().copied().filter(|&i| m[i].radius > 0.0).collect();
        order.sort_by(|&a, &b| m[b].reach.total_cmp(&m[a].reach).then(a.cmp(&b)));
        let mut best: Option<(f64, Ball, usize)> = None;
        for i in order {
            let have = best.map_or(0.0, |b| b.0);
            if bound(i) <= have * floor {
                break;
            }
            let p = points[i].at;
            let wide = if m[i].cut_by_neighbour {
                bound(i)
            } else {
                2.0 * m[i].radius
            };
            let limit = if have > 0.0 { wide / have } else { f64::INFINITY };
            let near = tree.least_within(&least, p, within, limit, |j| {
                let d = sub(points[j].at, p);
                (m[j].reach, dot(d, d))
            });
            let Some((way, j)) = near else { continue };
            let ball = if m[i].cut_by_neighbour {
                self.grown(p, points[i].triangle, m[i].radius)
            } else {
                self.still(&points[i], &m[i])
            };
            if ball.value / way > have {
                best = Some((ball.value / way, ball, j));
            }
        }
        best.map(|(value, thick, j)| Ratio {
            value,
            thick,
            thin: self.way(&points[j], &m[j]),
        })
    }

    fn still(&self, p: &Point, m: &Measured) -> Ball {
        Ball {
            value: 2.0 * m.radius,
            at: p.at,
            centre: sub(p.at, scale(self.normals[p.triangle], m.radius)),
        }
    }

    fn way(&self, p: &Point, m: &Measured) -> Way {
        Way {
            value: m.reach,
            at: p.at,
            to: sub(p.at, scale(self.normals[p.triangle], m.reach)),
        }
    }

    fn entry(
        &self,
        (name, inner_radius): (Option<String>, InnerRadius),
        tris: &[usize],
        (points, m, set): (&[Point], &[Measured], &[usize]),
        opt: &ShapeOptions,
        pull: Option<Vec3>,
    ) -> ShapeEntry {
        let s = self.s;
        let (low, high) = bounds(s, tris);
        let own: Vec<[usize; 3]> = tris.iter().map(|&i| s.tris[i]).collect();
        let area_of = |f: &dyn Fn(&Measured) -> bool| -> f64 {
            set.iter().filter(|&&i| f(&m[i])).fold(0.0, |a, &i| a + points[i].area)
        };
        let least = set
            .iter()
            .filter(|&&i| m[i].opposite)
            .min_by(|&&a, &&b| m[a].reach.total_cmp(&m[b].reach));
        let mut balls: Vec<usize> = set.iter().copied().filter(|&i| m[i].radius > 0.0).collect();
        let by_size = |a: &usize, b: &usize| m[*b].radius.total_cmp(&m[*a].radius).then(a.cmp(b));
        if balls.len() > MOVED_BALLS {
            balls.select_nth_unstable_by(MOVED_BALLS, by_size);
            balls.truncate(MOVED_BALLS);
        }
        balls.sort_by(by_size);
        let mut greatest: Option<Ball> = None;
        for i in balls {
            let b = self.grown(points[i].at, points[i].triangle, m[i].radius);
            if greatest.map_or(true, |g| b.value > g.value) {
                greatest = Some(b);
            }
        }
        let draft = pull.map(|d| {
            let angle = |i: usize| {
                dot(self.normals[points[i].triangle], d)
                    .abs()
                    .min(1.0)
                    .asin()
                    .to_degrees()
            };
            let free = set.iter().copied().filter(|&i| !m[i].undercut);
            let least = free.min_by(|&a, &b| angle(a).total_cmp(&angle(b)));
            Draft {
                least_deg: least.map(angle),
                least_at: least.map(|i| points[i].at),
                undercut_area: area_of(&|m| m.undercut),
                undercut_at: set
                    .iter()
                    .find(|&&i| m[i].undercut && points[i].area > 0.0)
                    .map(|&i| points[i].at),
                one_way_undercut_area: area_of(&|m| m.one_way_undercut),
            }
        });
        ShapeEntry {
            name,
            triangles: tris.len(),
            area: tris.iter().map(|&i| norm(s.tri_area_vector(i))).sum(),
            volume: open_edges(&own)
                .is_empty()
                .then(|| volume(s, tris, scale(add(low, high), 0.5))),
            low,
            high,
            least_thickness: least.map(|&i| self.way(&points[i], &m[i])),
            greatest_thickness: greatest,
            area_without_opposite_wall: area_of(&|m| !m.opposite),
            ratio: opt.within.and_then(|w| self.ratio(points, m, set, w)),
            inner_radius,
            draft,
        }
    }
}

fn bounds(s: &TriSurface, tris: &[usize]) -> (Vec3, Vec3) {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in tris.iter().flat_map(|&i| s.tri_points(i)) {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    (lo, hi)
}

fn positive(what: &str, v: Option<f64>) -> Result<()> {
    match v {
        Some(v) if !(v.is_finite() && v > 0.0) => Err(Error::Mesh(format!("{what}: {v} is not a length above zero"))),
        _ => Ok(()),
    }
}

/// The report of a closed surface whose triangle tag `k` is the region `names[k]` (ADR 1675).
pub fn shape_report(s: &TriSurface, names: &[String], opt: &ShapeOptions) -> Result<ShapeReport> {
    positive("spacing", opt.spacing)?;
    positive("within", opt.within)?;
    if !(1..=MAX_SECTIONS).contains(&opt.sections) {
        return Err(Error::Mesh(format!("sections: a number from 1 to {MAX_SECTIONS}")));
    }
    if s.tris.is_empty() {
        return Err(Error::Mesh("the surface has no triangles".into()));
    }
    if let Some(i) = s.points.iter().position(|p| p.iter().any(|x| !x.is_finite())) {
        return Err(Error::Mesh(format!("point {i} has a coordinate that is not a number")));
    }
    if let Some(t) = s.tags.iter().find(|&&t| t as usize >= names.len()) {
        return Err(Error::Mesh(format!("region {t} has no name")));
    }
    let pull = match opt.pull {
        Some(d) if !(norm(d).is_finite() && norm(d) > 0.0) => {
            return Err(Error::Mesh("the direction of the draft has no length".into()));
        }
        d => d.map(unit),
    };
    check_closed(s, names)?;
    let mut notes = Vec::new();
    let all: Vec<usize> = (0..s.tris.len()).collect();
    let (low, high) = bounds(s, &all);
    let size = norm(sub(high, low));
    let mut turned;
    let mut s = s;
    let v = volume(s, &all, scale(add(low, high), 0.5));
    if v < 0.0 {
        turned = s.clone();
        turned.flip_all();
        s = &turned;
        notes.push("the surface is inside out as a whole and was turned round".to_string());
    }
    if v.abs() <= 1e-15 * size.powi(3) {
        return Err(Error::Mesh("the surface encloses no volume".into()));
    }
    // a triangle without area has no normal; it takes part in the closedness only
    let areas: Vec<Vec3> = all.iter().map(|&i| s.tri_area_vector(i)).collect();
    let solid: Vec<usize> = all.iter().copied().filter(|&i| norm(areas[i]) > 0.0).collect();
    if solid.len() < all.len() {
        notes.push(format!(
            "{} triangles have no area and were left out",
            all.len() - solid.len()
        ));
    }
    let spacing = opt.spacing.unwrap_or(size / SPACINGS_IN_DIAGONAL);
    let points = surface_points(s, &solid, spacing)?;
    let part = Part {
        s,
        normals: areas.iter().map(|&a| if norm(a) > 0.0 { unit(a) } else { a }).collect(),
        tree: tri_tree(s, solid.clone(), 1e-9 * size).with_slabs(|i| s.tri_points(i), 1e-9 * size),
        size,
    };
    let mut wrong = 0usize;
    let measured: Vec<Measured> = points
        .iter()
        .map(|p| {
            let (m, wrong_side) = part.measure(p, opt, pull);
            wrong += usize::from(wrong_side);
            m
        })
        .collect();
    if wrong > 0 {
        notes.push(format!(
            "from {wrong} of {} surface points the way inside meets a wall from its outside: parts overlap, or one is inside out; these points give no thickness",
            points.len()
        ));
    }
    let everywhere: Vec<usize> = (0..points.len()).collect();
    let inner = inner_radii(s, &part.normals, names.len());
    let total = part.entry((None, inner[0]), &all, (&points, &measured, &everywhere), opt, pull);
    let mut tris_of = vec![Vec::new(); names.len()];
    for &i in &all {
        tris_of[s.tags[i] as usize].push(i);
    }
    let mut points_of = vec![Vec::new(); names.len()];
    for (k, p) in points.iter().enumerate() {
        points_of[s.tags[p.triangle] as usize].push(k);
    }
    let regions = (0..names.len())
        .filter(|&k| !tris_of[k].is_empty())
        .map(|k| {
            let set = (&points[..], &measured[..], &points_of[k][..]);
            part.entry((Some(names[k].clone()), inner[k + 1]), &tris_of[k], set, opt, pull)
        })
        .collect();
    let mut between = Vec::new();
    for &(a, b) in &opt.between {
        let tree = |k: u32| {
            let own = tris_of.get(k as usize).cloned().unwrap_or_default();
            tri_tree(s, own.into_iter().filter(|&i| norm(areas[i]) > 0.0).collect(), 0.0)
        };
        let near = tree(a).nearest_pair(&tree(b), |i, j| triangle_triangle(s.tri_points(i), s.tri_points(j)));
        let Some((d2, (at_a, at_b))) = near else {
            return Err(Error::Mesh(format!("between {a} and {b}: a region has no triangles")));
        };
        between.push(Between {
            a: names[a as usize].clone(),
            b: names[b as usize].clone(),
            distance: d2.sqrt(),
            at_a,
            at_b,
        });
    }
    let mut round = Vec::new();
    for &k in &opt.round {
        let own = tris_of.get(k as usize).filter(|t| !t.is_empty());
        let Some(own) = own else {
            return Err(Error::Mesh(format!("round {k}: the region has no triangles")));
        };
        let r = round_region(s, own, &names[k as usize], opt.sections)?;
        if r.sections_without_points > 0 {
            notes.push(format!(
                "region '{}': {} of {} sections have fewer than {MIN_SECTION_POINTS} points and were left out",
                r.name, r.sections_without_points, opt.sections
            ));
        }
        round.push(r);
    }
    Ok(ShapeReport {
        spacing,
        points: points.len(),
        total,
        regions,
        between,
        round,
        notes,
    })
}
