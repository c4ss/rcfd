//! Heat in steady k-omega SST runs of constant density (F-1796, ADR 1852): which runs take it, the turbulent Prandtl number, and
//! the keys of the wall fields `wall_heat_flux` and `film_coefficient`. The fields themselves are in `sim/wall_heat.rs`.

use crate::case::{Case, Diagnostic};
use crate::sim::{get_f, get_s};

/// Reference temperature of the film coefficient [K]; -1 (the default) means that none is given.
pub const FILM_KEY: &str = "energy.film_reference_temperature";
/// Turbulent Prandtl number, the key of the gas solver too (ADR 1646).
pub const PRANDTL_KEY: &str = "fluid.prandtl_turbulent";
/// Heat flux by conduction [W/m2], positive out of the domain.
pub const FLUX: &str = "wall_heat_flux";
/// `wall_heat_flux / (T_ref - T_wall)` [W/(m2 K)].
pub const FILM: &str = "film_coefficient";

fn diag(path: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

fn flag(case: &Case, path: &str) -> bool {
    case.get(path).ok().and_then(|v| v.as_bool()).unwrap_or(false)
}

/// The reference temperature of the film coefficient, if the case gives one.
pub(crate) fn film_reference(case: &Case) -> Option<f64> {
    Some(get_f(case, FILM_KEY)).filter(|t| *t >= 0.0)
}

/// Energy equation, constant density, one phase, pressure-based.
fn constant_density_energy(case: &Case) -> bool {
    flag(case, "energy.enabled")
        && get_s(case, "fluid.density") == "constant"
        && get_s(case, "solver.algorithm") != "compressible"
        && !crate::vof::enabled(case)
}

/// What keeps temperature out of this run with a turbulence model (ADR 1852 D2, D3); empty for a run that takes it.
fn obstacles(case: &Case) -> Vec<&'static str> {
    let convection = case
        .tree
        .names("boundaries")
        .unwrap_or_default()
        .iter()
        .any(|b| get_s(case, &format!("boundaries.{b}.temperature")) == "convection");
    let udf = case
        .tree
        .names("udf")
        .unwrap_or_default()
        .iter()
        .any(|n| flag(case, &format!("udf.{n}.conductivity")));
    [
        (
            get_s(case, "turbulence.model") != "k_omega_sst",
            "no turbulent heat flux model for this turbulence model; turbulence.model = \"k_omega_sst\" has one",
        ),
        (
            !matches!(get_s(case, "solver.algorithm").as_str(), "simple" | "simplec"),
            "it needs solver.algorithm = \"simple\" or \"simplec\"",
        ),
        (
            get_s(case, "fluid.density") != "constant",
            "it needs fluid.density = \"constant\"",
        ),
        (
            flag(case, "energy.buoyancy"),
            "the temperature does not act on a turbulent flow here: set energy.buoyancy = false",
        ),
        (
            get_f(case, "physics.conductivity") <= 0.0,
            "it needs a positive physics.conductivity",
        ),
        (
            case.tree.names("solids").is_ok_and(|s| !s.is_empty()),
            "solid zones ([solids.<name>]) are not combined with it",
        ),
        (
            convection,
            "boundaries.<name>.temperature = \"convection\" is not combined with it: use \"fixed\" or \"heat_flux\"",
        ),
        (
            flag(case, "solver.frozen_flow"),
            "solver.frozen_flow is not combined with it",
        ),
        (
            crate::radiation::enabled(case),
            "radiation.model is not combined with it",
        ),
        (
            crate::phase_change::enabled(case),
            "phase_change.enabled is not combined with it",
        ),
        (
            crate::properties::enabled(case),
            "temperature-dependent properties ([properties]) are not combined with it",
        ),
        (
            udf,
            "a user function for the conductivity (udf.<name>.conductivity) is not combined with it",
        ),
        (
            crate::chemistry::enabled(case),
            "chemistry.model is not combined with it",
        ),
        (
            get_f(case, "turbulence.roughness_height") > 0.0,
            "there is no law for the heat of rough walls: set turbulence.roughness_height = 0",
        ),
    ]
    .into_iter()
    .filter_map(|(is, why)| is.then_some(why))
    .collect()
}

/// The refusals of a run with a turbulence model and the energy equation.
pub(crate) fn check_turbulent(case: &Case) -> Vec<Diagnostic> {
    obstacles(case)
        .into_iter()
        .map(|why| {
            diag(
                "turbulence.model",
                format!("RANS turbulence together with the energy equation is not supported in this set-up: {why}"),
            )
        })
        .collect()
}

/// Whether the case is a turbulent run of constant density with temperature.
pub(crate) fn turbulent(case: &Case) -> bool {
    crate::turb::enabled(case) && flag(case, "energy.enabled") && obstacles(case).is_empty()
}

/// The checks of the keys and of the reports that read the two fields.
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    // a gas has its own check of the key (`vd::check`)
    if get_f(case, PRANDTL_KEY) != 0.9
        && !crate::vd::enabled(case)
        && !(crate::turb::enabled(case) && flag(case, "energy.enabled"))
    {
        out.push(diag(
            PRANDTL_KEY,
            "the turbulent Prandtl number needs turbulence.model = \"k_omega_sst\" and energy.enabled = true",
        ));
    }
    let (reference, here) = (get_f(case, FILM_KEY), constant_density_energy(case));
    if reference != -1.0 {
        if !(reference.is_finite() && reference >= 0.0) {
            out.push(diag(FILM_KEY, "give a temperature of 0 K or more, or -1 for none"));
        } else if !here {
            out.push(diag(
                FILM_KEY,
                "the film coefficient needs energy.enabled = true and a flow of constant density",
            ));
        }
    }
    let mut asks = |path: String, name: &str| {
        if !here && (name == FLUX || name == FILM) {
            out.push(diag(
                &path,
                format!("'{name}' needs energy.enabled = true and a flow of constant density"),
            ));
        } else if name == FILM && film_reference(case).is_none() {
            out.push(diag(
                &path,
                format!("'{FILM}' needs the temperature it refers to: set {FILM_KEY}"),
            ));
        }
    };
    for n in case.tree.names("reports").unwrap_or_default() {
        asks(
            format!("reports.{n}.field"),
            &get_s(case, &format!("reports.{n}.field")),
        );
    }
    for n in crate::stats::output_selection(case) {
        asks("output.fields".into(), &n);
    }
    for n in crate::postproc::derived_list(case) {
        asks("postprocessing.derived".into(), &n);
    }
    let heat = turbulent(case);
    for n in case.tree.names("reports").unwrap_or_default() {
        let of = |k: &str| format!("reports.{n}.{k}");
        if get_s(case, &of("type")) != "heat_flow" {
            continue;
        }
        let part = !matches!(get_s(case, &of("region.shape")).as_str(), "" | "unset");
        if part && crate::vd::enabled(case) {
            out.push(diag(
                &of("region"),
                "a heat_flow over a region needs a flow of constant density; the whole patch works with a gas",
            ));
        }
        if get_f(case, &of("conductivity")) <= 0.0 {
            continue;
        }
        if heat {
            out.push(diag(
                &of("conductivity"),
                "with a turbulence model the heat flow is that of the energy equation; remove this key",
            ));
        } else if part {
            out.push(diag(
                &of("conductivity"),
                "a heat_flow over a region takes the conductivity of the run; remove this key",
            ));
        }
    }
    out
}
