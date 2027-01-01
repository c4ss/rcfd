//! Mesh smoothing by displacement diffusion (F-063, ADR 0033 D5): the boundary-driven deformation of the interior
//! mesh.
//!
//! The cell displacement `d` of every active direction solves `div(gamma grad d) = 0` (the existing FV Laplacian
//! with the deferred non-orthogonal correction). `gamma = 1` is the Laplacian method, `gamma_f = 1/l_f^k` with
//! `l_f` the distance of the face centre to the nearest prescribed-patch face centre is the inverse-distance
//! method (variable diffusivity; Jasak and Tukovic, from memory, unverified).
//!
//! Boundary treatment, by patch class: [`PatchClass::Prescribed`] Dirichlet with the face mean of the prescribed point
//! displacements; [`PatchClass::Fixed`] Dirichlet zero; [`PatchClass::Slip`] zero normal displacement and
//! zero-gradient tangential displacement (`Symmetry` condition; exact for coordinate-aligned planes). Empty patches
//! (2-D reduction) are skipped and the displacement of the empty direction is zero. Cyclic patches are not
//! supported. Point displacements are reconstructed from the cell values by a local linear least-squares fit
//! (exact for linear fields); points of prescribed patches take their prescribed value (prescribed wins over
//! fixed wins over slip where patches share a point) and points of slip patches are projected onto the slip planes.

use crate::bc::{round_fixed_values, FixedValue, Profile, Symmetry};
use crate::diffusion::laplacian;
use crate::field::VectorField;
use crate::fvmatrix::FvMatrix;
use crate::geometry::FvGeometry;
use crate::gradient::least_squares;
use rcfd_core::vec3::{self, Vec3};
use rcfd_linalg::rows::FaceRows;
use rcfd_linalg::vecops::{alone, map_costly};
use rcfd_linalg::SolveControl;
use rcfd_mesh::{Mesh, PatchKind};
use std::sync::Arc;

/// How the displacement of a patch is determined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchClass {
    /// Moves with the prescribed point displacements.
    Prescribed,
    /// Does not move.
    Fixed,
    /// Slides in its plane.
    Slip,
}

/// Diffusivity of the displacement equation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SmoothingMethod {
    /// `gamma = 1`.
    Laplacian,
    /// `gamma = 1/l^k`, `l` the distance to the nearest prescribed face (brute-force search).
    InverseDistance(f64),
    /// `gamma_f = 1/V_f^k`, `V_f` the mean volume of the two cells of the face (the owner's on boundary faces): small cells
    /// are stiffer and deform less (F-230, ADR 0090 D4).
    InverseVolume(f64),
}

impl SmoothingMethod {
    /// Whether every face has the diffusivity 1: exponent 0 is the laplacian, bit for bit (V3 of ADR 0203).
    fn is_laplacian(self) -> bool {
        match self {
            SmoothingMethod::Laplacian => true,
            SmoothingMethod::InverseDistance(k) | SmoothingMethod::InverseVolume(k) => k == 0.0,
        }
    }
}

/// Result of a smoothing call.
#[derive(Debug, Clone)]
pub struct SmoothingResult {
    /// Displacement of every mesh point.
    pub displacement: Vec<Vec3>,
    /// Linear-solver iterations spent in total.
    pub iterations: usize,
    /// 0 when the solve reached its aim. Else it ended before the cells stand still: one more sweep would still move a cell by
    /// this share of the largest displacement of a wall (F-1688, ADR 1772).
    pub unsettled: f64,
}

impl SmoothingResult {
    /// The result, or for the methods other than `Laplacian` an error when the solve did not reach its aim: for callers that have
    /// no other way to say so.
    pub fn settled(self, method: SmoothingMethod) -> Result<SmoothingResult, String> {
        if method.is_laplacian() || self.unsettled == 0.0 {
            return Ok(self);
        }
        Err(format!(
            "the solve of the mesh displacement ended after {} iterations before the cells stand still: the next one would still move \
             a cell by {:.1e} of the wall's displacement; take a smaller exponent, or the laplacian",
            self.iterations, self.unsettled
        ))
    }
}

