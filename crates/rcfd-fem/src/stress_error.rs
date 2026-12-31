//! How far the stress of a solid result can be trusted (F-1657, ADR 1739): the likely error of the stress at every node, from
//! the patch recovery of [`crate::estimate`], and what the place of a large stress says of it.
//!
//! * Parts (D1): the elements of one material that hang together by common nodes. Each is recovered alone, so neither a joint
//!   of two materials nor a contact is smoothed over.
//! * The likely error (D3): in each element the largest von Mises stress, over its nodes, of the recovered stress less the
//!   element's own; at a node the largest of its elements. It is an estimate and no bound.
//! * The place (D5): an inner edge without a radius, the edge of a joint of two materials, or cells too coarse.

use crate::assemble::element_dofs;
use crate::element::element_for;
use crate::error::{FemError, Result};
use crate::estimate::{
    estimate_rule, invert6, parallel_map, quadratic_form, recover_samples, sampling_rule, PatchOptions, Samples,
};
use crate::mat_ortho::{self, MaterialPoints};
use crate::material::{Matrix6, PointContext};
use crate::mesh::{ElementKind, FaceRef, SolidMesh};
use crate::model::{DofMap, SolidModel};
use crate::recover::{extrapolate, nodal_average_per_material, von_mises, IntegrationPointField};
use crate::thermal;
use rcfd_core::vec3::{cross, dot, norm, sub, Vec3};
use std::collections::{BTreeMap, BTreeSet};

/// An edge of the surface that turns inwards by this many degrees or more has no radius (D5).
pub const INNER_EDGE_TURN: f64 = 30.0;

/// The share of the largest stress below which the relative error is taken over this share (D3).
const SMALL: f64 = 0.01;

/// By how much the stress may fall within one cell: the closed form of a hole at cells of a quarter of its radius (quadratic)
/// and of a sixth (linear) (D5).
fn change_allowed(kind: ElementKind) -> f64 {
    match kind {
        ElementKind::Tet10 | ElementKind::Hex20 | ElementKind::Wedge15 => 1.0 / 3.0,
        _ => 0.25,
    }
}

/// What speaks against the stress at a place.
#[derive(Debug, Clone, PartialEq)]
pub enum Finding {
    /// The surface turns inwards by `turn` degrees at an edge near by, without a radius.
    InnerEdge {
        /// The turn, degrees.
        turn: f64,
        /// The middle of the edge.
        position: Vec3,
    },
    /// A node on the surface that belongs to two different materials.
    MaterialEdge,
    /// The cells are too coarse.
    Coarse,
}

/// The place of a stress, judged.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// The node.
    pub node: usize,
    /// The von Mises stress there, as the report has it.
    pub von_mises: f64,
    /// Its likely error; `None` where no patch could be solved.
    pub likely_error: Option<f64>,
    /// That over the stress.
    pub relative: Option<f64>,
    /// By which share the stress falls within a cell of the node.
    pub change_within_cell: f64,
    /// What speaks against it.
    pub findings: Vec<Finding>,
}

/// The likely error of the stress of one result.
#[derive(Debug, Clone, PartialEq)]
pub struct StressError {
    nodal: Vec<Option<f64>>,
    von_mises: Vec<f64>,
    largest: f64,
    of_model: f64,
    parts: Vec<usize>,
    n_parts: usize,
    kept: Vec<Vec<[f64; 6]>>,
}

/// The stress of a displacement at any point of an element, as the integration points have it.
struct Stresses<'a> {
    model: &'a SolidModel,
    materials: &'a [usize],
    u: &'a [f64],
    dofs: DofMap,
    points: Option<MaterialPoints<'a>>,
    delta_t: Option<Vec<f64>>,
}

