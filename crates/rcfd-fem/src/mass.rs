//! Mass matrices. Declared by ADR 0271; filled by ADR 0284.
//!
//! The consistent mass matrix is the kinetic energy of the interpolated velocity: `M_{(a,i),(b,j)} = delta_ij int rho N_a
//! N_b dV`, summed over the points of each element's mass rule (ADR 0273 D3: `tet_4` for Tet4, `gauss_3` for Hex8, `tet_14`
//! for Tet10; exact on straight tetrahedra and on every trilinear hexahedron). It is assembled with
//! [`crate::assemble::assemble_with`], on the stiffness pattern and bit-identical for any thread count.
//!
//! Rigid motions `t + w x (x - p)` are in every element space, so `R^T M S` of two of them is the exact integral of `rho r .
//! s`; [`mass_properties`] reads the mass, the centre of mass and the inertia tensor from it (ADR 0284 D1).

use crate::assemble::assemble_with;
use crate::element::{element_for, Element, ElementMatrix};
use crate::error::{FemError, Result};
use crate::model::SolidModel;
use crate::quadrature::QuadratureRule;
use rcfd_core::vec3::Vec3;
use rcfd_linalg::CsrMatrix;

/// The consistent element mass matrix with the element's mass rule.
pub fn element_mass(element: &dyn Element, coords: &[Vec3], density: f64) -> Result<ElementMatrix> {
    element_mass_with_rule(element, coords, density, element.mass_rule())
}

/// The consistent element mass matrix `rho sum_q w_q det J_q N_a N_b` (on each of the three components) with a given rule.
/// The scalar matrix is computed for `a <= b` and mirrored, so the result is exactly symmetric.
pub fn element_mass_with_rule(
    element: &dyn Element,
    coords: &[Vec3],
    density: f64,
    rule: &QuadratureRule,
) -> Result<ElementMatrix> {
    let n = element.n_nodes();
    let mut s = vec![0.0; n * n];
    for ip in element.integration_points(coords, rule)? {
        let w = ip.weight;
        let nv = &ip.geometry.n;
        for a in 0..n {
            let wa = w * nv[a];
            for b in a..n {
                s[a * n + b] += wa * nv[b];
            }
        }
    }
    let size = 3 * n;
    let mut m = ElementMatrix::zeros(size);
    let v = m.values_mut();
    for a in 0..n {
        for b in a..n {
            let mab = density * s[a * n + b];
            for i in 0..3 {
                v[(3 * a + i) * size + 3 * b + i] = mab;
                v[(3 * b + i) * size + 3 * a + i] = mab;
            }
        }
    }
    Ok(m)
}

/// The consistent mass matrix of a model, with the available parallelism.
pub fn consistent(model: &SolidModel) -> Result<CsrMatrix> {
    consistent_with(model, None)
}

/// The consistent mass matrix with `threads` workers (`None`: the available parallelism); bit-identical for any value. A
/// Beam2 element gives [`crate::beam::element_mass`] (ADR 0417 D6), a Shell4 element [`crate::shell::element_mass`] (ADR
/// 0432 D6), a Shell3 element [`crate::shell3::element_mass`] (ADR 0454 D2).
///
/// The point masses of the model ([`SolidModel::add_nodal_mass`]) are added to the diagonal of the translations (ADR 1282).
pub fn consistent_with(model: &SolidModel, threads: Option<usize>) -> Result<CsrMatrix> {
    let mut m = element_masses(model, threads)?;
    add_nodal_masses(model, &mut m)?;
    Ok(m)
}

fn add_nodal_masses(model: &SolidModel, m: &mut CsrMatrix) -> Result<()> {
    let dofs = model.dof_map();
    for &(node, mass) in model.nodal_masses() {
        for c in 0..3 {
            let place = dofs.equation(node, c).and_then(|eq| {
                let (s, e) = (m.row_ptr[eq], m.row_ptr[eq + 1]);
                m.col[s..e].binary_search(&eq).ok().map(|k| s + k)
            });
            let k = place.ok_or_else(|| FemError::InvalidValue {
                key: "nodal mass",
                reason: format!("node {node} belongs to no element"),
            })?;
            m.val[k] += mass;
        }
    }
    Ok(())
}

fn element_masses(model: &SolidModel, threads: Option<usize>) -> Result<CsrMatrix> {
    assemble_with(model, threads, |ctx| {
        if ctx.kind == crate::mesh::ElementKind::Beam2 {
            return crate::beam::model_element_mass(model.mesh(), ctx.element, ctx.coords, ctx.material);
        }
        if ctx.kind == crate::mesh::ElementKind::Shell4 {
            return crate::shell::model_element_mass(model.mesh(), ctx.element, ctx.coords, ctx.material);
        }
        if ctx.kind == crate::mesh::ElementKind::Shell3 {
            return crate::shell3::model_element_mass(model.mesh(), ctx.element, ctx.coords, ctx.material);
        }
        element_mass(element_for(ctx.kind), ctx.coords, ctx.material.density())
    })
}

