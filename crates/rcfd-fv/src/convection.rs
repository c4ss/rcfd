//! Convection operator `div(F phi)` in conservative form.
//!
//! The implicit part always uses first-order upwind (an M-matrix, hence
//! unconditionally bounded); higher-order schemes are added by deferred
//! correction `F (phi_HO - phi_UD)` evaluated from the current iterate and
//! moved to the right-hand side. Repeated assembly/solve iterations
//! converge to the pure higher-order solution.

use crate::bc::FaceCoeffs;
use crate::fvmatrix::FvMatrix;
use crate::geometry::FvGeometry;
use rayon::prelude::*;
use rcfd_core::vec3::{self, Vec3};
use rcfd_linalg::vecops::{each_entry, map_indexed, run_serial};

/// Flux-limiter functions `psi(r)` for TVD schemes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TvdLimiter {
    /// `max(0, min(1, r))`
    Minmod,
    /// `(r + |r|) / (1 + |r|)`
    VanLeer,
    /// `(r^2 + r) / (r^2 + 1)` for `r > 0`
    VanAlbada,
    /// `max(0, min(2r, 1), min(r, 2))`
    Superbee,
    /// `max(0, min(2r, (1 + r)/2, 2))`
    Muscl,
    /// `max(0, min(2r, (1 + 2r)/3, 2))`
    Koren,
    /// High-resolution bounded blend of central and upwind (Gamma scheme, ADR 0016): `min(1, phi~_C / beta_m)` with
    /// `phi~_C = r/(1 + r)` for `r > 0`, zero otherwise. The parameter is `beta_m` in `[0.1, 0.5]`.
    Gamma(f64),
    /// Roe-Sweby compressive family `max(0, min(k r, 1), min(r, k))`, `k` in `[0, 2]` (0 upwind-like, 1 minmod, 2 superbee).
    Compressive(f64),
    /// Bounded central differencing: central where the normalised variable is in the bounded region, upwind elsewhere
    /// (`clamp(r, 0, 1)`, the minmod curve on the normalised variable diagram).
    BoundedCentral,
}

impl TvdLimiter {
    /// Evaluate the limiter.
    pub fn psi(self, r: f64) -> f64 {
        match self {
            TvdLimiter::Minmod => r.clamp(0.0, 1.0),
            TvdLimiter::VanLeer => (r + r.abs()) / (1.0 + r.abs()),
            TvdLimiter::VanAlbada => {
                if r > 1e150 {
                    // r * r overflows (NaN for r > 1.34e154, ADR 0062); the algebraically identical form cannot.
                    if r.is_infinite() {
                        1.0
                    } else {
                        (r + 1.0) / (r + 1.0 / r)
                    }
                } else if r > 0.0 {
                    (r * r + r) / (r * r + 1.0)
                } else {
                    0.0
                }
            }
            TvdLimiter::Superbee => (2.0 * r).min(1.0).max(r.min(2.0)).max(0.0),
            TvdLimiter::Muscl => (2.0 * r).min(0.5 * (1.0 + r)).clamp(0.0, 2.0),
            TvdLimiter::Koren => (2.0 * r).min((1.0 + 2.0 * r) / 3.0).clamp(0.0, 2.0),
            TvdLimiter::Gamma(beta_m) => {
                if r > 0.0 {
                    (r / (1.0 + r) / beta_m).min(1.0)
                } else {
                    0.0
                }
            }
            TvdLimiter::Compressive(k) => (k * r).min(1.0).max(r.min(k)).max(0.0),
            TvdLimiter::BoundedCentral => r.clamp(0.0, 1.0),
        }
    }
}

/// Face interpolation scheme for convected quantities.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConvScheme {
    /// First-order upwind.
    Upwind,
    /// Linear (central) interpolation.
    Central,
    /// Second-order upwind with the upwind-cell gradient.
    LinearUpwind,
    /// QUICK (quadratic upstream interpolation).
    Quick,
    /// Limited second-order (TVD) with the given limiter.
    Tvd(TvdLimiter),
    /// Specified blend `(1 - beta) upwind + beta central` (`beta = 0` upwind, `beta = 1` central).
    Blended(f64),
}

impl ConvScheme {
    /// Whether the scheme needs cell gradients.
    pub fn needs_gradient(self) -> bool {
        !matches!(self, ConvScheme::Upwind | ConvScheme::Central | ConvScheme::Blended(_))
    }

