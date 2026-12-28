//! Common volumes of the cells of two meshes of the same space (F-1509, ADR 1673).
//!
//! A convex cell with flat faces is taken as it is; any other cell is divided into tetrahedra about its centre and the
//! centres of its faces, which its neighbours do in the same way. The pieces of the two meshes are clipped against each
//! other ([`crate::remesh`]). [`Overlap::carry`] moves cell densities to the new mesh and keeps their totals to rounding.
//!
//! shortcut: one thread; the pieces of both meshes are held in memory while the volumes are computed.

use crate::mesh::{Mesh, PatchKind};
use crate::remesh::clip;
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, Vec3};
use rcfd_core::{cancel, Error, Result};
use std::collections::HashMap;

mod gap;
pub use gap::{nearest_cells, Fault, Gap, GapSide, GapSpec, Spaces};

/// Distance from a face plane, over the diagonal of the cell, up to which a face is flat and a cell convex.
const FLAT: f64 = 1e-13;
/// Volume of a common part, over the smaller cell, below which it is rounding and is left out.
const SLIVER: f64 = 1e-15;

/// Turn between two neighbouring wall faces above which their edge is a corner and not part of a round wall (30 degrees).
const CORNER: f64 = std::f64::consts::FRAC_PI_6;
/// Turn below which two neighbouring wall faces lie on one flat facet.
const FACET: f64 = 1e-3;
/// How far a round edge is felt on a facet, over the width of the facet across that edge.
const FELT: f64 = 3.0;
/// Lacking part of a cell below which it is not looked into, and slack of a depth over the size of the cell.
const LACK: f64 = 1e-9;
const SLACK: f64 = 1e-6;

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
    /// Of every old cell, the volume that lies in a gap which the new mesh leaves out ([`Gap`]); empty without one.
    pub left_out: Vec<f64>,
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

/// The outer faces of a mesh and how deep the chord of a round wall can lie at each of them (ADR 1673, amendment 2).
struct Wall {
    faces: Vec<usize>,
    bound: Vec<f64>,
    deepest: f64,
    tree: BoxTree,
}

impl Wall {
    fn new(mesh: &Mesh) -> Wall {
        let faces: Vec<usize> = mesh
            .patches()
            .iter()
            .filter(|p| p.kind != PatchKind::Empty)
            .flat_map(|p| p.faces())
            .collect();
        let x = mesh.points();
        let edges = |f: usize| {
            let l = mesh.face_points(f);
            (0..l.len()).map(move |i| (l[i], l[(i + 1) % l.len()]))
        };
        let mut at: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for &f in &faces {
            for (a, b) in edges(f) {
                at.entry((a.min(b), a.max(b))).or_default().push(f);
            }
        }
        let s = mesh.face_area_vectors();
        let mut bound: Vec<f64> = faces
            .iter()
            .map(|&f| {
                edges(f).fold(0.0, |deep: f64, (a, b)| {
                    let turn = at[&(a.min(b), a.max(b))]
                        .iter()
                        .filter(|&&g| g != f)
                        .map(|&g| norm(cross(s[f], s[g])).atan2(dot(s[f], s[g])))
                        .filter(|&t| t <= CORNER)
                        .fold(0.0, f64::max);
                    let e = sub(x[b], x[a]);
                    let width = mesh
                        .face_points(f)
                        .iter()
                        .map(|&p| norm(cross(e, sub(x[p], x[a]))) / norm(e).max(1e-300))
                        .fold(0.0, f64::max);
                    deep.max(width * turn / 3.0)
                })
            })
            .collect();
        facet_bounds(mesh, &faces, &at, &mut bound);
        let boxes: Vec<(Vec3, Vec3)> = faces
            .iter()
            .map(|&f| bounds(mesh.face_points(f).iter().map(|&p| &x[p])))
            .collect();
        Wall {
            tree: BoxTree::new(&boxes),
            deepest: bound.iter().fold(0.0, |a, &b| a.max(b)),
            faces,
            bound,
        }
    }

    /// Distance and bound of the faces no farther from `p` than `reach`.
    fn near(&self, mesh: &Mesh, p: Vec3, reach: f64) -> Vec<(f64, f64)> {
        let mut out = Vec::new();
        self.tree.query(p.map(|v| v - reach), p.map(|v| v + reach), &mut |i| {
            let d = face_distance(mesh, self.faces[i], p);
            if d <= reach {
                out.push((d, self.bound[i]));
            }
        });
        out
    }
}

