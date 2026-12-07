//! Laminated shell: layup stiffness, ply stresses, failure indices.
//!
//! A [`crate::BlockProperty::Layup`] lists its plies bottom first (the `-e_3` side). Each ply has a material
//! (`IsotropicElastic` or `Orthotropic`), a thickness and the angle of its material axis 1 from the element's first
//! axis `e_1` about the normal. Classical lamination theory gives the membrane, coupling and bending stiffness `A`,
//! `B`, `D`, the transverse shear stiffness `H` (factor 5/6), the thermal resultants of a temperature uniform through
//! the thickness and the mass moments ([`laminate`]). [`section_stiffness`] is the laminate's side of the
//! section-stiffness hook of the shell ([`crate::shell::section_of`]); one isotropic ply takes the homogeneous section,
//! so that it gives the bits of a `Shell` block of that material and thickness. [`ply_stresses_at`] and
//! [`layup_response`] give the strains and stresses at the bottom and top of each ply in its material axes, and
//! [`failure_index`] the maximum-stress, maximum-strain, Tsai-Hill and Tsai-Wu indices with their reserve factors.
//!
//! A layup also takes the body loads (gravity and the centrifugal load with the mass moments `m0`, `m1`; the nodal body
//! force over the total thickness), the pre-stress and geometric stiffness of its membrane resultants (buckling,
//! pre-stressed modes) and the spin-softening mass of its mass moments (the rotating part); one isotropic ply takes the
//! calls of its `Shell` twin on each. The corotated Newton path still refuses a layup naming [`FOLLOW_UP`].
//!
//! A block with an orientation reference ([`crate::SolidMesh::set_shell_orientation`]) measures the ply angles from the
//! projection of the reference onto each facet; the element takes its plies with every angle increased by the angle
//! `phi` of that projection from `e_1` ([`crate::shell::reference_angle`]). Without a reference nothing changes.

use crate::error::invalid;
use crate::error::{FemError, Result};
use crate::mesh::Ply;
use crate::model::Material;
use crate::shell::{homogeneous_section, SectionStiffness, ShearStiffness, SHEAR_FACTOR};

/// The package named when a path that does not take a layup is given one.
pub const FOLLOW_UP: &str = "a follow-up of ADR 0496";

/// A 3 x 3 matrix, rows.
pub type Matrix3 = [[f64; 3]; 3];

/// The in-plane constants of a ply in its material axes.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct PlyConstants {
    /// The reduced stiffness `Q` (plane stress, engineering shear), Pa.
    pub q: Matrix3,
    /// `E1`, `E2`, Pa.
    pub e: [f64; 2],
    /// `G12`, `G13`, `G23`, Pa.
    pub g: [f64; 3],
    /// `alpha1`, `alpha2`, 1/K.
    pub alpha: [f64; 2],
    /// Density, kg/m^3.
    pub density: f64,
}

#[allow(clippy::needless_pass_by_value)] // the owned argument keeps the call sites plain
fn ply_error(k: usize, reason: String) -> FemError {
    invalid("ply", format!("ply {k}: {reason}"))
}

/// The constants of ply `k` (its index for the refusal), or the refusal of a material that is not a ply material.
pub fn ply_constants(ply: &Ply, k: usize) -> Result<PlyConstants> {
    let (e1, e2, nu12, g, alpha, density) = match &ply.material {
        Material::IsotropicElastic {
            e,
            nu,
            density,
            expansion,
        } => {
            let g = e / (2.0 * (1.0 + nu));
            (*e, *e, *nu, [g, g, g], [*expansion, *expansion], *density)
        }
        Material::Orthotropic {
            e,
            nu,
            g,
            density,
            expansion,
            ..
        } => (e[0], e[1], nu[0], *g, [expansion[0], expansion[1]], *density),
        other @ (Material::Tabulated { .. }
        | Material::Viscoelastic { .. }
        | Material::Creep { .. }
        | Material::J2 { .. }
        | Material::Hyperelastic { .. }) => {
            return Err(ply_error(
                k,
                format!(
                    "a {} material is not a ply material (IsotropicElastic or Orthotropic; ADR 0496 D1)",
                    other.name()
                ),
            ))
        }
    };
    let nu21 = nu12 * e2 / e1;
    let d = 1.0 - nu12 * nu21;
    let q = [
        [e1 / d, nu12 * e2 / d, 0.0],
        [nu12 * e2 / d, e2 / d, 0.0],
        [0.0, 0.0, g[0]],
    ];
    Ok(PlyConstants {
        q,
        e: [e1, e2],
        g,
        alpha,
        density,
    })
}

