//! Local remeshing of a tetrahedral mesh during a run (F-247, ADR 0215).
//!
//! The mesh is bounded by axis-aligned planes (the sides of a box); a plane can move (a piston) and carries the points
//! that lie on it, and those of a band behind it in proportion ([`TetRemesher::move_plane_with_band`]). After each motion [`TetRemesher::needs_event`] checks the cells and edges; an event repairs what the
//! motion degraded with local operators (edge split, edge collapse, edge removal, 2-3 flip, point relocation). Every
//! operator is checked for validity (a positively oriented, conforming tiling of the same region, with its boundary faces
//! on the planes) and is followed by a conservative remap: the cells it removes give their totals to the cells it makes
//! in proportion to the intersection volumes. An event returns, for every cell after it, its sources in the cells before
//! it ([`RemeshChange`]), so [`remap`] carries cell totals (mass, momentum, energy, volume) over to round-off.
//!
//! shortcut: axis-aligned planar boundaries, one uniform target size, cell-average (first-order) remap; no face-flux map.

use crate::mesh::{Mesh, PatchKind};
use crate::predicates::orient3d;
use crate::surface::TriSurface;
use crate::tetmesh::{cell_volume_sum, OutputCheck, TetMesh, TetReport};
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, unit, Vec3};
use rcfd_core::{Error, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Outward-oriented faces of a positively oriented tetrahedron, indexed by the opposite vertex.
const FACE: [[usize; 3]; 4] = [[1, 2, 3], [0, 3, 2], [0, 1, 3], [0, 2, 1]];
/// The six edges of a tetrahedron.
const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
const NONE: usize = usize::MAX;

fn merr<T>(m: impl Into<String>) -> Result<T> {
    Err(Error::Mesh(m.into()))
}

/// A boundary plane `x[axis] = value` with the name of the patch of its faces.
#[derive(Debug, Clone, PartialEq)]
pub struct AxisPlane {
    /// Patch name of the faces on the plane.
    pub name: String,
    /// Coordinate axis fixed by the plane (0, 1 or 2).
    pub axis: usize,
    /// Coordinate value.
    pub value: f64,
}

/// The six sides of the box `[lo, hi]`, in the order `xmin`, `xmax`, `ymin`, `ymax`, `zmin`, `zmax`.
pub fn box_planes(lo: Vec3, hi: Vec3) -> Vec<AxisPlane> {
    let names = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
    (0..6)
        .map(|k| AxisPlane {
            name: names[k].to_string(),
            axis: k / 2,
            value: if k % 2 == 0 { lo[k / 2] } else { hi[k / 2] },
        })
        .collect()
}

/// Thresholds of the trigger and of the event procedure (ADR 0215 M7 and S1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RemeshSettings {
    /// Edges shorter than this trigger an event and are collapsed.
    pub l_min: f64,
    /// Edges longer than this trigger an event and are split.
    pub l_max: f64,
    /// A cell with a mean ratio below this triggers an event.
    pub q_trigger: f64,
    /// Cells with a mean ratio below this are improved during an event.
    pub q_good: f64,
    /// A collapse of a short edge keeps the smallest mean ratio of its cells at least `min(q_collapse, before)`.
    pub q_collapse: f64,
    /// A split of a long edge keeps the smallest mean ratio of its cells at least `min(q_split, before)`.
    pub q_split: f64,
    /// Largest number of passes of an event.
    pub max_passes: usize,
    /// Largest ring of an edge removal.
    pub max_ring: usize,
    /// An improvement collapse is refused for length only by the edges it makes (ADR 1243 D1); `false` is ADR 0215
    /// amendment 2, every edge of its new cells.
    pub collapse_made_edges: bool,
    /// A long edge on two planes (a box-edge line) whose midpoint split is refused is split with a point beside it absorbed,
    /// or else at a point of the line clear of the points beside it (ADR 1449 D1, D1b); `false` is ADR 0215 M7.
    pub absorbing_split: bool,
}

impl RemeshSettings {
    /// The registered values for the target edge length `h0` (ADR 0215 S1).
    pub fn for_size(h0: f64) -> Self {
        RemeshSettings {
            l_min: 0.5 * h0,
            l_max: 2.0 * h0,
            q_trigger: 0.3,
            q_good: 0.4,
            q_collapse: 0.3,
            q_split: 0.25,
            max_passes: 10,
            max_ring: 7,
            collapse_made_edges: false,
            absorbing_split: false,
        }
    }
}

/// Operators applied in an event.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OpCounts {
    /// Edge splits.
    pub splits: usize,
    /// Edge collapses.
    pub collapses: usize,
    /// Edge removals (3-2 flips and larger rings).
    pub removals: usize,
    /// 2-3 flips.
    pub flips: usize,
    /// Point relocations.
    pub relocations: usize,
}

impl OpCounts {
    /// All operators.
    pub fn total(&self) -> usize {
        self.splits + self.collapses + self.removals + self.flips + self.relocations
    }
}

/// What an event did (ADR 0215 M6).
#[derive(Debug, Clone)]
pub struct RemeshChange {
    /// `sources[new_cell] = [(old_cell, fraction)]`: the fraction of every old cell's total that the new cell receives;
    /// the fractions of every old cell sum to one.
    pub sources: Vec<Vec<(usize, f64)>>,
    /// Operators applied.
    pub ops: OpCounts,
    /// Cells before the event that are not in the mesh after it.
    pub removed: usize,
    /// Cells after the event that were not in the mesh before it.
    pub created: usize,
    /// Smallest corner of the bounding box of the points of every cell removed or made by an operator.
    pub lo: Vec3,
    /// Largest corner of that box.
    pub hi: Vec3,
    /// Largest raw mismatch of the intersection volumes against the cell volumes over the operators (relative).
    pub mismatch: f64,
    /// The numbers of the step's output check (ADR 0236); `Some` for every change returned by [`TetRemesher::event`].
    pub check: Option<StepCheck>,
}

/// The numbers measured by the output check of a remeshing step on an accepted output (ADR 0236).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepCheck {
    /// [`TetMesh::check_output`] on the output with the surface of its free faces ((A) and (B)).
    pub output: OutputCheck,
    /// Sum of the cell volumes of the step's input.
    pub volume_before: f64,
    /// Sum of the cell volumes of the step's output.
    pub volume_after: f64,
    /// `volume_after - volume_before` ((D)).
    pub volume_difference: f64,
    /// Rounding bound on that difference for two meshes of the same region (ADR 0236 (D)).
    pub volume_bound: f64,
}

/// The mesh an event would leave, before it is checked and committed.
struct Output {
    points: Vec<Vec3>,
    on: Vec<u32>,
    cells: Vec<[usize; 4]>,
    planes: Vec<AxisPlane>,
}

/// The free faces (faces of exactly one cell) in the outward orientation of their cell, with that cell: cells in index order,
/// then their faces in the order of `FACE`.
fn free_faces(cells: &[[usize; 4]]) -> Vec<([usize; 3], usize)> {
    let mut count: HashMap<[usize; 3], u32> = HashMap::with_capacity(4 * cells.len());
    for c in cells {
        for f in FACE {
            *count.entry(sorted3([c[f[0]], c[f[1]], c[f[2]]])).or_insert(0) += 1;
        }
    }
    let mut out = Vec::new();
    for (ci, c) in cells.iter().enumerate() {
        for f in FACE {
            let lp = [c[f[0]], c[f[1]], c[f[2]]];
            if count.get(&sorted3(lp)) == Some(&1) {
                out.push((lp, ci));
            }
        }
    }
    out
}

fn face_centroid(points: &[Vec3], f: &[usize; 3]) -> String {
    let x = scale(add(add(points[f[0]], points[f[1]]), points[f[2]]), 1.0 / 3.0);
    format!("({:.6e}, {:.6e}, {:.6e})", x[0], x[1], x[2])
}

/// The tetrahedral mesh of `points` and `cells` with the surface of its free faces (ADR 0236).
fn tet_mesh_of(points: &[Vec3], cells: &[[usize; 4]], faces: &[([usize; 3], usize)]) -> TetMesh {
    TetMesh {
        points: points.to_vec(),
        cells: cells.to_vec(),
        surface: TriSurface::new(points.to_vec(), faces.iter().map(|f| f.0).collect()),
        report: TetReport::default(),
    }
}

/// (A) to (C) of ADR 0236: [`TetMesh::check_output`] on the free-face surface, then every free face on its plane exactly.
/// `what` names the step in the error.
fn check_cells(
    points: &[Vec3],
    on: &[u32],
    cells: &[[usize; 4]],
    planes: &[AxisPlane],
    what: &dyn Fn() -> String,
) -> Result<OutputCheck> {
    let faces = free_faces(cells);
    let out = tet_mesh_of(points, cells, &faces).check_output().map_err(|e| {
        let m = match e {
            Error::Mesh(s) => s,
            other => other.to_string(),
        };
        Error::Mesh(format!("remesh output check: {}: {m}", what()))
    })?;
    for (lp, ci) in &faces {
        let m = on[lp[0]] & on[lp[1]] & on[lp[2]];
        if m == 0 {
            return merr(format!(
                "remesh output check: {}: the free face {lp:?} of cell {ci} at {} lies on no plane",
                what(),
                face_centroid(points, lp)
            ));
        }
        let k = m.trailing_zeros() as usize;
        let Some(pl) = planes.get(k) else {
            return merr(format!(
                "remesh output check: {}: the free face {lp:?} of cell {ci} at {} has the mask of a plane {k} that does not exist",
                what(),
                face_centroid(points, lp)
            ));
        };
        if lp.iter().any(|&v| points[v][pl.axis] != pl.value) {
            return merr(format!(
                "remesh output check: {}: the free face {lp:?} of cell {ci} at {} is not exactly on the plane {} (x[{}] = {:e})",
                what(),
                face_centroid(points, lp),
                pl.name,
                pl.axis,
                pl.value
            ));
        }
    }
    Ok(out)
}

