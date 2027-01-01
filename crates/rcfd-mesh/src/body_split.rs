//! Splitting a body of tetrahedra along surfaces (F-1770, ADR 1826): after [`split`] no edge of the body goes through a
//! surface, so each cell lies on one side and the faces between the sides lie on the surfaces.
//!
//! One surface after the other: nodes near it are moved onto it, every edge that still goes through it gets a node there
//! and the cells around the edge are halved, which takes away one such edge and makes none. Then the worst cells are
//! repaired. The outside of the body, its named faces and the faces to other bodies keep their shape.

use crate::box_tree::BoxTree;
use crate::remesh::mean_ratio;
use crate::surface::TriSurface;
use crate::surface_remesh::closest_on_triangle;
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, unit, Vec3};
use rcfd_core::{Error, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// A node this near to a surface lies on it, as a part of the shortest edge at the node (ADR 1826 D3).
pub const ON_SURFACE: f64 = 1e-4;
/// A node is moved onto the surface if one of its edges is cut within this part of its length from it (D4).
const NEAR: f64 = 0.35;
/// A move onto the surface leaves no cell below this, or below what it had (D4).
const MOVE_QUALITY: f64 = 0.15;
/// Cells below this are repaired (D6).
const REPAIR_BELOW: f64 = 0.25;
/// Rounds of the repair (D6).
const REPAIR_ROUNDS: usize = 8;
/// A changed cell below this calls for another try, in which the cut goes through its nodes near by (D19).
const AGAIN: f64 = 0.1;
/// The farthest such a node may be from the surface, as a part of its shortest edge in the mesh as given (D19).
pub const FAR: f64 = 0.25;
/// In such a try an edge may collapse into a node this near to the surface, as a part of its length (D19).
const JOIN: f64 = 0.05;
/// Tries after the first (D19).
const TRIES: usize = 8;
/// Two faces nearer than this (sine of the angle) lie in one plane (D5).
const FLAT: f64 = 1e-4;

const FACE: [[usize; 3]; 4] = [[1, 2, 3], [0, 3, 2], [0, 1, 3], [0, 2, 1]];
const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];

fn sorted(mut f: [usize; 3]) -> [usize; 3] {
    f.sort_unstable();
    f
}

fn pair(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}

/// A closed triangle surface with its signed distance.
#[derive(Debug, Clone)]
pub struct ClosedSurface {
    surface: TriSurface,
    tree: BoxTree,
    faces: Vec<Vec3>,
    edges: HashMap<(usize, usize), Vec3>,
    points: Vec<Vec3>,
}

impl ClosedSurface {
    /// Refuses a surface that is not closed or whose triangles do not turn the same way.
    pub fn new(surface: TriSurface) -> Result<Self> {
        let mut ways: BTreeMap<(usize, usize), i64> = BTreeMap::new();
        let mut count: BTreeMap<(usize, usize), usize> = BTreeMap::new();
        let (mut faces, mut edges, mut points) = (Vec::new(), HashMap::new(), vec![[0.0; 3]; surface.points.len()]);
        let mut volume = 0.0;
        for t in &surface.tris {
            let p = t.map(|i| surface.points[i]);
            let n = unit(cross(sub(p[1], p[0]), sub(p[2], p[0])));
            volume += dot(p[0], cross(p[1], p[2])) / 6.0;
            faces.push(n);
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *ways.entry(pair(a, b)).or_default() += if a < b { 1 } else { -1 };
                *count.entry(pair(a, b)).or_default() += 1;
                let e = edges.entry(pair(a, b)).or_insert([0.0; 3]);
                *e = add(*e, n);
                let (u, v) = (unit(sub(p[(k + 1) % 3], p[k])), unit(sub(p[(k + 2) % 3], p[k])));
                points[a] = add(points[a], scale(n, dot(u, v).clamp(-1.0, 1.0).acos()));
            }
        }
        let open = count.iter().filter(|(e, &n)| n != 2 || ways[e] != 0).count();
        if open > 0 || surface.tris.is_empty() {
            return Err(Error::Mesh(format!(
                "the surface is not closed: {open} of its edges do not join two triangles that turn the same way"
            )));
        }
        if volume < 0.0 {
            for n in faces.iter_mut().chain(edges.values_mut()).chain(points.iter_mut()) {
                *n = scale(*n, -1.0);
            }
        }
        let corner = |i: usize| surface.tris[i].map(|k| surface.points[k]);
        let tree = BoxTree::new((0..surface.tris.len()).collect(), |i| {
            let p = corner(i);
            let of = |f: fn(f64, f64) -> f64| [0, 1, 2].map(|k| f(f(p[0][k], p[1][k]), p[2][k]));
            (of(f64::min), of(f64::max))
        });
        Ok(ClosedSurface {
            surface,
            tree,
            faces,
            edges,
            points,
        })
    }

    /// The signed distance of `p`, below 0 inside, and the direction in which it grows.
    fn distance(&self, p: Vec3) -> (f64, Vec3) {
        let (d2, i, (q, w)) = self
            .tree
            .nearest(p, f64::INFINITY, |i| {
                let [a, b, c] = self.surface.tris[i].map(|k| self.surface.points[k]);
                let (q, w) = closest_on_triangle(p, a, b, c);
                let d = sub(p, q);
                (dot(d, d), (q, w))
            })
            .expect("a closed surface has triangles");
        let t = self.surface.tris[i];
        let inner: Vec<usize> = (0..3).filter(|&k| w[k] > 1e-12).collect();
        let n = match inner[..] {
            [a] => self.points[t[a]],
            [a, b] => self.edges[&pair(t[a], t[b])],
            _ => self.faces[i],
        };
        let (d, away) = (d2.sqrt(), sub(p, q));
        if d <= 1e-14 * norm(p) {
            return (0.0, self.faces[i]);
        }
        let side = if dot(away, n) < 0.0 { -1.0 } else { 1.0 };
        (side * d, scale(away, side / d))
    }
}

