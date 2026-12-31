//! The section of a mesh at a place (F-1597, ADR 1682 D5): of the exact plane cut ([`cut_plane`]) the connected part nearest
//! to the place, what a field is over it, and its outline. Values are the stored ones of the cells, as in
//! [`crate::picture::slice`].

use crate::stats::weighted_stats;
use crate::surfaces::{cut_plane, Surface};
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::Result;
use rcfd_mesh::Mesh;
use std::collections::HashMap;

/// Corners nearer than this part of the mesh's size are one corner: a facet culled as degenerate joins its neighbours too.
const SAME: f64 = 1e-9;
/// The least net flow, as a part of the sum of its amounts, that a mass weighted mean is given for (as in
/// [`crate::stats::mass_weighted_average`]).
const NET: f64 = 1e-12;

/// The connected part of a plane cut that is nearest to a place.
#[derive(Debug, Clone)]
pub struct Section {
    /// Its triangles, their normals along the plane's.
    pub surface: Surface,
    /// How many separate parts the whole cut has.
    pub parts: usize,
    /// How far the place is from it; 0 or rounding when it lies on it.
    pub away: f64,
    /// For each vertex the corner it is.
    corner: Vec<usize>,
}

/// The averages and flows of a field over a section or a patch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Means {
    /// Area.
    pub area: f64,
    /// Area mean.
    pub mean: f64,
    /// Square root of the area mean of the squares.
    pub rms: f64,
    /// Least value.
    pub min: f64,
    /// Greatest value.
    pub max: f64,
}

/// The flow through a section by the velocity of its cells.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flow {
    /// Along the normal (volume, or mass when a density was given).
    pub out: f64,
    /// Against it, not negative.
    pub back: f64,
    /// The mean weighted with the flow; `None` when the net flow is zero but for rounding.
    pub mean: Option<f64>,
}

/// The means of `values` with the weights `areas`, one for each facet or face.
pub fn means(values: &[f64], areas: &[f64]) -> Result<Means> {
    let s = weighted_stats(values, areas)?;
    let squares: f64 = values.iter().zip(areas).map(|(v, a)| a * v * v).sum();
    Ok(Means {
        area: s.weight_sum,
        mean: s.mean,
        rms: (squares / s.weight_sum).sqrt(),
        min: s.min,
        max: s.max,
    })
}

/// For each point the first one that lies within `tol` of it, directly or by others.
fn corners(points: &[Vec3], tol: f64) -> Vec<usize> {
    let mut up: Vec<usize> = (0..points.len()).collect();
    // boxes of four times the distance: only a point near a side has to look into the next one
    let size = 4.0 * tol;
    let mut boxes: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    for (i, p) in points.iter().enumerate() {
        let at = p.map(|x| x / size);
        let own = at.map(|x| x.floor() as i64);
        let sides = [0, 1, 2].map(|k| {
            let part = at[k] - at[k].floor();
            if part < 0.3 {
                [0, -1]
            } else if part > 0.7 {
                [0, 1]
            } else {
                [0, 0]
            }
        });
        for n in 0..8 {
            let step = [0, 1, 2].map(|k| sides[k][n >> k & 1]);
            if (0..3).any(|k| n >> k & 1 == 1 && step[k] == 0) {
                continue;
            }
            let near = [0, 1, 2].map(|k| own[k] + step[k]);
            for &j in boxes.get(&near).into_iter().flatten() {
                if vec3::norm(vec3::sub(points[j], *p)) <= tol {
                    join(&mut up, i, j);
                }
            }
        }
        boxes.entry(own).or_default().push(i);
    }
    (0..points.len()).map(|i| root(&mut up, i)).collect()
}

fn root(up: &mut [usize], mut i: usize) -> usize {
    while up[i] != i {
        up[i] = up[up[i]];
        i = up[i];
    }
    i
}

fn join(up: &mut [usize], a: usize, b: usize) {
    let (a, b) = (root(up, a), root(up, b));
    up[a.max(b)] = a.min(b);
}

