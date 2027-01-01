//! Inner radii and roundness of a triangulated surface (F-1571, ADR 1675 amendment 3): the round part of
//! [`crate::shape_report`].

use crate::surface::{edge_groups, TriSurface};
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, unit, Vec3};
use rcfd_core::{Error, Result};
use serde::Serialize;
use std::collections::BTreeMap;

/// Two facets that turn by more than this meet in a sharp edge, degrees.
pub const SHARP_DEG: f64 = 30.0;
/// A turn below this is flat, degrees.
const FLAT_DEG: f64 = 0.1;
/// The fewest points of a section.
pub const MIN_SECTION_POINTS: usize = 8;

/// A radius and a point of the surface that has it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct RadiusAt {
    /// The radius.
    pub value: f64,
    /// Where it is.
    pub at: Vec3,
}

/// The inner radii of the whole surface or of a region (D11).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct InnerRadius {
    /// The least one: 0 at a sharp inner edge; `None` if nothing is hollow.
    pub least: Option<RadiusAt>,
    /// The least one that is not 0.
    pub least_round: Option<RadiusAt>,
    /// The length of the sharp inner edges.
    pub sharp_edge_length: f64,
}

/// The part of a round region between two heights (D12).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct RoundSection {
    /// Heights along the axis from its point: least and greatest of the points used.
    pub heights: [f64; 2],
    /// Centre of the least squares circle.
    pub centre: Vec3,
    /// Its diameter.
    pub diameter: f64,
    /// Largest minus smallest distance of the points from the circle.
    pub roundness: f64,
    /// The point farthest outside.
    pub high_at: Vec3,
    /// The point farthest inside.
    pub low_at: Vec3,
    /// The number of points.
    pub points: usize,
    /// The largest angle about the centre without a point, degrees.
    pub largest_gap_deg: f64,
}

/// A round region: its axis, size and roundness by height (D12).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RoundRegion {
    /// The region.
    pub name: String,
    /// A point of the axis, from which the heights count.
    pub axis_at: Vec3,
    /// The direction of the axis.
    pub axis: Vec3,
    /// Diameter at that point, of the round body fitted to the whole region.
    pub diameter: f64,
    /// Angle of the wall to the axis, degrees; positive where it widens along the axis.
    pub taper_deg: f64,
    /// The largest roundness of a section.
    pub roundness: f64,
    /// The sections, in the order of their heights.
    pub sections: Vec<RoundSection>,
    /// Sections left out for too few points.
    pub sections_without_points: usize,
}

/// Groups of equal things, found by joining pairs.
struct Joined(Vec<usize>);

impl Joined {
    fn root(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        self.0[a.max(b)] = a.min(b);
    }
}

/// The corner of triangle `t` at point `v`.
fn corner(tris: &[[usize; 3]], t: usize, v: usize) -> usize {
    3 * t + tris[t].iter().position(|&x| x == v).unwrap_or(0)
}

