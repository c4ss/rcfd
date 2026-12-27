//! Common volumes of the cells of two meshes of the same space (F-1509, ADR 1673).
//!
//! A convex cell with flat faces is taken as it is; any other cell is divided into tetrahedra about its centre and the
//! centres of its faces, which its neighbours do in the same way. The pieces of the two meshes are clipped against each
//! other ([`crate::remesh`]). [`Overlap::carry`] moves cell densities to the new mesh and keeps their totals to rounding.
//!
//! shortcut: one thread; the pieces of both meshes are held in memory while the volumes are computed.

use crate::mesh::Mesh;
use crate::remesh::clip;
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, Vec3};
use rcfd_core::{cancel, Error, Result};

/// Distance from a face plane, over the diagonal of the cell, up to which a face is flat and a cell convex.
const FLAT: f64 = 1e-13;
/// Volume of a common part, over the smaller cell, below which it is rounding and is left out.
const SLIVER: f64 = 1e-15;

/// The part that a new cell shares with one old cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    /// Old cell.
    pub old: usize,
    /// Common volume.
    pub volume: f64,
    /// Centre of the common volume.
    pub centre: Vec3,
}

/// The common volumes of an old and a new mesh.
#[derive(Debug, Clone)]
pub struct Overlap {
    /// Of every new cell, its parts by rising number of the old cell.
    pub parts: Vec<Vec<Part>>,
    /// Of every old cell, the volume that new cells cover.
    pub covered: Vec<f64>,
    /// Of every old cell, the centre of that volume (its cell centre if nothing is covered).
    pub centre: Vec<Vec3>,
    /// Old volume that no new cell covers.
    pub missing: f64,
    /// New volume that no old cell fills.
    pub extra: f64,
    /// Volume of the old mesh.
    pub total: f64,
}

/// A convex polyhedron with its face planes and box.
struct Piece {
    cell: usize,
    faces: Vec<Vec<Vec3>>,
    planes: Vec<(Vec3, f64)>,
    lo: Vec3,
    hi: Vec3,
}

impl Piece {
    fn new(cell: usize, faces: Vec<Vec<Vec3>>, planes: Vec<(Vec3, f64)>) -> Piece {
        let (lo, hi) = bounds(faces.iter().flatten());
        Piece {
            cell,
            faces,
            planes,
            lo,
            hi,
        }
    }
}

fn bounds<'a>(points: impl Iterator<Item = &'a Vec3>) -> (Vec3, Vec3) {
    points.fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(lo, hi), p| {
        (
            [0, 1, 2].map(|d| f64::min(lo[d], p[d])),
            [0, 1, 2].map(|d| f64::max(hi[d], p[d])),
        )
    })
}

/// Volume and centre of a closed polyhedron given by outward face loops.
fn volume_and_centre(faces: &[Vec<Vec3>]) -> (f64, Vec3) {
    let r = faces[0][0];
    let (mut v, mut m) = (0.0, [0.0; 3]);
    for f in faces {
        let a = sub(f[0], r);
        for i in 1..f.len().saturating_sub(1) {
            let (b, c) = (sub(f[i], r), sub(f[i + 1], r));
            let w = dot(a, cross(b, c)) / 6.0;
            v += w;
            m = add(m, scale(add(a, add(b, c)), 0.25 * w));
        }
    }
    (v, if v != 0.0 { add(r, scale(m, 1.0 / v)) } else { r })
}

/// The plane `(n, d)`, `n . x <= d` inside, of the triangle `a, b, c` seen counter-clockwise from outside.
fn plane(a: Vec3, b: Vec3, c: Vec3) -> Option<(Vec3, f64)> {
    let n = cross(sub(b, a), sub(c, a));
    let l = norm(n);
    let n = scale(n, 1.0 / l);
    (l > 0.0).then(|| (n, dot(n, a)))
}

