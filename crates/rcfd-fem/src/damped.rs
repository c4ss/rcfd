//! Damped and complex modes.
//!
//! The roots `lambda` of `(lambda^2 M + lambda C + K + i H) x = 0` projected on `m` undamped modes `Phi` of
//! [`crate::modal::modal_analysis`]: `K_r = Phi^T K Phi`, `M_r = Phi^T M Phi` (computed, not assumed diagonal),
//! `C_r = a M_r + b K_r` (Rayleigh) plus the projected [`Dashpot`]s, `H_r = sum eta_s Phi^T K_s Phi` of constant loss factors
//! per element set; the `2 m` roots by [`rcfd_linalg::eigen_general::quadratic_eigen_with`]. Reporting: a root is oscillating
//! when `Im lambda > REAL_TOLERANCE |lambda|`; each oscillating pair is reported once by its root with `Im lambda > 0`
//! (with a loss stiffness, whose spectrum is not conjugate-symmetric, the roots with `Im lambda > 0` are the decaying ones of
//! positive frequency); each real root is reported once, non-oscillating, with `Im` set to 0. Damping ratio `-Re lambda /
//! |lambda|`. The elimination path of the modal analysis only (no linear constraints, rigid sets or supports). The assembly
//! takes the thread count; the dense algebra is sequential, so the result is bit-identical for any.
//!
//! With [`DampedOptions::residual_vectors`] the basis gains one static residual vector per dashpot, `K^-1 f_i` of its
//! influence vector `f_i`, M-orthogonalised (classical Gram-Schmidt, twice) against the undamped modes and the vectors
//! kept before it, and M-normalised; a vector whose M-norm falls to `RESIDUAL_DROP` of its own is dropped. Off (the
//! default) the computation is that, operation for operation.
//!
//! Each mode reports `residual_share`, the M-weighted share of its shape in the residual-vector coordinates (0 without
//! residual vectors), and `pseudo` when it exceeds `PSEUDO_SHARE`; the flagged roots are those of the strongly damped
//! coordinates the vectors add, not of the continuum.
//!
//! The viscoelastic material, whose complex modulus depends on the frequency, is refused (through
//! [`SolidModel::check_supported`], naming [`crate::mat_visco::FOLLOW_UP`]); the direct harmonic solve takes it.
//!
//! With [`DampedOptions::viscoelastic_reference`] (a circular frequency `omega_ref`, and the temperature of a shifted
//! material) the viscoelastic material is taken at that one frequency. The basis is the undamped modes of the model
//! with each viscoelastic material replaced by the isotropic elastic material of its storage shear and bulk moduli at
//! `omega_ref`; its loss stiffness `int B^T D'' B`, `D'' = 2 G'' I_dev + K'' 1 (x) 1` of the loss moduli, is projected
//! on that basis and added to the loss stiffness `H` of the equation. Every root carries the moduli at `omega_ref`.
//! Without the option the material is refused as before; the option on a model without the material is refused.
//!
//! With [`DampedOptions::viscoelastic_own_frequency`] as well, each of the lowest reported roots of that frozen solve
//! is iterated to its own frequency: on the same basis (the storage modes at `omega_ref`) the projected problem at `w`
//! takes `K_r(w) = K_rest + sum (G'(w) P^G + K'(w) P^K)` and `H_r(w) = H_eta + sum (G''(w) P^G + K''(w) P^K)`, where
//! `P^G`, `P^K` are the projections of the stiffness of each viscoelastic material for unit shear and bulk moduli,
//! `K_rest` that of the other materials and `H_eta` their constant loss factors; `C_r` (Rayleigh on the storage
//! stiffness at `omega_ref`, dashpots) is kept. Start `w = omega_ref` (the frozen root), update `w <- Im lambda` of the
//! root nearest the previous one, converged when `|dw| <= tolerance w`; not converged within the maximum count is
//! refused. The reported roots are the converged ones, with [`DampedModes::own_frequency`] in the same order. With
//! `OwnFrequency::skip_pseudo(true)` the roots flagged `pseudo` in the frozen solve are not iterated: they are reported
//! as the frozen solve gave them, at `omega_ref`, with `OwnFrequencyRoot::skipped` set.

use rcfd_linalg::CsrMatrix;

/// `|Im lambda| <= REAL_TOLERANCE |lambda|` is a real (non-oscillating) root.
pub const REAL_TOLERANCE: f64 = 1e-6;

/// A residual vector whose M-norm after the orthogonalisation is at most `RESIDUAL_DROP` times its own is dropped.
pub const RESIDUAL_DROP: f64 = 1e-8;

/// `Phi^T A Phi` (dense `m x m`, row-major).
pub(crate) fn project(a: &CsrMatrix, phi: &[Vec<f64>]) -> Vec<f64> {
    let m = phi.len();
    let mut out = vec![0.0; m * m];
    let mut y = vec![0.0; a.n];
    for j in 0..m {
        a.matvec(&phi[j], &mut y);
        for i in 0..m {
            out[i * m + j] = phi[i].iter().zip(&y).map(|(p, q)| p * q).sum();
        }
    }
    out
}

/// `sqrt(x^T M x)`, with `y` as work space.
fn m_norm(mass: &CsrMatrix, x: &[f64], y: &mut [f64]) -> f64 {
    mass.matvec(x, y);
    x.iter().zip(y.iter()).map(|(a, b)| a * b).sum::<f64>().sqrt()
}

/// `r` M-orthogonalised against `basis` (classical Gram-Schmidt in the inner product `x^T M y`, made twice) and
/// M-normalised (ADR 0464 D1 step 3, shared with the residual vectors). `false` (the vector dropped) when its M-norm
/// before is zero or not finite, or after is at most [`RESIDUAL_DROP`] times before. `y` is work space of `r`'s size.
pub(crate) fn m_orthonormalise(mass: &CsrMatrix, r: &mut [f64], basis: &[&[f64]], y: &mut [f64]) -> bool {
    let own = m_norm(mass, r, y);
    if own == 0.0 || !own.is_finite() {
        return false;
    }
    for _pass in 0..2 {
        mass.matvec(r, y);
        let coefs: Vec<f64> = basis
            .iter()
            .map(|p| p.iter().zip(y.iter()).map(|(a, b)| a * b).sum())
            .collect();
        for (p, a) in basis.iter().zip(coefs) {
            for (ri, pi) in r.iter_mut().zip(p.iter()) {
                *ri -= a * pi;
            }
        }
    }
    let after = m_norm(mass, r, y);
    if after <= RESIDUAL_DROP * own {
        return false;
    }
    for v in r.iter_mut() {
        *v /= after;
    }
    true
}
