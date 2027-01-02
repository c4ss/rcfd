//! Which report types a solver can work out (F-1836, ADR 1892): what it never can is refused by the check, not left out of the
//! results. The explicit compressible solver has its own list (`comp::check`), the coefficients of an opening theirs.

use crate::case::{Case, Diagnostic};
use crate::sim::get_s;

/// The types that assume one density.
const ONE_DENSITY: [&str; 8] = [
    "force",
    "moment",
    "force_coefficient",
    "y_plus",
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

/// The reports that the solver of this case cannot work out.
pub fn check(case: &Case) -> Vec<Diagnostic> {
    // the solver itself is refused or another one is on: `comp::check` speaks for it
    if crate::comp::enabled(case) {
        return Vec::new();
    }
    let (gas, vof) = (crate::vd::enabled(case), crate::vof::enabled(case));
    let mut out = Vec::new();
    for n in case.tree.names("reports").unwrap_or_default() {
        let of = |k: &str| get_s(case, &format!("reports.{n}.{k}"));
        let kind = of("type");
        let found = if vof {
            ONE_DENSITY.contains(&kind.as_str()).then(|| {
                let why =
                    format!("report type '{kind}' is not available with multiphase.enabled (it assumes one density)");
                ("type", why)
            })
        } else if gas {
            no_gas_force(&kind, &of("component")).map(|(key, why)| (key, why.to_string()))
        } else {
            None
        };
        out.extend(found.map(|(key, message)| Diagnostic {
            path: format!("reports.{n}.{key}"),
            line: None,
            message,
        }));
    }
    out
}
