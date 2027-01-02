//! Near-wall options of the turbulence models in the settings tree (F-203, F-043, ADR 0015):
//! `turbulence.wall_function` (`standard`, `scalable`, `enhanced`, `non_equilibrium`), `turbulence.wall_epsilon_rows`, `turbulence.roughness_height`,
//! `turbulence.roughness_constant`, `turbulence.wall_omega` (`automatic`, `low_re`) and `turbulence.sst_variant`
//! (`sst`, `bsl`).
//!
//! [`check`] validates the keys (called from `Case::validate`); [`WallOptions::from_case`] reads them and
//! [`apply_kepsilon`] / [`apply_sst`] put them on a library model. The turbulence model of a running simulation is a
//! `Box<dyn TurbulenceModel>` built in `turb.rs`; `TurbState::new` hands the options to it through
//! `TurbulenceModel::apply_wall_options` (see [`BUILD_HOOK_INSTALLED`]).

use crate::case::{Case, Diagnostic};
use crate::sim::{get_f, get_s};
use rcfd_fv::sixdof::WallStress;
use rcfd_turb::kepsilon::WallFunction;
use rcfd_turb::sst::{SstVariant, SstWallMode};

/// Whether the simulation build path applies [`WallOptions`] to the model it constructs: it does, through
/// `TurbulenceModel::apply_wall_options`, called once in `TurbState::new` after `create_model`.
pub const BUILD_HOOK_INSTALLED: bool = true;

pub use rcfd_turb::model::{apply_kepsilon, apply_sst, WallOptions};

/// The key `solver.wall_loads.stress` (F-1271, ADR 1313).
pub fn wall_stress(case: &Case) -> WallStress {
    match get_s(case, "solver.wall_loads.stress").as_str() {
        "wall_velocity" => WallStress::WallVelocity,
        _ => WallStress::OwnerCell,
    }
}

/// The key `solver.wall_loads.cell_offset` (F-1447, ADR 1583).
pub fn wall_cell_offset(case: &Case) -> bool {
    get_s(case, "solver.wall_loads.cell_offset") == "corrected"
}

/// `solver.wall_loads.cell_offset = "corrected"` where no wall load takes it, or against `solver.gradient_boundary`.
fn check_wall_cell_offset(case: &Case, out: &mut Vec<Diagnostic>) {
    if !wall_cell_offset(case) {
        return;
    }
    let dropped = crate::sim::gradient_selected(case, "momentum")
        .is_some_and(|o| o.boundary == rcfd_fv::diffusion::BoundaryGradient::Dropped);
    for (on, why) in [
        (
            crate::comp::enabled(case),
            "the compressible solver has no wall load that takes it",
        ),
        (
            crate::vof::enabled(case),
            "the multiphase solver has no wall load that takes it",
        ),
        (
            crate::vd::enabled(case),
            "the variable-density solver has no wall load that takes it",
        ),
        (
            crate::sim::has_mesh_overset(case),
            "it is not available with [mesh.overset]",
        ),
        (
            dropped,
            "solver.gradient_boundary = \"dropped\" takes the same term out of the momentum equation",
        ),
    ] {
        if on {
            out.push(diag("solver.wall_loads.cell_offset", format!("\"corrected\": {why}")));
        }
    }
}

/// `solver.wall_loads.stress = "wall_velocity"` with a solver that has no wall load or wall shear to take it.
fn check_wall_stress(case: &Case, out: &mut Vec<Diagnostic>) {
    if wall_stress(case) == WallStress::OwnerCell {
        return;
    }
    for (on, what) in [
        (crate::comp::enabled(case), "compressible"),
        (crate::vof::enabled(case), "multiphase"),
        (crate::vd::enabled(case), "variable-density"),
    ] {
        if on {
            out.push(diag(
                "solver.wall_loads.stress",
                format!("the {what} solver has no force reports, body loads or wall shear that take \"wall_velocity\""),
            ));
        }
    }
}

/// Reading the wall options from a case (the struct itself lives in `rcfd-turb`, which `rcfd-api` depends on).
pub trait WallOptionsFromCase {
    /// Read the options (schema defaults when absent).
    fn from_case(case: &Case) -> Self;
}

impl WallOptionsFromCase for WallOptions {
    fn from_case(case: &Case) -> Self {
        WallOptions {
            wall_function: match get_s(case, "turbulence.wall_function").as_str() {
                "scalable" => WallFunction::Scalable,
                "enhanced" => WallFunction::Enhanced,
                "non_equilibrium" => WallFunction::NonEquilibrium,
                _ => WallFunction::Standard,
            },
            roughness_height: get_f(case, "turbulence.roughness_height"),
            roughness_constant: get_f(case, "turbulence.roughness_constant"),
            wall_omega: match get_s(case, "turbulence.wall_omega").as_str() {
                "low_re" => SstWallMode::LowRe,
                _ => SstWallMode::Automatic,
            },
            sst_variant: match get_s(case, "turbulence.sst_variant").as_str() {
                "bsl" => SstVariant::Bsl,
                _ => SstVariant::Sst,
            },
        }
    }
}

fn diag(path: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.to_string(),
        line: None,
        message: message.into(),
    }
}

/// The key of F-1844 (ADR 1900).
pub(crate) const SECOND_KEY: &str = "turbulence.second_cell_omega";

