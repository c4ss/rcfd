//! `solver.central_implicit` (F-1380, ADR 1471): the central part of the momentum convection in the matrix.

use crate::case::{Case, Diagnostic};
use crate::sim::{get_b, get_s};

pub(crate) const KEY: &str = "solver.central_implicit";

/// ADR 1471 D2: the key where nothing reads it.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !get_b(case, KEY) {
        return Vec::new();
    }
    let (algorithm, convection) = (get_s(case, "solver.algorithm"), get_s(case, "solver.convection"));
    let refused = if !matches!(algorithm.as_str(), "piso" | "pimple") {
        format!("needs solver.algorithm = \"piso\" or \"pimple\", not \"{algorithm}\"")
    } else if !matches!(convection.as_str(), "central" | "blended") {
        format!("needs solver.convection = \"central\" or \"blended\", not \"{convection}\"")
    } else if crate::vd::enabled(case) {
        "is not available with variable density (fluid.density)".into()
    } else if crate::vof::enabled(case) {
        "is not available with VOF (multiphase.enabled)".into()
    } else if case.tree.get("mesh").is_ok_and(|m| m.get("overset").is_some()) {
        "is not available with mesh.overset, whose momentum equation does not read it".into()
    } else {
        return Vec::new();
    };
    vec![Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!("{refused} (ADR 1471)"),
    }]
}
