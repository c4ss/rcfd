//! The convection of omega with face values rebuilt from omega times the distance to the wall, which does not change from cell to cell
//! in the layer of the logarithmic law (F-1760, ADR 1816).

use rcfd_fv::bc::FaceCoeffs;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::gradient::{least_squares, point_neighbour_gradient};
use rcfd_fv::{FvGeometry, FvMatrix};

/// The value of the option `omega_face_value` of a model.
pub(crate) fn mode(value: &str) -> Result<bool, String> {
    match value {
        "omega" => Ok(false),
        "omega_times_distance" => Ok(true),
        v => Err(format!("omega_face_value = '{v}': use omega or omega_times_distance")),
    }
}

/// `div(phi omega)`: the scheme acts on `z = omega d`, and a face carries `z` over its own distance. Omega stays the unknown.
/// `near` and `at_face` are the distances of the cell and face centres; `bc` the conditions of omega.
pub(crate) fn convect(
    g: &FvGeometry,
    phi: &[f64],
    omega: &[f64],
    bc: &[FaceCoeffs],
    scheme: ConvScheme,
    near: &[f64],
    at_face: &[f64],
    assemble: fn(&FvGeometry, &[f64], &[f64], &[FaceCoeffs], ConvScheme, Option<&[[f64; 3]]>) -> FvMatrix,
) -> FvMatrix {
    let (own, nei, n_int) = (g.mesh.owner(), g.mesh.neighbour(), g.n_internal);
    let z: Vec<f64> = omega.iter().zip(near).map(|(w, d)| w * d).collect();
    // no flow through a wall, where the distance vanishes
    let flux: Vec<f64> = phi
        .iter()
        .zip(at_face)
        .map(|(&p, &d)| if p == 0.0 { 0.0 } else { p / d })
        .collect();
    // the value of a face: a given omega times the distance of the face, a partner's omega times the distance of the partner
    let mut bz: Vec<FaceCoeffs> = bc
        .iter()
        .enumerate()
        .map(|(i, c)| FaceCoeffs {
            b: c.b * at_face[n_int + i],
            ..*c
        })
        .collect();
    for (pi, p) in g.mesh.patches().iter().enumerate() {
        if let Some(partner) = &g.periodic_partner[pi] {
            for (f, &q) in p.faces().zip(partner) {
                bz[f - n_int].b = bc[f - n_int].b * near[own[q]];
            }
        }
    }
    let grad = scheme.needs_gradient().then(|| {
        // at a wall z has no value of its own: that of the cell
        let sides: Vec<f64> = bz
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let cell = z[own[n_int + i]];
                if at_face[n_int + i] <= 1e-9 * near[own[n_int + i]] {
                    cell
                } else {
                    c.value(cell)
                }
            })
            .collect();
        point_neighbour_gradient(g, scheme, &z, &sides, &[]).unwrap_or_else(|| least_squares(g, &z, &sides))
    });
    let mut m = assemble(g, &flux, &z, &bz, scheme, grad.as_deref());
    // from z back to omega: every column times the distance of its cell
    m.a.diag.iter_mut().zip(near).for_each(|(a, d)| *a *= d);
    for f in 0..n_int {
        m.a.upper[f] *= near[nei[f]];
        m.a.lower[f] *= near[own[f]];
    }
    m
}
