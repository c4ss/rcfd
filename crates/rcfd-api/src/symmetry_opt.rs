//! The key `solver.symmetry_coupling` (F-1249, ADR 1573): symmetry planes and slip walls that act alike at any angle.

use crate::case::{Case, Diagnostic};
use crate::sim::{get_b, get_s};

const KEY: &str = "solver.symmetry_coupling";

pub(crate) fn implicit(case: &Case) -> bool {
    get_s(case, KEY) == "implicit"
}

/// ADR 1573 D3: the solvers and settings that do not have the coupling.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !implicit(case) {
        return Vec::new();
    }
    causes(case)
        .into_iter()
        .map(|what| Diagnostic {
            path: KEY.into(),
            line: None,
            message: format!("implicit is not available with {what} (ADR 1573)"),
        })
        .collect()
}

/// The first solver or setting of the case that does not have the coupling.
pub(crate) fn refused_by(case: &Case) -> Option<String> {
    causes(case).into_iter().next()
}

fn causes(case: &Case) -> Vec<String> {
    let algorithm = get_s(case, "solver.algorithm");
    let diagonal = get_s(case, "solver.component_diagonal");
    let transient = matches!(algorithm.as_str(), "piso" | "pimple");
    let causes = [
        (
            !transient,
            format!("solver.algorithm = \"{algorithm}\"; it is for piso and pimple"),
        ),
        (
            get_s(case, "solver.time_advance") == "fractional_step",
            "solver.time_advance = \"fractional_step\"".into(),
        ),
        (
            diagonal != "corrected",
            format!("solver.component_diagonal = \"{diagonal}\"; it needs corrected, the default"),
        ),
        (
            crate::vd::enabled(case),
            "the variable-density solver (fluid.density)".into(),
        ),
        (crate::vof::enabled(case), "the VOF solver (multiphase.enabled)".into()),
        (
            crate::sim::has_mesh_overset(case),
            "overset meshes ([mesh.overset])".into(),
        ),
        (
            crate::sim::has_mesh_adapt(case),
            "an adapted mesh ([mesh.adapt])".into(),
        ),
        (
            crate::cosim_case::present(case),
            "a co-simulation participant ([cosim])".into(),
        ),
        (crate::lumped::enabled(case), "lumped components ([components])".into()),
        (
            get_b(case, "solver.consistent_correctors.enabled"),
            "solver.consistent_correctors.enabled = true".into(),
        ),
        (
            get_b(case, "solver.rhie_chow.step_consistent"),
            "solver.rhie_chow.step_consistent = true".into(),
        ),
        (
            crate::turb::implicit_partner(case),
            "solver.periodic_partner = \"implicit\"".into(),
        ),
    ];
    causes.into_iter().filter(|(on, _)| *on).map(|(_, what)| what).collect()
}
