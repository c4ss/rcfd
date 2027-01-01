//! Places of a surface that are narrow for a cell size: ledges, grooves, bevels, rims and short edges (F-1765, ADR 1821).
//!
//! The surface is cut into faces along its sharp edges. From points on each sharp edge a line runs square to it over the
//! face; where it meets another sharp edge that is about parallel, its length is the width of the face there.

use crate::surface::{edge_groups, TriSurface};
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, unit, Vec3, ZERO};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// A place is narrow up to this share of the cell size (D2).
pub const SHARE: f64 = 0.25;
/// The two sides of a strip are within this of parallel, degrees (D1).
pub const PARALLEL_DEG: f64 = 30.0;
/// The most places that are listed (D5).
pub const MAX_PLACES: usize = 20;
/// The faces beside the rim of a plate look away from each other within this, degrees (D3).
const OPPOSITE_DEG: f64 = 45.0;
/// The most points on one edge.
const MAX_SAMPLES: f64 = 1000.0;

/// What a narrow place is (D3, D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum NarrowKind {
    /// A strip with one outward and one inward edge.
    Ledge,
    /// The floor between two walls of the material that face each other.
    Groove,
    /// A strip with two edges of the same sense whose neighbours are not about opposite.
    Bevel,
    /// The rim of a plate or a fin, which is usually meant.
    Thickness,
    /// A short sharp edge that is not the end of a strip.
    Edge,
}

/// What the surface bounds, with its normals outward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bounds {
    /// The material of a part.
    Part,
    /// A fluid; the material is outside.
    Fluid,
}

/// One narrow place.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NarrowPlace {
    /// What it is.
    pub kind: NarrowKind,
    /// The least width, or the length of the shortest edge.
    pub width: f64,
    /// Where that is.
    pub at: Vec3,
    /// How long the strip is, or the short edges together.
    pub length: f64,
    /// The regions it lies in.
    pub groups: Vec<String>,
}

impl NarrowPlace {
    /// Whether it is worth a warning: a thickness is usually meant.
    pub fn warns(&self) -> bool {
        self.kind != NarrowKind::Thickness
    }

    /// The place in words, lengths in `unit`.
    pub fn say(&self, unit: &str) -> String {
        let what = match self.kind {
            NarrowKind::Ledge => "a ledge",
            NarrowKind::Groove => "the floor of a groove",
            NarrowKind::Bevel => "a bevel",
            NarrowKind::Thickness => "the rim of a thin part",
            NarrowKind::Edge => "a short edge",
        };
        let [x, y, z] = self.at;
        let length = match self.kind {
            NarrowKind::Edge => "long".to_string(),
            _ => format!("wide, {:.4e} {unit} long", self.length),
        };
        format!(
            "{what}, {:.4e} {unit} {length}, at ({x:.5e}, {y:.5e}, {z:.5e}) in '{}'",
            self.width,
            self.groups.join("', '")
        )
    }
}

/// The narrow places of a surface.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Narrow {
    /// The cell size asked for.
    pub size: f64,
    /// What is narrower than this is listed.
    pub limit: f64,
    /// Number of places, also of those not listed.
    pub total: usize,
    /// The narrowest places, a thickness after all others.
    pub places: Vec<NarrowPlace>,
}

impl Narrow {
    /// The narrowest place that is worth a warning.
    pub fn worst(&self) -> Option<&NarrowPlace> {
        self.places.first().filter(|p| p.warns())
    }
}

/// An edge of the surface.
struct Edge {
    ends: (usize, usize),
    /// The triangles beside it; `None` at a border or where more than two meet.
    tris: Option<[usize; 2]>,
    sharp: bool,
    outward: bool,
}

/// What a line over a face met.
struct Met {
    edge: usize,
    /// The triangle of the face at that edge.
    tri: usize,
    width: f64,
    middle: Vec3,
}

/// The widths found for one strip.
#[derive(Default)]
struct Strip {
    /// Width, middle, and length of the edge the line stands for.
    lines: Vec<(f64, Vec3, f64)>,
    points: BTreeSet<usize>,
    tags: BTreeSet<u32>,
}

fn root(of: &mut [usize], mut i: usize) -> usize {
    while of[i] != i {
        of[i] = of[of[i]];
        i = of[i];
    }
    i
}

fn join(of: &mut [usize], i: usize, j: usize) {
    let (a, b) = (root(of, i), root(of, j));
    of[a.max(b)] = a.min(b);
}