/// The square of the distance of `p` from the triangle `a`, `b`, `c`.
fn distance2(p: Vec3, [a, b, c]: [Vec3; 3]) -> f64 {
    let to_side = |a: Vec3, b: Vec3| {
        let ab = vec3::sub(b, a);
        let l = vec3::dot(ab, ab);
        let t = if l > 0.0 {
            (vec3::dot(vec3::sub(p, a), ab) / l).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let d = vec3::sub(p, vec3::add(a, vec3::scale(ab, t)));
        vec3::dot(d, d)
    };
    let n = vec3::cross(vec3::sub(b, a), vec3::sub(c, a));
    let inside = [(a, b), (b, c), (c, a)]
        .iter()
        .all(|&(a, b)| vec3::dot(vec3::cross(vec3::sub(b, a), vec3::sub(p, a)), n) >= 0.0);
    let sides = to_side(a, b).min(to_side(b, c)).min(to_side(c, a));
    if inside && vec3::dot(n, n) > 0.0 {
        let h = vec3::dot(vec3::sub(p, a), n);
        return (h * h / vec3::dot(n, n)).min(sides);
    }
    sides
}

/// The section of `mesh` at `place`, square to `normal`; `None` when the plane does not meet the mesh.
pub fn section(mesh: &Mesh, place: Vec3, normal: Vec3) -> Result<Option<Section>> {
    let cut = cut_plane(mesh, place, normal)?;
    if cut.tris.is_empty() {
        return Ok(None);
    }
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in mesh.points() {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let corner = corners(&cut.points, SAME * vec3::norm(vec3::sub(hi, lo)));
    let mut up: Vec<usize> = (0..cut.points.len()).collect();
    for t in &cut.tris {
        join(&mut up, corner[t[0]], corner[t[1]]);
        join(&mut up, corner[t[0]], corner[t[2]]);
    }
    let part: Vec<usize> = cut.tris.iter().map(|t| root(&mut up, corner[t[0]])).collect();
    let mut all = part.clone();
    all.sort_unstable();
    all.dedup();
    let far = |i: usize| distance2(place, cut.tris[i].map(|v| cut.points[v]));
    let mut nearest = (f64::INFINITY, part[0]);
    for (i, &p) in part.iter().enumerate() {
        let d = far(i);
        if d < nearest.0 {
            nearest = (d, p);
        }
    }
    let mut surface = Surface::default();
    let mut own = Vec::new();
    let mut new: HashMap<usize, usize> = HashMap::new();
    for (i, t) in cut.tris.iter().enumerate().filter(|(i, _)| part[*i] == nearest.1) {
        let tri = t.map(|v| {
            *new.entry(v).or_insert_with(|| {
                surface.points.push(cut.points[v]);
                surface.vertex_cell.push(cut.vertex_cell[v]);
                own.push(corner[v]);
                surface.points.len() - 1
            })
        });
        surface.tris.push(tri);
        surface.tri_cell.push(cut.tri_cell[i]);
    }
    Ok(Some(Section {
        surface,
        parts: all.len(),
        away: nearest.0.sqrt(),
        corner: own,
    }))
}

impl Section {
    /// The cell of each triangle.
    pub fn cells(&self) -> Vec<usize> {
        self.surface.tri_cell.iter().flatten().copied().collect()
    }

    /// The means of `values`, one for each triangle.
    pub fn means(&self, values: &[f64]) -> Result<Means> {
        let areas: Vec<f64> = self.surface.area_vectors().iter().map(|a| vec3::norm(*a)).collect();
        means(values, &areas)
    }

    /// The flow with the velocities `u`, times `density` when given, and the mean of `values` weighted with it; all one for
    /// each triangle.
    pub fn flow(&self, u: &[Vec3], density: Option<&[f64]>, values: &[f64]) -> Flow {
        let (mut out, mut back, mut sum) = (0.0, 0.0, 0.0);
        for (i, a) in self.surface.area_vectors().iter().enumerate() {
            let q = vec3::dot(*a, u[i]) * density.map_or(1.0, |d| d[i]);
            if q >= 0.0 {
                out += q;
            } else {
                back -= q;
            }
            sum += q * values[i];
        }
        let net = out - back;
        Flow {
            out,
            back,
            mean: (net.abs() > NET * (out + back)).then(|| sum / net),
        }
    }

    /// Its outline in closed lines, without the last point again; the longest first.
    pub fn outline(&self) -> Vec<Vec<Vec3>> {
        let mut sides: HashMap<(usize, usize), usize> = HashMap::new();
        let ends = |t: &[usize; 3], k: usize| (self.corner[t[k]], self.corner[t[(k + 1) % 3]]);
        for t in &self.surface.tris {
            for k in 0..3 {
                let (a, b) = ends(t, k);
                *sides.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
        // a side of one triangle only is on the outline; the triangles turn one way, so its direction is kept
        let mut at: HashMap<usize, Vec3> = HashMap::new();
        let mut next: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut starts = Vec::new();
        for t in &self.surface.tris {
            for k in 0..3 {
                let (a, b) = ends(t, k);
                if a != b && sides[&(a.min(b), a.max(b))] == 1 {
                    at.insert(a, self.surface.points[t[k]]);
                    at.insert(b, self.surface.points[t[(k + 1) % 3]]);
                    next.entry(a).or_default().push(b);
                    starts.push(a);
                }
            }
        }
        let mut lines = Vec::new();
        for s in starts {
            let mut line = Vec::new();
            let mut a = s;
            while let Some(b) = next.get_mut(&a).and_then(Vec::pop) {
                line.push(at[&a]);
                a = b;
            }
            if line.len() > 2 {
                lines.push(line);
            }
        }
        lines.sort_by_key(|l| std::cmp::Reverse(l.len()));
        lines
    }
}