/// Solve the displacement of all points. `classes` has one entry per patch (empty patches ignore theirs);
/// `prescribed[p]` is the displacement of mesh point `p` (only the points of `Prescribed` patches are read).
pub fn smooth_displacement(
    geom: &FvGeometry,
    classes: &[PatchClass],
    prescribed: &[Vec3],
    method: SmoothingMethod,
    control: &SolveControl,
) -> Result<SmoothingResult, String> {
    smooth(geom, classes, prescribed, method, control, false, false, &mut None)
}

/// [`smooth_displacement`] whose result does not depend on where the loops of the faces start: on a slip patch the coefficient
/// `1 - n_k^2` is taken as zero below 1e-12 (F-1268, ADR 1353). It matters where the cells are tilted against that patch.
pub fn smooth_displacement_rounded(
    geom: &FvGeometry,
    classes: &[PatchClass],
    prescribed: &[Vec3],
    method: SmoothingMethod,
    control: &SolveControl,
) -> Result<SmoothingResult, String> {
    smooth(geom, classes, prescribed, method, control, true, false, &mut None)
}

/// [`smooth_displacement`] (or with `rounded` [`smooth_displacement_rounded`]) that leaves the points of slip patches where the
/// fit puts them: the caller puts them back on their walls ([`rcfd_mesh::wall_shape::WallShapes::hold`], F-1593, ADR 1678).
pub fn smooth_displacement_free(
    geom: &FvGeometry,
    classes: &[PatchClass],
    prescribed: &[Vec3],
    method: SmoothingMethod,
    control: &SolveControl,
    rounded: bool,
) -> Result<SmoothingResult, String> {
    smooth(geom, classes, prescribed, method, control, rounded, true, &mut None)
}

/// [`smooth_displacement`], with `rounded` [`smooth_displacement_rounded`], with `free` [`smooth_displacement_free`], that keeps in `kept` what does not depend on
/// the displacements, for the next call on the same mesh (F-1594, ADR 1679 D2). The result is that of those functions.
pub fn smooth_displacement_kept(
    geom: &FvGeometry,
    classes: &[PatchClass],
    prescribed: &[Vec3],
    method: SmoothingMethod,
    control: &SolveControl,
    rounded: bool,
    free: bool,
    kept: &mut Option<SmoothingPlan>,
) -> Result<SmoothingResult, String> {
    smooth(geom, classes, prescribed, method, control, rounded, free, kept)
}

/// What the smoothing needs of the mesh, the patch classes and the method alone.
#[derive(Debug, Clone)]
pub struct SmoothingPlan {
    /// What it was made for.
    mesh: Arc<Mesh>,
    classes: Vec<PatchClass>,
    method: SmoothingMethod,
    /// The diffusivity of every face.
    gamma: Vec<f64>,
    /// Per point: 0 interior or none, 1 slip, 2 fixed, 3 prescribed.
    level: Vec<u8>,
    slip_normals: Vec<Vec<Vec3>>,
    /// The cells and the boundary faces (non-empty) round every point.
    cell_samples: Vec<Vec<usize>>,
    face_samples: Vec<Vec<usize>>,
    /// Per point, across periodic faces: the place of the partner's cell shifted by the translation, and that cell.
    extra: Vec<Vec<(Vec3, usize)>>,
}

