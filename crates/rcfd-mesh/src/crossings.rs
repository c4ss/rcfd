//! Where a triangle surface crosses itself (F-1676, ADR 1760 D1).

use crate::box_tree::BoxTree;
use crate::predicates::orient3d;
use crate::surface::TriSurface;
use rcfd_core::vec3::{cross, sub, Vec3};

/// The edge `p q` meets the triangle `t`, its border included, and does not lie in its plane.
fn edge_meets(p: Vec3, q: Vec3, t: &[Vec3; 3]) -> bool {
    let (s, e) = (orient3d(t[0], t[1], t[2], p), orient3d(t[0], t[1], t[2], q));
    if s * e > 0 || (s == 0 && e == 0) {
        return false;
    }
    let side = [0, 1, 2].map(|k| orient3d(p, q, t[k], t[(k + 1) % 3]));
    side.iter().all(|&x| x >= 0) || side.iter().all(|&x| x <= 0)
}

/// Side of `c` beside the line from `a` to `b`, looking along the axis `k`.
fn side(a: Vec3, b: Vec3, c: Vec3, k: usize) -> i32 {
    let flat = |mut p: Vec3, h: f64| {
        p[k] = h;
        p
    };
    orient3d(flat(a, 0.0), flat(b, 0.0), flat(c, 0.0), flat(c, 1.0))
}

/// Two triangles in one plane overlap: an edge of one crosses an edge of the other, or both lie on one side of a common edge.
fn overlap_in_plane(s: &TriSurface, i: usize, j: usize) -> bool {
    let (ti, tj, p) = (s.tris[i], s.tris[j], s.tri_points(i));
    if s.tri_points(j).iter().any(|&q| orient3d(p[0], p[1], p[2], q) != 0) {
        return false;
    }
    let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
    let axis = (1..3).fold(0, |m, k| if n[k].abs() > n[m].abs() { k } else { m });
    let at = |v: usize| s.points[v];
    for a in 0..3 {
        let (e, f, g) = (ti[a], ti[(a + 1) % 3], ti[(a + 2) % 3]);
        for b in 0..3 {
            let (u, v, w) = (tj[b], tj[(b + 1) % 3], tj[(b + 2) % 3]);
            let on = |x: usize| side(at(e), at(f), at(x), axis);
            if (e == u && f == v) || (e == v && f == u) {
                if on(g) * on(w) > 0 {
                    return true;
                }
            } else if e != u && e != v && f != u && f != v {
                let other = |x: usize| side(at(u), at(v), at(x), axis);
                if on(u) * on(v) < 0 && other(e) * other(f) < 0 {
                    return true;
                }
            }
        }
    }
    false
}

/// The pairs of triangles that meet away from their common points, `(lower, higher)` and in order. The signs are exact.
pub fn crossings(s: &TriSurface) -> Vec<(usize, usize)> {
    let bounds = |i: usize| crate::surface_volume::extent(&s.tri_points(i));
    let tree = BoxTree::new((0..s.n_tris()).collect(), bounds);
    let mut out = Vec::new();
    for i in 0..s.n_tris() {
        let (lo, hi) = bounds(i);
        tree.each_in(lo, hi, |j| {
            if j <= i {
                return;
            }
            let through = |a: usize, b: usize| {
                let (t, p, o, q) = (s.tris[a], s.tri_points(a), s.tris[b], s.tri_points(b));
                (0..3).any(|k| {
                    let l = (k + 1) % 3;
                    !o.contains(&t[k]) && !o.contains(&t[l]) && edge_meets(p[k], p[l], &q)
                })
            };
            if through(i, j) || through(j, i) || overlap_in_plane(s, i, j) {
                out.push((i, j));
            }
        });
    }
    out.sort_unstable();
    out
}
