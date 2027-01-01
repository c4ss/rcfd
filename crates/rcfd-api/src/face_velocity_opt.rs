//! `solver.face_velocity` (F-1747, ADR 1803): the point of a face whose velocity gives the mass flux.

use crate::case::{Case, Diagnostic};
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::get_s;
use rcfd_mesh::mesh::Mesh;

pub(crate) const KEY: &str = "solver.face_velocity";

/// Whether the case asks for the velocity at the centre of the face.
pub(crate) fn on(case: &Case) -> bool {
    get_s(case, KEY) == "face_centre"
}

/// Why the case cannot take the key, if it cannot: it was not tried there (ADR 1803 K2).
pub(crate) fn refusal(case: &Case) -> Option<String> {
    let algorithm = get_s(case, "solver.algorithm");
    let any = |table: &str, kinds: &[&str]| {
        let names = case.tree.names(table).unwrap_or_default();
        names
            .iter()
            .any(|n| kinds.contains(&get_s(case, &format!("{table}.{n}.type")).as_str()))
    };
    let what = if crate::vd::enabled(case) {
        "variable density (fluid.density)".into()
    } else if crate::vof::enabled(case) {
        "VOF (multiphase.enabled)".into()
    } else if !matches!(algorithm.as_str(), "simple" | "simplec") {
        format!("solver.algorithm = \"{algorithm}\"")
    } else if crate::sim::get_b(case, "solver.frozen_flow") {
        "solver.frozen_flow, which computes no mass flux".into()
    } else if crate::sim::has_mesh_overset(case) {
        "mesh.overset".into()
    } else if crate::sim::has_mesh_adapt(case) {
        "mesh.adapt".into()
    } else if crate::sim::has_mesh_sliding(case) {
        "mesh.sliding".into()
    } else if !crate::cht::solid_names(case).is_empty() {
        "solids".into()
    } else if any("sources", &["mrf"]) {
        "a source of type \"mrf\"".into()
    } else if any("components", &["fan", "porous_jump"]) {
        "a component of type \"fan\" or \"porous_jump\"".into()
    } else {
        return None;
    };
    Some(what)
}

pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    let refused = refusal(case).filter(|_| on(case));
    let diagnostic = |what| Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!(
            "face_centre is not available with {what}: it was tried with the steady solver of constant density alone \
             (solver.algorithm = \"simple\" or \"simplec\"; ADR 1803). Leave the key out"
        ),
    };
    refused.map(diagnostic).into_iter().collect()
}

/// The set-up rule SV329 (ADR 1803 K7): at `faces` of the `all` inner faces the way to the centre is bounded, `lever` is the largest.
pub(crate) fn rule(faces: usize, all: usize, lever: f64) -> RuleDiagnostic {
    RuleDiagnostic {
        id: "SV329".into(),
        severity: Severity::Info,
        category: "solver".into(),
        path: KEY.into(),
        message: format!(
            "at {faces} of {all} inner faces the line between the two cell centres passes the centre of the face by more than the \
             distance from a cell centre to a face of the cell, by up to {lever:.1} times as much. This comes from thin layers that turn a \
             corner. There face_centre goes that distance only (ADR 1803). If the largest speed looks wrong near such a corner, \
             compare with a run without the key"
        ),
        fix: None,
    }
}

/// Share of tetrahedra among the cells at walls, by area, from which SV328 warns.
const SHARE: f64 = 0.5;

/// The set-up rule SV328 (ADR 1803, amendment 5): `face_centre` with a wall function on tetrahedra that stand at the walls.
pub(crate) fn turbulent_rule(case: &Case, mesh: &Mesh) -> Option<RuleDiagnostic> {
    let model = get_s(case, "turbulence.model");
    let modelled = matches!(model.as_str(), "k_epsilon" | "k_omega_sst" | "k_omega_wilcox");
    if !on(case) || !modelled || refusal(case).is_some() {
        return None;
    }
    let (mut tetrahedra, mut all) = (0.0, 0.0);
    for patch in mesh.patches().iter().filter(|p| crate::rules::is_wall_patch(case, p)) {
        for f in patch.faces() {
            let area = rcfd_core::vec3::norm(mesh.face_area_vectors()[f]);
            all += area;
            if mesh.cell_faces(mesh.owner()[f]).len() == 4 {
                tetrahedra += area;
            }
        }
    }
    (all > 0.0 && tetrahedra >= SHARE * all).then(|| RuleDiagnostic {
        id: "SV328".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: KEY.into(),
        message: format!(
            "{:.0} % of the wall area has tetrahedra on it, and {model} runs. If its wall function works there, face_centre can make \
             the result worse: in a channel with a free mesh of tetrahedra the mean speed was 10 % too high without the key and 17 % \
             with it, so the pressure loss too low (ADR 1803). Another error on such meshes, not cured yet, partly cancels the one \
             that the key takes away. Use layers of prisms on the walls, or leave the key out",
            100.0 * tetrahedra / all
        ),
        fix: Some(serde_json::json!({"path": KEY, "value": "centre_line"})),
    })
}
