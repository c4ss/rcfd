//! The nearest of many wall triangles (F-1442, ADR 1578). A tree of boxes picks the few triangles that can be the nearest; the
//! loop over all triangles that this replaces then runs over those, in their order, so that the distance is that of the full
//! loop bit for bit, ties included.

use super::point_triangle_distance;
use rcfd_core::vec3::{self, Vec3};

/// Below this many triangles every one is looked at.
const SMALL: usize = 64;
/// Triangles in a leaf of the tree.
const LEAF: usize = 8;
/// The collection reaches past the upper bound of the distance by this part of it, and by `REACH_ABS` of the largest
/// coordinate (ADR 1578 D1).
const REACH: f64 = 1e-3;
const REACH_ABS: f64 = 1e-12;
/// The smallest `h s^2` over the largest coordinate, `h` the longest edge and `s = 2 area / h^2`, of a triangle whose
/// computed distance is never below that of its box by more than the reach (ADR 1578 D3).
const SHAPE: f64 = 1e-10;
/// The bounds of D3 hold for points within this many times the largest coordinate.
const NEAR: f64 = 10.0;

#[derive(Debug, Clone, Copy)]
struct Bounds {
    lo: Vec3,
    hi: Vec3,
}

impl Bounds {
    fn of(t: &[Vec3; 3]) -> Bounds {
        let (mut lo, mut hi) = (t[0], t[0]);
        for p in t {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        Bounds { lo, hi }
    }

    /// The square of the distance of `p` from the box, a lower bound of that to what is in it. It grows with a box that
    /// shrinks also in rounded numbers, since each operation rounds monotonically.
    fn d2(&self, p: Vec3) -> f64 {
        let mut d2 = 0.0;
        for k in 0..3 {
            let e = (self.lo[k] - p[k]).max(p[k] - self.hi[k]).max(0.0);
            d2 += e * e;
        }
        d2
    }
}

struct Node {
    bounds: Bounds,
    /// A leaf: its part of `order`. Else `None`: the first child follows the node.
    leaf: Option<(usize, usize)>,
    second: usize,
}

/// The working space of [`WallSearch::distance`], kept from point to point.
#[derive(Debug, Default)]
pub struct Scratch {
    /// The nodes and triangles looked at since it was made.
    pub looked_at: usize,
    near: Vec<usize>,
    stack: Vec<usize>,
    /// The triangle that gave the last upper bound.
    last: Option<usize>,
}

/// The triangles of the walls, ready for the distance of many points.
pub struct WallSearch<'a> {
    tris: &'a [[Vec3; 3]],
    boxes: Vec<Bounds>,
    /// Empty: every triangle is looked at for every point.
    nodes: Vec<Node>,
    order: Vec<usize>,
    /// Slivers and the like, in every collection.
    always: Vec<usize>,
    size: f64,
}

