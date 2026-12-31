//! A named surface moves and the points around it follow (F-1662, ADR 1744; the common part of F-1573).
//!
//! It knows points, edges and triangles, and no cells, so that any mesh can use it:
//! * [`Hold`]: what a point may do that lies on faces which stay;
//! * [`follow`]: the points inside take a smooth share of a given move (D7);
//! * [`Patch`]: the moved surface, with its normals, a smooth step along them (D3), its smallest radius and the thickness
//!   of the wall behind it (D6).
//!
//! Everything runs on one thread in the order of the points, so the bits do not depend on the machine's threads.

use crate::box_tree::BoxTree;
use crate::shape_report::{ray_triangle, OPPOSITE_DEG};
use rcfd_core::vec3::{add, axpy, cross, dot, norm, scale, sub, unit, Vec3};
use rcfd_core::{Error, Result};
use std::collections::BTreeSet;

/// Two directions are the same within this sine.
const SAME: f64 = 1e-6;
/// The most turns of the search for the points at a bound.
const SEARCHES: usize = 50;
/// The relative residual of the solves.
const TOLERANCE: f64 = 1e-12;

/// What a point may do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hold {
    /// Move anywhere.
    Free,
    /// Move across this direction, of length 1: it lies on a flat face.
    Plane(Vec3),
    /// Move along this direction, of length 1: it lies on two flat faces.
    Line(Vec3),
    /// Stay.
    Fixed,
}

impl Hold {
    /// The hold of a point on faces with these normals, of any length: free without one, in the plane of equal ones, along
    /// the line of two, else fixed. A curved face has different normals at a point and holds it accordingly.
    pub fn of(normals: &[Vec3]) -> Hold {
        let mut hold = Hold::Free;
        for &n in normals.iter().filter(|n| norm(**n) > 0.0) {
            let n = unit(n);
            hold = match hold {
                Hold::Free => Hold::Plane(n),
                Hold::Plane(m) if norm(cross(m, n)) <= SAME => hold,
                Hold::Plane(m) => Hold::Line(unit(cross(m, n))),
                Hold::Line(l) if dot(l, n).abs() <= SAME => hold,
                Hold::Line(_) | Hold::Fixed => Hold::Fixed,
            };
        }
        hold
    }

    /// The part of a move that the hold lets through.
    pub fn through(self, v: Vec3) -> Vec3 {
        match self {
            Hold::Free => v,
            Hold::Plane(n) => sub(v, scale(n, dot(n, v))),
            Hold::Line(l) => scale(l, dot(l, v)),
            Hold::Fixed => [0.0; 3],
        }
    }
}

/// Conjugate gradients from zero with a positive diagonal; `apply` is symmetric. The unknowns are vectors of one kind.
fn solve(diagonal: &[f64], mut b: Vec<Vec3>, mut apply: impl FnMut(&[Vec3], &mut [Vec3])) -> Result<Vec<Vec3>> {
    let n = b.len();
    let sum = |a: &[Vec3], b: &[Vec3]| a.iter().zip(b).map(|(a, b)| dot(*a, *b)).sum::<f64>();
    let precondition = |r: &[Vec3]| -> Vec<Vec3> {
        let one = |(r, d): (&Vec3, &f64)| if *d > 0.0 { scale(*r, 1.0 / d) } else { [0.0; 3] };
        r.iter().zip(diagonal).map(one).collect()
    };
    let mut x = vec![[0.0; 3]; n];
    let size = sum(&b, &b).sqrt();
    if size == 0.0 {
        return Ok(x);
    }
    let r = &mut b;
    let mut z = precondition(r);
    let mut p = z.clone();
    let mut rz = sum(r, &z);
    let mut q = vec![[0.0; 3]; n];
    for _ in 0..20 * n + 100 {
        apply(&p, &mut q);
        let step = rz / sum(&p, &q);
        for i in 0..n {
            axpy(&mut x[i], step, p[i]);
            axpy(&mut r[i], -step, q[i]);
        }
        let left = sum(r, r).sqrt();
        if left <= TOLERANCE * size {
            return Ok(x);
        }
        if !left.is_finite() {
            break;
        }
        z = precondition(r);
        let next = sum(r, &z);
        let beta = next / rz;
        rz = next;
        p.iter_mut().zip(&z).for_each(|(p, z)| *p = add(*z, scale(*p, beta)));
    }
    Err(Error::Mesh(
        "the move of the points around a surface was not found".into(),
    ))
}

/// The move of every point: `given` for the listed ones, zero for the fixed ones, and between them the smooth one that
/// solves a Laplace equation on `edges` with weights of 1 over the squared length, across or along what holds a point.
pub fn follow(points: &[Vec3], edges: &[[usize; 2]], hold: &[Hold], given: &[(usize, Vec3)]) -> Result<Vec<Vec3>> {
    follow_with(points, edges, hold, given, |_| 1.0)
}

