//! Which report types a solver cannot work out (F-1836, ADR 1892). Such a case runs, so SV337 warns and nothing is refused here. The
//! explicit compressible solver refuses its own list (`comp::check`), and so do the coefficients of an opening.

use crate::case::Case;
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::get_s;

/// The types that assume one density, less `y_plus`, which the check of the turbulence model refuses there.
const ONE_DENSITY: [&str; 7] = [
    "force",
    "moment",
    "force_coefficient",
    "heat_flow",
    "mass_flow",
    "mass_weighted_average",
    "vector_flux",
];

/// Why the solver of a gas of variable density has no such force, if so, and the key at fault.
pub(crate) fn no_gas_force(kind: &str, component: &str) -> Option<(&'static str, &'static str)> {
    match (kind, component) {
        ("force_coefficient", _) => Some((
            "type",
            "a force coefficient is not available with fluid.density = \"ideal_gas\" or \"real_gas\", where the density in its \
             reference pressure is not one number; use a report of type \"force\" and divide it by 0.5 rho u^2 A of your choice in a \
             report of type \"expression\"",
        )),
        ("force", "total_second_order") => Some((
            "component",
            "\"total_second_order\" assumes one viscosity and is not available with fluid.density = \"ideal_gas\" or \"real_gas\"; \
             use \"total\"",
        )),
        _ => None,
    }
}

/// SV337, from the case alone: the reports that will stay empty.
pub(crate) fn rule(case: &Case) -> Vec<RuleDiagnostic> {
    // `comp::check` speaks for the compressible solver
    if crate::comp::enabled(case) {
        return Vec::new();
    }
    let (gas, vof) = (crate::vd::enabled(case), crate::vof::enabled(case));
    let mut out = Vec::new();
    for n in case.tree.names("reports").unwrap_or_default() {
        let of = |k: &str| get_s(case, &format!("reports.{n}.{k}"));
        let kind = of("type");
        let found = if vof && ONE_DENSITY.contains(&kind.as_str()) {
            let why = format!("the type {kind} assumes one density and is not available with multiphase.enabled");
            Some(("type", why))
        } else if gas {
            no_gas_force(&kind, &of("component")).map(|(key, why)| (key, why.to_string()))
        } else {
            None
        };
        out.extend(found.map(|(key, why)| RuleDiagnostic {
            id: "SV337".into(),
            severity: Severity::Warning,
            category: "output".into(),
            path: format!("reports.{n}.{key}"),
            message: format!("report '{n}' will stay empty: {why}"),
            fix: None,
        }));
    }
    out
}
