//! The outer iterations of a `pimple` time step by a tolerance (F-692, ADR 1388): `solver.outer_tolerance` and
//! `solver.outer_scale_window`, the case keys of the criterion of ADR 0458 and its window (ADR 0617).

use crate::case::{Case, Diagnostic};
use crate::sim::{get_f, get_i, get_s};

const TOLERANCE: &str = "solver.outer_tolerance";
const WINDOW: &str = "solver.outer_scale_window";
/// The window's default in the case schema (ADR 0617, question 1).
const DEFAULT_WINDOW: i64 = 18;

/// `PimpleSettings::outer_pressure_tolerance` and `outer_scale_window` of a case. A window of 1 is the step's own scale, the
/// library's `None`.
pub(crate) fn settings(case: &Case) -> (Option<f64>, Option<usize>) {
    let tolerance = get_f(case, TOLERANCE);
    if tolerance <= 0.0 {
        return (None, None);
    }
    let window = get_i(case, WINDOW) as usize;
    (Some(tolerance), (window > 1).then_some(window))
}

/// ADR 1388 D3, D4: the keys where nothing reads them, and the window where a step is iterated with the rotation.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    let diag = |path: &str, message: String| {
        vec![Diagnostic {
            path: path.into(),
            line: None,
            message: format!("{message} (ADR 1388)"),
        }]
    };
    let window = get_i(case, WINDOW);
    if get_f(case, TOLERANCE) == 0.0 {
        if window != DEFAULT_WINDOW {
            return diag(WINDOW, format!("has no effect without {TOLERANCE} above 0"));
        }
        return Vec::new();
    }
    let algorithm = get_s(case, "solver.algorithm");
    let refused = if algorithm != "pimple" {
        format!("needs solver.algorithm = \"pimple\", not \"{algorithm}\", which has no outer iterations")
    } else if crate::vd::enabled(case) {
        "is not available with variable density (fluid.density)".into()
    } else if crate::vof::enabled(case) {
        "is not available with VOF (multiphase.enabled)".into()
    } else if case.tree.get("mesh").is_ok_and(|m| m.get("overset").is_some()) {
        "is not available with mesh.overset, whose outer iterations do not read it".into()
    } else if get_i(case, "solver.n_outer") < 2 {
        "needs solver.n_outer above 1: it is the largest number of outer iterations of a step, 50 for example".into()
    } else {
        String::new()
    };
    if !refused.is_empty() {
        return diag(TOLERANCE, refused);
    }
    let motion = format!("motions.{}.coupling", get_s(case, "mesh.sliding.motion"));
    let iterated =
        get_s(case, &format!("{motion}.scheme")) == "implicit" && get_i(case, &format!("{motion}.max_iterations")) > 1;
    if window > 1 && iterated {
        return diag(
            WINDOW,
            format!("a window above 1 is not available with {motion}.scheme = \"implicit\", which repeats the step: set {WINDOW} = 1"),
        );
    }
    Vec::new()
}
