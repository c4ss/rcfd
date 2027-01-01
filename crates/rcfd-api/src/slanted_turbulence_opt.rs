//! `turbulence.slanted_diffusion` (F-1746, ADR 1802): the part of the diffusion of `k`, `omega`, `epsilon` and `nuTilda` that belongs
//! to slanted cells, with every convection scheme.

use crate::case::{Case, Diagnostic};
use crate::sim::get_s;

pub(crate) const KEY: &str = "turbulence.slanted_diffusion";

/// The models whose equations take the key.
const MODELS: [&str; 4] = ["k_epsilon", "k_omega_sst", "k_omega_wilcox", "spalart_allmaras"];

/// Whether the case asks for the part with every scheme.
pub(crate) fn always(case: &Case) -> bool {
    get_s(case, KEY) == "always"
}

/// Why the case cannot take the key, if it cannot: it was not tried there (ADR 1802 D5).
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

/// The located error of a case that can not take the key (ADR 1802 D5).
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !always(case) {
        return Vec::new();
    }
    let model = get_s(case, "turbulence.model");
    let what = if MODELS.contains(&model.as_str()) {
        refusal(case)
    } else {
        Some(format!("turbulence.model = \"{model}\""))
    };
    let diagnostic = |what| {
        Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!(
            "always is not available with {what}: it was tried with the steady solver of constant density alone (solver.algorithm = \
             \"simple\" or \"simplec\") and the models k_epsilon, k_omega_sst, k_omega_wilcox and spalart_allmaras (ADR 1802). Leave \
             the key out"
        ),
    }
    };
    what.map(diagnostic).into_iter().collect()
}
