//! The value `per_component` of `solver.component_diagonal` (F-1234, ADR 1506).

use crate::case::{Case, Diagnostic};
use crate::sim::{get_b, get_s, get_v};

const KEY: &str = "solver.component_diagonal";

pub(crate) fn per_component(case: &Case) -> bool {
    get_s(case, KEY) == "per_component"
}

/// ADR 1506: the solvers and settings that do not have the coupling.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !per_component(case) {
        return Vec::new();
    }
    let algorithm = get_s(case, "solver.algorithm");
    let causes = [
        (
            algorithm == "coupled",
            "the coupled solver (solver.algorithm = \"coupled\")",
        ),
        (
            algorithm == "compressible",
            "the density-based solver (solver.algorithm = \"compressible\")",
        ),
        (
            get_s(case, "solver.time_advance") == "fractional_step",
            "solver.time_advance = \"fractional_step\", which has no pressure correctors",
        ),
        (
            crate::vof::enabled(case),
            "the VOF solver (multiphase.enabled), which has multiphase.component_diagonal",
        ),
        (crate::sim::has_mesh_overset(case), "overset meshes ([mesh.overset])"),
        (crate::sim::has_mesh_adapt(case), "an adapted mesh ([mesh.adapt])"),
        (
            crate::cosim_case::present(case),
            "a co-simulation participant ([cosim])",
        ),
        (crate::lumped::enabled(case), "lumped components ([components])"),
        (
            get_b(case, "solver.consistent_correctors.enabled"),
            "solver.consistent_correctors.enabled = true",
        ),
        (
            get_b(case, "solver.rhie_chow.step_consistent"),
            "solver.rhie_chow.step_consistent = true",
        ),
        (
            crate::vd::enabled(case) && get_v(case, "physics.gravity", [0.0; 3]) != [0.0; 3],
            "gravity in the variable-density solver (physics.gravity, ADR 1479)",
        ),
        (
            crate::vd::enabled(case) && get_v(case, "physics.body_force", [0.0; 3]) != [0.0; 3],
            "a body force in the variable-density solver (physics.body_force, ADR 1887)",
        ),
    ];
    causes
        .iter()
        .filter(|(on, _)| *on)
        .map(|(_, what)| Diagnostic {
            path: KEY.into(),
            line: None,
            message: format!("per_component is not available with {what} (ADR 1506)"),
        })
        .collect()
}
