//! How two surfaces lie to each other in the undeformed mesh (F-1694, ADR 1779): the gap, the angle, and the nodes of each that
//! lie beyond the outline of the other.

use super::*;

/// A node farther beyond an outline than this part of the mean edge of the face there has no partner, as in the search of
/// the contact solve.
const REACH: f64 = 1e-2;

/// How far from an edge of a face, in face coordinates, a point still counts as on it.
const ON_EDGE: f64 = 1e-9;

/// A node inside its own outline that lies beyond the other one by up to this part of the mean edge of the face there is a
/// little beside it, as in the report of a run (ADR 1765 D13).
const LITTLE: f64 = 0.05;

/// The nodes a little beside another surface: most of the area around them lies on it, but they have no partner there (ADR
/// 1779 amendments 2 and 3).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub struct Beside {
    /// How many.
    pub nodes: usize,
    /// How far the farthest of them lies beyond, along the other surface, m.
    pub length: f64,
    /// The same in mean edges of the face there.
    pub edges: f64,
    /// Its place; the origin without one.
    pub place: Vec3,
}

/// The nodes of one surface against the outline of another.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub struct Overhang {
    /// The nodes of the surface.
    pub nodes: usize,
    /// Those of them on its own outline.
    pub edge_nodes: usize,
    /// The nodes beyond the outline of the other surface.
    pub beyond: usize,
    /// Those of them on the outline of their own.
    pub edge_beyond: usize,
    /// How far the farthest of them lies beyond, along the other surface, m.
    pub length: f64,
    /// The same in mean edges of the face there.
    pub edges: f64,
    /// Its place; the origin when none lies beyond.
    pub place: Vec3,
    /// Those of the nodes beyond that lie there by less than half a face. The rest is an overhang of the shape.
    pub beside: Beside,
}

/// How two surfaces lie to each other.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct SurfaceFit {
    /// The smallest and the largest gap at the nodes of the first surface, m, along the normal of the second, with their
    /// places; below 0 the surfaces overlap. `None` when no node of the first lies opposite the second.
    pub gap: Option<[(f64, Vec3); 2]>,
    /// The largest angle from parallel at the middle of a face of the first surface, degrees, with its place.
    pub angle: Option<(f64, Vec3)>,
    /// The mean of that angle by area, degrees; 0 without one.
    pub mean_angle: f64,
    /// The first surface over the outline of the second.
    pub first: Overhang,
    /// The second surface over the outline of the first.
    pub second: Overhang,
}

/// The nearest point of a surface.
struct Foot {
    face: usize,
    /// Outwards of the body.
    normal: Vec3,
    /// From the nearest point to the point asked for.
    way: Vec3,
    /// The nearest point is on the outline.
    outline: bool,
}

impl Foot {
    /// The way along the normal, and the length of the rest.
    fn split(&self) -> (f64, f64) {
        let gap = dot(self.way, self.normal);
        (gap, norm([0, 1, 2].map(|i| self.way[i] - gap * self.normal[i])))
    }
}

/// The corners of an edge, the smaller node first.
fn edge(f: &Face, k: usize) -> [usize; 2] {
    let [a, b] = [f.nodes[k], f.nodes[(k + 1) % f.corners()]];
    [a.min(b), a.max(b)]
}

/// The mean distance of the corners along the edges.
fn mean_edge(f: &Face) -> f64 {
    let n = f.corners();
    (0..n).map(|k| distance(f.x[k], f.x[(k + 1) % n])).sum::<f64>() / n as f64
}

/// Whether `uv` lies on edge `k`, which goes from corner `k` to the next.
fn on_edge(f: &Face, uv: [f64; 2], k: usize) -> bool {
    let [u, v] = uv;
    let off = if f.is_triangle() {
        [v, 1.0 - u - v, u][k]
    } else {
        [1.0 + v, 1.0 - u, 1.0 - v, 1.0 + u][k]
    };
    off <= ON_EDGE
}

/// A surface whose nearest point is found through a tree of boxes: also a point far from it costs little.
struct Surface {
    faces: Vec<Face>,
    boxes: Vec<(Vec3, Vec3)>,
    /// The faces in the order of the tree, whose halves are its branches.
    order: Vec<usize>,
    tree: Vec<(Vec3, Vec3)>,
    outline: BTreeSet<[usize; 2]>,
    corners: BTreeSet<usize>,
}

/// The faces of a leaf.
const LEAF: usize = 4;