impl SmoothingPlan {
    fn new(geom: &FvGeometry, classes: &[PatchClass], method: SmoothingMethod) -> Self {
        let mesh = &geom.mesh;
        let (np, n_int) = (mesh.n_points(), geom.n_internal);
        let (cc, cf) = (mesh.cell_centres(), mesh.face_centres());
        // point classification: 0 interior/none, 1 slip, 2 fixed, 3 prescribed
        let mut level = vec![0u8; np];
        let mut slip_normals: Vec<Vec<Vec3>> = vec![Vec::new(); np];
        for (pi, p) in mesh.patches().iter().enumerate() {
            if p.kind == PatchKind::Empty || p.kind == PatchKind::Cyclic {
                continue;
            }
            let lv = match classes[pi] {
                PatchClass::Prescribed => 3,
                PatchClass::Fixed => 2,
                PatchClass::Slip => 1,
            };
            for f in p.faces() {
                for &q in mesh.face_points(f) {
                    level[q] = level[q].max(lv);
                    if lv == 1 {
                        let nrm = geom.normal(f);
                        if !slip_normals[q].iter().any(|m| vec3::dot(*m, nrm) > 1.0 - 1e-9) {
                            slip_normals[q].push(nrm);
                        }
                    }
                }
            }
        }
        // samples around every point: cells and boundary faces (non-empty)
        let mut cell_samples: Vec<Vec<usize>> = vec![Vec::new(); np];
        let mut face_samples: Vec<Vec<usize>> = vec![Vec::new(); np];
        for c in 0..mesh.n_cells() {
            for &f in mesh.cell_faces(c) {
                for &q in mesh.face_points(f) {
                    if !cell_samples[q].contains(&c) {
                        cell_samples[q].push(c);
                    }
                }
            }
        }
        for f in n_int..mesh.n_faces() {
            if geom.empty[f] {
                continue;
            }
            for &q in mesh.face_points(f) {
                face_samples[q].push(f);
            }
        }
        // periodic faces: the cell across the seam, shifted by the periodic translation, completes the stencil
        let mut extra: Vec<Vec<(Vec3, usize)>> = vec![Vec::new(); np];
        for (pi, p) in mesh.patches().iter().enumerate() {
            if p.kind != PatchKind::Cyclic {
                continue;
            }
            if let Some(map) = &geom.periodic_partner[pi] {
                for (local, f) in p.faces().enumerate() {
                    let g = map[local];
                    let shift = vec3::sub(cf[f], cf[g]);
                    let c = mesh.owner()[g];
                    for &q in mesh.face_points(f) {
                        extra[q].push((vec3::add(cc[c], shift), c));
                    }
                }
            }
        }
        SmoothingPlan {
            mesh: mesh.clone(),
            classes: classes.to_vec(),
            method,
            gamma: diffusivity(geom, classes, method),
            level,
            slip_normals,
            cell_samples,
            face_samples,
            extra,
        }
    }

    /// Whether the point `q` takes its prescribed displacement.
    pub(crate) fn is_prescribed(&self, q: usize) -> bool {
        self.level[q] == 3
    }

    /// The plan in `kept` if it is for these, else a new one put there.
    pub(crate) fn of<'a>(
        kept: &'a mut Option<SmoothingPlan>,
        geom: &FvGeometry,
        classes: &[PatchClass],
        method: SmoothingMethod,
    ) -> &'a SmoothingPlan {
        match kept.take() {
            Some(plan) if plan.is_for(geom, classes, method) => kept.insert(plan),
            _ => kept.insert(SmoothingPlan::new(geom, classes, method)),
        }
    }

    fn is_for(&self, geom: &FvGeometry, classes: &[PatchClass], method: SmoothingMethod) -> bool {
        Arc::ptr_eq(&self.mesh, &geom.mesh) && self.classes == classes && self.method == method
    }
}

/// The diffusivity of every face.
fn diffusivity(geom: &FvGeometry, classes: &[PatchClass], method: SmoothingMethod) -> Vec<f64> {
    let mesh = &geom.mesh;
    let (n_int, nf) = (geom.n_internal, mesh.n_faces());
    match method {
        SmoothingMethod::Laplacian => vec![1.0; nf],
        SmoothingMethod::InverseDistance(k) => {
            let mut presc_faces: Vec<usize> = Vec::new();
            for (p, class) in mesh.patches().iter().zip(classes) {
                if p.kind != PatchKind::Empty && p.kind != PatchKind::Cyclic && *class == PatchClass::Prescribed {
                    presc_faces.extend(p.faces());
                }
            }
            if presc_faces.is_empty() {
                vec![1.0; nf]
            } else {
                let cf = mesh.face_centres();
                let targets: Vec<Vec3> = presc_faces.iter().map(|&f| cf[f]).collect();
                (0..nf)
                    .map(|f| {
                        let l = targets
                            .iter()
                            .map(|t| vec3::norm(vec3::sub(cf[f], *t)))
                            .fold(f64::INFINITY, f64::min)
                            .max(1e-12);
                        l.powf(-k)
                    })
                    .collect()
            }
        }
        SmoothingMethod::InverseVolume(k) => {
            let (vol, own, nei) = (mesh.cell_volumes(), mesh.owner(), mesh.neighbour());
            (0..nf)
                .map(|f| {
                    let v = if f < n_int {
                        0.5 * (vol[own[f]] + vol[nei[f]])
                    } else {
                        vol[own[f]]
                    };
                    v.powf(-k)
                })
                .collect()
        }
    }
}