/// The refusals of a list of plies: an empty list; for each ply in order a thickness that is not positive and finite,
/// an angle that is not finite, a material that is not `IsotropicElastic` or `Orthotropic`. The error is `InvalidValue
/// { key: "ply" }` naming the ply.
pub fn check_plies(plies: &[Ply]) -> Result<()> {
    if plies.is_empty() {
        return Err(invalid("plies", "a layup needs at least one ply".to_string()));
    }
    for (k, ply) in plies.iter().enumerate() {
        if !(ply.thickness > 0.0 && ply.thickness.is_finite()) {
            return Err(ply_error(
                k,
                format!("the thickness {} must be positive and finite", ply.thickness),
            ));
        }
        if !ply.angle.is_finite() {
            return Err(ply_error(k, format!("the angle {} must be finite", ply.angle)));
        }
        ply_constants(ply, k)?;
    }
    Ok(())
}

/// `T_s(theta)`: the stress in material axes from element axes, `sigma_m = T_s sigma_e`.
pub fn stress_rotation(theta: f64) -> Matrix3 {
    let (s, c) = theta.sin_cos();
    [
        [c * c, s * s, 2.0 * c * s],
        [s * s, c * c, -2.0 * c * s],
        [-c * s, c * s, c * c - s * s],
    ]
}

/// `T_e(theta)`: the engineering strain in material axes from element axes, `eps_m = T_e eps_e`.
pub fn strain_rotation(theta: f64) -> Matrix3 {
    let (s, c) = theta.sin_cos();
    [
        [c * c, s * s, c * s],
        [s * s, c * c, -c * s],
        [-2.0 * c * s, 2.0 * c * s, c * c - s * s],
    ]
}

fn mat3(a: &Matrix3, b: &Matrix3) -> Matrix3 {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    r
}

fn mul3(a: &Matrix3, v: [f64; 3]) -> [f64; 3] {
    [
        a[0][0] * v[0] + a[0][1] * v[1] + a[0][2] * v[2],
        a[1][0] * v[0] + a[1][1] * v[1] + a[1][2] * v[2],
        a[2][0] * v[0] + a[2][1] * v[1] + a[2][2] * v[2],
    ]
}

/// `Qbar = T_s(-theta) Q T_e(theta)`, the ply stiffness in element axes.
pub fn rotated_stiffness(q: &Matrix3, theta: f64) -> Matrix3 {
    mat3(&stress_rotation(-theta), &mat3(q, &strain_rotation(theta)))
}

/// `alphabar = T_e(-theta) (alpha1, alpha2, 0)`, the expansion in element axes, engineering shear.
pub fn rotated_expansion(alpha: [f64; 2], theta: f64) -> [f64; 3] {
    mul3(&strain_rotation(-theta), [alpha[0], alpha[1], 0.0])
}

/// `Hbar = R^T diag(G13, G23) R`, `R = [[c, s], [-s, c]]`.
pub fn rotated_shear(g13: f64, g23: f64, theta: f64) -> [[f64; 2]; 2] {
    let (s, c) = theta.sin_cos();
    [
        [c * c * g13 + s * s * g23, c * s * (g13 - g23)],
        [c * s * (g13 - g23), s * s * g13 + c * c * g23],
    ]
}

