//! `solver.face_velocity` (F-1747, ADR 1803): the point of a face whose velocity gives the mass flux.

use crate::case::{Case, Diagnostic};
use crate::sim::get_s;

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
