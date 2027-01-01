//! `solver.transport_mass_error` (F-1803, ADR 1859): whether the mass error of the flow acts as a source of what it carries.

use crate::case::{Case, Diagnostic};
use crate::sim::{get_b, get_s};

pub(crate) const KEY: &str = "solver.transport_mass_error";

/// Whether the case asks for the form without it.
pub(crate) fn removed(case: &Case) -> bool {
    get_s(case, KEY) == "removed"
}

/// ADR 1859 D6.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !removed(case) {
        return Vec::new();
    }
    let what = if crate::vd::enabled(case) {
        "is not available with variable density (fluid.density)"
    } else if crate::vof::enabled(case) {
        "is not available with VOF (multiphase.enabled)"
    } else if get_s(case, "solver.algorithm") == "compressible" {
        "is not available with solver.algorithm = \"compressible\""
    } else if get_b(case, "phase_change.enabled") {
        "is not available with phase_change.enabled = true"
    } else if !get_b(case, "energy.enabled") && !crate::scalars::enabled(case) {
        "needs a temperature (energy.enabled), a scalar or a species"
    } else {
        return Vec::new();
    };
    vec![Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!("removed {what} (ADR 1859)"),
    }]
}