/// A surface along which a body is split; the new body lies where [`CutSurface::value`] is below 0.
#[derive(Debug, Clone)]
pub enum CutSurface {
    /// Through `origin`; the new body is on the side the unit vector `normal` points to.
    Plane {
        /// A point of the plane.
        origin: Vec3,
        /// Unit normal, into the new body.
        normal: Vec3,
    },
    /// Around the line through `origin` along the unit vector `axis`; the new body is inside.
    Cylinder {
        /// A point of the axis.
        origin: Vec3,
        /// Unit vector along the axis.
        axis: Vec3,
        /// Radius.
        radius: f64,
    },
    /// The new body is inside.
    Closed(Box<ClosedSurface>),
}

impl CutSurface {
    /// The signed distance, below 0 on the side of the new body, and its gradient.
    pub fn distance(&self, p: Vec3) -> (f64, Vec3) {
        match self {
            CutSurface::Plane { origin, normal } => (-dot(sub(p, *origin), *normal), scale(*normal, -1.0)),
            CutSurface::Cylinder { origin, axis, radius } => {
                let d = sub(p, *origin);
                let r = sub(d, scale(*axis, dot(d, *axis)));
                let l = norm(r);
                (l - radius, if l > 0.0 { scale(r, 1.0 / l) } else { [0.0; 3] })
            }
            CutSurface::Closed(s) => s.distance(p),
        }
    }

    /// The signed distance alone.
    pub fn value(&self, p: Vec3) -> f64 {
        self.distance(p).0
    }
}

/// The nearest way from `x` onto all `surfaces`, moving only at right angles to `normals`; `None` if there is none.
/// `size` is the length of the edges around.
pub fn onto(x: Vec3, surfaces: &[&CutSurface], normals: &[Vec3], size: f64) -> Option<Vec3> {
    let mut y = x;
    for _ in 0..40 {
        let rows = normals.iter().map(|&n| (dot(sub(y, x), n), n));
        let rows: Vec<(f64, Vec3)> = rows.chain(surfaces.iter().map(|s| s.distance(y))).collect();
        if rows.iter().all(|r| r.0.abs() <= 1e-13 * size) {
            return Some(y);
        }
        // the shortest step that solves the rows one after the other
        let (mut step, mut base): (Vec3, Vec<Vec3>) = ([0.0; 3], Vec::new());
        for (v, g) in rows {
            let mut d = g;
            for b in &base {
                d = sub(d, scale(*b, dot(g, *b)));
            }
            let l2 = dot(d, d);
            if l2 > 1e-6 {
                step = add(step, scale(d, (-v - dot(g, step)) / l2));
                base.push(scale(d, 1.0 / l2.sqrt()));
            }
        }
        y = add(y, step);
    }
    let near = |s: &&CutSurface| s.value(y).abs() <= 1e-11 * size;
    let held = |n: &Vec3| dot(sub(y, x), *n).abs() <= 1e-11 * size;
    (surfaces.iter().all(near) && normals.iter().all(held)).then_some(y)
}

/// An edge that goes through a surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Through {
    /// Its number in the list of surfaces.
    pub surface: usize,
    /// The place of the node of the edge that is nearer to the surface.
    pub at: Vec3,
    /// How far that node is from the surface.
    pub distance: f64,
}

/// Whether a cell whose nodes have these values lies wholly behind one of the planes: no other surface splits it (D16).
fn behind(surfaces: &[CutSurface], nodes: &[usize], reach: impl Fn(usize) -> f64, points: &[Vec3]) -> bool {
    let planes = surfaces.iter().filter(|s| matches!(s, CutSurface::Plane { .. }));
    planes
        .into_iter()
        .any(|s| nodes.iter().all(|&n| s.value(points[n]) >= -reach(n)))
}

