//! `turbulence.limited_upstream` (F-1764, ADR 1820): the value one cell further upstream that the limited schemes of
//! `turbulence.convection` need, on cells of fewer than six faces.

use crate::case::{Case, Diagnostic};
use crate::sim::{conv_scheme, get_s};
use rcfd_fv::convection::ConvScheme;

pub(crate) const KEY: &str = "turbulence.limited_upstream";

/// The models whose equations take the key.
const MODELS: [&str; 4] = ["k_epsilon", "k_omega_sst", "k_omega_wilcox", "spalart_allmaras"];

/// Whether the case asks for the bounded value.
pub(crate) fn bounded(case: &Case) -> bool {
    get_s(case, KEY) == "bounded"
}

/// The located error of a case in which nothing would read the key (ADR 1820 B6).
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !bounded(case) {
        return Vec::new();
    }
    let (model, scheme) = (get_s(case, "turbulence.model"), get_s(case, "turbulence.convection"));
    let why = if !MODELS.contains(&model.as_str()) {
        format!("turbulence.model = \"{model}\" does not read it")
    } else if !matches!(conv_scheme(&scheme), Some(ConvScheme::Tvd(_))) {
        format!("turbulence.convection = \"{scheme}\" has no limiter; take \"tvd_van_leer\" or leave the key out")
    } else {
        return Vec::new();
    };
    vec![Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!("bounded changes nothing here: {why} (ADR 1820)"),
    }]
}