/// [`follow`] with the weight of every edge times `stiff` of its number (F-1573, ADR 1757 D7).
pub fn follow_with(
    points: &[Vec3],
    edges: &[[usize; 2]],
    hold: &[Hold],
    given: &[(usize, Vec3)],
    stiff: impl Fn(usize) -> f64,
) -> Result<Vec<Vec3>> {
    let n = points.len();
    let mut out = vec![[0.0; 3]; n];
    let mut open: Vec<bool> = hold.iter().map(|h| *h != Hold::Fixed).collect();
    for &(i, v) in given {
        out[i] = v;
        open[i] = false;
    }
    let mut diagonal = vec![0.0; n];
    let mut b = vec![[0.0; 3]; n];
    let mut inner = Vec::new();
    for (e, &[i, j]) in edges.iter().enumerate() {
        let d = sub(points[i], points[j]);
        let w = stiff(e) / dot(d, d);
        if !w.is_finite() {
            return Err(Error::Mesh(format!("points {i} and {j} are at one place")));
        }
        for (a, c) in [(i, j), (j, i)] {
            if open[a] {
                diagonal[a] += w;
                if !open[c] {
                    axpy(&mut b[a], w, out[c]);
                }
            }
        }
        if open[i] && open[j] {
            inner.push((i, j, w));
        }
    }
    for i in 0..n {
        b[i] = hold[i].through(b[i]);
    }
    let x = solve(&diagonal, b, |p, q| {
        for i in 0..n {
            q[i] = scale(p[i], diagonal[i]);
        }
        for &(i, j, w) in &inner {
            axpy(&mut q[i], -w, p[j]);
            axpy(&mut q[j], -w, p[i]);
        }
        for i in 0..n {
            q[i] = hold[i].through(q[i]);
        }
    })?;
    for i in (0..n).filter(|&i| open[i]) {
        out[i] = hold[i].through(x[i]);
    }
    Ok(out)
}

/// A surface of triangles between points of a mesh; the triangles are counter-clockwise seen from outside.
#[derive(Debug, Clone, PartialEq)]
pub struct Patch {
    tris: Vec<[usize; 3]>,
    /// The points, ascending.
    nodes: Vec<usize>,
    /// The points within two edges of each point, by the place in `nodes`.
    rings: Vec<Vec<usize>>,
}

/// The place on a surface where something is least.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Least {
    /// The value.
    pub value: f64,
    /// The point.
    pub node: usize,
}

impl Patch {
    /// The surface of `tris`.
    pub fn new(tris: Vec<[usize; 3]>) -> Patch {
        let nodes: Vec<usize> = tris
            .iter()
            .flatten()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let at = |n: usize| nodes.binary_search(&n).unwrap_or(0);
        let mut near = vec![BTreeSet::new(); nodes.len()];
        for t in &tris {
            for k in 0..3 {
                near[at(t[k])].extend([t[(k + 1) % 3], t[(k + 2) % 3]]);
            }
        }
        let ring = |i: usize| {
            let mut all: BTreeSet<usize> = near[i].iter().flat_map(|&n| &near[at(n)]).copied().collect();
            all.extend(&near[i]);
            all.remove(&nodes[i]);
            all.into_iter().collect()
        };
        let rings = (0..nodes.len()).map(ring).collect();
        Patch { tris, nodes, rings }
    }

    /// The points, ascending. Values of the other functions are in this order.
    pub fn nodes(&self) -> &[usize] {
        &self.nodes
    }

    /// The triangles.
    pub fn tris(&self) -> &[[usize; 3]] {
        &self.tris
    }

    fn at(&self, node: usize) -> usize {
        self.nodes.binary_search(&node).expect("a point of the patch")
    }

    /// The outward normal at each point, of length 1: the mean of its triangles by their area.
    pub fn normals(&self, points: &[Vec3]) -> Vec<Vec3> {
        let mut out = vec![[0.0; 3]; self.nodes.len()];
        for t in &self.tris {
            let a = area_vector(points, t);
            t.iter().for_each(|&n| axpy(&mut out[self.at(n)], 1.0, a));
        }
        out.into_iter().map(unit).collect()
    }

    /// The area that belongs to each point.
    pub fn areas(&self, points: &[Vec3]) -> Vec<f64> {
        let mut out = vec![0.0; self.nodes.len()];
        for t in &self.tris {
            let a = norm(area_vector(points, t)) / 3.0;
            t.iter().for_each(|&n| out[self.at(n)] += a);
        }
        out
    }