/// The convex pieces of cell `c`.
fn pieces(mesh: &Mesh, c: usize, out: &mut Vec<Piece>) -> Result<()> {
    let x = mesh.points();
    let loops: Vec<(usize, Vec<Vec3>)> = mesh
        .cell_faces(c)
        .iter()
        .map(|&f| {
            let mut l: Vec<Vec3> = mesh.face_points(f).iter().map(|&p| x[p]).collect();
            if mesh.owner()[f] != c {
                l.reverse();
            }
            (f, l)
        })
        .collect();
    let (lo, hi) = bounds(loops.iter().flat_map(|(_, l)| l));
    let tol = FLAT * norm(sub(hi, lo));
    let planes: Vec<(Vec3, f64)> = loops
        .iter()
        .map(|(f, _)| {
            let s = mesh.face_area_vectors()[*f];
            let sign = if mesh.owner()[*f] == c { 1.0 } else { -1.0 };
            let n = scale(s, sign / norm(s).max(1e-300));
            (n, dot(n, mesh.face_centres()[*f]))
        })
        .collect();
    let convex = planes.iter().zip(&loops).all(|((n, d), (_, own))| {
        own.iter().all(|p| (dot(*n, *p) - d).abs() <= tol)
            && loops.iter().flat_map(|(_, l)| l).all(|p| dot(*n, *p) - d <= tol)
    });
    if convex {
        out.push(Piece::new(c, loops.into_iter().map(|(_, l)| l).collect(), planes));
        return Ok(());
    }
    let o = mesh.cell_centres()[c];
    for (f, l) in &loops {
        let m = mesh.face_centres()[*f];
        for i in 0..l.len() {
            let (a, b) = (l[i], l[(i + 1) % l.len()]);
            let volume = dot(sub(m, o), cross(sub(a, o), sub(b, o))) / 6.0;
            let faces = vec![vec![m, a, b], vec![o, a, m], vec![o, b, a], vec![o, m, b]];
            let planes: Vec<(Vec3, f64)> = faces.iter().filter_map(|t| plane(t[0], t[1], t[2])).collect();
            if !(volume > 0.0 && planes.len() == 4) {
                return Err(Error::Mesh(format!(
                    "cell {c} at ({:.4e}, {:.4e}, {:.4e}) is bent so much that its centre does not see all of face {f}; the \
                     volume it shares with another mesh cannot be computed",
                    o[0], o[1], o[2]
                )));
            }
            out.push(Piece::new(c, faces, planes));
        }
    }
    Ok(())
}

fn all_pieces(mesh: &Mesh) -> Result<Vec<Piece>> {
    let mut out = Vec::with_capacity(mesh.n_cells());
    for c in 0..mesh.n_cells() {
        cancel::step(c);
        pieces(mesh, c, &mut out)?;
    }
    Ok(out)
}

/// A binary tree of boxes, stored parent first: the left child follows its parent, the right one the left subtree.
struct BoxTree {
    order: Vec<usize>,
    nodes: Vec<(Vec3, Vec3)>,
}

impl BoxTree {
    fn new(boxes: &[(Vec3, Vec3)]) -> BoxTree {
        let mut t = BoxTree {
            order: (0..boxes.len()).collect(),
            nodes: Vec::with_capacity(2 * boxes.len()),
        };
        let mut order = std::mem::take(&mut t.order);
        if !order.is_empty() {
            t.build(boxes, &mut order);
        }
        t.order = order;
        t
    }

