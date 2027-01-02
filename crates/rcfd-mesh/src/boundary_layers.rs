//! Prism layers around the shells of a closed triangle surface, joined to the tetrahedra inside (F-1523, ADR 1627).
//!
//! The chosen shells are offset into the domain (the envelope), the inside of the envelope is meshed by
//! [`tetrahedralize`], and prisms fill the space between envelope and wall. Every point of the wall has one offset
//! direction, the meeting point of its displaced triangles; its height gives way where there is no room. A split that the
//! mesher made on the envelope is carried back to the wall, whose shape and area stay. Only `+ - * / sqrt` and exact
//! predicates are used, so equal input gives equal bits.
//!
//! [`layers_on_groups`] (F-1749, ADR 1805) puts layers on some groups of a shell, each with its own stack. Where such a
//! wall ends on a plane group, the layers slide in that plane, whose own points make room.

use crate::mesh::{Mesh, PatchKind};
use crate::near_size::NearSize;
use crate::predicates::orient3d;
use crate::surface::{diagnose, edge_groups, DiagOptions, TriSurface};
use crate::tetmesh::{flat_delaunay, tetrahedralize, TetMesh, TetOptions, TetReport};
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, unit, Vec3};
use rcfd_core::{cancel, rcfd_info, Error, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// cos 70 degrees: the largest angle between the direction of a column and the normal of a triangle of its point.
const COS_LEAN: f64 = 0.342_020_143_325_668_7;
/// cos 80 degrees: the same for the best direction, where the usual one leans more than that (F-1788, ADR 1844 D6).
const COS_BEST: f64 = 0.173_648_177_666_930_35;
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
/// The most by which the first height grows from one point of a wall to the next, between two stacks (ADR 1902 D7).
const FIRST_STEP: f64 = 1.5;
/// With fewer layers where there is less room, the smallest growth; two layers of a growth of this are the lowest stack that
/// keeps its first height (ADR 1902, amendment 4).
const LEAST_GROWTH: f64 = 0.6;
/// The points of a plane group lie within this part of its extent from its plane.
const PLANE: f64 = 1e-9;
/// Sweeps over the points of a plane, and the change over the largest displacement at which they end.
const SWEEPS: usize = 10_000;
const STILL: f64 = 1e-7;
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

    /// The stack at a point of walls with the stacks `all`: the smallest first height, the smallest total and the largest
    /// count (ADR 1805 D6).
    fn common(all: &[WallLayers]) -> WallLayers {
        let least = |f: fn(&WallLayers) -> f64| all.iter().map(f).fold(f64::INFINITY, f64::min);
        let (first, total) = (least(|w| w.first), least(WallLayers::total));
        let count = all.iter().map(|w| w.count).max().unwrap_or(0);
        if all.iter().all(|w| *w == all[0]) {
            return all[0];
        }
        if count as f64 * first >= total {
            return WallLayers {
                first: total / count as f64,
                growth: 1.0,
                count,
            };
        }
        WallLayers::to_total(first, all.iter().map(|w| w.growth).fold(1.0, f64::max), count, total)
    }

    /// The same total and count over a smaller first height.
    fn with_first(&self, first: f64) -> WallLayers {
        if self.count == 1 {
            return WallLayers { first, ..*self };
        }
        WallLayers::to_total(first, self.growth, self.count, self.total())
    }

    /// The stack of `count` layers from `first` with the height `total`, above `count` times the first; `hi` is a guess of its
    /// growth.
    fn to_total(first: f64, mut hi: f64, count: usize, total: f64) -> WallLayers {
        let mut lo = 1.0;
        while *heights(first, hi, count).last().unwrap_or(&0.0) < total {
            hi *= 2.0;
        }
        for _ in 0..80 {
            let growth = 0.5 * (lo + hi);
            if (WallLayers { first, growth, count }).total() > total {
                hi = growth;
            } else {
                lo = growth;
            }
        }
        WallLayers {
            first,
            growth: lo,
            count,
        }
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
        heights(self.first, self.growth_to(1.0, height, n), n)
    }

    /// The growth between `lo` and that of the stack with which `n` layers are `height` high.
    fn growth_to(&self, mut lo: f64, height: f64, n: usize) -> f64 {
        let mut hi = self.growth;
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if *heights(self.first, mid, n).last().unwrap_or(&0.0) > height {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        lo
    }

    /// [`WallLayers::levels`] where the count gives way: as few layers as reach `height` with the growth asked, which is then
    /// lowered until they end there (ADR 1902 D5 and amendment 4).
    fn fewer_levels(&self, height: f64) -> Vec<f64> {
        let all = heights(self.first, self.growth, self.count);
        if height >= self.total() * (1.0 - 1e-12) {
            return all;
        }
        let n = all
            .iter()
            .position(|z| *z >= height * (1.0 - 1e-12))
            .unwrap_or(self.count)
            .max(1);
        match height {
            h if h <= self.first => vec![0.0, h],
            h if h < (1.0 + LEAST_GROWTH) * self.first => heights(0.5 * h, 1.0, 2),
            h => heights(self.first, self.growth_to(LEAST_GROWTH, h, n), n),
        }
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
    /// The point is on the rim of a group without layers that is not plane: no layers at the point.
    BesideCurved,
    /// A triangle of the plane beside the layers would turn over.
    PlaneRoom,
    /// The point has the common stack of two groups with layers.
    Shared,
    /// The triangles of the point turn so far that one direction gives some of them less height.
    OneDirection,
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
            LayerLimit::BesideCurved => "beside a group without layers that is not plane",
            LayerLimit::PlaneRoom => "no room in the plane beside the wall",
            LayerLimit::Shared => "shares its points with the layers of another group",
            LayerLimit::OneDirection => "one direction for faces that turn far",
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
    /// [`LayerLimit::BesideCurved`]: the tags of the groups that are not plane.
    pub beside: Vec<u32>,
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
    /// Area of the triangles that have layers at all three corners, so the count asked.
    pub area_count: f64,
    /// Smallest and largest height of the first layer, over the points that have layers. Over a triangle with a point that
    /// has none, one cell takes all layers.
    pub first: [f64; 2],
    /// Smallest and largest height of all layers together, over the same points.
    pub total: [f64; 2],
    /// Where and why the layers are thinner or stop, by reason.
    pub limits: Vec<LimitedPoints>,
}

/// Points of walls without any layer, joined by edges of the surface, with one reason (ADR 1844 D3).
#[derive(Debug, Clone, PartialEq)]
pub struct BarePlace {
    /// Tags of the groups with layers whose points they are.
    pub groups: BTreeSet<u32>,
    /// The reason.
    pub reason: LayerLimit,
    /// Number of points.
    pub points: usize,
    /// The point nearest to their middle.
    pub place: Vec3,
    /// Diagonal of the box round the triangles of these groups that touch them.
    pub size: f64,
    /// [`LayerLimit::BesideCurved`]: the tags of the groups that are not plane.
    pub beside: BTreeSet<u32>,
}

impl BarePlace {
    /// The place in words.
    pub fn text(&self, names: &BTreeMap<u32, String>) -> String {
        let list = |tags: &BTreeSet<u32>| {
            let of = |t: &u32| names.get(t).cloned().unwrap_or_else(|| format!("tag {t}"));
            format!("'{}'", tags.iter().map(of).collect::<Vec<_>>().join("', '"))
        };
        let beside = match self.beside.is_empty() {
            true => String::new(),
            false => format!(" ({})", list(&self.beside)),
        };
        let help = match self.reason {
            LayerLimit::BesideCurved => "give each plane face of that group a group of its own",
            LayerLimit::SharpEdge => "round the edge or corner, or cut it off",
            _ => "ask for thinner layers, or make more room",
        };
        format!(
            "{}: no layers at {} point{} around {}, over {:.3e}: {}{beside}; {help}",
            list(&self.groups),
            self.points,
            if self.points == 1 { "" } else { "s" },
            at(self.place),
            self.size,
            self.reason.text()
        )
    }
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

/// What [`layers_on_groups`] made.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupReport {
    /// One entry for each group with layers, by tag, and what was asked for it. A point of two such groups is full with
    /// their common stack.
    pub walls: Vec<(WallLayers, RegionLayers)>,
    /// For each of `walls` what was measured in the mesh.
    pub made: Vec<Made>,
    /// For each plane group beside a wall with layers its tag and the largest distance of its points from its plane.
    pub planes: Vec<(u32, f64)>,
    /// Tetrahedra.
    pub tets: usize,
    /// Cells of the layers.
    pub layer_cells: usize,
    /// Counters of the tetrahedral mesher.
    pub tet: TetReport,
    /// How far beside the centre of a face the line between two cells of the layers meets it.
    pub lever: Lever,
    /// Why the inside could not be meshed with higher layers, in the words of the tetrahedral mesher, if all were halved.
    pub inside: Option<String>,
    /// The places without layers.
    pub bare: Vec<BarePlace>,
}

/// Heights of the cells over one wall, measured in the mesh (ADR 1844 D13, D14).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Made {
    /// Smallest and largest height of a cell at the wall: twice the distance of its centre from its face there.
    pub first: [f64; 2],
    /// The wall face under the largest one.
    pub highest: Vec3,
    /// Median and largest ratio of the height of the tetrahedron above a stack to that of the last layer.
    pub step: [f64; 2],
    /// The face between the two cells of the largest ratio.
    pub step_at: Vec3,
}

/// The [`Made`] of each patch of `patches`, in a mesh whose layers begin at cell `start` and come column by column from the wall up.
fn made(mesh: &Mesh, start: usize, patches: &[usize]) -> Vec<Made> {
    let away = |f: usize, c: usize| {
        let s = mesh.face_area_vectors()[f];
        (dot(sub(mesh.face_centres()[f], mesh.cell_centres()[c]), s) / norm(s)).abs()
    };
    let none = Made {
        first: [f64::INFINITY, 0.0],
        highest: [0.0; 3],
        step: [0.0; 2],
        step_at: [0.0; 3],
    };
    let mut out = vec![none; patches.len()];
    // the cells at the walls in order, each with its wall
    let mut feet = BTreeMap::new();
    for (k, &p) in patches.iter().enumerate() {
        for f in mesh.patches()[p].faces() {
            let c = mesh.owner()[f];
            feet.insert(c, k);
            let h = 2.0 * away(f, c);
            out[k].first[0] = out[k].first[0].min(h);
            if h > out[k].first[1] {
                (out[k].first[1], out[k].highest) = (h, mesh.face_centres()[f]);
            }
        }
    }
    let mut steps = vec![Vec::new(); patches.len()];
    for (f, &n) in mesh.neighbour().iter().enumerate() {
        let (free, layer) = (mesh.owner()[f].min(n), mesh.owner()[f].max(n));
        if free >= start || layer < start {
            continue;
        }
        let Some((_, &k)) = feet.range(..=layer).next_back() else {
            continue;
        };
        let ratio = 2.0 * away(f, free) / away(f, layer);
        steps[k].push(ratio);
        if ratio > out[k].step[1] {
            (out[k].step[1], out[k].step_at) = (ratio, mesh.face_centres()[f]);
        }
    }
    for (m, all) in out.iter_mut().zip(&mut steps) {
        all.sort_by(f64::total_cmp);
        m.step[0] = all.get(all.len() / 2).copied().unwrap_or(0.0);
    }
    out
}

/// How far beside the centre of a face the line between its two cells meets the plane of the face, in layers (F-1747,
/// ADR 1803). Where a wall has a kink the line crosses the face at another distance from the wall, and with thin layers that
/// is many layers away; what a solver puts right there with a steep gradient can be far too large.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lever {
    /// The largest one: the way from that place to the centre of the face, along the normal of any face of the two cells, in
    /// parts of the distance from the centre of the cell to that face.
    pub most: f64,
    /// The centre of the face with the largest one.
    pub place: Vec3,
    /// The faces above 1.
    pub above_one: usize,
}

