//! A tree of axis-aligned boxes over a list of items (triangles or points), for nearest-item, ray and pair queries
//! (F-1571, ADR 1675 D9). It holds boxes and item numbers only; the caller measures the items. Built by halving at
//! the median, so the result depends on the input order and on nothing else.

use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, Vec3};

const LEAF: usize = 4;

#[derive(Debug, Clone)]
struct Node {
    lo: Vec3,
    hi: Vec3,
    /// A leaf holds `items[first..first + count]`; an inner node has `count == 0`, its left child next to it and its
    /// right child at `first`.
    first: usize,
    count: usize,
}

/// The tree; see the module text.
#[derive(Debug, Clone)]
pub struct BoxTree {
    nodes: Vec<Node>,
    items: Vec<usize>,
    /// One per node, or none at all.
    slabs: Vec<Slab>,
}

/// All corners `x` of a node have `x . way` from `lo` to `hi`. For facets around a round face this bounds their distance far
/// better than a box does (ADR 1675 D15).
#[derive(Debug, Clone, Copy)]
struct Slab {
    way: Vec3,
    lo: f64,
    hi: f64,
}

impl Slab {
    /// Square of a distance that no point of the node goes below.
    fn distance2(&self, p: Vec3) -> f64 {
        let at = dot(p, self.way);
        (self.lo - at).max(at - self.hi).max(0.0).powi(2)
    }
}

/// Square of the distance from a point to a box.
fn point_box2(p: Vec3, n: &Node) -> f64 {
    (0..3)
        .map(|k| (n.lo[k] - p[k]).max(p[k] - n.hi[k]).max(0.0).powi(2))
        .sum()
}

/// Square of the distance between two boxes.
fn box_box2(a: &Node, b: &Node) -> f64 {
    (0..3)
        .map(|k| (a.lo[k] - b.hi[k]).max(b.lo[k] - a.hi[k]).max(0.0).powi(2))
        .sum()
}

/// Where the ray `o + t d`, `0 <= t <= t_max`, enters a box.
fn ray_box(o: Vec3, d: Vec3, t_max: f64, n: &Node) -> Option<f64> {
    let (mut t0, mut t1) = (0.0f64, t_max);
    for k in 0..3 {
        if d[k] == 0.0 {
            if o[k] < n.lo[k] || o[k] > n.hi[k] {
                return None;
            }
        } else {
            let (a, b) = ((n.lo[k] - o[k]) / d[k], (n.hi[k] - o[k]) / d[k]);
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
        }
    }
    (t0 <= t1).then_some(t0)
}

impl BoxTree {
    /// A tree over `items`, whose boxes are `boxes(item)` as `(low, high)`.
    pub fn new(mut items: Vec<usize>, boxes: impl Fn(usize) -> (Vec3, Vec3)) -> Self {
        let mut nodes = Vec::with_capacity(items.len() / 2 + 1);
        if !items.is_empty() {
            let n = items.len();
            build(&mut nodes, &mut items, 0, n, &boxes);
        }
        BoxTree {
            nodes,
            items,
            slabs: Vec::new(),
        }
    }

    /// The same tree of triangles with a second bound for [`BoxTree::nearest`], which then measures fewer items and finds
    /// the same one. `corners` gives an item's triangle; `pad` is how far a measured point may lie off it by rounding, to
    /// which a thin triangle adds its own.
    pub fn with_slabs(mut self, corners: impl Fn(usize) -> [Vec3; 3], pad: f64) -> Self {
        let mut slabs = Vec::with_capacity(self.nodes.len());
        // the items of a node, and the sum of their area vectors, from the leaves up
        let mut below = vec![(0usize, 0usize, [0.0; 3]); self.nodes.len()];
        for i in (0..self.nodes.len()).rev() {
            let n = &self.nodes[i];
            below[i] = if n.count > 0 {
                let own = &self.items[n.first..n.first + n.count];
                let sum = own.iter().fold([0.0; 3], |sum, &k| {
                    let [a, b, c] = corners(k);
                    add(sum, cross(sub(b, a), sub(c, a)))
                });
                (n.first, n.count, sum)
            } else {
                let (a, b) = (below[i + 1], below[n.first]);
                (a.0, a.1 + b.1, add(a.2, b.2))
            };
        }
        for (first, count, sum) in below {
            let long = norm(sum);
            // facets that cancel out have no direction: the slab then bounds nothing
            let way = if long > 0.0 { scale(sum, 1.0 / long) } else { [0.0; 3] };
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for &k in &self.items[first..first + count] {
                let t = corners(k);
                let by = pad + thin_pad(t);
                for x in t {
                    lo = lo.min(dot(x, way) - by);
                    hi = hi.max(dot(x, way) + by);
                }
            }
            slabs.push(Slab { way, lo, hi });
        }
        self.slabs = slabs;
        self
    }