/// The inner radii of the whole surface, then of each of `n` region tags. `normals` are those of the triangles, outward.
pub(crate) fn inner_radii(s: &TriSurface, normals: &[Vec3], n: usize) -> Vec<InnerRadius> {
    let mut out = vec![InnerRadius::default(); n + 1];
    let mut joined = Joined((0..3 * s.tris.len()).collect());
    let whole = |t: usize| [0, s.tags[t] as usize + 1];
    for ((a, b), uses) in edge_groups(&s.tris) {
        let &[(t1, _), (t2, _)] = &uses[..] else { continue };
        let (n1, n2) = (normals[t1], normals[t2]);
        let turn = norm(cross(n1, n2)).atan2(dot(n1, n2)).to_degrees();
        // three equal facets of a quarter circle turn by 30 degrees, give or take the last digits
        if turn <= SHARP_DEG + 1e-6 {
            for v in [a, b] {
                joined.join(corner(&s.tris, t1, v), corner(&s.tris, t2, v));
            }
            continue;
        }
        let (p, q) = (s.points[a], s.points[b]);
        let across = s.tris[t2].iter().find(|&&v| v != a && v != b);
        let hollow = across.is_some_and(|&v| dot(n1, sub(s.points[v], p)) > 0.0);
        if !hollow {
            continue;
        }
        let place = RadiusAt {
            value: 0.0,
            at: scale(add(p, q), 0.5),
        };
        let mut entries = vec![0, s.tags[t1] as usize + 1, s.tags[t2] as usize + 1];
        entries.dedup();
        for e in entries {
            out[e].sharp_edge_length += norm(sub(q, p));
            out[e].least.get_or_insert(place);
        }
    }
    // the normal of a corner: that of its round face there, exact on a sphere and on strips along a cylinder
    let mut sums = vec![[0.0; 3]; 3 * s.tris.len()];
    for (t, tri) in s.tris.iter().enumerate() {
        for k in 0..3 {
            let v = s.points[tri[k]];
            let (e1, e2) = (sub(s.points[tri[(k + 1) % 3]], v), sub(s.points[tri[(k + 2) % 3]], v));
            let weight = 1.0 / (dot(e1, e1) * dot(e2, e2));
            if weight.is_finite() {
                let r = joined.root(3 * t + k);
                sums[r] = add(sums[r], scale(cross(e1, e2), weight));
            }
        }
    }
    for (t, tri) in s.tris.iter().enumerate() {
        for k in 0..3 {
            let l = (k + 1) % 3;
            let (p, q) = (s.points[tri[k]], s.points[tri[l]]);
            let (n1, n2) = (unit(sums[joined.root(3 * t + k)]), unit(sums[joined.root(3 * t + l)]));
            let (way, about) = (sub(q, p), cross(n1, n2));
            let turn = norm(about).atan2(dot(n1, n2));
            if turn < FLAT_DEG.to_radians() || dot(way, sub(n2, n1)) >= 0.0 {
                continue;
            }
            let r = unit(about);
            let chord = norm(sub(way, scale(r, dot(way, r))));
            let value = chord / (2.0 * (0.5 * turn).sin());
            for e in whole(t) {
                if out[e].least_round.map_or(true, |x| value < x.value) {
                    out[e].least_round = Some(RadiusAt { value, at: p });
                }
            }
        }
    }
    for e in &mut out {
        e.least = e.least.or(e.least_round);
    }
    out
}

/// Solves `a x = b` by elimination with pivoting; `None` where the unknowns are not all determined.
fn solve<const N: usize>(mut a: [[f64; N]; N], mut b: [f64; N]) -> Option<[f64; N]> {
    let size = (0..N).map(|i| a[i][i].abs()).fold(0.0, f64::max);
    for k in 0..N {
        let pivot = (k..N).max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs()))?;
        a.swap(k, pivot);
        b.swap(k, pivot);
        if a[k][k].abs() <= 1e-12 * size {
            return None;
        }
        for i in k + 1..N {
            let f = a[i][k] / a[k][k];
            for j in k..N {
                a[i][j] -= f * a[k][j];
            }
            b[i] -= f * b[k];
        }
    }
    for k in (0..N).rev() {
        for j in k + 1..N {
            b[k] -= a[k][j] * b[j];
        }
        b[k] /= a[k][k];
    }
    Some(b)
}

/// One step of weighted least squares: the unknowns `x` that make `f + j.x` least over the rows `(weight, f, j)`.
fn least_squares<const N: usize>(rows: impl Iterator<Item = (f64, f64, [f64; N])>) -> Option<[f64; N]> {
    let (mut a, mut b) = ([[0.0; N]; N], [0.0; N]);
    for (w, f, j) in rows {
        for i in 0..N {
            for k in 0..N {
                a[i][k] += w * j[i] * j[k];
            }
            b[i] -= w * j[i] * f;
        }
    }
    solve(a, b)
}

/// Two directions square to `d`.
fn square_to(d: Vec3) -> (Vec3, Vec3) {
    let least = (0..3).min_by(|&a, &b| d[a].abs().total_cmp(&d[b].abs())).unwrap_or(0);
    let mut e = [0.0; 3];
    e[least] = 1.0;
    let u = unit(cross(d, e));
    (u, cross(d, u))
}