impl Output {
    /// The step check of ADR 0236: (A) to (C) on the output, then (D) its volume against the input's.
    fn check(&self, change: &RemeshChange, volume_before: f64, perm_before: f64) -> Result<StepCheck> {
        let what = || {
            format!(
                "an event of {:?} touching ({:.6e}, {:.6e}, {:.6e}) to ({:.6e}, {:.6e}, {:.6e})",
                change.ops, change.lo[0], change.lo[1], change.lo[2], change.hi[0], change.hi[1], change.hi[2]
            )
        };
        let output = check_cells(&self.points, &self.on, &self.cells, &self.planes, &what)?;
        let (volume_after, perm_after) = cell_volume_sum(&self.points, &self.cells);
        let volume_difference = volume_after - volume_before;
        let volume_bound = 8.0 * f64::EPSILON * (perm_before + perm_after) / 6.0;
        if volume_difference.is_nan() || volume_difference.abs() > volume_bound {
            return merr(format!(
                "remesh output check: {}: the cell volumes sum to {volume_after:.15e} after the event but to \
                 {volume_before:.15e} before it (difference {volume_difference:.3e}, rounding bound {volume_bound:.3e}): \
                 the event changed the region",
                what()
            ));
        }
        Ok(StepCheck {
            output,
            volume_before,
            volume_after,
            volume_difference,
            volume_bound,
        })
    }
}

fn signed_volume(p: &[Vec3; 4]) -> f64 {
    dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), sub(p[3], p[0])) / 6.0
}

/// Mean ratio of a tetrahedron, `12 (3 |V|)^(2/3) / sum_e l_e^2` with the sign of the signed volume `V`: 1 for the
/// regular tetrahedron, 0 for a degenerate one, negative for an inverted one (ADR 0215 M2).
pub fn mean_ratio(p: &[Vec3; 4]) -> f64 {
    let v = signed_volume(p);
    let mut s = 0.0;
    for (i, j) in EDGES {
        let d = sub(p[i], p[j]);
        s += dot(d, d);
    }
    if s <= 0.0 {
        return 0.0;
    }
    let q = 12.0 * (3.0 * v.abs()).powf(2.0 / 3.0) / s;
    if v < 0.0 {
        -q
    } else {
        q
    }
}

/// Clip a convex polyhedron (outward-oriented face loops) to the half-space `n . x <= d` (`n` a unit vector).
pub(crate) fn clip(faces: Vec<Vec<Vec3>>, n: Vec3, d: f64, tol: f64) -> Vec<Vec<Vec3>> {
    let s = |p: Vec3| dot(n, p) - d;
    let (mut any_out, mut any_in) = (false, false);
    for f in &faces {
        for &p in f {
            let x = s(p);
            if x > tol {
                any_out = true;
            } else if x < -tol {
                any_in = true;
            }
        }
    }
    if !any_out {
        return faces;
    }
    if !any_in {
        return Vec::new();
    }
    let mut kept = Vec::with_capacity(faces.len() + 1);
    let mut cap: Vec<Vec3> = Vec::new();
    for f in &faces {
        let m = f.len();
        let mut poly = Vec::with_capacity(m + 2);
        for i in 0..m {
            let (p, q) = (f[i], f[(i + 1) % m]);
            let (sp, sq) = (s(p), s(q));
            if sp <= tol {
                poly.push(p);
                if sp >= -tol {
                    cap.push(p);
                }
            }
            if (sp < -tol && sq > tol) || (sp > tol && sq < -tol) {
                let x = add(p, scale(sub(q, p), sp / (sp - sq)));
                poly.push(x);
                cap.push(x);
            }
        }
        if poly.len() >= 3 {
            kept.push(poly);
        }
    }
    let mut pts: Vec<Vec3> = Vec::new();
    for p in cap {
        if !pts.iter().any(|q| norm(sub(*q, p)) <= tol) {
            pts.push(p);
        }
    }
    if pts.len() >= 3 {
        let c = scale(pts.iter().fold([0.0; 3], |acc, p| add(acc, *p)), 1.0 / pts.len() as f64);
        let e = if n[0].abs() <= n[1].abs() && n[0].abs() <= n[2].abs() {
            [1.0, 0.0, 0.0]
        } else if n[1].abs() <= n[2].abs() {
            [0.0, 1.0, 0.0]
        } else {
            [0.0, 0.0, 1.0]
        };
        // (u, v, n) right-handed: increasing angle is counter-clockwise seen from +n, the outward side of the cap
        let u = unit(cross(n, e));
        let v = cross(n, u);
        let mut ang: Vec<(f64, Vec3)> = pts
            .iter()
            .map(|&p| {
                let r = sub(p, c);
                (dot(r, v).atan2(dot(r, u)), p)
            })
            .collect();
        ang.sort_by(|x, y| x.0.total_cmp(&y.0));
        kept.push(ang.into_iter().map(|x| x.1).collect());
    }
    kept
}

/// Volume of a closed polyhedron given by outward-oriented face loops (divergence theorem).
fn polyhedron_volume(faces: &[Vec<Vec3>]) -> f64 {
    let r = faces[0][0];
    let mut v = 0.0;
    for f in faces {
        for i in 1..f.len().saturating_sub(1) {
            v += dot(sub(f[0], r), cross(sub(f[i], r), sub(f[i + 1], r)));
        }
    }
    v / 6.0
}

/// Volume of the intersection of two positively oriented tetrahedra: `b` clipped by the four half-spaces of `a`
/// (ADR 0215 M5); zero for disjoint bounding boxes.
pub fn tet_intersection_volume(a: &[Vec3; 4], b: &[Vec3; 4]) -> f64 {
    let mut ext: f64 = 0.0;
    for d in 0..3 {
        let (mut alo, mut ahi, mut blo, mut bhi) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for k in 0..4 {
            alo = alo.min(a[k][d]);
            ahi = ahi.max(a[k][d]);
            blo = blo.min(b[k][d]);
            bhi = bhi.max(b[k][d]);
        }
        if ahi <= blo || bhi <= alo {
            return 0.0;
        }
        ext = ext.max(ahi - alo).max(bhi - blo);
    }
    let tol = 1e-13 * ext;
    let mut faces: Vec<Vec<Vec3>> = FACE.iter().map(|f| vec![b[f[0]], b[f[1]], b[f[2]]]).collect();
    for plane in FACE.iter() {
        let n = cross(sub(a[plane[1]], a[plane[0]]), sub(a[plane[2]], a[plane[0]]));
        let l = norm(n);
        if l <= 0.0 {
            return 0.0;
        }
        let n = scale(n, 1.0 / l);
        faces = clip(faces, n, dot(n, a[plane[0]]), tol);
        if faces.is_empty() {
            return 0.0;
        }
    }
    polyhedron_volume(&faces)
}

/// Carry cell densities `u` (per unit volume) through an event: new total `= sum fraction * old total`, divided by the
/// new cell volume. Cell totals are conserved to round-off.
pub fn remap<const N: usize>(change: &RemeshChange, u: &[[f64; N]], old_vol: &[f64], new_vol: &[f64]) -> Vec<[f64; N]> {
    change
        .sources
        .iter()
        .zip(new_vol)
        .map(|(src, v)| {
            let mut t = [0.0; N];
            for &(o, w) in src {
                for k in 0..N {
                    t[k] += w * old_vol[o] * u[o][k];
                }
            }
            t.map(|x| x / v)
        })
        .collect()
}

fn sorted3(a: [usize; 3]) -> [usize; 3] {
    let mut k = a;
    k.sort_unstable();
    k
}

/// Whether `q` beats the best so far (strictly larger; the first of equals is kept).
fn beats<T>(best: &Option<(f64, T)>, q: f64) -> bool {
    match best {
        None => true,
        Some((b, _)) => q > *b,
    }
}

/// The loop rotated so that its smallest index comes first (same orientation).
fn canonical(a: [usize; 3]) -> [usize; 3] {
    if a[0] <= a[1] && a[0] <= a[2] {
        a
    } else if a[1] <= a[2] {
        [a[1], a[2], a[0]]
    } else {
        [a[2], a[0], a[1]]
    }
}

/// A tetrahedral mesh bounded by axis-aligned planes, with local remeshing (ADR 0215).
#[derive(Debug, Clone)]
pub struct TetRemesher {
    points: Vec<Vec3>,
    on: Vec<u32>,
    cells: Vec<[usize; 4]>,
    planes: Vec<AxisPlane>,
    settings: RemeshSettings,
}

impl TetRemesher {
    /// A mesh of positively oriented cells (`orient3d > 0`) over `points`, bounded by `planes` (at most 32). A point lies
    /// on a plane when its coordinate equals the plane's value exactly; every boundary face must lie on a plane.
    pub fn new(
        points: Vec<Vec3>,
        cells: Vec<[usize; 4]>,
        planes: Vec<AxisPlane>,
        settings: RemeshSettings,
    ) -> Result<Self> {
        if planes.len() > 32 || planes.iter().any(|p| p.axis > 2) {
            return merr("remesh: at most 32 planes, each with an axis 0, 1 or 2");
        }
        for (i, c) in cells.iter().enumerate() {
            if c.iter().any(|&v| v >= points.len()) {
                return merr(format!("remesh: cell {i} refers to a point out of range"));
            }
            if orient3d(points[c[0]], points[c[1]], points[c[2]], points[c[3]]) <= 0 {
                return merr(format!("remesh: cell {i} is not positively oriented"));
            }
        }
        let on = points
            .iter()
            .map(|p| {
                planes
                    .iter()
                    .enumerate()
                    .filter(|(_, pl)| p[pl.axis] == pl.value)
                    .fold(0u32, |m, (k, _)| m | (1 << k))
            })
            .collect();
        let r = TetRemesher {
            points,
            on,
            cells,
            planes,
            settings,
        };
        r.mesh()?;
        Ok(r)
    }

    /// From the output of [`crate::tetmesh::tetrahedralize`].
    pub fn from_tet_mesh(tm: &TetMesh, planes: Vec<AxisPlane>, settings: RemeshSettings) -> Result<Self> {
        Self::new(tm.points.clone(), tm.cells.clone(), planes, settings)
    }

    /// Point coordinates.
    pub fn points(&self) -> &[Vec3] {
        &self.points
    }