impl Stresses<'_> {
    /// The stress and the elasticity at the reference points `xis` of element `e`, with the positions and shape values.
    #[allow(clippy::type_complexity)]
    fn at(&self, e: usize, xis: &[[f64; 3]]) -> Result<Vec<([f64; 6], Matrix6, Vec3, Vec<f64>, f64)>> {
        let mesh = self.model.mesh();
        let element = element_for(mesh.element_kind(e));
        let nodes = mesh.element_nodes(e);
        let coords: Vec<Vec3> = nodes.iter().map(|&n| mesh.nodes()[n]).collect();
        let ue: Vec<f64> = element_dofs(&self.dofs, nodes).iter().map(|&q| self.u[q]).collect();
        let material = &self.model.materials()[self.materials[e]].1;
        let opted = crate::hex8x::opted(mesh, e);
        if opted.is_some() && self.delta_t.is_some() {
            return Err(FemError::InvalidValue {
                key: "stress error",
                reason: "a temperature field with a Hex8 formulation other than full integration is not covered".into(),
            });
        }
        let own = self.points.as_ref().filter(|_| mat_ortho::is_point_material(material));
        let nodal_dt: Option<Vec<f64>> = self.delta_t.as_ref().map(|d| nodes.iter().map(|&n| d[n]).collect());
        xis.iter()
            .map(|&xi| {
                let p = element.point(&coords, xi)?;
                let (context, dt) = match own {
                    Some(points) => points.context(e, material, p.x, &p.n)?,
                    None => (PointContext::default(), 0.0),
                };
                let mut eps = match opted {
                    Some(f) => {
                        let (_, d) = material.linear_stress(&[0.0; 6], &context, &[])?;
                        crate::hex8x::strain_at(f, &coords, &d, &ue, xi)?
                    }
                    None => element.strain_at(&coords, &ue, xi)?,
                };
                if let Some(nodal) = &nodal_dt {
                    let free = match own.and_then(MaterialPoints::reference) {
                        Some(reference) => mat_ortho::thermal_strain(material, &context, reference, dt)?,
                        None => thermal::thermal_strain(material, thermal::point_temperature_change(&p.n, nodal)),
                    };
                    for (a, b) in eps.iter_mut().zip(free) {
                        *a -= b;
                    }
                }
                let (sigma, d) = material.linear_stress(&eps, &context, &[])?;
                Ok((sigma, d, p.x, p.n, p.det_j))
            })
            .collect()
    }
}

/// The part of every element, by ascending first element, and their number (D1).
fn parts_of(model: &SolidModel, materials: &[usize]) -> (Vec<usize>, usize) {
    let all = model.materials();
    // the first table of equal values stands for the material
    let first: Vec<usize> = all
        .iter()
        .enumerate()
        .map(|(k, (_, m))| all.iter().position(|(_, o)| o == m).unwrap_or(k))
        .collect();
    let mesh = model.mesh();
    let mut at_node: Vec<Vec<usize>> = vec![Vec::new(); mesh.nodes().len()];
    for e in 0..mesh.n_elements() {
        for &n in mesh.element_nodes(e) {
            at_node[n].push(e);
        }
    }
    let mut part = vec![usize::MAX; mesh.n_elements()];
    let mut count = 0;
    for start in 0..part.len() {
        if part[start] != usize::MAX {
            continue;
        }
        part[start] = count;
        let mut open = vec![start];
        while let Some(e) = open.pop() {
            for &n in mesh.element_nodes(e) {
                for &o in &at_node[n] {
                    if part[o] == usize::MAX && first[materials[o]] == first[materials[e]] {
                        part[o] = count;
                        open.push(o);
                    }
                }
            }
        }
        count += 1;
    }
    (part, count)
}

