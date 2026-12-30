//! Prism layers around the shells of a closed triangle surface, joined to the tetrahedra inside (F-1523, ADR 1627).
//!
//! The chosen shells are offset into the domain (the envelope), the inside of the envelope is meshed by
//! [`tetrahedralize`], and prisms fill the space between envelope and wall. Every point of the wall has one offset
//! direction, the meeting point of its displaced triangles; its height gives way where there is no room. A split that the
//! mesher made on the envelope is carried back to the wall, whose shape and area stay. Only `+ - * / sqrt` and exact
//! predicates are used, so equal input gives equal bits.

use crate::mesh::{Mesh, PatchKind};
use crate::predicates::orient3d;
use crate::surface::{diagnose, edge_groups, DiagOptions, TriSurface};
use crate::tetmesh::{tetrahedralize, TetMesh, TetOptions, TetReport};
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, Vec3};
use rcfd_core::{cancel, Error, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// cos 70 degrees: the largest angle between the direction of a column and the normal of a triangle of its point.
const COS_LEAN: f64 = 0.342_020_143_325_668_7;
/// The part of its length that an offset edge keeps at least.
const KEEP: f64 = 0.4;
/// The part of a gap that the layers of one side take at most.
const GAP: f64 = 1.0 / 3.0;
/// The most by which the height grows from point to point, over the length of the edge between them.
const SLOPE: f64 = 0.5;
/// Below this part of the height asked, taken without growth, the layers stop.
const LEAST: f64 = 1.0 / 64.0;
/// Halvings of all heights when the inside of the envelope cannot be meshed.
const RETRIES: usize = 4;
const MAX_LAYERS: usize = 1000;
const NO: u32 = u32::MAX;

fn merr<T>(m: impl Into<String>) -> Result<T> {
    Err(Error::Mesh(m.into()))
}

fn at(p: Vec3) -> String {
    format!("({:.6e}, {:.6e}, {:.6e})", p[0], p[1], p[2])
}

/// The layers asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallLayers {
    /// Height of the cell at the wall, normal to it.
    pub first: f64,
    /// Height of a layer over the height of the one below it, at least 1.
    pub growth: f64,
    /// Number of layers.
    pub count: usize,
}

impl WallLayers {
    fn check(&self) -> Result<()> {
        if !(self.first > 0.0 && self.first.is_finite()) {
            return merr(format!("layers: the first height must be above 0 (got {})", self.first));
        }
        if !(self.growth >= 1.0 && self.growth.is_finite()) {
            return merr(format!("layers: the growth must be at least 1 (got {})", self.growth));
        }
        if self.count == 0 || self.count > MAX_LAYERS {
            return merr(format!(
                "layers: the count must be 1 to {MAX_LAYERS} (got {})",
                self.count
            ));
        }
        if !self.total().is_finite() {
            return merr("layers: the total height is not a finite number");
        }
        Ok(())
    }

    /// Height of all layers together.
    pub fn total(&self) -> f64 {
        *heights(self.first, self.growth, self.count).last().unwrap_or(&0.0)
    }

    /// Distance of every level from the wall where the layers may be `height` high in all: the growth gives way first, down
    /// to 1, and then all heights together. The count stays.
    fn levels(&self, height: f64) -> Vec<f64> {
        let n = self.count;
        if height >= self.total() * (1.0 - 1e-12) {
            return heights(self.first, self.growth, n);
        }
        if height <= n as f64 * self.first {
            return heights(height / n as f64, 1.0, n);
        }
        let (mut lo, mut hi) = (1.0, self.growth);
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if *heights(self.first, mid, n).last().unwrap_or(&0.0) > height {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        heights(self.first, lo, n)
    }
}

/// Distances from the wall of `n` layers, starting with 0.
fn heights(first: f64, growth: f64, n: usize) -> Vec<f64> {
    let (mut z, mut h) = (vec![0.0], first);
    for k in 0..n {
        z.push(z[k] + h);
        h *= growth;
    }
    z
}

/// Why the layers at a point are thinner than asked, or missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LayerLimit {
    /// An edge or corner too sharp for one direction: no layers at the point.
    SharpEdge,
    /// The offset triangles would shrink too much, as in a concave corner.
    ConcaveCorner,
    /// Another part of the surface is near.
    Gap,
    /// The height follows that of a neighbouring point.
    Neighbour,
    /// A cell would not be positive.
    InvalidCell,
    /// The layers would meet others or another part of the surface.
    Crossing,
    /// The tetrahedral mesher found no mesh inside higher layers.
    Inside,
}

