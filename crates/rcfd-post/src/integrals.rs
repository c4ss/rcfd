//! Probes, volume and surface integrals, force/moment coefficients and flux
//! reports (F-071).
//!
//! Conventions: all fields are kinematic (pressure divided by density); the
//! `rho` arguments convert to dynamic quantities. Face area vectors point out
//! of the fluid domain, so
//!
//! * the force of the fluid on a wall is `F = rho * sum(p_f S_f)` (pressure)
//!   `- rho nu sum((grad U + grad U^T) . n |S|)` (viscous: the full stress; the
//!   wall-normal derivative comes from the boundary condition, the tangential
//!   parts from the cell gradient);
//! * a flux is positive when it leaves the domain.
//!
//! Second-order wall force (opt-in, F-966, ADR 1024). [`wall_force_and_moment`] takes the wall-face pressure of the
//! pressure condition (on a no-slip wall the wall-cell value) and the wall-normal derivative `(u_w - u_P)/d` of the
//! velocity condition: both are first order in the wall distance, and on the cylinder sequence of ADR 0763 they hold the
//! observed order of the mean drag at 1.39 (ADR 0771). [`wall_force_and_moment_second_order`] takes instead, per wall
//! face, the pressure extrapolated linearly to the wall from the wall cell P and the next cell Q across the face of P
//! opposite the wall, and the wall-normal derivative of the quadratic through the wall value, P and Q (exact for a
//! linear pressure and a quadratic velocity in the wall distance). It is used only where called; every other path keeps
//! its bits.

use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use rcfd_fv::bc::FaceCoeffs;
use rcfd_fv::field::{ScalarField, VectorField};
use rcfd_fv::FvGeometry;

fn patch_faces(geom: &FvGeometry, patch: &str) -> Result<std::ops::Range<usize>> {
    geom.mesh
        .patch(patch)
        .map(|p| p.faces())
        .ok_or_else(|| Error::PathNotFound(format!("patch {patch}")))
}

/// Integral of a cell field over the whole domain (`sum v_c V_c`).
pub fn volume_integral(geom: &FvGeometry, values: &[f64]) -> f64 {
    geom.mesh.cell_volumes().iter().zip(values).map(|(v, x)| v * x).sum()
}

/// Volume-weighted average of a cell field.
pub fn volume_average(geom: &FvGeometry, values: &[f64]) -> f64 {
    volume_integral(geom, values) / geom.mesh.total_volume()
}

/// Area of a patch.
pub fn patch_area(geom: &FvGeometry, patch: &str) -> Result<f64> {
    let sf = geom.mesh.face_area_vectors();
    Ok(patch_faces(geom, patch)?.map(|f| vec3::norm(sf[f])).sum())
}

/// Integral of face values over a patch (`face_values` indexed `f - n_internal`).
pub fn patch_integral(geom: &FvGeometry, patch: &str, face_values: &[f64]) -> Result<f64> {
    let sf = geom.mesh.face_area_vectors();
    Ok(patch_faces(geom, patch)?
        .map(|f| face_values[f - geom.n_internal] * vec3::norm(sf[f]))
        .sum())
}

/// Area-weighted average of face values over a patch.
pub fn patch_average(geom: &FvGeometry, patch: &str, face_values: &[f64]) -> Result<f64> {
    Ok(patch_integral(geom, patch, face_values)? / patch_area(geom, patch)?)
}

/// Net outward volumetric flux through a patch, from the face flux `phi`.
pub fn volume_flux(geom: &FvGeometry, patch: &str, phi: &[f64]) -> Result<f64> {
    Ok(patch_faces(geom, patch)?.map(|f| phi[f]).sum())
}

/// Net outward mass flux through a patch (`rho * flux`).
pub fn mass_flux(geom: &FvGeometry, patch: &str, phi: &[f64], rho: f64) -> Result<f64> {
    Ok(rho * volume_flux(geom, patch, phi)?)
}

/// Net outward flux of a transported scalar `integral(phi * T)` through a patch
/// (face scalar values indexed `f - n_internal`).
pub fn scalar_flux(geom: &FvGeometry, patch: &str, phi: &[f64], face_values: &[f64]) -> Result<f64> {
    Ok(patch_faces(geom, patch)?
        .map(|f| phi[f] * face_values[f - geom.n_internal])
        .sum())
}

/// Heat flow leaving the domain through a patch by conduction,
/// `-k dT/dn |S|` summed over faces, with `dT/dn` the outward normal gradient
/// from the temperature boundary condition. `k` is the conductivity [W/(m K)].
pub fn conductive_heat_flow(geom: &FvGeometry, patch: &str, t: &ScalarField, k: f64) -> Result<f64> {
    let coeffs = t.boundary_coeffs(geom);
    let own = geom.mesh.owner();
    let sf = geom.mesh.face_area_vectors();
    Ok(patch_faces(geom, patch)?
        .map(|f| {
            let i = f - geom.n_internal;
            -k * coeffs[i].gradient(t.values[own[f]]) * vec3::norm(sf[f])
        })
        .sum())
}

