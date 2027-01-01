//! Node-to-surface search, tied non-matching meshes, shell and beam joints. Declared by ADR 0440 (F-408, the scaffold of ADR
//! 0311); filled by ADR 0456 (F-426, the package of ADR 0329).
//!
//! A tie joins a slave surface set to a master surface set of parts meshed apart ([`assemble_parts`]). Every row it makes
//! is a [`Constraint::Linear`] of the transformation `x = T q + g` (ADR 0296): nothing in the elimination changes.
//!
//! - [`TieMethod::NodeToSurface`]: each slave node is projected onto the nearest master face (a bucket grid of the master
//!   faces, Gauss-Newton on the face map) and its displacement is the master interpolation there, `u_s = sum N_a u_a`. It
//!   does not pass the patch test on non-matching meshes (ADR 0456 arithmetic 1).
//! - [`TieMethod::Mortar`]: `int N_j (u_s - u_m) dA = 0` for each slave node `j` with the standard multiplier space (the
//!   slave face functions), integrated on the segments of each slave face cut by the master faces (Sutherland-Hodgman
//!   clipping in the slave face plane, a collapsed 4 x 4 Gauss rule per triangle); `D u_s = M u_m` is solved for the slave
//!   unknowns, `u_s = D^-1 M u_m`, per component with the prescribed slave components moved to the right side. It passes the
//!   patch test on flat interfaces with straight-edged faces (ADR 0456 arithmetic 2).
//!
//! A slave node farther than the tolerance from every master face is refused ([`FemError::TieGap`]).
//!
//! With [`TieOptions::interference`] the two surfaces are joined but pushed apart by an overlap along the normal, as in a press
//! fit that stays closed: `u_s - u_m = -d n` (F-1737, ADR 1793). [`tie_pressure`] gives what the joint then carries.
//!
//! Joints ([`beam_to_solid`], [`shell_to_solid`]): a node with six unknowns follows the least-squares rigid motion of a set
//! of solid nodes (unit weights; ADR 0456 arithmetic 4), with the rows in solved form; for a set on one line (the column
//! of a shell node) the rotation about the line stays free. [`beam_to_solid_with`] and [`shell_to_solid_with`] (ADR 0460,
//! F-543) couple to the faces instead: by the L2 projection of the face field onto the reference motions
//! ([`JointCoupling::Consistent`]: the consistent nodal forces of a linear traction; a shell edge through its interpolation)
//! or rigidly ([`JointCoupling::Rigid`]).

use crate::error::{FemError, Result, SetKind};
use crate::loads::face_shape_functions;
use crate::mesh::{FaceRef, SolidMesh};
use crate::model::{Constraint, LinearTerm, SolidModel};
use rcfd_core::cancel::step;
use rcfd_core::vec3::{cross, dot, norm, Vec3};
use std::collections::{BTreeMap, BTreeSet};

mod fit;
#[cfg(test)]
mod search_tests;
pub use fit::{surface_fit, Overhang, SurfaceFit};
mod interference;
pub use interference::{tie_pressure, TiePressure, NORMAL_ANGLE, TENSION_NOISE};

/// The work package that fills this module; `None` once it has landed.
pub const PENDING: Option<&'static str> = None;

/// The default gap tolerance, a fraction of the mean master face size `mean sqrt(area)` (ADR 0456 arithmetic 8).
pub const GAP_FACTOR: f64 = 0.05;

/// Slack of the inside test in face coordinates (ADR 0456 D1).
pub const INSIDE_SLACK: f64 = 1e-8;

/// Relative threshold of the null space of a coupling (ADR 0456 D3).
pub const COUPLING_NULL_TOLERANCE: f64 = 1e-10;

/// How the slave side follows the master side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TieMethod {
    /// Each slave node on the master interpolation at its projection.
    NodeToSurface,
    /// The segment-integrated mortar condition with the slave face functions as multipliers.
    Mortar,
}

/// The options of a tie.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct TieOptions {
    /// The method.
    pub method: TieMethod,
    /// The absolute gap tolerance, m; `None`: [`GAP_FACTOR`] times the mean master face size.
    pub tolerance: Option<f64>,
    /// How far the two parts overlap along the normal of the slave surface, m; 0: the surfaces are joined as they lie (ADR
    /// 1793). The distance of the drawn surfaces does not count.
    pub interference: f64,
}

impl TieOptions {
    /// The options of `method` with the default tolerance.
    pub fn new(method: TieMethod) -> TieOptions {
        TieOptions {
            method,
            tolerance: None,
            interference: 0.0,
        }
    }
    /// The same with an absolute tolerance.
    pub fn tolerance(mut self, tolerance: f64) -> TieOptions {
        self.tolerance = Some(tolerance);
        self
    }
    /// The same with an interference (ADR 1793).
    pub fn interference(mut self, interference: f64) -> TieOptions {
        self.interference = interference;
        self
    }
}

/// The projection of one slave node.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projection {
    /// The slave node.
    pub node: usize,
    /// The master face.
    pub face: FaceRef,
    /// The face coordinates.
    pub uv: [f64; 2],
    /// The distance from the node to the projected point, m.
    pub distance: f64,
}

/// What a tie made.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TieReport {
    /// The rows, as linear constraints.
    pub constraints: Vec<Constraint>,
    /// The projection of every slave node, ascending in the node.
    pub projections: Vec<Projection>,
    /// The slave (node, component) pairs prescribed by the model and so without a row of their own.
    pub skipped: Vec<(usize, usize)>,
    /// The tolerance used, m.
    pub tolerance: f64,
    /// The mean master face size, m.
    pub face_size: f64,
    /// The number of terms of all rows (the fill of the transformation).
    pub terms: usize,
    /// The direction of the interference at each slave node; empty without one (ADR 1793 D2).
    pub normals: BTreeMap<usize, Vec3>,
}

impl TieReport {
    /// The largest projection distance.
    pub fn max_distance(&self) -> f64 {
        self.projections.iter().fold(0.0, |m, p| m.max(p.distance))
    }
}

fn tie_error(reason: String) -> FemError {
    FemError::InvalidValue { key: "tie", reason }
}

// ------------------------------------------------------------------------------------------------------------ faces

/// The geometry of one face: its nodes and their positions (possibly mapped).
#[derive(Debug, Clone)]
struct Face {
    face: FaceRef,
    nodes: Vec<usize>,
    x: Vec<Vec3>,
}

impl Face {
    fn new(mesh: &SolidMesh, f: FaceRef, map: &dyn Fn(Vec3) -> Vec3) -> Face {
        let nodes = mesh.face_nodes(f);
        let x = nodes.iter().map(|&n| map(mesh.nodes()[n])).collect();
        Face { face: f, nodes, x }
    }

    fn n(&self) -> usize {
        self.nodes.len()
    }

    fn is_triangle(&self) -> bool {
        matches!(self.n(), 3 | 6)
    }

    fn corners(&self) -> usize {
        if self.is_triangle() {
            3
        } else {
            4
        }
    }

    fn centre_uv(&self) -> [f64; 2] {
        if self.is_triangle() {
            [1.0 / 3.0, 1.0 / 3.0]
        } else {
            [0.0, 0.0]
        }
    }

    /// The position, the tangents and the shape functions at `uv`.
    fn eval(&self, uv: [f64; 2]) -> Result<(Vec3, Vec3, Vec3, Vec<f64>)> {
        let (n, d) = face_shape_functions(self.n(), uv)?;
        let (mut x, mut xu, mut xv) = ([0.0; 3], [0.0; 3], [0.0; 3]);
        for a in 0..self.n() {
            for i in 0..3 {
                x[i] += n[a] * self.x[a][i];
                xu[i] += d[a][0] * self.x[a][i];
                xv[i] += d[a][1] * self.x[a][i];
            }
        }
        Ok((x, xu, xv, n))
    }

    fn inside(&self, uv: [f64; 2], slack: f64) -> bool {
        let [u, v] = uv;
        if self.is_triangle() {
            u >= -slack && v >= -slack && u + v <= 1.0 + slack
        } else {
            u.abs() <= 1.0 + slack && v.abs() <= 1.0 + slack
        }
    }

    fn clamp(&self, uv: [f64; 2]) -> [f64; 2] {
        let [mut u, mut v] = uv;
        if self.is_triangle() {
            u = u.max(0.0);
            v = v.max(0.0);
            let s = u + v;
            if s > 1.0 {
                u /= s;
                v /= s;
            }
            [u, v]
        } else {
            [u.clamp(-1.0, 1.0), v.clamp(-1.0, 1.0)]
        }
    }

