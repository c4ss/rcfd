//! Which report types a solver can work out (F-1836, ADR 1892). What the gas of variable density never can is refused by the check;
//! with a free surface SV337 warns. The explicit compressible solver has its own list (`comp::check`), the coefficients of an opening
//! theirs.

use crate::case::{Case, Diagnostic};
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

/// Why the gas solver of variable density has no such force, if so, and the key at fault.
pub(crate) fn no_gas_force(kind: &str, component: &str) -> Option<(&'static str, &'static str)> {
    match (kind, component) {
        ("force_coefficient", _) => Some((
            "type",
            "a force coefficient is not available with fluid.density = \"ideal_gas\" or \"real_gas\", where the density in its \
             reference pressure is not one number: use a report of type \"force\" and divide it by 0.5 rho u^2 A of your choice in a \
             report of type \"expression\"",
        )),
        ("force", "total_second_order") => Some((
            "component",
            "\"total_second_order\" assumes one viscosity and is not available with fluid.density = \"ideal_gas\" or \"real_gas\": \
             use \"total\"",
        )),
        _ => None,
    }
}

/// The reports that the gas solver of this case cannot work out.
pub fn check(case: &Case) -> Vec<Diagnostic> {
    // with the compressible solver `comp::check` speaks
    if crate::comp::enabled(case) || crate::vof::enabled(case) || !crate::vd::enabled(case) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for n in case.tree.names("reports").unwrap_or_default() {
        let of = |k: &str| get_s(case, &format!("reports.{n}.{k}"));
        let found = no_gas_force(&of("type"), &of("component"));
        out.extend(found.map(|(key, why)| Diagnostic {
            path: format!("reports.{n}.{key}"),
            line: None,
            message: why.into(),
        }));
    }
    out
}

/// SV337, from the case alone: a report that stays empty beside a free surface. A warning, since such a case runs.
pub(crate) fn rule(case: &Case) -> Vec<RuleDiagnostic> {
    if !crate::vof::enabled(case) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for n in case.tree.names("reports").unwrap_or_default() {
        let path = format!("reports.{n}.type");
        let kind = get_s(case, &path);
        if ONE_DENSITY.contains(&kind.as_str()) {
            out.push(RuleDiagnostic {
                id: "SV337".into(),
                severity: Severity::Warning,
                category: "output".into(),
                path,
                message: format!(
                    "report '{n}' will stay empty: the type {kind} assumes one density and is not available with multiphase.enabled"
                ),
                fix: None,
            });
        }
    }
    out
}
