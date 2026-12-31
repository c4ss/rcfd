//! The part of a layout as a closed surface with named regions (F-1663, ADR 1745 amendment 5).
//!
//! The points of the lattice are the middles of the cells and, on the sides of the block, their feet (amendment 6). Each box
//! of eight points is cut into the same six tetrahedra, and in each of them the surface where the filtered field has one
//! level is one or two triangles. What the part covers of a side closes it. A point of the surface is a point or an edge of
//! the lattice and is made once, so the surface is closed by construction. The walls of the places of the case are cut where
//! they are.

use super::{failed, Densities, Grid, Keep, Layout};
use crate::error::Result;
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, Vec3};
use rcfd_mesh::surface::TriSurface;
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};

/// The region of the surface that the loads have shaped.
pub const FREE: &str = "free";
/// The region on the sides of the block and on empty places without a hold or a load.
pub const FIXED: &str = "fixed";
/// The levels between which the volume is looked for.
const LEVELS: [f64; 2] = [0.05, 0.95];
/// The volume is met to this part of it.
const VOLUME_TOLERANCE: f64 = 1e-6;
/// A point stays this part of its edge away from both ends.
const FROM_END: f64 = 0.01;
/// The field of a full cell that is no place of the case is at least this much above the level.
const FULL_ABOVE: f64 = 0.05;
/// Edges below this part of the smallest cell side are drawn together, if no edge gets longer than [`LONG`] of the largest.
const SHORT: f64 = 0.3;
/// See [`SHORT`].
const LONG: f64 = 2.0;
/// A triangle that is moved stays within this cosine of the mean normal of its sheet about the point.
const TURN: f64 = 0.7;
/// No triangle that is moved gets less than this of the square of its longest edge as twice its area.
const LEAST_AREA: f64 = 1e-3;
/// Most passes over the short edges.
const PASSES: usize = 8;
/// The orders of the axes, one for each tetrahedron of a box.
const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];

/// What becomes of a place of the block by the case alone; [`Keep::Design`] where the case says nothing.
pub type PlaceRule<'a> = &'a dyn Fn(Vec3) -> Keep;

/// The surface of a part.
#[derive(Debug, Clone, PartialEq)]
pub struct PartSurface {
    /// The triangles, seen from outside; the tag is the number of the region.
    pub surface: TriSurface,
    /// The names of the regions that have triangles.
    pub regions: Vec<String>,
    /// The level of the filtered field.
    pub level: f64,
    /// The enclosed volume, m^3.
    pub volume: f64,
    /// Pieces without a load and without a full cell, which are not in the surface, and their volume.
    pub left_out: (usize, f64),
    /// Closed hollows inside the part.
    pub hollows: usize,
    /// Sets that have no triangle.
    pub without_surface: Vec<String>,
}

/// An edge of the lattice: its first point and the axes it goes along, as bits. Without an axis it is the point itself.
type Edge = (usize, u8);

/// A triangle by the edges of its corners.
type Corners = [Edge; 3];

struct Lattice<'a> {
    layout: &'a Layout,
    /// Points along each axis, two more than cells.
    n: [usize; 3],
    /// The cell of each point; on a side of the block the one beside it.
    cell: Vec<usize>,
    field: &'a [f64],
    /// The field at each point, carried on to the sides along a line.
    value: Vec<f64>,
    /// What the case says at each cell, and its rule.
    rule: Option<(PlaceRule<'a>, Vec<Keep>)>,
    /// Pieces that are left out.
    out: Vec<bool>,
    /// The places of the walls found so far, which do not depend on the level.
    walls: RefCell<HashMap<Edge, f64>>,
}