    /// Gauss-Newton on `(x(u, v) - p) . a = 0`, `(x(u, v) - p) . b = 0`, with `(a, b)` the tangents (closest point) or two
    /// fixed in-plane axes (projection along their normal).
    fn solve(&self, p: Vec3, axes: Option<(Vec3, Vec3)>) -> Result<[f64; 2]> {
        let mut uv = self.centre_uv();
        for _ in 0..25 {
            let (x, xu, xv, _) = self.eval(uv)?;
            let (a, b) = axes.unwrap_or((xu, xv));
            let r = [x[0] - p[0], x[1] - p[1], x[2] - p[2]];
            let (j11, j12, j21, j22) = (dot(a, xu), dot(a, xv), dot(b, xu), dot(b, xv));
            let det = j11 * j22 - j12 * j21;
            if det == 0.0 || !det.is_finite() {
                break;
            }
            let (f1, f2) = (dot(a, r), dot(b, r));
            let du = (j22 * f1 - j12 * f2) / det;
            let dv = (j11 * f2 - j21 * f1) / det;
            uv = [uv[0] - du, uv[1] - dv];
            if du.abs().max(dv.abs()) < 1e-14 {
                break;
            }
        }
        Ok(uv)
    }

    /// The closest point: face coordinates (clamped), distance, whether the unclamped point is inside.
    fn project(&self, p: Vec3) -> Result<([f64; 2], f64, bool)> {
        let uv = self.solve(p, None)?;
        let inside = self.inside(uv, INSIDE_SLACK);
        let uv = self.clamp(uv);
        let (x, _, _, _) = self.eval(uv)?;
        Ok((uv, distance(x, p), inside))
    }

