//! The pressure coupling with each velocity component's own momentum diagonal (`per_component_rau`; ADR 1196 for VOF, ADR 1479
//! for variable density, ADR 1506 for the other single-phase kernels): `rAU_k = V / a_kk` in the cells and, the momentum
//! equations projected on the face normal, `sum_k n_k^2 interp(rAU_k)` on the faces.

use crate::geometry::FvGeometry;
use crate::pressure::face_interpolate;
use rcfd_core::vec3::{self, Vec3};

/// `sum_k n_k^2 interp(r_k)` on every face.
pub(crate) fn on_faces(g: &FvGeometry, r: &[Vec3]) -> Vec<f64> {
    let sf = g.mesh.face_area_vectors();
    let mut out = vec![0.0; g.mesh.n_faces()];
    for k in 0..3 {
        let of_k: Vec<f64> = r.iter().map(|v| v[k]).collect();
        for (f, v) in face_interpolate(g, &of_k).into_iter().enumerate() {
            out[f] += v * sf[f][k] * sf[f][k] / vec3::dot(sf[f], sf[f]).max(1e-300);
        }
    }
    out
}

/// `sum_k n_k^2 r_k` of one cell along the normal `n`.
pub(crate) fn along(r: &Vec3, n: Vec3) -> f64 {
    (0..3).map(|k| n[k] * n[k] * r[k]).sum()
}

/// `V / a_kk` in every cell; zero for a component without a matrix (an empty list).
pub(crate) fn in_cells(vol: &[f64], diag: &[Vec<f64>; 3]) -> Vec<Vec3> {
    (0..vol.len())
        .map(|c| [0, 1, 2].map(|k| diag[k].get(c).map_or(0.0, |a| vol[c] / a)))
        .collect()
}