    /// Cells as four point indices (positively oriented); cell `i` is cell `i` of [`Self::mesh`].
    pub fn cells(&self) -> &[[usize; 4]] {
        &self.cells
    }

    /// The boundary planes.
    pub fn planes(&self) -> &[AxisPlane] {
        &self.planes
    }

    /// The thresholds.
    pub fn settings(&self) -> &RemeshSettings {
        &self.settings
    }

    /// Index of the plane with the given patch name.
    pub fn plane_index(&self, name: &str) -> Option<usize> {
        self.planes.iter().position(|p| p.name == name)
    }

    /// Move plane `k` to `value`, with the points on it; the other points do not move.
    pub fn set_plane(&mut self, k: usize, value: f64) -> Result<()> {
        if k >= self.planes.len() || !value.is_finite() {
            return merr("remesh: set_plane needs a plane index and a finite value");
        }
        let axis = self.planes[k].axis;
        for (p, &m) in self.points.iter_mut().zip(&self.on) {
            if m & (1 << k) != 0 {
                p[axis] = value;
            }
        }
        self.planes[k].value = value;
        Ok(())
    }

    /// Move plane `k` to `value` with the points on it, and the points within `w` of it on its inner side in proportion
    /// (ADR 0215 amendment 2): a point at the distance `d < w` before the move goes along the plane's axis by
    /// `(value - old) (1 - d / w)`. Points on a plane of the same axis do not move. The map is monotone along the axis, so for
    /// a move smaller than `w` no point overtakes another and the motion alone inverts no cell.
    pub fn move_plane_with_band(&mut self, k: usize, value: f64, w: f64) -> Result<()> {
        if k >= self.planes.len()
            || !value.is_finite()
            || w.is_nan()
            || w <= 0.0
            || (value - self.planes[k].value).abs() >= w
        {
            return merr(
                "remesh: move_plane_with_band needs a plane index, a finite value and a band wider than the move",
            );
        }
        let axis = self.planes[k].axis;
        let old = self.planes[k].value;
        let mean = self.points.iter().map(|p| p[axis]).sum::<f64>() / self.points.len().max(1) as f64;
        let inward = if mean < old { -1.0 } else { 1.0 };
        let delta = value - old;
        let parallel = self
            .planes
            .iter()
            .enumerate()
            .filter(|(_, pl)| pl.axis == axis)
            .fold(0u32, |m, (j, _)| m | (1 << j));
        for (p, &m) in self.points.iter_mut().zip(&self.on) {
            if m & (1 << k) != 0 {
                p[axis] = value;
            } else if m & parallel == 0 {
                let d = (p[axis] - old) * inward;
                if d > 0.0 && d < w {
                    p[axis] += delta * (1.0 - d / w);
                }
            }
        }
        self.planes[k].value = value;
        Ok(())
    }

    /// The solver mesh: internal faces ordered by (owner, neighbour), boundary faces by patch in the plane order and then by
    /// (owner, local face); every patch a wall. The face order depends on the cells only, so the mesh of a moved state has
    /// the faces of the unmoved one in the same order.
    pub fn mesh(&self) -> Result<Mesh> {
        let mut map: HashMap<[usize; 3], (usize, usize, [usize; 3], usize)> =
            HashMap::with_capacity(4 * self.cells.len());
        for (ci, c) in self.cells.iter().enumerate() {
            for (li, f) in FACE.iter().enumerate() {
                let lp = [c[f[0]], c[f[1]], c[f[2]]];
                match map.get_mut(&sorted3(lp)) {
                    None => {
                        map.insert(sorted3(lp), (ci, li, lp, NONE));
                    }
                    Some(e) => {
                        if e.3 != NONE {
                            return merr("remesh: a face is shared by more than two cells");
                        }
                        e.3 = ci;
                    }
                }
            }
        }
        let mut internal: Vec<(usize, usize, [usize; 3])> = Vec::new();
        let mut bnd: Vec<Vec<(usize, usize, [usize; 3])>> = vec![Vec::new(); self.planes.len()];
        for e in map.values() {
            if e.3 != NONE {
                internal.push((e.0, e.3, e.2));
            } else {
                let m = self.on[e.2[0]] & self.on[e.2[1]] & self.on[e.2[2]];
                if m == 0 {
                    return merr(format!("remesh: the boundary face {:?} lies on no plane", e.2));
                }
                bnd[m.trailing_zeros() as usize].push((e.0, e.1, e.2));
            }
        }
        internal.sort_unstable();
        let mut faces = Vec::with_capacity(map.len());
        let mut owner = Vec::with_capacity(map.len());
        let mut neighbour = Vec::with_capacity(internal.len());
        for (o, n, l) in internal {
            faces.push(l.to_vec());
            owner.push(o);
            neighbour.push(n);
        }
        let mut patches = Vec::with_capacity(self.planes.len());
        for (k, b) in bnd.iter_mut().enumerate() {
            b.sort_unstable();
            for &(o, _, l) in b.iter() {
                faces.push(l.to_vec());
                owner.push(o);
            }
            patches.push((self.planes[k].name.clone(), PatchKind::Wall, b.len()));
        }
        Mesh::from_face_lists(self.points.clone(), faces, owner, neighbour, patches)
    }

    fn cell_points(&self, c: &[usize; 4]) -> [Vec3; 4] {
        [
            self.points[c[0]],
            self.points[c[1]],
            self.points[c[2]],
            self.points[c[3]],
        ]
    }

    /// Mean ratio of every cell.
    pub fn quality(&self) -> Vec<f64> {
        self.cells.iter().map(|c| mean_ratio(&self.cell_points(c))).collect()
    }

    /// Smallest mean ratio over the cells.
    pub fn min_quality(&self) -> f64 {
        self.quality().into_iter().fold(f64::INFINITY, f64::min)
    }

    /// Shortest and longest edge.
    pub fn edge_range(&self) -> (f64, f64) {
        let (mut lo, mut hi) = (f64::INFINITY, 0.0f64);
        for c in &self.cells {
            let p = self.cell_points(c);
            for (i, j) in EDGES {
                let l = norm(sub(p[i], p[j]));
                lo = lo.min(l);
                hi = hi.max(l);
            }
        }
        (lo, hi)
    }

    /// The trigger of ADR 0215 M7: a cell with a mean ratio below `q_trigger`, or an edge shorter than `l_min` or longer
    /// than `l_max`.
    pub fn needs_event(&self) -> bool {
        for c in &self.cells {
            let p = self.cell_points(c);
            if mean_ratio(&p) < self.settings.q_trigger {
                return true;
            }
            for (i, j) in EDGES {
                let l = norm(sub(p[i], p[j]));
                if l < self.settings.l_min || l > self.settings.l_max {
                    return true;
                }
            }
        }
        false
    }

    /// The event when the trigger fires ([`Self::needs_event`], then [`Self::event`]); `None` when it does not fire or
    /// the event changes nothing.
    pub fn remesh(&mut self) -> Result<Option<RemeshChange>> {
        if !self.needs_event() {
            return Ok(None);
        }
        self.event()
    }

    /// The event procedure of ADR 0215 M7, whether or not the trigger fires; `None` when no operator was applied (the mesh
    /// is then unchanged).
    ///
    /// An event that applied an operator ends with the output check of ADR 0236: [`TetMesh::check_output`] on the new mesh
    /// with the surface of its free faces, every free face exactly on its plane, and the cell volumes equal to those before
    /// the event within a rigorous rounding bound. A failure returns a located `Error::Mesh` starting `remesh output check:`
    /// and leaves the mesh as it was before the event.
    pub fn event(&mut self) -> Result<Option<RemeshChange>> {
        self.run_event(|_| ())
    }

    /// The event with `hook` applied to the work mesh after the passes (tests break a step through it; `event` passes none).
    fn run_event(&mut self, hook: impl FnOnce(&mut Work)) -> Result<Option<RemeshChange>> {
        let (volume_before, perm_before) = cell_volume_sum(&self.points, &self.cells);
        let mut w = Work::new(self);
        w.run()?;
        hook(&mut w);
        let Some((out, mut change)) = Self::assemble(w) else {
            return Ok(None);
        };
        change.check = Some(out.check(&change, volume_before, perm_before)?);
        self.points = out.points;
        self.on = out.on;
        self.cells = out.cells;
        Ok(Some(change))
    }

    /// The current mesh with the surface of its free faces (ADR 0236).
    pub fn to_tet_mesh(&self) -> TetMesh {
        tet_mesh_of(&self.points, &self.cells, &free_faces(&self.cells))
    }

    /// (A) to (C) of the step check of ADR 0236 on the current mesh: [`TetMesh::check_output`] with the surface of its free
    /// faces, and every free face exactly on its plane. For callers that change the mesh by a motion.
    pub fn check_output(&self) -> Result<OutputCheck> {
        check_cells(&self.points, &self.on, &self.cells, &self.planes, &|| {
            "the current mesh".to_string()
        })
    }

    /// Commit an event without the output check (the test helper `apply_one` only).
    #[cfg(test)]
    fn finish(&mut self, w: Work) -> Option<RemeshChange> {
        let (out, change) = Self::assemble(w)?;
        self.points = out.points;
        self.on = out.on;
        self.cells = out.cells;
        Some(change)
    }