    /// The nearest point of the face, its edges included: face coordinates and distance. As [`Face::project`] when the closest
    /// point of the surface is inside. That clamps the coordinates otherwise, which is not the nearest point of the edge.
    fn nearest(&self, p: Vec3) -> Result<([f64; 2], f64)> {
        let (uv, d, inside) = self.project(p)?;
        let mut best = (uv, d);
        if inside {
            return Ok(best);
        }
        let corners: &[[f64; 2]] = if self.is_triangle() {
            &[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]
        } else {
            &[[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
        };
        for (k, a) in corners.iter().enumerate() {
            let b = corners[(k + 1) % corners.len()];
            let at = |t: f64| [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
            // x(t) - p = c0 + c1 t + c2 t^2 on the edge
            let [x0, xm, x1] = [self.eval(at(0.0))?.0, self.eval(at(0.5))?.0, self.eval(at(1.0))?.0];
            let c0 = sub(x0, p);
            let c1 = [0, 1, 2].map(|i| 4.0 * xm[i] - 3.0 * x0[i] - x1[i]);
            let c2 = [0, 1, 2].map(|i| 2.0 * (x0[i] + x1[i]) - 4.0 * xm[i]);
            // half the slope of the squared distance; a minimum lies where it changes from below 0 to above
            let slope = |t: f64| {
                let of = |i: usize| (c0[i] + t * (c1[i] + t * c2[i])) * (c1[i] + 2.0 * t * c2[i]);
                of(0) + of(1) + of(2)
            };
            let mut found = vec![0.0, 1.0];
            const PARTS: usize = 16;
            for part in 0..PARTS {
                let [mut lo, mut hi] = [part, part + 1].map(|i| i as f64 / PARTS as f64);
                if !(slope(lo) < 0.0 && slope(hi) >= 0.0) {
                    continue;
                }
                for _ in 0..52 {
                    let mid = 0.5 * (lo + hi);
                    if slope(mid) < 0.0 {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                found.push(hi);
            }
            for t in found {
                let uv = at(t);
                let d = distance(self.eval(uv)?.0, p);
                if d < best.1 {
                    best = (uv, d);
                }
            }
        }
        Ok(best)
    }

    /// Twice the largest offset of a middle node from the middle of its edge. The face is the one through its corners plus
    /// these offsets, each times a function; those are not below 0 and add up to 2 at most, so the face lies within this of
    /// the box of its nodes.
    fn bulge(&self) -> f64 {
        let c = self.corners();
        let off = |a: usize| {
            let (p, q) = (self.x[a - c], self.x[(a - c + 1) % c]);
            distance(self.x[a], [0, 1, 2].map(|i| 0.5 * (p[i] + q[i])))
        };
        2.0 * (c..self.n()).map(off).fold(0.0, f64::max)
    }

    /// Whether the foot of `p` surely lies outside this face, by more than [`INSIDE_SLACK`] and rounding: said only of faces
    /// with straight edges that are a triangle or a parallelogram.
    fn surely_outside(&self, p: Vec3) -> bool {
        let x = &self.x;
        let (a, b) = (sub(x[1], x[0]), sub(x[self.corners() - 1], x[0]));
        let skew = match self.is_triangle() {
            true => 0.0,
            false => distance(x[2], [0, 1, 2].map(|i| x[1][i] + b[i])),
        };
        let r = sub(p, x[0]);
        let (aa, ab, bb) = (dot(a, a), dot(a, b), dot(b, b));
        let det = aa * bb - ab * ab;
        // flat enough that the offsets move the foot by far less than the room below, also of a point far away
        let small = aa.min(bb).sqrt();
        let far = 1.0 + norm(r) / small;
        if !(det > 1e-4 * aa * bb && (self.bulge() + skew) * far * far < 1e-9 * small) {
            return false;
        }
        let u = (bb * dot(a, r) - ab * dot(b, r)) / det;
        let v = (aa * dot(b, r) - ab * dot(a, r)) / det;
        const ROOM: f64 = 1e-4;
        let over = if self.is_triangle() { u + v } else { u.max(v) };
        u < -ROOM || v < -ROOM || over > 1.0 + ROOM
    }

    fn bbox(&self) -> (Vec3, Vec3) {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for x in &self.x {
            for i in 0..3 {
                lo[i] = lo[i].min(x[i]);
                hi[i] = hi[i].max(x[i]);
            }
        }
        (lo, hi)
    }

    /// The size of the face: the root of its area, and in the layer of a half section its length there (ADR 1843).
    fn size(&self, mesh: &SolidMesh) -> Result<f64> {
        let half = mesh.half_section().and_then(|h| h.length(mesh, &self.nodes));
        half.map_or_else(|| Ok(norm(self.area_vector()?).sqrt()), Ok)
    }

    fn area_vector(&self) -> Result<Vec3> {
        // The integral of x_u x x_v by the face rule.
        let mut a = [0.0; 3];
        for (uv, w) in crate::loads::face_rule(self.n())? {
            let (_, xu, xv, _) = self.eval(uv)?;
            let c = cross(xu, xv);
            for i in 0..3 {
                a[i] += w * c[i];
            }
        }
        Ok(a)
    }
}

fn distance(a: Vec3, b: Vec3) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn unit(a: Vec3) -> Vec3 {
    let n = norm(a);
    [a[0] / n, a[1] / n, a[2] / n]
}

/// A uniform bucket grid of face boxes.
struct Buckets {
    lo: Vec3,
    cell: f64,
    /// The faces by blocks of `block` cells each way, about the padding: a face with a wide padding is in few blocks, though
    /// in many cells (ADR 1788 amendment 2).
    blocks: BTreeMap<[i64; 3], Vec<usize>>,
    block: i64,
    /// The first and the last cell of each face with its padding.
    ranges: Vec<[[i64; 3]; 2]>,
    /// Each face lies in its box.
    boxes: Vec<(Vec3, Vec3)>,
}

impl Buckets {
    fn new(faces: &[Face], cell: f64, pad: f64) -> Buckets {
        let mut lo = [f64::INFINITY; 3];
        for f in faces {
            let (l, _) = f.bbox();
            for i in 0..3 {
                lo[i] = lo[i].min(l[i] - pad);
            }
        }
        let mut b = Buckets {
            lo,
            cell,
            blocks: BTreeMap::new(),
            block: ((pad / cell) as i64).saturating_add(1),
            ranges: Vec::with_capacity(faces.len()),
            boxes: faces
                .iter()
                .map(|f| {
                    let ((lo, hi), more) = (f.bbox(), f.bulge());
                    (lo.map(|x| x - more), hi.map(|x| x + more))
                })
                .collect(),
        };
        for (k, f) in faces.iter().enumerate() {
            let (l, h) = f.bbox();
            let a = b.key([l[0] - pad, l[1] - pad, l[2] - pad]);
            let z = b.key([h[0] + pad, h[1] + pad, h[2] + pad]);
            b.ranges.push([a, z]);
            let (a, z) = (b.block_of(a), b.block_of(z));
            for i in a[0]..=z[0] {
                for j in a[1]..=z[1] {
                    for m in a[2]..=z[2] {
                        b.blocks.entry([i, j, m]).or_default().push(k);
                    }
                }
            }
        }
        b
    }

    fn key(&self, p: Vec3) -> [i64; 3] {
        [0, 1, 2].map(|i| ((p[i] - self.lo[i]) / self.cell).floor() as i64)
    }

    fn block_of(&self, cell: [i64; 3]) -> [i64; 3] {
        cell.map(|c| c.div_euclid(self.block))
    }

    /// Whether face `k` with its padding touches a cell from `a` to `z`.
    fn touches(&self, k: usize, a: [i64; 3], z: [i64; 3]) -> bool {
        let [first, last] = self.ranges[k];
        (0..3).all(|i| first[i] <= z[i] && a[i] <= last[i])
    }

    /// The faces whose padding touches the cell of `p`, ascending.
    fn near(&self, p: Vec3) -> impl Iterator<Item = usize> + '_ {
        let at = self.key(p);
        let block = self.blocks.get(&self.block_of(at)).map_or(&[][..], |v| v.as_slice());
        block.iter().copied().filter(move |&k| self.touches(k, at, at))
    }

    /// [`Buckets::near`] in the order of a length that the distance to the face is not below, then of the faces (ADR 1788).
    fn nearest_first(&self, p: Vec3) -> Vec<(f64, usize)> {
        let size = p.iter().fold(self.cell, |a, c| a.max(c.abs()));
        let least = |k: usize| {
            let (lo, hi) = self.boxes[k];
            let out = norm([0, 1, 2].map(|i| (lo[i] - p[i]).max(p[i] - hi[i]).max(0.0)));
            // with room for rounding
            ((out * (1.0 - 1e-9) - 1e-12 * size).max(0.0), k)
        };
        let mut out: Vec<(f64, usize)> = self.near(p).map(least).collect();
        out.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        out
    }

    /// The nearest of `faces` within the padding, of two as near the first: its distance, its place, the face coordinates.
    fn nearest(&self, faces: &[Face], p: Vec3) -> Result<Option<(f64, usize, [f64; 2])>> {
        let mut best: Option<(f64, usize, [f64; 2])> = None;
        for (least, k) in self.nearest_first(p) {
            if best.is_some_and(|b| least > b.0) {
                break;
            }
            let (at, d) = faces[k].nearest(p)?;
            if best.map_or(true, |b| d < b.0 || (d == b.0 && k < b.1)) {
                best = Some((d, k, at));
            }
        }
        Ok(best)
    }

    /// The one of `faces` that a tied node takes: one with the foot inside before one without, then the nearest, then the
    /// first. Whether the foot is inside, the distance, the place of the face, the face coordinates.
    #[allow(clippy::type_complexity)]
    fn tied(&self, faces: &[Face], p: Vec3) -> Result<Option<(bool, f64, usize, [f64; 2])>> {
        let mut best: Option<(bool, f64, usize, [f64; 2])> = None;
        for (least, k) in self.nearest_first(p) {
            if let Some((inside, ..)) = best.filter(|b| least > b.1) {
                if inside {
                    break;
                }
                // farther than the best, so it wins only with its foot inside
                if faces[k].surely_outside(p) {
                    continue;
                }
            }
            let (uv, d, inside) = faces[k].project(p)?;
            let better = best.map_or(true, |(bi, bd, bk, _)| {
                (inside && !bi) || (inside == bi && (d < bd || (d == bd && k < bk)))
            });
            if better {
                best = Some((inside, d, k, uv));
            }
        }
        Ok(best)
    }

    /// The faces of every cell the box `[lo, hi]` touches, ascending.
    fn near_box(&self, lo: Vec3, hi: Vec3) -> BTreeSet<usize> {
        let (a, z) = (self.key(lo), self.key(hi));
        let mut out = BTreeSet::new();
        let (first, last) = (self.block_of(a), self.block_of(z));
        for (b, v) in self.blocks.range(first..=last) {
            if (0..3).all(|i| b[i] >= first[i] && b[i] <= last[i]) {
                out.extend(v.iter().copied().filter(|&k| self.touches(k, a, z)));
            }
        }
        out
    }
}

/// The faces of a surface set with their nodes mapped by `map`.
fn faces_of(mesh: &SolidMesh, set: &str, map: &dyn Fn(Vec3) -> Vec3) -> Result<Vec<Face>> {
    let faces = mesh.surface_set(set).ok_or_else(|| FemError::UnknownSet {
        kind: SetKind::Surface,
        name: set.to_string(),
    })?;
    Ok(faces.iter().map(|&f| Face::new(mesh, f, map)).collect())
}

/// A face point of one surface and the nearest point of another: the nodes and their functions on each side, and the area
/// of the point (F-1575, ADR 1669).
pub(crate) struct FacingPoint {
    pub(crate) first: Vec<(usize, f64)>,
    pub(crate) second: Vec<(usize, f64)>,
    pub(crate) weight: f64,
}

/// A surface with points farther from another than a tolerance (F-1679, ADR 1763).
#[derive(Debug, Clone, PartialEq)]
pub struct Apart {
    /// The surface whose points are looked at, and the other.
    pub surfaces: [String; 2],
    /// The number of points, and of those that are too far.
    pub points: [usize; 2],
    /// The farthest point and its distance to the other surface, m.
    pub worst: (Vec3, f64),
    /// The tolerance, m.
    pub tolerance: f64,
    /// The mean face size of the other surface, m, when the tolerance is [`GAP_FACTOR`] times that; `None` for a given one.
    pub face_size: Option<f64>,
}

impl std::fmt::Display for Apart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ([first, second], [points, far], (at, distance)) = (&self.surfaces, self.points, self.worst);
        let tolerance = self.tolerance;
        write!(
            f,
            "{far} of the {points} points of surface '{first}' lie too far from surface '{second}'; the worst is {at:?}: it \
             is farther than {tolerance:e} m from it, at {distance:e} m. "
        )?;
        match self.face_size {
            Some(size) => write!(
                f,
                "That tolerance is {GAP_FACTOR} of the mean face size of '{second}', {size:e} m; the key `tolerance` gives \
                 another"
            )?,
            None => write!(f, "That is the key `tolerance`")?,
        }
        write!(
            f,
            ". Points beyond the edge of the second surface are not left out: give the smaller surface first"
        )
    }
}

/// The points of the face rule on `first`, each with the nearest point of `second`, or how far the two are apart when a
/// point is farther than `tolerance` (absent: [`GAP_FACTOR`] times the mean face size of `second`). Refuses surfaces that
/// share a node.
pub(crate) fn facing_points(
    mesh: &SolidMesh,
    first: &str,
    second: &str,
    tolerance: Option<f64>,
) -> Result<std::result::Result<Vec<FacingPoint>, Apart>> {
    let faces = faces_of(mesh, first, &|x| x)?;
    let others = faces_of(mesh, second, &|x| x)?;
    let nodes: BTreeSet<usize> = others.iter().flat_map(|f| f.nodes.iter().copied()).collect();
    if let Some(p) = faces.iter().flat_map(|f| &f.nodes).find(|p| nodes.contains(p)) {
        return Err(tie_error(format!(
            "node {p} is on both surfaces '{first}' and '{second}'"
        )));
    }
    if let Some(t) = tolerance.filter(|t| !(*t > 0.0 && t.is_finite())) {
        return Err(tie_error(format!("tolerance {t:e}: must be above 0 and finite")));
    }
    let mut size = 0.0;
    for f in &others {
        size += f.size(mesh)?;
    }
    let size = size / others.len() as f64;
    let within = tolerance.unwrap_or(GAP_FACTOR * size);
    let buckets = Buckets::new(&others, size.max(within), within);
    let terms = |f: &Face, n: Vec<f64>| f.nodes.iter().copied().zip(n).collect();
    let mut out = Vec::new();
    let mut far: Vec<Vec3> = Vec::new();
    for f in &faces {
        for (uv, w) in crate::loads::face_rule(f.n())? {
            let (x, xu, xv, n) = f.eval(uv)?;
            let best = buckets.nearest(&others, x)?;
            let Some((_, k, at)) = best.filter(|b| b.0 <= within) else {
                far.push(x);
                continue;
            };
            out.push(FacingPoint {
                first: terms(f, n),
                second: terms(&others[k], others[k].eval(at)?.3),
                weight: w * norm(cross(xu, xv)),
            });
        }
    }
    if far.is_empty() {
        return Ok(Ok(out));
    }
    let mut worst = (far[0], 0.0);
    for &x in &far {
        let d = distance_to(&others, x)?;
        if d > worst.1 {
            worst = (x, d);
        }
    }
    Ok(Err(Apart {
        surfaces: [first.to_string(), second.to_string()],
        points: [out.len() + far.len(), far.len()],
        worst,
        tolerance: within,
        face_size: tolerance.is_none().then_some(size),
    }))
}

/// The distance of `x` to the nearest of `faces`.
fn distance_to(faces: &[Face], x: Vec3) -> Result<f64> {
    let mut best = f64::INFINITY;
    for f in faces {
        let (lo, hi) = f.bbox();
        let out = [0, 1, 2].map(|i| (lo[i] - x[i]).max(x[i] - hi[i]).max(0.0));
        // a curved face goes a little beyond the box of its nodes
        if norm(out) - 0.25 * distance(lo, hi) < best {
            best = best.min(f.nearest(x)?.1);
        }
    }
    Ok(best)
}

// ------------------------------------------------------------------------------------------------------------ weights

/// One row of a tie: slave node, component, terms `(node, coefficient)` of `u_s = sum c u` on that component.
pub(crate) type WeightRow = (usize, usize, Vec<(usize, f64)>);

/// The weights of a tie: per slave node and component, the terms `(node, coefficient)` of `u_s = sum c u`, plus the report
/// fields.
pub(crate) struct Weights {
    /// (slave node, component, terms over (node, component-free) unknowns).
    pub(crate) rows: Vec<WeightRow>,
    pub(crate) projections: Vec<Projection>,
    pub(crate) skipped: Vec<(usize, usize)>,
    pub(crate) tolerance: f64,
    pub(crate) face_size: f64,
}

/// The weights of the slave surface `slave` on the master surface `master` with its nodes mapped by `map` (the identity for
/// a tie, the rotation by `2 pi / N` for a cyclic boundary). `prescribed` holds the slave (node, component) pairs without
/// a row of their own; `components` the components that get rows.
pub(crate) fn weights(
    mesh: &SolidMesh,
    slave: &str,
    master: &str,
    map: &dyn Fn(Vec3) -> Vec3,
    options: &TieOptions,
    prescribed: &BTreeSet<(usize, usize)>,
    exclude: &BTreeSet<usize>,
) -> Result<Weights> {
    let masters = faces_of(mesh, master, map)?;
    if masters.is_empty() {
        return Err(tie_error(format!("the master surface '{master}' has no face")));
    }
    let slave_faces = faces_of(mesh, slave, &|x| x)?;
    let master_nodes: BTreeSet<usize> = masters.iter().flat_map(|f| f.nodes.iter().copied()).collect();
    let mut slave_nodes: Vec<usize> = mesh
        .surface_set_nodes(slave)?
        .into_iter()
        .filter(|p| !exclude.contains(p))
        .collect();
    slave_nodes.sort_unstable();
    if let Some(&p) = slave_nodes.iter().find(|p| master_nodes.contains(p)) {
        return Err(tie_error(format!(
            "node {p} is on both the slave surface '{slave}' and the master surface '{master}'"
        )));
    }
    let mut size = 0.0;
    for f in &masters {
        size += f.size(mesh)?;
    }
    let face_size = size / masters.len() as f64;
    let tolerance = match options.tolerance {
        Some(t) if t > 0.0 && t.is_finite() => t,
        Some(t) => {
            return Err(FemError::InvalidValue {
                key: "tolerance",
                reason: format!("tie tolerance {t} must be positive and finite"),
            })
        }
        None => GAP_FACTOR * face_size,
    };
    let buckets = Buckets::new(&masters, face_size, tolerance);
    // The projection of every slave node.
    let mut projections = Vec::with_capacity(slave_nodes.len());
    let mut weights_of: Vec<Vec<(usize, f64)>> = Vec::with_capacity(slave_nodes.len());
    for &s in &slave_nodes {
        let p = mesh.nodes()[s];
        let best = buckets.tied(&masters, p)?;
        let Some((_, d, k, uv)) = best.filter(|b| b.1 <= tolerance) else {
            let d = best.map_or_else(
                || {
                    masters
                        .iter()
                        .map(|f| f.project(p).map(|r| r.1).unwrap_or(f64::INFINITY))
                        .fold(f64::INFINITY, f64::min)
                },
                |b| b.1,
            );
            return Err(FemError::TieGap {
                node: s,
                distance: d,
                tolerance,
            });
        };
        let (_, _, _, n) = masters[k].eval(uv)?;
        weights_of.push(
            masters[k]
                .nodes
                .iter()
                .zip(&n)
                .filter(|(_, &w)| w != 0.0)
                .map(|(&a, &w)| (a, w))
                .collect(),
        );
        projections.push(Projection {
            node: s,
            face: masters[k].face,
            uv,
            distance: d,
        });
    }
    let mut rows = Vec::new();
    let mut skipped = Vec::new();
    match options.method {
        TieMethod::NodeToSurface => {
            for (i, &s) in slave_nodes.iter().enumerate() {
                for c in 0..3 {
                    if prescribed.contains(&(s, c)) {
                        skipped.push((s, c));
                        continue;
                    }
                    rows.push((s, c, weights_of[i].clone()));
                }
            }
        }
        TieMethod::Mortar => {
            let (d, m, mnodes) = mortar_matrices(&slave_faces, &slave_nodes, &masters, &buckets, tolerance)?;
            let ns = slave_nodes.len();
            for (j, &s) in slave_nodes.iter().enumerate() {
                if d[j * ns + j] <= 0.0 {
                    return Err(tie_error(format!(
                        "slave node {s} of '{slave}': no segment of a master face of '{master}' covers its faces"
                    )));
                }
            }
            for c in 0..3 {
                let free: Vec<usize> = (0..ns)
                    .filter(|&j| !prescribed.contains(&(slave_nodes[j], c)))
                    .collect();
                let held: Vec<usize> = (0..ns).filter(|&j| prescribed.contains(&(slave_nodes[j], c))).collect();
                for &j in &held {
                    skipped.push((slave_nodes[j], c));
                }
                if free.is_empty() {
                    continue;
                }
                let nf = free.len();
                let nm = mnodes.len();
                let mut a = vec![0.0; nf * nf];
                let ncol = nm + held.len();
                let mut b = vec![0.0; nf * ncol];
                for (r, &j) in free.iter().enumerate() {
                    for (q, &k) in free.iter().enumerate() {
                        a[r * nf + q] = d[j * ns + k];
                    }
                    for q in 0..nm {
                        b[r * ncol + q] = m[j * nm + q];
                    }
                    for (q, &k) in held.iter().enumerate() {
                        b[r * ncol + nm + q] = -d[j * ns + k];
                    }
                }
                let x = solve_dense(&mut a, nf, &mut b, ncol)
                    .ok_or_else(|| tie_error(format!("the mortar matrix D of '{slave}' is singular")))?;
                for (r, &j) in free.iter().enumerate() {
                    let mut terms = Vec::new();
                    for (q, &a) in mnodes.iter().enumerate() {
                        let w = x[r * ncol + q];
                        if w != 0.0 {
                            terms.push((a, w));
                        }
                    }
                    for (q, &k) in held.iter().enumerate() {
                        let w = x[r * ncol + nm + q];
                        if w != 0.0 {
                            terms.push((slave_nodes[k], w));
                        }
                    }
                    rows.push((slave_nodes[j], c, terms));
                }
            }
            rows.sort_by_key(|r| (r.0, r.1));
        }
    }
    skipped.sort_unstable();
    Ok(Weights {
        rows,
        projections,
        skipped,
        tolerance,
        face_size,
    })
}

// Four-point Gauss-Legendre rule on [0, 1].
const G4_X: [f64; 4] = [
    0.069_431_844_202_973_71,
    0.330_009_478_207_571_9,
    0.669_990_521_792_428_1,
    0.930_568_155_797_026_3,
];
const G4_W: [f64; 4] = [
    0.173_927_422_568_726_9,
    0.326_072_577_431_273_1,
    0.326_072_577_431_273_1,
    0.173_927_422_568_726_9,
];

/// Clips the convex polygon `subject` by the convex counter-clockwise polygon `clip` (Sutherland-Hodgman).
fn clip_polygon(subject: &[[f64; 2]], clip: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut out: Vec<[f64; 2]> = subject.to_vec();
    let nc = clip.len();
    for e in 0..nc {
        if out.is_empty() {
            break;
        }
        let (a, b) = (clip[e], clip[(e + 1) % nc]);
        let side = |p: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
        let input = std::mem::take(&mut out);
        let n = input.len();
        for i in 0..n {
            let (p, q) = (input[i], input[(i + 1) % n]);
            let (sp, sq) = (side(p), side(q));
            if sp >= 0.0 {
                out.push(p);
            }
            if (sp >= 0.0) != (sq >= 0.0) {
                let t = sp / (sp - sq);
                out.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
            }
        }
    }
    out
}

fn signed_area(poly: &[[f64; 2]]) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (p, q) = (poly[i], poly[(i + 1) % n]);
            p[0] * q[1] - q[0] * p[1]
        })
        .sum::<f64>()
        / 2.0
}

