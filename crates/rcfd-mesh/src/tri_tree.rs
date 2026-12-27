//! A tree of boxes over the triangles of a surface for closest-point queries (F-1527, ADR 1631 D1). It gives the triangle
//! that a pass over all triangles gives: the smallest computed distance and, of equal ones, the lowest number.

use crate::surface::TriSurface;
use crate::surface_remesh::closest_on_triangle;
use rcfd_core::vec3::{cross, dot, norm, sub, Vec3};

/// Triangles in a leaf.
const LEAF: usize = 8;

/// Deeper than any tree of halves over 32-bit numbers.
const DEPTH: usize = 40;

struct Node {
    lo: Vec3,
    hi: Vec3,
    /// A leaf: its first place in `order`. A branch: its second child; the first is the next node.
    at: u32,
    /// Triangles of a leaf; 0 for a branch.
    count: u32,
}

/// The tree.
pub(crate) struct TriTree {
    nodes: Vec<Node>,
    order: Vec<u32>,
}

/// The box of a triangle, widened by what rounding may move its computed closest point (ADR 1631 D1).
fn widened(p: [Vec3; 3], extent: f64) -> (Vec3, Vec3) {
    let edges = [sub(p[1], p[0]), sub(p[2], p[1]), sub(p[0], p[2])];
    let long = edges.iter().map(|e| norm(*e)).fold(0.0, f64::max);
    let height = norm(cross(edges[0], edges[1])) / long;
    let thin = long / height;
    // a triangle without height gives infinity or no number: its whole length
    let part = 1e-13 * thin * thin;
    let by = long * if part < 1.0 { part } else { 1.0 } + 1e-12 * extent;
    let lo = [0, 1, 2].map(|k| p[0][k].min(p[1][k]).min(p[2][k]) - by);
    let hi = [0, 1, 2].map(|k| p[0][k].max(p[1][k]).max(p[2][k]) + by);
    (lo, hi)
}

impl TriTree {
    /// The tree of the triangles of `s`.
    pub(crate) fn new(s: &TriSurface) -> TriTree {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in &s.points {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        // the rounding of a coordinate grows with its distance from the origin
        let extent = (0..3).map(|k| lo[k].abs().max(hi[k].abs())).fold(0.0, f64::max);
        let boxes: Vec<(Vec3, Vec3)> = (0..s.n_tris()).map(|i| widened(s.tri_points(i), extent)).collect();
        let mut tree = TriTree {
            nodes: Vec::with_capacity(s.n_tris() / 2 + 1),
            order: (0..s.n_tris() as u32).collect(),
        };
        if s.n_tris() > 0 {
            tree.branch(&boxes, 0, s.n_tris());
        }
        tree
    }

    fn branch(&mut self, boxes: &[(Vec3, Vec3)], from: usize, to: usize) {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        let (mut first, mut last) = (lo, hi);
        for &i in &self.order[from..to] {
            let (l, h) = boxes[i as usize];
            for k in 0..3 {
                lo[k] = lo[k].min(l[k]);
                hi[k] = hi[k].max(h[k]);
                let centre = l[k] + h[k];
                first[k] = first[k].min(centre);
                last[k] = last[k].max(centre);
            }
        }
        let me = self.nodes.len();
        let leaf = to - from <= LEAF;
        self.nodes.push(Node {
            lo,
            hi,
            at: from as u32,
            count: if leaf { (to - from) as u32 } else { 0 },
        });
        if leaf {
            return;
        }
        let wide = |k: usize| last[k] - first[k];
        let axis = (1..3).fold(0, |a, k| if wide(k) > wide(a) { k } else { a });
        let centre = |i: u32| boxes[i as usize].0[axis] + boxes[i as usize].1[axis];
        let half = (to - from) / 2;
        self.order[from..to].select_nth_unstable_by(half, |a, b| centre(*a).total_cmp(&centre(*b)).then(a.cmp(b)));
        self.branch(boxes, from, from + half);
        self.nodes[me].at = self.nodes.len() as u32;
        self.branch(boxes, from + half, to);
    }

    fn box_distance2(&self, node: usize, p: Vec3) -> f64 {
        let n = &self.nodes[node];
        (0..3)
            .map(|k| {
                let d = (n.lo[k] - p[k]).max(p[k] - n.hi[k]).max(0.0);
                d * d
            })
            .sum()
    }

    /// The closest point of `s`, the surface of this tree, to `p`: the point, its triangle and its weights.
    pub(crate) fn closest(&self, s: &TriSurface, p: Vec3) -> (Vec3, usize, [f64; 3]) {
        let mut best = (f64::INFINITY, [0.0; 3], 0usize, [0.0; 3]);
        if self.nodes.is_empty() {
            return (best.1, best.2, best.3);
        }
        let mut todo = [(0.0, 0usize); DEPTH];
        let mut n = 1;
        while n > 0 {
            n -= 1;
            let (d, node) = todo[n];
            // a branch at the same distance may hold a triangle of a lower number
            if d > best.0 {
                continue;
            }
            let Node { at, count, .. } = self.nodes[node];
            let at = at as usize;
            if count == 0 {
                let (a, b) = (node + 1, at);
                let (da, db) = (self.box_distance2(a, p), self.box_distance2(b, p));
                let (near, far) = if db < da {
                    ((db, b), (da, a))
                } else {
                    ((da, a), (db, b))
                };
                todo[n] = far;
                todo[n + 1] = near;
                n += 2;
                continue;
            }
            for &i in &self.order[at..at + count as usize] {
                let i = i as usize;
                let [a, b, c] = s.tri_points(i);
                let (q, w) = closest_on_triangle(p, a, b, c);
                let d = sub(p, q);
                let d2 = dot(d, d);
                if d2 < best.0 || (d2 == best.0 && i < best.2) {
                    best = (d2, q, i, w);
                }
            }
        }
        (best.1, best.2, best.3)
    }
}
