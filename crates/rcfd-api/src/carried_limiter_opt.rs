//! The limiter of `linear_upwind` for what the flow carries, apart from that of the flow (F-1824, ADR 1880).

use crate::case::{Case, Diagnostic};
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::{get_b, get_s};
use rcfd_fv::gradient::Limiter;

const FLOW: &str = crate::flat_cells::KEY;

/// A kind of carried quantity; each has a key of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Quantity {
    Temperature,
    Scalars,
    Species,
}

impl Quantity {
    const ALL: [Quantity; 3] = [Quantity::Temperature, Quantity::Scalars, Quantity::Species];

    fn key(self) -> &'static str {
        match self {
            Quantity::Temperature => "solver.linear_upwind_limiter_temperature",
            Quantity::Scalars => "solver.linear_upwind_limiter_scalars",
            Quantity::Species => "solver.linear_upwind_limiter_species",
        }
    }

    /// The quantities of this kind in the case, for a message.
    fn names(self, case: &Case) -> Vec<String> {
        let of = |section: &str| crate::scalars::section_names(case, section);
        match self {
            Quantity::Temperature if get_b(case, "energy.enabled") => vec!["the temperature".into()],
            Quantity::Temperature => Vec::new(),
            // the others are solved without the flow
            Quantity::Scalars => {
                let equation = |n: &String| get_s(case, &format!("scalars.{n}.equation"));
                let carried = |n: &String| matches!(equation(n).as_str(), "" | "transport");
                let names = of("scalars").into_iter().filter(carried);
                names.map(|n| format!("scalar '{n}'")).collect()
            }
            // the balance species is the rest of the others
            Quantity::Species => {
                let carried = |n: &String| !get_b(case, &format!("species.{n}.remainder"));
                let names = of("species").into_iter().filter(carried);
                names.map(|n| format!("species '{n}'")).collect()
            }
        }
    }

    /// Whether the case leaves the key of this kind alone.
    pub(crate) fn auto(self, case: &Case) -> bool {
        matches!(get_s(case, self.key()).as_str(), "" | "auto")
    }

    /// The limiter of the sweeps (D1). The caller knows that the density is constant.
    pub(crate) fn limiter(self, case: &Case) -> Option<Limiter> {
        let own = get_s(case, self.key());
        let as_flow = match own.as_str() {
            "as_flow" => true,
            "none" | "barth_jespersen" => false,
            // `auto`: what each did before the keys (ADR 1852 D5)
            _ => self == Quantity::Temperature && crate::wall_heat::turbulent(case),
        };
        let name = if as_flow { get_s(case, FLOW) } else { own };
        (name == "barth_jespersen").then_some(Limiter::BarthJespersen)
    }
}

/// Why a case without constant density, or without a slope to limit, takes none of the keys.
fn obstacle(case: &Case) -> Option<&'static str> {
    if get_s(case, "solver.algorithm") == "compressible" {
        Some("is not available with solver.algorithm = \"compressible\"")
    } else if crate::vd::enabled(case) {
        Some("is not available with variable density (fluid.density), where solver.linear_upwind_limiter acts on the temperature too")
    } else if crate::vof::enabled(case) {
        Some("is not available with VOF (multiphase.enabled)")
    } else if get_s(case, "solver.convection") != "linear_upwind" {
        Some("changes nothing without solver.convection = \"linear_upwind\"")
    } else {
        None
    }
}

/// The refusals (D3).
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    let refusal = |q: Quantity| {
        if q.auto(case) {
            return None;
        }
        let value = get_s(case, q.key());
        let missing = match q {
            Quantity::Temperature => "needs the temperature (energy.enabled = true)",
            Quantity::Scalars => {
                "needs a scalar that the flow carries ([scalars.<name>] with equation = \"transport\")"
            }
            Quantity::Species => "needs a species ([species.<name>])",
        };
        let limits = q.limiter(case).is_some();
        let why = if let Some(why) = obstacle(case) {
            why
        } else if q.names(case).is_empty() {
            missing
        } else if limits && crate::periodic_scheme_opt::internal(case) {
            "is not available with solver.periodic_scheme = \"internal\", which knows no limiter for it"
        } else if limits && !crate::cht::solid_names(case).is_empty() {
            "is not available with solids"
        } else {
            return None;
        };
        Some(Diagnostic {
            path: q.key().into(),
            line: None,
            message: format!("{value} {why} (ADR 1880)"),
        })
    };
    Quantity::ALL.into_iter().filter_map(refusal).collect()
}

/// SV334 (D4): the flow has the limiter and something that it carries has not, and nobody chose that.
pub(crate) fn rule(case: &Case) -> Option<RuleDiagnostic> {
    if get_s(case, FLOW) != "barth_jespersen" || obstacle(case).is_some() || get_b(case, "solver.frozen_flow") {
        return None;
    }
    let open = |q: &Quantity| {
        let none = q.limiter(case).is_none() || crate::periodic_scheme_opt::internal(case);
        q.auto(case) && none && !q.names(case).is_empty()
    };
    let without: Vec<Quantity> = Quantity::ALL.into_iter().filter(open).collect();
    let first = without.first()?;
    let names: Vec<String> = without.iter().flat_map(|q| q.names(case)).collect();
    let keys: Vec<&str> = without.iter().map(|q| q.key()).collect();
    Some(RuleDiagnostic {
        id: "SV334".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: first.key().into(),
        message: format!(
            "{FLOW} = \"barth_jespersen\" limits the velocity, but not {}: linear_upwind carries them without a limiter and \
             can take them outside the range of their boundary values (ADR 1880). Set {} = \"as_flow\" to limit them too, or \
             \"none\" to keep this and silence the warning. The limiter changes the result and can take the values further out of the range",
            names.join(", "),
            keys.join(", ")
        ),
        // no fix: the limiter can take a quantity further out of its range (ADR 1880, amendment 1)
        fix: None,
    })
}