/// The mortar matrices `D` (slave x slave, dense, row-major) and `M` (slave x master nodes), and the master nodes.
fn mortar_matrices(
    slave_faces: &[Face],
    slave_nodes: &[usize],
    masters: &[Face],
    buckets: &Buckets,
    tolerance: f64,
) -> Result<(Vec<f64>, Vec<f64>, Vec<usize>)> {
    let mnodes: Vec<usize> = masters
        .iter()
        .flat_map(|f| f.nodes.iter().copied())
        .collect::<BTreeSet<usize>>()
        .into_iter()
        .collect();
    let mindex: BTreeMap<usize, usize> = mnodes.iter().enumerate().map(|(i, &a)| (a, i)).collect();
    let sindex: BTreeMap<usize, usize> = slave_nodes.iter().enumerate().map(|(i, &a)| (a, i)).collect();
    let (ns, nm) = (slave_nodes.len(), mnodes.len());
    let mut d = vec![0.0; ns * ns];
    let mut m = vec![0.0; ns * nm];
    for sf in slave_faces {
        // Faces with a node outside the slave list (an excluded node) take part with the listed nodes only.
        let nrm = unit(sf.area_vector()?);
        let nc = sf.corners();
        let c: Vec3 = {
            let mut c = [0.0; 3];
            for x in &sf.x[..nc] {
                for i in 0..3 {
                    c[i] += x[i] / nc as f64;
                }
            }
            c
        };
        let e1 = unit({
            let t = sub(sf.x[1], sf.x[0]);
            let tn = dot(t, nrm);
            [t[0] - tn * nrm[0], t[1] - tn * nrm[1], t[2] - tn * nrm[2]]
        });
        let e2 = cross(nrm, e1);
        let to2 = |x: Vec3| {
            let r = sub(x, c);
            [dot(r, e1), dot(r, e2)]
        };
        let mut poly_s: Vec<[f64; 2]> = sf.x[..nc].iter().map(|&x| to2(x)).collect();
        if signed_area(&poly_s) < 0.0 {
            poly_s.reverse();
        }
        let area_s = signed_area(&poly_s);
        // Candidate master faces: those of the buckets the slave face's box touches.
        let (lo, hi) = sf.bbox();
        let cand = buckets.near_box(lo, hi);
        for &k in &cand {
            let mf = &masters[k];
            // Only faces near the slave plane.
            let mc = mf.corners();
            if mf.x[..mc].iter().all(|&x| dot(sub(x, c), nrm).abs() > tolerance) {
                continue;
            }
            let mut poly_m: Vec<[f64; 2]> = mf.x[..mc].iter().map(|&x| to2(x)).collect();
            if signed_area(&poly_m) < 0.0 {
                poly_m.reverse();
            }
            let q = clip_polygon(&poly_s, &poly_m);
            if q.len() < 3 || signed_area(&q) <= 1e-14 * area_s {
                continue;
            }
            for t in 1..q.len() - 1 {
                let (q0, q1, q2) = (q[0], q[t], q[t + 1]);
                let tri = [q0, q1, q2];
                let at = signed_area(&tri);
                if at <= 0.0 {
                    continue;
                }
                for (&s, &ws) in G4_X.iter().zip(&G4_W) {
                    for (&r, &wr) in G4_X.iter().zip(&G4_W) {
                        let (u, v) = (s * (1.0 - r), s * r);
                        let p2 = [
                            q0[0] + u * (q1[0] - q0[0]) + v * (q2[0] - q0[0]),
                            q0[1] + u * (q1[1] - q0[1]) + v * (q2[1] - q0[1]),
                        ];
                        let w = 2.0 * at * ws * wr * s;
                        let p = [
                            c[0] + p2[0] * e1[0] + p2[1] * e2[0],
                            c[1] + p2[0] * e1[1] + p2[1] * e2[1],
                            c[2] + p2[0] * e1[2] + p2[1] * e2[2],
                        ];
                        let us = sf.solve(p, Some((e1, e2)))?;
                        let um = mf.solve(p, Some((e1, e2)))?;
                        let (_, _, _, ns_f) = sf.eval(us)?;
                        let (_, _, _, nm_f) = mf.eval(um)?;
                        for (ja, &j) in sf.nodes.iter().enumerate() {
                            let Some(&jj) = sindex.get(&j) else { continue };
                            let wj = w * ns_f[ja];
                            for (ka, &kn) in sf.nodes.iter().enumerate() {
                                if let Some(&kk) = sindex.get(&kn) {
                                    d[jj * ns + kk] += wj * ns_f[ka];
                                }
                            }
                            for (aa, &an) in mf.nodes.iter().enumerate() {
                                m[jj * nm + mindex[&an]] += wj * nm_f[aa];
                            }
                        }
                    }
                }
            }
        }
    }
    Ok((d, m, mnodes))
}