/// The side of each cell if no edge of a cell goes through a surface, `true` for the new body, else the worst place
/// (D3). `cells` gives the corners and the edges, as positions in the corners, of every cell of the body; `near[n]` is how
/// far node `n` may be from a surface and still lie on it.
pub fn sides(
    points: &[Vec3],
    near: &[f64],
    cells: &[&[usize]],
    edges: &[[usize; 2]],
    surfaces: &[CutSurface],
) -> std::result::Result<Vec<bool>, Through> {
    let kept = |c: &&[usize]| !behind(surfaces, c, |n| near[n], points);
    let mut inside: Vec<bool> = cells.iter().map(kept).collect();
    let mut worst: Option<Through> = None;
    for (k, s) in surfaces.iter().enumerate() {
        let mut value: HashMap<usize, f64> = HashMap::new();
        for (c, cell) in cells.iter().enumerate().filter(|(c, _)| inside[*c]).collect::<Vec<_>>() {
            let v: Vec<f64> = cell
                .iter()
                .map(|&n| {
                    *value.entry(n).or_insert_with(|| {
                        let v = s.value(points[n]);
                        if v.abs() <= near[n] {
                            0.0
                        } else {
                            v
                        }
                    })
                })
                .collect();
            for &[a, b] in edges {
                if v[a] * v[b] < 0.0 {
                    let n = if v[a].abs() < v[b].abs() { a } else { b };
                    if worst.map_or(true, |w| v[n].abs() > w.distance) {
                        worst = Some(Through {
                            surface: k,
                            at: points[cell[n]],
                            distance: v[n].abs(),
                        });
                    }
                }
            }
            inside[c] = match v.iter().copied().find(|v| *v != 0.0) {
                Some(v) => v < 0.0,
                None => s.value(middle(cell.iter().map(|&n| points[n]))) < 0.0,
            };
        }
    }
    worst.map_or(Ok(inside), Err)
}

fn middle(p: impl ExactSizeIterator<Item = Vec3>) -> Vec3 {
    let n = p.len() as f64;
    scale(p.fold([0.0; 3], add), 1.0 / n)
}

/// Tetrahedra, some of which are the body to split.
#[derive(Debug, Clone, Default)]
pub struct Tets {
    /// The corner nodes.
    pub points: Vec<Vec3>,
    /// The cells, positively oriented.
    pub cells: Vec<[usize; 4]>,
    /// The group of each cell, any number; faces between two groups keep their shape.
    pub body: Vec<usize>,
    /// Named faces by their sorted nodes, each with the number of its name.
    pub faces: BTreeMap<[usize; 3], usize>,
    /// How far the middle node of an edge lies from the middle of its ends; an edge that is not here is straight.
    pub bends: HashMap<(usize, usize), Vec3>,
}

/// What [`split`] gives.
#[derive(Debug, Clone, Default)]
pub struct Split {
    /// The mesh after it. Nodes that no cell uses any more are still in the list.
    pub mesh: Tets,
    /// The cells of the new body.
    pub inside: Vec<bool>,
    /// The quality that the cell of the old mesh had from which each cell comes.
    pub before: Vec<f64>,
    /// Cells at a node that was moved or made.
    pub changed: Vec<bool>,
    /// The cut goes through nodes that are off the surfaces (D19).
    pub bent: bool,
    /// The surfaces each node counts as on.
    pub on: Vec<BTreeSet<usize>>,
    /// Nodes moved onto a surface.
    pub moved: usize,
    /// Edges cut.
    pub cut: usize,
    /// Steps of the repair.
    pub repaired: usize,
}

struct Work<'a> {
    m: Tets,
    alive: Vec<bool>,
    inside: Vec<bool>,
    before: Vec<f64>,
    star: Vec<Vec<usize>>,
    /// The surfaces each node lies on, by their numbers.
    on: Vec<BTreeSet<usize>>,
    touched: Vec<bool>,
    /// The nodes that a cut goes through, with the surface of the cut (D19).
    bent: &'a BTreeSet<(usize, usize)>,
    surfaces: &'a [CutSurface],
}