/// Pressure and viscous parts of the force of the fluid on a patch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PatchForce {
    /// Pressure force.
    pub pressure: Vec3,
    /// Viscous (wall shear) force.
    pub viscous: Vec3,
}

impl PatchForce {
    /// Sum of both parts.
    pub fn total(&self) -> Vec3 {
        vec3::add(self.pressure, self.viscous)
    }
}

/// Force of the fluid on `patch` and its moment about `origin` (dynamic units).
///
/// `p_face` are the pressure face values (indexed `f - n_internal`, kinematic).
pub fn wall_force_and_moment(
    geom: &FvGeometry,
    patch: &str,
    u: &VectorField,
    p_face: &[f64],
    nu: f64,
    rho: f64,
    origin: Vec3,
) -> Result<(PatchForce, Vec3)> {
    force_and_moment(geom, patch, u, p_face, |_| nu, nu != 0.0, rho, origin, None, false)
}

/// [`wall_force_and_moment`] with the viscous stress of every face taken with its own kinematic viscosity `nu_face[f]`
/// (indexed by global face) instead of one molecular value: with the face viscosity of the momentum equation of a RANS
/// model (molecular plus eddy viscosity, and on wall faces the wall-function value) the viscous part is the wall shear the
/// momentum equation applies (ADR 0164).
pub fn wall_force_and_moment_face_viscosity(
    geom: &FvGeometry,
    patch: &str,
    u: &VectorField,
    p_face: &[f64],
    nu_face: &[f64],
    rho: f64,
    origin: Vec3,
) -> Result<(PatchForce, Vec3)> {
    if nu_face.len() != geom.mesh.n_faces() {
        return Err(Error::Other(format!(
            "face viscosity has {} values for {} faces",
            nu_face.len(),
            geom.mesh.n_faces()
        )));
    }
    force_and_moment(geom, patch, u, p_face, |f| nu_face[f], true, rho, origin, None, false)
}

/// [`wall_force_and_moment`], or with `nu_face` [`wall_force_and_moment_face_viscosity`], with the velocity gradient along the
/// wall taken from the wall's own velocity (`rcfd_fv::sixdof::wall_tilt`; F-1271, ADR 1313; opt-in): for a curved wall that
/// moves along itself.
#[allow(clippy::too_many_arguments)]
pub fn wall_force_and_moment_wall_velocity(
    geom: &FvGeometry,
    patch: &str,
    u: &VectorField,
    p_face: &[f64],
    nu: f64,
    nu_face: Option<&[f64]>,
    rho: f64,
    origin: Vec3,
) -> Result<(PatchForce, Vec3)> {
    if nu_face.is_some_and(|v| v.len() != geom.mesh.n_faces()) {
        return Err(Error::Other("one face viscosity per face is needed".into()));
    }
    let tilt = tilt(geom, patch, u)?;
    let nu_of = |f: usize| nu_face.map_or(nu, |v| v[f]);
    force_and_moment(geom, patch, u, p_face, nu_of, true, rho, origin, Some(&tilt), false)
}

/// The wall force and moment with the normal derivative of the velocity corrected for the offset of the wall cell's centre from the
/// face normal (`rcfd_fv::wall_offset`; F-1447, ADR 1583; opt-in): [`wall_force_and_moment`], with `nu_face`
/// [`wall_force_and_moment_face_viscosity`], with `wall_velocity` [`wall_force_and_moment_wall_velocity`].
#[allow(clippy::too_many_arguments)]
pub fn wall_force_and_moment_offset(
    geom: &FvGeometry,
    patch: &str,
    u: &VectorField,
    p_face: &[f64],
    nu: f64,
    nu_face: Option<&[f64]>,
    rho: f64,
    origin: Vec3,
    wall_velocity: bool,
) -> Result<(PatchForce, Vec3)> {
    if nu_face.is_some_and(|v| v.len() != geom.mesh.n_faces()) {
        return Err(Error::Other("one face viscosity per face is needed".into()));
    }
    let tilt = if wall_velocity {
        Some(tilt(geom, patch, u)?)
    } else {
        None
    };
    let nu_of = |f: usize| nu_face.map_or(nu, |v| v[f]);
    force_and_moment(geom, patch, u, p_face, nu_of, true, rho, origin, tilt.as_deref(), true)
}

fn tilt(geom: &FvGeometry, patch: &str, u: &VectorField) -> Result<Vec<Vec3>> {
    rcfd_fv::sixdof::wall_tilt(geom, patch, &u.boundary_values(geom)).map_err(Error::Other)
}

