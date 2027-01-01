//! `turbulence.omega_face_value` (F-1760, ADR 1816): what the value of omega that the flow carries through a face is taken from.

use crate::case::{Case, Diagnostic};
use crate::sim::get_s;

pub(crate) const KEY: &str = "turbulence.omega_face_value";

/// Whether the case asks for omega times the distance to the wall.
pub(crate) fn times_distance(case: &Case) -> bool {
    get_s(case, KEY) == "omega_times_distance"
}

/// Why the case cannot take the key, if it cannot: it was not tried there (ADR 1816 D5).
fn refusal(case: &Case) -> Option<String> {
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
        "solver.frozen_flow".into()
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

/// The located error of a case that can not take the key (ADR 1816 D5).
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !times_distance(case) {
        return Vec::new();
    }
    let model = get_s(case, "turbulence.model");
    let what = if model != "k_omega_sst" {
        Some(format!("turbulence.model = \"{model}\""))
    } else if crate::periodic_scheme_opt::internal(case) {
        Some("solver.periodic_scheme = \"internal\"".into())
    } else {
        refusal(case)
    };
    let diagnostic = |what| {
        Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!(
            "omega_times_distance is not available with {what}: it was tried with the steady solver of constant density alone \
             (solver.algorithm = \"simple\" or \"simplec\") and the model k_omega_sst (ADR 1816). Leave the key out"
        ),
    }
    };
    what.map(diagnostic).into_iter().collect()
}
