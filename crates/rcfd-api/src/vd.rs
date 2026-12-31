//! The steady variable-density (ideal-gas) pressure-based solver in the case schema (ADR 0005):
//! `fluid.density = "ideal_gas"` selects `rcfd_fv::varden` instead of the incompressible kernels.

use crate::bc_time::{replaces, VdValues};
use crate::case::{Case, Diagnostic};
use crate::gas_balance::GasBalance;
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::{get_b, get_f, get_i, get_s, get_v};
use rcfd_core::eos_data::critical_data;
use rcfd_core::fluids::{CubicEos, CubicKind, R_UNIVERSAL};
use rcfd_core::vec3;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::realgas::RealGas;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{
    DensityMode, DensityScheme, IdealGas, Property, StagnationInlet, StepInfo, TransientSettings, VarDensitySolver,
    VdInfo, VdSettings,
};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::PatchKind;
use rcfd_turb::sst::variable_density::VarDensitySst;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Is the variable-density solver (ideal gas or real gas) selected?
pub fn enabled(case: &Case) -> bool {
    matches!(get_s(case, "fluid.density").as_str(), "ideal_gas" | "real_gas")
}

/// Is the real-gas equation of state selected (ADR 0007)?
pub fn real_gas(case: &Case) -> bool {
    get_s(case, "fluid.density") == "real_gas"
}

/// Does the case run k-omega SST in the ideal gas (F-1503, ADR 1646)?
pub(crate) fn takes_sst(case: &Case) -> bool {
    get_s(case, "fluid.density") == "ideal_gas" && crate::turb::is_sst(case)
}

/// `fluid.*` keys of the real-gas model and their defaults (a different value needs `density = real_gas`).
const REAL_ONLY_FLOATS: [&str; 5] = [
    "fluid.critical_temperature",
    "fluid.critical_pressure",
    "fluid.acentric_factor",
    "fluid.molar_mass",
    "fluid.specific_heat",
];

/// Build the real-gas model from the `fluid.*` keys: the critical data of `fluid.species` overridden by the explicit
/// keys, the molar mass, the equation of state, and `cp0`.
pub fn real_gas_model(case: &Case) -> Result<RealGas, Vec<Diagnostic>> {
    let mut out = Vec::new();
    let species = get_s(case, "fluid.species");
    let lib = if species.is_empty() {
        None
    } else {
        match critical_data(&species) {
            Some(d) => Some(d),
            None => {
                out.push(diag(
                    "fluid.species",
                    format!(
                        "unknown fluid '{species}' for the real-gas model; built-in fluids: {}; or leave fluid.species empty and set critical_temperature, critical_pressure and molar_mass",
                        rcfd_core::eos_data::NAMES.join(", ")
                    ),
                ));
                None
            }
        }
    };
    let pick = |key: &str, from_lib: Option<f64>, out: &mut Vec<Diagnostic>, needed: bool| -> f64 {
        let v = get_f(case, &format!("fluid.{key}"));
        if v > 0.0 {
            v
        } else if let Some(x) = from_lib {
            x
        } else {
            if needed && species.is_empty() {
                out.push(diag(
                    &format!("fluid.{key}"),
                    format!("fluid.density = \"real_gas\" needs fluid.species or a positive fluid.{key}"),
                ));
            }
            0.0
        }
    };
    let tc = pick("critical_temperature", lib.map(|d| d.tc), &mut out, true);
    let pc = pick("critical_pressure", lib.map(|d| d.pc), &mut out, true);
    let mm = pick("molar_mass", lib.map(|d| d.molar_mass), &mut out, true);
    let omega = {
        let v = get_f(case, "fluid.acentric_factor");
        if v != 0.0 {
            v
        } else {
            lib.map(|d| d.omega).unwrap_or(0.0)
        }
    };
    let kind = if get_s(case, "fluid.eos") == "redlich_kwong" {
        CubicKind::RedlichKwong
    } else {
        CubicKind::PengRobinson
    };
    if !out.is_empty() {
        return Err(out);
    }
    let eos = CubicEos::new(kind, tc, pc, omega, mm).map_err(|e| vec![diag("fluid.eos", e.to_string())])?;
    let r = R_UNIVERSAL / mm;
    let gamma = get_f(case, "fluid.gamma");
    let cp_given = get_f(case, "fluid.specific_heat");
    let cp0 = if cp_given > 0.0 {
        cp_given
    } else {
        gamma * r / (gamma - 1.0)
    };
    if cp0 <= r {
        return Err(vec![diag(
            "fluid.specific_heat",
            format!("the ideal-gas specific heat {cp0} J/kg/K must exceed R = {r:.3} J/kg/K"),
        )]);
    }
    Ok(RealGas { eos, cp0 })
}