/// Raises the bounds of the wall faces to those of the flat facets that they are part of (ADR 1673, amendment 9): a face in the
/// middle of a facet has no round edge of its own. `at`: the wall faces at each edge.
fn facet_bounds(mesh: &Mesh, faces: &[usize], at: &HashMap<(usize, usize), Vec<usize>>, bound: &mut [f64]) {
    let (x, s) = (mesh.points(), mesh.face_area_vectors());
    let place: HashMap<usize, usize> = faces.iter().enumerate().map(|(i, &f)| (f, i)).collect();
    // the edges of a face with the wall faces across them and the turn to those
    let across = |i: usize| {
        let (f, l) = (faces[i], mesh.face_points(faces[i]));
        let mut out = Vec::with_capacity(l.len());
        for (k, &a) in l.iter().enumerate() {
            let b = l[(k + 1) % l.len()];
            for &g in at[&(a.min(b), a.max(b))].iter().filter(|&&g| g != f) {
                out.push((a, b, g, norm(cross(s[f], s[g])).atan2(dot(s[f], s[g]))));
            }
        }
        out
    };
    let mut facet = vec![usize::MAX; faces.len()];
    let mut members: Vec<Vec<usize>> = Vec::new();
    for start in 0..faces.len() {
        if facet[start] != usize::MAX {
            continue;
        }
        facet[start] = members.len();
        let mut list = vec![start];
        let mut next = 0;
        while next < list.len() {
            for (_, _, g, turn) in across(list[next]) {
                let j = place[&g];
                if turn < FACET && facet[j] == usize::MAX {
                    facet[j] = members.len();
                    list.push(j);
                }
            }
            next += 1;
        }
        members.push(list);
    }
    for list in members.iter().filter(|l| l.len() > 1) {
        for &i in list {
            for (a, b, g, turn) in across(i) {
                if !(FACET..=CORNER).contains(&turn) {
                    continue;
                }
                let e = sub(x[b], x[a]);
                let far = |i: usize| {
                    let points = mesh.face_points(faces[i]).iter();
                    points.fold(0.0, |m: f64, &p| {
                        m.max(norm(cross(e, sub(x[p], x[a]))) / norm(e).max(1e-300))
                    })
                };
                let width = |list: &[usize]| list.iter().map(|&i| far(i)).fold(0.0, f64::max);
                let felt = FELT * width(&members[facet[place[&g]]]);
                let deep = width(list).min(felt) * turn / 3.0;
                for &j in list {
                    if far(j) <= felt {
                        bound[j] = bound[j].max(deep);
                    }
                }
            }
        }
    }
}

/// Distance of `p` to face `f`, taken as triangles about its centre.
fn face_distance(mesh: &Mesh, f: usize, p: Vec3) -> f64 {
    let l = mesh.face_points(f);
    let (x, m) = (mesh.points(), mesh.face_centres()[f]);
    (0..l.len())
        .map(|i| triangle_distance(p, [m, x[l[i]], x[l[(i + 1) % l.len()]]]))
        .fold(f64::INFINITY, f64::min)
}

fn triangle_distance(p: Vec3, t: [Vec3; 3]) -> f64 {
    let side = |i: usize| (t[i], sub(t[(i + 1) % 3], t[i]));
    if let Some((n, d)) = plane(t[0], t[1], t[2]) {
        // straight above or below the triangle
        if (0..3).all(|i| dot(cross(n, side(i).1), sub(p, side(i).0)) >= 0.0) {
            return (dot(n, p) - d).abs();
        }
    }
    (0..3)
        .map(|i| {
            let (a, e) = side(i);
            let r = sub(p, a);
            let along = (dot(r, e) / dot(e, e).max(1e-300)).clamp(0.0, 1.0);
            norm(sub(r, scale(e, along)))
        })
        .fold(f64::INFINITY, f64::min)
}

