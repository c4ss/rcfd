//! F-1699 (ADR 1784): the part of a contactor face of 3 or 4 nodes that lies opposite the target in the undeformed model. With
//! small sliding the gap of a node is a weighted mean of the gap over that part ([`dual`]), and its area is the integral of its
//! shape function there. A node beyond the outline then carries what lies opposite, and no more; one with a
//! sliver only takes the pressure of its neighbours.

use super::*;

type Flat = [f64; 2];

/// Per node: points or other nodes, each with its weight.
type Lists = Vec<Vec<(usize, f64)>>;

/// The faces look at each other when the angle between their outward normals is above this: its cosine is below.
const OPPOSED: f64 = -0.3;

/// A piece smaller than this part of the square of the size of the face is left out.
const SPECK: f64 = 1e-12;

/// Twice the area of the triangle `a`, `b`, `p`: above 0 when `p` lies left of the way from `a` to `b`.
fn turn(a: Flat, b: Flat, p: Flat) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

/// The part of the convex polygon `poly` that lies in the convex polygon `within`, both turning left.
fn overlap(poly: &[Flat], within: &[Flat]) -> Vec<Flat> {
    let mut poly = poly.to_vec();
    for (i, &a) in within.iter().enumerate() {
        let b = within[(i + 1) % within.len()];
        let mut left = Vec::with_capacity(poly.len() + 1);
        for (k, &p) in poly.iter().enumerate() {
            let q = poly[(k + 1) % poly.len()];
            let (s, t) = (turn(a, b, p), turn(a, b, q));
            if s >= 0.0 {
                left.push(p);
            }
            if s * t < 0.0 {
                let f = s / (s - t);
                left.push([p[0] + f * (q[0] - p[0]), p[1] + f * (q[1] - p[1])]);
            }
        }
        if left.len() < 3 {
            return Vec::new();
        }
        poly = left;
    }
    poly
}

/// The face coordinates of the place `p` on the face with the corners `own`, and the shape functions and the area per unit of
/// the face coordinates there.
fn place(own: &[Flat], p: Flat) -> Option<([f64; 2], Vec<f64>, f64)> {
    let (a, b) = (sub2(own[1], own[0]), sub2(own[own.len() - 1], own[0]));
    let d = sub2(p, own[0]);
    let det = a[0] * b[1] - a[1] * b[0];
    let affine = [(d[0] * b[1] - d[1] * b[0]) / det, (a[0] * d[1] - a[1] * d[0]) / det];
    if own.len() == 3 {
        return Some((affine, face_shape_functions(3, affine).ok()?.0, det));
    }
    let mut at = affine.map(|c| (2.0 * c - 1.0).clamp(-1.0, 1.0));
    for _ in 0..30 {
        let (n, d) = face_shape_functions(4, at).ok()?;
        let sum = |w: &dyn Fn(usize) -> f64| [0, 1].map(|c| (0..4).map(|k| w(k) * own[k][c]).sum::<f64>());
        let off = sub2(p, sum(&|k| n[k]));
        let (u, v) = (sum(&|k| d[k][0]), sum(&|k| d[k][1]));
        let det = u[0] * v[1] - u[1] * v[0];
        let step = [
            (off[0] * v[1] - off[1] * v[0]) / det,
            (u[0] * off[1] - u[1] * off[0]) / det,
        ];
        at = [at[0] + step[0], at[1] + step[1]];
        if step[0].abs() + step[1].abs() < 1e-14 {
            break;
        }
    }
    let (n, d) = face_shape_functions(4, at).ok()?;
    let along = |j: usize| [0, 1].map(|c| (0..4).map(|k| d[k][j] * own[k][c]).sum::<f64>());
    let (u, v) = (along(0), along(1));
    let det = u[0] * v[1] - u[1] * v[0];
    (n.iter().all(|x| x.is_finite()) && det > 0.0).then_some((at, n, det))
}

fn sub2(a: Flat, b: Flat) -> Flat {
    [a[0] - b[0], a[1] - b[1]]
}

/// A face in space: its corners, its middle, its outward unit normal and its largest distance from the middle.
struct Patch {
    corners: Vec<Vec3>,
    middle: Vec3,
    normal: Vec3,
    size: f64,
}