fn diag(path: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

/// Turbulent Prandtl number of the heat flux (ADR 1646).
const PRANDTL_TURBULENT: &str = "fluid.prandtl_turbulent";

/// ADR 1646: the turbulence models and options this solver does not take, and the key of the turbulent heat flux without a model.
fn check_turbulence(case: &Case, out: &mut Vec<Diagnostic>) {
    if !takes_sst(case) {
        if get_f(case, PRANDTL_TURBULENT) != 0.9 {
            out.push(diag(
                PRANDTL_TURBULENT,
                "the turbulent Prandtl number needs turbulence.model = \"k_omega_sst\" with fluid.density = \"ideal_gas\"",
            ));
        }
        if crate::turb::enabled(case) {
            let model = get_s(case, "turbulence.model");
            out.push(diag(
                "turbulence.model",
                if real_gas(case) {
                    "a turbulence model is not supported with fluid.density = \"real_gas\"".to_string()
                } else {
                    format!("turbulence.model = \"{model}\" is not supported with fluid.density = \"ideal_gas\": use \"k_omega_sst\" or \"laminar\"")
                },
            ));
        }
        return;
    }
    let mut refuse = |present: bool, key: &str, what: &str| {
        if present {
            out.push(diag(
                key,
                format!("{what} is not supported with fluid.density = \"ideal_gas\""),
            ));
        }
    };
    for (key, default) in [
        ("turbulence.sst_variant", "sst"),
        ("turbulence.wall_omega", "automatic"),
        ("turbulence.wall_omega_production", "limited"),
        ("turbulence.time_fallback", "none"),
    ] {
        let v = get_s(case, key);
        refuse(v != default, key, &format!("{key} = \"{v}\""));
    }
    let key = "turbulence.roughness_height";
    refuse(get_f(case, key) != 0.0, key, key);
    refuse(
        crate::turb::is_transient(case) && get_s(case, "solver.time_scheme") == "bdf2_bounded",
        "solver.time_scheme",
        "solver.time_scheme = \"bdf2_bounded\" with a turbulence model",
    );
    for n in case.tree.names("regions").unwrap_or_default() {
        let key = format!("regions.{n}.turbulence");
        refuse(get_s(case, &key) == "laminar", &key, "a laminar region");
    }
}

/// `fluid.*` keys and their defaults (a different value with `density = constant` is an error).
const FLUID_DEFAULT_FLOATS: [(&str, f64); 11] = [
    ("fluid.gas_constant", 287.058),
    ("fluid.gamma", 1.4),
    ("fluid.viscosity", 1.8e-5),
    ("fluid.sutherland_t_ref", 273.0),
    ("fluid.sutherland_s", 110.5),
    ("fluid.prandtl", 0.71),
    (PRANDTL_TURBULENT, 0.9),
    ("fluid.conductivity", 0.0),
    ("fluid.reference_pressure", 101325.0),
    ("fluid.relax_density", 1.0),
    ("fluid.inner_tolerance", 1e-8),
];

const FLUID_DEFAULT_STRINGS: [(&str, &str); 6] = [
    ("fluid.mode", "compressible"),
    ("fluid.viscosity_model", "constant"),
    ("fluid.density_scheme", "linear_upwind"),
    ("fluid.convective_diagonal", "net"),
    ("fluid.pressure_upwind", "predicted"),
    ("fluid.density", "constant"),
];

/// The advice of a diverged run, with `fluid.convective_diagonal` where it may help (F-1623, ADR 1704 D3).
pub(crate) fn divergence_advice(solver: &VarDensitySolver, advice: &str) -> String {
    let mut said = match solver.diagonal_hint() {
        Some(why) => format!("{advice}. fluid.convective_diagonal = \"kept\" may help: {why}"),
        None => advice.into(),
    };
    if solver.uncompensated_outlet() {
        said.push_str(
            ". Without solver.simplec_boundary_compensation = true, simplec settles to another flow than simple beside a \
             boundary of fixed pressure (ADR 0102)",
        );
    }
    said
}

/// Semantic checks: combinations the variable-density solver does not support, with located messages.
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let names = case.tree.names("boundaries").unwrap_or_default();
    out.extend(crate::gas_species::check(case));
    if enabled(case) {
        // the variable-density heat_flow evaluation takes the conductivity from fluid.* and never reads the report key
        // (ADR 0021 D6): a positive value would be silently ignored
        for r in case.tree.names("reports").unwrap_or_default() {
            let base = format!("reports.{r}");
            if get_s(case, &format!("{base}.type")) == "heat_flow" && get_f(case, &format!("{base}.conductivity")) > 0.0
            {
                out.push(diag(
                    &format!("{base}.conductivity"),
                    "the variable-density solver takes the conductivity from fluid.* and ignores this key; remove it",
                ));
            }
        }
    }
    if !real_gas(case) {
        for path in REAL_ONLY_FLOATS {
            if get_f(case, path) != 0.0 {
                out.push(diag(path, "this fluid setting needs fluid.density = \"real_gas\""));
            }
        }
        for (path, d) in [("fluid.eos", "peng_robinson"), ("fluid.species", "")] {
            if get_s(case, path) != d {
                out.push(diag(path, "this fluid setting needs fluid.density = \"real_gas\""));
            }
        }
    }
    if !enabled(case) {
        for (path, d) in FLUID_DEFAULT_FLOATS {
            if (get_f(case, path) - d).abs() > 1e-300 {
                out.push(diag(path, "this fluid setting needs fluid.density = \"ideal_gas\""));
            }
        }
        for (path, d) in FLUID_DEFAULT_STRINGS {
            if get_s(case, path) != d {
                out.push(diag(path, "this fluid setting needs fluid.density = \"ideal_gas\""));
            }
        }
        if get_b(case, "fluid.hydrostatic_init") {
            out.push(diag(
                "fluid.hydrostatic_init",
                "this fluid setting needs fluid.density = \"ideal_gas\"",
            ));
        }
        if get_i(case, "fluid.inner_iterations") != 30 {
            out.push(diag(
                "fluid.inner_iterations",
                "this fluid setting needs fluid.density = \"ideal_gas\"",
            ));
        }
        if get_b(case, "energy.viscous_heating") {
            out.push(diag(
                "energy.viscous_heating",
                "viscous heating needs fluid.density = \"ideal_gas\" (the Boussinesq energy equation has none)",
            ));
        }
        if get_f(case, "energy.heat_source") != 0.0 {
            out.push(diag(
                "energy.heat_source",
                "a volumetric heat source needs fluid.density = \"ideal_gas\"",
            ));
        }
        for n in &names {
            let p = format!("boundaries.{n}.temperature_inflow_only");
            if get_b(case, &p) {
                out.push(diag(&p, "needs fluid.density = \"ideal_gas\" or \"real_gas\""));
            }
            for f in ["inlet", "total_pressure_value"] {
                let p = format!("boundaries.{n}.{f}");
                let unset = if f == "inlet" {
                    get_s(case, &p) == "none"
                } else {
                    // total_pressure_value also serves compressible_bc = total_inlet (ADR 0006)
                    get_f(case, &p) == 0.0 || get_s(case, "solver.algorithm") == "compressible"
                };
                if !unset {
                    out.push(diag(&p, "needs fluid.density = \"ideal_gas\""));
                }
            }
        }
        return out;
    }
    let alg = get_s(case, "solver.algorithm");
    if !matches!(alg.as_str(), "simple" | "simplec" | "pimple") {
        out.push(diag(
            "solver.algorithm",
            format!(
                "the ideal-gas variable-density solver supports steady SIMPLE / SIMPLEC and the transient \"pimple\" (SIMPLE-inner iterations per time step, ADR 0009), got \"{alg}\"; set solver.algorithm = \"simplec\" or \"pimple\""
            ),
        ));
    }
    if alg == "pimple" {
        if get_f(case, "solver.max_courant") > 0.0 {
            out.push(diag(
                "solver.max_courant",
                "adaptive time stepping is not supported with fluid.density = \"ideal_gas\"; use a fixed solver.dt (set solver.max_courant = 0)",
            ));
        }
    } else {
        if get_i(case, "fluid.inner_iterations") != 30 {
            out.push(diag(
                "fluid.inner_iterations",
                "the inner iterations belong to the transient solver: set solver.algorithm = \"pimple\"",
            ));
        }
        if (get_f(case, "fluid.inner_tolerance") - 1e-8).abs() > 1e-300 {
            out.push(diag(
                "fluid.inner_tolerance",
                "the inner tolerance belongs to the transient solver: set solver.algorithm = \"pimple\"",
            ));
        }
    }
    if real_gas(case) {
        if (get_f(case, "fluid.gas_constant") - 287.058).abs() > 1e-300 {
            out.push(diag(
                "fluid.gas_constant",
                "the real-gas model derives R from the molar mass (R = 8.314462618 / molar_mass); remove fluid.gas_constant",
            ));
        }
        if get_s(case, "fluid.mode") == "low_mach" {
            out.push(diag(
                "fluid.mode",
                "fluid.density = \"real_gas\" supports the compressible mode only (the low_mach mode is ideal-gas)",
            ));
        }
        if get_b(case, "fluid.hydrostatic_init") {
            out.push(diag(
                "fluid.hydrostatic_init",
                "fluid.hydrostatic_init is not supported with fluid.density = \"real_gas\"",
            ));
        }
        if let Err(d) = real_gas_model(case) {
            out.extend(d);
        }
    }
    if !get_b(case, "energy.enabled") {
        out.push(diag(
            "energy.enabled",
            "the ideal-gas equation of state needs the temperature: set energy.enabled = true (energy.buoyancy and the Boussinesq physics settings are ignored, buoyancy follows from the density)",
        ));
    }
    check_turbulence(case, &mut out);
    let mut unsupported = |present: bool, path: &str, what: &str| {
        if present {
            out.push(diag(
                path,
                format!("{what} is not supported with fluid.density = \"ideal_gas\" "),
            ));
        }
    };
    unsupported(
        crate::rheology::enabled(case),
        "rheology.model",
        "non-Newtonian rheology",
    );
    unsupported(
        crate::properties::enabled(case),
        "properties",
        "temperature-dependent properties (use fluid.viscosity_model / fluid.conductivity instead)",
    );
    unsupported(
        !crate::scalars::section_names(case, "scalars").is_empty(),
        "scalars",
        "passive scalars",
    );
    unsupported(crate::sources::enabled(case), "sources", "momentum sources");
    unsupported(crate::lumped::enabled(case), "components", "lumped components");
    unsupported(crate::radiation::enabled(case), "radiation.model", "radiation");
    unsupported(crate::stats::enabled(case), "statistics.enabled", "run-time statistics");
    unsupported(
        get_f(case, "solver.bulk_velocity") != 0.0,
        "solver.bulk_velocity",
        "a bulk-velocity driver",
    );
    unsupported(
        vec3::norm(get_v(case, "physics.body_force", [0.0; 3])) > 0.0,
        "physics.body_force",
        "physics.body_force (use physics.gravity)",
    );
    unsupported(
        get_s(case, "solver.pseudo_mode") != "off",
        "solver.pseudo_mode",
        "pseudo-transient stepping",
    );
    for f in ["mesh.periodic_x", "mesh.periodic_y"] {
        unsupported(get_b(case, f), f, "periodic meshes");
    }
    for n in case.tree.names("udf").unwrap_or_default() {
        for f in ["momentum_source", "viscosity"] {
            let p = format!("udf.{n}.{f}");
            unsupported(get_b(case, &p), &p, "a user-function momentum source or viscosity");
        }
    }
    let low_mach = get_s(case, "fluid.mode") == "low_mach";
    for n in &names {
        let b = format!("boundaries.{n}");
        if get_s(case, &format!("{b}.inlet")) == "stagnation" {
            if low_mach {
                out.push(diag(
                    &format!("{b}.inlet"),
                    "stagnation inlets need fluid.mode = \"compressible\" (the low_mach mode has no acoustic pressure level)",
                ));
            }
            if get_f(case, &format!("{b}.total_pressure_value")) <= 0.0
                && !replaces(case, n, "total_pressure_expression")
            {
                out.push(diag(
                    &format!("{b}.total_pressure_value"),
                    "a stagnation inlet needs a positive total_pressure_value [Pa]",
                ));
            }
            if get_f(case, &format!("{b}.temperature_value")) <= 0.0 && !replaces(case, n, "temperature_expression") {
                out.push(diag(
                    &format!("{b}.temperature_value"),
                    "a stagnation inlet needs a positive total temperature_value [K]",
                ));
            }
        }
        let only = format!("{b}.temperature_inflow_only");
        if get_b(case, &only) {
            // F-1696, ADR 1781
            for (key, want) in [
                ("temperature", "fixed"),
                ("inlet", "none"),
                ("velocity", "zero_gradient"),
            ] {
                let is = get_s(case, &format!("{b}.{key}"));
                if is != want {
                    out.push(diag(
                        &only,
                        format!("a temperature for gas that comes in only needs {key} = \"{want}\" on the patch, got \"{is}\""),
                    ));
                }
            }
        }
        let total = format!("{b}.backflow_pressure");
        if get_s(case, &total) == "total" {
            // F-1697, ADR 1782
            for (key, want) in [
                (format!("{b}.velocity"), "zero_gradient"),
                (format!("{b}.pressure"), "fixed"),
                (format!("{b}.inlet"), "none"),
                (format!("{b}.backflow_direction"), "normal"),
                ("fluid.density".into(), "ideal_gas"),
                ("fluid.mode".into(), "compressible"),
            ] {
                let is = get_s(case, &key);
                if is != want {
                    out.push(diag(
                        &total,
                        format!("a total pressure for gas that comes in needs {key} = \"{want}\", got \"{is}\""),
                    ));
                }
            }
        }
        if get_s(case, &format!("{b}.temperature")) == "heat_flux" {
            out.push(diag(
                &format!("{b}.temperature"),
                "heat_flux boundaries are not supported with fluid.density = \"ideal_gas\" (use fixed or zero_gradient)",
            ));
        }
        if get_s(case, &format!("{b}.turbulence")) != "auto" {
            out.push(diag(
                &format!("{b}.turbulence"),
                "turbulence roles do not apply to the variable-density solver",
            ));
        }
    }
    out
}