    fn build(&mut self, boxes: &[(Vec3, Vec3)], items: &mut [usize]) {
        let (lo, hi) = bounds(items.iter().flat_map(|&i| [&boxes[i].0, &boxes[i].1]));
        self.nodes.push((lo, hi));
        if items.len() == 1 {
            return;
        }
        let mid = |i: usize, d: usize| boxes[i].0[d] + boxes[i].1[d];
        let (a, b) = items
            .iter()
            .fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(a, b), &i| {
                (
                    [0, 1, 2].map(|d| f64::min(a[d], mid(i, d))),
                    [0, 1, 2].map(|d| f64::max(b[d], mid(i, d))),
                )
            });
        let d = (0..3).fold(0, |k, d| if b[d] - a[d] > b[k] - a[k] { d } else { k });
        let half = items.len() / 2;
        items.select_nth_unstable_by(half, |&i, &j| mid(i, d).total_cmp(&mid(j, d)).then(i.cmp(&j)));
        let (l, r) = items.split_at_mut(half);
        self.build(boxes, l);
        self.build(boxes, r);
    }

    /// Calls `hit` with every item whose box touches `[lo, hi]`.
    fn query(&self, lo: Vec3, hi: Vec3, hit: &mut impl FnMut(usize)) {
        let mut stack = vec![(0usize, 0usize, self.order.len())];
        while let Some((node, first, count)) = stack.pop() {
            if count == 0 || (0..3).any(|d| self.nodes[node].1[d] < lo[d] || self.nodes[node].0[d] > hi[d]) {
                continue;
            }
            if count == 1 {
                hit(self.order[first]);
                continue;
            }
            let half = count / 2;
            stack.push((node + 2 * half, first + half, count - half));
            stack.push((node + 1, first, half));
        }
    }
}

/// Common volume and centre of two convex pieces.
fn common(a: &Piece, b: &Piece) -> Option<(f64, Vec3)> {
    if (0..3).any(|d| a.hi[d] <= b.lo[d] || b.hi[d] <= a.lo[d]) {
        return None;
    }
    let ext = (0..3).fold(0.0f64, |m, d| m.max(a.hi[d] - a.lo[d]).max(b.hi[d] - b.lo[d]));
    let mut faces = b.faces.clone();
    for &(n, d) in &a.planes {
        faces = clip(faces, n, d, 1e-13 * ext);
        if faces.is_empty() {
            return None;
        }
    }
    Some(volume_and_centre(&faces))
}

impl Overlap {
    /// The common volumes of the cells of `old` and `new`. An error names a cell that cannot be divided; whether the two
    /// meshes fill the same space is for [`Self::check`].
    pub fn between(old: &Mesh, new: &Mesh) -> Result<Overlap> {
        let a = all_pieces(old)?;
        let b = all_pieces(new)?;
        let tree = BoxTree::new(&a.iter().map(|p| (p.lo, p.hi)).collect::<Vec<_>>());
        let (vo, vn) = (old.cell_volumes(), new.cell_volumes());
        let mut parts: Vec<Vec<Part>> = vec![Vec::new(); new.n_cells()];
        for (k, q) in b.iter().enumerate() {
            cancel::step(k);
            tree.query(q.lo, q.hi, &mut |i| {
                let p = &a[i];
                let Some((volume, centre)) = common(p, q) else { return };
                if volume <= SLIVER * vo[p.cell].min(vn[q.cell]) {
                    return;
                }
                let list = &mut parts[q.cell];
                match list.iter_mut().find(|s| s.old == p.cell) {
                    Some(s) => {
                        let v = s.volume + volume;
                        s.centre = add(scale(s.centre, s.volume / v), scale(centre, volume / v));
                        s.volume = v;
                    }
                    None => list.push(Part {
                        old: p.cell,
                        volume,
                        centre,
                    }),
                }
            });
        }
        let mut covered = vec![0.0; old.n_cells()];
        let mut moment = vec![[0.0; 3]; old.n_cells()];
        let mut extra = 0.0;
        for (list, v) in parts.iter_mut().zip(vn) {
            list.sort_unstable_by_key(|p| p.old);
            extra += (v - list.iter().map(|p| p.volume).sum::<f64>()).max(0.0);
            for p in list.iter() {
                covered[p.old] += p.volume;
                // about the cell centre, which keeps the rounding of a distant origin out
                let r = sub(p.centre, old.cell_centres()[p.old]);
                moment[p.old] = add(moment[p.old], scale(r, p.volume));
            }
        }
        let missing = vo.iter().zip(&covered).map(|(v, w)| (v - w).max(0.0)).sum();
        let centre = old
            .cell_centres()
            .iter()
            .zip(&moment)
            .zip(&covered)
            .map(|((x, m), &w)| if w > 0.0 { add(*x, scale(*m, 1.0 / w)) } else { *x })
            .collect();
        Ok(Overlap {
            parts,
            covered,
            centre,
            missing,
            extra,
            total: old.total_volume(),
        })
    }