/// Solves `A X = B` (`A` n x n, `B` n x m, row-major) by Gaussian elimination with partial pivoting; `None` if singular.
fn solve_dense(a: &mut [f64], n: usize, b: &mut [f64], m: usize) -> Option<Vec<f64>> {
    let scale = a.iter().fold(0.0f64, |s, v| s.max(v.abs()));
    for k in 0..n {
        let p = (k..n).max_by(|&i, &j| a[i * n + k].abs().total_cmp(&a[j * n + k].abs()))?;
        if a[p * n + k].abs() <= 1e-14 * scale {
            return None;
        }
        if p != k {
            for j in 0..n {
                a.swap(k * n + j, p * n + j);
            }
            for j in 0..m {
                b.swap(k * m + j, p * m + j);
            }
        }
        for i in k + 1..n {
            let f = a[i * n + k] / a[k * n + k];
            if f == 0.0 {
                continue;
            }
            for j in k..n {
                a[i * n + j] -= f * a[k * n + j];
            }
            for j in 0..m {
                b[i * m + j] -= f * b[k * m + j];
            }
        }
    }
    let mut x = vec![0.0; n * m];
    for i in (0..n).rev() {
        for j in 0..m {
            let mut s = b[i * m + j];
            for k in i + 1..n {
                s -= a[i * n + k] * x[k * m + j];
            }
            x[i * m + j] = s / a[i * n + i];
        }
    }
    Some(x)
}

/// The slave (node, component) pairs prescribed by the model's `Displacement` constraints.
pub(crate) fn prescribed_pairs(model: &SolidModel) -> BTreeSet<(usize, usize)> {
    let mut out = BTreeSet::new();
    for c in model.constraints() {
        if let Constraint::Displacement { set, component, .. } = c {
            if let Some(nodes) = model.mesh().node_set(set) {
                for &n in nodes {
                    out.insert((n, *component));
                }
            }
        }
    }
    out
}