/// The finest share of the wall's displacement by which cells can be told to stand still; the rounding of a residual is below it.
const FINEST: f64 = 1e-13;
/// By how much each further solve reduces the residual when the cells do not stand still yet.
const FURTHER: f64 = 1e-6;

/// The largest move of a cell if each one were put where its neighbours want it, the neighbours held: `|r_i| / a_ii`. Unlike the
/// norm of the residual it does not depend on how stiff the cell is, so the stiff cells beside a moving wall cannot hide the
/// others (F-1688, ADR 1772).
fn largest_move(m: &FvMatrix, x: &[f64]) -> f64 {
    let moves = m.residual(x).into_iter().zip(&m.a.diag).map(|(r, a)| (r / a).abs());
    // a value that is not a number is not lost, as it would be in `f64::max`
    moves.fold(0.0, |most, v| if v > most || v.is_nan() { v } else { most })
}

/// Solve one component of the displacement. The diffusivity of the methods other than `Laplacian` differs by many orders between
/// the cells, and the residual is mostly that of the stiffest, so `control` can be met while the other cells still move; those
/// methods solve on until [`largest_move`] is within `tol_rel` of `scale`. Returns the iterations and the share that is missing.
fn settle(m: &FvMatrix, x: &mut [f64], method: SmoothingMethod, control: &SolveControl, scale: f64) -> (usize, f64) {
    let stats = m.solve(x, control);
    let mut iterations = stats.iterations;
    let aim = control.tol_rel.max(FINEST) * scale;
    if method.is_laplacian() {
        // the default keeps its solve, and says when that has ended at its limit of iterations
        let missing = if stats.converged { 0.0 } else { largest_move(m, x) };
        return (iterations, if missing <= aim { 0.0 } else { missing / scale });
    }
    let mut missing = largest_move(m, x);
    while missing > aim && iterations < control.max_iter {
        let further = SolveControl {
            tol_abs: 0.0,
            tol_rel: FURTHER,
            max_iter: control.max_iter - iterations,
        };
        let stats = m.solve(x, &further);
        iterations += stats.iterations;
        missing = largest_move(m, x);
        if stats.iterations == 0 {
            break;
        }
    }
    (iterations, if missing <= aim { 0.0 } else { missing / scale })
}