    /// The renumbered output of an event and its change; `None` when no operator was applied.
    fn assemble(w: Work) -> Option<(Output, RemeshChange)> {
        if w.ops.total() == 0 {
            return None;
        }
        let keep: Vec<usize> = (0..w.tets.len()).filter(|&t| w.alive[t]).collect();
        let mut map = vec![NONE; w.pts.len()];
        for &t in &keep {
            for &v in &w.tets[t] {
                map[v] = 0;
            }
        }
        let (mut points, mut on) = (Vec::new(), Vec::new());
        for v in 0..w.pts.len() {
            if map[v] != NONE {
                map[v] = points.len();
                points.push(w.pts[v]);
                on.push(w.on[v]);
            }
        }
        let cells = keep.iter().map(|&t| w.tets[t].map(|v| map[v])).collect();
        let sources = keep.iter().map(|&t| w.src[t].clone()).collect();
        let removed = (0..w.n0).filter(|&t| !w.alive[t]).count();
        let created = keep.iter().filter(|&&t| t >= w.n0).count();
        let change = RemeshChange {
            sources,
            ops: w.ops,
            removed,
            created,
            lo: w.lo,
            hi: w.hi,
            mismatch: w.mismatch,
            check: None,
        };
        let out = Output {
            points,
            on,
            cells,
            planes: w.planes,
        };
        Some((out, change))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Split,
    Collapse,
    Removal,
    Flip,
    Relocation,
}

/// A candidate operator: the cells `old` are replaced by `new` (point `NEW`, the next index, is the added point).
#[derive(Debug, Clone)]
struct Cand {
    kind: Kind,
    old: Vec<usize>,
    new: Vec<[usize; 4]>,
    moved: Option<(usize, Vec3)>,
    added: Option<(Vec3, u32)>,
}

struct Eval {
    min_new: f64,
    min_old: f64,
    lo_new: f64,
    hi_new: f64,
    lo_old: f64,
    hi_old: f64,
}

/// The mutable mesh of an event: dead cells stay in place until the end; every cell carries its sources.
struct Work {
    pts: Vec<Vec3>,
    on: Vec<u32>,
    tets: Vec<[usize; 4]>,
    alive: Vec<bool>,
    src: Vec<Vec<(usize, f64)>>,
    vt: Vec<Vec<usize>>,
    planes: Vec<AxisPlane>,
    s: RemeshSettings,
    ops: OpCounts,
    lo: Vec3,
    hi: Vec3,
    mismatch: f64,
    n0: usize,
}

impl Work {
    fn new(r: &TetRemesher) -> Work {
        let mut vt = vec![Vec::new(); r.points.len()];
        for (t, c) in r.cells.iter().enumerate() {
            for &v in c {
                vt[v].push(t);
            }
        }
        Work {
            pts: r.points.clone(),
            on: r.on.clone(),
            tets: r.cells.clone(),
            alive: vec![true; r.cells.len()],
            src: (0..r.cells.len()).map(|t| vec![(t, 1.0)]).collect(),
            vt,
            planes: r.planes.clone(),
            s: r.settings,
            ops: OpCounts::default(),
            lo: [f64::INFINITY; 3],
            hi: [f64::NEG_INFINITY; 3],
            mismatch: 0.0,
            n0: r.cells.len(),
        }
    }

    fn len(&self, a: usize, b: usize) -> f64 {
        norm(sub(self.pts[a], self.pts[b]))
    }

    fn old_points(&self, t: usize) -> [Vec3; 4] {
        self.tets[t].map(|v| self.pts[v])
    }

    fn pos(&self, c: &Cand, v: usize) -> Vec3 {
        if let Some((p, _)) = c.added {
            if v == self.pts.len() {
                return p;
            }
        }
        if let Some((m, p)) = c.moved {
            if v == m {
                return p;
            }
        }
        self.pts[v]
    }

    fn mask(&self, c: &Cand, v: usize) -> u32 {
        if let Some((_, m)) = c.added {
            if v == self.pts.len() {
                return m;
            }
        }
        self.on[v]
    }

    fn new_points(&self, c: &Cand, t: &[usize; 4]) -> [Vec3; 4] {
        t.map(|v| self.pos(c, v))
    }

    /// Alive cells holding both points.
    fn ring(&self, a: usize, b: usize) -> Vec<usize> {
        self.vt[a]
            .iter()
            .copied()
            .filter(|&t| self.tets[t].contains(&b))
            .collect()
    }

    /// Points joined to `v` by an edge, in index order.
    fn neighbours(&self, v: usize) -> Vec<usize> {
        let mut s = BTreeSet::new();
        for &t in &self.vt[v] {
            for &u in &self.tets[t] {
                if u != v {
                    s.insert(u);
                }
            }
        }
        s.into_iter().collect()
    }

    /// Whether an alive cell outside `cav` has the face with these three points.
    fn shared_outside(&self, key: [usize; 3], cav: &BTreeSet<usize>) -> bool {
        if key.iter().any(|&v| v >= self.pts.len()) {
            return false;
        }
        self.vt[key[0]]
            .iter()
            .any(|&t| !cav.contains(&t) && self.tets[t].contains(&key[1]) && self.tets[t].contains(&key[2]))
    }

    /// Edges of the alive cells whose length passes `keep`, longest first when `desc`, else shortest first.
    fn edges_where(&self, keep: impl Fn(f64) -> bool, desc: bool) -> Vec<(usize, usize)> {
        let mut set = BTreeSet::new();
        for (t, c) in self.tets.iter().enumerate() {
            if !self.alive[t] {
                continue;
            }
            for (i, j) in EDGES {
                set.insert((c[i].min(c[j]), c[i].max(c[j])));
            }
        }
        let mut v: Vec<(f64, usize, usize)> = set
            .into_iter()
            .map(|(a, b)| (self.len(a, b), a, b))
            .filter(|e| keep(e.0))
            .collect();
        v.sort_by(|x, y| {
            let o = if desc { y.0.total_cmp(&x.0) } else { x.0.total_cmp(&y.0) };
            o.then(x.1.cmp(&y.1)).then(x.2.cmp(&y.2))
        });
        v.into_iter().map(|e| (e.1, e.2)).collect()
    }

    /// The absorbing or shifted split of the long edge `(a, b)` on two planes, whose midpoint split is refused (ADR 1449).
    fn cand_split_line(&self, a: usize, b: usize) -> Option<Cand> {
        let mask = self.on[a] & self.on[b];
        if mask.count_ones() != 2 {
            return None;
        }
        // the axis of the line is the one that neither plane fixes
        let fixed = |d: usize| {
            let on = |(k, p): (usize, &AxisPlane)| mask & (1 << k) != 0 && p.axis == d;
            self.planes.iter().enumerate().any(on)
        };
        let axis = (0..3).find(|&d| !fixed(d))?;
        let at = |x: f64| {
            let mut m = self.pts[a];
            m[axis] = x;
            m
        };
        let (xa, xb) = (self.pts[a][axis], self.pts[b][axis]);
        let ring = self.ring(a, b);
        let beside: BTreeSet<usize> = ring.iter().flat_map(|&t| self.tets[t]).collect();
        let beside: Vec<usize> = beside.into_iter().filter(|&v| v != a && v != b).collect();
        let mut best: Option<(f64, Cand)> = None;
        let mut offer = |c: Cand, cap: f64| {
            if let Some(e) = self.evaluate(&c) {
                let sizes = self.sizes_ok(&e, self.s.l_max) && e.hi_new <= cap;
                if sizes && e.min_new >= self.s.q_split.min(e.min_old) && beats(&best, e.min_new) {
                    best = Some((e.min_new, c));
                }
            }
            best.is_some()
        };
        // D1: at the midpoint or the foot of `v`, with `v` collapsed onto the new point
        let mut found = false;
        for &v in beside.iter().filter(|&&v| self.on[v] & !mask == 0) {
            for x in [0.5 * (xa + xb), self.pts[v][axis]] {
                found = offer(self.cand_split_absorbing(&ring, a, b, v, (at(x), mask)), f64::INFINITY);
            }
        }
        // D1b: at a distance from `v`, the larger one first
        for reach in [1.5, 1.0 + 1e-9].map(|f| f * self.s.l_min) {
            if found {
                break;
            }
            for &v in &beside {
                let off = norm(sub(at(self.pts[v][axis]), self.pts[v]));
                if off >= reach {
                    continue;
                }
                let along = (reach * reach - off * off).sqrt();
                for x in [self.pts[v][axis] - along, self.pts[v][axis] + along] {
                    if x > xa.min(xb) && x < xa.max(xb) {
                        let mut c = self.cand_split(a, b)?;
                        c.added = Some((at(x), mask));
                        found = offer(c, self.s.l_max);
                    }
                }
            }
        }
        best.map(|(_, c)| c)
    }

    /// Split of the edge `(a, b)` with the ring `ring` at the point `added` and the collapse of `v` onto it, in one operator.
    fn cand_split_absorbing(&self, ring: &[usize], a: usize, b: usize, v: usize, added: (Vec3, u32)) -> Cand {
        let id = self.pts.len();
        let mut old = ring.to_vec();
        old.extend(self.vt[v].iter().copied().filter(|t| !ring.contains(t)));
        let mut new = Vec::new();
        for (i, &t) in old.iter().enumerate() {
            let c = self.tets[t];
            let halves = [a, b].map(|end| c.map(|x| if x == end { id } else { x }));
            let parts = if i < ring.len() { &halves[..] } else { &[c] };
            for h in parts.iter().filter(|h| !(h.contains(&v) && h.contains(&id))) {
                new.push(h.map(|x| if x == v { id } else { x }));
            }
        }
        Cand {
            kind: Kind::Split,
            old,
            new,
            moved: None,
            added: Some(added),
        }
    }

    fn cand_split(&self, a: usize, b: usize) -> Option<Cand> {
        let ring = self.ring(a, b);
        if ring.is_empty() {
            return None;
        }
        let mask = self.on[a] & self.on[b];
        let mut m = scale(add(self.pts[a], self.pts[b]), 0.5);
        for (k, pl) in self.planes.iter().enumerate() {
            if mask & (1 << k) != 0 {
                m[pl.axis] = pl.value;
            }
        }
        let id = self.pts.len();
        let mut new = Vec::with_capacity(2 * ring.len());
        for &t in &ring {
            let c = self.tets[t];
            new.push(c.map(|v| if v == a { id } else { v }));
            new.push(c.map(|v| if v == b { id } else { v }));
        }
        Some(Cand {
            kind: Kind::Split,
            old: ring,
            new,
            moved: None,
            added: Some((m, mask)),
        })
    }

    /// Collapse of `b` onto `a`.
    fn cand_collapse(&self, b: usize, a: usize) -> Option<Cand> {
        if a == b || self.on[b] & !self.on[a] != 0 {
            return None;
        }
        let star = self.vt[b].clone();
        if !star.iter().any(|&t| self.tets[t].contains(&a)) {
            return None;
        }
        let new: Vec<[usize; 4]> = star
            .iter()
            .filter(|&&t| !self.tets[t].contains(&a))
            .map(|&t| self.tets[t].map(|v| if v == b { a } else { v }))
            .collect();
        if new.is_empty() {
            return None;
        }
        Some(Cand {
            kind: Kind::Collapse,
            old: star,
            new,
            moved: None,
            added: None,
        })
    }

