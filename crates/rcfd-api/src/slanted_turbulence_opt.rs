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

/// The located error of a case that can not take the key (ADR 1802 D5).
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !always(case) {
        return Vec::new();
    }
    let model = get_s(case, "turbulence.model");
    let what = if MODELS.contains(&model.as_str()) {
        crate::face_velocity_opt::refusal(case)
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
