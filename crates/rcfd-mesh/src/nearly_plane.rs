//! A boundary group that is nearly plane (F-1749, ADR 1805 D9): most of its points lie on one plane and single points lie a
//! little off it, as a mirror plane does that a remesher or a wrong digit has touched. A group that is curved, stepped or
//! chamfered is not named.

use crate::mesh::{polygon_geometry, Mesh};
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, unit, Vec3};
use std::collections::BTreeMap;

/// A point is on the plane within this share of the size of the group or of the largest coordinate: seven digits.
const ON: f64 = 1e-6;
/// A point that is off is nearer to the plane than this share of the longest edge at it.
const FLAT: f64 = 0.2;
/// Faces of each of the two kinds of candidate, the largest and those spread over the list.
const TRIED: usize = 32;
/// The fewest points on the plane.
const FEWEST: usize = 10;
/// The most fits of the plane to the points on it.
const FITS: usize = 8;

/// A group with single points off its plane.
#[derive(Debug, Clone, PartialEq)]
pub struct NearlyPlane {
    /// The name of the group.
    pub name: String,
    /// Points off the plane.
    pub off: usize,
    /// Points of the group.
    pub of: usize,
    /// The distance of the farthest point.
    pub distance: f64,
    /// Where that point is.
    pub place: Vec3,
    /// The unit normal of the plane, its largest component positive.
    pub normal: Vec3,
}

impl std::fmt::Display for NearlyPlane {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [x, y, z] = self.place;
        let (lie, it) = if self.off == 1 { ("lies", "it") } else { ("lie", "them") };
        write!(
            f,
            "group '{}' is nearly plane: {} of {} points {lie} off its plane, the farthest by {:.3e} at ({x:.5e}, {y:.5e}, {z:.5e}); if it is meant to be plane, as a mirror plane is, put {it} back",
            self.name,
            self.off,
            self.of,
            self.distance
        )
    }
}

/// The groups of `mesh` that are nearly plane, in the order of its patches.
pub fn nearly_plane_groups(mesh: &Mesh) -> Vec<NearlyPlane> {
    let group = |p: &crate::mesh::Patch| {
        let faces: Vec<&[usize]> = p.faces().map(|f| mesh.face_points(f)).collect();
        nearly_plane(&p.name, mesh.points(), &faces)
    };
    mesh.patches().iter().filter_map(group).collect()
}

/// The group `name` of `faces`, loops of indices into `points`, if it is nearly plane.
pub fn nearly_plane(name: &str, points: &[Vec3], faces: &[&[usize]]) -> Option<NearlyPlane> {
    // each point of the group with the longest edge at it
    let mut edge: BTreeMap<usize, f64> = BTreeMap::new();
    for f in faces {
        for (i, &a) in f.iter().enumerate() {
            let b = f[(i + 1) % f.len()];
            let l = norm(sub(points[b], points[a]));
            for p in [a, b] {
                let e = edge.entry(p).or_insert(0.0);
                *e = e.max(l);
            }
        }
    }
    let own: Vec<(Vec3, f64)> = edge.iter().map(|(&p, &l)| (points[p], l)).collect();
    if own.len() <= FEWEST {
        return None;
    }
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for (p, _) in &own {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let far = lo.iter().chain(&hi).fold(0.0f64, |m, x| m.max(x.abs()));
    let t = ON * norm(sub(hi, lo)).max(far);
    let count = |(at, n): (Vec3, Vec3)| own.iter().filter(|(p, _)| dot(sub(*p, at), n).abs() <= t).count();

    let shape: Vec<(Vec3, Vec3)> = faces.iter().map(|f| polygon_geometry(points, f)).collect();
    let mut by_size: Vec<usize> = (0..shape.len()).collect();
    by_size.sort_by(|&a, &b| norm(shape[b].1).total_cmp(&norm(shape[a].1)));
    let spread = (0..TRIED).map(|i| i * shape.len() / TRIED);
    let mut best: Option<(usize, (Vec3, Vec3))> = None;
    for f in by_size.iter().copied().take(TRIED).chain(spread) {
        let (at, area) = shape[f];
        if norm(area) > 0.0 {
            let plane = (at, unit(area));
            let n = count(plane);
            if best.map_or(true, |(most, _)| n > most) {
                best = Some((n, plane));
            }
        }
    }
    let (mut on, mut plane) = best?;
    for _ in 0..FITS {
        let near = own
            .iter()
            .map(|(p, _)| *p)
            .filter(|p| dot(sub(*p, plane.0), plane.1).abs() <= t);
        let Some(fitted) = fit(near, plane.1) else { break };
        let n = count(fitted);
        if n < on {
            break;
        }
        let grew = n > on;
        (on, plane) = (n, fitted);
        if !grew {
            break;
        }
    }

    let of = own.len();
    if on == of || on < FEWEST || 2 * on < of {
        return None;
    }
    let mut worst = (0.0, [0.0; 3]);
    for &(p, longest) in &own {
        let d = dot(sub(p, plane.0), plane.1).abs();
        if d > t && d >= FLAT * longest {
            return None;
        }
        if d > worst.0 {
            worst = (d, p);
        }
    }
    let n = plane.1;
    let main = (0..3).fold(0, |m, k| if n[k].abs() > n[m].abs() { k } else { m });
    Some(NearlyPlane {
        name: name.to_string(),
        off: of - on,
        of,
        distance: worst.0,
        place: worst.1,
        normal: if n[main] < 0.0 { scale(n, -1.0) } else { n },
    })
}

/// The plane of least squares through `points`, as heights over the plane with normal `n`; `None` if they are on a line.
fn fit(points: impl Iterator<Item = Vec3> + Clone, n: Vec3) -> Option<(Vec3, Vec3)> {
    let (sum, count) = points.clone().fold(([0.0; 3], 0usize), |(s, c), p| (add(s, p), c + 1));
    let at = scale(sum, 1.0 / count as f64);
    let least = (0..3).fold(0, |m, k| if n[k].abs() < n[m].abs() { k } else { m });
    let mut axis = [0.0; 3];
    axis[least] = 1.0;
    let u = unit(cross(n, axis));
    let v = cross(n, u);
    let (mut uu, mut uv, mut vv, mut uw, mut vw) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for p in points {
        let d = sub(p, at);
        let (a, b, w) = (dot(d, u), dot(d, v), dot(d, n));
        uu += a * a;
        uv += a * b;
        vv += b * b;
        uw += a * w;
        vw += b * w;
    }
    let det = uu * vv - uv * uv;
    if det <= 1e-12 * (uu + vv) * (uu + vv) {
        return None;
    }
    let a = (uw * vv - vw * uv) / det;
    let b = (vw * uu - uw * uv) / det;
    Some((at, unit(sub(n, add(scale(u, a), scale(v, b))))))
}
