//! `solver.linear_upwind_gradient` (F-1570, ADR 1670 amendment 3): the cells that the gradient of `linear_upwind` is fitted to.

use crate::case::{Case, Diagnostic};
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::get_s;
use rcfd_fv::FvGeometry;
use rcfd_mesh::Mesh;
use serde_json::json;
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

/// Why the case cannot take the key, if it cannot: nothing reads it, or it is not served (ADR 1670 amendment 4).
fn refusal(case: &Case) -> Option<String> {
    let algorithm = get_s(case, "solver.algorithm");
    let linear_upwind = |k: &str| get_s(case, k) == "linear_upwind";
    let why = if algorithm == "compressible" {
        "is not available with solver.algorithm = \"compressible\""
    } else if crate::vof::enabled(case) {
        "is not available with VOF (multiphase.enabled)"
    } else if crate::sim::has_mesh_overset(case) {
        "is not available with mesh.overset"
    } else if !crate::cht::solid_names(case).is_empty() {
        "is not available with solids: the fit would reach across the surface of a solid"
    } else if crate::periodic_scheme_opt::internal(case) {
        "is not available with solver.periodic_scheme = \"internal\""
    } else if crate::sim::sector_as_annulus(case) {
        "is not available with mesh.sliding.sector_as_annulus"
    } else if crate::vd::enabled(case) && linear_upwind("fluid.density_scheme") {
        // ADR 1886: the density at the faces takes it whatever the other schemes are
        return None;
    } else if !linear_upwind("solver.convection") && !linear_upwind("turbulence.convection") {
        "changes nothing without solver.convection or turbulence.convection = \"linear_upwind\""
    } else {
        return None;
    };
    Some(why.into())
}

pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    let refused = refusal(case).filter(|_| on(case));
    let diagnostic = |why| Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!("point_neighbours {why} (ADR 1670)"),
    };
    refused.map(diagnostic).into_iter().collect()
}

/// Share of tetrahedra among the cells from which SV320 warns.
const SHARE: f64 = 0.5;

/// The set-up rule SV320 (ADR 1670 amendment 4): `linear_upwind` with the gradient of four neighbours on a mesh mostly of
/// tetrahedra. It counts faces and forms no fit.
pub(crate) fn rule(case: &Case, mesh: &Mesh) -> Option<RuleDiagnostic> {
    if on(case) || get_s(case, "solver.convection") != "linear_upwind" || refusal(case).is_some() {
        return None;
    }
    let n = mesh.n_cells();
    let tetrahedra = (0..n).filter(|&c| mesh.cell_faces(c).len() == 4).count();
    let share = tetrahedra as f64 / n as f64;
    (share >= SHARE).then(|| RuleDiagnostic {
        id: "SV320".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: KEY.into(),
        message: format!(
            "{:.0} % of the cells are tetrahedra, and solver.convection = \"linear_upwind\" fits its gradient to the cells across \
             the faces, only four there: the run can run away, or with solver.linear_upwind_limiter = \"barth_jespersen\" stand at \
             residuals near 1e-3 (ADR 1670). Set {KEY} = \"point_neighbours\", which takes \
             this cause away. It does not promise that the run settles: other causes can hold the residuals up, so watch them and \
             the results you need. With solver.linear_upwind_limiter = \"barth_jespersen\" the residuals can still stop near 1e-4; \
             \"none\" lets them fall further, but the speed can overshoot at corners, so check its largest value",
            100.0 * share
        ),
        fix: Some(json!({"path": KEY, "value": "point_neighbours"})),
    })
}