    /// Removal of the edge `(a, b)`, interior (a closed ring) or on exactly one plane (an open ring whose end points lie on
    /// it, closed by their segment; two cells give the 2-2 flip): the fan of its ring with the largest smallest mean ratio
    /// (ADR 0215 M3, amendment 2).
    fn cand_removal(&self, a: usize, b: usize) -> Option<Cand> {
        // an interior edge has a closed ring; an edge on exactly one plane has an open ring whose ends lie on that plane
        let common = self.on[a] & self.on[b];
        let open = common != 0;
        if common.count_ones() > 1 {
            return None;
        }
        let ring = self.ring(a, b);
        let n = ring.len();
        if n < if open { 2 } else { 3 } || n > self.s.max_ring {
            return None;
        }
        let mut next: BTreeMap<usize, usize> = BTreeMap::new();
        for &t in &ring {
            let o: Vec<usize> = self.tets[t].iter().copied().filter(|&v| v != a && v != b).collect();
            let (x, y) = (o[0], o[1]);
            let (from, to) = if orient3d(self.pts[a], self.pts[b], self.pts[x], self.pts[y]) > 0 {
                (x, y)
            } else {
                (y, x)
            };
            if next.insert(from, to).is_some() {
                return None;
            }
        }
        let start = if open {
            let targets: BTreeSet<usize> = next.values().copied().collect();
            let mut free = next.keys().copied().filter(|k| !targets.contains(k));
            let s0 = free.next()?;
            if free.next().is_some() {
                return None;
            }
            s0
        } else {
            *next.keys().next()?
        };
        let mut r = vec![start];
        let mut cur = start;
        for _ in 1..if open { n + 1 } else { n } {
            cur = *next.get(&cur)?;
            if r.contains(&cur) {
                return None;
            }
            r.push(cur);
        }
        if open {
            if next.contains_key(&cur) {
                return None;
            }
        } else if next.get(&cur) != Some(&start) {
            return None;
        }
        let n = r.len();
        let mut best: Option<(f64, Vec<[usize; 4]>)> = None;
        for k in 0..n {
            let mut tets = Vec::with_capacity(2 * (n - 2));
            let mut mn = f64::INFINITY;
            let mut ok = true;
            for i in 1..n - 1 {
                let (x, y, z) = (r[k], r[(k + i) % n], r[(k + i + 1) % n]);
                for t in [[a, x, y, z], [b, x, z, y]] {
                    let p = t.map(|v| self.pts[v]);
                    if orient3d(p[0], p[1], p[2], p[3]) <= 0 {
                        ok = false;
                        break;
                    }
                    mn = mn.min(mean_ratio(&p));
                    tets.push(t);
                }
                if !ok {
                    break;
                }
            }
            if ok && beats(&best, mn) {
                best = Some((mn, tets));
            }
        }
        best.map(|(_, new)| Cand {
            kind: Kind::Removal,
            old: ring,
            new,
            moved: None,
            added: None,
        })
    }

    /// 2-3 flip of face `i` of cell `t`.
    fn cand_flip(&self, t: usize, i: usize) -> Option<Cand> {
        let c = self.tets[t];
        let f = FACE[i];
        let (p, q, r, d) = (c[f[0]], c[f[1]], c[f[2]], c[i]);
        let t2 = self.vt[p]
            .iter()
            .copied()
            .find(|&u| u != t && self.tets[u].contains(&q) && self.tets[u].contains(&r))?;
        let e = self.tets[t2].iter().copied().find(|&v| v != p && v != q && v != r)?;
        Some(Cand {
            kind: Kind::Flip,
            old: vec![t, t2],
            new: vec![[p, q, d, e], [q, r, d, e], [r, p, d, e]],
            moved: None,
            added: None,
        })
    }

    /// Relocation of `v` a fraction `lambda` of the way to the mean of its neighbours, in its free coordinates.
    fn cand_relocate(&self, v: usize, lambda: f64) -> Option<Cand> {
        let mut fixed = [false; 3];
        for (k, pl) in self.planes.iter().enumerate() {
            if self.on[v] & (1 << k) != 0 {
                fixed[pl.axis] = true;
            }
        }
        if fixed.iter().all(|&x| x) {
            return None;
        }
        let nb = self.neighbours(v);
        if nb.is_empty() {
            return None;
        }
        let mean = scale(
            nb.iter().fold([0.0; 3], |acc, &u| add(acc, self.pts[u])),
            1.0 / nb.len() as f64,
        );
        let mut p = self.pts[v];
        for d in 0..3 {
            if !fixed[d] {
                p[d] += lambda * (mean[d] - p[d]);
            }
        }
        if p == self.pts[v] {
            return None;
        }
        let star = self.vt[v].clone();
        let new = star.iter().map(|&t| self.tets[t]).collect();
        Some(Cand {
            kind: Kind::Relocation,
            old: star,
            new,
            moved: Some((v, p)),
            added: None,
        })
    }

    /// Validity (ADR 0215 M4) and the quality and size figures of a candidate; `None` when it is not valid.
    fn evaluate(&self, c: &Cand) -> Option<Eval> {
        if c.new.is_empty() || c.old.is_empty() {
            return None;
        }
        // V1 and the new quality
        let (mut min_new, mut vol_new) = (f64::INFINITY, 0.0);
        for t in &c.new {
            let p = self.new_points(c, t);
            if orient3d(p[0], p[1], p[2], p[3]) <= 0 {
                return None;
            }
            min_new = min_new.min(mean_ratio(&p));
            vol_new += signed_volume(&p);
        }
        let (mut min_old, mut vol_old) = (f64::INFINITY, 0.0);
        for &t in &c.old {
            let p = self.old_points(t);
            min_old = min_old.min(mean_ratio(&p));
            vol_old += signed_volume(&p);
        }
        // V4
        if (vol_new - vol_old).abs() > 1e-12 * vol_old.abs() {
            return None;
        }
        // V2 and V3
        let cav: BTreeSet<usize> = c.old.iter().copied().collect();
        let mut old_faces: BTreeMap<[usize; 3], ([usize; 3], usize)> = BTreeMap::new();
        for &t in &c.old {
            let x = self.tets[t];
            for f in FACE {
                let lp = [x[f[0]], x[f[1]], x[f[2]]];
                old_faces.entry(sorted3(lp)).or_insert((canonical(lp), 0)).1 += 1;
            }
        }
        let mut interface: BTreeMap<[usize; 3], ([usize; 3], bool)> = BTreeMap::new();
        for (k, (o, n)) in &old_faces {
            if *n == 1 && self.shared_outside(*k, &cav) {
                interface.insert(*k, (*o, false));
            }
        }
        let mut new_faces: BTreeMap<[usize; 3], ([usize; 3], usize)> = BTreeMap::new();
        for x in &c.new {
            for f in FACE {
                let lp = [x[f[0]], x[f[1]], x[f[2]]];
                new_faces.entry(sorted3(lp)).or_insert((canonical(lp), 0)).1 += 1;
            }
        }
        for (k, (o, n)) in &new_faces {
            match *n {
                1 => match interface.get_mut(k) {
                    Some(e) => {
                        if e.0 != *o {
                            return None;
                        }
                        e.1 = true;
                    }
                    None => {
                        if self.shared_outside(*k, &cav) {
                            return None;
                        }
                        if self.mask(c, k[0]) & self.mask(c, k[1]) & self.mask(c, k[2]) == 0 {
                            return None;
                        }
                    }
                },
                2 => {}
                _ => return None,
            }
        }
        if interface.values().any(|e| !e.1) {
            return None;
        }
        // the edge-length range of the cavity before and after
        let range = |pts: &mut dyn Iterator<Item = [Vec3; 4]>| {
            let (mut lo, mut hi) = (f64::INFINITY, 0.0f64);
            for p in pts {
                for (i, j) in EDGES {
                    let l = norm(sub(p[i], p[j]));
                    lo = lo.min(l);
                    hi = hi.max(l);
                }
            }
            (lo, hi)
        };
        let (lo_old, hi_old) = range(&mut c.old.iter().map(|&t| self.old_points(t)));
        let (lo_new, hi_new) = range(&mut c.new.iter().map(|t| self.new_points(c, t)));
        Some(Eval {
            min_new,
            min_old,
            lo_new,
            hi_new,
            lo_old,
            hi_old,
        })
    }

    /// The size rule of ADR 0215 M7: no edge shorter than `min(l_min, shortest before)` and none longer than
    /// `max(cap, longest before)`.
    fn sizes_ok(&self, e: &Eval, cap: f64) -> bool {
        e.lo_new >= e.lo_old.min(self.s.l_min) && e.hi_new <= e.hi_old.max(cap)
    }

    /// Longest edge of the new cells that no cell holds now: the edges a collapse makes (ADR 1243 D1); 0 when it makes none.
    fn made_longest(&self, c: &Cand) -> f64 {
        let mut hi = 0.0f64;
        for t in &c.new {
            for (i, j) in EDGES {
                if self.ring(t[i], t[j]).is_empty() {
                    hi = hi.max(self.len(t[i], t[j]));
                }
            }
        }
        hi
    }