/// The rows of a tie of the slave surface set `slave` to the master surface set `master` of `model` (ADR 0456 D1, D2).
/// A slave component prescribed by a `Displacement` constraint of the model gets no row of its own (add the tie after
/// the displacement constraints). Refuses a slave node farther than the tolerance from every master face
/// ([`FemError::TieGap`]) and a node on both surfaces.
pub fn tie(model: &SolidModel, slave: &str, master: &str, options: &TieOptions) -> Result<TieReport> {
    let prescribed = prescribed_pairs(model);
    let overlap = options.interference;
    if !(overlap >= 0.0 && overlap.is_finite()) {
        return Err(FemError::InvalidValue {
            key: "interference",
            reason: format!("tie interference {overlap} must not be negative"),
        });
    }
    let normals = if overlap > 0.0 {
        interference::normals(model.mesh(), slave, &prescribed)?
    } else {
        BTreeMap::new()
    };
    let w = weights(
        model.mesh(),
        slave,
        master,
        &|x| x,
        options,
        &prescribed,
        &BTreeSet::new(),
    )?;
    let dofs = model.dof_map();
    let mut constraints = Vec::with_capacity(w.rows.len());
    let mut terms = 0;
    for (s, c, ws) in &w.rows {
        let mut t = vec![LinearTerm::new(*s, *c, 1.0)];
        for &(a, coef) in ws {
            if dofs.equation(a, *c).is_none() {
                return Err(FemError::MissingComponent {
                    role: "tie",
                    node: a,
                    component: *c,
                    available: dofs.components(a),
                });
            }
            t.push(LinearTerm::new(a, *c, -coef));
        }
        terms += t.len();
        // ADR 1793 D1: no share of the held components, whose part of the normal is 0
        let value = normals.get(s).map_or(0.0, |n| -overlap * n[*c]);
        constraints.push(Constraint::linear(t, value));
    }
    Ok(TieReport {
        constraints,
        projections: w.projections,
        skipped: w.skipped,
        tolerance: w.tolerance,
        face_size: w.face_size,
        terms,
        normals,
    })
}

/// [`tie`], then adds its constraints to the model.
pub fn add_tie(model: &mut SolidModel, slave: &str, master: &str, options: &TieOptions) -> Result<TieReport> {
    let report = tie(model, slave, master, options)?;
    for c in &report.constraints {
        model.add_constraint(c.clone())?;
    }
    Ok(report)
}