/// SV324 and SV325 (F-1697, ADR 1782 amendment 1): what an opening of a gas run in time does to gas that comes in or leaves.
/// Information, since the case does not show which way the gas will flow.
pub(crate) fn opening_hints(case: &Case) -> Vec<RuleDiagnostic> {
    let is = |key: &str, want: &str| get_s(case, key) == want;
    let mut out = Vec::new();
    if !is("fluid.density", "ideal_gas") || !is("fluid.mode", "compressible") || !is("solver.algorithm", "pimple") {
        return out;
    }
    let mut hint = |id: &str, path: String, message: String, value: serde_json::Value| {
        out.push(RuleDiagnostic {
            id: id.into(),
            severity: Severity::Info,
            category: "boundaries".into(),
            message,
            fix: Some(serde_json::json!({"path": path, "value": value})),
            path,
        });
    };
    for n in case.tree.names("boundaries").unwrap_or_default() {
        let b = format!("boundaries.{n}");
        let at = |key: &str| format!("{b}.{key}");
        if !is(&at("velocity"), "zero_gradient") || !is(&at("pressure"), "fixed") || !is(&at("inlet"), "none") {
            continue;
        }
        if is(&at("backflow_pressure"), "static") {
            hint(
                "SV324",
                at("backflow_pressure"),
                format!(
                    "if gas comes in through '{n}' during the run, nothing bounds its speed: the pressure given there is held as the \
                     static pressure, and a jet can feed itself, up to a wrong flow without a sign or a divergence (ADR 1782). \
                     \"total\" takes it as the total pressure of the gas that comes in and changes nothing while gas leaves"
                ),
                "total".into(),
            );
        }
        let (given, start) = (
            get_f(case, &at("temperature_value")),
            get_f(case, "initial.temperature"),
        );
        let known = !replaces(case, &n, "temperature_expression") && is(&at("temperature_udf"), "");
        if is(&at("temperature"), "fixed")
            && !get_b(case, &at("temperature_inflow_only"))
            && known
            && (given - start).abs() > 0.05 * start
        {
            hint(
                "SV325",
                at("temperature_inflow_only"),
                format!(
                    "'{n}' holds {given} K also where gas leaves, and the gas inside starts at {start} K: a run in which gas of \
                     another temperature leaves there does not keep its mass (ADR 1781). With true the temperature holds only for \
                     gas that comes in"
                ),
                true.into(),
            );
        }
    }
    out
}