impl Work<'_> {
    fn at(&self, c: &[usize; 4]) -> [Vec3; 4] {
        c.map(|n| self.m.points[n])
    }

    fn quality(&self, c: &[usize; 4]) -> f64 {
        mean_ratio(&self.at(c))
    }

    /// The quality of `c` with node `v` at `x`.
    fn quality_with(&self, c: &[usize; 4], v: usize, x: Vec3) -> f64 {
        mean_ratio(&c.map(|n| if n == v { x } else { self.m.points[n] }))
    }

    fn worst(&self, v: usize) -> f64 {
        let q = self.star[v].iter().map(|&c| self.quality(&self.m.cells[c]));
        q.fold(f64::INFINITY, f64::min)
    }

    fn worst_with(&self, v: usize, x: Vec3) -> f64 {
        let q = self.star[v].iter().map(|&c| self.quality_with(&self.m.cells[c], v, x));
        q.fold(f64::INFINITY, f64::min)
    }

    fn neighbours(&self, v: usize) -> BTreeSet<usize> {
        let all = self.star[v].iter().flat_map(|&c| self.m.cells[c]);
        all.filter(|&n| n != v).collect()
    }

    fn size(&self, v: usize) -> f64 {
        let l = self.neighbours(v).into_iter();
        l.map(|n| norm(sub(self.m.points[n], self.m.points[v])))
            .fold(f64::INFINITY, f64::min)
    }

    fn add(&mut self, c: [usize; 4], like: usize) {
        for n in c {
            self.star[n].push(self.m.cells.len());
        }
        self.m.cells.push(c);
        self.m.body.push(self.m.body[like]);
        self.inside.push(self.inside[like]);
        self.before.push(self.before[like]);
        self.alive.push(true);
    }

    fn take(&mut self, c: usize) {
        for n in self.m.cells[c] {
            self.star[n].retain(|&x| x != c);
        }
        self.alive[c] = false;
    }

    /// The faces at `v` whose shape is to stay: of one cell, between two bodies, or named. With `sides` also those
    /// between the new body and the rest.
    fn kept_faces(&self, v: usize, sides: bool) -> Vec<[usize; 3]> {
        let mut seen: BTreeMap<[usize; 3], (usize, usize)> = BTreeMap::new();
        let mut kept = BTreeSet::new();
        for &c in &self.star[v] {
            let cell = self.m.cells[c];
            for f in FACE.map(|f| sorted(f.map(|k| cell[k]))) {
                if !f.contains(&v) {
                    continue;
                }
                let e = seen.entry(f).or_insert((0, c));
                e.0 += 1;
                let other = self.m.body[e.1] != self.m.body[c] || (sides && self.inside[e.1] != self.inside[c]);
                if other || self.m.faces.contains_key(&f) {
                    kept.insert(f);
                }
            }
        }
        kept.extend(seen.iter().filter(|(_, e)| e.0 == 1).map(|(f, _)| *f));
        kept.into_iter().collect()
    }

    fn normal(&self, f: &[usize; 3]) -> Vec3 {
        let p = f.map(|n| self.m.points[n]);
        unit(cross(sub(p[1], p[0]), sub(p[2], p[0])))
    }

    /// The directions in which `v` must not move, so that the kept faces stay as they are (D5).
    fn held(&self, v: usize) -> Vec<Vec3> {
        let faces = self.kept_faces(v, false);
        let mut out: Vec<Vec3> = faces.iter().map(|f| self.normal(f)).collect();
        // the border between two names is a line
        for (i, f) in faces.iter().enumerate() {
            for g in &faces[i + 1..] {
                if self.m.faces.get(f) == self.m.faces.get(g) {
                    continue;
                }
                if let Some(&w) = f.iter().find(|n| **n != v && g.contains(n)) {
                    let e = unit(sub(self.m.points[w], self.m.points[v]));
                    out.push(unit(cross(self.normal(f), e)));
                }
            }
        }
        // an orthogonal base of them
        let mut base: Vec<Vec3> = Vec::new();
        for n in out {
            let rest = base.iter().fold(n, |r, b| sub(r, scale(*b, dot(n, *b))));
            if norm(rest) > FLAT && base.len() < 3 {
                base.push(unit(rest));
            }
        }
        base
    }

    /// The place on surface `k`, and on all those `v` lies on, to which `v` can go.
    fn place_on(&self, v: usize, k: Option<usize>) -> Option<Vec3> {
        let held = self.held(v);
        if held.len() == 3 {
            return None;
        }
        let on: Vec<&CutSurface> = self.on[v].iter().copied().chain(k).map(|i| &self.surfaces[i]).collect();
        onto(self.m.points[v], &on, &held, self.size(v))
    }

    fn bend(&self, a: usize, b: usize) -> Vec3 {
        self.m.bends.get(&pair(a, b)).copied().unwrap_or([0.0; 3])
    }

    fn set_bend(&mut self, a: usize, b: usize, d: Vec3) {
        if d != [0.0; 3] {
            self.m.bends.insert(pair(a, b), d);
        }
    }

    /// Cuts the edge at surface `k` and halves the cells around it (D4 b).
    fn halve(&mut self, a: usize, b: usize, k: usize) -> Result<()> {
        let (pa, pb, bend) = (self.m.points[a], self.m.points[b], self.bend(a, b));
        let along = |t: f64| add(add(pa, scale(sub(pb, pa), t)), scale(bend, 4.0 * t * (1.0 - t)));
        let s = &self.surfaces[k];
        let first = s.value(pa);
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..60 {
            let t = 0.5 * (lo + hi);
            if s.value(along(t)) * first > 0.0 {
                lo = t;
            } else {
                hi = t;
            }
        }
        let t = 0.5 * (lo + hi);
        let around: Vec<usize> = self.star[a]
            .iter()
            .copied()
            .filter(|c| self.m.cells[*c].contains(&b))
            .collect();
        let swap = |c: [usize; 4], old: usize, new: usize| c.map(|n| if n == old { new } else { n });
        let worst = |w: &Self, x: Vec3| {
            let q = around.iter().flat_map(|&c| {
                let c = w.m.cells[c];
                [w.quality_with(&c, a, x), w.quality_with(&c, b, x)]
            });
            q.fold(f64::INFINITY, f64::min)
        };
        // on the surfaces of both ends too, if the edge lies in them and that leaves the cells whole
        let chord = along(t);
        let between = around.iter().any(|&c| self.inside[c]) && around.iter().any(|&c| !self.inside[c]);
        let both = self.on[a].intersection(&self.on[b]).copied().filter(|_| between);
        let both: BTreeSet<usize> = both.collect();
        let mut on = BTreeSet::from([k]);
        let mut x = chord;
        if !both.is_empty() {
            let list: Vec<&CutSurface> = both.iter().chain([&k]).map(|&i| &self.surfaces[i]).collect();
            let outside: Vec<Vec3> = self
                .kept_faces(a, false)
                .iter()
                .filter(|f| f.contains(&b))
                .map(|f| self.normal(f))
                .collect();
            if let Some(y) = onto(chord, &list, &outside, norm(sub(pa, pb))).filter(|&y| worst(self, y) > 0.0) {
                x = y;
                on.extend(both);
            }
        }
        if worst(self, x) <= 0.0 {
            return Err(Error::Mesh(format!(
                "the cells around the edge from {pa:?} to {pb:?} cannot be cut"
            )));
        }
        let v = self.m.points.len();
        self.m.points.push(x);
        self.star.push(Vec::new());
        self.on.push(on);
        self.touched.push(true);
        let ring: BTreeSet<usize> = around
            .iter()
            .flat_map(|&c| self.m.cells[c])
            .filter(|n| *n != a && *n != b)
            .collect();
        if !self.m.bends.is_empty() {
            for &c in &ring {
                let d = add(scale(self.bend(b, c), t), scale(self.bend(a, c), 1.0 - t));
                self.set_bend(v, c, sub(d, scale(bend, t * (1.0 - t))));
            }
            self.set_bend(a, v, scale(bend, t * t));
            self.set_bend(v, b, scale(bend, (1.0 - t) * (1.0 - t)));
            self.m.bends.remove(&pair(a, b));
        }
        for &c in &ring {
            if let Some(name) = self.m.faces.remove(&sorted([a, b, c])) {
                self.m.faces.insert(sorted([a, v, c]), name);
                self.m.faces.insert(sorted([v, b, c]), name);
            }
        }
        for c in around {
            let cell = self.m.cells[c];
            self.add(swap(cell, a, v), c);
            self.add(swap(cell, b, v), c);
            self.take(c);
        }
        Ok(())
    }

    /// The edges of the new body, as far as it is known, that go through surface `k`.
    fn through(&self, k: usize, value: &mut Vec<f64>) -> Vec<(usize, usize)> {
        for n in value.len()..self.m.points.len() {
            value.push(self.surfaces[k].value(self.m.points[n]));
        }
        let v = |n: usize| if self.on[n].contains(&k) { 0.0 } else { value[n] };
        let mut out = BTreeSet::new();
        for (c, cell) in self.m.cells.iter().enumerate() {
            if !self.alive[c] || !self.inside[c] {
                continue;
            }
            for (a, b) in EDGES.map(|(a, b)| (cell[a], cell[b])) {
                if v(a) * v(b) < 0.0 {
                    out.insert(pair(a, b));
                }
            }
        }
        out.into_iter().collect()
    }

    /// One surface (D4).
    fn pass(&mut self, k: usize) -> Result<(usize, usize)> {
        let mut nodes = BTreeSet::new();
        for (c, cell) in self.m.cells.iter().enumerate() {
            if self.alive[c] && self.inside[c] {
                nodes.extend(cell.iter().copied());
            }
        }
        let mut value: Vec<f64> = self.m.points.iter().map(|&p| self.surfaces[k].value(p)).collect();
        let near: Vec<usize> = nodes
            .into_iter()
            .filter(|&n| value[n].abs() <= ON_SURFACE * self.size(n))
            .collect();
        for &n in &near {
            self.on[n].insert(k);
        }
        let edges = self.through(k, &mut value);
        if !edges.is_empty() {
            for &n in &near {
                if let Some(x) = self.place_on(n, Some(k)).filter(|&x| self.worst_with(n, x) > 0.0) {
                    self.m.points[n] = x;
                }
            }
        }
        // (a) the near nodes
        let mut part: BTreeMap<usize, f64> = BTreeMap::new();
        for &(a, b) in &edges {
            let t = value[a].abs() / (value[a].abs() + value[b].abs());
            for (n, t) in [(a, t), (b, 1.0 - t)] {
                let e = part.entry(n).or_insert(1.0);
                *e = e.min(t);
            }
        }
        let mut order: Vec<(f64, usize)> = part.into_iter().filter(|p| p.1 <= NEAR).map(|(n, t)| (t, n)).collect();
        order.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
        let mut moved = 0;
        for (_, n) in order {
            let cells = self.star[n]
                .iter()
                .filter(|c| self.inside[**c])
                .flat_map(|&c| self.m.cells[c]);
            if !cells
                .into_iter()
                .any(|o| !self.on[o].contains(&k) && value[o] * value[n] < 0.0)
            {
                continue;
            }
            let Some(x) = self.place_on(n, Some(k)) else { continue };
            // not from behind a plane to its front, where the cells behind it would be cut by the surfaces before (D16)
            let (p, reach) = (self.m.points[n], ON_SURFACE * self.size(n));
            let planes = self.surfaces.iter().filter(|s| matches!(s, CutSurface::Plane { .. }));
            if planes.into_iter().any(|s| s.value(p) >= -reach && s.value(x) < -reach) {
                continue;
            }
            if self.worst_with(n, x) >= self.worst(n).min(MOVE_QUALITY) {
                self.m.points[n] = x;
                self.on[n].insert(k);
                self.touched[n] = true;
                moved += 1;
            }
        }
        // a node that the cut goes through, although it cannot move onto the surface (D19)
        let ends: BTreeSet<usize> = self.through(k, &mut value).iter().flat_map(|e| [e.0, e.1]).collect();
        for n in ends {
            if self.bent.contains(&(n, k)) {
                self.on[n].insert(k);
                self.touched[n] = true;
            }
        }
        // (b) the edges that are left, the longest first
        let length = |w: &Self, e: &(usize, usize)| norm(sub(w.m.points[e.0], w.m.points[e.1]));
        let mut left: Vec<(f64, (usize, usize))> = self
            .through(k, &mut value)
            .into_iter()
            .map(|e| (length(self, &e), e))
            .collect();
        left.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)));
        for (_, (a, b)) in &left {
            self.halve(*a, *b, k)?;
        }
        if let Some((a, b)) = self.through(k, &mut value).first() {
            return Err(Error::Mesh(format!(
                "the edge from {:?} to {:?} still goes through a surface",
                self.m.points[*a], self.m.points[*b]
            )));
        }
        // the side of each cell
        for n in value.len()..self.m.points.len() {
            value.push(self.surfaces[k].value(self.m.points[n]));
        }
        for c in 0..self.m.cells.len() {
            if self.alive[c] && self.inside[c] {
                let cell = self.m.cells[c];
                let off = cell.iter().find(|n| !self.on[**n].contains(&k));
                self.inside[c] = match off {
                    Some(&n) => value[n] < 0.0,
                    None => self.surfaces[k].value(middle(self.at(&cell).into_iter())) < 0.0,
                };
            }
        }
        // a cell with all nodes on the surface does not stay alone among those of the other side
        for c in 0..self.m.cells.len() {
            let cell = self.m.cells[c];
            if !self.alive[c] || !cell.iter().all(|n| self.on[*n].contains(&k)) {
                continue;
            }
            let beside: Vec<bool> = FACE
                .iter()
                .filter_map(|f| {
                    let f = f.map(|i| cell[i]);
                    let has = |x: &&usize| **x != c && f.iter().all(|n| self.m.cells[**x].contains(n));
                    self.star[f[0]].iter().find(has).map(|&x| self.inside[x])
                })
                .collect();
            if !beside.is_empty() && beside.iter().all(|s| *s != self.inside[c]) {
                self.inside[c] = !self.inside[c];
            }
        }
        Ok((moved, left.len()))
    }

    /// The cells of `v` with `w` in its place, if the mesh stays one without gaps and the kept faces stay as they are.
    fn joined(&self, v: usize, w: usize, held: &[Vec3]) -> Option<Vec<(usize, [usize; 4])>> {
        let (pv, pw) = (self.m.points[v], self.m.points[w]);
        let way = sub(pw, pv);
        let near = |s: &usize| {
            let reach = if self.bent.is_empty() {
                0.0
            } else {
                JOIN * self.size(w).max(norm(way))
            };
            self.on[w].contains(s) || self.surfaces[*s].value(pw).abs() < reach
        };
        if !self.on[v].iter().all(near) || held.iter().any(|n| dot(way, *n).abs() > FLAT * norm(way)) {
            return None;
        }
        let bent = |n: &usize| self.m.bends.contains_key(&pair(v, *n));
        let around = self.neighbours(v);
        if around.iter().any(bent) {
            return None;
        }
        let edge: BTreeSet<usize> = self.star[v]
            .iter()
            .filter(|c| self.m.cells[**c].contains(&w))
            .flat_map(|&c| self.m.cells[c])
            .filter(|n| *n != v && *n != w)
            .collect();
        if around.intersection(&self.neighbours(w)).any(|n| !edge.contains(n)) {
            return None;
        }
        // the same on the kept faces and on those between the two bodies
        let faces = self.kept_faces(v, true);
        if !faces.is_empty() {
            let rim = |faces: &[[usize; 3]]| -> BTreeSet<usize> { faces.iter().flatten().copied().collect() };
            let at: BTreeSet<usize> = rim(&faces.iter().copied().filter(|f| f.contains(&w)).collect::<Vec<_>>());
            if at.is_empty() {
                return None;
            }
            let both = rim(&faces);
            let other = rim(&self.kept_faces(w, true));
            if both.intersection(&other).any(|n| !at.contains(n)) {
                return None;
            }
        }
        let new: Vec<(usize, [usize; 4])> = self.star[v]
            .iter()
            .map(|&c| (c, self.m.cells[c]))
            .filter(|(_, cell)| !cell.contains(&w))
            .map(|(c, cell)| (c, cell.map(|n| if n == v { w } else { n })))
            .collect();
        // the cells fill the same room, and each side on a flat surface its own
        let volume = |cells: &mut dyn Iterator<Item = [usize; 4]>| -> f64 {
            cells
                .map(|c| {
                    let p = self.at(&c);
                    dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), sub(p[3], p[0]))
                })
                .sum()
        };
        let old = volume(&mut self.star[v].iter().map(|&c| self.m.cells[c]));
        ((old - volume(&mut new.iter().map(|n| n.1))).abs() <= 1e-9 * old).then_some(new)
    }

    /// The repair (D6).
    fn repair(&mut self) -> usize {
        let mut steps = 0;
        for _ in 0..REPAIR_ROUNDS {
            let mut bad: Vec<(f64, usize)> = (0..self.m.cells.len())
                .filter(|&c| self.alive[c] && self.m.cells[c].iter().any(|n| self.touched[*n]))
                .map(|c| (self.quality(&self.m.cells[c]), c))
                .filter(|q| q.0 < REPAIR_BELOW)
                .collect();
            bad.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
            let before = steps;
            for (_, c) in bad {
                if self.alive[c] && self.improve(self.m.cells[c]) {
                    steps += 1;
                }
            }
            if steps == before {
                break;
            }
        }
        steps
    }

    /// The best step for one cell, done if the worst cell around gets better.
    fn improve(&mut self, cell: [usize; 4]) -> bool {
        enum Step {
            Move(usize, Vec3),
            Join(usize, Vec<(usize, [usize; 4])>),
        }
        let mut best: Option<(f64, Step)> = None;
        for v in cell {
            let (old, held) = (self.worst(v), self.held(v));
            let better = |q: f64, best: &Option<(f64, Step)>| {
                q > old * 1.0001 && q > 0.0 && best.as_ref().map_or(true, |b| q > b.0)
            };
            for w in cell.into_iter().filter(|w| *w != v) {
                let Some(new) = self.joined(v, w, &held) else { continue };
                let q = new.iter().map(|n| self.quality(&n.1)).fold(f64::INFINITY, f64::min);
                if !new.is_empty() && better(q, &best) {
                    best = Some((q, Step::Join(v, new)));
                }
            }
            if held.len() == 3 {
                continue;
            }
            let on: Vec<&CutSurface> = self.on[v].iter().map(|&i| &self.surfaces[i]).collect();
            let (p, size) = (self.m.points[v], self.size(v));
            let around = self.neighbours(v);
            let to = sub(
                middle(around.iter().map(|&n| self.m.points[n]).collect::<Vec<_>>().into_iter()),
                p,
            );
            let to = held.iter().fold(to, |r, n| sub(r, scale(*n, dot(r, *n))));
            for part in [1.0, 0.5, 0.25, 0.1] {
                let x = add(p, scale(to, part));
                let x = if on.is_empty() {
                    Some(x)
                } else {
                    onto(x, &on, &held, size)
                };
                let Some(x) = x else { continue };
                let q = self.worst_with(v, x);
                if better(q, &best) {
                    best = Some((q, Step::Move(v, x)));
                }
            }
        }
        match best {
            None => return false,
            Some((_, Step::Move(v, x))) => self.m.points[v] = x,
            Some((_, Step::Join(v, new))) => {
                let w = new[0].1;
                let w = w
                    .into_iter()
                    .find(|n| !self.m.cells[new[0].0].contains(n))
                    .expect("the node that stays");
                let named: Vec<[usize; 3]> = self
                    .kept_faces(v, false)
                    .into_iter()
                    .filter(|f| self.m.faces.contains_key(f))
                    .collect();
                for f in named {
                    let name = self.m.faces.remove(&f).expect("a named face");
                    if !f.contains(&w) {
                        self.m.faces.insert(sorted(f.map(|n| if n == v { w } else { n })), name);
                    }
                }
                for (c, cell) in new {
                    self.add(cell, c);
                }
                for c in self.star[v].clone() {
                    self.take(c);
                }
                self.touched[w] = true;
                let on = self.on[v].clone();
                self.on[w].extend(on);
            }
        }
        true
    }
}