/// The gradient of each velocity component in the cells `at` (F-1376, ADR 1467 D3: the wall cells of the patch).
fn wall_gradients(geom: &FvGeometry, u: &VectorField, coeffs: &[Vec<FaceCoeffs>], at: Vec<usize>) -> Vec<Vec<Vec3>> {
    let own = geom.mesh.owner();
    (0..3)
        .map(|k| {
            let cells: Vec<f64> = u.values.iter().map(|v| v[k]).collect();
            let bvals: Vec<f64> = (0..geom.mesh.n_boundary_faces())
                .map(|i| coeffs[k][i].value(u.values[own[geom.n_internal + i]][k]))
                .collect();
            rcfd_fv::gradient::least_squares_at(geom, &cells, &bvals, &at)
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn force_and_moment(
    geom: &FvGeometry,
    patch: &str,
    u: &VectorField,
    p_face: &[f64],
    nu_of: impl Fn(usize) -> f64,
    viscous: bool,
    rho: f64,
    origin: Vec3,
    tilt: Option<&[Vec3]>,
    cell_offset: bool,
) -> Result<(PatchForce, Vec3)> {
    let mesh = &geom.mesh;
    let (sf, cf, own) = (mesh.face_area_vectors(), mesh.face_centres(), mesh.owner());
    let coeffs: Vec<Vec<_>> = (0..3).map(|k| u.boundary_coeffs(geom, k)).collect();
    let mut pf = vec3::ZERO;
    let mut vf = vec3::ZERO;
    let mut moment = vec3::ZERO;
    // Cell gradients of the components (their tangential parts give the transpose term of the stress).
    let grads: Vec<Vec<Vec3>> = if !viscous || tilt.is_some() {
        vec![]
    } else {
        wall_gradients(geom, u, &coeffs, patch_faces(geom, patch)?.map(|f| own[f]).collect())
    };
    let faces = patch_faces(geom, patch)?;
    let along = cell_offset.then(|| rcfd_fv::wall_offset::slopes(geom, u, faces.clone()));
    for (k, f) in faces.enumerate() {
        let i = f - geom.n_internal;
        let fp = vec3::scale(sf[f], rho * p_face[i]);
        let area = vec3::norm(sf[f]);
        let c = own[f];
        let mut dn = [0, 1, 2].map(|k| coeffs[k][i].gradient(u.values[c][k]));
        if let Some(along) = &along {
            dn = vec3::sub(dn, along[k]);
        }
        // t = nu (grad u + grad u^T) . n with the normal derivative of the wall-face gradient fixed by the boundary
        // condition: (grad u . n)_i = dn_i and ((grad u)^T . n)_i = sum_j n_j d_i u_j.
        let mut tr = dn;
        if let Some(tilt) = tilt {
            tr = along_wall(dn, vec3::unit(sf[f]), tilt[k]);
        } else if !grads.is_empty() {
            let n = vec3::unit(sf[f]);
            for (j, nj) in n.iter().enumerate() {
                let gj = grads[j][k];
                // d_i u_j on the face: cell gradient with its normal part replaced by the wall derivative
                let corr = dn[j] - vec3::dot(gj, n);
                for (i2, t) in tr.iter_mut().enumerate() {
                    *t += nj * (gj[i2] + corr * n[i2]);
                }
            }
        }
        let nu = nu_of(f);
        let fv = tr.map(|t| -rho * nu * t * area);
        pf = vec3::add(pf, fp);
        vf = vec3::add(vf, fv);
        moment = vec3::add(moment, vec3::cross(vec3::sub(cf[f], origin), vec3::add(fp, fv)));
    }
    Ok((
        PatchForce {
            pressure: pf,
            viscous: vf,
        },
        moment,
    ))
}

/// `(grad u) n + (grad u)^T n` from the normal derivative `dn` and the part `tilt` of the second term along the wall.
fn along_wall(dn: Vec3, n: Vec3, tilt: Vec3) -> Vec3 {
    vec3::add(vec3::add(dn, vec3::scale(n, vec3::dot(n, dn))), tilt)
}

/// The second-order wall terms of one face of a patch (F-966, ADR 1024).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SecondOrderWallFace {
    /// Global face index.
    pub face: usize,
    /// The wall cell (owner of the face).
    pub cell_p: usize,
    /// The next cell, across the face of P opposite the wall.
    pub cell_q: usize,
    /// Distance of the centre of P from the face along the unit normal, into the fluid.
    pub s_p: f64,
    /// Distance of the centre of Q from the face along the unit normal, into the fluid.
    pub s_q: f64,
    /// Kinematic pressure extrapolated linearly to the face from P and Q.
    pub p_wall: f64,
    /// Outward-normal derivative of each velocity component at the face, from the quadratic through the wall value, P
    /// and Q.
    pub dn: Vec3,
}

/// `du/ds` at `s = 0` of the quadratic through `(0, 0)`, `(s_p, du_p)`, `(s_q, du_q)` (values relative to the wall).
fn second_order_wall_derivative(du_p: f64, du_q: f64, s_p: f64, s_q: f64) -> f64 {
    (du_p * s_q * s_q - du_q * s_p * s_p) / (s_p * s_q * (s_q - s_p))
}

/// `p` at `s = 0` of the line through `(s_p, p_p)`, `(s_q, p_q)`.
fn linear_wall_pressure(p_p: f64, p_q: f64, s_p: f64, s_q: f64) -> f64 {
    p_p - (p_q - p_p) * s_p / (s_q - s_p)
}

/// The second-order wall terms of every face of `patch` (F-966, ADR 1024), from the velocity `u` (its boundary
/// condition gives the wall value) and the cell values `p` of the kinematic pressure. The second cell Q of a face is the
/// cell across the internal face of the wall cell P whose area vector, oriented out of P, has the least dot product with
/// the face's outward normal; an error where P has no such face pointing away from the wall or where the distances are
/// not `0 < s_P < s_Q`.
pub fn second_order_wall_terms(
    geom: &FvGeometry,
    patch: &str,
    u: &VectorField,
    p: &[f64],
) -> Result<Vec<SecondOrderWallFace>> {
    let mesh = &geom.mesh;
    let (sf, cf, cc) = (mesh.face_area_vectors(), mesh.face_centres(), mesh.cell_centres());
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let n_int = mesh.n_internal_faces();
    let coeffs: Vec<Vec<_>> = (0..3).map(|k| u.boundary_coeffs(geom, k)).collect();
    patch_faces(geom, patch)?
        .map(|f| {
            let i = f - geom.n_internal;
            let cp = own[f];
            let n = vec3::unit(sf[f]);
            let mut best: Option<(f64, usize)> = None;
            for &g in mesh.cell_faces(cp) {
                if g >= n_int {
                    continue;
                }
                let (m, other) = if own[g] == cp {
                    (vec3::unit(sf[g]), nei[g])
                } else {
                    (vec3::scale(vec3::unit(sf[g]), -1.0), own[g])
                };
                let d = vec3::dot(m, n);
                if best.map_or(true, |(b, _)| d < b) {
                    best = Some((d, other));
                }
            }
            let cq = match best {
                Some((d, q)) if d < 0.0 => q,
                _ => {
                    return Err(Error::Other(format!(
                        "patch {patch}, face {f}: the wall cell {cp} has no internal face opposite the wall"
                    )))
                }
            };
            let s_p = vec3::dot(vec3::sub(cf[f], cc[cp]), n);
            let s_q = vec3::dot(vec3::sub(cf[f], cc[cq]), n);
            if !(s_p > 0.0 && s_q > s_p) {
                return Err(Error::Other(format!(
                    "patch {patch}, face {f}: distances s_P {s_p}, s_Q {s_q} are not 0 < s_P < s_Q"
                )));
            }
            let (up, uq) = (u.values[cp], u.values[cq]);
            let dn = [0, 1, 2].map(|k| {
                let uw = coeffs[k][i].value(up[k]);
                // the outward normal points into the wall, against s
                -second_order_wall_derivative(up[k] - uw, uq[k] - uw, s_p, s_q)
            });
            Ok(SecondOrderWallFace {
                face: f,
                cell_p: cp,
                cell_q: cq,
                s_p,
                s_q,
                p_wall: linear_wall_pressure(p[cp], p[cq], s_p, s_q),
                dn,
            })
        })
        .collect()
}

/// [`wall_force_and_moment`] with second-order wall terms (opt-in, F-966, ADR 1024): the pressure of each wall face is
/// extrapolated linearly from the wall cell and the next cell (`p` are the cell values, kinematic), and the wall-normal
/// derivative of the velocity is that of the quadratic through the wall value and the two cells
/// ([`second_order_wall_terms`]). The tangential parts of the stress come from the least-squares cell gradients, as in
/// [`wall_force_and_moment`]. Dynamic units.
pub fn wall_force_and_moment_second_order(
    geom: &FvGeometry,
    patch: &str,
    u: &VectorField,
    p: &[f64],
    nu: f64,
    rho: f64,
    origin: Vec3,
) -> Result<(PatchForce, Vec3)> {
    second_order(geom, patch, u, p, nu, rho, origin, None, false)
}

/// [`wall_force_and_moment_second_order`] with the velocity gradient along the wall taken from the wall's own velocity, as
/// [`wall_force_and_moment_wall_velocity`] (F-1271, ADR 1313).
pub fn wall_force_and_moment_second_order_wall_velocity(
    geom: &FvGeometry,
    patch: &str,
    u: &VectorField,
    p: &[f64],
    nu: f64,
    rho: f64,
    origin: Vec3,
) -> Result<(PatchForce, Vec3)> {
    let tilt = tilt(geom, patch, u)?;
    second_order(geom, patch, u, p, nu, rho, origin, Some(&tilt), false)
}

/// [`wall_force_and_moment_second_order`], or with `wall_velocity` [`wall_force_and_moment_second_order_wall_velocity`], with the
/// velocity of both cells of the quadratic moved along the wall onto the normal of the face (F-1447, ADR 1583; opt-in).
#[allow(clippy::too_many_arguments)]
pub fn wall_force_and_moment_second_order_offset(
    geom: &FvGeometry,
    patch: &str,
    u: &VectorField,
    p: &[f64],
    nu: f64,
    rho: f64,
    origin: Vec3,
    wall_velocity: bool,
) -> Result<(PatchForce, Vec3)> {
    let tilt = if wall_velocity {
        Some(tilt(geom, patch, u)?)
    } else {
        None
    };
    second_order(geom, patch, u, p, nu, rho, origin, tilt.as_deref(), true)
}

/// The normal derivatives of the second-order wall terms `terms` with the velocities of P and Q moved along the wall, each with
/// the gradient of its cell, onto the normal through the face centre (F-1447, ADR 1583).
fn moved_onto_the_normal(
    geom: &FvGeometry,
    u: &VectorField,
    coeffs: &[Vec<FaceCoeffs>],
    terms: &mut [SecondOrderWallFace],
) {
    let (cf, cc) = (geom.mesh.face_centres(), geom.mesh.cell_centres());
    let at_p = wall_gradients(geom, u, coeffs, terms.iter().map(|t| t.cell_p).collect());
    let at_q = wall_gradients(geom, u, coeffs, terms.iter().map(|t| t.cell_q).collect());
    for (m, t) in terms.iter_mut().enumerate() {
        let n = geom.normal(t.face);
        let i = t.face - geom.n_internal;
        let along = |c: usize| {
            let d = vec3::sub(cf[t.face], cc[c]);
            vec3::sub(d, vec3::scale(n, vec3::dot(d, n)))
        };
        let (e_p, e_q) = (along(t.cell_p), along(t.cell_q));
        for k in (0..3).filter(|&k| coeffs[k][i].a == 0.0) {
            let (up, uq) = (u.values[t.cell_p][k], u.values[t.cell_q][k]);
            let uw = coeffs[k][i].value(up);
            let du_p = up + vec3::dot(at_p[k][m], e_p) - uw;
            let du_q = uq + vec3::dot(at_q[k][m], e_q) - uw;
            t.dn[k] = -second_order_wall_derivative(du_p, du_q, t.s_p, t.s_q);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn second_order(
    geom: &FvGeometry,
    patch: &str,
    u: &VectorField,
    p: &[f64],
    nu: f64,
    rho: f64,
    origin: Vec3,
    tilt: Option<&[Vec3]>,
    cell_offset: bool,
) -> Result<(PatchForce, Vec3)> {
    let mut terms = second_order_wall_terms(geom, patch, u, p)?;
    let mesh = &geom.mesh;
    let (sf, cf) = (mesh.face_area_vectors(), mesh.face_centres());
    let coeffs: Vec<Vec<_>> = (0..3).map(|k| u.boundary_coeffs(geom, k)).collect();
    if cell_offset {
        moved_onto_the_normal(geom, u, &coeffs, &mut terms);
    }
    let grads: Vec<Vec<Vec3>> = if nu == 0.0 || tilt.is_some() {
        vec![]
    } else {
        wall_gradients(geom, u, &coeffs, terms.iter().map(|t| t.cell_p).collect())
    };
    let (mut pf, mut vf, mut moment) = (vec3::ZERO, vec3::ZERO, vec3::ZERO);
    for (k, t) in terms.iter().enumerate() {
        let f = t.face;
        let fp = vec3::scale(sf[f], rho * t.p_wall);
        let area = vec3::norm(sf[f]);
        let dn = t.dn;
        let mut tr = dn;
        if let Some(tilt) = tilt {
            tr = along_wall(dn, vec3::unit(sf[f]), tilt[k]);
        } else if !grads.is_empty() {
            let n = vec3::unit(sf[f]);
            for (j, nj) in n.iter().enumerate() {
                let gj = grads[j][k];
                let corr = dn[j] - vec3::dot(gj, n);
                for (i2, x) in tr.iter_mut().enumerate() {
                    *x += nj * (gj[i2] + corr * n[i2]);
                }
            }
        }
        let fv = tr.map(|x| -rho * nu * x * area);
        pf = vec3::add(pf, fp);
        vf = vec3::add(vf, fv);
        moment = vec3::add(moment, vec3::cross(vec3::sub(cf[f], origin), vec3::add(fp, fv)));
    }
    Ok((
        PatchForce {
            pressure: pf,
            viscous: vf,
        },
        moment,
    ))
}

/// Force coefficient `F . dir / (0.5 rho u_ref^2 a_ref)`.
pub fn force_coefficient(force: Vec3, dir: Vec3, rho: f64, u_ref: f64, a_ref: f64) -> f64 {
    vec3::dot(force, vec3::unit(dir)) / (0.5 * rho * u_ref * u_ref * a_ref)
}

/// Moment coefficient `M . axis / (0.5 rho u_ref^2 a_ref l_ref)`.
pub fn moment_coefficient(moment: Vec3, axis: Vec3, rho: f64, u_ref: f64, a_ref: f64, l_ref: f64) -> f64 {
    vec3::dot(moment, vec3::unit(axis)) / (0.5 * rho * u_ref * u_ref * a_ref * l_ref)
}

/// Fixed monitoring point resolved to the containing (nearest-centre) cell.
#[derive(Debug, Clone, Copy)]
pub struct Probe {
    /// Requested location.
    pub point: Vec3,
    /// Cell holding the point.
    pub cell: usize,
}

impl Probe {
    /// Locate the cell whose centre is nearest to `point`.
    pub fn new(geom: &FvGeometry, point: Vec3) -> Self {
        let cc = geom.mesh.cell_centres();
        let cell = (0..cc.len())
            .min_by(|&a, &b| {
                let d = |i: usize| {
                    let r = vec3::sub(cc[i], point);
                    vec3::dot(r, r)
                };
                d(a).total_cmp(&d(b))
            })
            .unwrap_or(0);
        Probe { point, cell }
    }

    /// Cell value, linearly reconstructed with the cell gradient when given.
    pub fn sample(&self, geom: &FvGeometry, values: &[f64], grad: Option<&[Vec3]>) -> f64 {
        let v = values[self.cell];
        match grad {
            Some(g) => v + vec3::dot(g[self.cell], vec3::sub(self.point, geom.mesh.cell_centres()[self.cell])),
            None => v,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcfd_fv::gradient::least_squares;
    use rcfd_fv::FixedValue;
    use rcfd_mesh::gen::{box_mesh, channel, Grading};
    use std::sync::Arc;

    fn geom_box() -> FvGeometry {
        FvGeometry::new(Arc::new(
            box_mesh([8, 4, 2], [2.0, 1.0, 0.5], [Grading::Uniform; 3]).unwrap(),
        ))
        .unwrap()
    }

    fn all_patch_faces(g: &FvGeometry) -> Vec<(String, std::ops::Range<usize>)> {
        g.mesh.patches().iter().map(|p| (p.name.clone(), p.faces())).collect()
    }

    #[test]
    fn volume_integrals_of_polynomials() {
        let g = geom_box();
        let cc = g.mesh.cell_centres();
        let one = vec![1.0; g.n_cells()];
        assert!((volume_integral(&g, &one) - 1.0).abs() < 1e-12);
        let x: Vec<f64> = cc.iter().map(|c| c[0]).collect();
        // midpoint rule is exact for linear fields: int x dV = 1 * 0.5 * 2 = 1.0 ... (L^2/2 * 1 * 0.5)
        assert!((volume_integral(&g, &x) - 2.0 * 0.5 * 1.0).abs() < 1e-12);
        assert!((volume_average(&g, &x) - 1.0).abs() < 1e-12);
        let xy: Vec<f64> = cc.iter().map(|c| c[0] * c[1]).collect();
        // exact: (2^2/2) * (1/2) * 0.5 = 0.5 ; cell-wise products of independent axes are exact for the midpoint rule
        assert!((volume_integral(&g, &xy) - 0.5).abs() < 1e-12);
        let x2: Vec<f64> = cc.iter().map(|c| c[0] * c[0]).collect();
        let exact = 8.0 / 3.0 * 0.5;
        let err = (volume_integral(&g, &x2) - exact).abs() / exact;
        assert!(err < 5e-3 && err > 0.0, "{err}"); // second-order midpoint error
    }

    #[test]
    fn patch_areas_and_averages() {
        let g = geom_box();
        assert!((patch_area(&g, "xmin").unwrap() - 0.5).abs() < 1e-12);
        assert!((patch_area(&g, "zmax").unwrap() - 2.0).abs() < 1e-12);
        let n = g.mesh.n_boundary_faces();
        let cf = g.mesh.face_centres();
        let vals: Vec<f64> = (0..n).map(|i| cf[g.n_internal + i][1]).collect();
        // average of y over the xmax face (y in [0,1]) is 0.5
        assert!((patch_average(&g, "xmax", &vals).unwrap() - 0.5).abs() < 1e-12);
        assert!(patch_area(&g, "nope").is_err());
    }

    #[test]
    fn uniform_pressure_gives_no_net_force_on_a_closed_surface() {
        let g = geom_box();
        let n = g.mesh.n_boundary_faces();
        let p = vec![3.5; n];
        let u = VectorField::uniform("U", &g, [0.0; 3]);
        let mut total = vec3::ZERO;
        for (name, _) in all_patch_faces(&g) {
            let (f, _) = wall_force_and_moment(&g, &name, &u, &p, 0.0, 1.0, vec3::ZERO).unwrap();
            total = vec3::add(total, f.total());
        }
        assert!(vec3::norm(total) < 1e-12, "{total:?}");
    }

    #[test]
    fn hydrostatic_pressure_force_equals_the_fluid_weight() {
        // p = rho g (H - y): the fluid pushes outward on the container walls and the net force is
        // sum(p S) = integral(grad p) dV = -rho g V in y (the weight of the fluid, carried by the walls).
        let g = geom_box();
        let (grav, rho) = (9.81, 1000.0);
        let n = g.mesh.n_boundary_faces();
        let cf = g.mesh.face_centres();
        let p: Vec<f64> = (0..n).map(|i| grav * (1.0 - cf[g.n_internal + i][1])).collect();
        let u = VectorField::uniform("U", &g, [0.0; 3]);
        let mut total = vec3::ZERO;
        let mut mom = vec3::ZERO;
        for (name, _) in all_patch_faces(&g) {
            let (f, m) = wall_force_and_moment(&g, &name, &u, &p, 0.0, rho, [1.0, 0.5, 0.25]).unwrap();
            total = vec3::add(total, f.total());
            mom = vec3::add(mom, m);
        }
        let weight = rho * grav * 1.0; // V = 1
        assert!((total[1] + weight).abs() / weight < 1e-12, "{total:?}");
        assert!(total[0].abs() < 1e-9 && total[2].abs() < 1e-9);
        // the resultant acts through the centroid, so the moment about the centroid vanishes
        assert!(vec3::norm(mom) / weight < 1e-10, "{mom:?}");
    }

    #[test]
    fn couette_wall_shear_force_and_coefficient() {
        let mesh = channel([6, 10, 1], [3.0, 0.5, 1.0], [Grading::Uniform; 3], true).unwrap();
        let g = FvGeometry::new(Arc::new(mesh)).unwrap();
        let (h, uw, nu, rho) = (0.5, 2.0, 1e-3, 1.2);
        let mut u = VectorField::from_fn("U", &g, |c| [uw * c[1] / h, 0.0, 0.0]);
        u.set_bc(&g, "walls", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        // walls patch holds both walls; split by sign of the normal via the per-face check below
        let pf = vec![0.0; g.mesh.n_boundary_faces()];
        let (f, _) = wall_force_and_moment(&g, "walls", &u, &pf, nu, rho, vec3::ZERO).unwrap();
        // bottom wall at rest: force +mu U/H A in +x ; top wall also at rest here (u=0 BC), so shear on top
        // has the opposite sign for this linear field and the total over both walls is the
        // difference of two equal and opposite contributions of magnitude rho nu U/H A
        // (bottom: u_P > 0 -> force on wall in +x ; top: u_P is larger -> force bigger)
        let a = 3.0 * 1.0 / 1.0; // area of one wall: L * depth, depth = 1
        let bottom = rho * nu * (uw * (0.025 / h)) / 0.025 * a; // gradient (u_P - 0)/dn with dn = dy/2
        let top = rho * nu * (uw * (1.0 - 0.025 / h)) / 0.025 * a;
        assert!(
            (f.viscous[0] - (bottom + top)).abs() / (bottom + top) < 1e-10,
            "{:?}",
            f.viscous
        );
        assert!(f.viscous[1].abs() < 1e-12);
        let cd = force_coefficient(f.viscous, [1.0, 0.0, 0.0], rho, uw, a);
        assert!((cd - f.viscous[0] / (0.5 * rho * uw * uw * a)).abs() < 1e-14);

        // ADR 0164: a uniform face viscosity equal to nu gives the same bits; a doubled wall-face value doubles the
        // viscous part and leaves the pressure part alone
        let mut nuf = vec![nu; g.mesh.n_faces()];
        let (fe, me) = wall_force_and_moment_face_viscosity(&g, "walls", &u, &pf, &nuf, rho, vec3::ZERO).unwrap();
        let (f0, m0) = wall_force_and_moment(&g, "walls", &u, &pf, nu, rho, vec3::ZERO).unwrap();
        for k in 0..3 {
            assert_eq!(fe.viscous[k].to_bits(), f0.viscous[k].to_bits());
            assert_eq!(fe.pressure[k].to_bits(), f0.pressure[k].to_bits());
            assert_eq!(me[k].to_bits(), m0[k].to_bits());
        }
        for fc in g.mesh.patch("walls").unwrap().faces() {
            nuf[fc] = 2.0 * nu;
        }
        let (f2, _) = wall_force_and_moment_face_viscosity(&g, "walls", &u, &pf, &nuf, rho, vec3::ZERO).unwrap();
        assert!((f2.viscous[0] / f0.viscous[0] - 2.0).abs() < 1e-12);
        assert!(wall_force_and_moment_face_viscosity(&g, "walls", &u, &pf, &nuf[1..], rho, vec3::ZERO).is_err());
    }

    /// Field `f(x)` on the box with exact fixed face values on every patch.
    fn exact_field(g: &FvGeometry, f: impl Fn(Vec3) -> Vec3) -> VectorField {
        let mut u = VectorField::from_fn("U", g, &f);
        let cf = g.mesh.face_centres();
        for (name, faces) in all_patch_faces(g) {
            let vals: Vec<Vec3> = faces.map(|fc| f(cf[fc])).collect();
            u.set_bc(g, &name, Box::new(FixedValue(rcfd_fv::bc::Profile::PerFace(vals))))
                .unwrap();
        }
        u
    }

    #[test]
    fn rigid_rotation_has_no_viscous_force_or_moment() {
        // u = Omega x r has zero strain rate: nu (grad u + grad u^T) = 0, although nu du/dn does not vanish.
        let g = geom_box();
        let u = exact_field(&g, |x| [-2.0 * x[1], 2.0 * x[0], 0.0]);
        let pf = vec![0.0; g.mesh.n_boundary_faces()];
        let (mut fsum, mut msum) = (vec3::ZERO, vec3::ZERO);
        for (name, _) in all_patch_faces(&g) {
            let (f, m) = wall_force_and_moment(&g, &name, &u, &pf, 0.1, 1.0, [0.3, 0.2, 0.1]).unwrap();
            assert!(vec3::norm(f.viscous) < 1e-12, "{name}: {:?}", f.viscous);
            fsum = vec3::add(fsum, f.viscous);
            msum = vec3::add(msum, m);
        }
        assert!(
            vec3::norm(fsum) < 1e-12 && vec3::norm(msum) < 1e-12,
            "{fsum:?} {msum:?}"
        );
    }

    #[test]
    fn simple_shear_traction_includes_the_transpose_term() {
        // u = (gamma y, 0, 0): sigma_xy = sigma_yx = nu gamma. On xmax (outward normal +x) the fluid pulls the wall
        // with -nu gamma A in y; nu du/dn alone (normal derivative of u_x) would give zero.
        let g = geom_box();
        let (gamma, nu, rho) = (3.0, 0.02, 1.5);
        let u = exact_field(&g, |x| [gamma * x[1], 0.0, 0.0]);
        let pf = vec![0.0; g.mesh.n_boundary_faces()];
        let (f, _) = wall_force_and_moment(&g, "xmax", &u, &pf, nu, rho, vec3::ZERO).unwrap();
        let area = 1.0 * 0.5;
        assert!(
            (f.viscous[1] + rho * nu * gamma * area).abs() < 1e-12,
            "{:?}",
            f.viscous
        );
        assert!(f.viscous[0].abs() < 1e-12 && f.viscous[2].abs() < 1e-12);
        // on ymax (outward normal +y) the shear is the usual -nu gamma A in x
        let (f, _) = wall_force_and_moment(&g, "ymax", &u, &pf, nu, rho, vec3::ZERO).unwrap();
        let area = 2.0 * 0.5;
        assert!(
            (f.viscous[0] + rho * nu * gamma * area).abs() < 1e-12,
            "{:?}",
            f.viscous
        );
        assert!(f.viscous[1].abs() < 1e-12);
    }

    #[test]
    fn mass_flux_and_scalar_flux_through_a_channel() {
        let mesh = channel([6, 4, 1], [3.0, 1.0, 0.2], [Grading::Uniform; 3], true).unwrap();
        let g = FvGeometry::new(Arc::new(mesh)).unwrap();
        let mut u = VectorField::uniform("U", &g, [1.5, 0.0, 0.0]);
        u.set_bc(&g, "inlet", Box::new(FixedValue::vector([1.5, 0.0, 0.0])))
            .unwrap();
        let bu = u.boundary_values(&g);
        let phi = rcfd_fv::convection::face_flux(&g, &u.values, &bu);
        let q_in = volume_flux(&g, "inlet", &phi).unwrap();
        let q_out = volume_flux(&g, "outlet", &phi).unwrap();
        assert!((q_in + 1.5 * 1.0 * 0.2).abs() < 1e-12, "{q_in}");
        assert!((q_in + q_out).abs() < 1e-12);
        assert!((mass_flux(&g, "outlet", &phi, 2.0).unwrap() - 2.0 * 0.3).abs() < 1e-12);
        let tf = vec![10.0; g.mesh.n_boundary_faces()];
        assert!((scalar_flux(&g, "outlet", &phi, &tf).unwrap() - 3.0).abs() < 1e-12);
    }

    #[test]
    fn conductive_heat_flow_matches_fourier_law() {
        let mesh = channel([4, 8, 1], [1.0, 1.0, 0.1], [Grading::Uniform; 3], true).unwrap();
        let g = FvGeometry::new(Arc::new(mesh)).unwrap();
        // linear temperature T = 300 + 100 y, hot top wall fixed at 400, cold bottom at 300
        let mut t = ScalarField::from_fn("T", &g, |c| 300.0 + 100.0 * c[1]);
        t.set_bc(&g, "walls", Box::new(FixedValue::scalar(350.0))).unwrap();
        // fixed 350 on both walls with cell value 300+100y: gradient_n = (350 - T_P)/dn
        let q = conductive_heat_flow(&g, "walls", &t, 0.5).unwrap();
        let dn = 0.0625;
        let expect = -0.5 * ((350.0 - (300.0 + 100.0 * dn)) / dn + (350.0 - (300.0 + 100.0 * (1.0 - dn))) / dn) * 0.1;
        assert!((q - expect).abs() < 1e-9 * expect.abs().max(1.0), "{q} {expect}");
    }

    #[test]
    fn probe_samples_with_gradient_reconstruction() {
        let g = geom_box();
        let f = |c: Vec3| 1.0 + 2.0 * c[0] - 3.0 * c[1];
        let vals: Vec<f64> = g.mesh.cell_centres().iter().map(|&c| f(c)).collect();
        let bv: Vec<f64> = (0..g.mesh.n_boundary_faces())
            .map(|i| f(g.mesh.face_centres()[g.n_internal + i]))
            .collect();
        let grad = least_squares(&g, &vals, &bv);
        let probe = Probe::new(&g, [0.93, 0.41, 0.2]);
        let nearest = probe.sample(&g, &vals, None);
        let recon = probe.sample(&g, &vals, Some(&grad));
        assert!((recon - f([0.93, 0.41, 0.2])).abs() < 1e-9);
        assert!((nearest - f([0.93, 0.41, 0.2])).abs() > 1e-3);
    }
}