/// Runtime state of a variable-density simulation.
pub(crate) struct VdState {
    /// Solver.
    pub solver: VarDensitySolver,
    /// Information of the last iteration.
    pub last: Option<VdInfo>,
    /// Largest velocity change of the last iteration.
    pub max_du: f64,
    /// Time steps taken (transient runs).
    pub steps: usize,
    /// Boundary values over time (F-1588, ADR 1671).
    values: VdValues,
    /// The turbulence model, which the solver asks as its closure (F-1503, ADR 1646).
    sst: Option<Arc<Mutex<VarDensitySst>>>,
    /// The warning that a species left the range of its data was given (F-1555, ADR 1693).
    told_range: bool,
    /// The warning of a step whose inner iterations did not end has been given.
    told_open: bool,
    /// What the gas of several species has kept of its mass and energy.
    pub balance: Option<GasBalance>,
}

/// Convection scheme of a `solver.convection` name, upwind if unknown.
fn scheme(case: &Case) -> ConvScheme {
    crate::sim::solver_conv_scheme(case)
}

impl VdState {
    /// Build the solver from the case on `geom` with velocity, pressure and temperature fields that carry the
    /// boundary conditions of the generic setup. `inlet_speeds` gives the speed of every face of the turbulent inlets.
    pub fn new(
        case: &Case,
        geom: &Arc<FvGeometry>,
        mut u: VectorField,
        mut p: ScalarField,
        mut t: ScalarField,
        inlet_speeds: &[(String, Vec<f64>)],
    ) -> Result<Self, Vec<Diagnostic>> {
        for patch in geom.mesh.patches() {
            if patch.kind == PatchKind::Cyclic {
                return Err(vec![diag(
                    "mesh",
                    format!(
                        "patch '{}' is periodic; the variable-density solver has no periodic boundaries",
                        patch.name
                    ),
                )]);
            }
        }
        let low_mach = get_s(case, "fluid.mode") == "low_mach";
        let real = if real_gas(case) {
            Some(real_gas_model(case)?)
        } else {
            None
        };
        let r = match &real {
            Some(rg) => rg.r(),
            None => get_f(case, "fluid.gas_constant"),
        };
        let gamma = get_f(case, "fluid.gamma");
        let cp = match &real {
            Some(rg) => rg.cp0,
            None => gamma * r / (gamma - 1.0),
        };
        let pr = get_f(case, "fluid.prandtl");
        let mu_ref = get_f(case, "fluid.viscosity");
        let (mu, k) = if get_s(case, "fluid.viscosity_model") == "sutherland" {
            let (t_ref, s) = (get_f(case, "fluid.sutherland_t_ref"), get_f(case, "fluid.sutherland_s"));
            let mu = Property::Sutherland {
                reference: mu_ref,
                t_ref,
                s,
            };
            let k = match get_f(case, "fluid.conductivity") {
                kc if kc > 0.0 => Property::Constant(kc),
                _ => Property::Sutherland {
                    reference: mu_ref * cp / pr,
                    t_ref,
                    s,
                },
            };
            (mu, k)
        } else {
            let k = match get_f(case, "fluid.conductivity") {
                kc if kc > 0.0 => kc,
                _ => mu_ref * cp / pr,
            };
            (Property::Constant(mu_ref), Property::Constant(k))
        };
        let coupling = if get_s(case, "solver.algorithm") == "simple" {
            Coupling::Simple
        } else {
            Coupling::Simplec
        };
        let mut s = VdSettings::new(IdealGas { r, cp }, mu, k, coupling);
        s.real = real;
        s.mode = if low_mach {
            DensityMode::LowMach
        } else {
            DensityMode::Compressible
        };
        s.gravity = get_v(case, "physics.gravity", [0.0; 3]);
        s.reference_pressure = get_f(case, "fluid.reference_pressure");
        s.alpha_u = get_f(case, "solver.alpha_u");
        s.alpha_p = get_f(case, "solver.alpha_p");
        s.alpha_h = get_f(case, "energy.relax");
        s.alpha_rho = get_f(case, "fluid.relax_density");
        s.convection = scheme(case);
        s.energy_convection = scheme(case);
        s.density_scheme = match get_s(case, "fluid.density_scheme").as_str() {
            "upwind" => DensityScheme::Upwind,
            "central" => DensityScheme::Central,
            _ => DensityScheme::LinearUpwind,
        };
        if get_s(case, crate::flat_cells::KEY) == "barth_jespersen" {
            s.linear_upwind_limiter = Some(rcfd_fv::gradient::Limiter::BarthJespersenPoints);
        }
        s.viscous_heating = get_b(case, "energy.viscous_heating");
        s.heat_source = get_f(case, "energy.heat_source");
        if get_s(case, "solver.algorithm") == "pimple" {
            s.transient = Some(TransientSettings {
                scheme: crate::sim::solver_time_scheme(case),
                max_inner: get_i(case, "fluid.inner_iterations").max(1) as usize,
                tol: get_f(case, "fluid.inner_tolerance"),
            });
        }
        s.p_ref = (
            get_i(case, "solver.p_ref_cell").max(0) as usize,
            get_f(case, "solver.p_ref_value"),
        );
        s.h_from_solution = get_s(case, "solver.h_operator") != "previous_iterate";
        s.component_diag_correction = get_s(case, "solver.component_diagonal") == "corrected";
        s.per_component_rau = crate::component_opt::per_component(case);
        s.keep_diagonal = get_s(case, "fluid.convective_diagonal") == "kept";
        s.boundary_compensation = get_b(case, "solver.simplec_boundary_compensation");
        s.pressure_upwind_of_flux = get_s(case, "fluid.pressure_upwind") == "flux";
        let (mt, mi) = (
            get_f(case, "solver.momentum_rel_tol"),
            get_i(case, "solver.momentum_max_iter"),
        );
        let (pt, pi) = (
            get_f(case, "solver.pressure_rel_tol"),
            get_i(case, "solver.pressure_max_iter"),
        );
        if mt > 0.0 {
            s.momentum_solver.tol_rel = mt;
        }
        if mi > 0 {
            s.momentum_solver.max_iter = mi as usize;
        }
        if pt > 0.0 {
            s.pressure_solver.tol_rel = pt;
        }
        let pa = get_f(case, "solver.pressure_abs_tol");
        if pa > 0.0 {
            s.pressure_solver.tol_abs = pa;
        }
        if pi > 0 {
            s.pressure_solver.max_iter = pi as usize;
        }
        // stagnation inlets: zero-gradient velocity, fixed total pressure and temperature as the boundary values
        for n in case.tree.names("boundaries").unwrap_or_default() {
            let b = format!("boundaries.{n}");
            if get_s(case, &format!("{b}.inlet")) != "stagnation" || geom.mesh.patch(&n).is_none() {
                continue;
            }
            let (p0, t0) = (
                get_f(case, &format!("{b}.total_pressure_value")),
                get_f(case, &format!("{b}.temperature_value")),
            );
            let _ = u.set_bc(geom, &n, Box::new(rcfd_fv::bc::ZeroGradient));
            let _ = p.set_bc(geom, &n, Box::new(rcfd_fv::bc::FixedValue::scalar(p0)));
            let _ = t.set_bc(geom, &n, Box::new(rcfd_fv::bc::FixedValue::scalar(t0)));
            s.inlets.push(StagnationInlet { patch: n, p0, t0 });
        }
        // initial pressure: absolute in compressible mode, dynamic (zero) in low-Mach mode
        let p_init = if low_mach {
            0.0
        } else {
            let pi = get_f(case, "initial.pressure");
            if pi > 0.0 {
                pi
            } else {
                s.reference_pressure
            }
        };
        p.values.iter_mut().for_each(|v| *v = p_init);
        let sst = if takes_sst(case) {
            // the gas of a patch at the pressure of the start; without a temperature of its own, at that of the start
            let pressure = if low_mach { s.reference_pressure } else { p_init };
            let start = get_f(case, "initial.temperature");
            let nu = |patch: Option<&str>| {
                let given = patch.map(|n| format!("boundaries.{n}")).filter(|b| {
                    get_s(case, &format!("{b}.temperature")) == "fixed" || get_s(case, &format!("{b}.inlet")) != "none"
                });
                let t = given.map_or(start, |b| get_f(case, &format!("{b}.temperature_value")));
                s.mu.at(t) * s.gas.r * t / pressure
            };
            let model = crate::turb::gas_model(case, geom, inlet_speeds, nu)?;
            Some(Arc::new(Mutex::new(model)))
        } else {
            None
        };
        let values = VdValues::new(case, geom)?;
        let at_start = |e: String| vec![diag("boundaries", e)];
        values
            .set_fields(geom, (&mut u, &mut p, &mut t), 0.0, true)
            .map_err(at_start)?;
        let (mixture, y) = crate::gas_species::build(case, geom)?.unzip();
        let at = if mixture.is_some() { "species" } else { "fluid" };
        s.mixture = mixture;
        let mut solver = VarDensitySolver::with_species(geom.clone(), u, p, t, s, y.unwrap_or_default())
            .map_err(|e| vec![diag(at, e.to_string())])?;
        values.set_inlets(&mut solver, 0.0).map_err(at_start)?;
        if let Some(model) = &sst {
            solver.closure = Some(model.clone());
        }
        for n in case.tree.names("boundaries").unwrap_or_default() {
            let key = format!("boundaries.{n}.temperature_inflow_only");
            if geom.mesh.patch(&n).is_none() {
                continue;
            }
            if get_b(case, &key) {
                solver
                    .set_inflow_temperature(&n)
                    .map_err(|e| vec![diag(&key, e.to_string())])?;
            }
            let key = format!("boundaries.{n}.backflow_pressure");
            if get_s(case, &key) == "total" {
                solver
                    .set_inflow_total_pressure(&n)
                    .map_err(|e| vec![diag(&key, e.to_string())])?;
            }
        }
        if get_b(case, "fluid.hydrostatic_init") {
            solver.initialise_hydrostatic(30);
        }
        let balance = GasBalance::new(&solver);
        Ok(VdState {
            solver,
            last: None,
            max_du: f64::NAN,
            steps: 0,
            values,
            sst,
            told_range: false,
            told_open: false,
            balance,
        })
    }

