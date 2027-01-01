//! `turbulence.omega_face_value` (F-1760, ADR 1816): what the value of omega that the flow carries through a face is taken from.

use crate::case::{Case, Diagnostic};
use crate::sim::get_s;

pub(crate) const KEY: &str = "turbulence.omega_face_value";

/// Whether the case asks for omega times the distance to the wall.
pub(crate) fn times_distance(case: &Case) -> bool {
    get_s(case, KEY) == "omega_times_distance"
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
        crate::face_velocity_opt::refusal(case)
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