impl Patch {
    fn of(reference: &[Vec3], f: &TargetFace) -> Patch {
        let corners: Vec<Vec3> = f.nodes[..f.shape.corners()].iter().map(|&v| reference[v]).collect();
        let k = corners.len();
        let middle = [0, 1, 2].map(|c| corners.iter().map(|x| x[c]).sum::<f64>() / k as f64);
        let across = match k {
            3 => cross(sub(corners[1], corners[0]), sub(corners[2], corners[0])),
            _ => cross(sub(corners[2], corners[0]), sub(corners[3], corners[1])),
        };
        let l = norm(across);
        let size = corners.iter().map(|&x| norm(sub(x, middle))).fold(0.0, f64::max);
        Patch {
            corners,
            middle,
            normal: across.map(|c| c / l),
            size,
        }
    }
}

/// The integration points of the parts of `first` that lie opposite `second`, each with its area. `reach` is how far apart the
/// faces may lie; without it the size of the one opposite.
pub(super) fn points(
    reference: &[Vec3],
    first: &[TargetFace],
    second: &[TargetFace],
    reach: Option<f64>,
) -> Vec<(GaussPoint, f64)> {
    let mut others: Vec<Patch> = second.iter().map(|f| Patch::of(reference, f)).collect();
    // along the longest side of the surface, so that a face looks at its neighbourhood only
    let ends = |c: usize| {
        let at = |p: &Patch| p.middle[c];
        others.iter().map(at).fold(f64::NEG_INFINITY, f64::max) - others.iter().map(at).fold(f64::INFINITY, f64::min)
    };
    let along = (0..3).max_by(|&a, &b| ends(a).total_cmp(&ends(b))).unwrap_or(0);
    others.sort_by(|a, b| a.middle[along].total_cmp(&b.middle[along]));
    let largest = others.iter().map(|p| p.size).fold(0.0, f64::max);
    let mut out = Vec::new();
    for f in first {
        let own = Patch::of(reference, f);
        let e = sub(own.corners[1], own.corners[0]);
        let part = dot(e, own.normal);
        let e = [0, 1, 2].map(|c| e[c] - part * own.normal[c]);
        let l = norm(e);
        let e = e.map(|c| c / l);
        let g = cross(own.normal, e);
        let flat = |x: Vec3| -> Flat { [dot(sub(x, own.middle), e), dot(sub(x, own.middle), g)] };
        let corners: Vec<Flat> = own.corners.iter().map(|&x| flat(x)).collect();
        let near = own.size + largest + reach.unwrap_or(2.0 * largest);
        let from = others.partition_point(|p| p.middle[along] < own.middle[along] - near);
        for other in others[from..]
            .iter()
            .take_while(|p| p.middle[along] <= own.middle[along] + near)
        {
            let way = sub(other.middle, own.middle);
            let up = dot(way, own.normal).abs();
            // two faces that lean against each other come nearer than their middles by the sum of their sizes at most
            if dot(other.normal, own.normal) > OPPOSED
                || up > reach.unwrap_or(2.0 * other.size) + own.size.min(other.size)
                || norm(way) > near
            {
                continue;
            }
            // against the sense of the first face, so turned round
            let around: Vec<Flat> = other.corners.iter().rev().map(|&x| flat(x)).collect();
            let piece = overlap(&corners, &around);
            for i in 1..piece.len().saturating_sub(1) {
                let t = [piece[0], piece[i], piece[i + 1]];
                let area = 0.5 * turn(t[0], t[1], t[2]);
                if area < SPECK * own.size * own.size {
                    continue;
                }
                // exact to the second degree, and no point on an edge, where two faces are equally near
                for c in 0..3 {
                    let w = |k: usize| if k == c { 2.0 / 3.0 } else { 1.0 / 6.0 };
                    let p = [0, 1].map(|d| (0..3).map(|k| w(k) * t[k][d]).sum::<f64>());
                    let Some((local, weights, unit)) = place(&corners, p) else {
                        continue;
                    };
                    out.push((
                        GaussPoint {
                            face: f.face,
                            local,
                            nodes: f.nodes.clone(),
                            weights,
                            share: area / 3.0 / unit,
                        },
                        area / 3.0,
                    ));
                }
            }
        }
    }
    out
}

/// The triplets of one pair, added up from time to time where the pair cuts its faces: a weighted gap takes in the nodes of all
/// faces round a node, on both sides, and each entry of the matrix then comes from many of them.
pub(super) struct Sum {
    on: bool,
    first: usize,
    next: usize,
}