/// The likely error of the stress of a displacement (one value per unknown of `model.dof_map()`). `keep`: a node whose
/// elements keep the difference as tensors ([`StressError::kept`]). Refuses a structural element kind, a wedge, a wrong length,
/// and a temperature field with a Hex8 formulation of its own.
pub fn stress_error(
    model: &SolidModel,
    displacement: &[f64],
    keep: Option<usize>,
    options: &PatchOptions,
) -> Result<StressError> {
    let mesh = model.mesh();
    for (block, b) in mesh.blocks().iter().enumerate() {
        if sampling_rule(b.kind()).is_none() {
            return Err(FemError::UnsupportedKind {
                block,
                kind: b.kind().name(),
                operation: "the error of the stress (ADR 1739)",
            });
        }
    }
    let field = IntegrationPointField::compute(model, displacement)?;
    let average = nodal_average_per_material(model, &field, field.stress())?;
    let von_mises_at: Vec<f64> = average
        .iter()
        .map(|of| of.iter().map(von_mises).reduce(f64::max).unwrap_or(f64::NAN))
        .collect();
    let largest = von_mises_at.iter().copied().fold(0.0, f64::max);

    let materials = model.material_indices()?;
    let temperature = thermal::temperature_field(model)?;
    let stresses = Stresses {
        model,
        materials: &materials,
        u: displacement,
        dofs: model.dof_map(),
        points: match mat_ortho::uses_point_materials(model) {
            true => Some(MaterialPoints::new(model)?),
            false => None,
        },
        delta_t: temperature.map(|(t, reference)| t.iter().map(|t| t - reference).collect()),
    };
    let located = |e: usize| {
        move |source: FemError| FemError::Element {
            element: e,
            source: Box::new(source),
        }
    };
    let samples: Vec<Samples> = parallel_map(mesh.n_elements(), options.threads, |e| {
        let rule = sampling_rule(mesh.element_kind(e)).expect("checked");
        let values = stresses.at(e, rule.points()).map_err(located(e))?;
        Ok(Samples {
            positions: values.iter().map(|v| v.2).collect(),
            stress: values.iter().map(|v| v.0).collect(),
        })
    })
    .into_iter()
    .collect::<Result<_>>()?;

    let (parts, n_parts) = parts_of(model, &materials);
    let faces = mesh.face_incidence();
    let mut recovered = Vec::with_capacity(n_parts);
    for k in 0..n_parts {
        recovered.push(recover_samples(model, &materials, &samples, &faces, &|e| parts[e] == k, options)?.0);
    }
    drop(samples);

    // per element: its largest difference, the two energies, and the differences at its nodes where they are kept
    type Judged = (Option<f64>, f64, f64, Vec<[f64; 6]>);
    let judged = parallel_map(mesh.n_elements(), options.threads, |e| -> Result<Judged> {
        let recovery = &recovered[parts[e]];
        if recovery.patches().is_empty() {
            return Ok((None, 0.0, 0.0, Vec::new()));
        }
        let kind = mesh.element_kind(e);
        let nodes = mesh.element_nodes(e);
        let own = extrapolate(kind, &field.stress()[field.points_of(e)]);
        let mut differences: Vec<[f64; 6]> = nodes
            .iter()
            .zip(&own)
            .map(|(&n, s)| {
                let r = recovery.nodal()[n].expect("a node of the part has a value");
                std::array::from_fn(|k| r[k] - s[k])
            })
            .collect();
        let worst = differences.iter().map(von_mises).fold(0.0, f64::max);
        if !keep.is_some_and(|k| nodes.contains(&k)) {
            differences.clear();
        }
        let rule = estimate_rule(kind).expect("checked");
        let (mut err, mut sol) = (0.0, 0.0);
        let values = stresses.at(e, rule.points()).map_err(located(e))?;
        for ((sigma, d, _, n, det), w) in values.iter().zip(rule.weights()) {
            let c = invert6(d).ok_or_else(|| {
                located(e)(FemError::InvalidValue {
                    key: "elasticity",
                    reason: "the elasticity matrix is singular".into(),
                })
            })?;
            let star = recovery.interpolate(nodes, n);
            let difference: [f64; 6] = std::array::from_fn(|k| star[k] - sigma[k]);
            err += w * det * quadratic_form(&c, &difference);
            sol += w * det * quadratic_form(&c, sigma);
        }
        Ok((Some(worst), err, sol, differences))
    });
    let mut nodal: Vec<Option<f64>> = vec![None; mesh.nodes().len()];
    let mut kept = Vec::new();
    let (mut error, mut solution) = (0.0, 0.0);
    for (e, j) in judged.into_iter().enumerate() {
        let (worst, err, sol, differences) = j?;
        error += err;
        solution += sol;
        if !differences.is_empty() {
            kept.push(differences);
        }
        let Some(worst) = worst else { continue };
        for &n in mesh.element_nodes(e) {
            nodal[n] = Some(nodal[n].map_or(worst, |v| v.max(worst)));
        }
    }
    let total = (solution + error).sqrt();
    Ok(StressError {
        nodal,
        von_mises: von_mises_at,
        largest,
        of_model: if total > 0.0 { error.sqrt() / total } else { 0.0 },
        parts,
        n_parts,
        kept,
    })
}