impl Surface {
    fn new(mesh: &SolidMesh, set: &str) -> Result<Surface> {
        let faces = faces_of(mesh, set, &|x| x)?;
        if faces.is_empty() {
            return Err(tie_error(format!("surface '{set}' has no face")));
        }
        let mut count: BTreeMap<[usize; 2], usize> = BTreeMap::new();
        for f in &faces {
            for k in 0..f.corners() {
                *count.entry(edge(f, k)).or_default() += 1;
            }
        }
        let outline: BTreeSet<_> = count.into_iter().filter(|&(_, n)| n == 1).map(|(e, _)| e).collect();
        // a curved face is the one through its corners plus, for each edge, the offset of its middle node from the middle of
        // the edge times a function; those functions are not below 0 and add up to 2 at most
        let around = |f: &Face| {
            let (lo, hi) = f.bbox();
            let c = f.corners();
            let off = |a: usize| {
                let (p, q) = (f.x[a - c], f.x[(a - c + 1) % c]);
                distance(f.x[a], [0, 1, 2].map(|i| 0.5 * (p[i] + q[i])))
            };
            let more = 2.0 * (c..f.n()).map(off).fold(0.0, f64::max);
            (lo.map(|x| x - more), hi.map(|x| x + more))
        };
        let mut s = Surface {
            boxes: faces.iter().map(around).collect(),
            order: (0..faces.len()).collect(),
            tree: Vec::new(),
            corners: outline.iter().flatten().copied().collect(),
            outline,
            faces,
        };
        let mut order = std::mem::take(&mut s.order);
        s.grow(&mut order, 0);
        s.order = order;
        Ok(s)
    }

    /// Sorts `part` into the branch `at` of the tree; the branches below it are `2 at + 1` and `2 at + 2`.
    fn grow(&mut self, part: &mut [usize], at: usize) {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for &k in part.iter() {
            let (l, h) = self.boxes[k];
            for i in 0..3 {
                lo[i] = lo[i].min(l[i]);
                hi[i] = hi[i].max(h[i]);
            }
        }
        if self.tree.len() <= at {
            self.tree.resize(at + 1, ([0.0; 3], [0.0; 3]));
        }
        self.tree[at] = (lo, hi);
        if part.len() <= LEAF {
            return;
        }
        let long = (0..3).fold(0, |a, i| if hi[i] - lo[i] > hi[a] - lo[a] { i } else { a });
        let boxes = &self.boxes;
        let middle = |k: usize| boxes[k].0[long] + boxes[k].1[long];
        let half = part.len() / 2;
        part.select_nth_unstable_by(half, |&a, &b| middle(a).total_cmp(&middle(b)).then(a.cmp(&b)));
        let (left, right) = part.split_at_mut(half);
        self.grow(left, 2 * at + 1);
        self.grow(right, 2 * at + 2);
    }

    fn foot(&self, p: Vec3) -> Result<Foot> {
        let away = |b: &(Vec3, Vec3)| norm([0, 1, 2].map(|i| (b.0[i] - p[i]).max(p[i] - b.1[i]).max(0.0)));
        let mut best: Option<(f64, usize, [f64; 2])> = None;
        let closer = |d: f64, best: &Option<(f64, usize, [f64; 2])>| best.map_or(true, |b| d < b.0);
        let mut open = vec![(away(&self.tree[0]), 0, 0, self.order.len())];
        while let Some((d, at, from, to)) = open.pop() {
            if !closer(d, &best) {
                continue;
            }
            if to - from <= LEAF {
                for &k in &self.order[from..to] {
                    if closer(away(&self.boxes[k]), &best) {
                        let (uv, d) = self.faces[k].nearest(p)?;
                        if closer(d, &best) {
                            best = Some((d, k, uv));
                        }
                    }
                }
                continue;
            }
            let half = from + (to - from) / 2;
            let [l, r] = [(2 * at + 1, from, half), (2 * at + 2, half, to)];
            let [l, r] = [l, r].map(|(at, from, to)| (away(&self.tree[at]), at, from, to));
            // the nearer one is taken first
            open.extend(if l.0 <= r.0 { [r, l] } else { [l, r] });
        }
        let (_, face, uv) = best.ok_or_else(|| tie_error(format!("no nearest point for {p:?}")))?;
        let f = &self.faces[face];
        let (x, xu, xv, _) = f.eval(uv)?;
        let on: Vec<usize> = (0..f.corners()).filter(|&k| on_edge(f, uv, k)).collect();
        // the corner between two edges is the end of the first and the start of the second
        let corner =
            |k: &usize| on.contains(&((k + f.corners() - 1) % f.corners())) && self.corners.contains(&f.nodes[*k]);
        Ok(Foot {
            face,
            normal: unit(cross(xu, xv)),
            way: sub(p, x),
            outline: on.iter().any(|&k| self.outline.contains(&edge(f, k))) || on.iter().any(corner),
        })
    }