struct Faces<'a> {
    s: &'a TriSurface,
    normals: Vec<Vec3>,
    edges: Vec<Edge>,
    /// The edge opposite to each corner of each triangle.
    sides: Vec<[usize; 3]>,
    limit: f64,
    bounds: Bounds,
}

impl Faces<'_> {
    fn new(s: &TriSurface, bounds: Bounds, limit: f64, cos_sharp: f64) -> Faces<'_> {
        let normal = |t: &[usize; 3]| {
            let [a, b, c] = t.map(|v| s.points[v]);
            let n = cross(sub(b, a), sub(c, a));
            if norm(n) > 0.0 {
                unit(n)
            } else {
                ZERO
            }
        };
        let normals: Vec<Vec3> = s.tris.iter().map(normal).collect();
        let mut sides = vec![[0; 3]; s.tris.len()];
        let mut edges = Vec::new();
        for ((a, b), uses) in edge_groups(&s.tris) {
            for &(t, _) in &uses {
                let k = s.tris[t].iter().position(|&v| v != a && v != b).unwrap_or(0);
                sides[t][k] = edges.len();
            }
            let tris = match uses[..] {
                [(t, _), (u, _)] if t != u => Some([t, u]),
                _ => None,
            };
            let (mut sharp, mut outward) = (true, false);
            if let Some([t, u]) = tris {
                let (n, m) = (normals[t], normals[u]);
                sharp = n != ZERO && m != ZERO && dot(n, m) < cos_sharp;
                let far = s.tris[u].iter().find(|&&v| v != a && v != b).copied().unwrap_or(a);
                outward = dot(n, sub(s.points[far], s.points[a])) < 0.0;
            }
            edges.push(Edge {
                ends: (a, b),
                tris,
                sharp,
                outward,
            });
        }
        Faces {
            s,
            normals,
            edges,
            sides,
            limit,
            bounds,
        }
    }

    fn length(&self, e: usize) -> f64 {
        let (a, b) = self.edges[e].ends;
        norm(sub(self.s.points[b], self.s.points[a]))
    }

    /// The direction in the plane of triangle `t`, square to its edge `e`, that leaves the triangle there.
    fn out(&self, t: usize, e: usize) -> Vec3 {
        let (a, b) = self.edges[e].ends;
        let p = |v: usize| self.s.points[v];
        let m = unit(cross(sub(p(b), p(a)), self.normals[t]));
        let k = self.sides[t].iter().position(|&x| x == e).unwrap_or(0);
        if dot(m, sub(p(self.s.tris[t][k]), p(a))) > 0.0 {
            scale(m, -1.0)
        } else {
            m
        }
    }

    /// The line from `p` on the edge `from` over the face of triangle `t`, square to the edge, to the next sharp edge (D1).
    fn walk(&self, p: Vec3, from: usize, t: usize) -> Option<Met> {
        let (mut at, mut e, mut t, mut way) = (p, from, t, 0.0);
        let mut d = scale(self.out(t, e), -1.0);
        let mut path = vec![(0.0, p)];
        // a line can pass many small triangles, but not without end
        for _ in 0..10_000 {
            let (mut next, mut step) = (None, f64::INFINITY);
            for &f in self.sides[t].iter().filter(|&&f| f != e) {
                let m = self.out(t, f);
                let rate = dot(d, m);
                if rate > 1e-12 {
                    let gap = dot(sub(self.s.points[self.edges[f].ends.0], at), m).max(0.0);
                    if gap / rate < step {
                        (next, step) = (Some((f, m, rate)), gap / rate);
                    }
                }
            }
            let (f, m, rate) = next?;
            at = add(at, scale(d, step));
            way += step;
            path.push((way, at));
            if way > self.limit {
                return None;
            }
            let g = &self.edges[f];
            if g.sharp {
                if g.tris.is_none() || rate < PARALLEL_DEG.to_radians().cos() {
                    return None;
                }
                let i = path.partition_point(|q| q.0 < 0.5 * way).max(1);
                let ((l, a), (r, b)) = (path[i - 1], path[i]);
                let share = if r > l { (0.5 * way - l) / (r - l) } else { 0.0 };
                return Some(Met {
                    edge: f,
                    tri: t,
                    width: way,
                    middle: add(a, scale(sub(b, a), share)),
                });
            }
            let [t0, t1] = g.tris?;
            let u = if t0 == t { t1 } else { t0 };
            if self.normals[u] == ZERO {
                return None;
            }
            // unfold: the part along the edge stays, the part across goes on in the next triangle
            let along = sub(d, scale(m, rate));
            d = unit(sub(along, scale(self.out(u, f), rate)));
            (t, e) = (u, f);
        }
        None
    }

    /// The triangle on the other side of edge `e`.
    fn beyond(&self, e: usize, t: usize) -> usize {
        self.edges[e].tris.map_or(t, |[a, b]| if a == t { b } else { a })
    }

    fn kind(&self, (e, t): (usize, usize), met: &Met) -> NarrowKind {
        let outward = self.edges[e].outward;
        if outward != self.edges[met.edge].outward {
            return NarrowKind::Ledge;
        }
        let (n, m) = (self.beyond(e, t), self.beyond(met.edge, met.tri));
        if dot(self.normals[n], self.normals[m]) >= -OPPOSITE_DEG.to_radians().cos() {
            NarrowKind::Bevel
        } else if outward == (self.bounds == Bounds::Part) {
            NarrowKind::Thickness
        } else {
            NarrowKind::Groove
        }
    }

    /// The strips, by kind (D1, D3).
    fn strips(&self) -> Vec<(NarrowKind, Strip)> {
        // the face of each triangle
        let mut face: Vec<usize> = (0..self.s.tris.len()).collect();
        for e in self.edges.iter().filter(|e| !e.sharp) {
            if let Some([t, u]) = e.tris {
                join(&mut face, t, u);
            }
        }
        // a side is an edge as the border of a face; both sides of a strip and sides that follow each other are one place
        let mut number: BTreeMap<(usize, NarrowKind, usize), usize> = BTreeMap::new();
        let mut same: Vec<usize> = Vec::new();
        let mut lines = Vec::new();
        for (e, edge) in self.edges.iter().enumerate().filter(|(_, e)| e.sharp) {
            let Some(tris) = edge.tris else { continue };
            let l = self.length(e);
            let n = (2.0 * l / self.limit).ceil().clamp(1.0, MAX_SAMPLES) as usize;
            let (a, b) = (self.s.points[edge.ends.0], self.s.points[edge.ends.1]);
            for t in tris {
                for i in 0..n {
                    let p = add(a, scale(sub(b, a), (i as f64 + 0.5) / n as f64));
                    let Some(met) = self.walk(p, e, t) else { continue };
                    let kind = self.kind((e, t), &met);
                    let f = root(&mut face, t);
                    let [i, j] = [e, met.edge].map(|e| {
                        *number.entry((f, kind, e)).or_insert_with(|| {
                            same.push(same.len());
                            same.len() - 1
                        })
                    });
                    join(&mut same, i, j);
                    lines.push((i, t, (met.width, met.middle, l / n as f64)));
                }
            }
        }
        let mut at: BTreeMap<(usize, NarrowKind, usize), usize> = BTreeMap::new();
        for (&(f, kind, e), &i) in &number {
            let (a, b) = self.edges[e].ends;
            for v in [a, b] {
                let j = *at.entry((f, kind, v)).or_insert(i);
                join(&mut same, i, j);
            }
        }
        let mut strips: BTreeMap<usize, (NarrowKind, Strip)> = BTreeMap::new();
        for (&(_, kind, e), &i) in &number {
            let (a, b) = self.edges[e].ends;
            let strip = strips.entry(root(&mut same, i)).or_insert((kind, Strip::default()));
            strip.1.points.extend([a, b]);
        }
        for (i, t, line) in lines {
            if let Some((_, s)) = strips.get_mut(&root(&mut same, i)) {
                s.lines.push(line);
                s.tags.insert(self.s.tags[t]);
            }
        }
        strips.into_values().collect()
    }

    /// The sharp lines between two corners that are at most the limit long: their edges (D4).
    fn short_lines(&self, cos_sharp: f64) -> Vec<Vec<usize>> {
        let mut at: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (i, e) in self.edges.iter().enumerate().filter(|(_, e)| e.sharp) {
            at.entry(e.ends.0).or_default().push(i);
            at.entry(e.ends.1).or_default().push(i);
        }
        let far = |e: usize, v: usize| {
            let (a, b) = self.edges[e].ends;
            a + b - v
        };
        let corner = |v: usize| match at[&v][..] {
            [e, f] => {
                let d = |e: usize| unit(sub(self.s.points[far(e, v)], self.s.points[v]));
                -dot(d(e), d(f)) < cos_sharp
            }
            _ => true,
        };
        let mut lines = Vec::new();
        for &v in at.keys().filter(|&&v| corner(v)) {
            for &first in &at[&v] {
                let (mut e, mut w, mut line, mut long) = (first, far(first, v), vec![first], self.length(first));
                while long <= self.limit && !corner(w) {
                    e = at[&w].iter().copied().find(|&f| f != e).unwrap_or(e);
                    w = far(e, w);
                    line.push(e);
                    long += self.length(e);
                }
                // each line is met from both ends
                if long <= self.limit && (v, first) <= (w, e) {
                    lines.push(line);
                }
            }
        }
        lines
    }

    /// The short edges that are not the end of a strip; those that touch are one place.
    fn short_places(&self, strips: &[(NarrowKind, Strip)], cos_sharp: f64) -> Vec<(Strip, f64)> {
        let ends = |line: &[usize]| {
            let mut count: BTreeMap<usize, usize> = BTreeMap::new();
            for &e in line {
                *count.entry(self.edges[e].ends.0).or_default() += 1;
                *count.entry(self.edges[e].ends.1).or_default() += 1;
            }
            count.into_iter().filter(|c| c.1 == 1).map(|c| c.0).collect::<Vec<_>>()
        };
        let mut lines = self.short_lines(cos_sharp);
        lines.retain(|l| {
            let v = ends(l);
            !strips.iter().any(|(_, s)| v.iter().all(|p| s.points.contains(p)))
        });
        let mut same: Vec<usize> = (0..lines.len()).collect();
        let mut at: BTreeMap<usize, usize> = BTreeMap::new();
        for (i, l) in lines.iter().enumerate() {
            for v in ends(l) {
                let j = *at.entry(v).or_insert(i);
                join(&mut same, i, j);
            }
        }
        let mut places: BTreeMap<usize, (Strip, f64)> = BTreeMap::new();
        for (i, l) in lines.iter().enumerate() {
            let (place, sum) = places.entry(root(&mut same, i)).or_default();
            let long: f64 = l.iter().map(|&e| self.length(e)).sum();
            let (a, b) = self.edges[l[l.len() / 2]].ends;
            let middle = scale(add(self.s.points[a], self.s.points[b]), 0.5);
            place.lines.push((long, middle, long));
            *sum += long;
            let beside = l.iter().filter_map(|&e| self.edges[e].tris).flatten();
            place.tags.extend(beside.map(|t| self.s.tags[t]));
        }
        places.into_values().collect()
    }
}

