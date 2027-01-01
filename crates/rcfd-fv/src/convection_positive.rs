//! Convection of a quantity that must stay positive, such as `k` or `omega`, with a limited scheme on tetrahedra, pyramids and
//! prisms (F-1764, ADR 1820).
//!
//! The limiter needs the value one cell further upstream. Behind a cell of six faces there is one; [`crate::convection`] takes
//! `phi_d - 2 grad(phi_u) . d` for it, which on bricks is that value. On a tetrahedron it is the value of no cell, and it can lie
//! below everything that flows into the cell. The limiter then stays open in a low point, and the cell sinks to zero.

use crate::bc::FaceCoeffs;
use crate::convection::{convection, convection_masked, ConvScheme};
use crate::fvmatrix::FvMatrix;
use crate::geometry::FvGeometry;
use rcfd_core::vec3::{self, Vec3};

/// [`convection`], except on the internal faces whose upwind cell has fewer than six faces, for a limited scheme. There the value
/// further upstream is kept between the lowest and the highest value that flows into the upwind cell, and the face value is a
/// multiple `kappa >= 0` of the value of the upwind cell in the matrix, so that a positive field stays positive.
pub fn convection_positive(
    geom: &FvGeometry,
    flux: &[f64],
    cells: &[f64],
    bc: &[FaceCoeffs],
    scheme: ConvScheme,
    grad: Option<&[Vec3]>,
) -> FvMatrix {
    let (ConvScheme::Tvd(limiter), Some(grad)) = (scheme, grad) else {
        return convection(geom, flux, cells, bc, scheme, grad);
    };
    let mesh = &geom.mesh;
    let (own, nei, n_int) = (mesh.owner(), mesh.neighbour(), geom.n_internal);
    let ends = |f: usize| {
        if flux[f] >= 0.0 {
            (own[f], nei[f])
        } else {
            (nei[f], own[f])
        }
    };
    let few = |c: usize| mesh.cell_faces(c).len() < 6;
    let here: Vec<bool> = (0..mesh.n_faces()).map(|f| f < n_int && few(ends(f).0)).collect();
    if !here.contains(&true) {
        return convection(geom, flux, cells, bc, scheme, Some(grad));
    }
    let mut m = convection_masked(geom, flux, cells, bc, scheme, Some(grad), &here);
    // the lowest and the highest value that flows into every cell
    let mut range = vec![(f64::INFINITY, f64::NEG_INFINITY); mesh.n_cells()];
    let mut comes = |c: usize, value: f64| {
        let (lo, hi) = range[c];
        range[c] = (lo.min(value), hi.max(value));
    };
    for f in 0..mesh.n_faces() {
        if f < n_int {
            let (u, d) = ends(f);
            if flux[f] != 0.0 {
                comes(d, cells[u]);
            }
        } else if flux[f] < 0.0 && !geom.empty[f] {
            let co = &bc[f - n_int];
            let coupled = geom.coupled_face[f - n_int] && co.a > 0.0 && co.a < 1.0;
            let value = if coupled {
                co.b / (1.0 - co.a)
            } else {
                co.a * cells[own[f]] + co.b
            };
            comes(own[f], value);
        }
    }
    for f in (0..n_int).filter(|&f| here[f]) {
        let (u, d) = ends(f);
        let forward = flux[f] >= 0.0;
        let (pu, pd) = (cells[u], cells[d]);
        let (lo, hi) = range[u];
        let rise = pd - pu;
        // nothing flows in, or the two cells are equal: upwind
        let more = if lo <= hi && rise.abs() > 1e-300 && pu > 0.0 {
            let way = vec3::scale(geom.delta[f], if forward { 1.0 } else { -1.0 });
            let upstream = (pd - 2.0 * vec3::dot(grad[u], way)).clamp(lo, hi);
            let weight = if forward {
                1.0 - geom.weights[f]
            } else {
                geom.weights[f]
            };
            (limiter.psi((pu - upstream) / rise) * weight).min(1.0) * rise / pu
        } else {
            0.0
        };
        let carried = flux[f].abs() * (1.0 + more).max(0.0);
        let upwind = flux[f].abs();
        m.a.diag[u] += carried - upwind;
        let beside = if forward { &mut m.a.lower[f] } else { &mut m.a.upper[f] };
        *beside = -carried;
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::convection::TvdLimiter;
    use rcfd_mesh::gen::{box_mesh, Grading};
    use std::sync::Arc;

    const SCHEMES: [ConvScheme; 3] = [
        ConvScheme::Tvd(TvdLimiter::VanLeer),
        ConvScheme::Tvd(TvdLimiter::Minmod),
        ConvScheme::Tvd(TvdLimiter::Superbee),
    ];

    /// B-5 (ADR 1820): bricks take the path they had, bit for bit.
    #[test]
    fn bricks_keep_every_bit() {
        for grading in [Grading::Uniform, Grading::Expansion(6.0)] {
            let mesh = box_mesh([7, 5, 4], [1.0, 0.7, 0.4], [grading, Grading::Uniform, grading]).unwrap();
            let g = FvGeometry::new(Arc::new(mesh)).unwrap();
            let noise = |i: usize, s: f64| ((i as f64 * s).sin() * 43758.5453).fract();
            let flux: Vec<f64> = (0..g.mesh.n_faces()).map(|f| noise(f + 1, 12.9898)).collect();
            let x: Vec<f64> = (0..g.n_cells()).map(|c| 1.1 + noise(c + 1, 78.233)).collect();
            let fixed = FaceCoeffs {
                a: 0.0,
                b: 1.0,
                c: 0.0,
                d: 0.0,
            };
            let bc = vec![fixed; g.mesh.n_boundary_faces()];
            let grad = crate::gradient::least_squares(&g, &x, &vec![1.0; bc.len()]);
            for scheme in SCHEMES {
                let old = convection(&g, &flux, &x, &bc, scheme, Some(&grad));
                let new = convection_positive(&g, &flux, &x, &bc, scheme, Some(&grad));
                let bits = |m: &FvMatrix| -> Vec<u64> {
                    let all = [&m.a.diag, &m.a.lower, &m.a.upper, &m.b];
                    all.into_iter().flatten().map(|v| v.to_bits()).collect()
                };
                assert!(bits(&old) == bits(&new), "B-5 {scheme:?}");
            }
        }
    }
}
