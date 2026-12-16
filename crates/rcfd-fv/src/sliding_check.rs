//! A flow check that sees the rotor mesh flux of a sliding interface (F-250, ADR 1123, ADR 0216 question 7).
//!
//! A dropped rotor mesh flux carries the rotor's cell values rigidly with the rotor; for a radial flow
//! `u = U r_i / r r_hat` that adds a swirl `Omega U r_i / r theta_hat`, which the pressure projection keeps (ADR 1123 D2).
//! So, on a flow whose exact solution has no swirl about the rotor axis, the largest swirl is an error measure that a
//! wrong rotor mesh flux raises by more than an order of magnitude.

use rcfd_core::vec3::{self, Vec3};

/// Largest `abs(u_c . e_theta(c))` over `cells`, with `e_theta = a x (x_c - o) / |a x (x_c - o)|` and `a` the unit
/// `axis`. A cell whose centre lies on the axis has no azimuth and is passed over.
pub fn swirl_max(centres: &[Vec3], u: &[Vec3], cells: &[usize], origin: Vec3, axis: Vec3) -> f64 {
    let a = vec3::unit(axis);
    cells.iter().fold(0.0f64, |acc, &c| {
        let t = vec3::cross(a, vec3::sub(centres[c], origin));
        let n = vec3::norm(t);
        if n == 0.0 {
            acc
        } else {
            acc.max(vec3::dot(u[c], t).abs() / n)
        }
    })
}