    /// Apply a candidate with its conservative remap (ADR 0215 M5, M6).
    fn apply(&mut self, c: Cand) -> Result<()> {
        let old_p: Vec<[Vec3; 4]> = c.old.iter().map(|&t| self.old_points(t)).collect();
        let new_p: Vec<[Vec3; 4]> = c.new.iter().map(|t| self.new_points(&c, t)).collect();
        let mut x = vec![vec![0.0; new_p.len()]; old_p.len()];
        for (i, a) in old_p.iter().enumerate() {
            for (j, b) in new_p.iter().enumerate() {
                x[i][j] = tet_intersection_volume(a, b);
            }
        }
        let rs: Vec<f64> = x.iter().map(|row| row.iter().sum()).collect();
        let cs: Vec<f64> = (0..new_p.len()).map(|j| x.iter().map(|row| row[j]).sum()).collect();
        let mut mm: f64 = 0.0;
        for (i, p) in old_p.iter().enumerate() {
            let v = signed_volume(p);
            mm = mm.max((rs[i] - v).abs() / v);
        }
        for (j, p) in new_p.iter().enumerate() {
            let v = signed_volume(p);
            mm = mm.max((cs[j] - v).abs() / v);
        }
        if mm.is_nan() || mm > 1e-9 {
            return merr(format!(
                "remesh: intersection volumes do not match the cell volumes (relative {mm:e}, {:?})",
                c.kind
            ));
        }
        self.mismatch = self.mismatch.max(mm);
        let mut srcs: Vec<BTreeMap<usize, f64>> = vec![BTreeMap::new(); new_p.len()];
        for i in 0..old_p.len() {
            for j in 0..new_p.len() {
                if x[i][j] > 0.0 {
                    let f = x[i][j] / rs[i];
                    for &(o, w) in &self.src[c.old[i]] {
                        *srcs[j].entry(o).or_insert(0.0) += f * w;
                    }
                }
            }
        }
        for p in old_p.iter().chain(new_p.iter()) {
            for q in p {
                for d in 0..3 {
                    self.lo[d] = self.lo[d].min(q[d]);
                    self.hi[d] = self.hi[d].max(q[d]);
                }
            }
        }
        if let Some((p, m)) = c.added {
            self.pts.push(p);
            self.on.push(m);
            self.vt.push(Vec::new());
        }
        if let Some((v, p)) = c.moved {
            self.pts[v] = p;
        }
        for &t in &c.old {
            self.alive[t] = false;
            for v in self.tets[t] {
                self.vt[v].retain(|&u| u != t);
            }
        }
        for (j, t) in c.new.iter().enumerate() {
            let idx = self.tets.len();
            self.tets.push(*t);
            self.alive.push(true);
            self.src.push(srcs[j].iter().map(|(&o, &w)| (o, w)).collect());
            for &v in t {
                self.vt[v].push(idx);
            }
        }
        match c.kind {
            Kind::Split => self.ops.splits += 1,
            Kind::Collapse => self.ops.collapses += 1,
            Kind::Removal => self.ops.removals += 1,
            Kind::Flip => self.ops.flips += 1,
            Kind::Relocation => self.ops.relocations += 1,
        }
        Ok(())
    }

    /// The improvement candidates of cell `t` in the registered order (ADR 0215 M7 step 3).
    fn improvement_candidates(&self, t: usize) -> Vec<Cand> {
        let c = self.tets[t];
        let mut out = Vec::new();
        for &v in &c {
            for lambda in [1.0, 0.5] {
                out.extend(self.cand_relocate(v, lambda));
            }
        }
        for (i, j) in EDGES {
            out.extend(self.cand_removal(c[i], c[j]));
        }
        for i in 0..4 {
            out.extend(self.cand_flip(t, i));
        }
        for &v in &c {
            for u in self.neighbours(v) {
                out.extend(self.cand_collapse(v, u));
            }
        }
        out
    }