/// The [`Lever`] of the inner faces between cells from number `first` on.
pub fn lever(mesh: &Mesh, first: usize) -> Lever {
    let (own, cf, cc) = (mesh.owner(), mesh.face_centres(), mesh.cell_centres());
    let mut l = Lever {
        most: 0.0,
        place: [0.0; 3],
        above_one: 0,
    };
    for (f, &n) in mesh.neighbour().iter().enumerate() {
        let p = own[f];
        if p.min(n) < first {
            continue;
        }
        let (normal, d) = (mesh.face_area_vectors()[f], sub(cc[n], cc[p]));
        let at = dot(sub(cf[f], cc[p]), normal) / dot(d, normal);
        let way = sub(cf[f], add(cc[p], scale(d, at)));
        let of = |c: usize| {
            mesh.cell_faces(c).iter().fold(0.0f64, |m, &g| {
                let s = mesh.face_area_vectors()[g];
                m.max((dot(way, s) / dot(sub(cf[g], cc[c]), s)).abs())
            })
        };
        let most = of(p).max(of(n));
        l.above_one += (most > 1.0) as usize;
        if most > l.most {
            (l.most, l.place) = (most, cf[f]);
        }
    }
    l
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
    /// The stack asked for over each triangle, none without layers.
    wanted: &'a [Option<WallLayers>],
    /// The stack at each point, of no layers off the walls.
    asked: Vec<WallLayers>,
    /// The plane groups beside the walls, and those at each point of a wall.
    planes: Vec<Plane>,
    on: Vec<Vec<usize>>,
    /// The groups at each point of a wall that have no layers and are not plane.
    curved: Vec<Vec<u32>>,
    /// Displacement of the points of the planes.
    moved: Vec<Vec3>,
    /// Offset at height 1, zero where there are no layers.
    dir: Vec<Vec3>,
    /// The least height over a triangle of the point, as a part of `height`: below 1 where one direction does not serve all.
    least: Vec<f64>,
    /// Height of all layers together.
    height: Vec<f64>,
    limit: Vec<Option<LayerLimit>>,
    levels: Vec<Vec<f64>>,
    /// Whether the count gives way at the point where there is less room, and the layers it has; `levels` goes on with the last.
    fewer: Vec<bool>,
    used: Vec<usize>,
    edges: Vec<(usize, usize, f64)>,
    /// Edges between two points of the walls that lie in a plane.
    chords: Vec<(usize, usize, f64)>,
    /// What the tetrahedral mesher said when all heights were halved last.
    inside: Option<String>,
}

