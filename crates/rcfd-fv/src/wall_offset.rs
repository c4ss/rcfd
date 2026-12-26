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

use crate::bc::FaceCoeffs;
use crate::field::VectorField;
use crate::geometry::FvGeometry;
use crate::gradient::least_squares_at;
use rcfd_core::vec3::{self, Vec3};
use rcfd_linalg::vecops::each_entry;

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
