//! `solver.periodic_ddt_correction` (F-1397, ADR 1505): the transient Rhie-Chow term of the internal faces on periodic faces too.

use crate::case::{Case, Diagnostic};
use crate::sim::{get_b, get_s};
use rcfd_fv::pimple::PimpleSettings;

pub(crate) const KEY: &str = "solver.periodic_ddt_correction";

/// ADR 1505 D1: the term, and the two settings without which it is not that of an internal face: the pair mean of the
/// coefficient of a body force, and the partner's velocity at the time level of the extrapolated fields of bdf2.
pub(crate) fn apply(case: &Case, s: &mut PimpleSettings) {
    if get_b(case, KEY) {
        s.coupled_ddt_correction = true;
        s.coupled_body_pair_mean = true;
        s.periodic_partner_extrapolated = true;
    }
}

/// ADR 1505 D2: the key where nothing reads it.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !get_b(case, KEY) {
        return Vec::new();
    }
    let algorithm = get_s(case, "solver.algorithm");
    let refused = if !matches!(algorithm.as_str(), "piso" | "pimple") {
        format!("needs solver.algorithm = \"piso\" or \"pimple\", not \"{algorithm}\"")
    } else if crate::vd::enabled(case) {
        "is not available with variable density (fluid.density)".into()
    } else if crate::vof::enabled(case) {
        "is not available with VOF (multiphase.enabled)".into()
    } else if get_s(case, "solver.time_advance") == "fractional_step" {
        "is not available with solver.time_advance = \"fractional_step\"".into()
    } else if !get_b(case, "solver.ddt_correction") {
        "needs solver.ddt_correction = true, the term it extends to the periodic faces".into()
    } else if crate::sim::has_mesh_sliding(case) {
        "is not available with mesh.sliding, whose steps do not read it; mesh.sliding.sector_as_annulus gives the side seams of a sliding sector their old difference".into()
    } else if crate::dynmesh::enabled(case) {
        "is not available with dynamic_mesh, whose steps do not read it: the seam stays as it is without the key".into()
    } else if case.tree.get("mesh").is_ok_and(|m| m.get("overset").is_some()) {
        "is not available with mesh.overset, which takes no periodic patches".into()
    } else {
        return Vec::new();
    };
    vec![Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!("{refused} (ADR 1505)"),
    }]
}