/// As many triplets are written before the first sum.
const WRITTEN: usize = 1 << 20;

impl Sum {
    pub(super) fn begin(p: &PairData, written: usize) -> Sum {
        Sum {
            on: p.cover.is_some(),
            first: written,
            next: written + WRITTEN,
        }
    }

    /// After an entry of the pair.
    pub(super) fn step(&mut self, t: &mut Vec<(usize, usize, f64)>) {
        if self.on && t.len() > self.next {
            add_up(t, self.first);
            self.next = t.len() + (t.len() - self.first).max(WRITTEN);
        }
    }

    pub(super) fn end(self, t: &mut Vec<(usize, usize, f64)>) {
        if self.on {
            add_up(t, self.first);
        }
    }
}

/// Adds up the triplets from `first` on that have the same row and column.
fn add_up(t: &mut Vec<(usize, usize, f64)>, first: usize) {
    let tail = &t[first..];
    let size = tail.iter().map(|e| e.0.max(e.1) + 1).max().unwrap_or(0);
    let mut start = vec![0usize; size + 1];
    tail.iter().for_each(|e| start[e.0 + 1] += 1);
    (0..size).for_each(|r| start[r + 1] += start[r]);
    let mut sorted = vec![(0usize, 0.0); tail.len()];
    let mut at = start.clone();
    for &(r, c, v) in tail {
        sorted[at[r]] = (c, v);
        at[r] += 1;
    }
    t.truncate(first);
    let mut place = vec![usize::MAX; size];
    for r in 0..size {
        let begun = t.len();
        for &(c, v) in &sorted[start[r]..start[r + 1]] {
            if place[c] >= begun && place[c] < t.len() {
                t[place[c]].2 += v;
            } else {
                place[c] = t.len();
                t.push((r, c, v));
            }
        }
    }
}

/// The weights of node `a` of a face at the points `of` on it: `W_a dA`, with `W_a` the combination of the shape functions that
/// is orthogonal to those of the other nodes over the covered part, and `int W_a N_a dA = int N_a dA`. The sum of all `W_a` is 1 as
/// that of the `N_a`. The force of a node then goes to the node itself on the first side, and with the same faces on both
/// sides to the one opposite. Where the part is a mere line the shape functions serve themselves.
fn dual(of: &[(GaussPoint, f64)], a: usize) -> Vec<f64> {
    let k = of[0].0.nodes.len();
    let mut m = [[0.0; 5]; 4];
    let mut whole = [0.0; 4];
    for (p, area) in of {
        for i in 0..k {
            whole[i] += p.weights[i] * area;
            for j in 0..k {
                m[i][j] += p.weights[i] * p.weights[j] * area;
            }
        }
    }
    m[a][4] = whole[a];
    let plain = || of.iter().map(|(p, area)| p.weights[a] * area).collect();
    // elimination with the largest pivot, against what the row had at first
    let size: [f64; 4] = std::array::from_fn(|i| m[i][i]);
    let mut order: Vec<usize> = (0..k).collect();
    for c in 0..k {
        let at = |i: usize| m[order[i]][order[c]].abs();
        let Some(best) = (c..k).max_by(|&i, &j| (at(i) / size[order[i]]).total_cmp(&(at(j) / size[order[j]]))) else {
            return plain();
        };
        order.swap(c, best);
        let pivot = m[order[c]];
        let clear = pivot[order[c]].abs() > FLAT * size[order[c]];
        if !clear {
            return plain();
        }
        for &i in &order[c + 1..] {
            let f = m[i][order[c]] / pivot[order[c]];
            (0..5).for_each(|j| m[i][j] -= f * pivot[j]);
        }
    }
    let mut x = [0.0; 4];
    for c in (0..k).rev() {
        let row = m[order[c]];
        let known: f64 = order[c + 1..].iter().map(|&j| row[j] * x[j]).sum();
        x[order[c]] = (row[4] - known) / row[order[c]];
    }
    let weight = |(p, area): &(GaussPoint, f64)| area * (0..k).map(|j| x[j] * p.weights[j]).sum::<f64>();
    of.iter().map(weight).collect()
}

/// The rounding of a share.
const EVEN: f64 = 1e-9;

