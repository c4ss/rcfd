//! The set-up hint SV335 (F-1804, ADR 1860): a wedge of one cell between two symmetry planes that meet at a small angle can run away
//! in `simple` and `simplec`, because the pressure acts on all velocity components through the mean of their diagonals.

use crate::case::Case;
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::{get_b, get_s};
use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::mesh::{Mesh, PatchKind};
use serde_json::json;
use std::collections::HashMap;

/// The angles in rad between the two planes for which the hint is given: 0.35 is the largest that ran away, 0.5 settled; below the
/// lower one the planes count as parallel.
const ANGLES: std::ops::RangeInclusive<f64> = 0.01..=0.350001;

/// The smallest angle within [`ANGLES`] between two symmetry faces of one cell.
fn thin_wedge(case: &Case, mesh: &Mesh) -> Option<f64> {
    let mut normals: HashMap<usize, Vec<Vec3>> = HashMap::new();
    for p in mesh.patches() {
        if matches!(p.kind, PatchKind::Empty | PatchKind::Cyclic)
            || get_s(case, &format!("boundaries.{}.velocity", p.name)) != "symmetry"
        {
            continue;
        }
        for f in p.faces() {
            let s = mesh.face_area_vectors()[f];
            let n = vec3::scale(s, 1.0 / vec3::norm(s));
            normals.entry(mesh.owner()[f]).or_default().push(n);
        }
    }
    let mut smallest: Option<f64> = None;
    for faces in normals.values() {
        for (i, a) in faces.iter().enumerate() {
            for b in &faces[i + 1..] {
                // outward normals: opposite between parallel planes
                let angle = vec3::norm(vec3::cross(*a, *b)).atan2(-vec3::dot(*a, *b));
                if ANGLES.contains(&angle) {
                    smallest = Some(smallest.map_or(angle, |s| s.min(angle)));
                }
            }
        }
    }
    smallest
}

pub(crate) fn rule(case: &Case, mesh: &Mesh) -> Option<RuleDiagnostic> {
    use crate::component_opt::{per_component, refused_by, KEY};
    if !matches!(get_s(case, "solver.algorithm").as_str(), "simple" | "simplec")
        || get_b(case, "solver.frozen_flow")
        || per_component(case)
        || !refused_by(case).is_empty()
    {
        return None;
    }
    let angle = thin_wedge(case, mesh)?;
    Some(RuleDiagnostic {
        id: "SV335".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: KEY.into(),
        message: format!(
            "the mesh has a wedge of one cell between two symmetry planes that meet at {angle:.3} rad ({:.1} degrees). With {KEY} = \
             \"{}\" such a run can diverge within a few iterations: a pipe did at 0.05 to 0.35 rad (ADR 1860). {KEY} = \
             \"per_component\" cured all of them",
            angle.to_degrees(),
            get_s(case, KEY)
        ),
        fix: Some(json!({"path": KEY, "value": "per_component"})),
    })
}
