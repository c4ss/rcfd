//! The offset of a wall cell's centre from the normal of its wall face (F-1447, ADR 1583; opt-in).
//!
//! With `d = x_f - x_c`, `n` the unit normal and `dn = d . n`, the centre lies aside of the face normal by `e = d - dn n`. The
//! one-sided difference `(u_f - u_c)/dn` then holds the change of `u` along the wall as well:
//!
//! ```text
//! du/dn = (u_f - u_c)/dn - (e/dn) . grad u
//! ```
//!
//! The gradient is that of the wall cell, which [`laplacian`](crate::diffusion::laplacian) takes for the same term when it is given
//! one. Least squares is exact for a linear field, so a rigid rotation added to the flow changes no traction.
//!
//! In a curved profile that gradient is far off on tetrahedra. [`change_of_wall`] takes the change along the wall from the velocity
//! of the wall itself instead, and [`take_change_of_wall`] puts it into the momentum equation (F-1752, ADR 1808; opt-in).

use crate::bc::FaceCoeffs;
use crate::field::VectorField;
use crate::geometry::FvGeometry;
use crate::gradient::least_squares_at;
use rcfd_core::vec3::{self, Vec3};
use rcfd_linalg::vecops::each_entry;
use std::collections::HashMap;

/// `e/dn` of the boundary face `f`: a vector along the face, zero where the owner's centre lies on the face normal.
pub fn offset_over_distance(geom: &FvGeometry, f: usize) -> Vec3 {
    let n = geom.normal(f);
    let d = geom.delta[f];
    vec3::scale(
        vec3::sub(d, vec3::scale(n, vec3::dot(d, n))),
        1.0 / geom.dn[f - geom.n_internal],
    )
}

/// The change of each velocity component along the wall that the one-sided slope of each face of `faces` holds,
/// `(e/dn) . grad u_k`: to be subtracted from `(u_f - u_c)/dn`. Zero on empty faces and in the components without a fixed value.
pub fn slopes(geom: &FvGeometry, u: &VectorField, faces: std::ops::Range<usize>) -> Vec<Vec3> {
    let own = geom.mesh.owner();
    let at: Vec<usize> = faces.clone().map(|f| own[f]).collect();
    let mut out = vec![vec3::ZERO; faces.len()];
    for k in 0..3 {
        let bc = u.boundary_coeffs(geom, k);
        let cells: Vec<f64> = u.values.iter().map(|v| v[k]).collect();
        let bvals: Vec<f64> = (0..bc.len())
            .map(|i| bc[i].value(cells[own[geom.n_internal + i]]))
            .collect();
        let grad = least_squares_at(geom, &cells, &bvals, &at);
        for ((f, g), s) in faces.clone().zip(&grad).zip(&mut out) {
            if !geom.empty[f] && bc[f - geom.n_internal].a == 0.0 {
                s[k] = vec3::dot(offset_over_distance(geom, f), *g);
            }
        }
    }
    out
}

/// Add to the right-hand side `b` of a diffusion operator assembled **without** a gradient the term of its boundary faces with a
/// fixed value, `-gamma |S| (e/dn) . grad`: the one the operator adds itself when it has the gradient. `cells` and `bvals` are
/// the values of the cells and of the boundary faces.
pub fn add_to_rhs(geom: &FvGeometry, gamma: &[f64], bc: &[FaceCoeffs], cells: &[f64], bvals: &[f64], b: &mut [f64]) {
    let mesh = &geom.mesh;
    let faces: Vec<usize> = (geom.n_internal..mesh.n_faces())
        .filter(|&f| !geom.empty[f] && bc[f - geom.n_internal].a == 0.0)
        .collect();
    let at: Vec<usize> = faces.iter().map(|&f| mesh.owner()[f]).collect();
    let grad = least_squares_at(geom, cells, bvals, &at);
    let mut add = vec![0.0; mesh.n_cells()];
    for ((&f, &c), g) in faces.iter().zip(&at).zip(&grad) {
        add[c] -= gamma[f] * vec3::norm(mesh.face_area_vectors()[f]) * vec3::dot(offset_over_distance(geom, f), *g);
    }
    each_entry(b, |c, b| *b += add[c]);
}