/// Where `viscous` of [`SECOND_KEY`] has no form.
fn check_second_cell_omega(case: &Case, o: &WallOptions, out: &mut Vec<Diagnostic>) {
    if get_s(case, SECOND_KEY) != "viscous" {
        return;
    }
    let model = get_s(case, "turbulence.model");
    let why = if model != "k_omega_sst" {
        format!("applies to k_omega_sst only, not to {model}")
    } else if !matches!(get_s(case, "solver.algorithm").as_str(), "simple" | "simplec") {
        "is available with the steady algorithms (simple, simplec) only".into()
    } else if o.roughness_height > 0.0 {
        "needs smooth walls: near a rough wall omega does not follow the viscous law (turbulence.roughness_height)"
            .into()
    } else {
        return;
    };
    out.push(diag(SECOND_KEY, format!("{SECOND_KEY} = \"viscous\" {why} (ADR 1900)")));
}

/// Validation of the wall options (located errors).
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    check_wall_stress(case, &mut out);
    check_wall_cell_offset(case, &mut out);
    let model = get_s(case, "turbulence.model");
    let (ke, sst) = (model == "k_epsilon", model == "k_omega_sst");
    let o = WallOptions::from_case(case);
    let non_default = |k: &str, label: &str, default: &str, out: &mut Vec<Diagnostic>, ok: bool, only: &str| {
        let v = get_s(case, &format!("turbulence.{k}"));
        if v != default && !ok {
            out.push(diag(
                &format!("turbulence.{k}"),
                format!("turbulence.{k} = \"{v}\" ({label}) applies to {only} only, not to {model}"),
            ));
        }
    };
    non_default("wall_function", "wall function", "standard", &mut out, ke, "k_epsilon");
    non_default(
        "wall_epsilon_rows",
        "wall epsilon rows",
        "penalty",
        &mut out,
        ke,
        "k_epsilon",
    );
    if ke && o.wall_function == WallFunction::NonEquilibrium && crate::turb::is_transient(case) {
        out.push(diag(
            "turbulence.wall_function",
            "turbulence.wall_function = \"non_equilibrium\" is available with the steady algorithms (simple, simplec) only (ADR 1481)",
        ));
    }
    non_default(
        "wall_omega",
        "SST wall omega",
        "automatic",
        &mut out,
        sst,
        "k_omega_sst",
    );
    non_default("sst_variant", "SST variant", "sst", &mut out, sst, "k_omega_sst");
    non_default(
        "wall_omega_production",
        "SST omega production in wall cells",
        "limited",
        &mut out,
        sst,
        "k_omega_sst",
    );
    non_default(
        "wall_omega_rows",
        "SST wall omega rows",
        "penalty",
        &mut out,
        sst,
        "k_omega_sst",
    );
    if sst && o.wall_omega == SstWallMode::LowRe && get_s(case, "turbulence.wall_omega_rows") != "penalty" {
        out.push(diag(
            "turbulence.wall_omega_rows",
            "turbulence.wall_omega_rows = \"exact\" needs turbulence.wall_omega = \"automatic\": with \"low_re\" no wall cell has its omega imposed (ADR 1850)",
        ));
    }
    check_second_cell_omega(case, &o, &mut out);
    if sst && o.wall_omega == SstWallMode::LowRe && get_s(case, "turbulence.wall_omega_production") != "limited" {
        out.push(diag(
            "turbulence.wall_omega_production",
            "turbulence.wall_omega_production = \"bounded\" needs turbulence.wall_omega = \"automatic\": with \"low_re\" no cell takes its production from the law of the wall (ADR 1616)",
        ));
    }
    if o.roughness_height < 0.0 || !o.roughness_height.is_finite() {
        out.push(diag(
            "turbulence.roughness_height",
            format!("turbulence.roughness_height = {} must be >= 0", o.roughness_height),
        ));
    }
    if o.roughness_constant < 0.0 || !o.roughness_constant.is_finite() {
        out.push(diag(
            "turbulence.roughness_constant",
            format!(
                "turbulence.roughness_constant = {} must be > 0 (0 derives the Nikuradse value)",
                o.roughness_constant
            ),
        ));
    }
    if o.roughness_height > 0.0 {
        if !(ke || sst) {
            out.push(diag(
                "turbulence.roughness_height",
                format!("wall roughness is available for k_epsilon and k_omega_sst only, not for {model}"),
            ));
        } else if ke && o.wall_function == WallFunction::Enhanced {
            out.push(diag(
                "turbulence.roughness_height",
                "wall roughness is not available with turbulence.wall_function = \"enhanced\" (the blended law has no rough form here); use \"standard\" or \"scalable\"",
            ));
        } else if ke && o.wall_function == WallFunction::NonEquilibrium {
            out.push(diag(
                "turbulence.roughness_height",
                "wall roughness is not available with turbulence.wall_function = \"non_equilibrium\" (its law has no rough form here); use \"standard\" or \"scalable\"",
            ));
        } else if sst && o.wall_omega == SstWallMode::LowRe {
            out.push(diag(
                "turbulence.roughness_height",
                "wall roughness needs turbulence.wall_omega = \"automatic\" (the low-Re wall condition has no rough form here)",
            ));
        }
    } else if o.roughness_constant > 0.0 {
        out.push(diag(
            "turbulence.roughness_constant",
            "turbulence.roughness_constant has no effect without turbulence.roughness_height > 0",
        ));
    }
    out
}
