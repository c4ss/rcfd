//! Metrics of a flow through an opening (ADR 1222): discharge and flow coefficients, and the angular momentum of the gas about
//! an axis from cell fields. The reports of F-1499 (ADR 1624) call this module.
//!
//! * Compressible discharge coefficient, Thobois et al. 2005 (CERFACS TR/CFD/05/92), Eq. 1:
//!   `C_D = mdot sqrt(R_g T_0) / (A_R p_0) (p_0/p_T)^(1/gamma) {2 gamma/(gamma-1) [1 - (p_T/p_0)^((gamma-1)/gamma)]}^(-1/2)`.
//! * Incompressible coefficients, Theodorakakos 2024 (Computation 12(7):138), Eq. 1: `C_f = Q / (A_in.seat V_o)`,
//!   `C_d = Q / (A_v V_o)`, `V_o = sqrt(2 dp / rho)`.
//! * Rotation ratio, Danciu et al. (arXiv:2502.16356) Eq. 1 and 2: `(L / I) / omega_ref` with
//!   `L = sum rho_c V_c ((x_c - c) x u_c) . a` and `I = sum rho_c V_c |r_perp|^2` about the axis `a` through the centre `c`.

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
/// (m2), gas constant `r_gas` (J/(kg K)), upstream stagnation temperature `t0` (K) and pressure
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
    /// Flow coefficient `Q / (A_in V_o)`, with the area of the connection.
    pub cf: f64,
    /// Discharge coefficient `Q / (A_v V_o)`, with the narrowest area of the opening.
    pub cd: f64,
    /// Velocity head `sqrt(2 dp / rho)` (m/s).
    pub v0: f64,
}

/// Flow and discharge coefficients by the incompressible form (Theodorakakos Eq. 1): volume flow `q` (m3/s), inner seat area
/// `a_inner_seat` of the connection and narrowest area `a_valve` of the opening (m2), pressure drop `dp` (Pa), density `rho`. Errors: non-positive inputs.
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

/// Rotation ratio of the cell fields `rho` (density) and `u` (velocity) about `axis` through `centre`: their angular momentum
/// over their moment of inertia, divided by `omega_ref` (rad/s).
/// Errors: field lengths other than the cell count, non-finite input, a non-positive density, a zero axis, `omega_ref == 0`,
/// a moment of inertia below `1e-20 sum m |x - centre|^2` (the mass on the axis).
pub fn rotation_ratio(mesh: &Mesh, rho: &[f64], u: &[Vec3], centre: Vec3, axis: Vec3, omega_ref: f64) -> Result<f64> {
    let cells = mesh.cell_volumes().iter().copied().enumerate();
    angular_momentum(mesh, rho, u, cells, centre, axis)?.ratio(omega_ref)
}

/// Result of [`angular_momentum`]. Those of the parts of a mesh add up to that of the whole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AngularMomentum {
    /// `L = sum m ((x - centre) x u) . axis` (kg m2/s), `axis` of length one.
    pub momentum: f64,
    /// `I = sum m |r_perp|^2` (kg m2); zero when the mass is on the axis.
    pub inertia: f64,
}

impl AngularMomentum {
    /// `L / I / omega_ref`: the ratio to a body with the same mass that turns at `omega_ref` (rad/s).
    pub fn ratio(&self, omega_ref: f64) -> Result<f64> {
        const W: &str = "rotation_ratio";
        if !omega_ref.is_finite() || omega_ref == 0.0 {
            return Err(Error::Other(format!(
                "{W}: omega_ref = {omega_ref} must be finite and non-zero"
            )));
        }
        if self.inertia == 0.0 {
            return Err(Error::Other(format!("{W}: zero moment of inertia about the axis")));
        }
        Ok(self.momentum / self.inertia / omega_ref)
    }
}

/// Angular momentum and moment of inertia about `axis` through `centre` (F-1499, ADR 1624) of `cells`: each a cell and the
/// volume it counts with, all of it or a part (F-1605, ADR 1690). `rho` and `u` have the values of every cell of the mesh.
/// Errors: those of [`rotation_ratio`] on the fields and the axis, and a cell the mesh does not have.
pub fn angular_momentum(
    mesh: &Mesh,
    rho: &[f64],
    u: &[Vec3],
    cells: impl IntoIterator<Item = (usize, f64)>,
    centre: Vec3,
    axis: Vec3,
) -> Result<AngularMomentum> {
    const W: &str = "angular_momentum";
    let xc = mesh.cell_centres();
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
    let a = vec3::unit(axis);
    let (mut l, mut i, mut j) = (0.0, 0.0, 0.0);
    for (c, vol) in cells {
        if c >= xc.len() {
            return Err(Error::Other(format!("{W}: the mesh has no cell {c}")));
        }
        pos(W, "rho", rho[c])?;
        if !u[c].iter().all(|x| x.is_finite()) {
            return Err(Error::Other(format!("{W}: u of cell {c} is not finite")));
        }
        let m = rho[c] * vol;
        let r = vec3::sub(xc[c], centre);
        let rp = vec3::sub(r, vec3::scale(a, vec3::dot(r, a)));
        l += m * vec3::dot(vec3::cross(r, u[c]), a);
        i += m * vec3::dot(rp, rp);
        j += m * vec3::dot(r, r);
    }
    // On-axis cells give I = 0 only in exact arithmetic; refuse below 1e-10 of the distance from the centre (ADR 1222 amendment 1).
    let inertia = if i <= 1e-20 * j { 0.0 } else { i };
    Ok(AngularMomentum { momentum: l, inertia })
}