/// The places of `s` that are at most [`SHARE`] of the cell size `size` wide. An edge is sharp when the surface turns there by
/// more than `feature_angle_deg`; `names` has the name of each tag.
pub fn narrow_places(s: &TriSurface, names: &[String], bounds: Bounds, size: f64, feature_angle_deg: f64) -> Narrow {
    let limit = SHARE * size;
    let mut found = Narrow {
        size,
        limit,
        total: 0,
        places: Vec::new(),
    };
    if !(limit > 0.0 && limit.is_finite()) {
        return found;
    }
    let cos_sharp = feature_angle_deg.to_radians().cos();
    let faces = Faces::new(s, bounds, limit, cos_sharp);
    let strips = faces.strips();
    let short = faces.short_places(&strips, cos_sharp);
    let mut add_place = |kind, strip: &Strip, length| {
        let least = strip.lines.iter().map(|l| l.0).fold(f64::INFINITY, f64::min);
        // among equal widths the one nearest to the middle of them
        let equal: Vec<Vec3> = strip
            .lines
            .iter()
            .filter(|l| l.0 <= least * (1.0 + 1e-9))
            .map(|l| l.1)
            .collect();
        let middle = scale(equal.iter().fold(ZERO, |a, &b| add(a, b)), 1.0 / equal.len() as f64);
        let off = |p: &Vec3| norm(sub(*p, middle));
        let at = equal.iter().copied().min_by(|a, b| off(a).total_cmp(&off(b)));
        let name = |t: &u32| names.get(*t as usize).cloned().unwrap_or_else(|| t.to_string());
        found.places.push(NarrowPlace {
            kind,
            width: least,
            at: at.unwrap_or(middle),
            length,
            groups: strip.tags.iter().map(name).collect(),
        });
    };
    for (kind, strip) in &strips {
        // both sides have been walked from
        add_place(*kind, strip, 0.5 * strip.lines.iter().map(|l| l.2).sum::<f64>());
    }
    for (place, length) in &short {
        add_place(NarrowKind::Edge, place, *length);
    }
    found.total = found.places.len();
    found.places.sort_by(|p, q| {
        (!p.warns(), p.width)
            .partial_cmp(&(!q.warns(), q.width))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    found.places.truncate(MAX_PLACES);
    found
}