/// The six rigid motions of a model as nodal vectors (one value per equation of its `DofMap`): the unit translations along
/// x, y, z, then the unit rotations about the axes x, y, z through `about`, `e_k x (x - about)`; at a node with rotations
/// (ADR 0417) the rotation `k` also has the value 1 at its rotation component `3 + k`.
pub fn rigid_motions(model: &SolidModel, about: Vec3) -> [Vec<f64>; 6] {
    let dofs = model.dof_map();
    let nodes = model.mesh().nodes();
    let n = dofs.n_equations();
    let mut r: [Vec<f64>; 6] = Default::default();
    for v in r.iter_mut() {
        *v = vec![0.0; n];
    }
    for (a, p) in nodes.iter().enumerate() {
        let y = [p[0] - about[0], p[1] - about[1], p[2] - about[2]];
        // e_x x y = (0, -y_z, y_y), e_y x y = (y_z, 0, -y_x), e_z x y = (-y_y, y_x, 0)
        let rot = [[0.0, -y[2], y[1]], [y[2], 0.0, -y[0]], [-y[1], y[0], 0.0]];
        for c in 0..dofs.components(a).min(3) {
            let eq = dofs.equation(a, c).expect("component of an existing node");
            r[c][eq] = 1.0;
            for k in 0..3 {
                r[3 + k][eq] = rot[k][c];
            }
        }
        for c in 3..dofs.components(a).min(6) {
            let eq = dofs.equation(a, c).expect("component of an existing node");
            r[c][eq] = 1.0;
        }
    }
    r
}

/// Mass, centre of mass and inertia tensor (about the centre of mass) of a model, from a mass matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MassProperties {
    /// Total mass, kg.
    pub mass: f64,
    /// Centre of mass, m.
    pub centre: Vec3,
    /// Inertia tensor about the centre of mass, `int rho (|y|^2 I - y y^T)`, kg m^2.
    pub inertia: [[f64; 3]; 3],
}

fn m_dot(m: &CsrMatrix, a: &[f64], b: &[f64]) -> f64 {
    let mut mb = vec![0.0; m.n];
    m.matvec(b, &mut mb);
    a.iter().zip(&mb).map(|(x, y)| x * y).sum()
}

/// The mass properties `r^T M r` of the rigid motions (ADR 0284 D1): the mass from a translation, the centre of mass from
/// the translations against the rotations about the origin, and the inertia from the rotations about that centre.
pub fn mass_properties(model: &SolidModel, m: &CsrMatrix) -> Result<MassProperties> {
    let n = model.dof_map().n_equations();
    if m.n != n || m.ncols != n {
        return Err(FemError::FieldLength {
            key: "mass matrix",
            expected: n,
            found: m.n,
        });
    }
    let r0 = rigid_motions(model, [0.0; 3]);
    let mass = m_dot(m, &r0[0], &r0[0]);
    if !(mass > 0.0 && mass.is_finite()) {
        return Err(FemError::InvalidValue {
            key: "density",
            reason: format!("total mass {mass:e} is not positive"),
        });
    }
    // Translation against rotation about the origin: int rho e_i . (e_k x x) = m e_i . (e_k x x_c), and
    // e_y . (e_z x x) = x, e_z . (e_x x x) = y, e_x . (e_y x x) = z.
    let centre = [
        m_dot(m, &r0[1], &r0[5]) / mass,
        m_dot(m, &r0[2], &r0[3]) / mass,
        m_dot(m, &r0[0], &r0[4]) / mass,
    ];
    let rc = rigid_motions(model, centre);
    let mut inertia = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in i..3 {
            let v = m_dot(m, &rc[3 + i], &rc[3 + j]);
            inertia[i][j] = v;
            inertia[j][i] = v;
        }
    }
    Ok(MassProperties { mass, centre, inertia })
}

// ------------------------------------------------------------------------------------------------------------------------
// F-1068 (ADR 1028 D1): the mass properties of the elements of an element set, by the element quadrature.