fn smooth(
    geom: &FvGeometry,
    classes: &[PatchClass],
    prescribed: &[Vec3],
    method: SmoothingMethod,
    control: &SolveControl,
    rounded: bool,
    free: bool,
    kept: &mut Option<SmoothingPlan>,
) -> Result<SmoothingResult, String> {
    let mesh = &geom.mesh;
    let patches = mesh.patches();
    if classes.len() != patches.len() {
        return Err("smoothing: one patch class per patch is required".into());
    }
    if prescribed.len() != mesh.n_points() {
        return Err("smoothing: one prescribed displacement per mesh point is required".into());
    }
    if geom.periodic_rot.iter().any(|r| r.is_some()) {
        return Err("smoothing: rotationally periodic patches are not supported".into());
    }
    let n = geom.n_cells();
    let n_int = geom.n_internal;
    // boundary conditions of the displacement field
    let mut d = VectorField::uniform("d", geom, vec3::ZERO);
    for (pi, p) in patches.iter().enumerate() {
        if p.kind == PatchKind::Empty || p.kind == PatchKind::Cyclic {
            continue; // empty: no flux; cyclic: periodic coupling (the default condition of the field)
        }
        match classes[pi] {
            PatchClass::Prescribed => {
                let vals: Vec<Vec3> = p
                    .faces()
                    .map(|f| {
                        let ids = mesh.face_points(f);
                        let mut s = vec3::ZERO;
                        for &q in ids {
                            s = vec3::add(s, prescribed[q]);
                        }
                        vec3::scale(s, 1.0 / ids.len() as f64)
                    })
                    .collect();
                d.set_bc(geom, &p.name, Box::new(FixedValue(Profile::PerFace(vals))))
                    .map_err(|e| e.to_string())?;
            }
            PatchClass::Fixed => d
                .set_bc(geom, &p.name, Box::new(FixedValue::vector(vec3::ZERO)))
                .map_err(|e| e.to_string())?,
            PatchClass::Slip => d.set_bc(geom, &p.name, Box::new(Symmetry)).map_err(|e| e.to_string())?,
        }
    }
    let plan = SmoothingPlan::of(kept, geom, classes, method);
    // solve each active component (non-orthogonal passes re-using the least-squares gradient)
    let mut iterations = 0;
    let mut unsettled = 0.0f64;
    let scale = (0..prescribed.len())
        .filter(|&q| plan.is_prescribed(q))
        .map(|q| vec3::norm(prescribed[q]))
        .fold(1e-300, f64::max);
    for k in 0..3 {
        if !geom.active[k] {
            continue;
        }
        let mut bc = d.boundary_coeffs(geom, k);
        if rounded {
            round_fixed_values(&mut bc);
        }
        let mut x: Vec<f64> = vec![0.0; n];
        let mut grad: Option<Vec<Vec3>> = None;
        let mut missing = 0.0;
        for _pass in 0..6 {
            let m = laplacian(geom, &plan.gamma, &bc, grad.as_deref());
            let before = x.clone();
            let spent;
            // where the products stay on this thread, the vector loops between them do too (F-1722, ADR 1787)
            let mut solve = || settle(&m, &mut x, method, control, scale);
            (spent, missing) = match FaceRows::for_short_loops(&m.a.addr) {
                Some(_) => solve(),
                None => alone(solve),
            };
            iterations += spent;
            let bv: Vec<f64> = bc
                .iter()
                .enumerate()
                .map(|(i, c)| c.value(x[mesh.owner()[n_int + i]]))
                .collect();
            grad = Some(least_squares(geom, &x, &bv));
            let change = x.iter().zip(&before).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
            let scale = x.iter().fold(0.0f64, |a, b| a.max(b.abs())).max(1e-300);
            if change <= 1e-14 * scale {
                break;
            }
        }
        if missing > unsettled || missing.is_nan() {
            unsettled = missing;
        }
        for c in 0..n {
            d.values[c][k] = x[c];
        }
    }
    let displacement = reconstruct_points(geom, &d, prescribed, plan, free);
    Ok(SmoothingResult {
        displacement,
        iterations,
        unsettled,
    })
}

/// Solve a small dense system by Gaussian elimination with partial pivoting; `None` when singular.
fn solve_small(a: &mut [[f64; 4]; 4], b: &mut [[f64; 3]; 4], n: usize) -> Option<()> {
    for col in 0..n {
        let piv = (col..n).max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))?;
        if a[piv][col].abs() < 1e-14 * (1.0 + a[0][0].abs()) {
            return None;
        }
        a.swap(col, piv);
        b.swap(col, piv);
        for r in col + 1..n {
            let f = a[r][col] / a[col][col];
            for c in col..n {
                a[r][c] -= f * a[col][c];
            }
            for c in 0..3 {
                b[r][c] -= f * b[col][c];
            }
        }
    }
    for col in (0..n).rev() {
        for c in 0..3 {
            let mut s = b[col][c];
            for j in col + 1..n {
                s -= a[col][j] * b[j][c];
            }
            b[col][c] = s / a[col][col];
        }
    }
    Some(())
}