/// Splits the cells for which `split` holds, which are one body, along `surfaces` (D4 to D6). Where that leaves a
/// sliver beside a node that cannot move, the next try cuts through the node (D19); the best try counts.
pub fn split(mesh: Tets, split: Vec<bool>, surfaces: &[CutSurface]) -> Result<Split> {
    let mut bent: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut best: Option<(f64, Split)> = None;
    for _ in 0..=TRIES {
        let (out, more) = match attempt(mesh.clone(), split.clone(), surfaces, &bent) {
            Ok(x) => x,
            Err(e) if best.is_none() => return Err(e),
            Err(_) => break,
        };
        let worst = (0..out.0.mesh.cells.len())
            .filter(|&c| out.0.changed[c])
            .map(|c| out.1[c]);
        let worst = worst.fold(f64::INFINITY, f64::min);
        if best.as_ref().map_or(true, |b| worst > b.0) {
            best = Some((worst, out.0));
        }
        let old = bent.len();
        bent.extend(more);
        if bent.len() == old {
            break;
        }
    }
    Ok(best.expect("the first try").1)
}

/// A split with the quality of its cells.
type Tried = (Split, Vec<f64>);

/// One try, and the nodes with their surfaces that the next one cuts through.
fn attempt(
    mesh: Tets,
    split: Vec<bool>,
    surfaces: &[CutSurface],
    bent: &BTreeSet<(usize, usize)>,
) -> Result<(Tried, Vec<(usize, usize)>)> {
    let n = mesh.points.len();
    let mut star = vec![Vec::new(); n];
    for (c, cell) in mesh.cells.iter().enumerate() {
        for &k in cell {
            star[k].push(c);
        }
    }
    let mut w = Work {
        alive: vec![true; mesh.cells.len()],
        inside: split,
        before: Vec::new(),
        star,
        on: vec![BTreeSet::new(); n],
        touched: vec![false; n],
        surfaces,
        bent,
        m: mesh,
    };
    w.before = w.m.cells.iter().map(|c| w.quality(c)).collect();
    let given: Vec<f64> = (0..n).map(|v| w.size(v)).collect();
    let mut out = Split::default();
    // what lies behind a plane is not split (D16), and the planes come last, so that each cuts only within the others
    for c in 0..w.m.cells.len() {
        let reach = |n: usize| ON_SURFACE * w.size(n);
        if w.inside[c] && behind(surfaces, &w.m.cells[c], reach, &w.m.points) {
            w.inside[c] = false;
        }
    }
    let plane = |k: &usize| matches!(surfaces[*k], CutSurface::Plane { .. });
    let (planes, others): (Vec<usize>, Vec<usize>) = (0..surfaces.len()).partition(plane);
    for k in others.into_iter().chain(planes) {
        let (moved, cut) = w.pass(k)?;
        out.moved += moved;
        out.cut += cut;
    }
    out.repaired = w.repair();
    let (mut quality, mut more) = (Vec::new(), Vec::new());
    for c in (0..w.m.cells.len()).filter(|&c| w.alive[c]) {
        let q = w.quality(&w.m.cells[c]);
        if q < AGAIN && q < w.before[c] && w.m.cells[c].iter().any(|n| w.touched[*n]) {
            for &v in w.m.cells[c].iter().filter(|v| **v < n) {
                let size = FAR * given[v];
                let near = |k: &usize| !w.on[v].contains(k) && surfaces[*k].value(w.m.points[v]).abs() <= size;
                more.extend((0..surfaces.len()).filter(near).map(|k| (v, k)));
            }
        }
        quality.push(q);
        out.mesh.cells.push(w.m.cells[c]);
        out.mesh.body.push(w.m.body[c]);
        out.inside.push(w.inside[c]);
        out.before.push(w.before[c]);
        out.changed.push(w.m.cells[c].iter().any(|n| w.touched[*n]));
    }
    out.bent = !bent.is_empty();
    out.on = w.on;
    out.mesh.points = w.m.points;
    out.mesh.faces = w.m.faces;
    out.mesh.bends = w.m.bends;
    Ok(((out, quality), more))
}