    /// Fraction of the central correction applied on periodic (coupled) faces, whose neighbour value is lagged. The
    /// existing schemes apply all of it (unbounded there, kept for bit-identical baselines); the schemes added in
    /// ADR 0016 keep the upwind matrix there (`Blended` scales the correction by its factor).
    fn periodic_correction(self) -> f64 {
        match self {
            ConvScheme::Upwind => 0.0,
            ConvScheme::Blended(b) => b,
            ConvScheme::Tvd(TvdLimiter::Gamma(_) | TvdLimiter::Compressive(_) | TvdLimiter::BoundedCentral) => 0.0,
            _ => 1.0,
        }
    }
}

/// Face value of the higher-order scheme between owner `o` and neighbour `n`
/// of internal face `f` for flux direction `forward` (flux from owner to neighbour).
#[allow(clippy::too_many_arguments)]
pub(crate) fn face_value(
    geom: &FvGeometry,
    f: usize,
    forward: bool,
    scheme: ConvScheme,
    cells: &[f64],
    grad: Option<&[Vec3]>,
) -> f64 {
    let mesh = &geom.mesh;
    let (o, n) = (mesh.owner()[f], mesh.neighbour()[f]);
    let w = geom.weights[f];
    let (u, d) = if forward { (o, n) } else { (n, o) };
    let (pu, pd) = (cells[u], cells[d]);
    match scheme {
        ConvScheme::Upwind => pu,
        ConvScheme::Central => w * cells[o] + (1.0 - w) * cells[n],
        ConvScheme::Blended(beta) => pu + beta * (w * cells[o] + (1.0 - w) * cells[n] - pu),
        ConvScheme::LinearUpwind => {
            let g = grad.expect("gradient required")[u];
            pu + vec3::dot(g, vec3::sub(mesh.face_centres()[f], mesh.cell_centres()[u]))
        }
        ConvScheme::Quick | ConvScheme::Tvd(_) => {
            let g = grad.expect("gradient required")[u];
            let dvec = if forward {
                geom.delta[f]
            } else {
                vec3::scale(geom.delta[f], -1.0)
            };
            let gd = vec3::dot(g, dvec);
            match scheme {
                ConvScheme::Quick => {
                    let p_uu = pd - 2.0 * gd;
                    0.375 * pd + 0.75 * pu - 0.125 * p_uu
                }
                ConvScheme::Tvd(lim) => {
                    let diff = pd - pu;
                    let r = if diff.abs() < 1e-300 {
                        0.0
                    } else {
                        2.0 * gd / diff - 1.0
                    };
                    let lambda = if forward { 1.0 - w } else { w };
                    pu + lim.psi(r) * lambda * diff
                }
                _ => unreachable!(),
            }
        }
    }
}

/// The face value of a scheme that needs a gradient ([`ConvScheme::needs_gradient`]): the values of the upwind and the downwind
/// cell, the upwind cell's gradient `g`, the vectors from the upwind centre to the face centre and to the downwind centre, and
/// the interpolation weight `lambda` of the downwind cell.
///
/// Only coupled faces take it: those of a sliding sector (ADR 1394) and, with `PimpleSettings::coupled_convection`, those of a
/// mesh at rest (ADR 1544). It repeats the formulas of [`face_value`] on purpose, so that the
/// interior path stays as it was; the test `the_coupled_faces_take_the_interior_formulas` holds the two together, bit for bit.
pub(crate) fn gradient_scheme_value(
    scheme: ConvScheme,
    [pu, pd]: [f64; 2],
    g: Vec3,
    to_face: Vec3,
    to_down: Vec3,
    lambda: f64,
) -> f64 {
    match scheme {
        ConvScheme::Quick => {
            let p_uu = pd - 2.0 * vec3::dot(g, to_down);
            0.375 * pd + 0.75 * pu - 0.125 * p_uu
        }
        ConvScheme::Tvd(lim) => {
            let diff = pd - pu;
            let r = if diff.abs() < 1e-300 {
                0.0
            } else {
                2.0 * vec3::dot(g, to_down) / diff - 1.0
            };
            pu + lim.psi(r) * lambda * diff
        }
        _ => pu + vec3::dot(g, to_face),
    }
}

/// Assemble `div(F phi)`.
///
/// * `flux` – volumetric (or mass) flux through every face, positive out of
///   the owner; `bc` – boundary coefficients of `phi`.
/// * `grad` – cell gradients (required for non-trivial schemes).
pub fn convection(
    geom: &FvGeometry,
    flux: &[f64],
    cells: &[f64],
    bc: &[FaceCoeffs],
    scheme: ConvScheme,
    grad: Option<&[Vec3]>,
) -> FvMatrix {
    convection_impl(geom, flux, cells, bc, scheme, grad, None)
}