impl<'a> Lattice<'a> {
    fn new(layout: &'a Layout, field: &'a [f64], rule: Option<PlaceRule<'a>>) -> Self {
        let g = &layout.problem.grid;
        let n = g.n.map(|n| n + 2);
        let mut lattice = Lattice {
            layout,
            n,
            cell: Vec::new(),
            field,
            value: Vec::new(),
            rule: rule.map(|r| (r, (0..g.cells()).map(|c| r(g.centre(c))).collect())),
            out: vec![false; n.iter().product()],
            walls: RefCell::default(),
        };
        let points = 0..lattice.out.len();
        lattice.cell = points
            .clone()
            .map(|p| {
                let at = lattice.at(p);
                g.cell_index([0, 1, 2].map(|a| at[a].clamp(1, g.n[a]) - 1))
            })
            .collect();
        lattice.value = points.map(|p| lattice.carried_on(p)).collect();
        lattice
    }

    fn at(&self, p: usize) -> [usize; 3] {
        [p % self.n[0], p / self.n[0] % self.n[1], p / (self.n[0] * self.n[1])]
    }

    /// How far on the point is that lies along the axes of `along`.
    fn step(&self, along: u8) -> usize {
        let all = [1, self.n[0], self.n[0] * self.n[1]];
        (0..3).filter(|a| along >> a & 1 == 1).map(|a| all[a]).sum()
    }

    fn place(&self, p: usize) -> Vec3 {
        let (g, at) = (&self.layout.problem.grid, self.at(p));
        let cells = |a: usize| (at[a] as f64 - 0.5).clamp(0.0, g.n[a] as f64);
        [0, 1, 2].map(|a| g.origin[a] + cells(a) * g.cell[a])
    }

    /// The field at a point; half a cell further out, on a side, it goes on as between the last two cells. With a mould it
    /// does so only along the pull: elsewhere the lines could cross, and the surface would have an undercut.
    fn carried_on(&self, p: usize) -> f64 {
        let (g, at) = (&self.layout.problem.grid, self.at(p));
        let pull = self.layout.options.mould.map(|m| m.axis);
        let mut sum = 0.0;
        let along = [0, 1, 2].map(|a| {
            let (i, n) = (at[a], g.n[a]);
            match i {
                _ if n == 1 || pull.is_some_and(|axis| axis != a) => [(i.clamp(1, n) - 1, 1.0), (0, 0.0)],
                0 => [(0, 1.5), (1, -0.5)],
                _ if i > n => [(n - 1, 1.5), (n - 2, -0.5)],
                _ => [(i - 1, 1.0), (0, 0.0)],
            }
        });
        for m in 0..8usize {
            let [x, y, z] = [0, 1, 2].map(|a| along[a][m >> a & 1]);
            let weight = x.1 * y.1 * z.1;
            if weight != 0.0 {
                sum += weight * self.field[g.cell_index([x.0, y.0, z.0])];
            }
        }
        sum
    }

    fn keep(&self, p: usize) -> Keep {
        self.layout.problem.keep[self.cell[p]]
    }

    fn inside(&self, p: usize, level: f64) -> bool {
        !self.out[p]
            && match self.keep(p) {
                Keep::Full => true,
                Keep::Empty => false,
                Keep::Design => self.value[p] >= level,
            }
    }

    fn on_side(&self, p: usize, a: usize) -> Option<bool> {
        let i = p / self.step(1 << a) % self.n[a];
        (i == 0 || i + 1 == self.n[a]).then_some(i > 0)
    }

    /// Where the wall of a place cuts the edge, as a part of it, if one does.
    fn wall(&self, edge: Edge) -> Option<f64> {
        let ends = [edge.0, edge.0 + self.step(edge.1)];
        let [a, b] = ends.map(|p| self.cell[p]);
        let empty = ends.iter().any(|&p| self.keep(p) == Keep::Empty);
        let Some((rule, said)) = &self.rule else {
            return empty.then_some(0.5);
        };
        if said[a] == said[b] {
            return empty.then_some(0.5);
        }
        let mut walls = self.walls.borrow_mut();
        let t = walls.entry(edge).or_insert_with(|| {
            let (p, q) = (self.place(ends[0]), self.place(ends[1]));
            let (mut low, mut high) = (0.0, 1.0);
            while high - low > 1e-12 {
                let t = 0.5 * (low + high);
                if rule(add(p, scale(sub(q, p), t))) == said[a] {
                    low = t;
                } else {
                    high = t;
                }
            }
            0.5 * (low + high)
        });
        Some(*t)
    }