impl<'a> WallSearch<'a> {
    /// The search over `tris`; their order decides ties.
    pub fn new(tris: &'a [[Vec3; 3]]) -> WallSearch<'a> {
        let boxes: Vec<Bounds> = tris.iter().map(Bounds::of).collect();
        let mut out = WallSearch {
            tris,
            boxes,
            nodes: Vec::new(),
            order: Vec::new(),
            always: Vec::new(),
            size: 0.0,
        };
        let coordinates = || tris.iter().flatten().flatten();
        out.size = coordinates().fold(0.0, |a: f64, x| a.max(x.abs()));
        // beyond these sizes a square leaves the range of a double
        let fits = coordinates().all(|x| x.is_finite()) && (1e-100..=1e100).contains(&out.size);
        if tris.len() < SMALL || !fits {
            return out;
        }
        for (i, t) in tris.iter().enumerate() {
            if well_shaped(t, out.size) {
                out.order.push(i);
            } else {
                out.always.push(i);
            }
        }
        if !out.order.is_empty() {
            out.split(0, out.order.len());
        }
        out
    }

    /// The node over `order[from..to]` and those below it.
    fn split(&mut self, from: usize, to: usize) {
        let mut b = self.boxes[self.order[from]];
        for &i in &self.order[from..to] {
            for k in 0..3 {
                b.lo[k] = b.lo[k].min(self.boxes[i].lo[k]);
                b.hi[k] = b.hi[k].max(self.boxes[i].hi[k]);
            }
        }
        let node = self.nodes.len();
        let leaf = (to - from <= LEAF).then_some((from, to));
        self.nodes.push(Node {
            bounds: b,
            leaf,
            second: 0,
        });
        if leaf.is_some() {
            return;
        }
        let side = vec3::sub(b.hi, b.lo);
        let k = (1..3).fold(0, |a, k| if side[k] > side[a] { k } else { a });
        let middle = (from + to) / 2;
        let boxes = &self.boxes;
        let centre = |i: usize| boxes[i].lo[k] + boxes[i].hi[k];
        self.order[from..to]
            .select_nth_unstable_by(middle - from, |&a, &b| centre(a).total_cmp(&centre(b)).then(a.cmp(&b)));
        self.split(from, middle);
        self.nodes[node].second = self.nodes.len();
        self.split(middle, to);
    }

    /// The distance of `p` from the nearest triangle, the double that the loop over all of them gives; infinite without any.
    pub fn distance(&self, p: Vec3, s: &mut Scratch) -> f64 {
        let near = p.iter().all(|x| x.abs() <= NEAR * self.size);
        if self.nodes.is_empty() || !near {
            s.looked_at += self.tris.len();
            return self.in_order(p, 0..self.tris.len());
        }
        let reach = self.upper_bound(p, s) * (1.0 + REACH) + REACH_ABS * self.size;
        self.collect(p, reach * reach, s);
        s.near.extend_from_slice(&self.always);
        s.near.sort_unstable();
        s.looked_at += s.near.len();
        self.in_order(p, s.near.iter().copied())
    }

    /// The loop that decides: the triangles `which` in their order, each skipped when its box is no nearer than the best.
    fn in_order(&self, p: Vec3, which: impl Iterator<Item = usize>) -> f64 {
        let mut best = f64::INFINITY;
        for i in which {
            if self.boxes[i].d2(p) >= best * best {
                continue;
            }
            let [a, b, c] = self.tris[i];
            best = best.min(point_triangle_distance(p, a, b, c));
        }
        best
    }

    /// The distance to some triangle of the tree, near the smallest there is.
    fn upper_bound(&self, p: Vec3, s: &mut Scratch) -> f64 {
        let to = |i: usize| {
            let [a, b, c] = self.tris[i];
            point_triangle_distance(p, a, b, c)
        };
        let mut best = s.last.map_or(f64::INFINITY, |i| f64::INFINITY.min(to(i)));
        s.stack.clear();
        s.stack.push(0);
        while let Some(n) = s.stack.pop() {
            let node = &self.nodes[n];
            s.looked_at += 1;
            if node.bounds.d2(p) >= best * best {
                continue;
            }
            if let Some((from, to_)) = node.leaf {
                for &i in &self.order[from..to_] {
                    s.looked_at += 1;
                    if self.boxes[i].d2(p) < best * best {
                        let d = to(i);
                        if d < best {
                            (best, s.last) = (d, Some(i));
                        }
                    }
                }
            } else {
                let (a, b) = (n + 1, node.second);
                let first = self.nodes[a].bounds.d2(p) <= self.nodes[b].bounds.d2(p);
                s.stack.extend(if first { [b, a] } else { [a, b] });
            }
        }
        best
    }

    /// The triangles of the tree whose boxes are within the square distance `reach2` of `p`, into `s.near`.
    fn collect(&self, p: Vec3, reach2: f64, s: &mut Scratch) {
        s.near.clear();
        s.stack.clear();
        s.stack.push(0);
        while let Some(n) = s.stack.pop() {
            let node = &self.nodes[n];
            s.looked_at += 1;
            if node.bounds.d2(p) > reach2 {
                continue;
            }
            if let Some((from, to)) = node.leaf {
                s.looked_at += to - from;
                let boxes = &self.boxes;
                s.near
                    .extend(self.order[from..to].iter().filter(|&&i| boxes[i].d2(p) <= reach2));
            } else {
                s.stack.extend([n + 1, node.second]);
            }
        }
    }
}

/// Whether rounding cannot put the computed nearest point of the triangle outside it by more than the reach allows.
fn well_shaped(t: &[Vec3; 3], size: f64) -> bool {
    let (ab, ac, bc) = (vec3::sub(t[1], t[0]), vec3::sub(t[2], t[0]), vec3::sub(t[2], t[1]));
    let h = vec3::norm(ab).max(vec3::norm(ac)).max(vec3::norm(bc));
    let s = vec3::norm(vec3::cross(ab, ac)) / (h * h);
    // false for a point, whose s is not a number
    h * s * s >= SHAPE * size
}