/// [`convection`] with the deferred correction removed on the faces where `face_mask` is true (internal faces: the
/// high-order correction; periodic faces: the central correction): a diagnostic of ADR 0175, and the first part of
/// [`crate::pressure::CoupledNonOrth::vector_convection`] (ADR 1394).
#[doc(hidden)]
pub fn convection_masked(
    geom: &FvGeometry,
    flux: &[f64],
    cells: &[f64],
    bc: &[FaceCoeffs],
    scheme: ConvScheme,
    grad: Option<&[Vec3]>,
    face_mask: &[bool],
) -> FvMatrix {
    convection_impl(geom, flux, cells, bc, scheme, grad, Some(face_mask))
}

fn convection_impl(
    geom: &FvGeometry,
    flux: &[f64],
    cells: &[f64],
    bc: &[FaceCoeffs],
    scheme: ConvScheme,
    grad: Option<&[Vec3]>,
    face_mask: Option<&[bool]>,
) -> FvMatrix {
    let mesh = &geom.mesh;
    let n_int = geom.n_internal;
    let mut m = FvMatrix::zeros(geom);
    // explicit correction flux per internal face
    let q: Vec<f64> = map_indexed(n_int, |f| {
        if scheme == ConvScheme::Upwind || face_mask.is_some_and(|m| m[f]) {
            return 0.0;
        }
        let forward = flux[f] >= 0.0;
        let ud = face_value(geom, f, forward, ConvScheme::Upwind, cells, grad);
        let ho = face_value(geom, f, forward, scheme, cells, grad);
        flux[f] * (ho - ud)
    });
    if run_serial(n_int) {
        // ADR 0943 D2a: the same per-face values on the calling thread
        for (f, (l, u)) in m.a.lower.iter_mut().zip(m.a.upper.iter_mut()).enumerate() {
            *u = flux[f].min(0.0);
            *l = -flux[f].max(0.0);
        }
    } else {
        m.a.lower
            .par_iter_mut()
            .zip(m.a.upper.par_iter_mut())
            .enumerate()
            .for_each(|(f, (l, u))| {
                *u = flux[f].min(0.0);
                *l = -flux[f].max(0.0);
            });
    }
    let own = mesh.owner();
    let rows: Vec<(f64, f64)> = map_indexed(mesh.n_cells(), |c| {
        let (mut diag, mut rhs) = (0.0, 0.0);
        for &f in mesh.cell_faces(c) {
            if f < n_int {
                if own[f] == c {
                    diag += flux[f].max(0.0);
                    rhs -= q[f];
                } else {
                    diag += (-flux[f]).max(0.0);
                    rhs += q[f];
                }
            } else if !geom.empty[f] {
                let co = &bc[f - n_int];
                if geom.coupled_face[f - n_int] && co.a > 0.0 && co.a < 1.0 {
                    // periodic face: upwind between own and (lagged) partner cell keeps the
                    // matrix an M-matrix; other schemes add the central value by deferred correction
                    let q = co.b / (1.0 - co.a);
                    let fl = flux[f];
                    let ud = if fl >= 0.0 {
                        diag += fl;
                        cells[c]
                    } else {
                        rhs -= fl * q;
                        q
                    };
                    let k = if face_mask.is_some_and(|m| m[f]) {
                        0.0
                    } else {
                        scheme.periodic_correction()
                    };
                    if k == 1.0 {
                        rhs -= fl * (co.a * cells[c] + co.b - ud);
                    } else if k != 0.0 {
                        rhs -= k * fl * (co.a * cells[c] + co.b - ud);
                    }
                } else {
                    diag += flux[f] * co.a;
                    rhs -= flux[f] * co.b;
                }
            }
        }
        (diag, rhs)
    });
    each_entry(&mut m.a.diag, |c, d| *d = rows[c].0);
    each_entry(&mut m.b, |c, b| *b = rows[c].1);
    m
}

/// The share of central differencing whose face value is linear in the two cells next to the face with fixed weights: 1 for
/// [`ConvScheme::Central`], `beta` for [`ConvScheme::Blended`], `None` for the other schemes.
pub(crate) fn central_share(scheme: ConvScheme) -> Option<f64> {
    match scheme {
        ConvScheme::Central => Some(1.0),
        ConvScheme::Blended(b) => Some(b),
        _ => None,
    }
}