fn reconstruct_points(
    geom: &FvGeometry,
    d: &VectorField,
    prescribed: &[Vec3],
    plan: &SmoothingPlan,
    free: bool,
) -> Vec<Vec3> {
    let mesh = &geom.mesh;
    let n_int = geom.n_internal;
    let (cc, cf, pts) = (mesh.cell_centres(), mesh.face_centres(), mesh.points());
    let bv = d.boundary_values(geom);
    let active: Vec<usize> = (0..3).filter(|&k| geom.active[k]).collect();
    let na = active.len();
    map_costly(mesh.n_points(), |q| {
        if plan.level[q] == 3 {
            return prescribed[q];
        }
        if plan.level[q] == 2 {
            return vec3::ZERO;
        }
        // weighted linear fit  d(x) = a + G (x - x_q)
        let mut m = [[0.0; 4]; 4];
        let mut rhs = [[0.0; 3]; 4];
        let mut add = |x: Vec3, v: Vec3| {
            let dx = vec3::sub(x, pts[q]);
            let w = 1.0 / vec3::dot(dx, dx).max(1e-300);
            let mut phi = [0.0; 4];
            phi[0] = 1.0;
            for (j, &k) in active.iter().enumerate() {
                phi[j + 1] = dx[k];
            }
            for i in 0..=na {
                for j in 0..=na {
                    m[i][j] += w * phi[i] * phi[j];
                }
                for c in 0..3 {
                    rhs[i][c] += w * phi[i] * v[c];
                }
            }
        };
        for &c in &plan.cell_samples[q] {
            add(cc[c], d.values[c]);
        }
        for &f in &plan.face_samples[q] {
            add(cf[f], bv[f - n_int]);
        }
        for &(x, c) in &plan.extra[q] {
            add(x, d.values[c]);
        }
        let mut val = match solve_small(&mut m, &mut rhs, na + 1) {
            Some(()) => rhs[0],
            None => {
                // degenerate stencil: inverse-distance weighted mean of the samples
                let (mut s, mut ws) = (vec3::ZERO, 0.0);
                for &c in &plan.cell_samples[q] {
                    let w = 1.0 / vec3::norm(vec3::sub(cc[c], pts[q])).max(1e-300);
                    s = vec3::add(s, vec3::scale(d.values[c], w));
                    ws += w;
                }
                vec3::scale(s, 1.0 / ws.max(1e-300))
            }
        };
        for k in 0..3 {
            if !geom.active[k] {
                val[k] = 0.0;
            }
        }
        if plan.level[q] == 1 && !free {
            for nrm in &plan.slip_normals[q] {
                let s = vec3::dot(val, *nrm);
                val = vec3::sub(val, vec3::scale(*nrm, s));
            }
        }
        val
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcfd_mesh::gen::{box_mesh, Grading};
    use std::sync::Arc;

    fn tight() -> SolveControl {
        SolveControl {
            tol_abs: 1e-16,
            tol_rel: 1e-14,
            max_iter: 5000,
        }
    }

    #[test]
    fn affine_displacement_is_reproduced() {
        let m = box_mesh(
            [4, 3, 3],
            [1.2, 1.0, 0.8],
            [Grading::Expansion(3.0), Grading::Expansion(2.0), Grading::Uniform],
        )
        .unwrap();
        let g = FvGeometry::new(Arc::new(m)).unwrap();
        let a = [[0.10, -0.05, 0.02], [0.03, 0.08, -0.04], [-0.02, 0.06, 0.05]];
        let b = [0.1, -0.2, 0.05];
        let aff = |p: Vec3| -> Vec3 { [0, 1, 2].map(|i| a[i][0] * p[0] + a[i][1] * p[1] + a[i][2] * p[2] + b[i]) };
        let presc: Vec<Vec3> = g.mesh.points().iter().map(|&p| aff(p)).collect();
        let classes = vec![PatchClass::Prescribed; g.mesh.patches().len()];
        let r = smooth_displacement(&g, &classes, &presc, SmoothingMethod::Laplacian, &tight()).unwrap();
        let err = r
            .displacement
            .iter()
            .zip(g.mesh.points())
            .map(|(d, &p)| vec3::norm(vec3::sub(*d, aff(p))))
            .fold(0.0, f64::max);
        assert!(err < 1e-12, "{err}");
    }
}