    /// The mean length of the edges.
    pub fn mean_edge(&self, points: &[Vec3]) -> f64 {
        let edges: BTreeSet<[usize; 2]> = (self.tris.iter())
            .flat_map(|t| (0..3).map(|k| [t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])]))
            .collect();
        let sum: f64 = edges.iter().map(|&[a, b]| norm(sub(points[a], points[b]))).sum();
        sum / edges.len() as f64
    }

    /// The step `d` with `(1 - r^2 L) d = source` on the surface, `L` its Laplacian, each `d` within its `bounds`: at a bound
    /// the surface lies against it as a membrane lies on an obstacle, without a kink. Bounds `[0, 0]` hold a point.
    pub fn smooth(&self, points: &[Vec3], r: f64, source: &[f64], bounds: &[[f64; 2]]) -> Result<Vec<f64>> {
        let areas = self.areas(points);
        let mut diagonal = areas.clone();
        let mut links = Vec::new();
        for t in &self.tris {
            let double = norm(area_vector(points, t)) * 2.0;
            if double <= 0.0 {
                return Err(Error::Mesh(format!(
                    "a triangle of the surface at point {} has no area",
                    t[0]
                )));
            }
            for k in 0..3 {
                let (o, a, b) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
                let cot = dot(sub(points[a], points[o]), sub(points[b], points[o])) / double;
                let w = 0.5 * cot * r * r;
                let (a, b) = (self.at(a), self.at(b));
                diagonal[a] += w;
                diagonal[b] += w;
                links.push((a, b, w));
            }
        }
        let n = self.nodes.len();
        let apply = |p: &[Vec3], q: &mut [Vec3]| {
            for i in 0..n {
                q[i] = scale(p[i], diagonal[i]);
            }
            for &(a, b, w) in &links {
                axpy(&mut q[a], -w, p[b]);
                axpy(&mut q[b], -w, p[a]);
            }
        };
        // the points at a bound, and which: found by turns, each solve with them held there
        let mut at: Vec<Option<usize>> = bounds.iter().map(|b| (b[0] == b[1]).then_some(0)).collect();
        let mut d = vec![0.0; n];
        for _ in 0..SEARCHES {
            let on: Vec<Vec3> = (0..n)
                .map(|i| [at[i].map_or(0.0, |k| bounds[i][k]), 0.0, 0.0])
                .collect();
            let mut b = vec![[0.0; 3]; n];
            apply(&on, &mut b);
            for i in 0..n {
                b[i] = match at[i] {
                    Some(_) => [0.0; 3],
                    None => [areas[i] * source[i] - b[i][0], 0.0, 0.0],
                };
            }
            let x = solve(&diagonal, b, |p, q| {
                apply(p, q);
                (0..n).filter(|&i| at[i].is_some()).for_each(|i| q[i] = [0.0; 3]);
            })?;
            let all: Vec<Vec3> = x.iter().zip(&on).map(|(x, o)| add(*x, *o)).collect();
            d = all.iter().map(|x| x[0]).collect();
            let mut q = vec![[0.0; 3]; n];
            apply(&all, &mut q);
            let next: Vec<Option<usize>> = (0..n)
                .map(|i| match at[i] {
                    _ if bounds[i][0] == bounds[i][1] => Some(0),
                    // it stays where it is pushed against the bound
                    Some(k) => {
                        let push = areas[i] * source[i] - q[i][0];
                        (if k == 1 { push >= 0.0 } else { push <= 0.0 }).then_some(k)
                    }
                    None if d[i] < bounds[i][0] => Some(0),
                    None if d[i] > bounds[i][1] => Some(1),
                    None => None,
                })
                .collect();
            if next == at {
                break;
            }
            at = next;
        }
        // should the search go round in circles, the bounds hold all the same
        Ok(d.iter().zip(bounds).map(|(d, b)| d.clamp(b[0], b[1])).collect())
    }

    /// The smallest radius of curvature at each point, hollow or bulging, of a quadric through it that fits its two rings;
    /// infinite where the surface is flat, `None` where the rings do not tell.
    pub fn radii(&self, points: &[Vec3]) -> Vec<Option<f64>> {
        let normals = self.normals(points);
        (0..self.nodes.len())
            .map(|i| {
                let x = points[self.nodes[i]];
                let around: Vec<Vec3> = self.rings[i].iter().map(|&n| sub(points[n], x)).collect();
                curvature(&around, normals[i]).map(|k| 1.0 / k)
            })
            .collect()
    }

    /// The distance of each point from the plane of the wall of `skin` that it faces against its normal, `None` without one.
    /// `skin` is the whole outside of the part.
    pub fn walls(&self, points: &[Vec3], skin: &[[usize; 3]]) -> Vec<Option<f64>> {
        let corners = |i: usize| skin[i].map(|n| points[n]);
        let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in skin.iter().flatten().map(|&n| points[n]) {
            low = std::array::from_fn(|k| low[k].min(p[k]));
            high = std::array::from_fn(|k| high[k].max(p[k]));
        }
        let least = 1e-9 * norm(sub(high, low));
        let tree = BoxTree::new((0..skin.len()).collect(), |i| {
            let t = corners(i);
            let end = |f: fn(f64, f64) -> f64, by: f64| std::array::from_fn(|k| f(f(t[0][k], t[1][k]), t[2][k]) + by);
            (end(f64::min, -least), end(f64::max, least))
        });
        let facing = OPPOSITE_DEG.to_radians().cos();
        let of = |(&node, normal): (&usize, Vec3)| {
            let way = scale(normal, -1.0);
            let hit = |i: usize| {
                let own = skin[i].contains(&node);
                (!own)
                    .then(|| ray_triangle(points[node], way, corners(i), least))
                    .flatten()
            };
            let (t, i) = tree.first_hit(points[node], way, hit)?;
            // square to the wall: along a slanted normal the way is longer than the part is thick
            let c = dot(unit(area_vector(points, &skin[i])), way);
            (c >= facing).then_some(t * c)
        };
        self.nodes.iter().zip(self.normals(points)).map(of).collect()
    }

    /// The least of `values` and its point, `None` without one.
    pub fn least(&self, values: &[Option<f64>]) -> Option<Least> {
        let mut out: Option<Least> = None;
        for (&node, v) in self.nodes.iter().zip(values) {
            if let Some(value) = v.filter(|v| out.map_or(true, |o| *v < o.value)) {
                out = Some(Least { value, node });
            }
        }
        out
    }
}