    /// The passes of an event (ADR 0215 M7).
    fn run(&mut self) -> Result<()> {
        for _ in 0..self.s.max_passes {
            let mut applied = 0;
            // 1. splits of the long edges, longest first
            let l_max = self.s.l_max;
            for (a, b) in self.edges_where(|l| l > l_max, true) {
                if self.ring(a, b).is_empty() || self.len(a, b) <= l_max {
                    continue;
                }
                let before = applied;
                if let Some(c) = self.cand_split(a, b) {
                    if let Some(e) = self.evaluate(&c) {
                        if self.sizes_ok(&e, l_max) && e.min_new >= self.s.q_split.min(e.min_old) {
                            self.apply(c)?;
                            applied += 1;
                        }
                    }
                }
                if self.s.absorbing_split && applied == before {
                    if let Some(c) = self.cand_split_line(a, b) {
                        self.apply(c)?;
                        applied += 1;
                    }
                }
            }
            // 2. collapses of the short edges, shortest first: either end point onto any neighbour (amendment 2), edges up
            // to twice l_max (step 1 splits them in the next pass)
            let l_min = self.s.l_min;
            for (a, b) in self.edges_where(|l| l < l_min, false) {
                if self.ring(a, b).is_empty() || self.len(a, b) >= l_min {
                    continue;
                }
                let mut cands = Vec::new();
                for from in [b, a] {
                    for to in self.neighbours(from) {
                        cands.extend(self.cand_collapse(from, to));
                    }
                }
                let mut best: Option<(f64, Cand)> = None;
                for c in cands {
                    if let Some(e) = self.evaluate(&c) {
                        if self.sizes_ok(&e, 2.0 * l_max)
                            && e.min_new >= self.s.q_collapse.min(e.min_old)
                            && beats(&best, e.min_new)
                        {
                            best = Some((e.min_new, c));
                        }
                    }
                }
                if let Some((_, c)) = best {
                    self.apply(c)?;
                    applied += 1;
                }
            }
            // 3. improvement of the poor cells, worst first
            let mut bad: Vec<(f64, usize)> = Vec::new();
            for t in 0..self.tets.len() {
                if self.alive[t] {
                    let q = mean_ratio(&self.old_points(t));
                    if q < self.s.q_good {
                        bad.push((q, t));
                    }
                }
            }
            bad.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
            for (_, t) in bad {
                if !self.alive[t] {
                    continue;
                }
                let mut best: Option<(f64, Cand)> = None;
                for c in self.improvement_candidates(t) {
                    if let Some(e) = self.evaluate(&c) {
                        // an improvement collapse makes no edge longer than l_max (amendment 2; ADR 1243 D1 counts the
                        // edges it makes, not those its cavity already held)
                        let made = if self.s.collapse_made_edges {
                            self.made_longest(&c)
                        } else {
                            e.hi_new
                        };
                        let long = c.kind == Kind::Collapse && made > l_max;
                        if self.sizes_ok(&e, l_max) && !long && e.min_new > e.min_old + 1e-6 && beats(&best, e.min_new)
                        {
                            best = Some((e.min_new, c));
                        }
                    }
                }
                if let Some((_, c)) = best {
                    self.apply(c)?;
                    applied += 1;
                }
            }
            if applied == 0 {
                break;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surface::box_surface;
    use crate::tetmesh::{tetrahedralize, TetOptions};

    fn opts() -> TetOptions {
        TetOptions {
            size: Some(0.035),
            quality_sweeps: 3,
            ..TetOptions::default()
        }
    }

    /// U1: intersection volumes of two splits of the unit cube, a cell with itself, disjoint and face-neighbour cells.
    #[test]
    fn u1_intersection_volumes_of_two_cube_splits() {
        let c = |i: usize| -> Vec3 { [(i & 1) as f64, ((i >> 1) & 1) as f64, ((i >> 2) & 1) as f64] };
        let pos = |t: [usize; 4]| -> [Vec3; 4] {
            let mut p = t.map(c);
            if signed_volume(&p) < 0.0 {
                p.swap(2, 3);
            }
            p
        };
        // six cells around the main diagonal 0-7, through the paths of the axes
        let mut six = Vec::new();
        for perm in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            let mut v = 0usize;
            let mut t = [0usize; 4];
            for (k, &ax) in perm.iter().enumerate() {
                v |= 1 << ax;
                t[k + 1] = v;
            }
            six.push(pos(t));
        }
        // five cells: the centre cell (0, 3, 5, 6) and the four corners
        let five = [
            pos([0, 3, 5, 6]),
            pos([1, 0, 3, 5]),
            pos([2, 0, 3, 6]),
            pos([4, 0, 5, 6]),
            pos([7, 3, 5, 6]),
        ];
        let tot6: f64 = six.iter().map(signed_volume).sum();
        let tot5: f64 = five.iter().map(signed_volume).sum();
        assert!((tot6 - 1.0).abs() < 1e-15 && (tot5 - 1.0).abs() < 1e-15);
        let x: Vec<Vec<f64>> = six
            .iter()
            .map(|a| five.iter().map(|b| tet_intersection_volume(a, b)).collect())
            .collect();
        let mut worst: f64 = 0.0;
        for (i, a) in six.iter().enumerate() {
            let s: f64 = x[i].iter().sum();
            worst = worst.max((s - signed_volume(a)).abs() / signed_volume(a));
        }
        for (j, b) in five.iter().enumerate() {
            let s: f64 = x.iter().map(|r| r[j]).sum();
            worst = worst.max((s - signed_volume(b)).abs() / signed_volume(b));
        }
        println!("U1 row and column sums: largest relative error {worst:.3e}");
        assert!(worst <= 1e-13, "U1 sums {worst:e}");
        let mut self_err: f64 = 0.0;
        for a in six.iter().chain(five.iter()) {
            self_err = self_err.max((tet_intersection_volume(a, a) - signed_volume(a)).abs() / signed_volume(a));
        }
        println!("U1 a cell with itself: largest relative error {self_err:.3e}");
        assert!(self_err <= 1e-13, "U1 self {self_err:e}");
        let far = six[0].map(|p| add(p, [3.0, 0.0, 0.0]));
        assert_eq!(tet_intersection_volume(&six[0], &far), 0.0);
        // face neighbours: cells 0 and 1 of the six share the face (0, v1, 7) only if their paths share a step
        let mut touching: f64 = 0.0;
        for i in 0..6 {
            for j in 0..6 {
                if i != j {
                    touching = touching.max(tet_intersection_volume(&six[i], &six[j]));
                }
            }
        }
        println!("U1 two different cells of the same split: largest intersection {touching:.3e}");
        assert!(touching <= 1e-15, "U1 neighbours {touching:e}");
    }

    struct Probe {
        vol: f64,
        lin: f64,
    }

    fn probe(m: &Mesh) -> Probe {
        let v = m.cell_volumes();
        let c = m.cell_centres();
        Probe {
            vol: v.iter().sum(),
            lin: (0..m.n_cells())
                .map(|i| (1.0 + c[i][0] + 2.0 * c[i][1] + 3.0 * c[i][2]) * v[i])
                .sum(),
        }
    }

    /// The checks (a) to (e) of U2 on one change.
    fn check_change(before: &Mesh, after_r: &TetRemesher, ch: &RemeshChange, what: &str) -> f64 {
        let after = after_r.mesh().expect("U2 (e): a valid mesh");
        let names: Vec<&str> = after.patches().iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"], "U2 (e) {what}");
        let mut worst: f64 = 0.0;
        // (a)
        let mut sums = vec![0.0; before.n_cells()];
        for src in &ch.sources {
            for &(o, w) in src {
                sums[o] += w;
            }
        }
        for s in &sums {
            worst = worst.max((s - 1.0).abs());
        }
        // (b)
        let (pb, pa) = (probe(before), probe(&after));
        worst = worst.max((pa.vol - pb.vol).abs() / pb.vol);
        // (c)
        let u: Vec<[f64; 3]> = vec![[1.0, 2.0, 3.0]; before.n_cells()];
        let un = remap(ch, &u, before.cell_volumes(), after.cell_volumes());
        for x in &un {
            for k in 0..3 {
                worst = worst.max((x[k] - u[0][k]).abs() / u[0][k]);
            }
        }
        // (d)
        let c = before.cell_centres();
        let f: Vec<[f64; 1]> = (0..before.n_cells())
            .map(|i| [1.0 + c[i][0] + 2.0 * c[i][1] + 3.0 * c[i][2]])
            .collect();
        let fnew = remap(ch, &f, before.cell_volumes(), after.cell_volumes());
        let tot: f64 = fnew.iter().zip(after.cell_volumes()).map(|(a, v)| a[0] * v).sum();
        worst = worst.max((tot - pb.lin).abs() / pb.lin);
        println!(
            "U2 {what}: ops {:?}, cells {} -> {}, (a)-(d) largest {worst:.3e}, mismatch {:.3e}",
            ch.ops,
            before.n_cells(),
            after.n_cells(),
            ch.mismatch
        );
        assert!(worst <= 1e-13, "U2 {what}: {worst:e}");
        worst
    }

    impl TetRemesher {
        /// One operator as an event: the first candidate `pick` returns, applied with its remap.
        fn apply_one(&mut self, pick: impl Fn(&Work) -> Option<Cand>) -> Result<Option<RemeshChange>> {
            let mut w = Work::new(self);
            match pick(&w) {
                Some(c) => w.apply(c)?,
                None => return Ok(None),
            }
            Ok(self.finish(w))
        }
    }

    fn first_valid(w: &Work, kind: Kind) -> Option<Cand> {
        for t in 0..w.tets.len() {
            let c = w.tets[t];
            let cands: Vec<Cand> = match kind {
                Kind::Split => EDGES.iter().filter_map(|&(i, j)| w.cand_split(c[i], c[j])).collect(),
                Kind::Collapse => c
                    .iter()
                    .flat_map(|&v| w.neighbours(v).into_iter().filter_map(move |u| w.cand_collapse(v, u)))
                    .collect(),
                Kind::Removal => EDGES.iter().filter_map(|&(i, j)| w.cand_removal(c[i], c[j])).collect(),
                Kind::Flip => (0..4).filter_map(|i| w.cand_flip(t, i)).collect(),
                Kind::Relocation => c.iter().filter_map(|&v| w.cand_relocate(v, 0.5)).collect(),
            };
            for cand in cands {
                if w.evaluate(&cand).is_some() {
                    return Some(cand);
                }
            }
        }
        None
    }

    /// U2: each operator once, then the events of a gradual piston motion (amendment 1) with the band of amendment 2, on
    /// M_s.
    #[test]
    fn u2_each_operator_and_the_events_of_a_piston_carry_totals_on_m_s() {
        let s = box_surface([0.0; 3], [0.3, 0.1, 0.1], [6, 2, 2]);
        let tm = tetrahedralize(&s, &opts()).unwrap();
        let planes = box_planes([0.0; 3], [0.3, 0.1, 0.1]);
        let r0 = TetRemesher::from_tet_mesh(&tm, planes, RemeshSettings::for_size(0.035)).unwrap();
        for kind in [Kind::Split, Kind::Collapse, Kind::Removal, Kind::Flip, Kind::Relocation] {
            let mut r = r0.clone();
            let before = r.mesh().unwrap();
            let ch = r
                .apply_one(|w| first_valid(w, kind))
                .unwrap()
                .unwrap_or_else(|| panic!("U2 set-up: no valid {kind:?} on M_s"));
            check_change(&before, &r, &ch, &format!("{kind:?}"));
        }
        let mut r = r0.clone();
        let xmax = r.plane_index("xmax").unwrap();
        let (mut inward, mut outward) = (0, 0);
        let mut x = 0.3;
        for (target, step) in [(0.27, -0.001), (0.33, 0.001)] {
            while (target - x) * step > 1e-12 {
                x = ((x + step) * 1000.0f64).round() / 1000.0;
                // the band of ADR 0215 amendment 2, w = 2 h0
                r.move_plane_with_band(xmax, x, 0.07).unwrap();
                let before = r.mesh().expect("U2: the moved mesh is valid");
                if let Some(ch) = r.remesh().unwrap() {
                    check_change(&before, &r, &ch, &format!("event at x = {x:.3}"));
                    if step < 0.0 {
                        inward += 1;
                    } else {
                        outward += 1;
                    }
                }
            }
        }
        println!(
            "U2 events: {inward} inward, {outward} outward; final min mean ratio {:.4}",
            r.min_quality()
        );
        assert!(
            inward >= 1 && outward >= 1,
            "U2 set-up: events {inward} inward, {outward} outward"
        );
    }

    /// U3: M0 through the remesher's mesh.
    #[test]
    fn u3_m0_through_the_remesher_mesh() {
        let s = box_surface([0.0; 3], [1.0, 0.1, 0.1], [20, 2, 2]);
        let tm = tetrahedralize(&s, &opts()).unwrap();
        let r = TetRemesher::from_tet_mesh(
            &tm,
            box_planes([0.0; 3], [1.0, 0.1, 0.1]),
            RemeshSettings::for_size(0.035),
        )
        .unwrap();
        let m = r.mesh().unwrap();
        assert_eq!(m.n_cells(), 1711);
        assert!((0..m.n_cells()).all(|c| m.cell_faces(c).len() == 4));
        let names: Vec<&str> = m.patches().iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"]);
        let nb: usize = m.patches().iter().map(|p| p.size).sum();
        assert_eq!(nb, tm.surface.tris.len());
        let v = m.total_volume();
        println!(
            "U3: cells {}, patch sizes {:?}, volume error {:.3e}",
            m.n_cells(),
            m.patches().iter().map(|p| p.size).collect::<Vec<_>>(),
            (v / 0.01 - 1.0).abs()
        );
        assert!((v / 0.01 - 1.0).abs() <= 1e-13);
    }
}

/// The checks of ADR 0236 (F-327): the step's output check on valid and on deliberately broken steps.
#[cfg(test)]
mod tests_f327 {
    use super::*;
    use crate::surface::box_surface;
    use crate::tetmesh::{tetrahedralize, TetOptions};
    use std::time::Instant;

    fn remesher(hi: Vec3, n: [usize; 3]) -> TetRemesher {
        let opt = TetOptions {
            size: Some(0.035),
            quality_sweeps: 3,
            ..TetOptions::default()
        };
        let tm = tetrahedralize(&box_surface([0.0; 3], hi, n), &opt).unwrap();
        TetRemesher::from_tet_mesh(&tm, box_planes([0.0; 3], hi), RemeshSettings::for_size(0.035)).unwrap()
    }

    /// M_s of ADR 0215 U2.
    fn m_s() -> TetRemesher {
        remesher([0.3, 0.1, 0.1], [6, 2, 2])
    }

    /// M0 of ADR 0215.
    fn m0() -> TetRemesher {
        remesher([1.0, 0.1, 0.1], [20, 2, 2])
    }

    /// Hook R: the first valid relocation in index order (lambda 0.5), applied, so that the step applied an operator.
    fn hook_r(w: &mut Work) {
        let mut pick = None;
        'cells: for t in 0..w.tets.len() {
            if !w.alive[t] {
                continue;
            }
            for &v in &w.tets[t] {
                if let Some(c) = w.cand_relocate(v, 0.5) {
                    if w.evaluate(&c).is_some() {
                        pick = Some(c);
                        break 'cells;
                    }
                }
            }
        }
        let c = pick.expect("hook R set-up: no valid relocation");
        w.apply(c).expect("hook R: the relocation applies");
    }

    fn last_alive(w: &Work) -> usize {
        (0..w.tets.len()).rev().find(|&t| w.alive[t]).unwrap()
    }

    /// M_s, hook R and then `breakage`: the error text and whether the remesher's points and cells are those before the call.
    fn broken_step(breakage: impl FnOnce(&mut Work)) -> (std::result::Result<String, String>, bool) {
        let mut r = m_s();
        let (p0, c0) = (r.points().to_vec(), r.cells().to_vec());
        let res = r.run_event(|w| {
            hook_r(w);
            breakage(w);
        });
        let unchanged = r.points().len() == p0.len()
            && r.points()
                .iter()
                .zip(&p0)
                .all(|(a, b)| a.map(f64::to_bits) == b.map(f64::to_bits))
            && r.cells() == &c0[..];
        let out = match res {
            Err(Error::Mesh(s)) => Ok(s),
            Err(e) => Err(format!("an error of another kind: {e}")),
            Ok(ch) => Err(format!("accepted: {:?}", ch.and_then(|c| c.check))),
        };
        (out, unchanged)
    }

    /// PC1 of ADR 0236: a valid step (hook R only) passes.
    #[test]
    fn pc1_a_valid_step_passes_the_output_check() {
        let mut r = m_s();
        let ch = r.run_event(hook_r).unwrap().expect("PC1 set-up: an operator applied");
        let c = ch.check.expect("PC1: the change carries its check");
        println!(
            "PC1: ops {:?}; (B) difference {:.3e} bound {:.3e}; (D) difference {:.3e} bound {:.3e}",
            ch.ops, c.output.difference, c.output.bound, c.volume_difference, c.volume_bound
        );
        assert!(c.output.difference.abs() <= c.output.bound, "PC1 (B)");
        assert!(c.volume_difference.abs() <= c.volume_bound, "PC1 (D)");
    }

    /// NC1 of ADR 0236: a duplicated cell is a located error and the state is unchanged.
    #[test]
    fn nc1_duplicated_cell_is_a_located_error() {
        let (res, unchanged) = broken_step(|w| {
            let t = last_alive(w);
            let (c, s) = (w.tets[t], w.src[t].clone());
            w.tets.push(c);
            w.alive.push(true);
            w.src.push(s);
        });
        println!("NC1: {res:?}; state unchanged {unchanged}");
        let s = res.expect("NC1: the step must be rejected");
        assert!(s.starts_with("remesh output check:"), "NC1 prefix");
        assert!(
            s.contains("shared by the cells") || s.contains("on the same side"),
            "NC1 location"
        );
        assert!(unchanged, "NC1: state unchanged");
    }

    /// NC2 of ADR 0236: a negative cell is named by its output index and the state is unchanged.
    #[test]
    fn nc2_negative_cell_is_named() {
        let mut k = usize::MAX;
        let (res, unchanged) = broken_step(|w| {
            let t = last_alive(w);
            k = (0..t).filter(|&u| w.alive[u]).count();
            w.tets[t].swap(2, 3);
        });
        println!("NC2: cell {k}: {res:?}; state unchanged {unchanged}");
        let s = res.expect("NC2: the step must be rejected");
        assert!(s.starts_with("remesh output check:"), "NC2 prefix");
        assert!(
            s.contains(&format!("cell {k} [")) && s.contains("not positively oriented"),
            "NC2 location"
        );
        assert!(unchanged, "NC2: state unchanged");
    }

    /// NC3 of ADR 0236: a missing cell leaves a free face on no plane, which is named; the state is unchanged.
    #[test]
    fn nc3_missing_cell_is_a_located_error() {
        let mut killed = usize::MAX;
        let (res, unchanged) = broken_step(|w| {
            let t = (0..w.tets.len())
                .find(|&t| {
                    let c = w.tets[t];
                    w.alive[t] && FACE.iter().all(|f| w.on[c[f[0]]] & w.on[c[f[1]]] & w.on[c[f[2]]] == 0)
                })
                .expect("NC3 set-up: a cell with no face on a plane");
            killed = t;
            w.alive[t] = false;
        });
        println!("NC3: work cell {killed} removed: {res:?}; state unchanged {unchanged}");
        let s = res.expect("NC3: the step must be rejected");
        assert!(s.starts_with("remesh output check:"), "NC3 prefix");
        assert!(s.contains("lies on no plane") && s.contains("of cell"), "NC3 location");
        assert!(unchanged, "NC3: state unchanged");
    }

    fn number_after(s: &str, key: &str) -> f64 {
        let i = s.find(key).unwrap_or_else(|| panic!("no {key:?} in {s}")) + key.len();
        let rest = &s[i..];
        let end = rest.find(' ').unwrap_or(rest.len());
        rest[..end]
            .parse()
            .unwrap_or_else(|_| panic!("not a number after {key:?} in {s}"))
    }

    /// NC4 of ADR 0236: a valid tiling of a longer box is rejected by (D) with the volume difference of the change.
    #[test]
    fn nc4_changed_region_is_a_located_error() {
        let delta = 1e-3;
        let (res, unchanged) = broken_step(|w| {
            let k = w.planes.iter().position(|p| p.name == "xmax").unwrap();
            for v in 0..w.pts.len() {
                if w.on[v] & (1 << k) != 0 {
                    w.pts[v][0] += delta;
                }
            }
            w.planes[k].value += delta;
        });
        println!("NC4: {res:?}; state unchanged {unchanged}");
        let s = res.expect("NC4: the step must be rejected");
        assert!(s.starts_with("remesh output check:"), "NC4 prefix");
        assert!(s.contains("the event changed the region"), "NC4 names (D)");
        let d = number_after(&s, "sum to ") - number_after(&s, "but to ");
        println!(
            "NC4: difference {d:.15e} against 1e-5, relative {:.3e}",
            (d / 1e-5 - 1.0).abs()
        );
        assert!((d / 1e-5 - 1.0).abs() <= 1e-9, "NC4 difference {d:e}");
        assert!(unchanged, "NC4: state unchanged");
    }

    /// Piston G of ADR 0236: M0's `xmax` to 0.4 and back to 1.0 in steps of 1e-3 with the band 0.07, `remesh()` after
    /// every move; `each` sees the remesher before and after the call, the result and the time of the call.
    fn piston_g(mut each: impl FnMut(&TetRemesher, &TetRemesher, &Result<Option<RemeshChange>>, f64)) {
        let mut r = m0();
        let xmax = r.plane_index("xmax").unwrap();
        let mut x = 1.0;
        for (target, step) in [(0.4, -0.001), (1.0, 0.001)] {
            while (target - x) * step > 1e-12 {
                x = ((x + step) * 1000.0f64).round() / 1000.0;
                r.move_plane_with_band(xmax, x, 0.07).unwrap();
                let pre = r.clone();
                let clock = Instant::now();
                let res = r.remesh();
                let t = clock.elapsed().as_secs_f64();
                each(&pre, &r, &res, t);
                if let Err(e) = &res {
                    panic!("PC2: the step at x = {x:.3} returned an error: {e}");
                }
            }
        }
    }

    /// PC2 of ADR 0236: every step of piston G passes the output check.
    #[test]
    fn pc2_every_step_of_a_piston_on_m0_passes() {
        let (mut events, mut steps, mut rb, mut rd) = (0usize, 0usize, 0.0f64, 0.0f64);
        piston_g(|_, _, res, _| {
            steps += 1;
            if let Ok(Some(ch)) = res {
                let c = ch.check.expect("PC2: the change carries its check");
                events += 1;
                rb = rb.max(c.output.difference.abs() / c.output.bound);
                rd = rd.max(c.volume_difference.abs() / c.volume_bound);
            }
        });
        println!("PC2: {steps} steps, {events} events, largest |difference| / bound: (B) {rb:.3e}, (D) {rd:.3e}");
        assert!(events >= 5, "PC2 set-up: {events} events");
    }

    /// C4 of ADR 0236: the cost of the step check against the event, on piston G.
    #[test]
    #[ignore = "ADR 0236 C4: a timing, run once by the ADR, not in the gate"]
    fn c4_cost_of_the_step_check() {
        let (mut t_event, mut t_check, mut events) = (0.0f64, 0.0f64, 0usize);
        piston_g(|pre, r, res, t| {
            if let Ok(Some(ch)) = res {
                events += 1;
                t_event += t;
                let out = Output {
                    points: r.points.clone(),
                    on: r.on.clone(),
                    cells: r.cells.clone(),
                    planes: r.planes.clone(),
                };
                let clock = Instant::now();
                let (vb, pb) = cell_volume_sum(&pre.points, &pre.cells);
                let c = out.check(ch, vb, pb);
                t_check += clock.elapsed().as_secs_f64();
                assert!(c.is_ok(), "C4: the repeated check fails");
            }
        });
        let f = t_check / t_event;
        println!("C4: {events} events, events {t_event:.3} s, check {t_check:.3} s, fraction {f:.4} (limit 0.25)");
        assert!(f <= 0.25, "C4 fraction {f}");
    }
}

#[cfg(test)]
mod tests_f1233 {
    //! U4 of ADR 1243 (F-1233): the edges an improvement collapse makes.
    use super::*;
    use crate::surface::box_surface;
    use crate::tetmesh::{tetrahedralize, TetOptions};