    /// The point of the surface on an edge.
    fn point(&self, edge: Edge, level: f64) -> Vec3 {
        if edge.1 == 0 {
            return self.place(edge.0);
        }
        let ends = [edge.0, edge.0 + self.step(edge.1)];
        let t = self.wall(edge).unwrap_or_else(|| {
            let [a, b] = ends.map(|p| match self.keep(p) {
                Keep::Full => self.value[p].max(level + FULL_ABOVE),
                _ => self.value[p],
            });
            (a - level) / (a - b)
        });
        let (p, q) = (self.place(ends[0]), self.place(ends[1]));
        add(p, scale(sub(q, p), t.clamp(FROM_END, 1.0 - FROM_END)))
    }

    /// Calls `f` for each triangle of the surface at `level`, seen from outside, and tells whether it lies on a side of the
    /// block.
    fn triangles(&self, level: f64, mut f: impl FnMut(Corners, bool)) {
        let inside: Vec<bool> = (0..self.out.len()).map(|p| self.inside(p, level)).collect();
        let steps: [usize; 8] = std::array::from_fn(|m| self.step(m as u8));
        for first in 0..inside.len() {
            let at = self.at(first);
            if (0..3).any(|a| at[a] + 1 == self.n[a]) {
                continue;
            }
            let count = steps.iter().filter(|&&s| inside[first + s]).count();
            let beside = (0..3).any(|a| at[a] == 0 || at[a] + 2 == self.n[a]);
            if count == 0 || (count == 8 && !beside) {
                continue;
            }
            for order in ORDERS {
                // the corners of the tetrahedron: each has one axis more than the one before
                let one = 1u8 << order[0];
                let corners = [0, one, one | 1 << order[1], 7];
                let is_in = |m: &u8| inside[first + steps[*m as usize]];
                let (within, without): (Vec<u8>, Vec<u8>) = corners.iter().partition(|m| is_in(m));
                let edge = |a: u8, b: u8| (first + steps[a.min(b) as usize], a ^ b);
                let (i, o) = (&within, &without);
                let faces: Vec<Corners> = match (i.len(), o.len()) {
                    (1, 3) => vec![[0, 1, 2].map(|k| edge(i[0], o[k]))],
                    (3, 1) => vec![[0, 1, 2].map(|k| edge(i[k], o[0]))],
                    (2, 2) => {
                        let [a, b, c, d] = [edge(i[0], o[0]), edge(i[0], o[1]), edge(i[1], o[1]), edge(i[1], o[0])];
                        vec![[a, b, c], [a, c, d]]
                    }
                    _ => Vec::new(),
                };
                // which way a triangle looks is a matter of the lattice alone: the middles of the edges tell it
                let corner = |m: u8| [0, 1, 2].map(|a| f64::from(m >> a & 1));
                let mean = |all: &[u8]| {
                    let sum = all.iter().fold([0.0; 3], |s, &m| add(s, corner(m)));
                    scale(sum, 1.0 / all.len().max(1) as f64)
                };
                let outward = sub(mean(o), mean(i));
                let turned = |[a, b, c]: Corners, outward: Vec3| {
                    let middle = |e: Edge| {
                        let (p, q) = (self.at(e.0), self.at(e.0 + steps[e.1 as usize]));
                        [0, 1, 2].map(|k| 0.5 * (p[k] + q[k]) as f64)
                    };
                    let (p, q, r) = (middle(a), middle(b), middle(c));
                    match dot(cross(sub(q, p), sub(r, p)), outward) > 0.0 {
                        true => [a, b, c],
                        false => [a, c, b],
                    }
                };
                for t in faces {
                    f(turned(t, outward), false);
                }
                // what the part covers of a side of the block
                for left in 0..4 {
                    let face: Vec<u8> = (0..4).filter(|&k| k != left).map(|k| corners[k]).collect();
                    let side = |a: usize| {
                        let ends = [0, 1, 2].map(|k| self.on_side(first + steps[face[k] as usize], a));
                        ends[0].filter(|_| ends[1] == ends[0] && ends[2] == ends[0])
                    };
                    let Some((a, high)) = (0..3).find_map(|a| Some((a, side(a)?))) else {
                        continue;
                    };
                    let mut covered: Vec<Edge> = Vec::new();
                    for k in 0..3 {
                        let (p, q) = (face[k], face[(k + 1) % 3]);
                        if is_in(&p) {
                            covered.push(edge(p, p));
                        }
                        if is_in(&p) != is_in(&q) {
                            covered.push(edge(p, q));
                        }
                    }
                    let mut outward = [0.0; 3];
                    outward[a] = if high { 1.0 } else { -1.0 };
                    for k in 2..covered.len() {
                        f(turned([covered[0], covered[k - 1], covered[k]], outward), true);
                    }
                }
            }
        }
    }