/// The stiffness, thermal resultants and mass moments of a layup by classical lamination theory.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Laminate {
    /// `A`, N/m.
    pub a: Matrix3,
    /// `B`, N.
    pub b: Matrix3,
    /// `D`, N m.
    pub d: Matrix3,
    /// `H = (5/6) sum Hbar_k t_k`, N/m.
    pub h: [[f64; 2]; 2],
    /// `N_th = sum Qbar_k alphabar_k t_k`, per kelvin, N/(m K).
    pub n_th: [f64; 3],
    /// `M_th = sum Qbar_k alphabar_k t_k zbar_k`, per kelvin, N/K. Also the membrane force per unit through-thickness
    /// gradient `dT/dz`.
    pub m_th: [f64; 3],
    /// `P_th = sum Qbar_k alphabar_k (t_k zbar_k^2 + t_k^3/12)`, the moment per unit through-thickness gradient
    /// `dT/dz`, N m/K.
    pub p_th: [f64; 3],
    /// The total thickness, m.
    pub thickness: f64,
    /// `(m0, m1, m2) = sum rho_k t_k (1, zbar_k, zbar_k^2 + t_k^2/12)`.
    pub mass: [f64; 3],
    /// `z_0 = -t/2, ..., z_n`, the ply interfaces bottom first.
    pub z: Vec<f64>,
}

/// The laminate of a list of plies by the general sums, after [`check_plies`].
pub fn laminate(plies: &[Ply]) -> Result<Laminate> {
    check_plies(plies)?;
    let t: f64 = plies.iter().map(|p| p.thickness).sum();
    let mut out = Laminate {
        a: [[0.0; 3]; 3],
        b: [[0.0; 3]; 3],
        d: [[0.0; 3]; 3],
        h: [[0.0; 2]; 2],
        n_th: [0.0; 3],
        m_th: [0.0; 3],
        p_th: [0.0; 3],
        thickness: t,
        mass: [0.0; 3],
        z: Vec::with_capacity(plies.len() + 1),
    };
    let mut z = -0.5 * t;
    out.z.push(z);
    for (k, ply) in plies.iter().enumerate() {
        let pc = ply_constants(ply, k)?;
        let tk = ply.thickness;
        let zb = z + 0.5 * tk;
        let qb = rotated_stiffness(&pc.q, ply.angle);
        let ab = rotated_expansion(pc.alpha, ply.angle);
        let qa = mul3(&qb, ab);
        let hb = rotated_shear(pc.g[1], pc.g[2], ply.angle);
        let i2 = tk * zb * zb + tk * tk * tk / 12.0;
        for i in 0..3 {
            for j in 0..3 {
                out.a[i][j] += qb[i][j] * tk;
                out.b[i][j] += qb[i][j] * tk * zb;
                out.d[i][j] += qb[i][j] * i2;
            }
            out.n_th[i] += qa[i] * tk;
            out.m_th[i] += qa[i] * tk * zb;
            out.p_th[i] += qa[i] * i2;
        }
        for i in 0..2 {
            for j in 0..2 {
                out.h[i][j] += SHEAR_FACTOR * hb[i][j] * tk;
            }
        }
        out.mass[0] += pc.density * tk;
        out.mass[1] += pc.density * tk * zb;
        out.mass[2] += pc.density * i2;
        z += tk;
        out.z.push(z);
    }
    Ok(out)
}

/// `Some((material, thickness))` for a layup of one `IsotropicElastic` ply: the route to the homogeneous functions of
/// the shell.
pub fn single_isotropic(plies: &[Ply]) -> Option<(&Material, f64)> {
    match plies {
        [ply] if matches!(ply.material, Material::IsotropicElastic { .. }) => Some((&ply.material, ply.thickness)),
        _ => None,
    }
}

/// The section stiffness of a layup: one isotropic ply gives [`homogeneous_section`] of its material and thickness; any
/// other layup `A`, `Some(B)`, `D`, `Matrix(H)` and the drilling pair `(A66/t, t)`. Refuses as [`check_plies`].
pub fn section_stiffness(plies: &[Ply]) -> Result<SectionStiffness> {
    check_plies(plies)?;
    if let Some((material, t)) = single_isotropic(plies) {
        return Ok(homogeneous_section(material, t));
    }
    let l = laminate(plies)?;
    Ok(SectionStiffness::new(
        l.a,
        Some(l.b),
        l.d,
        ShearStiffness::Matrix(l.h),
        [l.a[2][2] / l.thickness, l.thickness],
    ))
}