    fn edges_of(cells: impl Iterator<Item = [usize; 4]>) -> BTreeSet<(usize, usize)> {
        let mut s = BTreeSet::new();
        for c in cells {
            for (i, j) in EDGES {
                s.insert((c[i].min(c[j]), c[i].max(c[j])));
            }
        }
        s
    }

    /// U4: on M_s the longest made edge of every valid collapse equals the longest edge of "edges after" less "edges
    /// before" over all cells, and is at most the longest edge of the new cells.
    #[test]
    fn u4_made_edges_of_a_collapse_are_the_edges_new_to_the_mesh() {
        let opt = TetOptions {
            size: Some(0.035),
            quality_sweeps: 3,
            ..TetOptions::default()
        };
        let tm = tetrahedralize(&box_surface([0.0; 3], [0.3, 0.1, 0.1], [6, 2, 2]), &opt).unwrap();
        let hi = [0.3, 0.1, 0.1];
        let r = TetRemesher::from_tet_mesh(&tm, box_planes([0.0; 3], hi), RemeshSettings::for_size(0.035)).unwrap();
        let w = Work::new(&r);
        let before = edges_of(w.tets.iter().copied());
        let (mut valid, mut shorter, mut makes) = (0, 0, 0);
        for b in 0..w.pts.len() {
            for a in w.neighbours(b) {
                let Some(c) = w.cand_collapse(b, a) else { continue };
                let Some(e) = w.evaluate(&c) else { continue };
                valid += 1;
                let old: BTreeSet<usize> = c.old.iter().copied().collect();
                let kept = (0..w.tets.len()).filter(|t| !old.contains(t)).map(|t| w.tets[t]);
                let after = edges_of(kept.chain(c.new.iter().copied()));
                let brute = after.difference(&before).map(|&(x, y)| w.len(x, y)).fold(0.0, f64::max);
                let made = w.made_longest(&c);
                assert_eq!(
                    made.to_bits(),
                    brute.to_bits(),
                    "U4: collapse {b} -> {a}: {made} against {brute}"
                );
                assert!(
                    made <= e.hi_new,
                    "U4: collapse {b} -> {a}: made {made} above {}",
                    e.hi_new
                );
                shorter += usize::from(made < e.hi_new);
                makes += usize::from(made > 0.0);
            }
        }
        println!("U4: {valid} valid collapses, {shorter} with a made edge shorter than the cavity's longest, {makes} that make an edge");
        assert!(
            valid >= 50 && shorter >= 1 && makes >= 1,
            "U4 set-up: {valid} {shorter} {makes}"
        );
    }
}