    /// The nearest item to `p` among those with a squared distance below `limit2`. `measure` gives an item's squared
    /// distance and what the caller wants to keep of it.
    pub fn nearest<T>(
        &self,
        p: Vec3,
        limit2: f64,
        mut measure: impl FnMut(usize) -> (f64, T),
    ) -> Option<(f64, usize, T)> {
        let mut best = limit2;
        let mut found = None;
        let mut stack = Vec::with_capacity(64);
        if let Some(root) = self.nodes.first() {
            stack.push((point_box2(p, root), 0));
        }
        while let Some((d2, i)) = stack.pop() {
            if d2 >= best || self.slabs.get(i).is_some_and(|s| s.distance2(p) >= best) {
                continue;
            }
            let n = &self.nodes[i];
            if n.count > 0 {
                for &item in &self.items[n.first..n.first + n.count] {
                    let (d2, keep) = measure(item);
                    if d2 < best {
                        best = d2;
                        found = Some((d2, item, keep));
                    }
                }
                continue;
            }
            let (a, b) = (i + 1, n.first);
            let (da, db) = (point_box2(p, &self.nodes[a]), point_box2(p, &self.nodes[b]));
            if da <= db {
                stack.extend([(db, b), (da, a)]);
            } else {
                stack.extend([(da, a), (db, b)]);
            }
        }
        found
    }

    /// Every item of a leaf whose box is at most `reach` from `p`, the nearer boxes first. `visit` gives the reach from there on.
    pub fn each_near(&self, p: Vec3, mut reach: f64, mut visit: impl FnMut(usize) -> f64) {
        let mut stack = vec![0usize];
        while let Some(i) = stack.pop() {
            let Some(n) = self.nodes.get(i) else { break };
            if point_box2(p, n) > reach * reach {
                continue;
            }
            if n.count > 0 {
                for &item in &self.items[n.first..n.first + n.count] {
                    reach = visit(item);
                }
                continue;
            }
            let (a, b) = (i + 1, n.first);
            if point_box2(p, &self.nodes[a]) <= point_box2(p, &self.nodes[b]) {
                stack.extend([b, a]);
            } else {
                stack.extend([a, b]);
            }
        }
    }

    /// The first item that the ray `o + t d` meets, with its `t`. `hit` gives the `t` of an item, if it is met at all.
    pub fn first_hit(&self, o: Vec3, d: Vec3, mut hit: impl FnMut(usize) -> Option<f64>) -> Option<(f64, usize)> {
        let mut best: Option<(f64, usize)> = None;
        let mut stack = vec![0usize];
        while let Some(i) = stack.pop() {
            let Some(n) = self.nodes.get(i) else { break };
            let t_max = best.map_or(f64::INFINITY, |b| b.0);
            if ray_box(o, d, t_max, n).is_none() {
                continue;
            }
            if n.count == 0 {
                stack.extend([n.first, i + 1]);
                continue;
            }
            for &item in &self.items[n.first..n.first + n.count] {
                if let Some(t) = hit(item) {
                    if best.map_or(true, |b| t < b.0) {
                        best = Some((t, item));
                    }
                }
            }
        }
        best
    }

    /// The nearest pair of an item here and an item of `other`; `measure` as in [`BoxTree::nearest`].
    pub fn nearest_pair<T>(
        &self,
        other: &BoxTree,
        mut measure: impl FnMut(usize, usize) -> (f64, T),
    ) -> Option<(f64, T)> {
        let mut best = f64::INFINITY;
        let mut found = None;
        let mut stack = Vec::new();
        if let (Some(a), Some(b)) = (self.nodes.first(), other.nodes.first()) {
            stack.push((box_box2(a, b), 0, 0));
        }
        while let Some((d2, i, j)) = stack.pop() {
            if d2 >= best {
                continue;
            }
            let (a, b) = (&self.nodes[i], &other.nodes[j]);
            if a.count > 0 && b.count > 0 {
                for &p in &self.items[a.first..a.first + a.count] {
                    for &q in &other.items[b.first..b.first + b.count] {
                        let (d2, keep) = measure(p, q);
                        if d2 < best {
                            best = d2;
                            found = Some((d2, keep));
                        }
                    }
                }
                continue;
            }
            let size = |n: &Node| (0..3).map(|k| n.hi[k] - n.lo[k]).fold(0.0, f64::max);
            let split_a = b.count > 0 || (a.count == 0 && size(a) >= size(b));
            let mut next = if split_a {
                [(0.0, i + 1, j), (0.0, a.first, j)]
            } else {
                [(0.0, i, j + 1), (0.0, i, b.first)]
            };
            for n in &mut next {
                n.0 = box_box2(&self.nodes[n.1], &other.nodes[n.2]);
            }
            // the nearer one is taken from the stack first
            next.sort_by(|x, y| y.0.total_cmp(&x.0));
            stack.extend(next);
        }
        found
    }

