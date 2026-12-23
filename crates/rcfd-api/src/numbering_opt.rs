//! The key `solver.independent_of_numbering` (F-1309, ADR 1409): `Simulation::set_independent_of_numbering` from a case file.

use crate::case::{Case, Diagnostic};
use crate::sim::{get_b, get_s};

pub(crate) const KEY: &str = "solver.independent_of_numbering";

pub(crate) fn on(case: &Case) -> bool {
    get_b(case, KEY)
}

/// ADR 1409 D3: the solvers that do not have the switch.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !on(case) {
        return Vec::new();
    }
    let what = if crate::sim::has_mesh_overset(case) {
        "overset meshes ([mesh.overset])"
    } else if get_s(case, "solver.algorithm") == "coupled" {
        "the coupled solver (solver.algorithm = \"coupled\")"
    } else if crate::vof::enabled(case) {
        "the VOF solver (multiphase.enabled)"
    } else if crate::vd::enabled(case) {
        "the variable-density solver (fluid.density)"
    } else if crate::cosim_case::present(case) {
        "a co-simulation participant ([cosim]), whose mesh is smoothed outside the run"
    } else {
        return Vec::new();
    };
    vec![Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!("a run that does not depend on the mesh numbering is not available with {what} (ADR 1409)"),
    }]
}