impl<'a> Columns<'a> {
    /// With `best` a point whose usual direction leans too far gets the best one (ADR 1844 D6).
    fn new(s: &'a TriSurface, wanted: &'a [Option<WallLayers>], best: bool) -> Self {
        let n = s.points.len();
        let mut normals: Vec<Vec<(Vec3, f64)>> = vec![Vec::new(); n];
        let mut stacks: Vec<Vec<WallLayers>> = vec![Vec::new(); n];
        for (i, t) in s.tris.iter().enumerate() {
            let Some(w) = wanted[i] else { continue };
            for &v in t {
                if !stacks[v].contains(&w) {
                    stacks[v].push(w);
                }
            }
            let a = s.tri_area_vector(i);
            let u = scale(a, 1.0 / norm(a));
            for k in 0..3 {
                let p = s.points[t[k]];
                let (e, f) = (sub(s.points[t[(k + 1) % 3]], p), sub(s.points[t[(k + 2) % 3]], p));
                normals[t[k]].push((u, 1.0 - dot(e, f) / (norm(e) * norm(f))));
            }
        }
        let none = WallLayers {
            first: 0.0,
            growth: 1.0,
            count: 0,
        };
        let common = |w: &Vec<WallLayers>| if w.is_empty() { none } else { WallLayers::common(w) };
        let mut c = Columns {
            s,
            inside: None,
            wanted,
            asked: stacks.iter().map(common).collect(),
            planes: Vec::new(),
            on: vec![Vec::new(); n],
            curved: vec![Vec::new(); n],
            moved: vec![[0.0; 3]; n],
            dir: vec![[0.0; 3]; n],
            least: vec![1.0; n],
            height: vec![0.0; n],
            limit: vec![None; n],
            levels: vec![Vec::new(); n],
            fewer: vec![false; n],
            used: Vec::new(),
            edges: Vec::new(),
            chords: Vec::new(),
        };
        c.find_planes();
        for (v, ns) in normals.iter().enumerate() {
            let asked = c.asked[v];
            if !c.curved[v].is_empty() {
                c.limit[v] = Some(LayerLimit::BesideCurved);
                continue;
            }
            let planes: Vec<Vec3> = c.on[v].iter().map(|&p| c.planes[p].normal).collect();
            let offset = |ns: &[(Vec3, f64)]| match planes.is_empty() {
                true => offset(ns),
                false => offset_in_planes(ns, &planes),
            };
            if ns.is_empty() {
                continue;
            }
            let d = offset(ns);
            let l = norm(d);
            if ns.iter().all(|&(u, _)| dot(u, d) >= COS_LEAN * l) && l > 0.0 {
                c.dir[v] = d;
                c.height[v] = asked.total();
            } else {
                match best.then(|| best_direction(ns, &planes)).flatten() {
                    Some((d, least)) => {
                        (c.dir[v], c.least[v]) = (d, least);
                        c.height[v] = asked.total();
                    }
                    None => c.limit[v] = Some(LayerLimit::SharpEdge),
                }
            }
        }
        for (&(a, b), of) in &edge_groups(&s.tris) {
            if !normals[a].is_empty() && !normals[b].is_empty() {
                let e = (a, b, norm(sub(s.points[b], s.points[a])));
                if of.iter().any(|&(i, _)| wanted[i].is_some()) {
                    c.edges.push(e);
                } else {
                    c.chords.push(e);
                }
            }
        }
        c
    }

