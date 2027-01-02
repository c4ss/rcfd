//! Recovery of the surface triangle by triangle (`TetOptions::by_triangle`, ADR 1851).
//!
//! Halving every missing edge runs away at needle triangles: the new point of one side takes the next side away, and the
//! line from it to the opposite corner, which a Delaunay mesh need not have, is then asked for as well. Here each triangle
//! of the given surface keeps its own division, which is Delaunay in its plane; a side is cut instead of an inner edge whose
//! middle would take that side away; and a side is cut at a power of two from a corner of the surface.

use super::{midpoint, Ctx, SubSurf};
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, Vec3};
use std::collections::HashSet;

/// Where to cut the edge from `a` to `b`, of which the corners of the given surface are marked: at a distance from the corner
/// that is a power of two. Edges that meet in a corner are then cut at the same distance from it and do not take each other
/// away, however small their angle (the concentric shells of Ruppert 1995 and Shewchuk 2002).
fn shell_point(a: Vec3, b: Vec3, corner_a: bool, corner_b: bool) -> Vec3 {
    if !corner_a && !corner_b {
        return midpoint(a, b);
    }
    let (o, e) = if corner_a { (a, b) } else { (b, a) };
    let l = norm(sub(e, o));
    // the power of two between a third and two thirds of the length: 2 l / 3 without its fraction bits, equal on every system
    let r = f64::from_bits((l / 1.5).to_bits() & (0x7ff << 52));
    add(o, scale(sub(e, o), r / l))
}

fn sides(t: [usize; 3]) -> impl Iterator<Item = (usize, usize)> {
    (0..3).map(move |k| (t[k], t[(k + 1) % 3]))
}

impl SubSurf {
    /// The two parts at an edge inside a triangle of the given surface.
    fn within(&self, a: usize, b: usize) -> Option<(usize, usize)> {
        match self.edges.get(&(a.min(b), a.max(b))).map(Vec::as_slice) {
            Some(&[i, j]) if self.of[i] == self.of[j] => Some((i, j)),
            _ => None,
        }
    }

    /// The edges on the sides of the given triangle that part `id` belongs to.
    fn sides_around(&self, id: usize) -> Vec<(usize, usize)> {
        let (mut seen, mut todo, mut out) = (HashSet::from([id]), vec![id], Vec::new());
        while let Some(i) = todo.pop() {
            for (a, b) in sides(self.tris[i]) {
                match self.within(a, b) {
                    Some((x, y)) => todo.extend([x, y].into_iter().filter(|&x| seen.insert(x))),
                    None => out.push((a, b)),
                }
            }
        }
        out
    }

    /// Swaps edges inside given triangles, from those of the parts from `first` on, until they are Delaunay in their plane.
    pub(super) fn relax(&mut self, pts: &[Vec3], first: usize) {
        let mut todo: Vec<(usize, usize)> = self.tris[first..].iter().flat_map(|&t| sides(t)).collect();
        while let Some((a, b)) = todo.pop() {
            let Some((i, j)) = self.within(a, b) else {
                continue;
            };
            let far = |t: [usize; 3]| (0..3).find(|&k| t[k] != a && t[k] != b);
            let (ti, tj) = (self.tris[i], self.tris[j]);
            let (Some(k), Some(l)) = (far(ti), far(tj)) else {
                continue;
            };
            let (c, u, v, d) = (ti[k], ti[(k + 1) % 3], ti[(k + 2) % 3], tj[l]);
            if c == d || self.edges.contains_key(&(c.min(d), c.max(d))) {
                continue;
            }
            let p = |x: usize| pts[x];
            let normal = |t: [usize; 3]| cross(sub(p(t[1]), p(t[0])), sub(p(t[2]), p(t[0])));
            let n = add(normal(ti), normal(tj));
            let angle = |x: usize| {
                let (e, f) = (sub(p(u), p(x)), sub(p(v), p(x)));
                (dot(e, f), norm(cross(e, f)))
            };
            // not Delaunay: the angles at c and d add up to more than 180 degrees
            let ((c1, s1), (c2, s2)) = (angle(c), angle(d));
            let new = [[c, u, d], [c, d, v]];
            let delaunay = s1 * c2 + c1 * s2 >= -1e-12 * c1.hypot(s1) * c2.hypot(s2);
            if delaunay || new.iter().any(|&t| dot(n, normal(t)) <= 0.0) {
                continue;
            }
            let (tag, of) = (self.tags[i], self.of[i]);
            self.remove(i);
            self.remove(j);
            for t in new {
                self.add(t, tag, of);
                todo.extend(sides(t));
            }
        }
    }
}

impl Ctx {
    /// The edge to cut so that the edge from `a` to `b` comes back, and where.
    pub(super) fn cut(&self, a: usize, b: usize) -> (usize, usize, Vec3) {
        let p = |v: usize| self.d.pts[v];
        let (mut a, mut b) = (a, b);
        if let Some((i, _)) = self.s.within(a, b) {
            let m = midpoint(p(a), p(b));
            // below a half: inside the smallest ball round the side
            let near = |(u, v): (usize, usize)| norm(sub(m, midpoint(p(u), p(v)))) / norm(sub(p(u), p(v)));
            let taken = self.s.sides_around(i).into_iter().map(|e| (near(e), e));
            match taken.filter(|x| x.0 < 0.5).min_by(|x, y| x.0.total_cmp(&y.0)) {
                Some((_, e)) => (a, b) = e,
                None => return (a, b, m),
            }
        }
        let corner = |v: usize| v < self.corners;
        (a, b, shell_point(p(a), p(b), corner(a), corner(b)))
    }
}