impl LayerLimit {
    /// The reason in words.
    pub fn text(self) -> &'static str {
        match self {
            LayerLimit::SharpEdge => "edge or corner too sharp for one direction",
            LayerLimit::ConcaveCorner => "offset triangles would shrink too much (concave corner)",
            LayerLimit::Gap => "narrow gap",
            LayerLimit::Neighbour => "follows a lower neighbour",
            LayerLimit::InvalidCell => "a cell would not be positive",
            LayerLimit::Crossing => "layers would cross",
            LayerLimit::Inside => "the inside of higher layers could not be meshed",
        }
    }
}

/// The points of a region at which one reason limits the layers.
#[derive(Debug, Clone, PartialEq)]
pub struct LimitedPoints {
    /// The reason.
    pub reason: LayerLimit,
    /// Points of the surface given to the mesher.
    pub points: usize,
    /// Those without any layer.
    pub stopped: usize,
    /// The least height of all layers together among them (0 where they stop).
    pub least: f64,
    /// Where that is.
    pub place: Vec3,
}

/// The layers of one region.
#[derive(Debug, Clone, PartialEq)]
pub struct RegionLayers {
    /// Tag of the region.
    pub tag: u32,
    /// Its area.
    pub area: f64,
    /// Area of the triangles that have the layers as asked at all three corners.
    pub area_full: f64,
    /// Smallest and largest height of the first layer, over the points that have layers. Over a triangle with a point that
    /// has none, one cell takes all layers.
    pub first: [f64; 2],
    /// Smallest and largest height of all layers together, over the same points.
    pub total: [f64; 2],
    /// Where and why the layers are thinner or stop, by reason.
    pub limits: Vec<LimitedPoints>,
}

/// What [`tetrahedralize_with_layers`] made.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerReport {
    /// The layers asked for.
    pub asked: WallLayers,
    /// One entry for each chosen region, by tag.
    pub regions: Vec<RegionLayers>,
    /// Tetrahedra.
    pub tets: usize,
    /// Cells of the layers.
    pub layer_cells: usize,
    /// Counters of the tetrahedral mesher.
    pub tet: TetReport,
}

/// A mesh with layers.
#[derive(Debug, Clone)]
pub struct LayeredMesh {
    /// The mesh. The tetrahedra come first, then the cells of the layers.
    pub mesh: Mesh,
    /// The report.
    pub report: LayerReport,
}

/// A bounding volume tree over triangles.
struct Tree {
    /// Box, and either the range of a leaf in `order` or the two children (`leaf` false).
    nodes: Vec<(Vec3, Vec3, usize, usize, bool)>,
    order: Vec<usize>,
}

impl Tree {
    fn new(pts: &[Vec3], tris: &[[usize; 3]]) -> Tree {
        let boxes: Vec<(Vec3, Vec3)> = tris.iter().map(|t| bounds(&t.map(|v| pts[v]))).collect();
        let mut tree = Tree {
            nodes: vec![([0.0; 3], [0.0; 3], 0, 0, true)],
            order: (0..tris.len()).collect(),
        };
        let mut todo = vec![(0usize, 0usize, tris.len())];
        while let Some((node, from, to)) = todo.pop() {
            let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            let (mut clo, mut chi) = (lo, hi);
            for &t in &tree.order[from..to] {
                let (a, b) = boxes[t];
                for d in 0..3 {
                    lo[d] = lo[d].min(a[d]);
                    hi[d] = hi[d].max(b[d]);
                    clo[d] = clo[d].min(a[d] + b[d]);
                    chi[d] = chi[d].max(a[d] + b[d]);
                }
            }
            if to - from <= 4 {
                tree.nodes[node] = (lo, hi, from, to, true);
                continue;
            }
            let wide = |d: usize| chi[d] - clo[d];
            let d = (1..3).fold(0, |m, d| if wide(d) > wide(m) { d } else { m });
            let key = |t: usize| boxes[t].0[d] + boxes[t].1[d];
            tree.order[from..to].sort_unstable_by(|&a, &b| key(a).total_cmp(&key(b)).then(a.cmp(&b)));
            let mid = (from + to) / 2;
            let left = tree.nodes.len();
            tree.nodes.push(([0.0; 3], [0.0; 3], 0, 0, true));
            tree.nodes.push(([0.0; 3], [0.0; 3], 0, 0, true));
            tree.nodes[node] = (lo, hi, left, left + 1, false);
            todo.push((left, from, mid));
            todo.push((left + 1, mid, to));
        }
        tree
    }

    /// Every triangle in a leaf whose box passes `test`.
    fn visit(&self, test: impl Fn(Vec3, Vec3) -> bool, mut f: impl FnMut(usize)) {
        let mut stack = vec![0usize];
        while let Some(i) = stack.pop() {
            let (lo, hi, a, b, leaf) = self.nodes[i];
            if !test(lo, hi) {
                continue;
            }
            if leaf {
                self.order[a..b].iter().for_each(|&t| f(t));
            } else {
                stack.extend([a, b]);
            }
        }
    }
}