    /// Every item of a leaf whose box meets the box from `lo` to `hi`; the item's own box may still lie beside it.
    pub fn each_in(&self, lo: Vec3, hi: Vec3, mut visit: impl FnMut(usize)) {
        let mut stack = vec![0usize];
        while let Some(i) = stack.pop() {
            let Some(n) = self.nodes.get(i) else { break };
            if (0..3).any(|k| n.lo[k] > hi[k] || n.hi[k] < lo[k]) {
                continue;
            }
            if n.count == 0 {
                stack.extend([n.first, i + 1]);
                continue;
            }
            self.items[n.first..n.first + n.count].iter().for_each(|&k| visit(k));
        }
    }

    /// The least of `value` below each node, for [`BoxTree::least_within`].
    pub fn least_values(&self, value: impl Fn(usize) -> f64) -> Vec<f64> {
        let mut out = vec![f64::INFINITY; self.nodes.len()];
        for i in (0..self.nodes.len()).rev() {
            let n = &self.nodes[i];
            out[i] = if n.count > 0 {
                let items = &self.items[n.first..n.first + n.count];
                items.iter().map(|&k| value(k)).fold(f64::INFINITY, f64::min)
            } else {
                out[i + 1].min(out[n.first])
            };
        }
        out
    }

    /// The item with the least value, below `limit`, among those at most `reach` from `p`. `least` is of
    /// [`BoxTree::least_values`]; `item` gives an item's value and its squared distance from `p`.
    pub fn least_within(
        &self,
        least: &[f64],
        p: Vec3,
        reach: f64,
        limit: f64,
        item: impl Fn(usize) -> (f64, f64),
    ) -> Option<(f64, usize)> {
        let (mut best, mut found) = (limit, None);
        let mut stack = vec![0usize];
        while let Some(i) = stack.pop() {
            let Some(n) = self.nodes.get(i) else { break };
            if least[i] >= best || point_box2(p, n) > reach * reach {
                continue;
            }
            if n.count == 0 {
                stack.extend([n.first, i + 1]);
                continue;
            }
            for &k in &self.items[n.first..n.first + n.count] {
                let (v, d2) = item(k);
                if v < best && d2 <= reach * reach {
                    best = v;
                    found = Some((v, k));
                }
            }
        }
        found
    }
}

/// What rounding may move the computed nearest point of a thin triangle: `l (l/h)^2 1e-13`, at most its length `l`.
fn thin_pad([a, b, c]: [Vec3; 3]) -> f64 {
    let edges = [sub(b, a), sub(c, b), sub(a, c)];
    let long = edges.iter().map(|&e| norm(e)).fold(0.0, f64::max);
    let thin = long * long / norm(cross(edges[0], edges[1]));
    let part = 1e-13 * thin * thin;
    // a triangle without height gives infinity or no number: its whole length
    long * if part < 1.0 { part } else { 1.0 }
}

fn build(
    nodes: &mut Vec<Node>,
    items: &mut [usize],
    first: usize,
    count: usize,
    boxes: &impl Fn(usize) -> (Vec3, Vec3),
) {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for &i in &items[first..first + count] {
        let (a, b) = boxes(i);
        for k in 0..3 {
            lo[k] = lo[k].min(a[k]);
            hi[k] = hi[k].max(b[k]);
        }
    }
    let me = nodes.len();
    nodes.push(Node { lo, hi, first, count });
    if count <= LEAF {
        return;
    }
    let axis = (0..3)
        .max_by(|&a, &b| (hi[a] - lo[a]).total_cmp(&(hi[b] - lo[b])))
        .unwrap_or(0);
    let middle = |i: usize| {
        let (a, b) = boxes(i);
        a[axis] + b[axis]
    };
    let half = count / 2;
    items[first..first + count].select_nth_unstable_by(half, |&a, &b| middle(a).total_cmp(&middle(b)).then(a.cmp(&b)));
    build(nodes, items, first, half, boxes);
    let right = nodes.len();
    build(nodes, items, first + half, count - half, boxes);
    nodes[me].first = right;
    nodes[me].count = 0;
}