/// Move the deferred central correction of [`convection`] (the same arguments) from the right-hand side into the matrix, `share`
/// of it (F-1380, ADR 1471). On a coupled face with `linked` the own part goes to the diagonal; the partner part, `flux` times
/// [`linked_convection`], stays on the right-hand side with the partner value of `bc`, where the links take it from.
pub(crate) fn central_into_matrix(
    geom: &FvGeometry,
    flux: &[f64],
    cells: &[f64],
    bc: &[FaceCoeffs],
    share: f64,
    linked: &[bool],
    m: &mut FvMatrix,
) {
    let (own, nei) = (geom.mesh.owner(), geom.mesh.neighbour());
    for f in 0..geom.n_internal {
        let (o, n, w) = (own[f], nei[f], geom.weights[f]);
        // the correction is `c (x_n - x_o)`
        let c = share
            * if flux[f] >= 0.0 {
                flux[f] * (1.0 - w)
            } else {
                -flux[f] * w
            };
        let q = c * (cells[n] - cells[o]);
        m.a.diag[o] -= c;
        m.a.upper[f] += c;
        m.b[o] += q;
        m.a.diag[n] -= c;
        m.a.lower[f] += c;
        m.b[n] -= q;
    }
    for f in geom.n_internal..geom.mesh.n_faces() {
        let co = &bc[f - geom.n_internal];
        if geom.empty[f] || !linked[f - geom.n_internal] || !(co.a > 0.0 && co.a < 1.0) {
            continue;
        }
        let (c, fl, q) = (own[f], flux[f], co.b / (1.0 - co.a));
        let ud = if fl >= 0.0 { cells[c] } else { q };
        // the deferred part and the upwind partner term out, the own part into the diagonal, the partner part back
        m.b[c] +=
            share * fl * (co.a * cells[c] + co.b - ud) + fl.min(0.0) * q - fl * linked_convection(fl, co.a, share) * q;
        m.a.diag[c] += share * (fl * co.a - fl.max(0.0));
    }
}

/// The weight of the partner cell in the convected value of a coupled face with the flux `flux` and the own weight `a`: upwind and
/// `share` of the central correction.
pub(crate) fn linked_convection(flux: f64, a: f64, share: f64) -> f64 {
    let up = if flux < 0.0 { 1.0 } else { 0.0 };
    (1.0 - share) * up + share * (1.0 - a)
}

/// Lag the inflow through boundary faces that are linked implicitly to their owner cell (ADR 0042).
///
/// [`convection`] puts the boundary term `phi_b a_b` of such a face on the owner diagonal. For inflow (`phi_b < 0`) through a
/// zero-gradient face (`a_b = 1`; a fixed-pressure inlet whose velocity is extrapolated, or backflow at an outlet) it cancels
/// the outflow terms exactly (`div phi = 0`), so the diagonal of that cell is only viscous (1/1300 of its neighbours' in the
/// measured duct) and the segregated momentum predictor of the cell is driven by the pressure force alone. This moves the
/// inflow term to the right-hand side with the owner value of the previous iterate. The converged solution is unchanged;
/// faces with `a_b = 0` (prescribed value), outflow and periodic faces are not touched.
pub fn lag_boundary_inflow(geom: &FvGeometry, flux: &[f64], cells: &[f64], bc: &[FaceCoeffs], m: &mut FvMatrix) {
    let mesh = &geom.mesh;
    let own = mesh.owner();
    for f in geom.n_internal..mesh.n_faces() {
        if geom.empty[f] || geom.coupled_face[f - geom.n_internal] || flux[f] >= 0.0 {
            continue;
        }
        let co = &bc[f - geom.n_internal];
        if co.a == 0.0 {
            continue;
        }
        let c = own[f];
        m.a.diag[c] -= flux[f] * co.a;
        m.b[c] -= flux[f] * co.a * cells[c];
    }
}