/// The mass, centre of mass and inertia tensor (about the centre) of the elements of the element set `set`, each with its
/// material's density, integrated with each element's mass rule (ADR 1028 D1, A3: exact for Tet4, Hex8 and straight-edged
/// Tet10 and Hex20). Two passes over the same points in the set's element order: the mass and the first moment, then the
/// tensor about the centre. Refuses an unknown or empty set, an element that is not a solid kind (Tet4, Tet10, Hex8,
/// Hex20), and a density that is not finite and positive, naming the material's element set.
pub fn set_mass_properties(model: &SolidModel, set: &str) -> Result<MassProperties> {
    use crate::error::SetKind;
    use crate::mesh::ElementKind;
    let mesh = model.mesh();
    let elements = mesh.element_set(set).ok_or_else(|| FemError::UnknownSet {
        kind: SetKind::Element,
        name: set.to_string(),
    })?;
    if elements.is_empty() {
        return Err(FemError::InvalidValue {
            key: "element set",
            reason: format!("element set '{set}' is empty"),
        });
    }
    for &e in elements {
        let kind = mesh.element_kind(e);
        if !matches!(
            kind,
            ElementKind::Tet4 | ElementKind::Tet10 | ElementKind::Hex8 | ElementKind::Hex20
        ) {
            return Err(FemError::InvalidValue {
                key: "element set",
                reason: format!(
                    "element {e} of element set '{set}' is a {} element; the mass properties take Tet4, Tet10, Hex8 \
                     and Hex20 elements",
                    kind.name()
                ),
            });
        }
    }
    let materials = model.material_indices()?;
    for &e in elements {
        let (on, material) = &model.materials()[materials[e]];
        let rho = material.density();
        if !(rho.is_finite() && rho > 0.0) {
            return Err(FemError::InvalidValue {
                key: "density",
                reason: format!(
                    "the material on element set '{on}' has density {rho:e}; the mass properties of element set '{set}' \
                     need a positive density"
                ),
            });
        }
    }
    // Pass 1: the points of every element with their weights `rho w det J`.
    let mut points: Vec<(f64, Vec3)> = Vec::new();
    for &e in elements {
        let kind = mesh.element_kind(e);
        let element = element_for(kind);
        let coords: Vec<Vec3> = mesh.element_nodes(e).iter().map(|&n| mesh.nodes()[n]).collect();
        let rho = model.materials()[materials[e]].1.density();
        for ip in element.integration_points(&coords, element.mass_rule())? {
            points.push((rho * ip.weight, ip.geometry.x));
        }
    }
    let mut mass = 0.0;
    let mut first = [0.0; 3];
    for (w, x) in &points {
        mass += w;
        for i in 0..3 {
            first[i] += w * x[i];
        }
    }
    let centre = [first[0] / mass, first[1] / mass, first[2] / mass];
    // Pass 2: the tensor about the centre, int rho (|y|^2 1 - y y^T), y = x - c.
    let mut inertia = [[0.0; 3]; 3];
    for (w, x) in &points {
        let y = [x[0] - centre[0], x[1] - centre[1], x[2] - centre[2]];
        let yy = y[0] * y[0] + y[1] * y[1] + y[2] * y[2];
        for i in 0..3 {
            for j in i..3 {
                let delta = if i == j { yy } else { 0.0 };
                inertia[i][j] += w * (delta - y[i] * y[j]);
            }
        }
    }
    for i in 0..3 {
        for j in 0..i {
            inertia[i][j] = inertia[j][i];
        }
    }
    Ok(MassProperties { mass, centre, inertia })
}

impl MassProperties {
    /// The moment of inertia about the axis `axis` (any finite non-zero length) through `origin`, by the parallel-axis
    /// rule (ADR 1028 A4): `n^T I_c n + m (|d|^2 - (d . n)^2)` with `n` the unit axis and `d = centre - origin`.
    pub fn inertia_about(&self, axis: Vec3, origin: Vec3) -> Result<f64> {
        let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        if !(len.is_finite() && len > 0.0) {
            return Err(FemError::InvalidValue {
                key: "axis",
                reason: format!(
                    "the axis ({}, {}, {}) must be finite and not zero",
                    axis[0], axis[1], axis[2]
                ),
            });
        }
        if origin.iter().any(|v| !v.is_finite()) {
            return Err(FemError::InvalidValue {
                key: "origin",
                reason: "the origin must be finite".into(),
            });
        }
        let n = [axis[0] / len, axis[1] / len, axis[2] / len];
        let mut about_centre = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                about_centre += n[i] * self.inertia[i][j] * n[j];
            }
        }
        let d = [
            self.centre[0] - origin[0],
            self.centre[1] - origin[1],
            self.centre[2] - origin[2],
        ];
        let dn = d[0] * n[0] + d[1] * n[1] + d[2] * n[2];
        let dd = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        Ok(about_centre + self.mass * (dd - dn * dn))
    }
}