/// The area vector of a triangle.
fn area_vector(points: &[Vec3], t: &[usize; 3]) -> Vec3 {
    let [a, b, c] = t.map(|n| points[n]);
    scale(cross(sub(b, a), sub(c, a)), 0.5)
}

/// The larger principal curvature, without its sign, at the origin of `w = p u + q v + (a u^2 + 2 b u v + c v^2) / 2` fitted
/// to `around` with weights of 1 over the squared distance, `w` along `normal`.
fn curvature(around: &[Vec3], normal: Vec3) -> Option<f64> {
    let far = around.iter().map(|&d| norm(d)).fold(0.0, f64::max);
    // the axis that lies least along the normal gives the frame
    let k = (0..3).fold(0, |m, k| if normal[k].abs() < normal[m].abs() { k } else { m });
    let mut axis = [0.0; 3];
    axis[k] = 1.0;
    let e1 = unit(cross(normal, axis));
    let e2 = cross(normal, e1);
    let mut m = [[0.0; 6]; 5];
    for &d in around {
        let d = scale(d, 1.0 / far);
        let (u, v, w) = (dot(d, e1), dot(d, e2), dot(d, normal));
        let row = [u, v, 0.5 * u * u, u * v, 0.5 * v * v, w];
        let weight = 1.0 / dot(d, d);
        for i in 0..5 {
            for j in 0..6 {
                m[i][j] += weight * row[i] * row[j];
            }
        }
    }
    let [p, q, a, b, c] = eliminate(m)?;
    let (e, f, g) = (1.0 + p * p, p * q, 1.0 + q * q);
    let root = (1.0 + p * p + q * q).sqrt();
    let det = e * g - f * f;
    let mean = (e * c - 2.0 * f * b + g * a) / (2.0 * det * root);
    let gauss = (a * c - b * b) / (det * root * root);
    let between = (mean * mean - gauss).max(0.0).sqrt();
    let k = mean.abs() + between;
    k.is_finite().then_some(k / far)
}

/// The solution of five equations, the right side in the last column; `None` where they do not determine it.
fn eliminate(mut m: [[f64; 6]; 5]) -> Option<[f64; 5]> {
    let size = m.iter().enumerate().fold(0.0f64, |s, (i, r)| s.max(r[i].abs()));
    for k in 0..5 {
        let best = (k..5).fold(k, |b, i| if m[i][k].abs() > m[b][k].abs() { i } else { b });
        m.swap(k, best);
        if m[k][k].abs() <= 1e-10 * size {
            return None;
        }
        let pivot = m[k];
        for row in m.iter_mut().skip(k + 1) {
            let f = row[k] / pivot[k];
            (k..6).for_each(|j| row[j] -= f * pivot[j]);
        }
    }
    let mut x = [0.0; 5];
    for k in (0..5).rev() {
        let sum: f64 = (k + 1..5).map(|j| m[k][j] * x[j]).sum();
        x[k] = (m[k][5] - sum) / m[k][k];
    }
    Some(x)
}