    /// The volume inside the surface at `level`, about a corner of the block.
    fn volume(&self, level: f64) -> f64 {
        let base = self.layout.problem.grid.origin;
        let mut sum = 0.0;
        self.triangles(level, |t, _| {
            let [a, b, c] = t.map(|e| sub(self.point(e, level), base));
            sum += dot(a, cross(b, c)) / 6.0;
        });
        sum
    }

    /// Takes the pieces out that carry nothing; returns how many (D24).
    fn leave_out(&mut self, level: f64) -> usize {
        let mut seen: Vec<bool> = (0..self.out.len()).map(|p| !self.inside(p, level)).collect();
        let mut count = 0;
        for first in 0..seen.len() {
            if std::mem::replace(&mut seen[first], true) {
                continue;
            }
            let mut piece = vec![first];
            let mut next = 0;
            while next < piece.len() {
                let p = piece[next];
                next += 1;
                let at = self.at(p);
                for m in 1..8u8 {
                    let along = |a: &usize| m >> a & 1 == 1;
                    let up = (0..3).filter(along).all(|a| at[a] + 1 < self.n[a]);
                    let down = (0..3).filter(along).all(|a| at[a] > 0);
                    for q in [up.then(|| p + self.step(m)), down.then(|| p - self.step(m))] {
                        if let Some(q) = q.filter(|&q| !std::mem::replace(&mut seen[q], true)) {
                            piece.push(q);
                        }
                    }
                }
            }
            // a cell with a load is full (D17)
            if piece.iter().all(|&p| self.keep(p) != Keep::Full) {
                count += 1;
                piece.iter().for_each(|&p| self.out[p] = true);
            }
        }
        count
    }

    /// The grid node nearest to `p` among those that touch a cell that is not empty.
    fn node_at(&self, p: Vec3) -> Option<usize> {
        let g = &self.layout.problem.grid;
        let near = [0, 1, 2].map(|a| ((p[a] - g.origin[a]) / g.cell[a]).round().clamp(0.0, g.n[a] as f64) as usize);
        let around = |a: usize| near[a].saturating_sub(1)..=(near[a] + 1).min(g.n[a]);
        let mut best: Option<(f64, usize)> = None;
        for k in around(2) {
            for j in around(1) {
                for i in around(0) {
                    let node = g.node_index([i, j, k]);
                    let d = norm(sub(g.node_place(node), p));
                    let touches = || {
                        g.cells_of(node)
                            .any(|(c, _)| self.layout.problem.keep[c] != Keep::Empty)
                    };
                    if best.map_or(true, |(b, _)| d < b) && touches() {
                        best = Some((d, node));
                    }
                }
            }
        }
        best.map(|(_, node)| node)
    }
}