fn bounds(p: &[Vec3; 3]) -> (Vec3, Vec3) {
    let f = |g: fn(f64, f64) -> f64| [0, 1, 2].map(|d| g(g(p[0][d], p[1][d]), p[2][d]));
    (f(f64::min), f(f64::max))
}

/// Whether the ray from `o` along `v` meets the box before `t`.
fn ray_box(o: Vec3, v: Vec3, t: f64, lo: Vec3, hi: Vec3) -> bool {
    let (mut a, mut b) = (0.0f64, t);
    for d in 0..3 {
        if v[d] == 0.0 {
            if o[d] < lo[d] || o[d] > hi[d] {
                return false;
            }
        } else {
            let (x, y) = ((lo[d] - o[d]) / v[d], (hi[d] - o[d]) / v[d]);
            a = a.max(x.min(y));
            b = b.min(x.max(y));
        }
    }
    a <= b * (1.0 + 1e-12)
}

/// Where the ray from `o` along `v` meets the triangle, in lengths of `v`.
fn ray_triangle(o: Vec3, v: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f64> {
    let (e, f, r) = (sub(b, a), sub(c, a), sub(o, a));
    let h = cross(v, f);
    let det = dot(e, h);
    if det == 0.0 {
        return None;
    }
    let u = dot(r, h) / det;
    let q = cross(r, e);
    let w = dot(v, q) / det;
    let t = dot(f, q) / det;
    (u >= -1e-9 && w >= -1e-9 && u + w <= 1.0 + 1e-9 && t > 0.0).then_some(t)
}

/// Whether the segment meets the triangle, touching included. A segment in the plane of the triangle does not count.
fn segment_meets(p: Vec3, q: Vec3, [a, b, c]: [Vec3; 3]) -> bool {
    let (s, t) = (orient3d(a, b, c, p), orient3d(a, b, c, q));
    if s * t > 0 || (s == 0 && t == 0) {
        return false;
    }
    let o = [orient3d(p, q, a, b), orient3d(p, q, b, c), orient3d(p, q, c, a)];
    o.iter().all(|&x| x >= 0) || o.iter().all(|&x| x <= 0)
}

/// Whether two triangles of a surface meet other than in points they share.
fn triangles_meet(pts: &[Vec3], s: [usize; 3], t: [usize; 3]) -> bool {
    let meets = |s: [usize; 3], t: [usize; 3]| {
        let tri = t.map(|v| pts[v]);
        (0..3).any(|k| {
            let (a, b) = (s[k], s[(k + 1) % 3]);
            !t.contains(&a) && !t.contains(&b) && segment_meets(pts[a], pts[b], tri)
        })
    };
    s.iter().filter(|v| t.contains(v)).count() < 2 && (meets(s, t) || meets(t, s))
}

/// The pairs of triangles that meet, of which one passes `of`.
fn crossings(pts: &[Vec3], tris: &[[usize; 3]], of: impl Fn(usize) -> bool) -> Vec<(usize, usize)> {
    let tree = Tree::new(pts, tris);
    let mut out = Vec::new();
    for i in 0..tris.len() {
        if !of(i) {
            continue;
        }
        cancel::step(i);
        let (lo, hi) = bounds(&tris[i].map(|v| pts[v]));
        let near = |a: Vec3, b: Vec3| (0..3).all(|d| a[d] <= hi[d] && b[d] >= lo[d]);
        tree.visit(near, |j| {
            if j != i && (i < j || !of(j)) && triangles_meet(pts, tris[i], tris[j]) {
                out.push((i, j));
            }
        });
    }
    out.sort_unstable();
    out
}

/// Whether a cell between two levels over a triangle is positive under both consistent choices of the diagonals of its side
/// faces. `ids` numbers the corners, `lo` lies nearer to the wall than `up`, and a corner that is `closed` has both in one.
fn cell_positive(ids: [usize; 3], lo: [Vec3; 3], up: [Vec3; 3], closed: [bool; 3]) -> bool {
    let mut order = [0, 1, 2];
    order.sort_unstable_by_key(|&k| ids[k]);
    let back = [order[2], order[1], order[0]];
    [order, back].into_iter().all(|[u, v, w]| {
        // the loop of the triangle looks out of the domain, so a point inside is on its negative side
        let inside = if (u + 1) % 3 == v { -1 } else { 1 };
        let ok = |a, b, c, d| orient3d(a, b, c, d) == inside;
        (closed[w] || ok(lo[u], lo[v], lo[w], up[w]))
            && (closed[v] || ok(lo[u], up[v], lo[v], up[w]))
            && (closed[u] || ok(lo[u], up[u], up[v], up[w]))
    })
}

/// The columns over the points of the surface.
struct Columns<'a> {
    s: &'a TriSurface,
    asked: WallLayers,
    /// Offset at height 1, zero where there are no layers.
    dir: Vec<Vec3>,
    /// Height of all layers together.
    height: Vec<f64>,
    limit: Vec<Option<LayerLimit>>,
    levels: Vec<Vec<f64>>,
    edges: Vec<(usize, usize, f64)>,
}

