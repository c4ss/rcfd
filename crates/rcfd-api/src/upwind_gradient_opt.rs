//! `solver.linear_upwind_gradient` (F-1570, ADR 1670 amendment 3): the cells that the gradient of `linear_upwind` is fitted to.

use crate::case::{Case, Diagnostic};
use crate::sim::get_s;
use rcfd_fv::FvGeometry;
use std::sync::Arc;

pub(crate) const KEY: &str = "solver.linear_upwind_gradient";

/// Whether the case asks for the fit over the point neighbours.
pub(crate) fn on(case: &Case) -> bool {
    get_s(case, KEY) == "point_neighbours"
}

/// The geometry the solvers of the case get.
pub(crate) fn geometry(case: &Case, geom: Arc<FvGeometry>) -> Arc<FvGeometry> {
    if on(case) && geom.point_fit.is_none() {
        Arc::new(FvGeometry::clone(&geom).with_point_fit())
    } else {
        geom
    }
}

/// The key where nothing reads it, or where it is not served.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !on(case) {
        return Vec::new();
    }
    let algorithm = get_s(case, "solver.algorithm");
    let mesh_has = |k: &str| case.tree.get("mesh").is_ok_and(|m| m.get(k).is_some());
    let linear_upwind = |k: &str| get_s(case, k) == "linear_upwind";
    let refused = if !matches!(algorithm.as_str(), "simple" | "simplec") {
        format!("needs solver.algorithm = \"simple\" or \"simplec\", not \"{algorithm}\"")
    } else if crate::vd::enabled(case) {
        "is not available with variable density (fluid.density)".into()
    } else if crate::vof::enabled(case) {
        "is not available with VOF (multiphase.enabled)".into()
    } else if mesh_has("overset") {
        "is not available with mesh.overset".into()
    } else if !crate::cht::solid_names(case).is_empty() {
        "is not available with solids: the fit would reach across the surface of a solid".into()
    } else if !linear_upwind("solver.convection") && !linear_upwind("turbulence.convection") {
        "changes nothing without solver.convection or turbulence.convection = \"linear_upwind\"".into()
    } else {
        return Vec::new();
    };
    vec![Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!("point_neighbours {refused} (ADR 1670)"),
    }]
}
