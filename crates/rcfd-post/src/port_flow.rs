//! Port-flow metrics (candidate E2 of ADR 1220, ADR 1222): discharge and flow coefficients of a valve on a steady flow bench,
//! and the tumble and swirl ratio of a charge from cell fields. Opt-in: nothing else calls this module.
//!
//! * Compressible discharge coefficient, Thobois et al. 2005 (CERFACS TR/CFD/05/92), Eq. 1:
//!   `C_D = mdot sqrt(R_g T_0) / (A_R p_0) (p_0/p_T)^(1/gamma) {2 gamma/(gamma-1) [1 - (p_T/p_0)^((gamma-1)/gamma)]}^(-1/2)`.
//! * Incompressible coefficients, Theodorakakos 2024 (Computation 12(7):138), Eq. 1: `C_f = Q / (A_in.seat V_o)`,
//!   `C_d = Q / (A_v V_o)`, `V_o = sqrt(2 dp / rho)`.
//! * Rotation ratio, Danciu et al. (arXiv:2502.16356) Eq. 1 and 2: `(L / I) / omega_ref` with
//!   `L = sum rho_c V_c ((x_c - c) x u_c) . a` and `I = sum rho_c V_c |r_perp|^2` about the axis `a` through the centre `c`.
//!   Swirl: `a` the cylinder axis; tumble: an axis normal to it.

use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use rcfd_mesh::Mesh;

fn pos(who: &str, name: &str, x: f64) -> Result<()> {
    if x.is_finite() && x > 0.0 {
        Ok(())
    } else {
        Err(Error::Other(format!("{who}: {name} = {x} must be finite and positive")))
    }
}

/// Discharge coefficient by the compressible orifice form (Thobois Eq. 1): mass flow `mdot` (kg/s), reference area `a_ref`
/// (m2, on the inner seat diameter), gas constant `r_gas` (J/(kg K)), upstream stagnation temperature `t0` (K) and pressure
/// `p0` (Pa), downstream pressure `p_t` (Pa), ratio of heats `gamma`. Errors: non-positive inputs, `gamma <= 1`, `p_t >= p0`.
pub fn discharge_coefficient_compressible(
    mdot: f64,
    a_ref: f64,
    r_gas: f64,
    t0: f64,
    p0: f64,
    p_t: f64,
    gamma: f64,
) -> Result<f64> {
    const W: &str = "discharge_coefficient_compressible";
    for (n, x) in [
        ("mdot", mdot),
        ("a_ref", a_ref),
        ("r_gas", r_gas),
        ("t0", t0),
        ("p0", p0),
        ("p_t", p_t),
    ] {
        pos(W, n, x)?;
    }
    if !gamma.is_finite() || gamma <= 1.0 {
        return Err(Error::Other(format!(
            "{W}: gamma = {gamma} must be finite and greater than 1"
        )));
    }
    if p_t >= p0 {
        return Err(Error::Other(format!("{W}: p_t = {p_t} must be below p0 = {p0}")));
    }
    let k = (gamma - 1.0) / gamma;
    let bracket = 2.0 * gamma / (gamma - 1.0) * (1.0 - (p_t / p0).powf(k));
    Ok(mdot / a_ref * (r_gas * t0).sqrt() / p0 * (p0 / p_t).powf(1.0 / gamma) / bracket.sqrt())
}

/// Result of [`flow_coefficients_incompressible`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlowCoefficients {
    /// Flow coefficient `Q / (A_in.seat V_o)`.
    pub cf: f64,
    /// Discharge coefficient `Q / (A_v V_o)`.
    pub cd: f64,
    /// Velocity head `sqrt(2 dp / rho)` (m/s).
    pub v0: f64,
}