impl<'a> Columns<'a> {
    fn new(s: &'a TriSurface, chosen: &[bool], asked: WallLayers) -> Self {
        let n = s.points.len();
        let mut normals: Vec<Vec<(Vec3, f64)>> = vec![Vec::new(); n];
        for (i, t) in s.tris.iter().enumerate() {
            if !chosen[i] {
                continue;
            }
            let a = s.tri_area_vector(i);
            let u = scale(a, 1.0 / norm(a));
            for k in 0..3 {
                let p = s.points[t[k]];
                let (e, f) = (sub(s.points[t[(k + 1) % 3]], p), sub(s.points[t[(k + 2) % 3]], p));
                normals[t[k]].push((u, 1.0 - dot(e, f) / (norm(e) * norm(f))));
            }
        }
        let mut c = Columns {
            s,
            asked,
            dir: vec![[0.0; 3]; n],
            height: vec![0.0; n],
            limit: vec![None; n],
            levels: vec![Vec::new(); n],
            edges: Vec::new(),
        };
        for (v, ns) in normals.iter().enumerate() {
            if ns.is_empty() {
                continue;
            }
            let d = offset(ns);
            let l = norm(d);
            if ns.iter().all(|&(u, _)| dot(u, d) >= COS_LEAN * l) && l > 0.0 {
                c.dir[v] = d;
                c.height[v] = asked.total();
            } else {
                c.limit[v] = Some(LayerLimit::SharpEdge);
            }
        }
        for &(a, b) in edge_groups(&s.tris).keys() {
            if !normals[a].is_empty() {
                c.edges.push((a, b, norm(sub(s.points[b], s.points[a]))));
            }
        }
        c
    }

    fn lower(&mut self, v: usize, h: f64, why: LayerLimit) {
        if h < self.height[v] {
            self.height[v] = h;
            self.limit[v] = Some(why);
        }
    }

    /// Room for the offset triangles and in the gaps.
    fn limit_by_room(&mut self) {
        for (a, b, l) in self.edges.clone() {
            let e = sub(self.s.points[b], self.s.points[a]);
            let shrink = dot(sub(self.dir[b], self.dir[a]), e);
            if shrink > 0.0 {
                let h = (1.0 - KEEP) * l * l / shrink;
                self.lower(a, h, LayerLimit::ConcaveCorner);
                self.lower(b, h, LayerLimit::ConcaveCorner);
            }
        }
        let tree = Tree::new(&self.s.points, &self.s.tris);
        for v in 0..self.height.len() {
            if self.height[v] <= 0.0 {
                continue;
            }
            cancel::step(v);
            let (o, r) = (self.s.points[v], scale(self.dir[v], -1.0));
            let far = self.height[v] / GAP;
            let mut t = far;
            tree.visit(
                |lo, hi| ray_box(o, r, far, lo, hi),
                |i| {
                    if !self.s.tris[i].contains(&v) {
                        if let Some(x) = ray_triangle(o, r, self.s.tri_points(i)) {
                            t = t.min(x);
                        }
                    }
                },
            );
            self.lower(v, GAP * t, LayerLimit::Gap);
        }
    }