impl StressError {
    /// The likely error of the stress at every node (`None`: in a part without a solved patch, or a node of no element).
    pub fn nodal(&self) -> &[Option<f64>] {
        &self.nodal
    }
    /// The likely error at a node over the stress there, or over 1 % of the largest stress where that is more.
    pub fn relative(&self, node: usize) -> Option<f64> {
        self.nodal[node].map(|e| match self.von_mises[node].max(SMALL * self.largest) {
            s if s > 0.0 => e / s,
            _ => 0.0,
        })
    }
    /// The von Mises stress of the report at every node (`NaN` for a node of no element).
    pub fn von_mises(&self) -> &[f64] {
        &self.von_mises
    }
    /// The relative error of the model in the energy norm, over the parts that were judged.
    pub fn relative_error_of_model(&self) -> f64 {
        self.of_model
    }
    /// The number of parts.
    pub fn n_parts(&self) -> usize {
        self.n_parts
    }
    /// The number of nodes with a stress and without a likely error.
    pub fn not_judged(&self) -> usize {
        let both = self.nodal.iter().zip(&self.von_mises);
        both.filter(|(e, s)| e.is_none() && !s.is_nan()).count()
    }
    /// For each element at the node `keep`, the recovered stress less its own at each of its nodes.
    pub fn kept(&self) -> &[Vec<[f64; 6]>] {
        &self.kept
    }
    /// The node of the largest von Mises stress, the first of equal ones.
    pub fn largest_stress(&self) -> Option<usize> {
        let mut best: Option<usize> = None;
        for (n, s) in self.von_mises.iter().enumerate() {
            if !s.is_nan() && !best.is_some_and(|b| *s <= self.von_mises[b]) {
                best = Some(n);
            }
        }
        best
    }

    /// Judges the stress at `node` (D5); above the relative error `limit` the cells are too coarse.
    pub fn place(&self, model: &SolidModel, node: usize, limit: f64) -> Result<Place> {
        let mesh = model.mesh();
        let star: Vec<usize> = (0..mesh.n_elements())
            .filter(|&e| mesh.element_nodes(e).contains(&node))
            .collect();
        let faces = mesh.face_incidence();
        let mut findings: Vec<Finding> = inner_edge(mesh, &faces, &star)?.into_iter().collect();
        let mut on = faces.values().filter(|f| f.len() == 1);
        let first = star.first().map(|&e| self.parts[e]);
        let two = star.iter().any(|&e| Some(self.parts[e]) != first);
        if two && on.any(|f| mesh.face_nodes(f[0]).contains(&node)) && differ(model, &star)? {
            findings.push(Finding::MaterialEdge);
        }
        let s = self.von_mises[node];
        let (mut change, mut steep) = (0.0f64, false);
        for &e in &star {
            let kind = mesh.element_kind(e);
            let corners = &mesh.element_nodes(e)[..kind.corners()];
            let least = corners.iter().map(|&n| self.von_mises[n]).fold(s, f64::min);
            let fall = if s > 0.0 { (s - least) / s } else { 0.0 };
            change = change.max(fall);
            steep |= fall > change_allowed(kind);
        }
        let relative = self.relative(node);
        if steep || relative.is_some_and(|r| r > limit) {
            findings.push(Finding::Coarse);
        }
        Ok(Place {
            node,
            von_mises: s,
            likely_error: self.nodal[node],
            relative,
            change_within_cell: change,
            findings,
        })
    }
}

/// Whether the elements have different materials.
fn differ(model: &SolidModel, elements: &[usize]) -> Result<bool> {
    let of = model.material_indices()?;
    let all = model.materials();
    Ok(elements.windows(2).any(|w| all[of[w[0]]].1 != all[of[w[1]]].1))
}

