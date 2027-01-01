//! The diffusion of the energy equation on slanted cells (F-1745, ADR 1801): the key, and the set-up rule SV326 for runs that leave
//! it out at walls of given temperature.

use crate::case::Case;
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::{get_s, solver_conv_scheme};
use rcfd_core::vec3;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};

/// The key.
pub const KEY: &str = "energy.slanted_diffusion";
/// Mean angle \[degrees\] from which on the rule warns: there the heat was off by 1 percent (ADR 1801).
pub const LEVEL: f64 = 6.0;

/// Whether the energy equation has the part with every convection scheme.
pub(crate) fn always(case: &Case) -> bool {
    get_s(case, KEY) == "always"
}

/// The rule SV326 for a run that solves the energy equation for the temperature `t` with the scheme of `solver.convection`.
pub(crate) fn rule(case: &Case, geom: &FvGeometry, u: &VectorField, t: &ScalarField) -> Option<RuleDiagnostic> {
    if always(case) || solver_conv_scheme(case).needs_gradient() {
        return None;
    }
    let (angle, patch) = steepest_wall(geom, u, t).filter(|(angle, _)| *angle >= LEVEL)?;
    let scheme = get_s(case, "solver.convection");
    Some(RuleDiagnostic {
        id: "SV326".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: KEY.into(),
        message: format!(
            "the cells at the wall '{patch}', whose temperature is given, are slanted: {angle:.0} degrees in the mean between the \
             normal of a face and the line between its two cell centres (notice level {LEVEL}). With solver.convection = \"{scheme}\" the \
             energy equation leaves out the part of the conduction that follows from that. The heat through the wall is then wrong however \
             fine the mesh is; in every case measured it was too high, by 5 to 18 percent on tetrahedra and by 1 percent at the notice \
             level. Cells that all lean the same way give no such error. Set solver.convection = \"linear_upwind\", which has the part, or \
             keep the scheme and set {KEY} = \"always\" (ADR 1801)"
        ),
        fix: Some(serde_json::json!({"path": KEY, "value": "always"})),
    })
}

/// The wall of given temperature whose cells have the largest mean angle over their inner faces, weighted with the area.
fn steepest_wall<'a>(geom: &'a FvGeometry, u: &VectorField, t: &ScalarField) -> Option<(f64, &'a str)> {
    let mesh = &geom.mesh;
    let (own, nei, sf) = (mesh.owner(), mesh.neighbour(), mesh.face_area_vectors());
    let (ub, tb) = (u.boundary_values(geom), t.boundary_coeffs(geom));
    // a given value has no share of the cell's
    let held = |f: usize| {
        let i = f - geom.n_internal;
        let through = vec3::dot(ub[i], sf[f]).abs();
        !geom.empty[f] && tb[i].a == 0.0 && through <= 1e-9 * vec3::norm(ub[i]) * vec3::norm(sf[f])
    };
    let mut worst: Option<(f64, &str)> = None;
    for (n, patch) in mesh.patches().iter().enumerate() {
        if patch.faces().is_empty() || u.bc(n).type_name() == "zero_gradient" || !patch.faces().all(held) {
            continue;
        }
        let mut at = vec![false; geom.n_cells()];
        patch.faces().for_each(|f| at[own[f]] = true);
        let (mut sum, mut area) = (0.0, 0.0);
        for f in (0..geom.n_internal).filter(|&f| at[own[f]] || at[nei[f]]) {
            let (s, d) = (sf[f], geom.delta[f]);
            let size = vec3::norm(s);
            sum += size * vec3::norm(vec3::cross(s, d)).atan2(vec3::dot(s, d)).to_degrees();
            area += size;
        }
        if area > 0.0 && worst.is_none_or(|(w, _)| sum / area > w) {
            worst = Some((sum / area, &patch.name));
        }
    }
    worst
}