    /// The nodes with their places, and whether each is on the outline, also between two corners.
    fn nodes(&self) -> BTreeMap<usize, (Vec3, bool)> {
        let mut out: BTreeMap<usize, (Vec3, bool)> = BTreeMap::new();
        for f in &self.faces {
            let c = f.corners();
            for (a, (&n, &x)) in f.nodes.iter().zip(&f.x).enumerate() {
                let on = if a < c {
                    self.corners.contains(&n)
                } else {
                    a < 2 * c && self.outline.contains(&edge(f, a - c))
                };
                out.entry(n).or_insert((x, false)).1 |= on;
            }
        }
        out
    }

    /// The nodes on the outline each of whose outline edges has `other` opposite at half the depth of its face.
    fn half_on(&self, other: &Surface) -> Result<BTreeSet<usize>> {
        let (mut on, mut off) = (BTreeSet::new(), BTreeSet::new());
        for f in &self.faces {
            let c = f.corners();
            for k in (0..c).filter(|&k| self.outline.contains(&edge(f, k))) {
                let (p, q) = (f.x[k], f.x[(k + 1) % c]);
                let middle = [0, 1, 2].map(|i| 0.5 * (p[i] + q[i]));
                let centre = [0, 1, 2].map(|i| f.x[..c].iter().map(|x| x[i]).sum::<f64>() / c as f64);
                let (along, inward) = (unit(sub(q, p)), sub(centre, middle));
                let part = dot(inward, along);
                // the centre of a triangle lies at a third of its depth
                let half = if f.is_triangle() { 1.5 } else { 1.0 };
                let foot = other.foot([0, 1, 2].map(|i| middle[i] + half * (inward[i] - part * along[i])))?;
                let beyond = foot.outline && foot.split().1 > REACH * mean_edge(&other.faces[foot.face]);
                let to = if beyond { &mut off } else { &mut on };
                to.extend([f.nodes[k], f.nodes[(k + 1) % c]]);
                to.extend(f.nodes.get(c + k));
            }
        }
        Ok(&on - &off)
    }

    /// The nodes of this surface over the outline of `other`; `opposite` gets the gap and the place of each of the rest.
    fn over(&self, other: &Surface, mut opposite: impl FnMut(f64, Vec3)) -> Result<Overhang> {
        let mut o = Overhang::default();
        let half_on = self.half_on(other)?;
        for (n, (x, edge)) in self.nodes() {
            let foot = other.foot(x)?;
            let (gap, beyond) = foot.split();
            let size = mean_edge(&other.faces[foot.face]);
            o.nodes += 1;
            o.edge_nodes += usize::from(edge);
            if !(foot.outline && beyond > REACH * size) {
                opposite(gap, x);
                continue;
            }
            o.beyond += 1;
            o.edge_beyond += usize::from(edge);
            if beyond > o.length {
                (o.length, o.edges, o.place) = (beyond, beyond / size, x);
            }
            if half_on.contains(&n) || beyond <= LITTLE * size {
                let b = &mut o.beside;
                b.nodes += 1;
                if beyond > b.length {
                    (b.length, b.edges, b.place) = (beyond, beyond / size, x);
                }
            }
        }
        Ok(o)
    }
}

/// How the surface sets `first` and `second` of `mesh` lie to each other.
pub fn surface_fit(mesh: &SolidMesh, first: &str, second: &str) -> Result<SurfaceFit> {
    let [a, b] = [Surface::new(mesh, first)?, Surface::new(mesh, second)?];
    let mut gap: Option<[(f64, Vec3); 2]> = None;
    let over = a.over(&b, |g, x| {
        let [low, high] = gap.get_or_insert([(g, x); 2]);
        if g < low.0 {
            *low = (g, x);
        }
        if g > high.0 {
            *high = (g, x);
        }
    })?;
    let under = b.over(&a, |_, _| {})?;
    let mut angle: Option<(f64, Vec3)> = None;
    let (mut sum, mut area) = (0.0, 0.0);
    for f in &a.faces {
        let (x, xu, xv, _) = f.eval(f.centre_uv())?;
        let foot = b.foot(x)?;
        if foot.outline && foot.split().1 > REACH * mean_edge(&b.faces[foot.face]) {
            continue;
        }
        let normal = unit(cross(xu, xv));
        let off = norm(cross(normal, foot.normal))
            .atan2(-dot(normal, foot.normal))
            .to_degrees();
        let weight = norm(f.area_vector()?);
        sum += weight * off;
        area += weight;
        if angle.map_or(true, |a| off > a.0) {
            angle = Some((off, x));
        }
    }
    Ok(SurfaceFit {
        gap,
        angle,
        mean_angle: if area > 0.0 { sum / area } else { 0.0 },
        first: over,
        second: under,
    })
}