/// Whether a triangle on the side of the block across `axis` belongs to the set `mask`, of which `node` is the nearest node.
/// A node on an edge of the block is on two sides: the set lies on the side into which it goes on.
fn goes_on(g: &Grid, mask: &[bool], node: usize, axis: usize) -> bool {
    let at = [0, 1, 2].map(|a| {
        let nodes = |a: usize| g.n[a] + 1;
        let before: usize = (0..a).map(nodes).product();
        node / before % nodes(a)
    });
    let inward = |a: usize| {
        let mut next = at;
        next[a] = if at[a] == 0 { 1 } else { at[a] - 1 };
        mask[g.node_index(next)]
    };
    let on_edge = |a: usize| at[a] == 0 || at[a] == g.n[a];
    !(0..3).any(|b| b != axis && on_edge(b) && !inward(b) && on_edge(axis) && inward(axis))
}

/// The triangles of a surface while its short edges are drawn together (amendment 6). A sheet is one side of the block or
/// one region; where sheets meet, the surface has a rim, and a point of a rim stays on it.
struct Tidy {
    points: Vec<Vec3>,
    /// `None` for a triangle that is gone.
    tris: Vec<Option<[usize; 3]>>,
    sheets: Vec<usize>,
    /// The triangles at each point.
    at: Vec<Vec<usize>>,
    short: f64,
    long: f64,
    /// The axis of the mould: along it the normals keep their range, so that no draft gets less.
    pull: Option<usize>,
}

impl Tidy {
    fn around(&self, v: usize) -> impl Iterator<Item = (usize, [usize; 3])> + '_ {
        self.at[v].iter().filter_map(|&t| Some((t, self.tris[t]?)))
    }

    fn sheets_of(&self, v: usize) -> BTreeSet<usize> {
        self.around(v).map(|(t, _)| self.sheets[t]).collect()
    }

    fn beside(&self, v: usize) -> BTreeSet<usize> {
        self.around(v).flat_map(|(_, t)| t).filter(|&w| w != v).collect()
    }

    fn area(&self, t: [usize; 3]) -> Vec3 {
        let [a, b, c] = t.map(|v| self.points[v]);
        cross(sub(b, a), sub(c, a))
    }

    /// Draws `a` into `b` if the surface stays closed and keeps its rims and its shape.
    fn draw(&mut self, a: usize, b: usize) -> bool {
        let (of_a, of_b) = (self.sheets_of(a), self.sheets_of(b));
        let shared: Vec<(usize, [usize; 3])> = self.around(a).filter(|(_, t)| t.contains(&b)).collect();
        let along: BTreeSet<usize> = shared.iter().map(|(t, _)| self.sheets[*t]).collect();
        if shared.len() != 2 || of_a.len() > 2 || !of_a.is_subset(&of_b) || (of_a.len() == 2 && along != of_a) {
            return false;
        }
        // the two points have only the two third corners of their triangles in common, and those keep three triangles
        let (near_a, near_b) = (self.beside(a), self.beside(b));
        let both: Vec<usize> = near_a.intersection(&near_b).copied().collect();
        if both.len() != 2 || both.iter().any(|&v| self.around(v).count() < 4) {
            return false;
        }
        let mut mean: HashMap<usize, Vec3> = HashMap::new();
        let mut range = [f64::INFINITY, f64::NEG_INFINITY];
        for (t, tri) in self.around(a) {
            let n = self.area(tri);
            let sum = mean.entry(self.sheets[t]).or_default();
            *sum = add(*sum, n);
            if let Some(axis) = self.pull {
                let along = n[axis] / norm(n);
                range = [range[0].min(along), range[1].max(along)];
            }
        }
        let mut moved = Vec::new();
        for (t, tri) in self.around(a).filter(|(_, t)| !t.contains(&b)) {
            let new = tri.map(|v| if v == a { b } else { v });
            let (n, m) = (self.area(new), mean[&self.sheets[t]]);
            // a triangle that is all short is about to go itself
            let edge = |k: usize| norm(sub(self.points[new[k]], self.points[new[(k + 1) % 3]]));
            let longest = (0..3).map(edge).fold(0.0, f64::max);
            let small = longest < self.short;
            let flat = norm(n) <= LEAST_AREA * longest * longest;
            let turned = !small && dot(n, m) <= TURN * norm(n) * norm(m);
            let steeper = self.pull.is_some_and(|axis| {
                let along = n[axis] / norm(n);
                along < range[0] - 1e-12 || along > range[1] + 1e-12
            });
            let far = new
                .iter()
                .any(|&v| norm(sub(self.points[v], self.points[b])) > self.long);
            if turned || flat || steeper || far {
                return false;
            }
            moved.push((t, new));
        }
        for (t, _) in shared {
            self.tris[t] = None;
        }
        for (t, new) in moved {
            self.tris[t] = Some(new);
            self.at[b].push(t);
        }
        self.at[a].clear();
        true
    }

    fn run(&mut self) {
        for _ in 0..PASSES {
            let mut drawn = 0;
            for t in 0..self.tris.len() {
                for k in 0..3 {
                    let Some(tri) = self.tris[t] else {
                        break;
                    };
                    let (a, b) = (tri[k], tri[(k + 1) % 3]);
                    let short = norm(sub(self.points[a], self.points[b])) < self.short;
                    if short && (self.draw(a.max(b), a.min(b)) || self.draw(a.min(b), a.max(b))) {
                        drawn += 1;
                    }
                }
            }
            if drawn == 0 {
                break;
            }
        }
    }

    /// The surface without the points that are gone.
    fn surface(self, tags: &[u32]) -> TriSurface {
        let mut number = vec![usize::MAX; self.points.len()];
        let mut s = TriSurface::new(Vec::new(), Vec::new());
        for (t, tri) in self.tris.iter().enumerate() {
            let Some(tri) = tri else { continue };
            s.tris.push(tri.map(|v| {
                if number[v] == usize::MAX {
                    number[v] = s.points.len();
                    s.points.push(self.points[v]);
                }
                number[v]
            }));
            s.tags.push(tags[t]);
        }
        s
    }
}