    /// Refuses two meshes that do not fill the same space to `tolerance` of the whole volume, with the difference, and a cell
    /// that has no part at all in the other mesh.
    pub fn check(&self, tolerance: f64) -> Result<()> {
        let alone = self.covered.iter().filter(|&&w| w <= 0.0).count();
        let empty = self.parts.iter().filter(|p| p.is_empty()).count();
        if self.missing.max(self.extra) <= tolerance * self.total && alone + empty == 0 {
            return Ok(());
        }
        Err(Error::Mesh(format!(
            "the new mesh does not fill the same space as the old one: {:.9e} m3 of the old mesh is not covered ({alone} whole \
             cells) and {:.9e} m3 of the new mesh was not there before ({empty} whole cells); the old mesh has {:.9e} m3, and \
             {tolerance:.0e} of it may differ",
            self.missing, self.extra, self.total
        )))
    }

    /// Carries a cell density (per volume) with the cell gradients `grad` to the new mesh:
    /// `Q_new = sum_o (V_o/W_o) w (q_o + g_o . (x - X_o))` over the parts. The total is kept to rounding.
    pub fn carry(&self, old: &Mesh, new: &Mesh, q: &[f64], grad: &[Vec3]) -> Vec<f64> {
        let vo = old.cell_volumes();
        self.parts
            .iter()
            .zip(new.cell_volumes())
            .map(|(list, v)| {
                list.iter()
                    .map(|p| {
                        let o = p.old;
                        let slope = dot(grad[o], sub(p.centre, self.centre[o]));
                        vo[o] / self.covered[o] * p.volume * (q[o] + slope)
                    })
                    .sum::<f64>()
                    / v
            })
            .collect()
    }

    /// The new cell that holds the largest part of old cell `o`.
    pub fn heir(&self, o: usize) -> Option<usize> {
        let mut best: Option<(f64, usize)> = None;
        for (c, list) in self.parts.iter().enumerate() {
            for p in list.iter().filter(|p| p.old == o) {
                if best.map_or(true, |(v, _)| p.volume > v) {
                    best = Some((p.volume, c));
                }
            }
        }
        best.map(|b| b.1)
    }
}

/// Of every face of the patch `patch` of `new`, the place in the same patch of `old` of the face with the nearest centre.
pub fn nearest_faces(old: &Mesh, new: &Mesh, patch: &str) -> Result<Vec<usize>> {
    let find = |m: &Mesh| {
        let p = m
            .patch(patch)
            .ok_or_else(|| Error::PathNotFound(format!("patch {patch}")))?;
        Ok::<_, Error>(m.face_centres()[p.faces()].to_vec())
    };
    let (from, to) = (find(old)?, find(new)?);
    if from.is_empty() && !to.is_empty() {
        return Err(Error::Mesh(format!("patch {patch} has no face in the old mesh")));
    }
    let tree = BoxTree::new(&from.iter().map(|&x| (x, x)).collect::<Vec<_>>());
    let (lo, hi) = bounds(from.iter().chain(&to));
    let whole = norm(sub(hi, lo)).max(1e-300);
    let start = whole / (from.len() as f64).sqrt().max(1.0);
    Ok(to
        .iter()
        .map(|&x| {
            let mut r = start;
            loop {
                let mut best = (f64::INFINITY, usize::MAX);
                tree.query(x.map(|v| v - r), x.map(|v| v + r), &mut |i| {
                    let d = norm(sub(from[i], x));
                    if (d, i) < best {
                        best = (d, i);
                    }
                });
                // a face outside the box is farther away than `r`
                if best.0 <= r || r > 2.0 * whole {
                    return best.1;
                }
                r *= 2.0;
            }
        })
        .collect())
}