/// Volumetric flux `u_f . S_f` with linear interpolation of the cell
/// velocities and prescribed boundary velocities (empty faces carry no flux).
pub fn face_flux(geom: &FvGeometry, u: &[Vec3], boundary_u: &[Vec3]) -> Vec<f64> {
    let mesh = &geom.mesh;
    let sf = mesh.face_area_vectors();
    map_indexed(mesh.n_faces(), |f| {
        if f < geom.n_internal {
            let w = geom.weights[f];
            let (o, n) = (mesh.owner()[f], mesh.neighbour()[f]);
            let uf = [0, 1, 2].map(|k| w * u[o][k] + (1.0 - w) * u[n][k]);
            vec3::dot(uf, sf[f])
        } else if geom.empty[f] {
            0.0
        } else {
            vec3::dot(boundary_u[f - geom.n_internal], sf[f])
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bc::{FixedValue, Profile};
    use crate::gradient::least_squares;
    use crate::ScalarField;
    use rcfd_linalg::SolveControl;
    use rcfd_mesh::gen::{box_mesh, channel, Grading};
    use rcfd_mesh::PatchKind;
    use std::sync::Arc;

    const ALL: [(&str, ConvScheme); 8] = [
        ("upwind", ConvScheme::Upwind),
        ("central", ConvScheme::Central),
        ("linearUpwind", ConvScheme::LinearUpwind),
        ("QUICK", ConvScheme::Quick),
        ("vanLeer", ConvScheme::Tvd(TvdLimiter::VanLeer)),
        ("MUSCL", ConvScheme::Tvd(TvdLimiter::Muscl)),
        ("superbee", ConvScheme::Tvd(TvdLimiter::Superbee)),
        ("minmod", ConvScheme::Tvd(TvdLimiter::Minmod)),
    ];

    /// F-1380 (ADR 1471 U1): the central part in the matrix is the operator of the deferred correction.
    #[test]
    fn central_in_the_matrix_is_the_same_operator() {
        let grading = [Grading::Expansion(5.0), Grading::Expansion(0.3), Grading::Uniform];
        let g = FvGeometry::new(Arc::new(box_mesh([9, 7, 1], [1.0, 1.0, 0.1], grading).unwrap())).unwrap();
        let noise = |i: usize, s: f64| ((i as f64 * s).sin() * 43758.5453).fract();
        let flux: Vec<f64> = (0..g.mesh.n_faces()).map(|f| noise(f + 1, 12.9898)).collect();
        let x: Vec<f64> = (0..g.n_cells()).map(|c| noise(c + 1, 78.233)).collect();
        let bc = vec![
            FaceCoeffs {
                a: 0.0,
                b: 0.0,
                c: 0.0,
                d: 0.0
            };
            g.mesh.n_boundary_faces()
        ];
        let linked = vec![false; g.mesh.n_boundary_faces()];
        let (own, nei) = (g.mesh.owner(), g.mesh.neighbour());
        for scheme in [ConvScheme::Central, ConvScheme::Blended(0.6)] {
            let old = convection(&g, &flux, &x, &bc, scheme, None);
            let mut new = old.clone();
            central_into_matrix(&g, &flux, &x, &bc, central_share(scheme).unwrap(), &linked, &mut new);
            let residual = |m: &FvMatrix| {
                let mut r: Vec<f64> = (0..g.n_cells()).map(|c| m.a.diag[c] * x[c] - m.b[c]).collect();
                for f in 0..g.n_internal {
                    r[own[f]] += m.a.upper[f] * x[nei[f]];
                    r[nei[f]] += m.a.lower[f] * x[own[f]];
                }
                r
            };
            let (a, b) = (residual(&old), residual(&new));
            let worst = a.iter().zip(&b).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max);
            let moved = old.a.diag.iter().zip(&new.a.diag).any(|(p, q)| p != q);
            println!("U1 {scheme:?}: largest difference {worst:.1e} (1e-13, terms up to 1)");
            assert!(moved && worst <= 1e-13);
        }
    }

    #[test]
    fn limiters_are_tvd() {
        for l in [
            TvdLimiter::Minmod,
            TvdLimiter::VanLeer,
            TvdLimiter::VanAlbada,
            TvdLimiter::Superbee,
            TvdLimiter::Muscl,
            TvdLimiter::Koren,
        ] {
            assert_eq!(l.psi(-1.0), 0.0, "{l:?}");
            assert_eq!(l.psi(0.0), 0.0, "{l:?}");
            assert!(
                (l.psi(1.0) - 1.0).abs() < 1e-12,
                "{l:?} second-order consistency at r=1"
            );
            for k in 1..100 {
                let r = k as f64 * 0.1;
                let p = l.psi(r);
                assert!(
                    (0.0..=2.0 + 1e-12).contains(&p) && p <= 2.0 * r + 1e-12,
                    "{l:?} r={r} psi={p}"
                );
            }
        }
    }

    /// 1D convection-diffusion u phi' = G phi'', phi(0)=0, phi(1)=1.
    fn steady_1d_error(n: usize, scheme: ConvScheme, pe: f64) -> f64 {
        let m = Arc::new(box_mesh([n, 1, 1], [1.0, 0.1, 0.1], [Grading::Uniform; 3]).unwrap());
        let g = FvGeometry::new(m).unwrap();
        let mut phi = ScalarField::uniform("phi", &g, 0.0);
        phi.set_bc(&g, "xmin", Box::new(FixedValue::scalar(0.0))).unwrap();
        phi.set_bc(&g, "xmax", Box::new(FixedValue::scalar(1.0))).unwrap();
        let (u, gamma) = (1.0, 1.0 / pe);
        let uvec = vec![[u, 0.0, 0.0]; g.n_cells()];
        let bu = vec![[u, 0.0, 0.0]; g.mesh.n_boundary_faces()];
        let flux = face_flux(&g, &uvec, &bu);
        let gam = crate::diffusion::uniform_gamma(&g, gamma);
        let ctl = SolveControl {
            tol_abs: 1e-14,
            tol_rel: 1e-12,
            max_iter: 1000,
        };
        for _ in 0..40 {
            let bc = phi.boundary_coeffs(&g);
            let grad = least_squares(&g, &phi.values, &phi.boundary_values(&g));
            let mut a = convection(&g, &flux, &phi.values, &bc, scheme, Some(&grad));
            a.add(&crate::diffusion::laplacian(&g, &gam, &bc, None));
            a.solve(&mut phi.values, &ctl);
        }
        let exact = |x: f64| ((pe * x).exp() - 1.0) / (pe.exp() - 1.0);
        let cc = g.mesh.cell_centres();
        let e2: f64 = (0..n).map(|c| (phi.values[c] - exact(cc[c][0])).powi(2)).sum::<f64>() / n as f64;
        e2.sqrt()
    }

    #[test]
    fn steady_1d_convergence_orders() {
        let pe = 4.0;
        for (name, scheme, lo, hi) in [
            ("upwind", ConvScheme::Upwind, 0.85, 1.2),
            ("central", ConvScheme::Central, 1.85, 2.2),
            ("linearUpwind", ConvScheme::LinearUpwind, 1.5, 3.2),
            ("QUICK", ConvScheme::Quick, 1.5, 3.2),
            ("vanLeer", ConvScheme::Tvd(TvdLimiter::VanLeer), 1.3, 3.2),
        ] {
            let e: Vec<f64> = [20usize, 40, 80]
                .iter()
                .map(|&n| steady_1d_error(n, scheme, pe))
                .collect();
            let orders: Vec<f64> = e.windows(2).map(|w| (w[0] / w[1]).log2()).collect();
            println!("{name}: errors {e:?} orders {orders:?}");
            let o = *orders.last().unwrap();
            assert!(o > lo && o < hi, "{name}: orders {orders:?}");
        }
    }

    /// Periodic-free transient advection of a step with implicit Euler plus
    /// deferred correction (inner iterations), returns the profile.
    fn advect_step(scheme: ConvScheme, steps: usize) -> Vec<f64> {
        let n = 100;
        let m = Arc::new(box_mesh([n, 1, 1], [1.0, 0.05, 0.05], [Grading::Uniform; 3]).unwrap());
        let g = FvGeometry::new(m).unwrap();
        let mut phi = ScalarField::from_fn("phi", &g, |p| if p[0] < 0.3 { 1.0 } else { 0.0 });
        phi.set_bc(&g, "xmin", Box::new(FixedValue(Profile::scalar(1.0))))
            .unwrap();
        let uvec = vec![[1.0, 0.0, 0.0]; g.n_cells()];
        let bu = vec![[1.0, 0.0, 0.0]; g.mesh.n_boundary_faces()];
        let flux = face_flux(&g, &uvec, &bu);
        let dt = 0.4 / n as f64; // CFL 0.4
        let vol = g.mesh.cell_volumes().to_vec();
        let ctl = SolveControl {
            tol_abs: 1e-14,
            tol_rel: 1e-12,
            max_iter: 1000,
        };
        for _ in 0..steps {
            let old = phi.values.clone();
            for _ in 0..15 {
                let bc = phi.boundary_coeffs(&g);
                let grad = least_squares(&g, &phi.values, &phi.boundary_values(&g));
                let mut a = convection(&g, &flux, &phi.values, &bc, scheme, Some(&grad));
                for c in 0..n {
                    a.a.diag[c] += vol[c] / dt;
                    a.b[c] += vol[c] / dt * old[c];
                }
                a.solve(&mut phi.values, &ctl);
            }
        }
        phi.values
    }

    #[test]
    fn step_advection_boundedness_and_sharpness() {
        let steps = 100; // front travels 0.4 -> x = 0.7
        let upwind = advect_step(ConvScheme::Upwind, steps);
        let central = advect_step(ConvScheme::Central, steps);
        let width = |v: &[f64]| v.iter().filter(|&&x| x > 0.02 && x < 0.98).count();
        let overshoot = |v: &[f64]| v.iter().fold(0.0f64, |m, &x| m.max(x - 1.0).max(-x));
        println!("upwind width {} overshoot {:e}", width(&upwind), overshoot(&upwind));
        println!("central overshoot {:e}", overshoot(&central));
        assert!(overshoot(&upwind) < 1e-9);
        assert!(overshoot(&central) > 0.01, "central must visibly overshoot");
        for (name, s) in ALL
            .iter()
            .filter(|(n, _)| ["vanLeer", "MUSCL", "superbee", "minmod"].contains(n))
        {
            let v = advect_step(*s, steps);
            let (w, o) = (width(&v), overshoot(&v));
            println!("{name}: width {w} overshoot {o:e}");
            assert!(o < 1e-3, "{name} overshoot {o}");
            assert!(
                w < width(&upwind),
                "{name} should be sharper than upwind: {w} vs {}",
                width(&upwind)
            );
            // front is at the right place
            let mass: f64 = v.iter().sum::<f64>() / 100.0;
            assert!((mass - 0.7).abs() < 0.02, "{name}: mass {mass}");
        }
    }

    #[test]
    fn two_d_oblique_advection_converges() {
        // phi = g(eta), eta = y cos(t) - x sin(t) is constant along the flow direction (cos t, sin t)
        let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
        let gfun = |eta: f64| (std::f64::consts::PI * (eta + 0.5)).sin().powi(2);
        let exact = move |p: Vec3| gfun(p[1] * c - p[0] * s);
        let run = |n: usize, scheme: ConvScheme| -> f64 {
            let m = Arc::new(channel([n, n, 1], [1.0, 1.0, 1.0 / n as f64], [Grading::Uniform; 3], true).unwrap());
            let g = FvGeometry::new(m).unwrap();
            let mut phi = ScalarField::uniform("phi", &g, 0.0);
            let u = [c, s, 0.0];
            let bu = vec![u; g.mesh.n_boundary_faces()];
            let flux = face_flux(&g, &vec![u; g.n_cells()], &bu);
            // exact values where the flux enters, free (zero gradient) where it leaves
            #[derive(Debug, Clone)]
            struct InOut(Vec<f64>, Vec<bool>);
            impl crate::Bc for InOut {
                fn type_name(&self) -> &'static str {
                    "inletOutlet"
                }
                fn coeffs(&self, ctx: &crate::BcCtx, _: usize) -> FaceCoeffs {
                    if self.1[ctx.local_face] {
                        FaceCoeffs::from_value(1.0, 0.0, ctx.dn)
                    } else {
                        FaceCoeffs::from_value(0.0, self.0[ctx.local_face], ctx.dn)
                    }
                }
                fn clone_box(&self) -> Box<dyn crate::Bc> {
                    Box::new(self.clone())
                }
            }
            for p in g.mesh.patches() {
                if p.kind == PatchKind::Empty {
                    continue;
                }
                let vals: Vec<f64> = p.faces().map(|f| exact(g.mesh.face_centres()[f])).collect();
                let outflow: Vec<bool> = p.faces().map(|f| flux[f] > 0.0).collect();
                phi.set_bc(&g, &p.name, Box::new(InOut(vals, outflow))).unwrap();
            }
            let ctl = SolveControl {
                tol_abs: 1e-14,
                tol_rel: 1e-12,
                max_iter: 2000,
            };
            for _ in 0..60 {
                let bc = phi.boundary_coeffs(&g);
                let grad = least_squares(&g, &phi.values, &phi.boundary_values(&g));
                let a = convection(&g, &flux, &phi.values, &bc, scheme, Some(&grad));
                a.solve(&mut phi.values, &ctl);
            }
            let cc = g.mesh.cell_centres();
            let e2: f64 = (0..g.n_cells())
                .map(|i| (phi.values[i] - exact(cc[i])).powi(2))
                .sum::<f64>()
                / g.n_cells() as f64;
            e2.sqrt()
        };
        for (name, scheme, min_order) in [
            ("upwind", ConvScheme::Upwind, 0.7),
            ("linearUpwind", ConvScheme::LinearUpwind, 1.3),
            ("QUICK", ConvScheme::Quick, 1.3),
        ] {
            let e: Vec<f64> = [16usize, 32, 64].iter().map(|&n| run(n, scheme)).collect();
            let orders: Vec<f64> = e.windows(2).map(|w| (w[0] / w[1]).log2()).collect();
            println!("2D {name}: errors {e:?} orders {orders:?}");
            assert!(*orders.last().unwrap() > min_order, "{name}: {orders:?}");
        }
    }

    /// ADR 0062 item 1: the Van Albada limiter used to return NaN for r > 1.34e154 (r * r overflows).
    #[test]
    fn van_albada_is_finite_continuous_and_tvd_for_huge_ratios() {
        let psi = |r: f64| TvdLimiter::VanAlbada.psi(r);
        let old = |r: f64| if r > 0.0 { (r * r + r) / (r * r + 1.0) } else { 0.0 };
        for r in [1e150, 1.2e154, 1e154, 1.4e154, 1e200, 1e300, f64::MAX, f64::INFINITY] {
            let v = psi(r);
            assert!(v.is_finite() && (v - 1.0).abs() < 1e-9, "psi({r:e}) = {v}");
        }
        // NaN handled as before the fix: not greater than anything, so the zero branch
        assert_eq!(psi(f64::NAN), 0.0);
        assert_eq!(psi(f64::NAN).to_bits(), old(f64::NAN).to_bits());
        // continuity across the switch at 1e150
        let above = f64::from_bits(1e150f64.to_bits() + 1);
        assert!((psi(1e150) - psi(above)).abs() <= 1e-12);
        assert!((psi(1e150) - psi(1.0000001e150)).abs() <= 1e-12);
        // TVD bounds, psi(1) = 1, zero for r <= 0, and bit identity with the old formula for r <= 1e150
        assert_eq!(psi(1.0), 1.0);
        for r in [0.0, -1e-300, -1.0, -1e300, f64::NEG_INFINITY] {
            assert_eq!(psi(r), 0.0);
        }
        let mut r = 1e-300;
        while r < 1e300 {
            let v = psi(r);
            assert!((0.0..=2.0).contains(&v), "psi({r:e}) = {v}");
            if r <= 1e150 {
                assert_eq!(v.to_bits(), old(r).to_bits(), "r = {r:e}");
            }
            r *= 1.7;
        }
    }

    /// ADR 1394, row I1: `gradient_scheme_value`, which the coupled faces take, is `face_value` on every interior face, to the bit.
    #[test]
    fn the_coupled_faces_take_the_interior_formulas() {
        use rcfd_mesh::gen::annulus_sector;
        use TvdLimiter as L;
        let m = annulus_sector(9, 7, 1.0, 2.0, 1.1, Grading::Expansion(3.0), 0.1).unwrap();
        let g = FvGeometry::new(Arc::new(m)).unwrap();
        let wave = |x: Vec3| (3.0 * x[0]).sin() * (4.0 * x[1]).cos() + 0.3 * x[0];
        let phi = ScalarField::from_fn("phi", &g, wave);
        let grad = least_squares(&g, &phi.values, &phi.boundary_values(&g));
        let tvd = [
            L::Minmod,
            L::VanLeer,
            L::VanAlbada,
            L::Superbee,
            L::Muscl,
            L::Koren,
            L::Gamma(0.5),
            L::Compressive(1.0),
            L::BoundedCentral,
        ];
        let schemes = [ConvScheme::LinearUpwind, ConvScheme::Quick];
        let (cf, cc) = (g.mesh.face_centres(), g.mesh.cell_centres());
        let mut n = 0;
        for scheme in schemes.into_iter().chain(tvd.map(ConvScheme::Tvd)) {
            assert!(scheme.needs_gradient());
            for (f, forward) in (0..g.n_internal).flat_map(|f| [(f, true), (f, false)]) {
                let (o, d, w) = (g.mesh.owner()[f], g.mesh.neighbour()[f], g.weights[f]);
                let (u, d, to_down, lambda) = if forward {
                    (o, d, g.delta[f], 1.0 - w)
                } else {
                    (d, o, vec3::scale(g.delta[f], -1.0), w)
                };
                let to_face = vec3::sub(cf[f], cc[u]);
                let v = [phi.values[u], phi.values[d]];
                let coupled = gradient_scheme_value(scheme, v, grad[u], to_face, to_down, lambda);
                let interior = face_value(&g, f, forward, scheme, &phi.values, Some(&grad));
                assert_eq!(
                    coupled.to_bits(),
                    interior.to_bits(),
                    "I1: {scheme:?}, face {f}, {forward}"
                );
                n += 1;
            }
        }
        assert!(n > 2000, "I1: {n} values");
    }
}