    /// The groups without layers that touch a wall with layers: the plane ones, and the others.
    fn find_planes(&mut self) {
        let s = self.s;
        let mut groups: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (i, t) in s.tris.iter().enumerate() {
            if self.wanted[i].is_none() && t.iter().any(|&v| self.asked[v].count > 0) {
                groups.entry(s.tags[i]).or_default();
            }
        }
        if groups.is_empty() {
            return;
        }
        for (i, tag) in s.tags.iter().enumerate() {
            if self.wanted[i].is_none() {
                if let Some(g) = groups.get_mut(tag) {
                    g.push(i);
                }
            }
        }
        for (tag, tris) in groups {
            let rim: BTreeSet<usize> = tris
                .iter()
                .flat_map(|&i| s.tris[i])
                .filter(|&v| self.asked[v].count > 0)
                .collect();
            if let Some(p) = Plane::of(s, tag, tris) {
                rim.iter().for_each(|&v| self.on[v].push(self.planes.len()));
                self.planes.push(p);
            } else {
                rim.iter().for_each(|&v| self.curved[v].push(tag));
            }
        }
        let mut tags: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); s.points.len()];
        for (t, &tag) in s.tris.iter().zip(&s.tags) {
            t.iter().for_each(|&v| _ = tags[v].insert(tag));
        }
        for p in &mut self.planes {
            p.sort_points(s, |v| self.asked[v].count > 0, &tags);
        }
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
        for (a, b, l) in self.chords.clone() {
            let e = sub(self.s.points[b], self.s.points[a]);
            let shrink = dot(sub(self.dir[b], self.dir[a]), e);
            if shrink > 0.0 {
                let h = (1.0 - KEEP) * l * l / shrink;
                self.lower(a, h, LayerLimit::PlaneRoom);
                self.lower(b, h, LayerLimit::PlaneRoom);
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
                    let own =
                        self.wanted[i].is_none() && self.on[v].iter().any(|&p| self.planes[p].tag == self.s.tags[i]);
                    if !own && !self.s.tris[i].contains(&v) {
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
        let least = |w: &WallLayers| LEAST * w.first * w.count as f64;
        loop {
            let mut changed = false;
            for v in 0..self.height.len() {
                if self.height[v] > 0.0 && self.height[v] < least(&self.asked[v]) {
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
        self.used = self.asked.iter().map(|w| w.count).collect();
        for v in 0..self.height.len() {
            let (h, n) = (self.height[v], self.asked[v].count);
            self.levels[v] = match h > 0.0 {
                true if self.fewer[v] => self.asked[v].fewer_levels(h),
                true => self.asked[v].levels(h),
                false => vec![0.0; n + 1],
            };
            if self.fewer[v] {
                self.used[v] = if h > 0.0 { self.levels[v].len() - 1 } else { 1 };
                let top = self.levels[v].last().copied().unwrap_or(0.0);
                self.levels[v].resize(n + 1, top);
            }
        }
    }

    fn point(&self, v: usize, level: usize) -> Vec3 {
        sub(self.s.points[v], scale(self.dir[v], self.levels[v][level]))
    }

    /// The point of the envelope.
    fn top(&self, v: usize) -> Vec3 {
        self.point(v, self.asked[v].count)
    }

    /// Moves the points of the planes after the envelope of the walls (ADR 1805 D4) and returns the points of the walls
    /// beside a triangle that has turned over.
    fn spread(&mut self, env: &mut [Vec3]) -> Result<BTreeSet<usize>> {
        let mut bad = BTreeSet::new();
        let s = self.s;
        for p in &self.planes {
            for &v in &p.rim {
                self.moved[v] = sub(env[v], s.points[v]);
            }
        }
        for p in &self.planes {
            for (from, to, between) in &p.sides {
                for &(v, x) in between {
                    self.moved[v] = add(scale(self.moved[*from], 1.0 - x), scale(self.moved[*to], x));
                }
            }
        }
        for p in &self.planes {
            cancel::point();
            p.relax(&mut self.moved);
            for &v in &p.points {
                if self.asked[v].count == 0 {
                    env[v] = add(s.points[v], self.moved[v]);
                }
            }
            let apex = add(p.at, scale(p.normal, p.extent));
            for &i in &p.tris {
                let side = |pts: &[Vec3]| {
                    let [a, b, c] = s.tris[i].map(|v| pts[v]);
                    orient3d(a, b, c, apex)
                };
                if side(env) == side(&s.points) {
                    continue;
                }
                let centre = scale(s.tri_points(i).iter().fold([0.0; 3], |m, &x| add(m, x)), 1.0 / 3.0);
                let far = |v: usize| norm(sub(s.points[v], centre));
                let high = || p.rim.iter().copied().filter(|&v| self.height[v] > 0.0);
                let near = high().map(far).fold(f64::INFINITY, f64::min);
                if near == f64::INFINITY {
                    return merr(format!("layers: a plane has no room near {}", at(centre)));
                }
                bad.extend(high().filter(|&v| far(v) <= 1.5 * near));
            }
        }
        Ok(bad)
    }

    /// Lets the first height pass over from one stack to the next by [`FIRST_STEP`] at most, at the points where the count may
    /// give way; the total and the count that were asked stay (ADR 1902 D7 and amendment 5).
    fn pass_over(&mut self) {
        let mut first: Vec<f64> = self.asked.iter().map(|w| w.first).collect();
        loop {
            let mut changed = false;
            for &(a, b, _) in &self.edges {
                for (v, w) in [(a, b), (b, a)] {
                    if self.fewer[v] && first[v] > FIRST_STEP * first[w] * (1.0 + 1e-12) {
                        first[v] = FIRST_STEP * first[w];
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        for (v, f) in first.into_iter().enumerate() {
            if f < self.asked[v].first {
                self.asked[v] = self.asked[v].with_first(f);
                // a single layer is as high as its first
                self.height[v] = self.height[v].min(self.asked[v].total());
            }
        }
    }

    fn halve(&mut self, points: &BTreeSet<usize>, why: LayerLimit) {
        for &v in points {
            self.lower(v, 0.5 * self.height[v], why);
        }
    }

    /// Lowers the layers until every cell is positive and the envelope does not cross itself. Returns the envelope.
    /// The triangles of the envelope `env`: those of the surface, in the planes with Delaunay diagonals. The layers push the
    /// points of a plane together, and a diagonal that is not Delaunay costs the filling many points (ADR 1805). A triangle
    /// under layers never changes, since a prism stands on it.
    fn turned(&self, env: &[Vec3]) -> Vec<[usize; 3]> {
        if self.planes.is_empty() {
            return self.s.tris.clone();
        }
        let n = self.s.tris.len() as u32;
        let tags = (0..n).zip(self.wanted).zip(&self.s.tags);
        let s = TriSurface {
            points: env.to_vec(),
            tris: self.s.tris.clone(),
            tags: tags
                .map(|((i, w), tag)| if w.is_some() { i } else { n + tag })
                .collect(),
        };
        flat_delaunay(&s).map_or(s.tris, |s| s.tris)
    }

    fn make_valid(&mut self) -> Result<Vec<Vec3>> {
        loop {
            cancel::point();
            self.settle();
            let mut bad = BTreeSet::new();
            for (t, w) in self.s.tris.iter().zip(self.wanted) {
                let Some(w) = w else { continue };
                let closed = t.map(|v| self.height[v] <= 0.0);
                if closed == [true; 3] {
                    continue;
                }
                // the last cell reaches the top from the level before it, as `join` makes them
                let n = t.iter().map(|&v| self.used[v]).min().unwrap_or(0).min(w.count);
                let above = |v: usize, k: usize| if k == n { self.top(v) } else { self.point(v, k) };
                let wrong =
                    (0..n).any(|k| !cell_positive(*t, t.map(|v| self.point(v, k)), t.map(|v| above(v, k + 1)), closed));
                if wrong {
                    bad.extend(t.iter().copied().filter(|&v| self.height[v] > 0.0));
                }
            }
            if !bad.is_empty() {
                self.halve(&bad, LayerLimit::InvalidCell);
                continue;
            }
            let mut env: Vec<Vec3> = (0..self.height.len()).map(|v| self.top(v)).collect();
            let turned = self.spread(&mut env)?;
            if !turned.is_empty() {
                self.halve(&turned, LayerLimit::PlaneRoom);
                continue;
            }
            let high = |i: usize| self.s.tris[i].iter().any(|&v| self.height[v] > 0.0);
            for (i, j) in crossings(&env, &self.s.tris, high) {
                let both = self.s.tris[i].iter().chain(&self.s.tris[j]);
                bad.extend(both.copied().filter(|&v| self.height[v] > 0.0));
            }
            if bad.is_empty() {
                return Ok(env);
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

/// As [`offset`], among the vectors that lie in all of `planes`, given by their unit normals; zero where there is none.
fn offset_in_planes(normals: &[(Vec3, f64)], planes: &[Vec3]) -> Vec3 {
    let m = planes[0];
    let other = planes.iter().map(|&q| cross(m, q)).find(|l| norm(*l) > 1e-6);
    let sum: f64 = normals.iter().map(|n| n.1).sum();
    let (u, v) = match other {
        Some(l) => {
            let l = unit(l);
            if planes.iter().any(|&q| dot(q, l).abs() > 1e-6) {
                return [0.0; 3];
            }
            (l, [0.0; 3])
        }
        None => {
            let least = (0..3).fold(0, |a, k| if m[k].abs() < m[a].abs() { k } else { a });
            let mut axis = [0.0; 3];
            axis[least] = 1.0;
            let u = unit(cross(m, axis));
            (u, cross(m, u))
        }
    };
    let (mut uu, mut uv, mut vv, mut bu, mut bv) = (1e-5 * sum, 0.0, 1e-5 * sum, 0.0, 0.0);
    for &(n, w) in normals {
        let (a, b) = (dot(n, u), dot(n, v));
        uu += w * a * a;
        uv += w * a * b;
        vv += w * b * b;
        bu += w * a;
        bv += w * b;
    }
    let det = uu * vv - uv * uv;
    let d = add(scale(u, (bu * vv - bv * uv) / det), scale(v, (bv * uu - bu * uv) / det));
    if d.iter().all(|x| x.is_finite()) {
        d
    } else {
        [0.0; 3]
    }
}

/// The direction in all of `planes` whose largest angle to a normal is the smallest, if that is within 80 degrees: the middle
/// of the smallest cap round the normals, which two or three of them fix (ADR 1844 D6). Its length gives the height 1 over the
/// triangle most nearly square to it; the second value is the least height over a triangle.
fn best_direction(normals: &[(Vec3, f64)], planes: &[Vec3]) -> Option<(Vec3, f64)> {
    let mut ns: Vec<Vec3> = Vec::new();
    for &(n, _) in normals {
        // the triangles of one plane count once
        if ns.iter().all(|&m| norm(sub(m, n)) > 1e-9) {
            ns.push(n);
        }
    }
    let mut best = (0.0, [0.0; 3]);
    let mut take = |d: Vec3| {
        let l = norm(d);
        if l > 1e-9 {
            for d in [scale(d, 1.0 / l), scale(d, -1.0 / l)] {
                let worst = ns.iter().map(|&n| dot(n, d)).fold(f64::INFINITY, f64::min);
                if worst > best.0 {
                    best = (worst, d);
                }
            }
        }
    };
    let pairs = || (0..ns.len()).flat_map(|i| (0..i).map(move |j| (i, j)));
    if let Some(&m) = planes.first() {
        let line = planes.iter().map(|&q| cross(m, q)).find(|&l| norm(l) > 1e-6);
        if let Some(l) = line {
            if planes.iter().all(|&q| dot(q, unit(l)).abs() <= 1e-6) {
                take(l);
            }
        } else {
            ns.iter().for_each(|&n| take(sub(n, scale(m, dot(n, m)))));
            pairs().for_each(|(i, j)| take(cross(m, sub(ns[i], ns[j]))));
        }
    } else {
        ns.iter().for_each(|&n| take(n));
        for (i, j) in pairs() {
            take(add(ns[i], ns[j]));
            (0..j).for_each(|k| take(cross(sub(ns[i], ns[k]), sub(ns[j], ns[k]))));
        }
    }
    let (worst, d) = best;
    let most = ns.iter().map(|&n| dot(n, d)).fold(0.0, f64::max);
    (worst >= COS_BEST).then(|| (scale(d, 1.0 / most), worst / most))
}

/// Points, each with its share or weight.
type Shares = Vec<(usize, f64)>;

/// A plane group beside a wall with layers.
struct Plane {
    tag: u32,
    /// A point of it and its unit normal, which is exactly an axis where the plane is square to one.
    at: Vec3,
    normal: Vec3,
    extent: f64,
    tris: Vec<usize>,
    points: Vec<usize>,
    /// Its points on a wall with layers.
    rim: Vec<usize>,
    /// Its edges to other groups without layers: the two ends, and the points between with their share of the length.
    sides: Vec<(usize, usize, Shares)>,
    /// Every other point, with the weights of its neighbours, which sum to 1.
    inner: Vec<(usize, Shares)>,
}

impl Plane {
    /// The group `tag` of the triangles `tris`, without its rim and sides, if it is plane.
    fn of(s: &TriSurface, tag: u32, tris: Vec<usize>) -> Option<Plane> {
        let points: BTreeSet<usize> = tris.iter().flat_map(|&i| s.tris[i]).collect();
        let points: Vec<usize> = points.into_iter().collect();
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for &v in &points {
            for d in 0..3 {
                lo[d] = lo[d].min(s.points[v][d]);
                hi[d] = hi[d].max(s.points[v][d]);
            }
        }
        let extent = norm(sub(hi, lo));
        let area = tris.iter().fold([0.0; 3], |a, &i| add(a, s.tri_area_vector(i)));
        let mut normal = unit(area);
        if let Some(k) = (0..3).find(|&d| lo[d] == hi[d]) {
            normal = [0.0; 3];
            normal[k] = if area[k] < 0.0 { -1.0 } else { 1.0 };
        }
        let centre = scale(
            points.iter().fold([0.0; 3], |c, &v| add(c, s.points[v])),
            1.0 / points.len() as f64,
        );
        let flat = norm(area) > 0.0
            && points
                .iter()
                .all(|&v| dot(sub(s.points[v], centre), normal).abs() <= PLANE * extent);
        flat.then_some(Plane {
            tag,
            at: centre,
            normal,
            extent,
            tris,
            points,
            rim: Vec::new(),
            sides: Vec::new(),
            inner: Vec::new(),
        })
    }

    /// Sorts the points: those of the rim (`wall`), those of the sides, and the inner ones with their weights.
    fn sort_points(&mut self, s: &TriSurface, wall: impl Fn(usize) -> bool, tags: &[BTreeSet<u32>]) {
        self.rim = self.points.iter().copied().filter(|&v| wall(v)).collect();
        // the edges to other groups without layers; a chain of them ends where a third group comes in
        let mut next: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        let own: Vec<[usize; 3]> = self.tris.iter().map(|&i| s.tris[i]).collect();
        let open: Vec<(usize, usize)> = edge_groups(&own)
            .into_iter()
            .filter(|(_, of)| of.len() == 1)
            .map(|(e, _)| e)
            .collect();
        for &(a, b) in &open {
            // the edge of a wall is no side, but an edge that only joins two points of walls is
            next.entry(a).or_default().push(b);
            next.entry(b).or_default().push(a);
        }
        let end = |v: usize| wall(v) || tags[v].len() > 2 || next[&v].len() != 2;
        let mut on_side: BTreeSet<usize> = next.keys().copied().collect();
        for (&a, list) in next.iter().filter(|(&v, _)| end(v)) {
            for &b in list {
                let (mut last, mut v) = (a, b);
                let mut length = norm(sub(s.points[v], s.points[last]));
                let mut between = Vec::new();
                while !end(v) {
                    between.push((v, length));
                    let step = next[&v].iter().copied().find(|&w| w != last).unwrap_or(last);
                    length += norm(sub(s.points[step], s.points[v]));
                    (last, v) = (v, step);
                }
                // each chain is met from both ends
                if !between.is_empty() && (a, b) <= (v, last) {
                    between.iter_mut().for_each(|x| x.1 /= length);
                    self.sides.push((a, v, between));
                }
            }
        }
        on_side.extend(&self.rim);
        let mut weights: BTreeMap<usize, BTreeMap<usize, f64>> = BTreeMap::new();
        for t in &own {
            for k in 0..3 {
                let (v, a, b) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
                if on_side.contains(&v) {
                    continue;
                }
                let (e, f) = (sub(s.points[a], s.points[v]), sub(s.points[b], s.points[v]));
                let (p, q) = (norm(e), norm(f));
                // the tangent of half the angle at the point (Floater, Mean value coordinates, 2003)
                let half = (p * q - dot(e, f)) / norm(cross(e, f));
                let w = weights.entry(v).or_default();
                *w.entry(a).or_insert(0.0) += half / p;
                *w.entry(b).or_insert(0.0) += half / q;
            }
        }
        for (v, w) in weights {
            let sum: f64 = w.values().sum();
            self.inner.push((v, w.into_iter().map(|(a, x)| (a, x / sum)).collect()));
        }
    }

    /// Every inner point's displacement becomes the weighted mean of those of its neighbours.
    fn relax(&self, moved: &mut [Vec3]) {
        let size = |u: Vec3| u.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        for _ in 0..SWEEPS {
            let (mut change, mut most) = (0.0f64, 0.0f64);
            for (v, w) in &self.inner {
                let u = w.iter().fold([0.0; 3], |u, &(a, x)| add(u, scale(moved[a], x)));
                change = change.max(size(sub(u, moved[*v])));
                moved[*v] = u;
            }
            for &v in &self.points {
                most = most.max(size(moved[v]));
            }
            if change <= STILL * most {
                break;
            }
        }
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
    fn add(&mut self, cell: usize, ids: &[usize]) -> [u32; 4] {
        let (mut l, mut n) = ([NO; 4], 0);
        for &v in ids {
            if !l[..n].contains(&(v as u32)) {
                l[n] = v as u32;
                n += 1;
            }
        }
        let mut key = l;
        key.sort_unstable();
        if n >= 3 {
            self.0.push((key, cell as u32, l));
        }
        key
    }
}

/// The columns of points between wall and envelope: the numbers from `start` on, each column from the wall up, and then the
/// point of the envelope.
struct Stacks {
    start: usize,
    /// The column of each point from `start` on.
    of: Vec<u32>,
    /// First point, number of points and point of the envelope of each column.
    columns: Vec<(usize, usize, usize)>,
}

impl Stacks {
    /// The points of a loop, with those of a column between where it goes along one.
    fn list(&self, l: [u32; 4]) -> Vec<usize> {
        let ids: Vec<usize> = l.iter().filter(|&&v| v != NO).map(|&v| v as usize).collect();
        let column = |p: usize| p.checked_sub(self.start).map(|i| self.columns[self.of[i] as usize]);
        // the numbers in the column of `p` between `p` and `q`, from the wall up
        let between = |p: usize, q: usize| match column(p) {
            Some((base, n, top)) if q == top => p + 1..base + n,
            Some((base, n, _)) if (base..base + n).contains(&q) && q > p => p + 1..q,
            _ => 0..0,
        };
        let mut out = Vec::with_capacity(ids.len());
        for (i, &p) in ids.iter().enumerate() {
            let q = ids[(i + 1) % ids.len()];
            out.push(p);
            out.extend(between(p, q));
            out.extend(between(q, p).rev());
        }
        out
    }
}

fn join(tm: &TetMesh, c: &Columns, env: &TriSurface, names: &BTreeMap<u32, String>) -> Result<Joined> {
    let from = weights(tm, &env.points, &env.tris)?;
    let wanted = |g: u32| c.wanted[g as usize];
    // the levels at each point of a wall: as many as the highest count around it
    let mut count = vec![0; tm.points.len()];
    for (t, &g) in tm.surface.tris.iter().zip(&tm.surface.tags) {
        if let Some(w) = wanted(g) {
            t.iter().for_each(|&v| count[v] = w.count.max(count[v]));
        }
    }
    // the points of every column; its last level is the point of the envelope itself
    let mut points = tm.points.clone();
    let mut base = vec![None; tm.points.len()];
    let mut stacks = Stacks {
        start: points.len(),
        of: Vec::new(),
        columns: Vec::new(),
    };
    for (v, w) in from.iter().enumerate() {
        let Some(w) = w else { continue };
        // no more than the layers of the points that it lies between
        let used = w.iter().filter(|x| x.1 != 0.0).map(|x| c.used[x.0]).max();
        count[v] = count[v].min(used.unwrap_or(0));
        if count[v] == 0 || !w.iter().any(|&(p, x)| x != 0.0 && c.height[p] > 0.0) {
            continue;
        }
        base[v] = Some(points.len());
        stacks.of.extend(vec![stacks.columns.len() as u32; count[v]]);
        stacks.columns.push((points.len(), count[v], v));
        for k in 0..count[v] {
            points.push(if w[0].1 == 1.0 {
                c.point(w[0].0, k)
            } else {
                w.iter().fold([0.0; 3], |s, &(p, x)| add(s, scale(c.point(p, k), x)))
            });
        }
    }
    // level `TOP` is the point of the envelope
    const TOP: usize = usize::MAX;
    let id = |v: usize, k: usize| match base[v] {
        Some(b) if k < count[v] => b + k,
        _ => v,
    };
    let walls = || {
        let tris = tm.surface.tris.iter().zip(&tm.surface.tags);
        // a triangle has as many cells as the point with the fewest layers, and the last one reaches the top (ADR 1902 D6)
        let least = |t: &[usize; 3]| t.iter().map(|&v| count[v]).min().unwrap_or(0);
        let with = tris.filter_map(move |(t, &g)| wanted(g).map(|w| (t, g, w.count.min(least(t)))));
        with.filter(|(t, _, _)| t.iter().any(|&v| base[v].is_some()))
    };
    if points.len().max(tm.cells.len() + walls().map(|w| w.2).sum::<usize>()) >= NO as usize {
        return merr("layers: more points or cells than fit into 32 bits");
    }
    // beside a point without layers one cell takes all levels, or its centre would lie far to the side of its wall face
    let cells_over = |t: &[usize; 3], n: usize| if t.iter().any(|&v| base[v].is_none()) { 1 } else { n };
    let edge = |t: &[usize; 3], a: usize| (t[a].min(t[(a + 1) % 3]), t[a].max(t[(a + 1) % 3]));
    // over each edge the faces of the side that has more cells, and the group of a triangle beside the walls
    let mut faces_over: HashMap<(usize, usize), usize> = HashMap::new();
    for (t, _, n) in walls() {
        for a in 0..3 {
            let m = faces_over.entry(edge(t, a)).or_insert(1);
            *m = cells_over(t, n).max(*m);
        }
    }
    let mut rim: HashMap<(usize, usize), u32> = HashMap::new();
    for (t, &g) in tm.surface.tris.iter().zip(&tm.surface.tags) {
        if wanted(g).is_none() {
            let of = |a| edge(t, a);
            let on = (0..3).map(of).filter(|e| faces_over.contains_key(e));
            rim.extend(on.map(|e| (e, c.s.tags[g as usize])));
        }
    }
    let mut side_of: HashMap<[u32; 4], u32> = HashMap::new();
    let mut faces = Faces::default();
    for (i, t) in tm.cells.iter().enumerate() {
        for f in [[1, 2, 3], [0, 3, 2], [0, 1, 3], [0, 2, 1]] {
            faces.add(i, &f.map(|k| t[k]));
        }
    }
    let mut bad = BTreeSet::new();
    let mut cells = tm.cells.len();
    for (t, g, n) in walls() {
        let closed = t.map(|v| base[v].is_none());
        let level = |k: usize, of: usize| t.map(|v| id(v, if k == of { TOP } else { k }));
        for k in 0..n {
            let (lo, up) = (level(k, n), level(k + 1, n));
            if !cell_positive(*t, lo.map(|v| points[v]), up.map(|v| points[v]), closed) {
                bad.extend(c.s.tris[g as usize].iter().copied().filter(|&v| c.height[v] > 0.0));
            }
        }
        // the last cell takes all levels from its own on, and has the faces of a neighbour with more of them
        let over = cells_over(t, n);
        for k in 0..over {
            let (lo, up) = (level(k, over), level(k + 1, over));
            faces.add(cells, &lo);
            faces.add(cells, &[up[0], up[2], up[1]]);
            for a in 0..3 {
                let b = (a + 1) % 3;
                let e = edge(t, a);
                let all = faces_over[&e];
                for j in k..if k + 1 == over { all } else { k + 1 } {
                    let (lo, up) = (level(j, all), level(j + 1, all));
                    let key = faces.add(cells, &[lo[b], lo[a], up[a], up[b]]);
                    if let Some(&tag) = rim.get(&e) {
                        side_of.insert(key, tag);
                    }
                }
            }
            cells += 1;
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
            .push(if wanted(g).is_some() { t.map(|v| id(v, 0)) } else { *t });
    }
    // the side faces of the layers on the rim of a group without them
    let mut sides: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (k, f) in free.iter().enumerate() {
        if let Some(&tag) = side_of.get(&f.0) {
            sides.entry(tag).or_default().push(k);
        }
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
        let more = sides.get(&tag).map_or(&[][..], Vec::as_slice);
        for &k in more {
            lists.push(stacks.list(free[k].2));
            owner.push(free[k].1 as usize);
        }
        let name = names.get(&tag).cloned().unwrap_or_else(|| match tag {
            0 => "wall".to_string(),
            _ => format!("wall{tag}"),
        });
        patches.push((name, PatchKind::Wall, tris.len() + more.len()));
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
    let high = |v: usize| c.height[v] > 0.0 && c.height[v] >= c.asked[v].total() * (1.0 - 1e-12);
    // rounding alone is no lower height
    let level = |v: usize| c.least[v] >= 1.0 - 1e-6;
    let full = |v: usize| high(v) && level(v);
    let of = |&tag: &u32| {
        let mut r = RegionLayers {
            tag,
            area: 0.0,
            area_full: 0.0,
            area_count: 0.0,
            first: [f64::INFINITY, 0.0],
            total: [f64::INFINITY, 0.0],
            limits: Vec::new(),
        };
        let mut points: BTreeSet<usize> = BTreeSet::new();
        let mut own = None;
        for (i, t) in c.s.tris.iter().enumerate().filter(|(i, _)| c.s.tags[*i] == tag) {
            let a = norm(c.s.tri_area_vector(i));
            r.area += a;
            if t.iter().all(|&v| full(v)) {
                r.area_full += a;
            }
            if t.iter().all(|&v| c.height[v] > 0.0 && c.used[v] == c.asked[v].count) {
                r.area_count += a;
            }
            points.extend(t);
            own = c.wanted[i];
        }
        let mut limits: BTreeMap<LayerLimit, LimitedPoints> = BTreeMap::new();
        for &v in &points {
            let part = if level(v) { 1.0 } else { c.least[v] };
            let h = part * c.height[v];
            if h > 0.0 {
                let (first, all) = (c.levels[v][1], c.levels[v][c.asked[v].count]);
                r.first = [r.first[0].min(part * first), r.first[1].max(first)];
                r.total = [r.total[0].min(part * all), r.total[1].max(all)];
            }
            let shared = own.is_some_and(|w| w != c.asked[v]).then_some(LayerLimit::Shared);
            let leans = (!level(v)).then_some(LayerLimit::OneDirection);
            let Some(reason) = c.limit[v].filter(|_| !high(v)).or(leans).or(shared) else {
                continue;
            };
            let e = limits.entry(reason).or_insert(LimitedPoints {
                reason,
                points: 0,
                stopped: 0,
                least: f64::INFINITY,
                place: c.s.points[v],
                beside: Vec::new(),
            });
            for g in &c.curved[v] {
                if !e.beside.contains(g) {
                    e.beside.push(*g);
                }
            }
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

/// The places without layers, in the order of their first points.
fn bare(c: &Columns) -> Vec<BarePlace> {
    let s = c.s;
    let without = |v: usize| c.asked[v].count > 0 && c.height[v] <= 0.0;
    let why = |v: usize| c.limit[v].unwrap_or(LayerLimit::SharpEdge);
    let mut next: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &(a, b, _) in &c.edges {
        if without(a) && without(b) && why(a) == why(b) {
            next.entry(a).or_default().push(b);
            next.entry(b).or_default().push(a);
        }
    }
    let mut around: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, t) in s.tris.iter().enumerate().filter(|(i, _)| c.wanted[*i].is_some()) {
        for &v in t.iter().filter(|&&v| without(v)) {
            around.entry(v).or_default().push(i);
        }
    }
    let mut seen: BTreeSet<usize> = BTreeSet::new();
    let mut out = Vec::new();
    for &start in around.keys() {
        if !seen.insert(start) {
            continue;
        }
        let mut points = vec![start];
        let mut i = 0;
        while i < points.len() {
            for &w in next.get(&points[i]).map_or(&[][..], Vec::as_slice) {
                if seen.insert(w) {
                    points.push(w);
                }
            }
            i += 1;
        }
        let sum = points.iter().fold([0.0; 3], |m, &v| add(m, s.points[v]));
        let middle = scale(sum, 1.0 / points.len() as f64);
        let far = |v: usize| norm(sub(s.points[v], middle));
        let place = points.iter().fold(start, |a, &b| if far(b) < far(a) { b } else { a });
        let tris = || points.iter().flat_map(|v| &around[v]);
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for &p in tris().flat_map(|&i| &s.tris[i]) {
            for d in 0..3 {
                lo[d] = lo[d].min(s.points[p][d]);
                hi[d] = hi[d].max(s.points[p][d]);
            }
        }
        out.push(BarePlace {
            groups: tris().map(|&i| s.tags[i]).collect(),
            reason: why(start),
            points: points.len(),
            place: s.points[place],
            size: norm(sub(hi, lo)),
            beside: points.iter().flat_map(|&v| c.curved[v].iter().copied()).collect(),
        });
    }
    out
}

/// Refuses walls of the groups `whole` with a place without layers: one line for each.
fn refuse_bare(c: &Columns, whole: &BTreeSet<u32>, names: &BTreeMap<u32, String>) -> Result<()> {
    if whole.is_empty() {
        return Ok(());
    }
    let places = bare(c).into_iter().filter(|p| !p.groups.is_disjoint(whole));
    let lines: Vec<String> = places.map(|p| p.text(names)).collect();
    match lines.is_empty() {
        true => Ok(()),
        false => merr(format!("{BARE}{}", lines.join("\n"))),
    }
}

/// How the message of [`layers_on_whole_groups`] begins where it refuses places without layers; a line for each follows.
pub const BARE: &str = "layers: incomplete\n";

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
    check_surface(surface)?;
    let chosen = chosen_shells(surface, regions, names)?;
    check_crossings(surface)?;
    let wanted: Vec<Option<WallLayers>> = chosen.iter().map(|&with| with.then_some(layers)).collect();
    let mut c = Columns::new(surface, &wanted, false);
    let (mesh, layer_cells, tm) = fill(&mut c, opt, names, &BTreeSet::new())?;
    Ok(done(mesh, report(&c, regions), tm.cells.len(), layer_cells, tm.report))
}

fn check_surface(surface: &TriSurface) -> Result<()> {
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
    Ok(())
}

fn check_crossings(surface: &TriSurface) -> Result<()> {
    if let Some(&(i, j)) = crossings(&surface.points, &surface.tris, |_| true).first() {
        return merr(format!(
            "layers: the surface crosses itself: triangles {i} and {j} meet near {}",
            at(surface.tri_points(i)[0])
        ));
    }
    Ok(())
}

/// The mesh of the envelope with the cells of the layers, their number, and the mesh of the inside alone.
/// Places without layers on the groups `whole` are refused.
fn fill(
    c: &mut Columns,
    opt: &TetOptions,
    names: &BTreeMap<u32, String>,
    whole: &BTreeSet<u32>,
) -> Result<(Mesh, usize, TetMesh)> {
    let surface = c.s;
    c.limit_by_room();
    let all: BTreeSet<usize> = surface.tris.iter().flatten().copied().collect();
    let mut retries = 0;
    loop {
        let env = c.make_valid()?;
        refuse_bare(c, whole, names)?;
        let envelope = TriSurface {
            points: env.clone(),
            tris: c.turned(&env),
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
            Err(e) => {
                retries += 1;
                rcfd_info!("the inside of the layers could not be meshed, all heights are halved (round {retries} of {RETRIES}): {e}");
                c.halve(&all, LayerLimit::Inside);
                c.inside = Some(e.to_string());
                continue;
            }
        };
        match join(&tm, c, &envelope, names)? {
            Joined::Mesh(mesh, n) => return Ok((*mesh, n, tm)),
            Joined::Bad(points) => c.halve(&points, LayerLimit::InvalidCell),
        }
    }
}

/// The boundary of a finished mesh as a surface, its patches the regions, with their names (ADR 1805 D1). Refused are faces
/// that are not triangles, more than one cell zone, inner faces with a name and periodic patches.
pub fn boundary_surface(mesh: &Mesh) -> Result<(TriSurface, BTreeMap<u32, String>)> {
    if mesh.cell_zones().len() > 1 {
        let names: Vec<&str> = mesh.cell_zones().iter().map(|z| z.name.as_str()).collect();
        return merr(format!(
            "layers: the mesh has {} cell zones ('{}'); layers are made in a mesh of one",
            names.len(),
            names.join("', '")
        ));
    }
    let inner = |z: &&crate::mesh::Zone| z.ids.iter().any(|&f| f < mesh.n_internal_faces());
    if let Some(z) = mesh.face_zones().iter().find(inner) {
        return merr(format!(
            "layers: the group '{}' has faces inside the mesh, which would be lost: the inside is made anew",
            z.name
        ));
    }
    let mut number = vec![usize::MAX; mesh.n_points()];
    let mut s = TriSurface::new(Vec::new(), Vec::new());
    let mut names = BTreeMap::new();
    for (tag, p) in (0u32..).zip(mesh.patches()) {
        if p.periodic_with.is_some() {
            return merr(format!(
                "layers: the group '{}' is one side of a periodic pair, and the two would no longer match",
                p.name
            ));
        }
        names.insert(tag, p.name.clone());
        for f in p.faces() {
            let &[a, b, c] = mesh.face_points(f) else {
                return merr(format!(
                    "layers: the group '{}' has a face of {} corners; layers are made on triangles only",
                    p.name,
                    mesh.face_points(f).len()
                ));
            };
            s.tris.push([a, b, c].map(|v| {
                if number[v] == usize::MAX {
                    number[v] = s.points.len();
                    s.points.push(mesh.points()[v]);
                }
                number[v]
            }));
            s.tags.push(tag);
        }
    }
    Ok((s, names))
}

/// Mesh the inside of a closed surface with prism layers on the groups whose tags `wanted` names, each with its own stack,
/// and tetrahedra elsewhere (F-1749, ADR 1805). `names` gives the patch names as in [`TetMesh::to_mesh`].
///
/// A group without layers that is plane keeps its plane: the layers of a wall beside it slide in it, their sides belong to
/// it, and its points make room. Beside one that is not plane the layers stop at the rim. Where walls of different counts
/// meet, the shared points have the larger count, the smaller first height and the smaller total, and the last cell on the
/// side with fewer layers takes the rest. All else is as in [`tetrahedralize_with_layers`].
pub fn layers_on_groups(
    surface: &TriSurface,
    wanted: &BTreeMap<u32, WallLayers>,
    opt: &TetOptions,
    names: &BTreeMap<u32, String>,
) -> Result<(Mesh, GroupReport)> {
    layers_on_whole_groups(surface, wanted, &LayerRules::default(), opt, names)
}

/// How groups with layers meet too little room (F-1788, F-1846).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayerRules {
    /// The groups that must have layers at every point.
    pub whole: BTreeSet<u32>,
    /// The groups whose stack has fewer layers where it is lower, and keeps its first height and about its growth; in the
    /// others the growth gives way and the count stays (ADR 1902 D5).
    pub fewer: BTreeSet<u32>,
}

/// [`layers_on_groups`], where the groups `whole` must have layers at every point: a mesh is refused with a message that
/// begins with [`BARE`] and has one line for each place without (F-1788, ADR 1844 D3).
pub fn layers_on_whole_groups(
    surface: &TriSurface,
    wanted: &BTreeMap<u32, WallLayers>,
    rules: &LayerRules,
    opt: &TetOptions,
    names: &BTreeMap<u32, String>,
) -> Result<(Mesh, GroupReport)> {
    let name = |t: u32| names.get(&t).cloned().unwrap_or_else(|| format!("tag {t}"));
    if wanted.is_empty() {
        return merr("layers: no group is named");
    }
    for (&t, w) in wanted {
        if !surface.tags.contains(&t) {
            return merr(format!("layers: the surface has no group '{}'", name(t)));
        }
        w.check()
            .map_err(|e| Error::Mesh(format!("group '{}': {e}", name(t))))?;
    }
    check_surface(surface)?;
    check_crossings(surface)?;
    let over: Vec<Option<WallLayers>> = surface.tags.iter().map(|t| wanted.get(t).copied()).collect();
    let mut c = Columns::new(surface, &over, true);
    // where groups of both kinds meet, the count stays
    c.fewer = vec![!rules.fewer.is_empty(); surface.points.len()];
    for (t, tag) in surface.tris.iter().zip(&surface.tags) {
        if wanted.contains_key(tag) && !rules.fewer.contains(tag) {
            t.iter().for_each(|&v| c.fewer[v] = false);
        }
    }
    c.pass_over();
    // the room between layers has needles even where the wall has none, and the usual recovery runs away there (ADR 1851,
    // ADR 1844 D10 and amendment 7)
    let opt = &TetOptions {
        by_triangle: true,
        // the walls stay as they are: no edge is turned where that moves the surface (ADR 1745 D32)
        nearly_flat: 0.0,
        ..opt.clone()
    };
    let (mesh, layer_cells, tm) = fill(&mut c, opt, names, &rules.whole)?;
    let mut planes = Vec::new();
    // the patches of the mesh are the tags in order
    let tags: BTreeSet<u32> = surface.tags.iter().copied().collect();
    for (p, &tag) in mesh.patches().iter().zip(&tags) {
        if let Some(plane) = c.planes.iter().find(|q| q.tag == tag) {
            let points = p.faces().flat_map(|f| mesh.face_points(f));
            let far = points.map(|&v| dot(sub(mesh.points()[v], plane.at), plane.normal).abs());
            planes.push((tag, far.fold(0.0, f64::max)));
        }
    }
    let regions = report(&c, &wanted.keys().copied().collect());
    let patches: Vec<usize> = (0..)
        .zip(&tags)
        .filter(|(_, t)| wanted.contains_key(*t))
        .map(|(p, _)| p)
        .collect();
    let report = GroupReport {
        made: made(&mesh, tm.cells.len(), &patches),
        walls: wanted.values().copied().zip(regions).collect(),
        planes,
        tets: tm.cells.len(),
        layer_cells,
        tet: tm.report,
        lever: lever(&mesh, tm.cells.len()),
        bare: bare(&c),
        inside: c.inside,
    };
    Ok((mesh, report))
}

/// The tags of the groups that `wanted` names.
pub fn by_tag(
    names: &BTreeMap<u32, String>,
    wanted: &BTreeMap<String, WallLayers>,
) -> Result<BTreeMap<u32, WallLayers>> {
    let mut out = BTreeMap::new();
    for (name, &w) in wanted {
        let Some((&tag, _)) = names.iter().find(|(_, n)| *n == name) else {
            let have: Vec<&str> = names.values().map(String::as_str).collect();
            return merr(format!(
                "layers: there is no group '{name}'; there are '{}'",
                have.join("', '")
            ));
        };
        out.insert(tag, w);
    }
    Ok(out)
}

/// The tags of the groups with a name in `of`.
pub fn tags_of(names: &BTreeMap<u32, String>, of: &BTreeSet<String>) -> BTreeSet<u32> {
    let named = names.iter().filter(|(_, n)| of.contains(*n));
    named.map(|(&t, _)| t).collect()
}

/// [`layers_on_groups`] for a finished mesh of tetrahedra: its boundary stays, its inside is made anew with cells
/// that have no larger circumradius than the old one at their place. `wanted` names patches of the mesh.
pub fn layers_on_mesh(
    mesh: &Mesh,
    wanted: &BTreeMap<String, WallLayers>,
    opt: &TetOptions,
) -> Result<(Mesh, GroupReport)> {
    layers_on_whole_mesh(mesh, wanted, &BTreeSet::new(), &BTreeSet::new(), opt)
}

/// [`layers_on_mesh`], where the patches `whole` must have layers at every point, as in [`layers_on_whole_groups`].
pub fn layers_on_whole_mesh(
    mesh: &Mesh,
    wanted: &BTreeMap<String, WallLayers>,
    whole: &BTreeSet<String>,
    fewer: &BTreeSet<String>,
    opt: &TetOptions,
) -> Result<(Mesh, GroupReport)> {
    let (surface, names) = boundary_surface(mesh)?;
    let wanted = by_tag(&names, wanted)?;
    let rules = LayerRules {
        whole: tags_of(&names, whole),
        fewer: tags_of(&names, fewer),
    };
    // a refinement that runs away stops at a number of points that this mesh cannot need
    let points = (4 * mesh.n_points()).div_ceil(surface.points.len()).max(10);
    let opt = TetOptions {
        near: Some(Arc::new(NearSize::of(mesh))),
        max_steiner_factor: opt.max_steiner_factor.min(points),
        ..opt.clone()
    };
    layers_on_whole_groups(&surface, &wanted, &rules, &opt, &names)
}