/// The volume inside a closed surface, about `base`.
fn volume_in(s: &TriSurface, base: Vec3) -> f64 {
    let of = |i| {
        let [a, b, c] = s.tri_points(i).map(|p| sub(p, base));
        dot(a, cross(b, c)) / 6.0
    };
    (0..s.tris.len()).map(of).sum()
}

/// Closed sheets of a surface that enclose a negative volume.
fn hollows(s: &TriSurface) -> usize {
    let mut parent: Vec<usize> = (0..s.points.len()).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    for t in &s.tris {
        let a = root(&mut parent, t[0]);
        for &v in &t[1..] {
            let b = root(&mut parent, v);
            parent[b] = a;
        }
    }
    let base = s.points.first().copied().unwrap_or_default();
    let mut volume = vec![0.0; s.points.len()];
    for (i, t) in s.tris.iter().enumerate() {
        let [a, b, c] = s.tri_points(i).map(|p| sub(p, base));
        volume[root(&mut parent, t[0])] += dot(a, cross(b, c)) / 6.0;
    }
    volume.iter().filter(|&&v| v < 0.0).count()
}

impl Layout {
    /// The part of `densities` as a closed surface. `sets` are the node sets that become regions, and `rule` says what the
    /// case makes of a place, so that its walls are cut where they are; without it they lie in the middle between two cells.
    pub fn surface(
        &self,
        densities: &Densities,
        sets: &[(String, Vec<usize>)],
        rule: Option<PlaceRule>,
    ) -> Result<PartSurface> {
        let g = &self.problem.grid;
        if densities.filtered.len() != g.cells() || densities.part.len() != g.cells() {
            return Err(failed("the densities must fit the grid"));
        }
        let mut lattice = Lattice::new(self, &densities.filtered, rule);
        let asked = densities.part.iter().sum::<f64>() * g.cell_volume();
        let [mut low, mut high] = LEVELS;
        let mut level = super::PART;
        for _ in 0..50 {
            let off = lattice.volume(level) - asked;
            if off.abs() <= VOLUME_TOLERANCE * asked {
                break;
            }
            // the volume falls with the level
            *(if off > 0.0 { &mut low } else { &mut high }) = level;
            level = 0.5 * (low + high);
        }
        let whole = lattice.volume(level);
        let count = lattice.leave_out(level);

        let mut masks = Vec::new();
        for (name, nodes) in sets {
            let mut mask = vec![false; g.nodes()];
            for &node in nodes {
                *mask
                    .get_mut(node)
                    .ok_or_else(|| failed(format!("set '{name}' has a node outside the grid")))? = true;
            }
            masks.push((name, mask, false));
        }
        let (mut regions, mut numbers) = (Vec::<String>::new(), HashMap::<Edge, usize>::new());
        let mut surface = TriSurface::new(Vec::new(), Vec::new());
        let mut sheets = Vec::new();
        lattice.triangles(level, |t, side| {
            let tri = t.map(|e| {
                *numbers.entry(e).or_insert_with(|| {
                    surface.points.push(lattice.point(e, level));
                    surface.points.len() - 1
                })
            });
            let on_wall = |e: Edge| {
                [e.0, e.0 + lattice.step(e.1)]
                    .iter()
                    .any(|&p| lattice.keep(p) == Keep::Empty)
            };
            // the side of the block, if the triangle lies on one: its axis, and whether it is the far one
            let beside = (0..3).find_map(|a| {
                let mut ends = t.iter().map(|e| {
                    let ends = [e.0, e.0 + lattice.step(e.1)].map(|p| lattice.on_side(p, a));
                    ends[0].filter(|_| ends[0] == ends[1])
                });
                let one = ends.next()??;
                ends.all(|e| e == Some(one)).then_some((a, one))
            });
            let beside = beside.filter(|_| side);
            let mut name = FREE.to_string();
            if side || t.iter().all(|&e| on_wall(e)) {
                let [a, b, c] = tri.map(|i| surface.points[i]);
                let node = lattice.node_at(scale(add(a, add(b, c)), 1.0 / 3.0));
                let mut all = Vec::new();
                for (set, mask, found) in &mut masks {
                    if node.is_some_and(|n| mask[n] && beside.map_or(true, |(a, _)| goes_on(g, mask, n, a))) {
                        *found = true;
                        all.push(set.as_str());
                    }
                }
                name = if all.is_empty() {
                    FIXED.into()
                } else {
                    all.join("_and_")
                };
            }
            let tag = regions.iter().position(|r| *r == name).unwrap_or_else(|| {
                regions.push(name);
                regions.len() - 1
            });
            surface.tris.push(tri);
            surface.tags.push(tag as u32);
            sheets.push(7 * tag + beside.map_or(0, |(a, far)| 1 + 2 * a + usize::from(far)));
        });
        if surface.tris.is_empty() {
            return Err(failed(
                "the part has no cell of at least half density: it has no surface",
            ));
        }
        let without = lattice.volume(level);
        let mut at = vec![Vec::new(); surface.points.len()];
        for (t, tri) in surface.tris.iter().enumerate() {
            tri.iter().for_each(|&v| at[v].push(t));
        }
        let mut tidy = Tidy {
            points: surface.points,
            tris: surface.tris.into_iter().map(Some).collect(),
            sheets,
            at,
            short: SHORT * g.cell.iter().fold(f64::INFINITY, |m, &c| m.min(c)),
            long: LONG * g.cell.iter().fold(0.0, |m: f64, &c| m.max(c)),
            pull: self.options.mould.map(|m| m.axis),
        };
        tidy.run();
        let surface = tidy.surface(&surface.tags);
        let volume = volume_in(&surface, g.origin);
        Ok(PartSurface {
            hollows: hollows(&surface),
            surface,
            regions,
            level,
            volume,
            left_out: (count, whole - without),
            without_surface: (masks.iter().filter(|m| !m.2))
                .map(|(name, ..)| name.to_string())
                .collect(),
        })
    }
}
