//! The part of a layout as a closed surface with named regions (F-1663, ADR 1745 amendment 5).
//!
//! The points of the lattice are the middles of the cells, with one ring of points outside the block. Each box of eight
//! points is cut into the same six tetrahedra, and in each of them the surface where the filtered field has one level is one
//! or two triangles. A point of the surface belongs to an edge of the lattice and is made once, so the surface is closed by
//! construction. Walls that are known, the sides of the block and the places of the case, are cut where they are.

use super::{failed, Densities, Keep, Layout};
use crate::error::Result;
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, Vec3};
use rcfd_mesh::surface::TriSurface;
use std::cell::RefCell;
use std::collections::HashMap;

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

/// An edge of the lattice: its first point and the axes it goes along, as bits.
type Edge = (usize, u8);

/// A triangle by the edges of its corners.
type Corners = [Edge; 3];

struct Lattice<'a> {
    layout: &'a Layout,
    /// Points along each axis, two more than cells.
    n: [usize; 3],
    /// The cell of each point.
    cell: Vec<Option<usize>>,
    field: &'a [f64],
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
            rule: rule.map(|r| (r, (0..g.cells()).map(|c| r(g.centre(c))).collect())),
            out: vec![false; n.iter().product()],
            walls: RefCell::default(),
        };
        lattice.cell = (0..lattice.out.len())
            .map(|p| {
                let at = lattice.at(p);
                let inside = (0..3).all(|a| at[a] > 0 && at[a] <= g.n[a]);
                inside.then(|| g.cell_index(at.map(|i| i - 1)))
            })
            .collect();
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
        [0, 1, 2].map(|a| g.origin[a] + (at[a] as f64 - 0.5) * g.cell[a])
    }

    fn keep(&self, p: usize) -> Keep {
        self.cell[p].map_or(Keep::Empty, |c| self.layout.problem.keep[c])
    }

    fn inside(&self, p: usize, level: f64) -> bool {
        let Some(c) = self.cell[p] else {
            return false;
        };
        !self.out[p]
            && match self.layout.problem.keep[c] {
                Keep::Full => true,
                Keep::Empty => false,
                Keep::Design => self.field[c] >= level,
            }
    }

    /// Where the wall of a place cuts the edge, as a part of it, if one does.
    fn wall(&self, edge: Edge) -> Option<f64> {
        let ends = [edge.0, edge.0 + self.step(edge.1)];
        let [Some(a), Some(b)] = ends.map(|p| self.cell[p]) else {
            return Some(0.5);
        };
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
        let ends = [edge.0, edge.0 + self.step(edge.1)];
        let t = self.wall(edge).unwrap_or_else(|| {
            let [a, b] = ends.map(|p| {
                let v = self.cell[p].map_or(0.0, |c| self.field[c]);
                match self.keep(p) {
                    Keep::Full => v.max(level + FULL_ABOVE),
                    _ => v,
                }
            });
            (a - level) / (a - b)
        });
        let (p, q) = (self.place(ends[0]), self.place(ends[1]));
        add(p, scale(sub(q, p), t.clamp(FROM_END, 1.0 - FROM_END)))
    }

    /// Calls `f` for each triangle of the surface at `level`, seen from outside.
    fn triangles(&self, level: f64, mut f: impl FnMut(Corners)) {
        let inside: Vec<bool> = (0..self.out.len()).map(|p| self.inside(p, level)).collect();
        let steps: [usize; 8] = std::array::from_fn(|m| self.step(m as u8));
        for first in 0..inside.len() {
            let at = self.at(first);
            if (0..3).any(|a| at[a] + 1 == self.n[a]) {
                continue;
            }
            let count = steps.iter().filter(|&&s| inside[first + s]).count();
            if count == 0 || count == 8 {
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
                for [a, b, c] in faces {
                    let middle = |e: Edge| {
                        let (p, q) = (self.at(e.0), self.at(e.0 + steps[e.1 as usize]));
                        [0, 1, 2].map(|k| 0.5 * (p[k] + q[k]) as f64)
                    };
                    let (p, q, r) = (middle(a), middle(b), middle(c));
                    let normal = cross(sub(q, p), sub(r, p));
                    f(if dot(normal, outward) > 0.0 {
                        [a, b, c]
                    } else {
                        [a, c, b]
                    });
                }
            }
        }
    }

    /// The volume inside the surface at `level`, about a corner of the block.
    fn volume(&self, level: f64) -> f64 {
        let base = self.layout.problem.grid.origin;
        let mut sum = 0.0;
        self.triangles(level, |t| {
            let [a, b, c] = t.map(|e| sub(self.point(e, level), base));
            sum += dot(a, cross(b, c)) / 6.0;
        });
        sum
    }

    /// Takes the pieces out that carry nothing; returns how many (D24).
    fn leave_out(&mut self, level: f64) -> usize {
        let mut seen: Vec<bool> = (0..self.out.len()).map(|p| !self.inside(p, level)).collect();
        let steps: Vec<usize> = (1..8).map(|m| self.step(m)).collect();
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
                // no point inside lies on the ring, so both ways stay in the lattice
                for q in steps.iter().flat_map(|s| [p - s, p + s]) {
                    if !std::mem::replace(&mut seen[q], true) {
                        piece.push(q);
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
        lattice.triangles(level, |t| {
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
            let mut name = FREE.to_string();
            if t.iter().all(|&e| on_wall(e)) {
                let [a, b, c] = tri.map(|i| surface.points[i]);
                let node = lattice.node_at(scale(add(a, add(b, c)), 1.0 / 3.0));
                let mut all = Vec::new();
                for (set, mask, found) in &mut masks {
                    if node.is_some_and(|n| mask[n]) {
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
        });
        if surface.tris.is_empty() {
            return Err(failed(
                "the part has no cell of at least half density: it has no surface",
            ));
        }
        let volume = lattice.volume(level);
        Ok(PartSurface {
            hollows: hollows(&surface),
            surface,
            regions,
            level,
            volume,
            left_out: (count, whole - volume),
            without_surface: (masks.iter().filter(|m| !m.2))
                .map(|(name, ..)| name.to_string())
                .collect(),
        })
    }
}
