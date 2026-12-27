//! The kink of the pressure at a face between two resistances (F-1445, ADR 1588). In a cell with the momentum sink `-K u` the
//! pressure of a uniform flow falls with the slope `-K u`; at the edge of a porous zone the slope changes at the face.
//!
//! Notation: `w` the owner weight of the face, `D` the distance of the two centres along the normal, `u_n = phi / |S|`.

use crate::geometry::FvGeometry;
use rcfd_core::vec3::{self, Vec3};

/// Which parts of the repair act. The case file knows `Off` and `Both`; the single parts separate the two causes in a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EdgeRepair {
    /// None (default).
    #[default]
    Off,
    /// The face pressure of the cell gradients alone.
    FacePressure,
    /// The flux of the pressure equation alone.
    Flux,
    /// Both.
    Both,
}

impl EdgeRepair {
    /// The cell gradients see the pressure of the kink.
    pub fn face_pressure(self) -> bool {
        matches!(self, Self::FacePressure | Self::Both)
    }

    /// The flux of the pressure equation sees the mean of the products.
    pub fn flux(self) -> bool {
        matches!(self, Self::Flux | Self::Both)
    }
}

/// The internal faces between two cells of different resistance, with `K_N - K_P`.
fn edges<'a>(geom: &'a FvGeometry, sink: &'a [f64]) -> impl Iterator<Item = (usize, f64)> + 'a {
    let (own, nei) = (geom.mesh.owner(), geom.mesh.neighbour());
    (0..geom.n_internal)
        .map(move |f| (f, sink[nei[f]] - sink[own[f]]))
        .filter(move |&(f, step)| step != 0.0 && !geom.empty[f])
}

/// How far the pressure at each internal face lies above the linear value between the two centres:
/// `w (1 - w) D (K_N - K_P) u_n`; zero where the resistances agree.
pub fn face_pressure_steps(geom: &FvGeometry, sink: &[f64], phi: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; geom.mesh.n_faces()];
    for (f, step) in edges(geom, sink) {
        let s = geom.mesh.face_area_vectors()[f];
        let w = geom.weights[f];
        // D u_n = |S . d| phi / |S|^2
        let along = vec3::dot(s, geom.delta[f]).abs() / vec3::dot(s, s);
        out[f] = w * (1.0 - w) * along * step * phi[f];
    }
    out
}

/// Add those steps to the Green-Gauss gradients of the two cells.
pub fn add_to_gradient(geom: &FvGeometry, steps: &[f64], grad: &mut [Vec3]) {
    let mesh = &geom.mesh;
    let (own, nei, sf, vol) = (
        mesh.owner(),
        mesh.neighbour(),
        mesh.face_area_vectors(),
        mesh.cell_volumes(),
    );
    for f in (0..geom.n_internal).filter(|&f| steps[f] != 0.0) {
        vec3::axpy(&mut grad[own[f]], steps[f] / vol[own[f]], sf[f]);
        vec3::axpy(&mut grad[nei[f]], -steps[f] / vol[nei[f]], sf[f]);
    }
}

/// Divide the flux and the face coefficient of the pressure equation by `1 + g`, `g = interp(r) K_d - interp(r K)`, with
/// `K_d = (1 - w) K_P + w K_N` the mean resistance between the centres and `r(c, f)` the `rAU` of cell `c` that face `f` takes. A
/// uniform flow through a step of the resistance then solves the pressure equation. `r K < 1`, so `1 + g > 0`.
pub fn correct_flux(
    geom: &FvGeometry,
    sink: &[f64],
    r: impl Fn(usize, usize) -> f64,
    phi_hby_a: &mut [f64],
    gamma: &mut [f64],
) {
    let (own, nei) = (geom.mesh.owner(), geom.mesh.neighbour());
    for (f, _) in edges(geom, sink) {
        let (w, o, n) = (geom.weights[f], own[f], nei[f]);
        let (ro, rn) = (w * r(o, f), (1.0 - w) * r(n, f));
        let between = (1.0 - w) * sink[o] + w * sink[n];
        let den = 1.0 + (ro + rn) * between - (ro * sink[o] + rn * sink[n]);
        phi_hby_a[f] /= den;
        gamma[f] /= den;
    }
}