    /// Stops what is too thin, lets the heights follow each other and sets the levels.
    fn settle(&mut self) {
        let least = LEAST * self.asked.first * self.asked.count as f64;
        loop {
            let mut changed = false;
            for v in 0..self.height.len() {
                if self.height[v] > 0.0 && self.height[v] < least {
                    self.height[v] = 0.0;
                    changed = true;
                }
            }
            for k in 0..2 * self.edges.len() {
                // there and back again, so that a height runs along the surface in either order of the points
                let m = self.edges.len();
                let (a, b, l) = self.edges[if k < m { k } else { 2 * m - 1 - k }];
                for (v, w) in [(a, b), (b, a)] {
                    let h = self.height[w] + SLOPE * l;
                    if h < self.height[v] {
                        self.lower(v, h, LayerLimit::Neighbour);
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        for v in 0..self.height.len() {
            self.levels[v] = if self.height[v] > 0.0 {
                self.asked.levels(self.height[v])
            } else {
                vec![0.0; self.asked.count + 1]
            };
        }
    }

    fn point(&self, v: usize, level: usize) -> Vec3 {
        sub(self.s.points[v], scale(self.dir[v], self.levels[v][level]))
    }

    fn halve(&mut self, points: &BTreeSet<usize>, why: LayerLimit) {
        for &v in points {
            self.lower(v, 0.5 * self.height[v], why);
        }
    }

    /// Lowers the layers until every cell is positive and the envelope does not cross itself. Returns the envelope.
    fn make_valid(&mut self) -> Vec<Vec3> {
        loop {
            cancel::point();
            self.settle();
            let mut bad = BTreeSet::new();
            for t in &self.s.tris {
                let closed = t.map(|v| self.height[v] <= 0.0);
                if closed == [true; 3] {
                    continue;
                }
                let wrong = (0..self.asked.count)
                    .any(|k| !cell_positive(*t, t.map(|v| self.point(v, k)), t.map(|v| self.point(v, k + 1)), closed));
                if wrong {
                    bad.extend(t.iter().copied().filter(|&v| self.height[v] > 0.0));
                }
            }
            if !bad.is_empty() {
                self.halve(&bad, LayerLimit::InvalidCell);
                continue;
            }
            let env: Vec<Vec3> = (0..self.height.len())
                .map(|v| self.point(v, self.asked.count))
                .collect();
            let high = |i: usize| self.s.tris[i].iter().any(|&v| self.height[v] > 0.0);
            for (i, j) in crossings(&env, &self.s.tris, high) {
                let both = self.s.tris[i].iter().chain(&self.s.tris[j]);
                bad.extend(both.copied().filter(|&v| self.height[v] > 0.0));
            }
            if bad.is_empty() {
                return env;
            }
            self.halve(&bad, LayerLimit::Crossing);
        }
    }
}

/// The `d` that comes nearest to `n . d = 1` for all normals `n` with their weights.
fn offset(normals: &[(Vec3, f64)]) -> Vec3 {
    let (mut m, mut b, mut sum) = ([[0.0; 3]; 3], [0.0; 3], 0.0);
    for &(n, w) in normals {
        for i in 0..3 {
            m[i] = add(m[i], scale(n, w * n[i]));
        }
        b = add(b, scale(n, w));
        sum += w;
    }
    for (i, row) in m.iter_mut().enumerate() {
        row[i] += 1e-5 * sum;
    }
    let [p, q, r] = m;
    let det = dot(p, cross(q, r));
    let d = [
        dot(b, cross(q, r)) / det,
        dot(p, cross(b, r)) / det,
        dot(p, cross(q, b)) / det,
    ];
    if d.iter().all(|x| x.is_finite()) {
        d
    } else {
        [0.0; 3]
    }
}

/// A point that the mesher left on the envelope, as a mean of points of the wall.
type Weights = [(usize, f64); 3];

/// The weights of every point of the boundary of `tm`, whose tags name the triangles of the envelope.
fn weights(tm: &TetMesh, env: &[Vec3], tris: &[[usize; 3]]) -> Result<Vec<Option<Weights>>> {
    let bits = |p: Vec3| p.map(|x| (x + 0.0).to_bits());
    let mut given: HashMap<[u64; 3], usize> = HashMap::new();
    for &v in tris.iter().flatten() {
        given.insert(bits(env[v]), v);
    }
    // the first two different parents of each point
    let mut parents = vec![[NO; 2]; tm.points.len()];
    for (t, &g) in tm.surface.tris.iter().zip(&tm.surface.tags) {
        for &v in t {
            let p = &mut parents[v];
            if p[0] == NO {
                p[0] = g;
            } else if p[1] == NO && p[0] != g {
                p[1] = g;
            }
        }
    }
    let mut out = vec![None; tm.points.len()];
    for (v, [g, h]) in parents.into_iter().enumerate() {
        if g == NO {
            continue;
        }
        let x = tm.points[v];
        let [a, b, c] = tris[g as usize];
        if let Some(&w) = given.get(&bits(x)) {
            out[v] = Some([(w, 1.0), (w, 0.0), (w, 0.0)]);
        } else if h != NO {
            let other = tris[h as usize];
            let mut ends = [a, b, c].into_iter().filter(|w| other.contains(w));
            let (Some(p), Some(q)) = (ends.next(), ends.next()) else {
                return merr(format!("layers: a point at {} lies on no edge of the envelope", at(x)));
            };
            let (p, q) = (p.min(q), p.max(q));
            let e = sub(env[q], env[p]);
            let t = dot(sub(x, env[p]), e) / dot(e, e);
            out[v] = Some([(p, 1.0 - t), (q, t), (p, 0.0)]);
        } else {
            let (e, f, r) = (sub(env[b], env[a]), sub(env[c], env[a]), sub(x, env[a]));
            let n = cross(e, f);
            let (u, w) = (dot(cross(r, f), n) / dot(n, n), dot(cross(e, r), n) / dot(n, n));
            out[v] = Some([(a, 1.0 - u - w), (b, u), (c, w)]);
        }
    }
    Ok(out)
}

/// The mesh of the tetrahedra and the cells of the layers, or the points of the wall over which a cell is not positive.
enum Joined {
    Mesh(Box<Mesh>, usize),
    Bad(BTreeSet<usize>),
}

/// Faces of the cells, each with its loop out of the cell.
#[derive(Default)]
struct Faces(Vec<([u32; 4], u32, [u32; 4])>);

impl Faces {
    /// Adds a face without its repeated points; one that has fewer than three left is none.
    fn add(&mut self, cell: usize, ids: &[usize]) {
        let (mut l, mut n) = ([NO; 4], 0);
        for &v in ids {
            if !l[..n].contains(&(v as u32)) {
                l[n] = v as u32;
                n += 1;
            }
        }
        if n >= 3 {
            let mut key = l;
            key.sort_unstable();
            self.0.push((key, cell as u32, l));
        }
    }
}

/// The columns of points between wall and envelope: the numbers from `start` on, `n` for each of `tops` from the wall up,
/// and then the point of the envelope in `tops`.
struct Stacks {
    start: usize,
    n: usize,
    tops: Vec<usize>,
}

impl Stacks {
    /// The points of a loop, with those of a column between where it goes along the whole of one.
    fn list(&self, l: [u32; 4]) -> Vec<usize> {
        let ids: Vec<usize> = l.iter().filter(|&&v| v != NO).map(|&v| v as usize).collect();
        // whether `top` lies over the point `p` of the wall
        let whole = |p: usize, top: usize| {
            p >= self.start && (p - self.start) % self.n == 0 && self.tops[(p - self.start) / self.n] == top
        };
        let mut out = Vec::with_capacity(ids.len());
        for (i, &p) in ids.iter().enumerate() {
            let q = ids[(i + 1) % ids.len()];
            out.push(p);
            if whole(p, q) {
                out.extend(p + 1..p + self.n);
            } else if whole(q, p) {
                out.extend((q + 1..q + self.n).rev());
            }
        }
        out
    }
}

fn join(tm: &TetMesh, c: &Columns, env: &[Vec3], names: &BTreeMap<u32, String>) -> Result<Joined> {
    let n = c.asked.count;
    let from = weights(tm, env, &c.s.tris)?;
    // the points of every column; its last level is the point of the envelope itself
    let mut points = tm.points.clone();
    let mut base = vec![None; tm.points.len()];
    let mut stacks = Stacks {
        start: points.len(),
        n,
        tops: Vec::new(),
    };
    for (v, w) in from.iter().enumerate() {
        let Some(w) = w else { continue };
        if !w.iter().any(|&(p, x)| x != 0.0 && c.height[p] > 0.0) {
            continue;
        }
        base[v] = Some(points.len());
        stacks.tops.push(v);
        for k in 0..n {
            points.push(if w[0].1 == 1.0 {
                c.point(w[0].0, k)
            } else {
                w.iter().fold([0.0; 3], |s, &(p, x)| add(s, scale(c.point(p, k), x)))
            });
        }
    }
    let id = |v: usize, k: usize| match base[v] {
        Some(b) if k < n => b + k,
        _ => v,
    };
    let layered = |t: &[usize; 3]| t.iter().any(|&v| base[v].is_some());
    let wall_cells = tm.surface.tris.iter().filter(|t| layered(t)).count();
    if points.len().max(tm.cells.len() + n * wall_cells) >= NO as usize {
        return merr("layers: more points or cells than fit into 32 bits");
    }
    // the edges of the triangles whose layers are cells of their own
    let mut apart: HashSet<(usize, usize)> = HashSet::new();
    let edge = |t: &[usize; 3], a: usize| (t[a].min(t[(a + 1) % 3]), t[a].max(t[(a + 1) % 3]));
    for t in tm.surface.tris.iter().filter(|t| t.iter().all(|&v| base[v].is_some())) {
        apart.extend((0..3).map(|a| edge(t, a)));
    }
    let mut faces = Faces::default();
    for (i, t) in tm.cells.iter().enumerate() {
        for f in [[1, 2, 3], [0, 3, 2], [0, 1, 3], [0, 2, 1]] {
            faces.add(i, &f.map(|k| t[k]));
        }
    }
    let mut bad = BTreeSet::new();
    let mut cells = tm.cells.len();
    for (t, &g) in tm.surface.tris.iter().zip(&tm.surface.tags) {
        if !layered(t) {
            continue;
        }
        let closed = t.map(|v| base[v].is_none());
        // beside a point without layers one cell takes all levels, or its centre would lie far to the side of its wall face
        let one = closed.contains(&true);
        for k in 0..n {
            let (lo, up) = (t.map(|v| id(v, k)), t.map(|v| id(v, k + 1)));
            if !cell_positive(*t, lo.map(|v| points[v]), up.map(|v| points[v]), closed) {
                bad.extend(c.s.tris[g as usize].iter().copied().filter(|&v| c.height[v] > 0.0));
            }
            if !one || k == 0 {
                faces.add(cells, &lo);
            }
            if !one || k == n - 1 {
                faces.add(cells, &[up[0], up[2], up[1]]);
            }
            for a in 0..3 {
                let b = (a + 1) % 3;
                if !one || apart.contains(&edge(t, a)) {
                    faces.add(cells, &[lo[b], lo[a], up[a], up[b]]);
                } else if k == 0 {
                    faces.add(cells, &[lo[b], lo[a], t[a], t[b]]);
                }
            }
            cells += (!one || k == n - 1) as usize;
        }
    }
    if !bad.is_empty() {
        return Ok(Joined::Bad(bad));
    }
    cancel::point();
    let mut all = faces.0;
    all.sort_unstable();
    let (mut inner, mut free) = (Vec::new(), Vec::new());
    let mut i = 0;
    while i < all.len() {
        let same = all[i..].iter().take_while(|f| f.0 == all[i].0).count();
        match same {
            1 => free.push(all[i]),
            2 => inner.push((all[i].1, all[i + 1].1, all[i].2)),
            _ => return merr(format!("layers: a face is shared by {same} cells")),
        }
        i += same;
    }
    drop(all);
    inner.sort_unstable();
    let mut lists: Vec<Vec<usize>> = Vec::with_capacity(inner.len() + free.len());
    let mut owner = Vec::with_capacity(inner.len() + free.len());
    let mut neighbour = Vec::with_capacity(inner.len());
    for (o, nb, l) in inner {
        lists.push(stacks.list(l));
        owner.push(o as usize);
        neighbour.push(nb as usize);
    }
    let mut by_tag: BTreeMap<u32, Vec<[usize; 3]>> = BTreeMap::new();
    for (t, &g) in tm.surface.tris.iter().zip(&tm.surface.tags) {
        by_tag
            .entry(c.s.tags[g as usize])
            .or_default()
            .push(t.map(|v| id(v, 0)));
    }
    let mut patches = Vec::new();
    for (tag, tris) in by_tag {
        for t in &tris {
            let mut key = [t[0] as u32, t[1] as u32, t[2] as u32, NO];
            key.sort_unstable();
            let Ok(k) = free.binary_search_by_key(&key, |f| f.0) else {
                return merr("layers: a triangle of the wall is not the face of exactly one cell");
            };
            lists.push(stacks.list(free[k].2));
            owner.push(free[k].1 as usize);
        }
        let name = names.get(&tag).cloned().unwrap_or_else(|| match tag {
            0 => "wall".to_string(),
            _ => format!("wall{tag}"),
        });
        patches.push((name, PatchKind::Wall, tris.len()));
    }
    if patches.iter().map(|p| p.2).sum::<usize>() != free.len() {
        return merr("layers: the cells leave a face open that is not on the wall");
    }
    let mesh = Mesh::from_face_lists(points, lists, owner, neighbour, patches)?;
    Ok(Joined::Mesh(Box::new(mesh), cells - tm.cells.len()))
}

/// Which triangles belong to a shell with layers.
fn chosen_shells(s: &TriSurface, regions: &BTreeSet<u32>, names: &BTreeMap<u32, String>) -> Result<Vec<bool>> {
    let name = |t: u32| names.get(&t).cloned().unwrap_or_else(|| format!("tag {t}"));
    if let Some(&t) = regions.iter().find(|t| !s.tags.contains(t)) {
        return merr(format!("layers: the surface has no region '{}'", name(t)));
    }
    let mut root: Vec<usize> = (0..s.points.len()).collect();
    fn find(root: &mut [usize], mut v: usize) -> usize {
        while root[v] != v {
            root[v] = root[root[v]];
            v = root[v];
        }
        v
    }
    for t in &s.tris {
        for k in 1..3 {
            let (a, b) = (find(&mut root, t[0]), find(&mut root, t[k]));
            root[a.max(b)] = a.min(b);
        }
    }
    let mut seen: BTreeMap<usize, [Option<u32>; 2]> = BTreeMap::new();
    for (t, &g) in s.tris.iter().zip(&s.tags) {
        let r = find(&mut root, t[0]);
        seen.entry(r).or_default()[regions.contains(&g) as usize].get_or_insert(g);
    }
    for both in seen.values() {
        if let [Some(bare), Some(with)] = both {
            return merr(format!(
                "layers: the regions '{}' (with layers) and '{}' (without) belong to one closed shell; layers on a part of a \
                 shell are not made yet",
                name(*with),
                name(*bare)
            ));
        }
    }
    Ok(s.tags.iter().map(|t| regions.contains(t)).collect())
}

fn report(c: &Columns, regions: &BTreeSet<u32>) -> Vec<RegionLayers> {
    let full = |v: usize| c.height[v] >= c.asked.total() * (1.0 - 1e-12);
    let of = |&tag: &u32| {
        let mut r = RegionLayers {
            tag,
            area: 0.0,
            area_full: 0.0,
            first: [f64::INFINITY, 0.0],
            total: [f64::INFINITY, 0.0],
            limits: Vec::new(),
        };
        let mut points: BTreeSet<usize> = BTreeSet::new();
        for (i, t) in c.s.tris.iter().enumerate().filter(|(i, _)| c.s.tags[*i] == tag) {
            let a = norm(c.s.tri_area_vector(i));
            r.area += a;
            if t.iter().all(|&v| full(v)) {
                r.area_full += a;
            }
            points.extend(t);
        }
        let mut limits: BTreeMap<LayerLimit, LimitedPoints> = BTreeMap::new();
        for &v in &points {
            let h = c.height[v];
            if h > 0.0 {
                let (first, all) = (c.levels[v][1], c.levels[v][c.asked.count]);
                r.first = [r.first[0].min(first), r.first[1].max(first)];
                r.total = [r.total[0].min(all), r.total[1].max(all)];
            }
            let Some(reason) = c.limit[v].filter(|_| !full(v)) else {
                continue;
            };
            let e = limits.entry(reason).or_insert(LimitedPoints {
                reason,
                points: 0,
                stopped: 0,
                least: f64::INFINITY,
                place: c.s.points[v],
            });
            e.points += 1;
            e.stopped += (h <= 0.0) as usize;
            if h < e.least {
                (e.least, e.place) = (h, c.s.points[v]);
            }
        }
        if r.total[1] == 0.0 {
            (r.first, r.total) = ([0.0; 2], [0.0; 2]);
        }
        r.limits = limits.into_values().collect();
        r
    };
    regions.iter().map(of).collect()
}

/// Mesh the inside of a closed surface with prism layers on the shells whose tags are in `regions` and tetrahedra
/// elsewhere. A shell is a connected piece of the surface; all its regions are chosen or none. `names` gives the patch names
/// as in [`TetMesh::to_mesh`]. Without regions the mesh is that of [`tetrahedralize`].
///
/// The layers have the asked count over every triangle whose points all have layers; beside a point without them one cell is as
/// high as all layers. Where there is no room their growth gives way first and then all
/// heights together; at an edge sharper than about 40 degrees they stop. [`LayerReport`] says where and why.
pub fn tetrahedralize_with_layers(
    surface: &TriSurface,
    regions: &BTreeSet<u32>,
    layers: WallLayers,
    opt: &TetOptions,
    names: &BTreeMap<u32, String>,
) -> Result<LayeredMesh> {
    layers.check()?;
    let done = |mesh, regions, tets, layer_cells, tet| LayeredMesh {
        mesh,
        report: LayerReport {
            asked: layers,
            regions,
            tets,
            layer_cells,
            tet,
        },
    };
    if regions.is_empty() {
        let tm = tetrahedralize(surface, opt)?;
        return Ok(done(tm.to_mesh(names)?, Vec::new(), tm.cells.len(), 0, tm.report));
    }
    let dg = diagnose(surface, &DiagOptions::default());
    if surface.tris.is_empty() || !dg.is_closed_manifold() || dg.degenerate_tris > 0 || dg.duplicate_faces > 0 {
        return merr(format!(
            "layers: the surface must be closed and clean: {} triangles, {} free, {} non-manifold and {} misoriented edges, {} \
             non-manifold points, {} degenerate and {} duplicate triangles",
            dg.n_tris,
            dg.free_edges,
            dg.nonmanifold_edges,
            dg.misoriented_edges,
            dg.multi_connected_vertices,
            dg.degenerate_tris,
            dg.duplicate_faces
        ));
    }
    let chosen = chosen_shells(surface, regions, names)?;
    if let Some(&(i, j)) = crossings(&surface.points, &surface.tris, |_| true).first() {
        return merr(format!(
            "layers: the surface crosses itself: triangles {i} and {j} meet near {}",
            at(surface.tri_points(i)[0])
        ));
    }
    let mut c = Columns::new(surface, &chosen, layers);
    c.limit_by_room();
    let all: BTreeSet<usize> = surface.tris.iter().flatten().copied().collect();
    let mut retries = 0;
    loop {
        let env = c.make_valid();
        let envelope = TriSurface {
            points: env.clone(),
            tris: surface.tris.clone(),
            tags: (0..surface.tris.len() as u32).collect(),
        };
        let tm = match tetrahedralize(&envelope, opt) {
            Ok(tm) => tm,
            Err(e) if retries == RETRIES => {
                return merr(format!(
                    "layers: the inside could not be meshed, also with layers of a {}th of the height: {e}",
                    1 << RETRIES
                ))
            }
            Err(_) => {
                retries += 1;
                c.halve(&all, LayerLimit::Inside);
                continue;
            }
        };
        match join(&tm, &c, &env, names)? {
            Joined::Mesh(mesh, n) => return Ok(done(*mesh, report(&c, regions), tm.cells.len(), n, tm.report)),
            Joined::Bad(points) => c.halve(&points, LayerLimit::InvalidCell),
        }
    }
}
