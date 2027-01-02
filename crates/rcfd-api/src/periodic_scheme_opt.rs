//! `solver.periodic_scheme` (F-1411, ADR 1544): the convection scheme and the gradient correction of an internal face on the
//! periodic faces of a mesh at rest; for `simple` and `simplec` F-1784, ADR 1840.

use crate::case::{Case, Diagnostic};
use crate::sim::{get_b, get_i, get_s};
use rcfd_fv::pimple::PimpleSettings;
use rcfd_fv::simple::SimpleSolver;
use rcfd_fv::FvGeometry;

pub(crate) const KEY: &str = "solver.periodic_scheme";

/// Whether the case sets the key; also what the k-omega SST model (`TurbState::new`), the temperature and every scalar and species
/// read (F-1433, ADR 1562).
pub(crate) fn internal(case: &Case) -> bool {
    get_s(case, KEY) == "internal"
}

fn refused(why: &str) -> Vec<Diagnostic> {
    vec![Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!("internal {why} (ADR 1544)"),
    }]
}

/// ADR 1544 D1: the two settings; D3: a mesh without a periodic pair does not read them.
pub(crate) fn apply(case: &Case, geom: &FvGeometry, s: &mut PimpleSettings) -> Result<(), Vec<Diagnostic>> {
    if internal(case) {
        if geom.periodic_partner.iter().all(Option::is_none) {
            return Err(refused("needs a periodic pair, and the mesh has none"));
        }
        s.coupled_non_orth = true;
        s.coupled_convection = true;
    }
    Ok(())
}

/// ADR 1840: the same in the steady solver.
pub(crate) fn apply_steady(case: &Case, geom: &FvGeometry, s: &mut SimpleSolver) -> Result<(), Vec<Diagnostic>> {
    if internal(case) && geom.periodic_partner.iter().all(Option::is_none) {
        return Err(refused("needs a periodic pair, and the mesh has none"));
    }
    s.coupled_scheme = internal(case);
    Ok(())
}

/// ADR 1544 D2: the key where nothing reads it, or where the library refuses it.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !internal(case) {
        return Vec::new();
    }
    let on = |path: &str| get_b(case, path);
    let algorithm = get_s(case, "solver.algorithm");
    let without_gradient = matches!(
        get_s(case, "solver.convection").as_str(),
        "upwind" | "central" | "blended"
    );
    [
        (
            !matches!(algorithm.as_str(), "piso" | "pimple" | "simple" | "simplec"),
            "needs solver.algorithm = \"piso\", \"pimple\", \"simple\" or \"simplec\"",
        ),
        (
            get_s(case, "solver.pressure_interpolation") == "body_force_weighted",
            "is not available with solver.pressure_interpolation = \"body_force_weighted\"",
        ),
        (
            get_s(case, "solver.periodic_gradient") == "partner_cell",
            "contains what solver.periodic_gradient = \"partner_cell\" does; leave that key out",
        ),
        (
            crate::vd::enabled(case),
            "is not available with variable density (fluid.density)",
        ),
        (
            crate::vof::enabled(case),
            "is not available with VOF (multiphase.enabled)",
        ),
        (
            get_s(case, "solver.time_advance") == "fractional_step",
            "is not available with solver.time_advance = \"fractional_step\"",
        ),
        (
            crate::cht::frozen(case),
            "is not available with solver.frozen_flow = true, which solves no flow",
        ),
        (
            crate::sim::has_mesh_sliding(case),
            "is for a mesh at rest; with mesh.sliding use mesh.sliding.sector_as_annulus, which gives the periodic faces of a sliding sector the same",
        ),
        (
            crate::dynmesh::enabled(case),
            "is for a mesh at rest and not available with dynamic_mesh",
        ),
        (
            case.tree.get("mesh").is_ok_and(|m| m.get("overset").is_some()),
            "is not available with mesh.overset, which takes no periodic patches",
        ),
        (
            on("solver.gradient_equations.momentum") || on("solver.gradient_equations.pressure"),
            "is not available with solver.gradient_equations.momentum or pressure",
        ),
        (
            without_gradient && get_i(case, "solver.non_orthogonal_correctors") == 0,
            "changes nothing with solver.convection = \"upwind\", \"central\" or \"blended\" and solver.non_orthogonal_correctors = 0: use a scheme with a gradient, such as \"linear_upwind\", or non-orthogonal correctors",
        ),
    ]
    .into_iter()
    .find(|x| x.0)
    .map_or_else(Vec::new, |x| refused(x.1))
}
