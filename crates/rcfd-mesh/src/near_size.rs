//! The cell size of a mesh as a bound for another one (F-1749, ADR 1805 D1): at a place, the circumradius of the cell whose
//! centre is nearest, at most its longest edge over the square root of 2.

use crate::mesh::Mesh;
use crate::tetmesh::circumsphere;
use rcfd_core::vec3::{norm, sub, Vec3};
use std::collections::BTreeSet;

/// Sizes at the centres of the cells of a mesh, in a regular grid of boxes.
#[derive(Debug, Clone, PartialEq)]
pub struct NearSize {
    lo: Vec3,
    /// Side of a box.
    side: f64,
    n: [usize; 3],
    /// The first of `cells` of each box, and one more.
    start: Vec<usize>,
    /// Centre and size of each cell, box by box.
    cells: Vec<(Vec3, f64)>,
    least: f64,
}

impl NearSize {
    /// The sizes of `mesh`, which has cells.
    pub fn of(mesh: &Mesh) -> NearSize {
        let radius = |c: usize| {
            let (mut most, mut points) = (0.0f64, BTreeSet::<usize>::new());
            for &f in mesh.cell_faces(c) {
                let l = mesh.face_points(f);
                points.extend(l);
                for (i, &a) in l.iter().enumerate() {
                    let b = l[(i + 1) % l.len()];
                    most = most.max(norm(sub(mesh.points()[b], mesh.points()[a])));
                }
            }
            // a flat cell has a large sphere
            let most = most * std::f64::consts::FRAC_1_SQRT_2;
            let points: Vec<Vec3> = points.into_iter().map(|p| mesh.points()[p]).collect();
            match points[..] {
                [a, b, c, d] => circumsphere([a, b, c, d]).1.min(most),
                _ => most,
            }
        };
        NearSize::new(
            (0..mesh.n_cells())
                .map(|c| (mesh.cell_centres()[c], radius(c)))
                .collect(),
        )
    }

    fn new(mut cells: Vec<(Vec3, f64)>) -> NearSize {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        let mut least = f64::INFINITY;
        for (p, h) in &cells {
            least = least.min(*h);
            for d in 0..3 {
                lo[d] = lo[d].min(p[d]);
                hi[d] = hi[d].max(p[d]);
            }
        }
        // about two cells in a box where they are evenly spread
        let wide = (0..3).fold(0.0f64, |m, d| m.max(hi[d] - lo[d])).max(f64::MIN_POSITIVE);
        let per = (cells.len() as f64 / 2.0).cbrt().ceil().clamp(1.0, 256.0);
        let side = wide / per;
        let n = [0, 1, 2].map(|d| ((hi[d] - lo[d]) / side) as usize + 1);
        let mut s = NearSize {
            lo,
            side,
            n,
            start: vec![0; n[0] * n[1] * n[2] + 1],
            cells: Vec::new(),
            least,
        };
        cells.sort_by_cached_key(|(p, _)| s.number(s.of_place(*p)));
        for (p, _) in &cells {
            let b = s.number(s.of_place(*p));
            s.start[b + 1] += 1;
        }
        for i in 1..s.start.len() {
            s.start[i] += s.start[i - 1];
        }
        s.cells = cells;
        s
    }

    /// The box of a place, or the nearest one.
    fn of_place(&self, p: Vec3) -> [usize; 3] {
        [0, 1, 2].map(|d| (((p[d] - self.lo[d]) / self.side).max(0.0) as usize).min(self.n[d] - 1))
    }

    fn number(&self, b: [usize; 3]) -> usize {
        (b[2] * self.n[1] + b[1]) * self.n[0] + b[0]
    }

    /// The smallest size there is.
    pub fn least(&self) -> f64 {
        self.least
    }

    /// The size at `p`.
    pub fn at(&self, p: Vec3) -> f64 {
        let b = self.of_place(p);
        let mut best = (f64::INFINITY, self.least);
        for ring in 0..self.n[0].max(self.n[1]).max(self.n[2]) {
            // what lies further out than the rings seen is at least so far from the box of `p`, and `p` is in it or beyond it
            if ring >= 2 && best.0 <= (ring - 1) as f64 * self.side {
                break;
            }
            let range = |d: usize| b[d].saturating_sub(ring)..=(b[d] + ring).min(self.n[d] - 1);
            for k in range(2) {
                for j in range(1) {
                    for i in range(0) {
                        let q = [i, j, k];
                        if (0..3).all(|d| q[d].abs_diff(b[d]) < ring) {
                            continue;
                        }
                        let m = self.number(q);
                        for (c, h) in &self.cells[self.start[m]..self.start[m + 1]] {
                            let d = norm(sub(*c, p));
                            if d < best.0 {
                                best = (d, *h);
                            }
                        }
                    }
                }
            }
        }
        best.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_centre_is_found_as_by_trying_all() {
        // places and cells of a small generator, the cells dense in one corner
        let mut x = 1u64;
        let mut next = || {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (x >> 40) as f64 / (1u64 << 24) as f64
        };
        let mut cells = Vec::new();
        for i in 0..600 {
            let f = if i % 3 == 0 { 1.0 } else { 0.1 };
            cells.push(([f * next(), 2.0 * f * next(), 0.3 * f * next()], 1.0 + i as f64));
        }
        let s = NearSize::new(cells.clone());
        for _ in 0..500 {
            let p = [1.6 * next() - 0.3, 2.6 * next() - 0.3, 0.9 * next() - 0.3];
            let all = cells
                .iter()
                .min_by(|a, b| norm(sub(a.0, p)).total_cmp(&norm(sub(b.0, p))));
            assert_eq!(s.at(p), all.unwrap().1, "{p:?}");
        }
    }
}