/// The sharpest inner edge among the edges of the elements `star` that lie on the surface, from [`INNER_EDGE_TURN`] on.
fn inner_edge(mesh: &SolidMesh, faces: &BTreeMap<Vec<usize>, Vec<FaceRef>>, star: &[usize]) -> Result<Option<Finding>> {
    let mut edges = BTreeSet::new();
    for &e in star {
        let nodes = mesh.element_nodes(e);
        for &[a, b] in mesh.element_kind(e).edges() {
            edges.insert([nodes[a].min(nodes[b]), nodes[a].max(nodes[b])]);
        }
    }
    let near: BTreeSet<usize> = edges.iter().flatten().copied().collect();
    let mut at_edge: BTreeMap<[usize; 2], Vec<Side>> = BTreeMap::new();
    for (corners, of) in faces {
        if of.len() != 1 || corners.iter().filter(|n| near.contains(n)).count() < 2 {
            continue;
        }
        let f = of[0];
        let nodes = mesh.element_nodes(f.element);
        let kind = mesh.element_kind(f.element);
        let ring = &kind.faces()[f.face][..kind.corners_of_face(f.face)];
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            let key = [nodes[a].min(nodes[b]), nodes[a].max(nodes[b])];
            if edges.contains(&key) {
                at_edge
                    .entry(key)
                    .or_default()
                    .push(side(mesh, f.element, ring, [a, b])?);
            }
        }
    }
    let mut sharpest: Option<(f64, Vec3)> = None;
    for sides in at_edge.values() {
        let [one, other] = sides.as_slice() else { continue };
        // the second face rises out of the first: the material goes round the edge by more than half a turn
        if dot(other.inwards, one.normal) <= 0.0 {
            continue;
        }
        let turn = norm(cross(one.normal, other.normal))
            .atan2(dot(one.normal, other.normal))
            .to_degrees();
        if turn >= INNER_EDGE_TURN && !sharpest.is_some_and(|(t, _)| turn <= t) {
            sharpest = Some((turn, one.middle));
        }
    }
    Ok(sharpest.map(|(turn, position)| Finding::InnerEdge { turn, position }))
}

/// A face at the middle of one of its edges.
struct Side {
    /// The outward unit normal.
    normal: Vec3,
    /// A direction along the face, away from the edge.
    inwards: Vec3,
    /// The middle of the edge.
    middle: Vec3,
}

/// The face with the corners `ring` of element `e` at the middle of its edge `[a, b]`.
fn side(mesh: &SolidMesh, e: usize, ring: &[usize], [a, b]: [usize; 2]) -> Result<Side> {
    let kind = mesh.element_kind(e);
    let reference = kind.reference_nodes();
    let coords: Vec<Vec3> = mesh.element_nodes(e).iter().map(|&n| mesh.nodes()[n]).collect();
    let xi: Vec3 = std::array::from_fn(|k| 0.5 * (reference[a][k] + reference[b][k]));
    let p = element_for(kind).point(&coords, xi)?;
    let column = |j: usize| -> Vec3 { std::array::from_fn(|i| p.jacobian[i][j]) };
    let j = [column(0), column(1), column(2)];
    // the faces are counted counter-clockwise from outside, in the reference element too
    let flat = cross(
        sub(reference[ring[1]], reference[ring[0]]),
        sub(reference[ring[2]], reference[ring[0]]),
    );
    let of_columns = [cross(j[1], j[2]), cross(j[2], j[0]), cross(j[0], j[1])];
    let normal: Vec3 = std::array::from_fn(|i| (0..3).map(|k| of_columns[k][i] * flat[k]).sum());
    let length = norm(normal);
    let centre: Vec3 = std::array::from_fn(|k| ring.iter().map(|&n| reference[n][k]).sum::<f64>() / ring.len() as f64);
    let away = sub(centre, xi);
    Ok(Side {
        normal: normal.map(|v| v / length),
        inwards: std::array::from_fn(|i| (0..3).map(|k| j[k][i] * away[k]).sum()),
        middle: p.x,
    })
}