/// The pivot below which the covered part of a face counts as a line.
const FLAT: f64 = 1e-9;

/// The nodes whose share of a gap is nothing but rounding.
const NOTHING: f64 = 1e-13;

/// `kin` without the nodes that the weights of [`dual`] leave out.
pub(super) fn trimmed(mut kin: Kin) -> Kin {
    let size = |g: &[f64]| g.iter().fold(0.0, |m: f64, x| m.max(x.abs()));
    let least = NOTHING * size(&kin.grad);
    let kept: Vec<bool> = kin.grad.chunks_exact(3).map(|g| size(g) > least).collect();
    let mut stays = kept.iter();
    kin.nodes.retain(|_| *stays.next().unwrap_or(&true));
    let mut at = 0;
    kin.grad.retain(|_| {
        at += 1;
        kept[(at - 1) / 3]
    });
    kin
}

/// What a cut pair says of its nodes, beside the entries that it solves with.
#[derive(Debug, Clone)]
pub(super) struct Cover {
    /// The area of each node with all of its faces.
    pub(super) whole: Vec<f64>,
    /// The part of it that lies opposite.
    pub(super) part: Vec<f64>,
    /// The pressure that is told of a node, as a mean of those of the nodes; none for a node with nothing opposite.
    told: Lists,
    /// Whether the node lies on an edge that only one face has.
    pub(super) outline: Vec<bool>,
    /// The area of each point.
    pub(super) pieces: Vec<f64>,
    /// For a node that leans: the nodes whose pressures it takes, by their index, each with its share.
    leans: Lists,
}

/// A node of which less than this share lies opposite takes the pressure of its neighbours. The gap of such a sliver of its own
/// holds one point of an edge fast, and the pressure there then goes up without end as the sliver gets smaller.
const SLIVER: f64 = 0.4;

impl Cover {
    /// The number of nodes that lean on others.
    pub(super) fn leaning(&self) -> usize {
        self.leans.iter().filter(|on| !on.is_empty()).count()
    }

    /// The pressures of all nodes from those of the nodes that bear.
    pub(super) fn all(&self, bearing: &[f64]) -> Vec<f64> {
        let mean = |on: &Vec<(usize, f64)>| on.iter().map(|&(j, w)| w * bearing[j]).sum();
        let of = self.leans.iter().zip(bearing);
        of.map(|(on, p)| if on.is_empty() { *p } else { mean(on) }).collect()
    }

    /// The mean of the pressure over the covered part of each node. A single node scatters where flat faces lie on a round
    /// surface. A node inside takes nothing from those at the edge of the contact, where a pressure can have no largest value.
    pub(super) fn told(&self, bearing: &[f64]) -> Vec<f64> {
        let all = self.all(bearing);
        let mean = |on: &Vec<(usize, f64)>| on.iter().map(|&(j, w)| w * all[j]).sum();
        self.told.iter().map(mean).collect()
    }
}

/// Which of `nodes` lie on an edge that only one of `faces` has.
pub(super) fn outline(nodes: &[usize], faces: &[TargetFace], rings: &[usize]) -> Vec<bool> {
    let mut edges: BTreeMap<[usize; 2], usize> = BTreeMap::new();
    for f in faces {
        let k = f.shape.corners();
        for i in 0..k {
            let (a, b) = (entry(rings, f.nodes[i]), entry(rings, f.nodes[(i + 1) % k]));
            *edges.entry([a.min(b), a.max(b)]).or_insert(0) += 1;
        }
    }
    let mut out = vec![false; nodes.len()];
    for v in edges.iter().filter(|e| *e.1 == 1).flat_map(|e| e.0) {
        if let Ok(i) = nodes.binary_search(v) {
            out[i] = true;
        }
    }
    out
}