/// The direction in which the normals vary least about their mean, by area; `None` if they do not vary at all.
fn axis_of(s: &TriSurface, tris: &[usize]) -> Option<Vec3> {
    let areas: Vec<Vec3> = tris.iter().map(|&i| s.tri_area_vector(i)).collect();
    let total: f64 = areas.iter().map(|&a| norm(a)).sum();
    let mean = scale(areas.iter().fold([0.0; 3], |m, &a| add(m, a)), 1.0 / total);
    let mut c = [[0.0; 3]; 3];
    for &a in &areas {
        let v = sub(unit(a), mean);
        for i in 0..3 {
            for j in 0..3 {
                c[i][j] += norm(a) / total * v[i] * v[j];
            }
        }
    }
    // the largest direction of trace - c is the least of c
    let trace = c[0][0] + c[1][1] + c[2][2];
    if trace.is_nan() || trace <= 1e-12 {
        return None;
    }
    let m: [Vec3; 3] = std::array::from_fn(|i| std::array::from_fn(|j| f64::from(i == j) * trace - c[i][j]));
    let start = (0..3).max_by(|&a, &b| m[a][a].total_cmp(&m[b][b])).unwrap_or(0);
    let mut d = m[start];
    for _ in 0..500 {
        d = unit([dot(m[0], d), dot(m[1], d), dot(m[2], d)]);
    }
    Some(d)
}

/// A point of the region, with its share of the area.
struct Point {
    at: Vec3,
    weight: f64,
}

/// The points of one band about its own circle.
fn section(points: &[&Point], centre: Vec3, axis: Vec3, radius: f64, length: f64) -> Option<RoundSection> {
    let (u, v) = square_to(axis);
    let height = |p: &Point| dot(sub(p.at, centre), axis);
    let (low, high) = points.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| {
        (a.min(height(p)), b.max(height(p)))
    });
    let middle = 0.5 * (low + high);
    let tapered = high - low > 0.01 * length;
    let (mut x, mut y, mut r, mut taper) = (0.0, 0.0, radius, 0.0);
    let polar = |p: &Point, x: f64, y: f64| {
        let q = sub(p.at, centre);
        let (a, b) = (dot(q, u) - x, dot(q, v) - y);
        (a.hypot(b), b.atan2(a), (dot(q, axis) - middle) / length)
    };
    for _ in 0..50 {
        let rows = |p: &&Point| {
            let (rho, angle, z) = polar(p, x, y);
            let z = if tapered { z } else { 0.0 };
            (p.weight, rho - r - taper * z, angle, z)
        };
        let step = if tapered {
            least_squares(
                points
                    .iter()
                    .map(rows)
                    .map(|(w, f, a, z)| (w, f, [-a.cos(), -a.sin(), -1.0, -z])),
            )?
        } else {
            let three = points
                .iter()
                .map(rows)
                .map(|(w, f, a, _)| (w, f, [-a.cos(), -a.sin(), -1.0]));
            let [a, b, c] = least_squares(three)?;
            [a, b, c, 0.0]
        };
        x += step[0];
        y += step[1];
        r += step[2];
        taper += step[3];
        if step.iter().all(|s| s.abs() <= 1e-14 * radius) {
            break;
        }
    }
    let left = |p: &Point| {
        let (rho, _, z) = polar(p, x, y);
        rho - r - if tapered { taper * z } else { 0.0 }
    };
    let out = points.iter().max_by(|a, b| left(a).total_cmp(&left(b)))?;
    let inn = points.iter().min_by(|a, b| left(a).total_cmp(&left(b)))?;
    let mut angles: Vec<f64> = points.iter().map(|p| polar(p, x, y).1).collect();
    angles.sort_by(f64::total_cmp);
    let turn = 2.0 * std::f64::consts::PI;
    let round = angles[0] + turn - angles[angles.len() - 1];
    let gap = angles.windows(2).map(|w| w[1] - w[0]).fold(round, f64::max);
    (r > 0.0).then(|| RoundSection {
        heights: [low, high],
        centre: add(centre, add(scale(axis, middle), add(scale(u, x), scale(v, y)))),
        diameter: 2.0 * r,
        roundness: left(out) - left(inn),
        high_at: out.at,
        low_at: inn.at,
        points: points.len(),
        largest_gap_deg: gap.to_degrees(),
    })
}