/// The change of the velocity along the wall over the offset of each face of `faces`, `(e/dn) . grad u`, from the velocities `ub` of the
/// boundary faces alone (index `f - n_internal`; F-1752, ADR 1808 D1). The gradient is the least-squares fit to the faces of `faces`
/// that share a point with the face, with the weights `1/distance^2`. Zero for a wall at rest or in translation, exact for a
/// rigid motion, on a curved wall too. `faces` are those of one patch.
pub fn change_of_wall(geom: &FvGeometry, ub: &[Vec3], faces: std::ops::Range<usize>) -> Vec<Vec3> {
    let mesh = &geom.mesh;
    let at = |f: usize| ub[f - geom.n_internal];
    let mut out = vec![vec3::ZERO; faces.len()];
    if faces.clone().all(|f| at(f) == at(faces.start)) {
        return out;
    }
    let mut at_point: HashMap<usize, Vec<usize>> = HashMap::new();
    for f in faces.clone() {
        for &p in mesh.face_points(f) {
            at_point.entry(p).or_default().push(f);
        }
    }
    let centres = mesh.face_centres();
    let mut near = Vec::new();
    for (f, out) in faces.zip(&mut out) {
        let offset = offset_over_distance(geom, f);
        if geom.empty[f] || vec3::norm(offset) == 0.0 {
            continue;
        }
        near.clear();
        for p in mesh.face_points(f) {
            near.extend(at_point[p].iter().copied().filter(|k| *k != f));
        }
        near.sort_unstable();
        near.dedup();
        // axes: the offset, across it in the face, the normal
        let n = geom.normal(f);
        let t1 = vec3::unit(offset);
        let axes = [t1, vec3::cross(n, t1), n];
        let (mut m, mut r) = ([[0.0; 3]; 3], [vec3::ZERO; 3]);
        for &k in &near {
            let d = vec3::sub(centres[k], centres[f]);
            let w = 1.0 / vec3::dot(d, d).max(1e-300);
            let x = axes.map(|a| vec3::dot(d, a));
            let du = vec3::sub(at(k), at(f));
            for i in 0..3 {
                for j in 0..3 {
                    m[i][j] += w * x[i] * x[j];
                }
                vec3::axpy(&mut r[i], w * x[i], du);
            }
        }
        // the first row of the inverse in the face, the one along the offset
        let (trace, det) = (m[0][0] + m[1][1], m[0][0] * m[1][1] - m[0][1] * m[0][1]);
        if trace <= 0.0 {
            continue;
        }
        let in_face = |a: f64, b: f64| {
            if det > 1e-10 * trace * trace {
                [(m[1][1] * a - m[0][1] * b) / det, (m[0][0] * b - m[0][1] * a) / det]
            } else {
                // all neighbours on one line: the least-norm solution, `m / trace^2` being the inverse on that line
                let t2 = trace * trace;
                [(m[0][0] * a + m[0][1] * b) / t2, (m[0][1] * a + m[1][1] * b) / t2]
            }
        };
        // on a curved wall the neighbours lie beside the plane of the face as well: the slope across the wall is fitted with them
        let q = in_face(m[0][2], m[1][2]);
        let left = m[2][2] - q[0] * m[0][2] - q[1] * m[1][2];
        for k in 0..3 {
            let mut slope = in_face(r[0][k], r[1][k])[0];
            if left > 1e-8 * trace {
                let across = (r[2][k] - q[0] * r[0][k] - q[1] * r[1][k]) / left;
                slope -= q[0] * across;
            }
            out[k] = vec3::norm(offset) * slope;
        }
    }
    out
}

/// On the faces `walls` (each with its [`change_of_wall`]) put the wall's own change along the wall into the right-hand side `b` of the
/// diffusion of velocity component `k`, in place of the one of the cell's gradient that the operator added; `grad` are the gradients
/// it was given, `None` if it added nothing (ADR 1808 D2).
#[allow(clippy::too_many_arguments)]
pub fn take_change_of_wall(
    geom: &FvGeometry,
    gamma: &[f64],
    bc: &[FaceCoeffs],
    grad: Option<&[Vec3]>,
    walls: &[(usize, Vec3)],
    k: usize,
    b: &mut [f64],
) {
    let mesh = &geom.mesh;
    for &(f, change) in walls {
        if geom.empty[f] || bc[f - geom.n_internal].a != 0.0 {
            continue;
        }
        let c = mesh.owner()[f];
        let of_cell = grad.map_or(0.0, |g| vec3::dot(offset_over_distance(geom, f), g[c]));
        b[c] += gamma[f] * vec3::norm(mesh.face_area_vectors()[f]) * (of_cell - change[k]);
    }
}
