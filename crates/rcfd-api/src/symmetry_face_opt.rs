//! `solver.symmetry_face_value` (F-1762, ADR 1818): the point of a face on a symmetry plane whose value the solver takes.

use crate::case::{Case, Diagnostic};
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::get_s;
use rcfd_fv::{FvGeometry, VectorField};

pub(crate) const KEY: &str = "solver.symmetry_face_value";

/// Whether the case asks for the value at the centre of the face.
pub(crate) fn on(case: &Case) -> bool {
    get_s(case, KEY) == "face_centre"
}

/// The symmetry planes of `u`.
pub(crate) fn planes(geom: &FvGeometry, u: &VectorField) -> Vec<String> {
    let patches = geom.mesh.patches().iter().enumerate();
    let planes = patches.filter(|(i, _)| u.bc(*i).type_name() == "symmetry");
    planes.map(|(_, p)| p.name.clone()).collect()
}

/// Why the case cannot take the key, if it cannot: it was not tried there (ADR 1818 D5).
fn refusal(case: &Case) -> Option<String> {
    let algorithm = get_s(case, "solver.algorithm");
    let model = get_s(case, "turbulence.model");
    let what = if crate::vd::enabled(case) {
        "variable density (fluid.density)".into()
    } else if crate::vof::enabled(case) {
        "VOF (multiphase.enabled)".into()
    } else if !matches!(algorithm.as_str(), "simple" | "simplec") {
        format!("solver.algorithm = \"{algorithm}\"")
    } else if crate::sim::has_mesh_overset(case) {
        "mesh.overset".into()
    } else if crate::sim::has_mesh_adapt(case) {
        "mesh.adapt".into()
    } else if crate::sim::has_mesh_sliding(case) {
        "mesh.sliding".into()
    } else if !crate::cht::solid_names(case).is_empty() {
        "solids".into()
    } else if model == "plugin" || crate::turb::is_rsm(case) {
        format!("turbulence.model = \"{model}\"")
    } else {
        return None;
    };
    Some(what)
}

pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    let refused = refusal(case).filter(|_| on(case));
    let diagnostic = |what| Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!(
            "face_centre is not available with {what}: it was tried with the steady solver of constant density alone \
             (solver.algorithm = \"simple\" or \"simplec\"; ADR 1818). Leave the key out"
        ),
    };
    refused.map(diagnostic).into_iter().collect()
}

/// The set-up rule SV331 (ADR 1818 D4): at `bounded` of the `all` faces on symmetry planes the change is bounded.
pub(crate) fn rule(bounded: usize, all: usize) -> RuleDiagnostic {
    RuleDiagnostic {
        id: "SV331".into(),
        severity: Severity::Info,
        category: "solver".into(),
        path: KEY.into(),
        message: format!(
            "at {bounded} of {all} faces on symmetry planes the cells lie so unevenly that the change from the cell to the centre \
             of the face is bounded: the face differs from its cell by no more than a neighbour of the cell does (ADR 1818). The \
             value there lies between those of cell and of face_centre. Nothing needs to be done"
        ),
        fix: None,
    }
}