/// The areas and the coefficients of the weighted gaps that a pair solves with, from the points and their areas, and what
/// becomes of its nodes. A node that leans adds its weight to those of the nodes it leans on, so an even pressure and a common
/// motion stay exact. It has no coefficients then, nor has a node with nothing opposite, and the area of both is `whole`.
pub(super) fn entries(
    nodes: &[usize],
    whole: &[f64],
    outline: Vec<bool>,
    points: &[(GaussPoint, f64)],
    rings: &[usize],
) -> (Vec<f64>, Lists, Cover) {
    let n = nodes.len();
    let index = |&v: &usize| nodes.binary_search(&entry(rings, v)).expect("a node of the surface");
    let mut part = vec![0.0; n];
    let mut own: Lists = vec![Vec::new(); n];
    let mut shared: Vec<BTreeMap<usize, f64>> = vec![BTreeMap::new(); n];
    for (p, area) in points {
        for (v, w) in p.nodes.iter().zip(&p.weights) {
            let i = index(v);
            part[i] += w * area;
            for (other, o) in p.nodes.iter().zip(&p.weights).filter(|(other, _)| *other != v) {
                *shared[i].entry(index(other)).or_insert(0.0) += w * o * area;
            }
        }
    }
    let mut first = 0;
    for of_face in points.chunk_by(|a, b| a.0.face == b.0.face) {
        for (a, v) in of_face[0].0.nodes.iter().enumerate() {
            let weights = dual(of_face, a);
            own[index(v)].extend(weights.into_iter().enumerate().map(|(k, w)| (first + k, w)));
        }
        first += of_face.len();
    }
    // the best covered first: where a contact is nothing but slivers, some of them bear it
    let mut order: Vec<usize> = (0..n).filter(|&i| part[i] > 0.0).collect();
    order.sort_by(|&a, &b| (part[b] / whole[b]).total_cmp(&(part[a] / whole[a])));
    // 0: bears itself; 1: leans on nodes that do; 2: on nodes that lean, as at a corner where all neighbours are slivers
    let mut depth: Vec<Option<usize>> = vec![None; n];
    let mut leans: Lists = vec![Vec::new(); n];
    for &i in &order {
        let near = shared[i].keys().filter_map(|&j| depth[j]).min();
        depth[i] = match near {
            Some(d @ 0..=1) if part[i] < SLIVER * whole[i] => Some(d + 1),
            _ => Some(0),
        };
    }
    for d in 1..=2 {
        for &i in order.iter().filter(|&&i| depth[i] == Some(d)) {
            let next = shared[i].iter().filter(|e| depth[*e.0] == Some(d - 1));
            let sum: f64 = next.clone().map(|e| e.1).sum();
            let mut on: BTreeMap<usize, f64> = BTreeMap::new();
            for (&j, w) in next {
                let itself = [(j, 1.0)];
                for &(b, share) in if d == 1 { &itself[..] } else { &leans[j][..] } {
                    *on.entry(b).or_insert(0.0) += share * w / sum;
                }
            }
            leans[i] = on.into_iter().collect();
        }
    }
    let mut sums: Vec<BTreeMap<usize, f64>> = vec![BTreeMap::new(); n];
    for i in 0..n {
        let itself = [(i, 1.0)];
        let on: &[(usize, f64)] = if leans[i].is_empty() { &itself } else { &leans[i] };
        for &(j, share) in on {
            for &(g, w) in &own[i] {
                *sums[j].entry(g).or_insert(0.0) += share * w;
            }
        }
    }
    let mut areas = whole.to_vec();
    let mut lists = Vec::with_capacity(n);
    for (sum, a) in sums.into_iter().zip(&mut areas) {
        if !sum.is_empty() {
            *a = sum.values().sum();
        }
        lists.push(sum.into_iter().map(|(g, w)| (g, w / *a)).collect());
    }
    let edge: Vec<bool> = (0..n)
        .map(|i| outline[i] || part[i] < (1.0 - EVEN) * whole[i])
        .collect();
    let mut told: Vec<BTreeMap<usize, f64>> = vec![BTreeMap::new(); n];
    for (p, area) in points {
        let at: Vec<(usize, f64)> = p.nodes.iter().map(index).zip(p.weights.iter().copied()).collect();
        for &(i, w) in &at {
            let from = at.iter().filter(|(j, _)| edge[i] || !edge[*j]);
            let sum: f64 = from.clone().map(|e| e.1).sum();
            for &(j, o) in from {
                *told[i].entry(j).or_insert(0.0) += w * area * o / (sum * part[i]);
            }
        }
    }
    let cover = Cover {
        whole: whole.to_vec(),
        part,
        told: told.into_iter().map(|on| on.into_iter().collect()).collect(),
        outline,
        pieces: points.iter().map(|q| q.1).collect(),
        leans,
    };
    (areas, lists, cover)
}