/// Flow and discharge coefficients by the incompressible form (Theodorakakos Eq. 1): volume flow `q` (m3/s), inner seat area
/// `a_inner_seat` and valve orifice area `a_valve` (m2), pressure drop `dp` (Pa), density `rho`. Errors: non-positive inputs.
pub fn flow_coefficients_incompressible(
    q: f64,
    a_inner_seat: f64,
    a_valve: f64,
    dp: f64,
    rho: f64,
) -> Result<FlowCoefficients> {
    const W: &str = "flow_coefficients_incompressible";
    for (n, x) in [
        ("q", q),
        ("a_inner_seat", a_inner_seat),
        ("a_valve", a_valve),
        ("dp", dp),
        ("rho", rho),
    ] {
        pos(W, n, x)?;
    }
    let v0 = (2.0 * dp / rho).sqrt();
    Ok(FlowCoefficients {
        cf: q / (a_inner_seat * v0),
        cd: q / (a_valve * v0),
        v0,
    })
}

/// Rotation ratio of the cell fields `rho` (density) and `u` (velocity) about `axis` through `centre`, divided by
/// `omega_ref` (the crankshaft speed, rad/s): swirl ratio about the cylinder axis, tumble ratio about an axis normal to it.
/// Errors: field lengths other than the cell count, non-finite input, a non-positive density, a zero axis, `omega_ref == 0`,
/// a moment of inertia below `1e-20 sum m |x - centre|^2` (the charge on the axis).
pub fn rotation_ratio(mesh: &Mesh, rho: &[f64], u: &[Vec3], centre: Vec3, axis: Vec3, omega_ref: f64) -> Result<f64> {
    rotation_ratio_cells(mesh, rho, u, 0..mesh.n_cells(), centre, axis, omega_ref)
}

/// [`rotation_ratio`] summed over `cells` alone, such as the cells of a zone (F-1499, ADR 1624). `rho` and `u` have the values
/// of every cell of the mesh. Errors: also a cell the mesh does not have.
pub fn rotation_ratio_cells(
    mesh: &Mesh,
    rho: &[f64],
    u: &[Vec3],
    cells: impl IntoIterator<Item = usize>,
    centre: Vec3,
    axis: Vec3,
    omega_ref: f64,
) -> Result<f64> {
    const W: &str = "rotation_ratio";
    let (xc, vol) = (mesh.cell_centres(), mesh.cell_volumes());
    if rho.len() != xc.len() || u.len() != xc.len() {
        return Err(Error::Other(format!(
            "{W}: rho has {} and u {} entries, the mesh has {} cells",
            rho.len(),
            u.len(),
            xc.len()
        )));
    }
    if !centre.iter().chain(axis.iter()).all(|x| x.is_finite()) || vec3::norm(axis) == 0.0 {
        return Err(Error::Other(format!(
            "{W}: centre and axis must be finite and the axis non-zero"
        )));
    }
    if !omega_ref.is_finite() || omega_ref == 0.0 {
        return Err(Error::Other(format!(
            "{W}: omega_ref = {omega_ref} must be finite and non-zero"
        )));
    }
    let a = vec3::unit(axis);
    let (mut l, mut i, mut j) = (0.0, 0.0, 0.0);
    for c in cells {
        if c >= xc.len() {
            return Err(Error::Other(format!("{W}: the mesh has no cell {c}")));
        }
        pos(W, "rho", rho[c])?;
        if !u[c].iter().all(|x| x.is_finite()) {
            return Err(Error::Other(format!("{W}: u of cell {c} is not finite")));
        }
        let m = rho[c] * vol[c];
        let r = vec3::sub(xc[c], centre);
        let rp = vec3::sub(r, vec3::scale(a, vec3::dot(r, a)));
        l += m * vec3::dot(vec3::cross(r, u[c]), a);
        i += m * vec3::dot(rp, rp);
        j += m * vec3::dot(r, r);
    }
    // On-axis cells give I = 0 only in exact arithmetic; refuse below 1e-10 of the distance from the centre (ADR 1222 amendment 1).
    if i <= 1e-20 * j {
        return Err(Error::Other(format!("{W}: zero moment of inertia about the axis")));
    }
    Ok(l / i / omega_ref)
}