/// Axis, size and roundness of the region `name` made of `tris`, in `sections` bands of height.
pub(crate) fn round_region(s: &TriSurface, tris: &[usize], name: &str, sections: usize) -> Result<RoundRegion> {
    let no = |why: &str| Error::Mesh(format!("region '{name}' is not a round one: {why}"));
    let mut weights: BTreeMap<usize, f64> = BTreeMap::new();
    for &i in tris {
        for &v in &s.tris[i] {
            *weights.entry(v).or_default() += norm(s.tri_area_vector(i)) / 3.0;
        }
    }
    let points: Vec<Point> = weights
        .into_iter()
        .map(|(v, weight)| Point {
            at: s.points[v],
            weight,
        })
        .collect();
    let total: f64 = points.iter().map(|p| p.weight).sum();
    let mean = |f: &dyn Fn(&Point) -> f64| points.iter().map(|p| p.weight * f(p)).sum::<f64>() / total;
    let mut at: Vec3 = std::array::from_fn(|k| mean(&|p| p.at[k]));
    let mut axis = axis_of(s, tris).ok_or_else(|| no("it is flat"))?;
    let spread = |at: Vec3, axis: Vec3| {
        let z = points.iter().map(|p| dot(sub(p.at, at), axis));
        z.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), z| (a.min(z), b.max(z)))
    };
    let (low, high) = spread(at, axis);
    let length = high - low;
    let far = |p: &Point, at: Vec3, axis: Vec3| {
        let q = sub(p.at, at);
        norm(sub(q, scale(axis, dot(q, axis))))
    };
    let mut radius = mean(&|p| far(p, at, axis));
    let mut taper = 0.0;
    if length.is_nan() || length <= 1e-9 * radius {
        return Err(no("all its points lie at one height"));
    }
    let start = radius;
    for _ in 0..100 {
        let (u, v) = square_to(axis);
        let rows = points.iter().map(|p| {
            let q = sub(p.at, at);
            let (x, y, z) = (dot(q, u), dot(q, v), dot(q, axis) / length);
            let rho = x.hypot(y);
            let (c, s) = if rho > 0.0 { (x / rho, y / rho) } else { (1.0, 0.0) };
            (p.weight, rho - radius - taper * z, [-c, -s, -z * c, -z * s, -1.0, -z])
        });
        let step = least_squares(rows).ok_or_else(|| no("its points do not tell where the axis is"))?;
        at = add(at, add(scale(u, step[0]), scale(v, step[1])));
        axis = unit(add(axis, add(scale(u, step[2] / length), scale(v, step[3] / length))));
        radius += step[4];
        taper += step[5];
        if !(radius.is_finite() && radius > 0.0 && radius < 1e6 * start) {
            return Err(no("no radius fits it"));
        }
        if step.iter().all(|s| s.abs() <= 1e-14 * radius) {
            break;
        }
    }
    let left = |p: &Point| far(p, at, axis) - radius - taper * dot(sub(p.at, at), axis) / length;
    if points.iter().any(|p| left(p).abs() > 0.5 * radius) {
        return Err(no("its points lie by more than half the radius off the best fit"));
    }
    let (low, high) = spread(at, axis);
    let mut bands: Vec<Vec<&Point>> = (0..sections).map(|_| Vec::new()).collect();
    for p in &points {
        let part = (dot(sub(p.at, at), axis) - low) / (high - low);
        bands[((part * sections as f64) as usize).min(sections - 1)].push(p);
    }
    let found: Vec<RoundSection> = bands
        .iter()
        .filter(|b| b.len() >= MIN_SECTION_POINTS)
        .filter_map(|b| section(b, at, axis, radius, length))
        .collect();
    if found.is_empty() {
        return Err(no("no section has enough points; take fewer sections"));
    }
    Ok(RoundRegion {
        name: name.to_string(),
        axis_at: at,
        axis,
        diameter: 2.0 * radius,
        taper_deg: (taper / length).atan().to_degrees(),
        roundness: found.iter().map(|s| s.roundness).fold(0.0, f64::max),
        sections_without_points: sections - found.len(),
        sections: found,
    })
}