/// What is left of the piece `p` without the pieces `cover`, as convex polyhedra; those below the volume `least` are dropped.
fn without(p: &Piece, cover: &[Piece], least: f64) -> Vec<Vec<Vec<Vec3>>> {
    let mut left = vec![p.faces.clone()];
    for q in cover {
        if (0..3).any(|d| p.hi[d] <= q.lo[d] || q.hi[d] <= p.lo[d]) {
            continue;
        }
        let mut next = Vec::new();
        for whole in left {
            let (lo, hi) = bounds(whole.iter().flatten());
            let tol = 1e-13 * norm(sub(hi, lo));
            let mut rest = whole.clone();
            let mut outside = Vec::new();
            for &(n, d) in &q.planes {
                let part = clip(rest.clone(), scale(n, -1.0), -d, tol);
                if !part.is_empty() && volume_and_centre(&part).0 > least {
                    outside.push(part);
                }
                rest = clip(rest, n, d, tol);
                if rest.is_empty() {
                    break;
                }
            }
            if rest.is_empty() || volume_and_centre(&rest).0 <= least {
                // `q` takes nothing of it: it stays in one piece
                next.push(whole);
            } else {
                next.append(&mut outside);
            }
        }
        left = next;
    }
    left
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
            left_out: Vec::new(),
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

    /// For two meshes whose round walls have different points (ADR 1673, amendment 2): refuses a difference in volume above
    /// `allowed` of the whole, and one that does not lie at a round wall within the depth that chords of its faces can have.
    pub fn check_round(&self, old: &Mesh, new: &Mesh, allowed: f64) -> Result<()> {
        if self.missing.max(self.extra) > allowed * self.total {
            return self.check(allowed);
        }
        let (a, b) = (Wall::new(old), Wall::new(new));
        let mut heirs: Vec<Vec<usize>> = vec![Vec::new(); old.n_cells()];
        for (c, list) in self.parts.iter().enumerate() {
            for p in list {
                heirs[p.old].push(c);
            }
        }
        for (o, cover) in heirs.iter().enumerate() {
            let lack = old.cell_volumes()[o] - self.covered[o];
            place(o, lack, cover, (old, &a), (new, &b), "of the old mesh is not covered")?;
        }
        for (c, list) in self.parts.iter().enumerate() {
            let lack = new.cell_volumes()[c] - list.iter().map(|p| p.volume).sum::<f64>();
            let cover: Vec<usize> = list.iter().map(|p| p.old).collect();
            place(
                c,
                lack,
                &cover,
                (new, &b),
                (old, &a),
                "of the new mesh was not there before",
            )?;
        }
        Ok(())
    }

    /// Carries a cell density (per volume) with the cell gradients `grad` to the new mesh:
    /// `Q_new = sum_o (V_o/W_o) w (q_o + g_o . (x - X_o))` over the parts. The total is kept to rounding, but for what lay in
    /// [`Overlap::left_out`], which `V_o` is without.
    pub fn carry(&self, old: &Mesh, new: &Mesh, q: &[f64], grad: &[Vec3]) -> Vec<f64> {
        let kept: Vec<f64>;
        let mut vo = old.cell_volumes();
        if !self.left_out.is_empty() {
            kept = vo.iter().zip(&self.left_out).map(|(v, g)| v - g).collect();
            vo = &kept;
        }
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

/// Refuses what cell `c` of `mesh` has beyond the cells `cover` of `other` where the chords of a round wall do not explain it.
fn place(
    c: usize,
    lack: f64,
    cover: &[usize],
    (mesh, wall): (&Mesh, &Wall),
    (other, other_wall): (&Mesh, &Wall),
    what: &str,
) -> Result<()> {
    let volume = mesh.cell_volumes()[c];
    if lack <= LACK * volume {
        return Ok(());
    }
    let (mut own, mut taken) = (Vec::new(), Vec::new());
    pieces(mesh, c, &mut own)?;
    for &q in cover {
        pieces(other, q, &mut taken)?;
    }
    let slack = SLACK * volume.cbrt();
    let reach = wall.deepest + other_wall.deepest + slack;
    for part in own.iter().flat_map(|p| without(p, &taken, 1e-3 * LACK * volume)) {
        let (left, centre) = volume_and_centre(&part);
        if left <= LACK * volume {
            // a crumb of the cutting (ADR 1673, amendment 10)
            continue;
        }
        for &x in part.iter().flatten().chain([&centre]) {
            if !by_a_chord(x, reach, slack, (mesh, wall), (other, other_wall)) {
                let to = |m: &Mesh, w: &Wall| {
                    w.faces
                        .iter()
                        .map(|&f| face_distance(m, f, x))
                        .fold(f64::INFINITY, f64::min)
                };
                return Err(Error::Mesh(format!(
                    "the two meshes do not fill the same space, and the shape of a round wall does not explain it: at ({:.4e}, \
                     {:.4e}, {:.4e}) a piece {what}, {:.3e} m from a wall; faces of this size on a round wall explain at most \
                     {:.3e} m anywhere on these meshes and nothing on a flat wall",
                    x[0],
                    x[1],
                    x[2],
                    to(mesh, wall).max(to(other, other_wall)),
                    wall.deepest + other_wall.deepest
                )));
            }
        }
    }
    Ok(())
}

/// Whether `x` lies as near to a wall of both meshes as the chords of their faces can be from a round wall.
fn by_a_chord(x: Vec3, reach: f64, slack: f64, (m, w): (&Mesh, &Wall), (other, other_wall): (&Mesh, &Wall)) -> bool {
    let (f, g) = (w.near(m, x, reach), other_wall.near(other, x, reach));
    f.iter()
        .any(|(df, hf)| g.iter().any(|(dg, hg)| df.max(*dg) <= hf + hg + slack))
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