/// The meshes side by side without merging any node: nodes and elements numbered part after part, every set renamed
/// `name.set`, block properties kept (ADR 0456 D1).
pub fn assemble_parts(parts: &[(&str, &SolidMesh)]) -> Result<SolidMesh> {
    let mut nodes = Vec::new();
    for (_, m) in parts {
        nodes.extend_from_slice(m.nodes());
    }
    let mut out = SolidMesh::new(nodes)?;
    let (mut node0, mut elem0) = (0usize, 0usize);
    for (name, m) in parts {
        for b in m.blocks() {
            let conn = b.connectivity().iter().map(|&n| n + node0).collect();
            let k = out.add_block(b.kind(), conn)?;
            if let Some(p) = b.property() {
                out.set_block_property(k, p.clone())?;
            }
        }
        for s in m.node_set_names() {
            let v = m.node_set(s).expect("listed").iter().map(|&n| n + node0).collect();
            out.add_node_set(&format!("{name}.{s}"), v)?;
        }
        for s in m.element_set_names() {
            let v = m.element_set(s).expect("listed").iter().map(|&e| e + elem0).collect();
            out.add_element_set(&format!("{name}.{s}"), v)?;
        }
        for s in m.surface_set_names() {
            let v = m
                .surface_set(s)
                .expect("listed")
                .iter()
                .map(|f| FaceRef {
                    element: f.element + elem0,
                    face: f.face,
                })
                .collect();
            out.add_surface_set(&format!("{name}.{s}"), v)?;
        }
        node0 += m.nodes().len();
        elem0 += m.n_elements();
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------------------------ joints

/// The rows making node `b` (six unknowns) follow the least-squares rigid motion of the solid nodes `set` (unit weights;
/// ADR 0456 arithmetic 4), in solved form.
pub fn coupling(model: &SolidModel, b: usize, set: &[usize]) -> Result<Vec<Constraint>> {
    let dofs = model.dof_map();
    let mesh = model.mesh();
    if b >= mesh.nodes().len() {
        return Err(FemError::MissingNode {
            role: "coupling",
            node: b,
            n_nodes: mesh.nodes().len(),
        });
    }
    if dofs.components(b) != 6 {
        return Err(tie_error(format!(
            "coupling node {b} has {} unknowns: a joint couples a beam or shell node (six unknowns)",
            dofs.components(b)
        )));
    }
    if set.is_empty() || set.contains(&b) {
        return Err(tie_error(format!(
            "coupling of node {b}: empty set or the node itself in it"
        )));
    }
    let xb = mesh.nodes()[b];
    let r: Vec<Vec3> = set.iter().map(|&i| sub(mesh.nodes()[i], xb)).collect();
    let ell = (r.iter().map(|v| dot(*v, *v)).sum::<f64>() / r.len() as f64).sqrt();
    let ell = if ell > 0.0 { ell } else { 1.0 };
    // A = sum B_i^T B_i in the scaled unknowns y = (t, ell theta), B_i = [I, -[r_i/ell]x].
    let cross_m = |v: Vec3| [[0.0, -v[2], v[1]], [v[2], 0.0, -v[0]], [-v[1], v[0], 0.0]];
    let mut a = [0.0f64; 36];
    let mut bt: Vec<[[f64; 3]; 6]> = Vec::with_capacity(set.len());
    for ri in &r {
        let rs = [ri[0] / ell, ri[1] / ell, ri[2] / ell];
        let x = cross_m(rs);
        // B (3 x 6) = [I, -X] with X = [r']x; B^T = [I; -X^T] = [I; X] (X skew): (B^T)_{3+k, c} = X_{k, c}.
        let mut btm = [[0.0; 3]; 6];
        for c in 0..3 {
            btm[c][c] = 1.0;
            for k in 0..3 {
                btm[3 + k][c] = x[k][c];
            }
        }
        let mut bm = [[0.0; 6]; 3];
        for c in 0..3 {
            for k in 0..6 {
                bm[c][k] = btm[k][c];
            }
        }
        for p in 0..6 {
            for q in 0..6 {
                a[6 * p + q] += (0..3).map(|c| btm[p][c] * bm[c][q]).sum::<f64>();
            }
        }
        bt.push(btm);
    }
    let eig = rcfd_linalg::eigen::symmetric_eigen(&a, 6).map_err(|e| FemError::Solver {
        solver: "symmetric_eigen",
        reason: e.to_string(),
    })?;
    let lmax = eig.values[5];
    let mut pinv = [0.0f64; 36];
    let mut null: Vec<[f64; 6]> = Vec::new();
    for k in 0..6 {
        let v = &eig.vectors[k];
        if eig.values[k] <= COUPLING_NULL_TOLERANCE * lmax {
            null.push([v[0], v[1], v[2], v[3], v[4], v[5]]);
        } else {
            for p in 0..6 {
                for q in 0..6 {
                    pinv[6 * p + q] += v[p] * v[q] / eig.values[k];
                }
            }
        }
    }
    if null.len() > 1 {
        return Err(tie_error(format!(
            "coupling of node {b}: the {} nodes leave {} rigid motions undetermined (a point set)",
            set.len(),
            null.len()
        )));
    }
    // Free components: pivot on the null basis (largest entry).
    let mut free: Vec<usize> = Vec::new();
    let mut k_dep = [[0.0f64; 6]; 6]; // K[d][f]: y_d += K y_f
    if let Some(nv) = null.first() {
        let f = (0..6)
            .max_by(|&i, &j| nv[i].abs().total_cmp(&nv[j].abs()))
            .expect("six entries");
        free.push(f);
        for d in 0..6 {
            if d != f {
                k_dep[d][f] = nv[d] / nv[f];
            }
        }
    }
    let scale = |k: usize| if k < 3 { 1.0 } else { ell };
    let mut out = Vec::new();
    for d in 0..6 {
        if free.contains(&d) {
            continue;
        }
        // H_d = pinv_d - sum_f K_df pinv_f; y_d = H_d . b + sum_f K_df y_f; x = y / scale.
        let mut h = [0.0f64; 6];
        for q in 0..6 {
            h[q] = pinv[6 * d + q];
            for &f in &free {
                h[q] -= k_dep[d][f] * pinv[6 * f + q];
            }
        }
        let mut terms = vec![LinearTerm::new(b, d, 1.0)];
        for &f in &free {
            let coef = k_dep[d][f] * scale(f) / scale(d);
            if coef.abs() > 1e-14 {
                terms.push(LinearTerm::new(b, f, -coef));
            }
        }
        for (i, &node) in set.iter().enumerate() {
            for c in 0..3 {
                let coef: f64 = (0..6).map(|q| h[q] * bt[i][q][c]).sum::<f64>() / scale(d);
                if coef.abs() > 1e-14 {
                    if dofs.equation(node, c).is_none() {
                        return Err(FemError::MissingComponent {
                            role: "coupling",
                            node,
                            component: c,
                            available: dofs.components(node),
                        });
                    }
                    terms.push(LinearTerm::new(node, c, -coef));
                }
            }
        }
        out.push(Constraint::linear(terms, 0.0));
    }
    Ok(out)
}

/// A beam node continuing a solid: the node follows the least-squares rigid motion of every node of the surface set
/// (ADR 0456 D3).
pub fn beam_to_solid(model: &SolidModel, beam_node: usize, surface: &str) -> Result<Vec<Constraint>> {
    let set = model.mesh().surface_set_nodes(surface)?;
    coupling(model, beam_node, &set)
}

/// The shell nodes of the node set `shell_nodes` continuing a solid: each follows the least-squares rigid motion of the
/// column of nodes of the surface set within `tolerance` of the line through it along its normal (the mean unit normal of
/// its shell elements), the rotation about the line left free (ADR 0456 D3). A node with fewer than two column nodes is
/// refused naming it.
pub fn shell_to_solid(model: &SolidModel, shell_nodes: &str, surface: &str, tolerance: f64) -> Result<Vec<Constraint>> {
    let mesh = model.mesh();
    let nodes = mesh.node_set(shell_nodes).ok_or_else(|| FemError::UnknownSet {
        kind: SetKind::Node,
        name: shell_nodes.to_string(),
    })?;
    let set = mesh.surface_set_nodes(surface)?;
    let mut normal: BTreeMap<usize, Vec3> = BTreeMap::new();
    for e in 0..mesh.n_elements() {
        step(e);
        let kind = mesh.element_kind(e);
        if !matches!(
            kind,
            crate::mesh::ElementKind::Shell4 | crate::mesh::ElementKind::Shell3
        ) {
            continue;
        }
        let en = mesh.element_nodes(e);
        let x: Vec<Vec3> = en.iter().map(|&n| mesh.nodes()[n]).collect();
        let nv = if x.len() == 4 {
            cross(sub(x[2], x[0]), sub(x[3], x[1]))
        } else {
            cross(sub(x[1], x[0]), sub(x[2], x[0]))
        };
        let nv = unit(nv);
        for &n in en {
            let acc = normal.entry(n).or_insert([0.0; 3]);
            for i in 0..3 {
                acc[i] += nv[i];
            }
        }
    }
    let mut out = Vec::new();
    for &s in nodes {
        let nv = normal
            .get(&s)
            .ok_or_else(|| tie_error(format!("node {s} of '{shell_nodes}' is not a shell node")))?;
        let nv = unit(*nv);
        let xs = mesh.nodes()[s];
        let column: Vec<usize> = set
            .iter()
            .copied()
            .filter(|&i| {
                let r = sub(mesh.nodes()[i], xs);
                let a = dot(r, nv);
                norm([r[0] - a * nv[0], r[1] - a * nv[1], r[2] - a * nv[2]]) <= tolerance
            })
            .collect();
        if column.len() < 2 {
            return Err(tie_error(format!(
                "shell node {s}: {} node(s) of '{surface}' within {tolerance:e} of its normal line (at least two needed)",
                column.len()
            )));
        }
        out.extend(coupling(model, s, &column)?);
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------------------------ consistent joints

/// How a joint couples its reference nodes to the faces of a solid (ADR 0460 D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum JointCoupling {
    /// The face field projected in L2 onto the reference motions (`min int |u_h - C y|^2 dA`): the solid nodes receive the
    /// consistent nodal forces of a traction in the space of the reference motions, a linear traction for a beam node
    /// (ADR 0460 arithmetic 2).
    Consistent,
    /// Every face node follows the reference motion at its own position (ADR 0460 arithmetic 3); holds the face's Poisson
    /// contraction when `nu > 0`.
    Rigid,
}

/// The reference motion at a point: the reference nodes (indices into the reference list) with their interpolation weights,
/// and the foot of the fibre through the point.
type Frame = (Vec<(usize, f64)>, Vec3);

fn check_reference(model: &SolidModel, node: usize) -> Result<()> {
    let n_nodes = model.mesh().nodes().len();
    if node >= n_nodes {
        return Err(FemError::MissingNode {
            role: "coupling",
            node,
            n_nodes,
        });
    }
    let comps = model.dof_map().components(node);
    if comps != 6 {
        return Err(tie_error(format!(
            "coupling node {node} has {comps} unknowns: a joint couples a beam or shell node (six unknowns)"
        )));
    }
    Ok(())
}

/// The integration points of a face: position, face functions, weight times `|x_u x x_v|` (ADR 0460 arithmetic 4).
fn face_points(face: &Face) -> Result<Vec<(Vec3, Vec<f64>, f64)>> {
    let mut out = Vec::with_capacity(16);
    for (&s, &ws) in G4_X.iter().zip(&G4_W) {
        for (&r, &wr) in G4_X.iter().zip(&G4_W) {
            let (uv, w) = if face.is_triangle() {
                ([s * (1.0 - r), s * r], ws * wr * s)
            } else {
                ([2.0 * s - 1.0, 2.0 * r - 1.0], 4.0 * ws * wr)
            };
            let (x, xu, xv, n) = face.eval(uv)?;
            out.push((x, n, w * norm(cross(xu, xv))));
        }
    }
    Ok(out)
}

/// One integration point of a joint: its face, the face functions, the weight, the frame weights and the fibre offset.
type JointPoint<'a> = (&'a Face, Vec<f64>, f64, Vec<(usize, f64)>, Vec3);

/// The rows of a joint between the reference nodes `refs` (six unknowns each) and the faces `faces`, the reference motion
/// at a point given by `frame` (ADR 0460 arithmetic 2 and 3), in solved form.
fn joint_rows(
    model: &SolidModel,
    refs: &[usize],
    faces: &[Face],
    frame: &dyn Fn(Vec3) -> Frame,
    coupling: JointCoupling,
) -> Result<Vec<Constraint>> {
    let dofs = model.dof_map();
    let mesh = model.mesh();
    let face_nodes: Vec<usize> = faces
        .iter()
        .flat_map(|f| f.nodes.iter().copied())
        .collect::<BTreeSet<usize>>()
        .into_iter()
        .collect();
    if face_nodes.is_empty() {
        return Err(tie_error("joint: the surface set has no face".to_string()));
    }
    if let Some(&b) = refs.iter().find(|b| face_nodes.contains(b)) {
        return Err(tie_error(format!("joint: reference node {b} is a node of the face")));
    }
    let need = |node: usize, c: usize| -> Result<()> {
        if dofs.equation(node, c).is_none() {
            return Err(FemError::MissingComponent {
                role: "coupling",
                node,
                component: c,
                available: dofs.components(node),
            });
        }
        Ok(())
    };
    let mut out = Vec::new();
    if coupling == JointCoupling::Rigid {
        for &i in &face_nodes {
            let x = mesh.nodes()[i];
            let (w, foot) = frame(x);
            let r = sub(x, foot);
            for c in 0..3 {
                need(i, c)?;
                let (j, k) = ((c + 1) % 3, (c + 2) % 3);
                let mut terms = vec![LinearTerm::new(i, c, 1.0)];
                for &(q, l) in &w {
                    if l == 0.0 {
                        continue;
                    }
                    terms.push(LinearTerm::new(refs[q], c, -l));
                    if r[k] != 0.0 {
                        terms.push(LinearTerm::new(refs[q], 3 + j, -l * r[k]));
                    }
                    if r[j] != 0.0 {
                        terms.push(LinearTerm::new(refs[q], 3 + k, l * r[j]));
                    }
                }
                out.push(Constraint::linear(terms, 0.0));
            }
        }
        return Ok(out);
    }
    // Consistent: A = int C^T C dA, G_i = int N_i C^T dA in the scaled unknowns y = (t, ell theta) per reference node.
    let index: BTreeMap<usize, usize> = face_nodes.iter().enumerate().map(|(k, &a)| (a, k)).collect();
    let mut points: Vec<JointPoint> = Vec::new();
    for f in faces {
        for (x, n, w) in face_points(f)? {
            let (fw, foot) = frame(x);
            points.push((f, n, w, fw, sub(x, foot)));
        }
    }
    let (s2, sw) = points
        .iter()
        .fold((0.0, 0.0), |(a, b), p| (a + p.2 * dot(p.4, p.4), b + p.2));
    let ell = if s2 > 0.0 && sw > 0.0 { (s2 / sw).sqrt() } else { 1.0 };
    let nd = 6 * refs.len();
    let mut a = vec![0.0f64; nd * nd];
    let mut g = vec![0.0f64; face_nodes.len() * nd * 3]; // g[(i nd + q) 3 + c]
    for (f, n, w, fw, r) in &points {
        // C (3 x nd): for each (q, l), l [I, -[r/ell]x] in the columns 6q..6q+6; column theta_c is -[r/ell]x e_c.
        let rs = [r[0] / ell, r[1] / ell, r[2] / ell];
        let x = [[0.0, -rs[2], rs[1]], [rs[2], 0.0, -rs[0]], [-rs[1], rs[0], 0.0]];
        let mut cols: Vec<(usize, [f64; 3])> = Vec::with_capacity(12);
        for &(q, l) in fw {
            if l == 0.0 {
                continue;
            }
            for c in 0..3 {
                let mut e = [0.0; 3];
                e[c] = l;
                cols.push((6 * q + c, e));
                cols.push((6 * q + 3 + c, [-l * x[0][c], -l * x[1][c], -l * x[2][c]]));
            }
        }
        for &(p, cp) in &cols {
            for &(q, cq) in &cols {
                a[p * nd + q] += w * dot(cp, cq);
            }
        }
        for (k, &node) in f.nodes.iter().enumerate() {
            let i = index[&node];
            let wn = w * n[k];
            for &(q, cq) in &cols {
                for c in 0..3 {
                    g[(i * nd + q) * 3 + c] += wn * cq[c];
                }
            }
        }
    }
    let eig = rcfd_linalg::eigen::symmetric_eigen(&a, nd).map_err(|e| FemError::Solver {
        solver: "symmetric_eigen",
        reason: e.to_string(),
    })?;
    let lmax = eig.values[nd - 1];
    let mut pinv = vec![0.0f64; nd * nd];
    let mut null: Vec<Vec<f64>> = Vec::new();
    for k in 0..nd {
        let v = &eig.vectors[k];
        if eig.values[k] <= COUPLING_NULL_TOLERANCE * lmax {
            null.push(v[..nd].to_vec());
        } else {
            for p in 0..nd {
                for q in 0..nd {
                    pinv[p * nd + q] += v[p] * v[q] / eig.values[k];
                }
            }
        }
    }
    if null.len() > refs.len() {
        return Err(tie_error(format!(
            "joint of nodes {refs:?}: the face leaves {} reference motions undetermined (at most one per node)",
            null.len()
        )));
    }
    // Free components by complete pivoting on the null basis (Gauss-Jordan): null[s][free[t]] = delta_st afterwards.
    let m = null.len();
    let mut free: Vec<usize> = Vec::with_capacity(m);
    for s in 0..m {
        let (mut best, mut col, mut row) = (-1.0f64, s, 0usize);
        for (c, v) in null.iter().enumerate().skip(s) {
            for (p, &e) in v.iter().enumerate() {
                if !free.contains(&p) && e.abs() > best {
                    (best, col, row) = (e.abs(), c, p);
                }
            }
        }
        null.swap(s, col);
        let piv = null[s][row];
        for e in null[s].iter_mut() {
            *e /= piv;
        }
        let pivot_col = null[s].clone();
        for (c, v) in null.iter_mut().enumerate() {
            if c != s {
                let f = v[row];
                if f != 0.0 {
                    for p in 0..nd {
                        v[p] -= f * pivot_col[p];
                    }
                }
            }
        }
        free.push(row);
    }
    let scale = |k: usize| if k % 6 < 3 { 1.0 } else { ell };
    for d in 0..nd {
        if free.contains(&d) {
            continue;
        }
        // y_d = H_d . b + sum_s K_ds y_free[s], K_ds = null[s][d], H_d = pinv_d - sum_s K_ds pinv_free[s].
        let kd: Vec<f64> = (0..m).map(|s| null[s][d]).collect();
        let mut h = pinv[d * nd..(d + 1) * nd].to_vec();
        for (s, &f) in free.iter().enumerate() {
            for q in 0..nd {
                h[q] -= kd[s] * pinv[f * nd + q];
            }
        }
        let mut terms = vec![LinearTerm::new(refs[d / 6], d % 6, 1.0)];
        for (s, &f) in free.iter().enumerate() {
            let coef = kd[s] * scale(f) / scale(d);
            if coef.abs() > 1e-14 {
                terms.push(LinearTerm::new(refs[f / 6], f % 6, -coef));
            }
        }
        for (i, &node) in face_nodes.iter().enumerate() {
            for c in 0..3 {
                let coef: f64 = (0..nd).map(|q| h[q] * g[(i * nd + q) * 3 + c]).sum::<f64>() / scale(d);
                if coef.abs() > 1e-14 {
                    need(node, c)?;
                    terms.push(LinearTerm::new(node, c, -coef));
                }
            }
        }
        out.push(Constraint::linear(terms, 0.0));
    }
    Ok(out)
}

/// A beam node continuing a solid, coupled to the faces of the surface set by `coupling` (ADR 0460 D1): the reference
/// motion at a face point `x` is `u_b + theta_b x (x - x_b)`.
pub fn beam_to_solid_with(
    model: &SolidModel,
    beam_node: usize,
    surface: &str,
    coupling: JointCoupling,
) -> Result<Vec<Constraint>> {
    check_reference(model, beam_node)?;
    let faces = faces_of(model.mesh(), surface, &|x| x)?;
    let xb = model.mesh().nodes()[beam_node];
    joint_rows(model, &[beam_node], &faces, &|_| (vec![(0, 1.0)], xb), coupling)
}

/// The edge of the shell nodes of the node set `shell_nodes` (the segments of the Shell4 and Shell3 element edges with both
/// nodes in the set) continuing a solid, coupled to the faces of the surface set by `coupling` (ADR 0460 D1): the reference
/// motion at a face point `x` with its foot `p` on the nearest segment `(k, l)` is the edge interpolation
/// `sum_j L_j (u_j + theta_j x (x - p))`. Every face node takes part; the drilling rotations left undetermined by the face
/// stay free.
pub fn shell_to_solid_with(
    model: &SolidModel,
    shell_nodes: &str,
    surface: &str,
    coupling: JointCoupling,
) -> Result<Vec<Constraint>> {
    let mesh = model.mesh();
    let set = mesh.node_set(shell_nodes).ok_or_else(|| FemError::UnknownSet {
        kind: SetKind::Node,
        name: shell_nodes.to_string(),
    })?;
    let refs: Vec<usize> = set.iter().copied().collect::<BTreeSet<usize>>().into_iter().collect();
    for &r in &refs {
        check_reference(model, r)?;
    }
    let local: BTreeMap<usize, usize> = refs.iter().enumerate().map(|(k, &a)| (a, k)).collect();
    let mut segments: BTreeSet<(usize, usize)> = BTreeSet::new();
    for e in 0..mesh.n_elements() {
        step(e);
        if !matches!(
            mesh.element_kind(e),
            crate::mesh::ElementKind::Shell4 | crate::mesh::ElementKind::Shell3
        ) {
            continue;
        }
        let en = mesh.element_nodes(e);
        for k in 0..en.len() {
            let (p, q) = (en[k], en[(k + 1) % en.len()]);
            if let (Some(&a), Some(&b)) = (local.get(&p), local.get(&q)) {
                segments.insert((a.min(b), a.max(b)));
            }
        }
    }
    if segments.is_empty() {
        return Err(tie_error(format!(
            "shell edge '{shell_nodes}': no shell element edge with both nodes in the set"
        )));
    }
    for (k, &r) in refs.iter().enumerate() {
        if !segments.iter().any(|&(a, b)| a == k || b == k) {
            return Err(tie_error(format!(
                "shell edge '{shell_nodes}': node {r} is on no edge segment of the set"
            )));
        }
    }
    let segments: Vec<(usize, usize)> = segments.into_iter().collect();
    let xr: Vec<Vec3> = refs.iter().map(|&r| mesh.nodes()[r]).collect();
    let frame = |x: Vec3| -> Frame {
        let mut best = (f64::INFINITY, 0usize, 0.0f64, [0.0; 3]);
        for (s, &(a, b)) in segments.iter().enumerate() {
            let d = sub(xr[b], xr[a]);
            let lam = (dot(sub(x, xr[a]), d) / dot(d, d)).clamp(0.0, 1.0);
            let p = [xr[a][0] + lam * d[0], xr[a][1] + lam * d[1], xr[a][2] + lam * d[2]];
            let dist = distance(x, p);
            if dist < best.0 {
                best = (dist, s, lam, p);
            }
        }
        let (a, b) = segments[best.1];
        (vec![(a, 1.0 - best.2), (b, best.2)], best.3)
    };
    let faces = faces_of(mesh, surface, &|x| x)?;
    joint_rows(model, &refs, &faces, &frame, coupling)
}