    /// The turbulence model, if any.
    pub fn sst(&self) -> Option<MutexGuard<'_, VarDensitySst>> {
        self.sst
            .as_ref()
            .map(|m| m.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// `y+` of the boundary faces (indexed `f - n_internal`, 0 off the walls), if there is a turbulence model.
    pub fn y_plus_boundary(&self) -> Option<Vec<f64>> {
        let g = &self.solver.geom;
        let mut out = vec![0.0; g.mesh.n_boundary_faces()];
        for (f, y) in self.sst()?.y_plus() {
            out[f - g.n_internal] = y;
        }
        Some(out)
    }

    /// Set the boundary values at the end of the step `dt` from now (ADR 1671 D2). Steady runs keep those of `t = 0`.
    pub fn set_values(&mut self, dt: f64) -> Result<(), String> {
        if self.solver.settings.transient.is_none() {
            return Ok(());
        }
        let t = self.solver.time + dt;
        self.values.set(&mut self.solver, t)
    }

    /// The mass fractions of the gas by species name (F-1555, ADR 1693); empty without species.
    pub fn species(&self) -> impl Iterator<Item = (&str, &[f64])> {
        let y = &self.solver.y;
        y.iter().map(|y| (y.name.as_str(), y.values.as_slice()))
    }

    /// Once in a run: the warning that a species is present at a temperature outside its polynomials (ADR 1693).
    pub fn range_warning(&mut self) -> Option<serde_json::Value> {
        if self.told_range {
            return None;
        }
        let (name, cell, t) = self.solver.outside_data()?;
        self.told_range = true;
        Some(serde_json::json!({
            "kind": "species_data_range",
            "message": format!(
                "the temperature {t:.1} K of cell {cell} lies outside the thermodynamic data of species '{name}' at time {:.4e} s: its heat \
                 capacity is held at the value of the end of the data (said once in a run)",
                self.solver.time
            ),
            "species": name, "cell": cell, "temperature": t, "time": self.solver.time,
        }))
    }

    /// Once in a run: the warning that a step of a gas of several species ended with the inner iterations far from their end. Mass
    /// and energy are then not kept (ADR 1693, amendment 5).
    pub fn open_step_warning(&mut self, step: &StepInfo) -> Option<serde_json::Value> {
        if self.told_open
            || self.solver.y.is_empty()
            || step.converged
            || !step.change.is_finite()
            || step.change <= crate::gas_balance::OPEN
        {
            return None;
        }
        self.told_open = true;
        Some(serde_json::json!({
            "kind": "species_step_open",
            "message": format!(
                "the step to time {:.4e} s ended after {} inner iterations with a change of {:.1e} left: mass and energy of the species are \
                 not kept in such a step; use a smaller solver.dt, a solver.alpha_u of 0.7, solver.convection = \"tvd_van_leer\", or more \
                 fluid.inner_iterations (said once in a run)",
                step.time, step.inner, step.change
            ),
            "inner_iterations": step.inner, "change": step.change, "time": step.time,
        }))
    }

    /// Named cell field (`rho`, `T`, `mach`, `p_abs`, the species, and with a turbulence model `k`, `omega`, `nut`, `wall_distance`,
    /// `y_plus`), if it is one of the variable-density ones.
    pub fn field(&self, name: &str) -> Option<Vec<f64>> {
        Some(match name {
            "rho" => self.solver.rho.clone(),
            "mach" => self.solver.mach(),
            "p_abs" => self.solver.absolute_pressure(),
            "k" => self.sst()?.k.field.values.clone(),
            "omega" => self.sst()?.omega.field.values.clone(),
            "nut" => {
                let mu_t = &self.sst()?.mu_t;
                mu_t.iter().zip(&self.solver.rho).map(|(m, r)| m / r).collect()
            }
            "wall_distance" => self.sst()?.wall_distance().to_vec(),
            "y_plus" => {
                let g = &self.solver.geom;
                let mut out = vec![0.0_f64; g.n_cells()];
                for (f, y) in self.sst()?.y_plus() {
                    let c = g.mesh.owner()[f];
                    out[c] = out[c].max(y);
                }
                out
            }
            _ => return self.species().find(|(n, _)| *n == name).map(|(_, y)| y.to_vec()),
        })
    }
}
