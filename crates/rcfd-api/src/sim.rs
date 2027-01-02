//! A runnable simulation built from a [`Case`]: mesh, fields, solver,
//! monitors and reports (F-082). This is the programmatic API used by the
//! CLI, the solver service and the MCP tools.

use crate::carried_limiter_opt::Quantity;
use crate::case::{Case, Diagnostic};
use crate::chemistry::ChemState;
use crate::cht::ChtModel;
use crate::comp::{self, CompState};
use crate::electric::ElectricState;
use crate::exprs;
use crate::growth_guard::{Carried, GrowthGuard, Notice};
use crate::level::{settled, Hold};
use crate::lumped::Components;
use crate::phase_change::PhaseState;
use crate::properties::Properties;
use crate::radiation::Radiation;
use crate::rheology::Rheology;
use crate::scalars::{ScalarState, StepCtx};
use crate::sources::Sources;
use crate::stats::{self, Statistics};
use crate::turb::{self, TurbState};
use crate::udf::Udf;
use crate::vd::{self, VdState};
use crate::vof::{self, VofState};
use crate::wall_motion;
use crate::zone_sources::ZoneSources;
use rcfd_core::cancel;
use rcfd_core::expr::Compiled;
use rcfd_core::units::Dimension;
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use rcfd_fv::bc::{Bc, FixedGradient, FixedValue, Freestream, Profile, Symmetry, ZeroGradient};
use rcfd_fv::convection::{ConvScheme, TvdLimiter};
use rcfd_fv::coupled::{CoupledSettings, CoupledSolver, SchurDiagonal};
use rcfd_fv::ddt::{CflController, TimeScheme};
use rcfd_fv::energy::{boussinesq_force, EnergySolver};
use rcfd_fv::gradient::green_gauss;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::pressure::{boundary_values, pressure_bc};
use rcfd_fv::simple::{
    BodyForce, Coupling, MeanVelocityDriver, PseudoMode, PseudoTransient, SimpleSettings, SimpleSolver, SimpleState,
};
use rcfd_fv::sixdof::WallStress;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{self, Grading};
use rcfd_mesh::{Mesh, PatchKind};
use rcfd_post::convergence::{self, Combine, Condition, ConditionKind};
use rcfd_post::integrals as ig;
use rcfd_post::interpolate::{InterpMode, Interpolator};
use rcfd_post::monitors::{MonitorStore, ReportValue};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

mod adapt;
mod breakdown;
mod dynmesh_turb;
mod growth_watch;
mod overset;
mod restart;
mod sliding;
pub(crate) mod sliding_deforming;
pub(crate) mod sliding_turb;
mod symmetry_sink;
mod units;
mod value_watch;
mod wall_heat;
mod warm;

pub use adapt::{adapted_mesh, present as has_mesh_adapt, AdaptedMesh};
pub(crate) use adapt::{check as adapt_check, generator_lattice, schema as adapt_schema};
// F-303, ADR 0637: the optional table [mesh.sliding]
pub use sliding::present as has_mesh_sliding;
// F-1147, ADR 1048: the planar pair for the mesh tools
pub(crate) use sliding::{
    check as sliding_check, checked_mesh, join_patches, lagged_sector_motion, late_stop, schema as sliding_schema,
    sector_as_annulus, sector_not_annulus,
};
pub use sliding::{
    is_planar as has_planar_sliding, planar_cells as planar_sliding_cells, planar_mesh as planar_sliding_mesh,
};

// F-312, ADR 1163: the optional table [mesh.overset]
pub use overset::present as has_mesh_overset;
pub(crate) use overset::{check as overset_check, schema as overset_schema};
pub use symmetry_sink::SymmetrySink;

pub use warm::{TurbWarm, WarmState};

pub(crate) fn diag(path: &str, message: impl Into<String>) -> Vec<Diagnostic> {
    vec![Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }]
}

pub(crate) fn get_f(c: &Case, path: &str) -> f64 {
    c.tree.get(path).ok().and_then(|v| v.as_f64()).unwrap_or(0.0)
}

pub(crate) fn get_i(c: &Case, path: &str) -> i64 {
    c.tree.get(path).ok().and_then(|v| v.as_i64()).unwrap_or(0)
}

pub(crate) fn get_s(c: &Case, path: &str) -> String {
    c.tree
        .get(path)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}

pub(crate) fn get_b(c: &Case, path: &str) -> bool {
    c.tree.get(path).ok().and_then(|v| v.as_bool()).unwrap_or(false)
}

/// A 3-vector setting; an empty list yields `default`.
pub(crate) fn get_v(c: &Case, path: &str, default: Vec3) -> Vec3 {
    match c.tree.get(path).ok().as_ref().and_then(Value::as_array) {
        Some(a) if a.len() == 3 => [
            a[0].as_f64().unwrap_or(0.0),
            a[1].as_f64().unwrap_or(0.0),
            a[2].as_f64().unwrap_or(0.0),
        ],
        _ => default,
    }
}

/// Convection scheme from its settings name.
pub fn conv_scheme(name: &str) -> Option<ConvScheme> {
    Some(match name {
        "upwind" => ConvScheme::Upwind,
        "central" => ConvScheme::Central,
        "linear_upwind" => ConvScheme::LinearUpwind,
        "quick" => ConvScheme::Quick,
        "tvd_minmod" => ConvScheme::Tvd(TvdLimiter::Minmod),
        "tvd_van_leer" => ConvScheme::Tvd(TvdLimiter::VanLeer),
        "tvd_van_albada" => ConvScheme::Tvd(TvdLimiter::VanAlbada),
        "tvd_superbee" => ConvScheme::Tvd(TvdLimiter::Superbee),
        "tvd_muscl" => ConvScheme::Tvd(TvdLimiter::Muscl),
        "tvd_koren" => ConvScheme::Tvd(TvdLimiter::Koren),
        "blended" => ConvScheme::Blended(0.75),
        "high_resolution" => ConvScheme::Tvd(TvdLimiter::Gamma(0.2)),
        "compressive" => ConvScheme::Tvd(TvdLimiter::Compressive(1.5)),
        "bounded_central" => ConvScheme::Tvd(TvdLimiter::BoundedCentral),
        _ => return None,
    })
}

/// Scheme of `solver.convection` with its parameters (`solver.blend_factor`, `solver.high_resolution_beta`,
/// `solver.compressive_k`) from the case, upwind if the name is unknown.
pub fn solver_conv_scheme(case: &Case) -> ConvScheme {
    match get_s(case, "solver.convection").as_str() {
        "blended" => ConvScheme::Blended(get_f(case, "solver.blend_factor")),
        "high_resolution" => ConvScheme::Tvd(TvdLimiter::Gamma(get_f(case, "solver.high_resolution_beta"))),
        "compressive" => ConvScheme::Tvd(TvdLimiter::Compressive(get_f(case, "solver.compressive_k"))),
        name => conv_scheme(name).unwrap_or(ConvScheme::Upwind),
    }
}

/// The gradient options of the energy and scalar diffusion term (ADR 0190 K1, K2): `None` while `solver.gradient_*` all hold
/// their defaults (the plain Laplacian, as before the keys existed), else the library options they name.
pub fn gradient_options(case: &Case) -> Option<rcfd_fv::diffusion::GradientOptions> {
    use rcfd_fv::diffusion::{BoundaryGradient, GradientOptions};
    use rcfd_fv::gradient::Limiter;
    let opts = GradientOptions {
        face_correction: get_b(case, "solver.gradient_face_correction"),
        secondary_limiter: match get_s(case, "solver.gradient_secondary_limiter").as_str() {
            "barth_jespersen" => Some(Limiter::BarthJespersen),
            "venkatakrishnan" => Some(Limiter::Venkatakrishnan(get_f(case, "solver.gradient_limiter_k"))),
            _ => None,
        },
        boundary: match get_s(case, "solver.gradient_boundary").as_str() {
            "corrected" => BoundaryGradient::Corrected,
            "dropped" => BoundaryGradient::Dropped,
            _ => BoundaryGradient::Owner,
        },
    };
    (opts != GradientOptions::default()).then_some(opts)
}

/// The gradient options of the further equation `name` of `solver.gradient_equations` (ADR 0204 K2): the options of
/// [`gradient_options`] when the selector is true, else `None` (the equation's assembly unchanged).
pub fn gradient_selected(case: &Case, name: &str) -> Option<rcfd_fv::diffusion::GradientOptions> {
    if get_b(case, &format!("solver.gradient_equations.{name}")) {
        gradient_options(case)
    } else {
        None
    }
}

/// The selectors of `solver.gradient_equations`, in the order of ADR 0204 K5.
const GRADIENT_EQUATIONS: [&str; 4] = ["momentum", "pressure", "turbulence", "electric_potential"];

/// What the built simulation solves, for the rules of ADR 0204 K5.
struct EquationFacts {
    /// The steady (simple, simplec) or transient (piso, pimple) constant-density kernel solves the flow (not prescribed, not the
    /// fractional step).
    flow_kernel: bool,
    /// A turbulence model is built and the flow is solved.
    turbulence: bool,
    /// `electric.enabled`.
    electric: bool,
}

/// ADR 0204 K5 R5 to R8: the located error of a selector of `solver.gradient_equations` that would act on nothing. Returns
/// whether any selector is true (ADR 0190's R2 and R3 are then not made).
fn check_gradient_equations(
    case: &Case,
    conv: ConvScheme,
    facts: &EquationFacts,
) -> std::result::Result<bool, Vec<Diagnostic>> {
    let on: Vec<&str> = GRADIENT_EQUATIONS
        .into_iter()
        .filter(|n| get_b(case, &format!("solver.gradient_equations.{n}")))
        .collect();
    let Some(first) = on.first() else {
        return Ok(false);
    };
    let path = |n: &str| format!("solver.gradient_equations.{n}");
    // R5: no option to act with (`solver.gradient_limiter_k` alone is not an option)
    if gradient_options(case).is_none() {
        return Err(diag(
            &path(first),
            "selects an equation for the gradient options, but solver.gradient_face_correction, gradient_secondary_limiter and gradient_boundary all hold their defaults; set one of them or remove the selector",
        ));
    }
    // R6: the equation is not solved by a kernel that takes the options
    for n in &on {
        let why = match *n {
            "momentum" | "pressure" if !facts.flow_kernel => Some(format!(
                "the gradient options act on the {} of the steady simple/simplec and the transient piso/pimple kernels (constant density, a solved flow, not time_advance = \"fractional_step\"); this case does not solve it with them",
                if *n == "momentum" { "momentum Laplacian" } else { "pressure equation" }
            )),
            "turbulence" if !facts.turbulence => Some(
                "needs a turbulence model whose transport equations take the gradient options (k_epsilon, k_omega_sst or spalart_allmaras) on a solved flow; this case has none"
                    .to_string(),
            ),
            "electric_potential" if !facts.electric => {
                Some("needs electric.enabled = true (the potential that takes the gradient options)".to_string())
            }
            _ => None,
        };
        if let Some(m) = why {
            return Err(diag(&path(n), m));
        }
    }
    // R7: no explicit non-orthogonal flux to act on
    let correctors = get_i(case, "solver.non_orthogonal_correctors");
    for n in &on {
        let why = match *n {
            "momentum" if !conv.needs_gradient() && correctors == 0 => Some(format!(
                "the momentum Laplacian has no explicit non-orthogonal flux with solver.convection = \"{}\" and non_orthogonal_correctors = 0 (no velocity gradient); use a gradient-based scheme or a non-orthogonal corrector, or remove the selector",
                get_s(case, "solver.convection")
            )),
            "pressure" if correctors == 0 => Some(
                "the pressure equation has an explicit non-orthogonal flux only with solver.non_orthogonal_correctors > 0"
                    .to_string(),
            ),
            "turbulence"
                if !conv_scheme(&get_s(case, "turbulence.convection"))
                    .unwrap_or(ConvScheme::Upwind)
                    .needs_gradient() =>
            {
                Some(format!(
                    "the turbulence transport has no explicit non-orthogonal flux with turbulence.convection = \"{}\" (no cell gradient); use a gradient-based scheme such as linear_upwind",
                    get_s(case, "turbulence.convection")
                ))
            }
            _ => None,
        };
        if let Some(m) = why {
            return Err(diag(&path(n), m));
        }
    }
    // R8: ADR 0193's body-force-weighted gradient already enters the non-orthogonal pressure terms
    if on.contains(&"pressure")
        && pressure_interpolation(case) == rcfd_fv::pressure_interp::PressureInterpolation::BodyForceWeighted
    {
        return Err(diag(
            &path("pressure"),
            "cannot be combined with solver.pressure_interpolation = \"body_force_weighted\", whose own gradient enters the non-orthogonal pressure terms (ADR 0193 V2-c, ADR 0204 Q6)",
        ));
    }
    Ok(true)
}

/// The default of `solver.gradient_limiter_k` (ADR 0190 K1: ADR 0016's option set C2).
const GRADIENT_LIMITER_K_DEFAULT: f64 = 5.0;

/// ADR 0190 K5 R2 to R4: the located error of gradient options that would act on nothing. `takes` is whether the built
/// simulation solves an equation that takes them (an `EnergySolver` energy equation without the phase change, or a swept
/// scalar or species on a solved flow). With a selector of `solver.gradient_equations` (`selected`, checked by
/// [`check_gradient_equations`]) R2 and R3 are not made (ADR 0204 K5).
fn check_gradient_options(
    case: &Case,
    conv: ConvScheme,
    takes: bool,
    selected: bool,
) -> std::result::Result<(), Vec<Diagnostic>> {
    let first = [
        (
            "solver.gradient_face_correction",
            !get_b(case, "solver.gradient_face_correction"),
        ),
        (
            "solver.gradient_secondary_limiter",
            get_s(case, "solver.gradient_secondary_limiter") == "none",
        ),
        (
            "solver.gradient_boundary",
            get_s(case, "solver.gradient_boundary") == "owner",
        ),
    ]
    .into_iter()
    .find(|(_, default)| !default)
    .map(|(path, _)| path)
    .filter(|_| !selected);
    if let Some(path) = first {
        if !conv.needs_gradient() {
            return Err(diag(
                path,
                format!(
                    "the gradient options act on the explicit non-orthogonal flux of the diffusion term, which solver.convection = \"{}\" does not compute (no cell gradient); use a gradient-based scheme such as linear_upwind or a tvd scheme, or leave the option at its default",
                    get_s(case, "solver.convection")
                ),
            ));
        }
        if !takes {
            return Err(diag(
                path,
                "the gradient options act on the diffusion term of the energy equation of the incompressible constant-density solvers (not with phase_change) and of the scalars and species swept on a solved flow; this case solves none of them",
            ));
        }
    }
    let k = get_f(case, "solver.gradient_limiter_k");
    if k != GRADIENT_LIMITER_K_DEFAULT && get_s(case, "solver.gradient_secondary_limiter") != "venkatakrishnan" {
        return Err(diag(
            "solver.gradient_limiter_k",
            format!("has no effect unless solver.gradient_secondary_limiter = \"venkatakrishnan\" (got {k}); remove it or select that limiter"),
        ));
    }
    Ok(())
}

/// The pressure-interpolation variant of the steady kernel named by `solver.pressure_interpolation` (ADR 0193 K2).
pub fn pressure_interpolation(case: &Case) -> rcfd_fv::pressure_interp::PressureInterpolation {
    use rcfd_fv::pressure_interp::PressureInterpolation;
    match get_s(case, "solver.pressure_interpolation").as_str() {
        "skew_corrected" => PressureInterpolation::SkewCorrected,
        "body_force_weighted" => PressureInterpolation::BodyForceWeighted,
        _ => PressureInterpolation::Linear,
    }
}

/// ADR 0193 K3 R2 to R4: the located error of a pressure-interpolation variant that no kernel takes (`steady`: the built engine is
/// the steady constant-density kernel and the flow is solved), that has no body force to weight with (`body`: the steady kernel can
/// receive one), or that meets the kernel's own wall-pressure treatment of the trapezoid sources (`trapezoid`).
fn check_pressure_interpolation(
    case: &Case,
    steady: bool,
    body: bool,
    trapezoid: bool,
) -> std::result::Result<(), Vec<Diagnostic>> {
    const KEY: &str = "solver.pressure_interpolation";
    let v = get_s(case, KEY);
    if v == "linear" {
        return Ok(());
    }
    if !steady {
        return Err(diag(
            KEY,
            format!("\"{v}\" acts on the steady incompressible constant-density solver (solver.algorithm = \"simple\" or \"simplec\", the flow solved); this case does not run it (coupled, piso, pimple, compressible, variable density, VOF or frozen_flow)"),
        ));
    }
    if v == "body_force_weighted" && !body {
        return Err(diag(
            KEY,
            "body_force_weighted weights the face pressures with the body force, and this case has none (physics.body_force, Boussinesq buoyancy with gravity, a momentum UDF, a source other than porous, solver.bulk_velocity or two-way particles); use linear",
        ));
    }
    if v == "body_force_weighted" && trapezoid {
        return Err(diag(
            KEY,
            "body_force_weighted is not available with rotating_frame, acceleration, actuator_disk or lorentz sources, whose wall pressure the solver sets by its own construction (ADR 0071, ADR 0193 Q3)",
        ));
    }
    Ok(())
}

/// Time scheme of `solver.time_scheme`.
pub fn solver_time_scheme(case: &Case) -> TimeScheme {
    match get_s(case, "solver.time_scheme").as_str() {
        "bdf2" => TimeScheme::Bdf2,
        "bdf2_bounded" => TimeScheme::Bdf2Bounded,
        _ => TimeScheme::ImplicitEuler,
    }
}

/// y grading from the boundary-layer inflation settings (`mesh.wall_layers`), or `None` when off.
fn wall_layer_grading(case: &Case) -> std::result::Result<Option<Grading>, Vec<Diagnostic>> {
    let layers = get_i(case, "mesh.wall_layers").max(0) as usize;
    if layers == 0 {
        return Ok(None);
    }
    let mut first = get_f(case, "mesh.first_layer_height");
    if first <= 0.0 {
        let yp = get_f(case, "mesh.target_y_plus");
        if yp <= 0.0 {
            return Err(diag(
                "mesh.wall_layers",
                "wall layers need mesh.first_layer_height > 0 or mesh.target_y_plus > 0",
            ));
        }
        let nu = get_f(case, "physics.nu");
        if nu <= 0.0 {
            return Err(diag("physics.nu", "mesh.target_y_plus needs a positive physics.nu"));
        }
        let mut ut = get_f(case, "mesh.layer_u_tau");
        if ut <= 0.0 {
            let (u, x) = (
                get_f(case, "mesh.layer_reference_velocity"),
                get_f(case, "mesh.layer_reference_length"),
            );
            if u <= 0.0 || x <= 0.0 {
                return Err(diag(
                    "mesh.target_y_plus",
                    "set mesh.layer_u_tau, or mesh.layer_reference_velocity and mesh.layer_reference_length, to turn a target y+ into a first layer height",
                ));
            }
            ut = rcfd_mesh::layers::flat_plate_u_tau(u, nu, x);
        }
        first = rcfd_mesh::layers::first_cell_height_from_y_plus(yp, ut, nu);
    }
    let both = get_s(case, "mesh.layer_walls") != "lower";
    let ny = get_i(case, "mesh.ny").max(1) as usize;
    let g = Grading::WallLayers {
        first,
        growth: get_f(case, "mesh.layer_growth"),
        layers,
        both,
    };
    // reject impossible layer stacks with a located message instead of a mesh error
    gen::axis_coords(ny, get_f(case, "mesh.ly"), g).map_err(|e| diag("mesh.wall_layers", e.to_string()))?;
    Ok(Some(g))
}

/// Reject mesh options the chosen generator does not apply (instead of silently ignoring them).
fn check_mesh_options(case: &Case, generator: &str) -> std::result::Result<(), Vec<Diagnostic>> {
    let mut out = Vec::new();
    let mut bad = |path: &str, what: &str| {
        out.push(
            diag(
                path,
                format!("mesh.generator = \"{generator}\" does not use {what}; remove it"),
            )
            .remove(0),
        );
    };
    if get_i(case, "mesh.wall_layers") > 0 && !matches!(generator, "box_2d" | "channel_2d") {
        bad(
            "mesh.wall_layers",
            "boundary-layer inflation (box_2d and channel_2d only)",
        );
    }
    let graded = (get_f(case, "mesh.grading") - 1.0).abs() > 1e-12;
    if graded && matches!(generator, "cavity_2d" | "wedge_2d" | "nozzle_2d" | "box_3d") {
        bad("mesh.grading", "grading");
    }
    if generator != "pipe_sweep" {
        if get_b(case, "mesh.periodic_z") {
            bad("mesh.periodic_z", "a periodic z pair (pipe_sweep only)");
        }
        if (get_f(case, "mesh.core_fraction") - 0.5).abs() > 1e-12 {
            bad("mesh.core_fraction", "a cross-section core (pipe_sweep only)");
        }
    }
    if !matches!(
        generator,
        "annulus_3d_cylindrical_interface" | "annulus_3d_sector_cylindrical_interface"
    ) {
        if get_f(case, "mesh.r_interface") != 0.0 {
            bad(
                "mesh.r_interface",
                "an interface radius (annulus_3d_cylindrical_interface only)",
            );
        }
        if get_b(case, "mesh.isotropic_interface") {
            bad(
                "mesh.isotropic_interface",
                "interface-layer sizing (annulus_3d_cylindrical_interface only)",
            );
        }
    }
    if !matches!(
        generator,
        "annulus_3d_sector" | "annulus_3d_sector_cylindrical_interface"
    ) && get_f(case, "mesh.sector_angle") != 0.0
    {
        bad("mesh.sector_angle", "a sector angle (annulus_3d_sector only)");
    }
    if generator != "box_2d" {
        for p in ["mesh.periodic_x", "mesh.periodic_y"] {
            if get_b(case, p) {
                bad(p, "periodic pairs (box_2d only)");
            }
        }
    }
    if out.is_empty() {
        Ok(())
    } else {
        Err(out)
    }
}

/// Rotor block `r_in..r_interface` (cell zone `rotor`) and stator block `r_interface..r_out` joined on the cylinder
/// `r = r_interface` (F-126, ADR 0112), rejected before the run when the interface faces are too non-orthogonal.
fn cylindrical_interface_mesh(
    case: &Case,
    nx: usize,
    ny: usize,
    grading: f64,
) -> std::result::Result<Mesh, Vec<Diagnostic>> {
    use rcfd_mesh::non_conformal as nc;
    let me = |e: Error| diag("mesh", e.to_string());
    let (a, b) = cylindrical_interface_blocks(case, nx, ny, grading, None)?;
    let (mut m, rep) =
        nc::join_non_conformal_cylindrical(&a, "outer", &b, "inner", [0.0; 3], [0.0, 0.0, 1.0], 1e-8).map_err(me)?;
    m.add_cell_zone("rotor", (0..rep.b_cell_offset).collect()).map_err(me)?;
    let q = nc::interface_non_orthogonality(
        &m,
        &rep.interface_faces,
        nc::CYLINDRICAL_INTERFACE_MAX_NON_ORTHOGONALITY_DEG,
    )
    .map_err(me)?;
    if q.exceeds {
        return Err(diag(
            "mesh.r_interface",
            format!("{}; mesh.isotropic_interface = true sizes them", q.message()),
        ));
    }
    Ok(m)
}

/// The rotor and stator blocks of `annulus_3d_cylindrical_interface` (the part of `cylindrical_interface_mesh` before the
/// join; F-303, ADR 0637 D2 builds the sliding interface from them); with `sector = Some(angle)` the sectors of that angle
/// of `annulus_3d_sector_cylindrical_interface` (F-711, ADR 0646 G1). `None` makes the calls of the full annulus.
fn cylindrical_interface_blocks(
    case: &Case,
    nx: usize,
    ny: usize,
    grading: f64,
    sector: Option<f64>,
) -> std::result::Result<(Mesh, Mesh), Vec<Diagnostic>> {
    use rcfd_mesh::non_conformal as nc;
    let me = |e: Error| diag("mesh", e.to_string());
    let (r_in, r_if, r_out, lz) = (
        get_f(case, "mesh.r_in"),
        get_f(case, "mesh.r_interface"),
        get_f(case, "mesh.r_out"),
        get_f(case, "mesh.lz"),
    );
    if !(r_in < r_if && r_if < r_out) {
        return Err(diag(
            "mesh.r_interface",
            format!("r_interface = {r_if} must lie strictly between r_in = {r_in} and r_out = {r_out}"),
        ));
    }
    let pick = |key: &str, same: usize| match get_i(case, key) {
        0 => same,
        n => n as usize,
    };
    let nz = get_i(case, "mesh.nz").max(1) as usize;
    let (nxr, nyr, nzr) = (
        pick("mesh.nx_right", nx),
        pick("mesh.ny_right", ny),
        pick("mesh.nz_right", nz),
    );
    let graded = (grading - 1.0).abs() > 1e-12;
    let (ga, gb) = if get_b(case, "mesh.isotropic_interface") {
        if graded {
            return Err(diag(
                "mesh.grading",
                "mesh.isotropic_interface = true sets the grading of both blocks; remove mesh.grading",
            ));
        }
        let span = sector.unwrap_or(2.0 * std::f64::consts::PI);
        let h = nc::cylindrical_interface_layer_size(r_if, span, [nx, nxr], lz, [nz, nzr], 45.0);
        if h == 0.0 {
            (Grading::Uniform, Grading::Uniform) // conformal pair: no offset to compensate
        } else {
            let fit = |n: usize, len: f64| {
                gen::expansion_for_end_cell(n, len, h).map_err(|e| {
                    diag(
                        "mesh.isotropic_interface",
                        format!("{e}: the near-isotropic interface cells (radial size {h:.4e}) need a thicker block, more radial cells or more cells around / axially"),
                    )
                })
            };
            (
                Grading::Expansion(fit(ny, r_if - r_in)?),
                Grading::Expansion(1.0 / fit(nyr, r_out - r_if)?),
            )
        }
    } else if graded {
        (Grading::Expansion(grading), Grading::Expansion(1.0 / grading))
    } else {
        (Grading::Uniform, Grading::Uniform)
    };
    if let Some(angle) = sector {
        let a = gen::annulus_3d_sector(nx, ny, nz, r_in, r_if, lz, angle, ga).map_err(me)?;
        let b = gen::annulus_3d_sector(nxr, nyr, nzr, r_if, r_out, lz, angle, gb).map_err(me)?;
        return Ok((a, b));
    }
    let a = gen::annulus_3d(nx, ny, nz, r_in, r_if, lz, 0.0, ga).map_err(me)?;
    let b = gen::annulus_3d(nxr, nyr, nzr, r_if, r_out, lz, 0.0, gb).map_err(me)?;
    Ok((a, b))
}

/// The sector angle (radians) of `annulus_3d_sector_cylindrical_interface` (F-711, ADR 0646 G1): `0 < sector_angle < 180`
/// degrees (the open interval of the periodic join).
fn sector_interface_angle(case: &Case) -> std::result::Result<f64, Vec<Diagnostic>> {
    let deg = get_f(case, "mesh.sector_angle");
    if !(deg > 0.0 && deg < 180.0) {
        return Err(diag(
            "mesh.sector_angle",
            format!("annulus_3d_sector_cylindrical_interface needs 0 < sector_angle < 180 degrees (got {deg})"),
        ));
    }
    Ok(deg.to_radians())
}

/// The sector pair of `annulus_3d_sector_cylindrical_interface` (F-711, ADR 0646 G1): the rotor sector `r_in..r_interface`
/// and the stator sector `r_interface..r_out` of one pitch, about `+z` through the origin.
fn sector_interface_pair(
    case: &Case,
    nx: usize,
    ny: usize,
    grading: f64,
) -> std::result::Result<rcfd_mesh::sliding_periodic::PeriodicSlidingInterface, Vec<Diagnostic>> {
    let angle = sector_interface_angle(case)?;
    let (a, b) = cylindrical_interface_blocks(case, nx, ny, grading, Some(angle))?;
    rcfd_mesh::sliding_periodic::PeriodicSlidingInterface::sector(
        a,
        "outer",
        b,
        "inner",
        [0.0; 3],
        [0.0, 0.0, 1.0],
        angle,
        1e-8,
    )
    .map_err(|e| diag("mesh", e.to_string()))
}

/// The zone `rotor` (the first `n_rotor` cells) and the pre-flight of ADR 0112 on the direct interface faces `faces` of a
/// joined sector mesh (F-711, ADR 0646 G1); the worst non-orthogonality in degrees.
pub(crate) fn sector_interface_finish(
    m: &mut Mesh,
    n_rotor: usize,
    faces: &[usize],
) -> std::result::Result<f64, Vec<Diagnostic>> {
    use rcfd_mesh::non_conformal as nc;
    let me = |e: Error| diag("mesh", e.to_string());
    m.add_cell_zone("rotor", (0..n_rotor).collect()).map_err(me)?;
    let q =
        nc::interface_non_orthogonality(m, faces, nc::CYLINDRICAL_INTERFACE_MAX_NON_ORTHOGONALITY_DEG).map_err(me)?;
    if q.exceeds {
        return Err(diag(
            "mesh.r_interface",
            format!("{}; mesh.isotropic_interface = true sizes them", q.message()),
        ));
    }
    Ok(q.worst_deg)
}

/// The frozen sector join of `annulus_3d_sector_cylindrical_interface` (F-711, ADR 0646 G1): the pair at offset 0 with the
/// zone `rotor` and the pre-flight.
fn sector_interface_mesh(
    case: &Case,
    nx: usize,
    ny: usize,
    grading: f64,
) -> std::result::Result<Mesh, Vec<Diagnostic>> {
    let iface = sector_interface_pair(case, nx, ny, grading)?;
    let j = iface.mesh_at(0.0).map_err(|e| diag("mesh", e.to_string()))?;
    let mut m = j.mesh;
    sector_interface_finish(&mut m, iface.n_rotor_cells(), &j.report.join.interface_faces)?;
    Ok(m)
}

/// The blocks of `annulus_3d_cylindrical_interface` as `build_mesh` reads the case (its generator checks first), for the
/// sliding interface of `[mesh.sliding]` (F-303, ADR 0637 D2).
fn sliding_blocks(case: &Case) -> std::result::Result<(Mesh, Mesh), Vec<Diagnostic>> {
    check_mesh_options(case, &get_s(case, "mesh.generator"))?;
    let (nx, ny) = (get_i(case, "mesh.nx") as usize, get_i(case, "mesh.ny") as usize);
    cylindrical_interface_blocks(case, nx, ny, get_f(case, "mesh.grading"), None)
}

/// The sector pair of `annulus_3d_sector_cylindrical_interface` as `build_mesh` reads the case (its generator checks first),
/// for the periodic sliding of `[mesh.sliding]` (F-711, ADR 0646 P1).
fn sliding_sector_pair(
    case: &Case,
) -> std::result::Result<rcfd_mesh::sliding_periodic::PeriodicSlidingInterface, Vec<Diagnostic>> {
    check_mesh_options(case, &get_s(case, "mesh.generator"))?;
    let (nx, ny) = (get_i(case, "mesh.nx") as usize, get_i(case, "mesh.ny") as usize);
    sector_interface_pair(case, nx, ny, get_f(case, "mesh.grading"))
}

/// Build the mesh described by the case: the mesh file (scaled by `mesh.scale`) or the generator's mesh, without the cells
/// of the zones of `[mesh.exclude]` (F-1119, ADR 1281), then the case's `[mesh.transform]` (ADR 0155; without one, or with
/// an angle of 0, the mesh is exactly the one built).
pub fn build_mesh(case: &Case) -> std::result::Result<Mesh, Vec<Diagnostic>> {
    cancel::point();
    let mesh = crate::mesh_exclude::apply(case, build_untransformed_mesh(case)?)?;
    cancel::point();
    crate::mesh_transform::apply(case, mesh)
}

/// True for a file whose first bytes are the netCDF magic `CDF` (F-1127, ADR 0958 D1); false where it cannot be read.
fn starts_with_netcdf_magic(path: &Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 3];
    std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut head))
        .is_ok()
        && &head == b"CDF"
}

/// F-1137 (ADR 0962 D1): a CalculiX deck is a file with the extension `.inp` (any letter case) whose first byte that is
/// not ASCII whitespace is `*` (a keyword line or a `**` comment). Every such file is refused by the Fluent and Gmsh
/// readers, so no file they read changes reader.
fn is_calculix_deck(path: &Path) -> bool {
    use std::io::Read;
    if !rcfd_io::calculix::claims(path) {
        return false;
    }
    let Ok(f) = std::fs::File::open(path) else {
        return false;
    };
    let first = std::io::BufReader::new(f)
        .bytes()
        .map_while(std::result::Result::ok)
        .find(|b| !b.is_ascii_whitespace());
    first == Some(b'*')
}

/// F-1139 (ADR 0964 D1): a netCDF-4 Exodus file, named `.exo` or `.e` (any letter case) with the 8 bytes of the HDF5
/// signature at byte 0; the Exodus reader refuses it naming ADR 0048 D7. Every such file is refused by the Fluent reader
/// today, so no file read today changes reader.
fn is_hdf5_exodus(path: &Path) -> bool {
    use std::io::Read;
    let named = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| rcfd_io::exodus::EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)));
    let mut head = [0u8; 8];
    named
        && std::fs::File::open(path)
            .and_then(|mut f| f.read_exact(&mut head))
            .is_ok()
        && head == rcfd_io::exodus::HDF5_SIGNATURE
}

/// F-1232 (ADR 1242 D2): a `.cgns` file with the HDF5 signature goes to the CGNS reader; the Fluent and Gmsh readers,
/// which take every other file as before, refuse each such file.
fn read_cgns_or_msh(path: &Path) -> rcfd_core::Result<Mesh> {
    if rcfd_io::cgns::claims_file(path) {
        rcfd_io::cgns::read_file(path)
    } else {
        rcfd_io::read_msh_file(path)
    }
}

/// The topology of a case's mesh file where its read fails `Mesh::validate` (F-1248, ADR 1298 amendment 1): the file read
/// once more, by the tests of `build_untransformed_mesh` in their order; `None` where the read fails otherwise or succeeds.
/// It serves a solid case too, whose readers build from the same cells.
pub(crate) fn failed_topology(path: &Path) -> Option<rcfd_mesh::mesh::MeshTopology> {
    let mut failed = None;
    let kept = &mut failed;
    // the refusal itself is the build's to report
    let _ = if path.is_dir() {
        rcfd_io::openfoam::read_dir_keeping(path, kept).is_ok()
    } else if rcfd_io::recipe::is_recipe(path) {
        rcfd_io::recipe::build_file_keeping(path, kept).is_ok()
    } else if rcfd_io::native_mesh::has_magic(path) {
        rcfd_io::native_mesh::read_file_keeping(path, kept).is_ok()
    } else if starts_with_netcdf_magic(path) {
        rcfd_io::exodus::read_file_keeping(path, kept).is_ok()
    } else if is_calculix_deck(path) {
        rcfd_io::calculix::read_file_keeping(path, kept).is_ok()
    } else if rcfd_io::cgns::claims_file(path) {
        rcfd_io::cgns::read_file_keeping(path, kept).is_ok()
    } else {
        rcfd_io::read_msh_keeping(path, kept).is_ok()
    };
    failed
}

/// What a case does to the mesh of its file after it is read (split out of [`build_untransformed_mesh`] for F-1099,
/// ADR 1343 D3): the scale, the periodic pairs, the interfaces.
pub(crate) fn finish_file_mesh(case: &Case, mesh: Mesh) -> std::result::Result<Mesh, Vec<Diagnostic>> {
    let s = get_f(case, "mesh.scale");
    let mesh = if (s - 1.0).abs() > 1e-15 {
        gen::warp(&mesh, |p| vec3::scale(p, s)).map_err(|e| diag("mesh", e.to_string()))?
    } else {
        mesh
    };
    // F-1029 (ADR 1021 D4): the pairs of `mesh.periodic_pairs`, after the scale; without the table the mesh as read
    // F-1030 (ADR 1111 D3): then the joins of `mesh.interfaces`; without the table the mesh unchanged
    crate::periodic_pairs::apply(case, mesh).and_then(|m| crate::mesh_interfaces::apply(case, m))
}

/// The mesh of the case before its transform (the whole of `build_mesh` before ADR 0155).
pub(crate) fn build_untransformed_mesh(case: &Case) -> std::result::Result<Mesh, Vec<Diagnostic>> {
    let me = |e: Error| diag("mesh", e.to_string());
    if get_s(case, "mesh.source") == "file" {
        let file = get_s(case, "mesh.file");
        let path = if Path::new(&file).is_absolute() {
            PathBuf::from(&file)
        } else {
            case.base_dir.join(&file)
        };
        let mesh = if path.is_dir() {
            rcfd_io::openfoam::read_dir(&path)
        } else if rcfd_io::recipe::is_recipe(&path) {
            // F-1027 (ADR 0946 D5): a mesh recipe, recognised by its name `*.recipe.json`; its source is read and its
            // steps applied. Any other file takes the readers below unchanged. The message names the recipe and the place.
            Ok(rcfd_io::recipe::build_file(&path).map_err(|e| diag("mesh.file", e.to_string()))?)
        } else if rcfd_io::native_mesh::has_magic(&path) {
            // F-1087 (ADR 0944 D6): a native mesh file, recognised by the container magic before the Fluent and Gmsh
            // dispatch; any other file takes the reader below unchanged.
            // The reader's messages already name the file.
            Ok(rcfd_io::native_mesh::read_file(&path)
                .and_then(|nm| {
                    nm.mesh.ok_or_else(|| {
                        Error::Io(format!(
                            "{}: the native mesh file holds no finite-volume mesh (section 'fv/mesh')",
                            path.display()
                        ))
                    })
                })
                .map_err(|e| diag("mesh.file", e.to_string()))?)
        } else if starts_with_netcdf_magic(&path) {
            // F-1127 (ADR 0958 D3): an Exodus II file, recognised by the netCDF magic `CDF` before the Fluent and Gmsh
            // dispatch, which refuse every such file; any other file takes the reader below unchanged.
            rcfd_io::exodus::read_file(&path)
        } else if is_calculix_deck(&path) {
            // F-1137 (ADR 0962 D3): a CalculiX deck, in the dispatch F-1127 adds for Exodus; any other file takes the
            // reader below unchanged.
            rcfd_io::calculix::read_file(&path)
        } else if is_hdf5_exodus(&path) {
            // F-1139 (ADR 0964 D3): a netCDF-4 Exodus file goes to the Exodus reader, whose refusal names ADR 0048 D7.
            rcfd_io::exodus::read_file(&path)
        } else {
            read_cgns_or_msh(&path)
        }
        .map_err(|e| diag("mesh.file", format!("{}: {e}", path.display())))?;
        return finish_file_mesh(case, mesh);
    }
    let (nx, ny) = (get_i(case, "mesh.nx") as usize, get_i(case, "mesh.ny") as usize);
    let (lx, ly, depth) = (
        get_f(case, "mesh.lx"),
        get_f(case, "mesh.ly"),
        get_f(case, "mesh.depth"),
    );
    let grading = get_f(case, "mesh.grading");
    check_mesh_options(case, &get_s(case, "mesh.generator"))?;
    match get_s(case, "mesh.generator").as_str() {
        "cavity_2d" => gen::cavity_2d_rect(nx, ny, lx, ly).map_err(me),
        "box_2d" => {
            // grading != 1 clusters cells towards both walls of each direction (symmetric grading)
            let g = if (grading - 1.0).abs() < 1e-12 {
                Grading::Uniform
            } else {
                Grading::Symmetric(grading)
            };
            let gy = wall_layer_grading(case)?.unwrap_or(g);
            gen::box_2d_graded(
                nx,
                ny,
                lx,
                ly,
                [g, gy],
                get_b(case, "mesh.periodic_x"),
                get_b(case, "mesh.periodic_y"),
            )
            .map_err(me)
        }
        "channel_2d" => {
            let gy = if (grading - 1.0).abs() < 1e-12 {
                Grading::Uniform
            } else {
                Grading::Symmetric(grading)
            };
            let gy = wall_layer_grading(case)?.unwrap_or(gy);
            gen::channel(
                [nx, ny, 1],
                [lx, ly, depth],
                [Grading::Uniform, gy, Grading::Uniform],
                true,
            )
            .map_err(me)
        }
        "channel_2d_interface" => {
            // two channel blocks meeting at x = lx/2 through a non-conformal interface (F-114)
            let (nxr, nyr) = (
                get_i(case, "mesh.nx_right") as usize,
                get_i(case, "mesh.ny_right") as usize,
            );
            let (nxr, nyr) = (if nxr == 0 { nx } else { nxr }, if nyr == 0 { ny } else { nyr });
            let gy = if (grading - 1.0).abs() < 1e-12 {
                Grading::Uniform
            } else {
                Grading::Symmetric(grading)
            };
            let half = 0.5 * lx;
            let block = |nx: usize, ny: usize, x0: f64| {
                let m = gen::channel(
                    [nx, ny, 1],
                    [half, ly, depth],
                    [Grading::Uniform, gy, Grading::Uniform],
                    true,
                )?;
                gen::warp(&m, |p| [p[0] + x0, p[1], p[2]])
            };
            let (a, b) = (block(nx, ny, 0.0).map_err(me)?, block(nxr, nyr, half).map_err(me)?);
            rcfd_mesh::non_conformal::join_non_conformal(&a, "outlet", &b, "inlet", 1e-8)
                .map(|(m, _)| m)
                .map_err(me)
        }
        "wedge_2d" => {
            // box_2d whose lower wall turns upward by ramp_angle at ramp_start (the top boundary stays flat)
            let base = gen::box_2d(nx, ny, lx, ly, false, false).map_err(me)?;
            let (x0, th) = (
                get_f(case, "mesh.ramp_start"),
                get_f(case, "mesh.ramp_angle").to_radians(),
            );
            gen::warp(&base, |p| {
                let rise = (p[0] - x0).max(0.0) * th.tan();
                [p[0], p[1] + rise * (1.0 - p[1] / ly), p[2]]
            })
            .map_err(me)
        }
        "nozzle_2d" => {
            // upper half of a converging-diverging duct: cosine wall from the inlet half-height ly through the
            // throat half-height to the exit half-height (the flat-top box_2d scaled in y)
            let ht = get_f(case, "mesh.throat_height");
            let he = Some(get_f(case, "mesh.exit_height")).filter(|h| *h > 0.0).unwrap_or(ly);
            let base = gen::box_2d(nx, ny, lx, 1.0, false, false).map_err(me)?;
            gen::warp(&base, |p| {
                let s = p[0] / lx;
                let h_end = if s <= 0.5 { ly } else { he };
                let h = ht + (h_end - ht) * (1.0 + (2.0 * std::f64::consts::PI * s).cos()) / 2.0;
                [p[0], p[1] * h, p[2]]
            })
            .map_err(me)
        }
        "annulus_3d" | "annulus_3d_interface" | "annulus_3d_stage" => {
            // cylindrical annulus about z (F-031 MRF); the interface variant joins two blocks at z = lz/2; the stage
            // variant (F-126, ADR 0059) leaves them unconnected for a mixing plane
            let g = if (grading - 1.0).abs() < 1e-12 {
                Grading::Uniform
            } else {
                Grading::Expansion(grading)
            };
            let (r_in, r_out, lz) = (
                get_f(case, "mesh.r_in"),
                get_f(case, "mesh.r_out"),
                get_f(case, "mesh.lz"),
            );
            let nz = get_i(case, "mesh.nz").max(1) as usize;
            if get_s(case, "mesh.generator") == "annulus_3d" {
                gen::annulus_3d(nx, ny, nz, r_in, r_out, lz, 0.0, g).map_err(me)
            } else if get_s(case, "mesh.generator") == "annulus_3d_stage" {
                let pick = |key: &str, same: usize| match get_i(case, key) {
                    0 => same,
                    n => n as usize,
                };
                gen::annulus_3d_stage(
                    nx,
                    ny,
                    nz,
                    pick("mesh.nx_right", nx),
                    pick("mesh.ny_right", ny),
                    pick("mesh.nz_right", nz),
                    r_in,
                    r_out,
                    lz,
                    g,
                )
                .map_err(me)
            } else {
                let (nyr, nzr) = (
                    get_i(case, "mesh.ny_right") as usize,
                    get_i(case, "mesh.nz_right") as usize,
                );
                let (nyr, nzr) = (if nyr == 0 { ny } else { nyr }, if nzr == 0 { nz } else { nzr });
                let half = 0.5 * lz;
                let a = gen::annulus_3d(nx, ny, nz, r_in, r_out, half, 0.0, g).map_err(me)?;
                let b = gen::annulus_3d(nx, nyr, nzr, r_in, r_out, half, half, g).map_err(me)?;
                rcfd_mesh::non_conformal::join_non_conformal(&a, "zmax", &b, "zmin", 1e-8)
                    .map(|(m, _)| m)
                    .map_err(me)
            }
        }
        "annulus_3d_cylindrical_interface" => cylindrical_interface_mesh(case, nx, ny, grading),
        "annulus_3d_sector_cylindrical_interface" => sector_interface_mesh(case, nx, ny, grading),
        "annulus_3d_sector" => {
            // annulus_3d cut to a rotationally cyclic sector with planar faces (ADR 0116)
            let (r_in, r_out, angle) = (
                get_f(case, "mesh.r_in"),
                get_f(case, "mesh.r_out"),
                get_f(case, "mesh.sector_angle"),
            );
            if r_out <= r_in {
                return Err(diag(
                    "mesh.r_out",
                    format!("annulus_3d_sector needs r_out > r_in (r_in = {r_in}, r_out = {r_out})"),
                ));
            }
            if !(angle > 0.0 && angle < 360.0) {
                return Err(diag(
                    "mesh.sector_angle",
                    format!("annulus_3d_sector needs 0 < sector_angle < 360 degrees (got {angle})"),
                ));
            }
            let g = if (grading - 1.0).abs() < 1e-12 {
                Grading::Uniform
            } else {
                Grading::Expansion(grading)
            };
            let nz = get_i(case, "mesh.nz").max(1) as usize;
            gen::annulus_3d_sector(nx, ny, nz, r_in, r_out, get_f(case, "mesh.lz"), angle.to_radians(), g).map_err(me)
        }
        "pipe_sweep" => {
            // all-hex circular pipe along z: multizone O-grid + core disc swept in nz layers (F-235, ADR 0047)
            for (path, v) in [
                ("mesh.nx", nx as i64),
                ("mesh.ny", ny as i64),
                ("mesh.nz", get_i(case, "mesh.nz")),
            ] {
                if v < 1 {
                    return Err(diag(path, "pipe_sweep needs at least one cell in this direction"));
                }
            }
            let g = if (grading - 1.0).abs() < 1e-12 {
                Grading::Uniform
            } else {
                Grading::Expansion(grading)
            };
            rcfd_mesh::sweep::pipe_mesh(
                nx,
                ny,
                get_i(case, "mesh.nz") as usize,
                get_f(case, "mesh.r_out"),
                get_f(case, "mesh.lz"),
                get_f(case, "mesh.core_fraction"),
                g,
                get_b(case, "mesh.periodic_z"),
            )
            .map_err(me)
        }
        "axial_fan_sector" => crate::fan_case::build(case),
        // F-259, ADR 0191 W3: the uniform six-patch box of `rcfd_mesh::gen::box_mesh`, the mesh of a layered piston
        // ADR 0257 D2: with `[mesh.box_3d] section = "rectangles"` or `"triangles"`, the mesh of the extruded layer stack
        // F-305, ADR 1165 D2: with `[dynamic_mesh.remeshing]`, the tetrahedral mesh of the box
        "box_3d" if crate::dynmesh::remeshing_written(case) => match crate::dynmesh::remesher(case)? {
            Some(r) => r.mesh().map_err(me),
            None => Err(diag("dynamic_mesh.remeshing", "no remesher")),
        },
        "box_3d" => match crate::dynmesh::extruded_stack(case)? {
            Some(stack) => stack.mesh().map_err(me),
            None => gen::box_mesh(
                [nx, ny, get_i(case, "mesh.nz").max(1) as usize],
                [lx, ly, get_f(case, "mesh.lz")],
                [Grading::Uniform; 3],
            )
            .map_err(me),
        },
        "cylinder_ogrid" => {
            let g = if (grading - 1.0).abs() < 1e-12 {
                Grading::Uniform
            } else {
                Grading::Expansion(grading)
            };
            gen::cylinder_ogrid(nx, ny, get_f(case, "mesh.r_in"), get_f(case, "mesh.r_out"), g, depth).map_err(me)
        }
        other => Err(diag("mesh.generator", format!("unknown generator '{other}'"))),
    }
}

/// What a report computes.
#[derive(Debug, Clone, PartialEq)]
pub enum ReportKind {
    /// Force of the fluid on a patch along `direction`.
    Force,
    /// Moment about `origin` along the axis `direction`.
    Moment,
    /// Force coefficient along `direction`.
    ForceCoefficient,
    /// Volume average of a field.
    VolumeAverage,
    /// Volume integral of a field.
    VolumeIntegral,
    /// Area average of a field over a patch.
    AreaAverage,
    /// Area integral of a field over a patch.
    AreaIntegral,
    /// Mass flow out of the domain through a patch.
    MassFlow,
    /// Conductive heat flow out of the domain through a patch.
    HeatFlow,
    /// Value at a point (nearest cell centre).
    Probe,
    /// Minimum of a field.
    Minimum,
    /// Maximum of a field.
    Maximum,
    /// Expression of other reports (evaluated after all other reports).
    Expression,
    /// Wall y+ statistic over a wall patch (k-epsilon runs).
    YPlus,
    /// Net outflow of a passive scalar or species through a patch (conservation imbalance without a patch).
    ScalarFlux,
    /// Volume average of a passive scalar or species.
    ScalarAverage,
    /// Volume-weighted standard deviation of a field (ADR 0048).
    VolumeStd,
    /// Area-weighted standard deviation of a field over a patch (ADR 0048).
    AreaStd,
    /// Flux-weighted average of a field over a patch (ADR 0048).
    MassWeightedAverage,
    /// Smallest face value of a field on a patch (ADR 0048).
    AreaMin,
    /// Largest face value of a field on a patch (ADR 0048).
    AreaMax,
    /// Net momentum flux through a patch along `direction` (ADR 0048).
    VectorFlux,
    /// Largest swirl about the axis `direction` through `origin` over a cell zone (F-1203, ADR 1155).
    SwirlMax,
    /// Discharge coefficient of the mass flow through a patch (F-1499, ADR 1624).
    DischargeCoefficient,
    /// Flow coefficient of the mass flow through a patch (F-1499, ADR 1624).
    FlowCoefficient,
    /// Angular momentum of the gas about an axis, or its ratio to a body turning at a reference speed (F-1499, ADR 1624).
    AngularMomentum,
    /// Mean of a field over the volume, weighted by the mass of the cells (F-1605, ADR 1690).
    MassAverage,
}

/// A report definition read from the settings tree.
#[derive(Debug, Clone)]
pub struct ReportDef {
    /// Report name (key in `reports`).
    pub name: String,
    /// Kind.
    pub kind: ReportKind,
    /// Patch name.
    pub patch: String,
    /// Field name.
    pub field: String,
    /// `total`, `pressure` or `viscous`.
    pub component: String,
    /// Direction or axis.
    pub direction: Vec3,
    /// Moment origin.
    pub origin: Vec3,
    /// Probe point.
    pub point: Vec3,
    /// Reference area.
    pub a_ref: f64,
    /// Reference velocity.
    pub u_ref: f64,
    /// Reference length.
    pub l_ref: f64,
    /// Thermal conductivity.
    pub conductivity: f64,
    /// Expression source (`type = expression`).
    pub expression: String,
    /// Unit label of an expression report (its dimension, set when compiled).
    pub expr_unit: String,
    /// `average`, `min` or `max` (`y_plus` reports).
    pub statistic: String,
    /// Passive scalar or species name (`scalar_flux`, `scalar_average`).
    pub scalar: String,
    /// Cell zone of a `swirl_max` report, empty = every cell (F-1203, ADR 1155).
    pub zone: String,
    /// Reference values of the flow through an opening (F-1499, ADR 1624).
    pub opening: crate::opening::Opening,
    /// Region of the report and axis of an angular momentum (F-1605, ADR 1690).
    pub part: crate::region_report::Part,
}

impl ReportKind {
    /// A report over the faces of a patch that takes `[reports.<n>.region]` (ADR 1852 D7).
    fn is_over_faces(&self) -> bool {
        matches!(
            self,
            ReportKind::AreaAverage
                | ReportKind::AreaIntegral
                | ReportKind::AreaMin
                | ReportKind::AreaMax
                | ReportKind::HeatFlow
        )
    }
}

impl ReportDef {
    /// Read all report definitions of a case.
    pub fn from_case(case: &Case) -> Vec<ReportDef> {
        let names = case.tree.names("reports").unwrap_or_default();
        names
            .into_iter()
            .map(|n| {
                let p = |f: &str| format!("reports.{n}.{f}");
                let kind = match get_s(case, &p("type")).as_str() {
                    "force" => ReportKind::Force,
                    "moment" => ReportKind::Moment,
                    "force_coefficient" => ReportKind::ForceCoefficient,
                    "volume_integral" => ReportKind::VolumeIntegral,
                    "area_average" => ReportKind::AreaAverage,
                    "area_integral" => ReportKind::AreaIntegral,
                    "mass_flow" => ReportKind::MassFlow,
                    "heat_flow" => ReportKind::HeatFlow,
                    "probe" => ReportKind::Probe,
                    "minimum" => ReportKind::Minimum,
                    "maximum" => ReportKind::Maximum,
                    "expression" => ReportKind::Expression,
                    "y_plus" => ReportKind::YPlus,
                    "scalar_flux" => ReportKind::ScalarFlux,
                    "scalar_average" => ReportKind::ScalarAverage,
                    "volume_std" => ReportKind::VolumeStd,
                    "area_std" => ReportKind::AreaStd,
                    "mass_weighted_average" => ReportKind::MassWeightedAverage,
                    "area_min" => ReportKind::AreaMin,
                    "area_max" => ReportKind::AreaMax,
                    "vector_flux" => ReportKind::VectorFlux,
                    "swirl_max" => ReportKind::SwirlMax,
                    "discharge_coefficient" => ReportKind::DischargeCoefficient,
                    "flow_coefficient" => ReportKind::FlowCoefficient,
                    "angular_momentum" => ReportKind::AngularMomentum,
                    "mass_average" => ReportKind::MassAverage,
                    _ => ReportKind::VolumeAverage,
                };
                ReportDef {
                    kind,
                    patch: get_s(case, &p("patch")),
                    field: get_s(case, &p("field")),
                    component: get_s(case, &p("component")),
                    direction: get_v(case, &p("direction"), [1.0, 0.0, 0.0]),
                    origin: get_v(case, &p("origin"), [0.0; 3]),
                    point: get_v(case, &p("point"), [0.0; 3]),
                    a_ref: get_f(case, &p("a_ref")),
                    u_ref: get_f(case, &p("u_ref")),
                    l_ref: get_f(case, &p("l_ref")),
                    conductivity: get_f(case, &p("conductivity")),
                    expression: get_s(case, &p("expression")),
                    expr_unit: String::new(),
                    statistic: get_s(case, &p("statistic")),
                    scalar: get_s(case, &p("scalar")),
                    zone: get_s(case, &p("swirl.zone")),
                    opening: crate::opening::Opening::from_case(case, &n),
                    part: crate::region_report::Part::from_case(case, &n),
                    name: n,
                }
            })
            .collect()
    }

    /// The unit its values are recorded with; empty for a kind without one.
    pub fn unit(&self) -> String {
        match self.kind {
            ReportKind::Force => "N".into(),
            ReportKind::Moment => "N m".into(),
            ReportKind::MassFlow => "kg/s".into(),
            ReportKind::HeatFlow => "W".into(),
            ReportKind::VectorFlux => "N".into(),
            ReportKind::Expression => self.expr_unit.clone(),
            ReportKind::AngularMomentum if !self.part.is_ratio() => "kg m^2/s".into(),
            _ => String::new(),
        }
    }
}

/// A fixed-velocity boundary whose components are expressions of position and time.
struct ExprBc {
    patch: String,
    comps: [Option<Compiled>; 3],
    base: Vec3,
    /// User function that supplies the components without an expression.
    udf: Option<String>,
}

impl ExprBc {
    /// Per-face velocity at time `t`.
    fn profile(
        &self,
        geom: &FvGeometry,
        t: f64,
        udfs: &mut BTreeMap<String, Udf>,
    ) -> std::result::Result<Profile, String> {
        let patch = geom.mesh.patch(&self.patch).expect("patch checked at build time");
        let cf = geom.mesh.face_centres();
        let mut out = Vec::new();
        for f in patch.faces() {
            let slots = [cf[f][0], cf[f][1], cf[f][2], t];
            let from_udf = match self.udf.as_ref().and_then(|n| udfs.get_mut(n)) {
                Some(u) => Some(u.velocity_profile(cf[f], t)?),
                None => None,
            };
            out.push(std::array::from_fn(|k| match (&self.comps[k], from_udf) {
                (Some(c), _) => c.eval(&slots),
                (None, Some(v)) => v[k],
                (None, None) => self.base[k],
            }));
        }
        Ok(Profile::PerFace(out))
    }
}

/// Joule source (K/s) of the electric state for the temperature `t`; a failure message goes to `err`.
fn joule_source(
    electric: &mut Option<ElectricState>,
    geom: &Arc<FvGeometry>,
    t: &[f64],
    err: &mut Option<String>,
) -> Option<Vec<f64>> {
    let el = electric.as_mut()?;
    match el.update(geom, t) {
        Ok(j) => j,
        Err(e) => {
            *err = Some(e);
            None
        }
    }
}

/// Per-face values of the boundary hook (`temperature_profile` or `wall_heat_flux`, F-239) of the module named at
/// `path` on `patch` (t = 0, like the boundary expressions); `None` when the path names no loaded module.
fn udf_patch_values(
    case: &Case,
    udfs: &mut BTreeMap<String, Udf>,
    geom: &FvGeometry,
    patch: &rcfd_mesh::Patch,
    path: &str,
) -> Option<std::result::Result<Vec<f64>, String>> {
    let m = udfs.get_mut(&get_s(case, path))?;
    let fc = geom.mesh.face_centres();
    Some(if path.ends_with("heat_flux_udf") {
        patch.faces().map(|f| m.wall_heat_flux(fc[f], 0.0)).collect()
    } else {
        patch.faces().map(|f| m.temperature_profile(fc[f], 0.0)).collect()
    })
}

/// Energy equation state of a steady buoyant simulation.
struct EnergyState {
    solver: EnergySolver,
    beta: f64,
    gravity: Vec3,
    t_ref: f64,
    buoyancy: bool,
    /// Thermal conductivity (W/m/K).
    k: f64,
    /// rho cp (J/m^3/K), converts user-function conductivities and heat sources (F-239).
    rho_cp: f64,
    res_t: f64,
    /// The mean of the start that a steady run without any value holds (F-1330).
    hold: Option<Hold>,
    /// The temperature has reached its uniform answer (F-1330).
    settled: bool,
    /// Turbulent runs (F-1796, ADR 1852).
    turbulent: Option<wall_heat::TurbulentHeat>,
    /// Looks whether the values grow from sweep to sweep (F-1797), and what it last said.
    guard: GrowthGuard,
    notice: Option<Notice>,
}

impl EnergyState {
    /// One steady sweep on the flux `phi`, with the radiation and its non-radiative face diffusivity when it is on.
    fn sweep(&mut self, phi: &[f64], radiation: Option<(&mut Radiation, Option<Vec<f64>>)>) {
        let geom = self.solver.geom.clone();
        let before = self.guard.before(&self.solver.t);
        if let Some(h) = &mut self.hold {
            let en = &mut self.solver;
            let gamma = |f: usize| en.alpha_face.as_ref().map_or(en.alpha, |a| a[f]);
            h.before(&geom, &en.t, &gamma, &mut en.source);
        }
        let mut balanced = true;
        self.res_t = match radiation {
            Some((r, base_alpha)) => {
                let res = r.iterate_energy(&mut self.solver, phi, base_alpha);
                balanced = r.balanced(&self.solver.t.values);
                res
            }
            None => self.solver.iterate(phi),
        };
        let en = &mut self.solver;
        if let Some(h) = &self.hold {
            h.after(&geom, &mut en.t.values);
        }
        self.settled = balanced && settled(&geom, &en.t, en.source.as_deref(), en.sink.as_deref());
        self.look(before, None);
    }

    /// One step of size `dt` in time.
    fn advance(&mut self, phi: &[f64], dt: f64, scheme: TimeScheme) {
        let before = self.guard.before(&self.solver.t);
        self.res_t = self.solver.advance(phi, dt, scheme);
        self.look(before, Some(dt));
    }

    /// Gives the guard the values `before` the sweep that has just ended, and in time its step.
    fn look(&mut self, before: Option<Vec<f64>>, dt: Option<f64>) {
        let Some(before) = before else { return };
        let en = &mut self.solver;
        let mut now = Carried {
            geom: &en.geom,
            field: &en.t,
            source: en.source.as_deref(),
            sink: en.sink.as_deref(),
            fixed: en.fixed.as_deref(),
            relax: dt.is_none().then_some(&mut en.relax),
        };
        self.notice = self.guard.look(&before, &mut now, dt);
    }

    /// Has the temperature converged to `tol`, or reached its uniform answer?
    fn converged(&self, tol: f64) -> bool {
        self.settled || self.res_t < tol
    }
}

enum Engine {
    Steady(Box<SimpleSolver>),
    Coupled(Box<CoupledSolver>),
    Transient(Box<PimpleSolver>),
    Compressible(Box<CompState>),
    VarDensity(Box<VdState>),
    Vof(Box<VofState>),
}

/// Outcome of one iteration or time step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepSummary {
    /// Iteration / step number.
    pub index: usize,
    /// Simulation time (transient; 0 for steady).
    pub time: f64,
    /// Normalised momentum residual.
    pub res_u: f64,
    /// Normalised pressure residual.
    pub res_p: f64,
    /// Continuity error.
    pub continuity: f64,
    /// Run finished (converged, iteration cap or end time reached).
    pub done: bool,
    /// Steady residual targets met.
    pub converged: bool,
}

/// Power iterations of the pre-run pressure-lag estimate (ADR 0156 D7): those of ADR 0154's DG1, on which the level of the
/// setup rule SV301 is registered.
pub const LAG_PREFLIGHT_ITERATIONS: usize = 60;

/// The pre-run pressure-lag estimate of a transient case (ADR 0156 D7): the per-step amplification of a lagged pressure error
/// with the configured correctors, the step it was made at and the cell (with its centre) of the mode's largest entry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LagPreflight {
    /// Estimated amplification per step.
    pub rho: f64,
    /// Step the estimate was made at (the trial copy's step).
    pub step: usize,
    /// Cell of the largest entry of the estimated mode.
    pub cell: usize,
    /// Centre of that cell.
    pub position: [f64; 3],
    /// The configured `solver.n_correctors`.
    pub n_correctors: usize,
    /// Power iterations made ([`LAG_PREFLIGHT_ITERATIONS`] unless the estimate stopped early, ADR 1408).
    pub iterations: usize,
}

/// A fixed-step transient run whose summed steps stop short of `solver.end_time` by more than the end tolerance (1e-12)
/// adds a remainder step: 2000 steps of 0.05 reach 99.99999999999646, and the step of 3.5e-12 s that followed spoiled the
/// pressure (ADR 0142 question 6). A step that would leave a remainder below this fraction of itself is stretched to end
/// on `solver.end_time` instead (ADR 0145 D1, D2).
const REMAINDER_ABSORB: f64 = 1e-6;

/// A separate last step shorter than this fraction of the step proposed for it is reported as the run-time warning
/// `short_last_step` (ADR 0145 D4; the fraction is ADR 0050's `LAND_STRETCH - 1`).
const SHORT_LAST_STEP: f64 = 0.05;

/// The step of a fixed-step transient run (fixed `solver.dt` or the legacy `solver.max_courant` controller) at time `t`
/// towards `end`, with the proposed step `dt` (ADR 0145 D1): the step `min(dt, max(end - t, 1e-12))` as before, stretched
/// to `end - t` when it would stop short of `end` by more than the end tolerance 1e-12 and by less than
/// [`REMAINDER_ABSORB`] of itself. Returns the step and whether it was stretched; the run is done after a stretched step.
fn fixed_step(t: f64, dt: f64, end: f64) -> (f64, bool) {
    let d = dt.min((end - t).max(1e-12));
    let after = t + d;
    if after < end - 1e-12 && end - after < REMAINDER_ABSORB * d {
        (end - t, true)
    } else {
        (d, false)
    }
}

/// The reported final time of a fixed-step run whose end test stopped it at the solver time `t` (ADR 0160 D1): `end` when `t`
/// lies within the end tolerance of it (1e-12 below, as the end test; `1e-12 max(1, |end|)` above, where `t + (end - t)` can
/// round over), `None` when `t` is `end` already or lies outside.
fn end_snap(t: f64, end: f64) -> Option<f64> {
    (t != end && t >= end - 1e-12 && t <= end + 1e-12 * end.abs().max(1.0)).then_some(end)
}

/// The run-time warning `short_last_step` (ADR 0145 D4) of the step `d` taken at step `step`, ending at `time`, instead of
/// the proposed step `dt` towards the end time `end`; `None` unless `d` is shorter than [`SHORT_LAST_STEP`] of `dt`. A
/// stretched step (D1) is longer than its proposal and never warns.
fn short_last_step(step: usize, time: f64, d: f64, dt: f64, end: f64) -> Option<serde_json::Value> {
    if d < dt && d < SHORT_LAST_STEP * dt {
        Some(serde_json::json!({
            "message": format!(
                "the last step is {d:.3e} s, {:.2e} of the step {dt} s, because solver.end_time {end} is not a whole number \
                 of steps away: the pressure of a much shorter step can be inaccurate (ADR 0145); choose solver.end_time as \
                 a whole number of steps of solver.dt",
                d / dt
            ),
            "kind": "short_last_step", "step": step, "time": time, "dt": d, "dt_proposed": dt, "fraction": d / dt,
            "end_time": end,
        }))
    } else {
        None
    }
}

/// The run-time warning `short_step_before_change` (F-1509, ADR 1673, amendment 3) of the step `d` that ends on a change of
/// mesh at `time`, instead of the step `dt`; `None` unless `d` is shorter than [`SHORT_LAST_STEP`] of `dt`.
fn short_step_before_change(step: usize, time: f64, d: f64, dt: f64) -> Option<serde_json::Value> {
    (d < SHORT_LAST_STEP * dt).then(|| {
        serde_json::json!({
            "message": format!(
                "the step before the change of mesh at {time} s is {d:.3e} s, {:.2e} of solver.dt = {dt} s: the pressure of a much \
                 shorter step can be inaccurate (ADR 0145); choose the times of the changes further apart",
                d / dt
            ),
            "kind": "short_step_before_change", "step": step, "time": time, "dt": d, "dt_proposed": dt, "fraction": d / dt,
        })
    })
}

/// F-1509, ADR 1673 amendment 5: how well every separate space kept its mass in the last step, and their number, in a run that
/// closes or opens a gap.
fn push_spaces(monitors: &mut MonitorStore, dynmesh: Option<&crate::dynmesh::DynMesh>, time: f64) {
    if let Some((error, spaces)) = dynmesh.and_then(|d| d.space_monitors()) {
        monitors.push("space_mass_error", "", time, error);
        monitors.push("mesh_spaces", "", time, spaces as f64);
    }
}

/// F-1509, ADR 1673: changes the mesh of the solver `s` when its time has come. The new mesh becomes `geom`; the steps of
/// volume and pressure go into the monitors.
fn change_mesh_when_due(
    dynmesh: &mut Option<crate::dynmesh::DynMesh>,
    s: &mut impl crate::dynmesh::ChangesMesh,
    geom: &mut Arc<FvGeometry>,
    monitors: &mut MonitorStore,
) -> std::result::Result<(), String> {
    if let Some(done) = dynmesh.as_mut().map_or(Ok(None), |dm| dm.change_mesh(s))? {
        *geom = s.mesh();
        monitors.push("mesh_volume_step", "", done.time, done.volume_step);
        monitors.push("mesh_pressure_step", "", done.time, done.pressure_step);
    }
    Ok(())
}

/// A configured, runnable simulation.
pub struct Simulation {
    /// Settings used to build it.
    pub case: Case,
    /// Finite-volume geometry.
    pub geom: Arc<FvGeometry>,
    dynmesh: Option<crate::dynmesh::DynMesh>,
    engine: Engine,
    /// Where wall loads and the wall shear take the gradient along the wall from (F-1271, ADR 1313).
    wall_stress: WallStress,
    /// `solver.wall_loads.cell_offset = "corrected"` (F-1447, ADR 1583).
    wall_cell_offset: bool,
    /// Recorded residuals, courant numbers and report histories.
    pub monitors: MonitorStore,
    reports: Vec<ReportDef>,
    /// The reports that have no value at the last step because the flow through their patch cancels (F-1735, ADR 1791).
    no_value: Vec<String>,
    expr_bcs: Vec<ExprBc>,
    /// Patches with a thermocapillary stress (`marangoni`): patch name and d sigma/d T.
    marangoni: Vec<(String, f64)>,
    /// Boundary-condition catalogue patches (ADR 0022), refreshed before every iteration or step.
    catalogue: Option<crate::bc_cat::Catalogue>,
    energy: Option<EnergyState>,
    turb: Option<TurbState>,
    /// Uniform body acceleration of the momentum equation (steady runs).
    base_body: Option<BodyForce>,
    /// Sandboxed user functions (F-122).
    udfs: BTreeMap<String, Udf>,
    udf_momentum: Option<String>,
    udf_viscosity: Option<String>,
    /// The periodic pairs of the user-function viscosity with `turbulence.periodic_seam.diffusivity = "pair"` (F-302, ADR 0227
    /// D1); `None`: each face of a pair takes its own owner's values.
    udf_seam: Option<Vec<rcfd_fv::PeriodicPair>>,
    udf_monitors: Vec<String>,
    /// Hook catalogue v2 (F-239, ADR 0088): conductivity and energy-source modules, (scalar, module) source pairs,
    /// execute-at-end modules.
    udf_conductivity: Option<String>,
    udf_energy: Option<String>,
    udf_scalar: Vec<(String, String)>,
    udf_at_end: Vec<String>,
    /// Generalised-Newtonian viscosity law (F-110).
    rheology: Option<Rheology>,
    /// Porous, rotating-frame and acceleration sources (F-031).
    sources: Option<Sources>,
    /// Lumped zone components: fans, porous jumps, heat exchangers, network outlets (F-113).
    components: Option<Components>,
    /// Rosseland / P1 radiation (F-130).
    radiation: Option<Radiation>,
    scalars: Option<ScalarState>,
    /// Chemical reactions of the species (F-054, ADR 0027).
    chem: Option<ChemState>,
    /// Zone sources and fixed values of the temperature and the scalars (F-201).
    zone_sources: Option<ZoneSources>,
    /// Conjugate heat transfer: solid zones, contact resistances, prescribed flow (ADR 0024).
    cht: Option<ChtModel>,
    /// Electric potential and Joule heating (F-213, ADR 0035).
    electric: Option<ElectricState>,
    /// Enthalpy-method melting and solidification (F-212, ADR 0035).
    phase: Option<PhaseState>,
    /// Particle tracking driven by the transient step (F-056, ADR 0037 D1).
    particles: Option<crate::particle_run::ParticleRun>,
    /// Steady two-way particle coupling (ADR 0059), `None` unless `particles.two_way` with a steady algorithm.
    two_way: Option<crate::particle_coupling::SteadyCoupling>,
    /// Mixing plane between a frozen-rotor and a stationary zone (ADR 0059 D10), `None` unless `mixing_plane.enabled`.
    mixing: Option<crate::mixing_run::MixingRun>,
    /// Iterations performed with a prescribed flow (the flow solver is not advanced).
    frozen_iter: usize,
    props: Option<Properties>,
    t_init: f64,
    /// Run-time statistics of transient runs (F-116).
    stats: Option<Statistics>,
    /// Means over the iterations of a steady run (F-1622, ADR 1703), `None` without `[iteration_means]`.
    means: Option<crate::iteration_means::IterationMeans>,
    /// Compiled expression of each report (aligned with `reports`; `Some` for expression reports).
    report_exprs: Vec<Option<Compiled>>,
    /// Names of the non-expression reports, in expression-slot order.
    report_syms: Vec<String>,
    nu: f64,
    rho: f64,
    max_iter: usize,
    end_time: f64,
    dt: f64,
    cfl: Option<CflController>,
    /// Adaptive step control of ADR 0050 (`None`: fixed dt or the legacy `solver.max_courant` controller).
    pub(crate) timectl: Option<rcfd_fv::stepctl::ControlledRun>,
    /// Number of landed write times already handed out by [`Simulation::take_write_landing`].
    landed_taken: usize,
    tol_u: f64,
    tol_p: f64,
    done: bool,
    converged: bool,
    last: Option<StepSummary>,
    conditions: Vec<Condition>,
    combine: Combine,
    min_iterations: usize,
    stop_reason: Option<String>,
    failure: Option<String>,
    /// Divergence guard of the steady kernels (ADR 0077), `None` for other engines.
    steady_guard: Option<rcfd_fv::simple::SteadyGuard>,
    /// The first trip of the steady divergence guard (the run-control driver ends the run on it).
    steady_diverged: Option<rcfd_fv::simple::SteadyDivergence>,
    /// The watch of the time of a run in time (F-1748, ADR 1804).
    pace: crate::time_watch::TimeWatch,
    /// The watch of the residuals of a steady run (F-1315, ADR 1387).
    growth: crate::residual_growth::GrowthWatch,
    /// Whether a steady run stands without having settled (F-1350, ADR 1426).
    standing: crate::rotor_outlet::Standing,
    /// The watch of the turbulence quantities (F-1340, ADR 1415).
    range: crate::turbulence_range::RangeWatch,
    /// `turbulence.stop_on_runaway` ended the run (F-1349, ADR 1425), or its last step broke down (`broken`, ADR 1731).
    range_stop: bool,
    /// The watch of speed, temperature, density and mass error (F-1652, ADR 1733).
    values: crate::value_range::ValueWatch,
    /// The last step broke down (F-1650, ADR 1731).
    broken: Option<breakdown::Breakdown>,
    /// The warning of `turbulence.time_fallback`, once given (F-1490, ADR 1619).
    fallback_said: Option<serde_json::Value>,
    /// The steps that `fluid.convective_diagonal = "kept"` held back (F-1623, ADR 1704 D7).
    lagging: Option<crate::held_back::Lagging>,
    /// What the steps left because `fluid.inner_tolerance` ended their inner iterations (F-1644, ADR 1725 D2).
    loose: crate::loose_tolerance::LooseTolerance,
    /// The steps that used up their passes (F-1756, ADR 1812).
    unsettled: crate::unsettled_steps::UnsettledSteps,
    /// How the pressure solves of a run in time ended (F-1646, ADR 1727 D2).
    pressure_floor: crate::pressure_floor::PressureFloor,
    /// The same of a steady run, and `solver.flow_abs_tol` (F-1647, ADR 1728).
    steady_floor: crate::pressure_floor::SteadyFloor,
    flow_tol: Option<(f64, f64)>,
    /// The watch of the period-two pressure mode of a steady run (F-1346, ADR 1421).
    mode: crate::pressure_mode::ModeWatch,
    /// Largest speed of the cells and of the boundary values of the flow as it was built (SV306, ADR 1393).
    start_speed: f64,
    /// Pressure-lag warnings of the transient solver already handed out (ADR 0077 part C).
    lag_reported: usize,
    /// Estimates of the adaptive corrector count already looked at for cap warnings (ADR 0156 D4).
    corrector_reported: usize,
    /// `short_last_step` warnings not handed out yet (ADR 0145 D4).
    landing_warnings: Vec<serde_json::Value>,
    /// The reported end of a fixed-step run that stopped within the end tolerance of `solver.end_time` (ADR 0160 D2): the bits
    /// of the solver's own time at that end and `solver.end_time`; [`Simulation::time`] reports the second while the solver's
    /// time still has those bits.
    time_snap: Option<(u64, f64)>,
    /// Solution limits (`limits.*`, ADR 0016): `(enabled, min, max)` for temperature and transported scalars.
    limit_t: (bool, f64, f64),
    limit_s: (bool, f64, f64),
    /// Cells clipped by the solution limits so far (counted per cell and step).
    clipped: usize,
    /// The adaptive steady loop of `[mesh.adapt]` (F-342, ADR 0262); `None` without the table.
    adapt: Option<adapt::AdaptState>,
    /// The sliding rotor-stator interface of `[mesh.sliding]` (F-303, ADR 0637); `None` without the table.
    sliding: Option<sliding::SlidingRun>,
    /// The overset component of `[mesh.overset]` (F-312, ADR 1163); `None` without the table.
    overset: Option<overset::OversetRun>,
}

impl Simulation {
    /// Build mesh, fields and solver from a validated case.
    pub fn new(case: &Case) -> std::result::Result<Self, Vec<Diagnostic>> {
        // F-404, ADR 0307 D5 (decision N3 of ADR 0290): a coupled case is not run without its solid
        if crate::solid_coupled::present(case) {
            let mut errs = diag(
                "solid",
                "a case with [solid] is coupled with a solid case: run it with rcfd_api::solid_coupled::run_coupled_file, it is not run as a flow case",
            );
            errs.extend(crate::solid_coupled::check(case));
            return Err(errs);
        }
        // F-444, ADR 0380 D1: a co-simulation fluid participant is hosted by `rcfd serve --cosim`, not run
        if crate::cosim_case::present(case) {
            return Err(diag(
                "cosim",
                "a case with [cosim] is a co-simulation fluid participant: host it with rcfd serve --cosim <case>, it is not run on its own",
            ));
        }
        // F-312, ADR 1163 D2: with [mesh.overset] the component moves over the box_2d background (its check refuses the
        // tables below with it)
        if overset::present(case) {
            return overset::new_overset(case);
        }
        // F-342, ADR 0262 D2, D3: with [mesh.adapt] the run starts on the base lattice and adapts at its first step
        if adapt::present(case) {
            return adapt::new_adaptive(case);
        }
        // F-303, ADR 0637 D2: with [mesh.sliding] the rotor block turns against the stator block
        if sliding::present(case) {
            return sliding::new_sliding(case);
        }
        Self::on_mesh(case, build_mesh(case)?)
    }

    /// The simulation of `case` on `mesh`, the mesh [`build_mesh`] gives or the coarse one of a built case (ADR 1343 D3).
    fn on_mesh(case: &Case, mesh: Mesh) -> std::result::Result<Self, Vec<Diagnostic>> {
        // F-1119, ADR 1281 D6: the compressible solver would give an unconditioned patch its default
        let open = crate::mesh_exclude::check_patches(case, &mesh);
        if !open.is_empty() {
            return Err(open);
        }
        cancel::point();
        let mut geom = FvGeometry::new(Arc::new(mesh)).map_err(|e| diag("mesh", e.to_string()))?;
        if !crate::dynmesh::later_mesh_files(case).is_empty() {
            // F-1509, ADR 1673 amendment 5: a run may start with a gap shut
            geom = geom.with_spaces();
        }
        let geom = Arc::new(geom);
        cancel::point();
        Self::from_geometry(case, geom)
    }

    /// The simulation of `case` on the geometry `geom`: the whole of [`Simulation::new`] after the mesh (ADR 0262 D3).
    pub(crate) fn from_geometry(case: &Case, geom: Arc<FvGeometry>) -> std::result::Result<Self, Vec<Diagnostic>> {
        let geom = crate::upwind_gradient_opt::geometry(case, geom);
        let uinit = get_v(case, "initial.velocity", [0.0; 3]);
        let mut u = VectorField::uniform("U", &geom, uinit);
        // VOF has a switch of its own and closes these planes with either value (ADR 1538)
        u.oblique_closed = get_s(case, "solver.oblique_symmetry") == "closed" && !vof::enabled(case);
        let mut p = ScalarField::uniform("p", &geom, get_f(case, "initial.pressure"));
        let energy_on = get_b(case, "energy.enabled");
        let limit_of = |k: &str| {
            (
                get_b(case, &format!("limits.{k}.enabled")),
                get_f(case, &format!("limits.{k}.min")),
                get_f(case, &format!("limits.{k}.max")),
            )
        };
        let (limit_t, limit_s) = (limit_of("temperature"), limit_of("scalar"));
        for (k, l) in [("temperature", limit_t), ("scalar", limit_s)] {
            if l.0 && l.1 >= l.2 {
                return Err(diag(
                    &format!("limits.{k}.min"),
                    format!("min {} must be below max {}", l.1, l.2),
                ));
            }
        }
        if limit_t.0 && !get_b(case, "energy.enabled") {
            return Err(diag("limits.temperature.enabled", "needs energy.enabled = true"));
        }
        let compressible = comp::enabled(case);
        let vdens = vd::enabled(case);
        let vof_on = vof::enabled(case);
        if vof_on {
            let e = vof::check(case);
            if !e.is_empty() {
                return Err(e);
            }
        }
        let mut temp = ScalarField::uniform("T", &geom, get_f(case, "initial.temperature"));
        let mut errs = Vec::new();
        let sctx = exprs::spatial_context(case);
        // initial velocity expressions of x, y, z (cell centres, t = 0); components without one keep initial.velocity
        for (k, c) in ["x", "y", "z"].iter().enumerate() {
            match exprs::compile_bc(
                case,
                &format!("initial.velocity_expression_{c}"),
                Dimension::VELOCITY,
                &sctx,
            ) {
                Ok(Some(ex)) => {
                    for (v, p) in u.values.iter_mut().zip(geom.mesh.cell_centres()) {
                        v[k] = ex.eval(&[p[0], p[1], p[2], 0.0]);
                    }
                }
                Ok(None) => {}
                Err(e) => errs.extend(e),
            }
        }
        let (mut udfs, udf_diags) = crate::udf::load_case_udfs(case);
        errs.extend(udf_diags);
        let flagged = |flag: &str| udfs.keys().find(|n| get_b(case, &format!("udf.{n}.{flag}"))).cloned();
        let (udf_momentum, udf_viscosity) = (flagged("momentum_source"), flagged("viscosity"));
        let (udf_conductivity, udf_energy, udf_init) =
            (flagged("conductivity"), flagged("energy_source"), flagged("initialise"));
        let all_flagged = |flag: &str| -> Vec<String> {
            udfs.keys()
                .filter(|n| get_b(case, &format!("udf.{n}.{flag}")))
                .cloned()
                .collect()
        };
        let (udf_monitors, udf_at_end) = (all_flagged("monitor"), all_flagged("at_end"));
        let udf_scalar: Vec<(String, String)> = case
            .tree
            .names("scalars")
            .unwrap_or_default()
            .into_iter()
            .map(|n| {
                let m = get_s(case, &format!("scalars.{n}.source_udf"));
                (n, m)
            })
            .filter(|(_, m)| udfs.contains_key(m))
            .collect();
        if let Some(n) = &udf_init {
            // initialise hook (F-239): after the uniform values and velocity expressions, before register patches
            let m = udfs.get_mut(n).expect("loaded");
            let cc = geom.mesh.cell_centres();
            let r = (0..cc.len()).try_for_each(|c| -> std::result::Result<(), String> {
                for k in 0..3 {
                    u.values[c][k] = m.initial_value(cc[c], k as i32)?;
                }
                p.values[c] = m.initial_value(cc[c], 3)?;
                if energy_on {
                    temp.values[c] = m.initial_value(cc[c], 4)?;
                }
                Ok(())
            });
            if let Err(e) = r {
                errs.push(Diagnostic {
                    path: format!("udf.{n}.initialise"),
                    line: None,
                    message: e,
                });
            }
        }
        // unpatched initial fields for `field` registers (ADR 0095), kept only when a case has one
        let init_fields = crate::registers::uses_fields(case).then(|| crate::registers::InitialFields {
            u: u.values.clone(),
            p: p.values.clone(),
            t: temp.values.clone(),
        });
        errs.extend(crate::registers::apply_initial_patches(
            case,
            &geom.mesh,
            init_fields.as_ref(),
            &mut u.values,
            &mut p.values,
            &mut temp.values,
        ));
        let cht = if compressible || vdens {
            None
        } else {
            ChtModel::from_case(case, &geom, solver_conv_scheme(case).needs_gradient())?
        };
        let mut expr_bcs: Vec<ExprBc> = Vec::new();
        let mut marangoni: Vec<(String, f64)> = Vec::new();
        for patch in geom.mesh.patches() {
            if compressible || matches!(patch.kind, PatchKind::Empty | PatchKind::Cyclic) {
                continue;
            }
            let b = format!("boundaries.{}", patch.name);
            if case.tree.get(&b).is_err() {
                errs.push(Diagnostic {
                    path: b,
                    line: None,
                    message: format!("no boundary condition for mesh patch '{}'", patch.name),
                });
                continue;
            }
            let vval = get_v(case, &format!("{b}.velocity_value"), [0.0; 3]);
            let mut comps: [Option<Compiled>; 3] = [None, None, None];
            if get_s(case, &format!("{b}.velocity")) == "fixed" {
                for (k, c) in ["x", "y", "z"].iter().enumerate() {
                    match exprs::compile_bc(
                        case,
                        &format!("{b}.velocity_expression_{c}"),
                        Dimension::VELOCITY,
                        &sctx,
                    ) {
                        Ok(v) => comps[k] = v,
                        Err(e) => errs.extend(e),
                    }
                }
            }
            let udf_name =
                Some(get_s(case, &format!("{b}.velocity_udf"))).filter(|n| !n.is_empty() && udfs.contains_key(n));
            let ubc: Box<dyn Bc> = if comps.iter().any(Option::is_some) || udf_name.is_some() {
                let eb = ExprBc {
                    patch: patch.name.clone(),
                    comps,
                    base: vval,
                    udf: udf_name,
                };
                let prof0 = match eb.profile(&geom, 0.0, &mut udfs) {
                    Ok(p) => p,
                    Err(e) => {
                        errs.push(Diagnostic {
                            path: format!("{b}.velocity_udf"),
                            line: None,
                            message: e,
                        });
                        Profile::Uniform(vval)
                    }
                };
                if let Profile::PerFace(v) = &prof0 {
                    if v.iter().any(|f| f.iter().any(|c| !c.is_finite())) {
                        errs.push(Diagnostic {
                            path: format!("{b}.velocity"),
                            line: None,
                            message: exprs::NONFINITE_BC.into(),
                        });
                    }
                }
                let bc = FixedValue(prof0);
                expr_bcs.push(eb);
                Box::new(bc)
            } else {
                match get_s(case, &format!("{b}.velocity")).as_str() {
                    "zero_gradient" => Box::new(ZeroGradient),
                    "symmetry" => Box::new(Symmetry),
                    "freestream" => Box::new(Freestream {
                        u_ref: vval,
                        value: vval,
                        fixed_on_inflow: true,
                    }),
                    k if wall_motion::KINDS.contains(&k) => {
                        if k == "marangoni" {
                            if !matches!(
                                get_s(case, "solver.algorithm").as_str(),
                                "simple" | "simplec" | "piso" | "pimple"
                            ) {
                                errs.push(Diagnostic {
                                    path: format!("{b}.velocity"),
                                    line: None,
                                    message:
                                        "marangoni is available with the simple, simplec, piso and pimple algorithms"
                                            .into(),
                                });
                            }
                            marangoni.push((patch.name.clone(), get_f(case, &format!("{b}.marangoni_coefficient"))));
                        }
                        match wall_motion::build(
                            case,
                            &geom,
                            &patch.name,
                            &b,
                            get_f(case, "physics.rho") * get_f(case, "physics.nu"),
                        ) {
                            Ok(bc) => bc,
                            Err(e) => {
                                errs.extend(e);
                                Box::new(FixedValue::vector([0.0; 3]))
                            }
                        }
                    }
                    _ => Box::new(FixedValue::vector(vval)),
                }
            };
            let pval = get_f(case, &format!("{b}.pressure_value"));
            let pbc: Box<dyn Bc> = match get_s(case, &format!("{b}.pressure")).as_str() {
                "fixed" => Box::new(FixedValue::scalar(pval)),
                "freestream" => Box::new(Freestream {
                    u_ref: vval,
                    value: [pval, 0.0, 0.0],
                    fixed_on_inflow: false,
                }),
                _ => Box::new(ZeroGradient),
            };
            if energy_on {
                let kth = get_f(case, "physics.conductivity");
                let tval = get_f(case, &format!("{b}.temperature_value"));
                let qval = get_f(case, &format!("{b}.heat_flux_value"));
                let mut nonfinite = false;
                let mut per_face = |c: &Compiled, scale: f64| {
                    let cf = geom.mesh.face_centres();
                    let v: Vec<[f64; 3]> = patch
                        .faces()
                        .map(|f| [scale * c.eval(&[cf[f][0], cf[f][1], cf[f][2], 0.0]), 0.0, 0.0])
                        .collect();
                    nonfinite |= v.iter().any(|x| !x[0].is_finite());
                    Profile::PerFace(v)
                };
                let tbc: Box<dyn Bc> = match get_s(case, &format!("{b}.temperature")).as_str() {
                    "fixed" => {
                        match exprs::compile_bc(
                            case,
                            &format!("{b}.temperature_expression"),
                            Dimension::TEMPERATURE,
                            &sctx,
                        ) {
                            Ok(Some(c)) => Box::new(FixedValue(per_face(&c, 1.0))),
                            Ok(None) => {
                                match udf_patch_values(case, &mut udfs, &geom, patch, &format!("{b}.temperature_udf")) {
                                    Some(Ok(v)) => Box::new(FixedValue(Profile::PerFace(
                                        v.iter().map(|x| [*x, 0.0, 0.0]).collect(),
                                    ))),
                                    Some(Err(e)) => {
                                        errs.push(Diagnostic {
                                            path: format!("{b}.temperature_udf"),
                                            line: None,
                                            message: e,
                                        });
                                        Box::new(ZeroGradient)
                                    }
                                    None => Box::new(FixedValue::scalar(tval)),
                                }
                            }
                            Err(e) => {
                                errs.extend(e);
                                Box::new(ZeroGradient)
                            }
                        }
                    }
                    "convection" if cht.is_some() => {
                        crate::cht::convective_bc(case, cht.as_ref().expect("checked"), &geom, &patch.name)
                    }
                    "heat_flux" => {
                        if kth <= 0.0 {
                            errs.push(Diagnostic {
                                path: "physics.conductivity".into(),
                                line: None,
                                message: "a heat_flux boundary needs a positive conductivity".into(),
                            });
                        }
                        let inv_k = if kth > 0.0 { 1.0 / kth } else { 0.0 };
                        match exprs::compile_bc(case, &format!("{b}.heat_flux_expression"), Dimension::HEAT_FLUX, &sctx)
                        {
                            // heat flux into the domain q = k dT/dn_out
                            Ok(Some(c)) => match &cht {
                                Some(m) => {
                                    let q: Vec<f64> = match per_face(&c, 1.0) {
                                        Profile::PerFace(v) => v.iter().map(|x| x[0]).collect(),
                                        Profile::Uniform(v) => vec![v[0]; patch.faces().count()],
                                    };
                                    crate::cht::heat_flux_bc(m, &geom, &patch.name, &q)
                                }
                                None => Box::new(FixedGradient(per_face(&c, inv_k))),
                            },
                            Ok(None) => {
                                let q_udf = match udf_patch_values(
                                    case,
                                    &mut udfs,
                                    &geom,
                                    patch,
                                    &format!("{b}.heat_flux_udf"),
                                ) {
                                    Some(Ok(v)) => Some(v),
                                    Some(Err(e)) => {
                                        errs.push(Diagnostic {
                                            path: format!("{b}.heat_flux_udf"),
                                            line: None,
                                            message: e,
                                        });
                                        None
                                    }
                                    None => None,
                                };
                                match (&cht, q_udf) {
                                    (Some(m), q) => {
                                        let q = q.unwrap_or_else(|| vec![qval; patch.faces().count()]);
                                        crate::cht::heat_flux_bc(m, &geom, &patch.name, &q)
                                    }
                                    (None, Some(q)) => Box::new(FixedGradient(Profile::PerFace(
                                        q.iter().map(|x| [x * inv_k, 0.0, 0.0]).collect(),
                                    ))),
                                    (None, None) => Box::new(FixedGradient(Profile::scalar(qval * inv_k))),
                                }
                            }
                            Err(e) => {
                                errs.extend(e);
                                Box::new(ZeroGradient)
                            }
                        }
                    }
                    _ => Box::new(ZeroGradient),
                };
                if nonfinite {
                    errs.push(Diagnostic {
                        path: format!("{b}.temperature"),
                        line: None,
                        message: exprs::NONFINITE_BC.into(),
                    });
                }
                let _ = temp.set_bc(&geom, &patch.name, tbc);
            }
            let _ = u.set_bc(&geom, &patch.name, ubc);
            let _ = p.set_bc(&geom, &patch.name, pbc);
        }
        let mut catalogue = if compressible || vdens {
            None
        } else {
            match crate::bc_cat::Catalogue::from_case(case, &geom) {
                Ok(c) => c,
                Err(e) => {
                    errs.extend(e);
                    None
                }
            }
        };
        if let Some(c) = &mut catalogue {
            c.refresh(&geom, &mut u, &mut p, &vec![0.0; geom.mesh.n_faces()]);
        }
        crate::frame_change::set_velocity(case, &geom, &mut u);
        if let Ok(names) = case.tree.names("boundaries") {
            for n in names {
                if geom.mesh.patch(&n).is_none() {
                    let known: Vec<&str> = geom.mesh.patches().iter().map(|p| p.name.as_str()).collect();
                    errs.push(Diagnostic {
                        path: format!("boundaries.{n}"),
                        line: None,
                        message: format!("mesh has no patch '{n}' (patches: {})", known.join(", ")),
                    });
                }
            }
        }
        let mut conditions = Vec::new();
        for n in case.tree.names("convergence").unwrap_or_default() {
            let p = |f: &str| format!("convergence.{n}.{f}");
            let monitor = get_s(case, &p("monitor"));
            let known = [
                "res_u",
                "res_p",
                "continuity",
                "courant",
                "dt",
                "res_T",
                "res_nut",
                "res_rho",
            ]
            .contains(&monitor.as_str())
                || case.tree.names("reports").unwrap_or_default().contains(&monitor)
                || ["scalars", "species"].iter().any(|s| {
                    case.tree
                        .names(s)
                        .unwrap_or_default()
                        .iter()
                        .any(|n| format!("res_{n}") == monitor)
                });
            if !known {
                errs.push(Diagnostic {
                    path: p("monitor"),
                    line: None,
                    message: format!("unknown monitor '{monitor}'"),
                });
            }
            let c = Condition {
                kind: ConditionKind::parse(&get_s(case, &p("type"))).unwrap_or(ConditionKind::WindowRange),
                tolerance: get_f(case, &p("tolerance")),
                window: get_i(case, &p("window")).max(0) as usize,
                relative: get_b(case, &p("relative")),
                monitor,
                name: n.clone(),
            };
            if let Err(e) = c.validate() {
                errs.push(Diagnostic {
                    path: match &e {
                        Error::InvalidValue { path, .. } => path.clone(),
                        _ => p("tolerance"),
                    },
                    line: None,
                    message: e.to_string(),
                });
            }
            conditions.push(c);
        }
        let mut reports = ReportDef::from_case(case);
        let (rctx, report_syms) = exprs::report_context(case);
        let mut report_exprs: Vec<Option<Compiled>> = vec![None; reports.len()];
        for (i, r) in reports.iter_mut().enumerate() {
            if r.kind == ReportKind::Expression {
                let p = format!("reports.{}.expression", r.name);
                match rcfd_core::expr::Expr::parse(&r.expression).and_then(|e| e.compile(&rctx)) {
                    Ok(c) => {
                        r.expr_unit = match c.dimension().to_string().as_str() {
                            "1" => String::new(),
                            u => u.to_string(),
                        };
                        report_exprs[i] = Some(c);
                    }
                    Err(e) => errs.push(Diagnostic {
                        path: p,
                        line: None,
                        message: format!("{e}\n{}", e.render(&r.expression)),
                    }),
                }
            }
        }
        for r in &reports {
            let needs_patch = matches!(
                r.kind,
                ReportKind::Force
                    | ReportKind::Moment
                    | ReportKind::ForceCoefficient
                    | ReportKind::AreaAverage
                    | ReportKind::AreaIntegral
                    | ReportKind::MassFlow
                    | ReportKind::HeatFlow
                    | ReportKind::YPlus
                    | ReportKind::AreaStd
                    | ReportKind::MassWeightedAverage
                    | ReportKind::AreaMin
                    | ReportKind::AreaMax
                    | ReportKind::VectorFlux
                    | ReportKind::DischargeCoefficient
                    | ReportKind::FlowCoefficient
            );
            if needs_patch && geom.mesh.patch(&r.patch).is_none() {
                errs.push(Diagnostic {
                    path: format!("reports.{}.patch", r.name),
                    line: None,
                    message: format!("mesh has no patch '{}'", r.patch),
                });
            }
            if r.kind == ReportKind::SwirlMax && !r.zone.is_empty() && geom.mesh.cell_zone(&r.zone).is_none() {
                errs.push(Diagnostic {
                    path: format!("reports.{}.swirl.zone", r.name),
                    line: None,
                    message: format!("mesh has no cell zone '{}'", r.zone),
                });
            }
        }
        errs.extend(crate::opening::check_mesh(case, &geom.mesh));
        errs.extend(crate::region_report::check_mesh(case, &geom.mesh, cht.as_ref()));
        if !errs.is_empty() {
            return Err(errs);
        }
        let nu = get_f(case, "physics.nu");
        let alg = get_s(case, "solver.algorithm");
        let conv = solver_conv_scheme(case);
        let coupled_alg = alg == "coupled";
        let steady_alg = matches!(alg.as_str(), "simple" | "simplec");
        let speed_scale = get_s(case, "solver.residual_norm") == "speed"; // ADR 1615
        if speed_scale && (!coupled_alg || compressible || vdens || vof_on) {
            return Err(diag(
                "solver.residual_norm",
                "\"speed\" acts on the incompressible constant-density solver with solver.algorithm = \"coupled\"; this case does not run it",
            ));
        }
        let row_sum = get_s(case, "solver.coupled_schur") == "row_sum"; // ADR 1692
        if row_sum && (!coupled_alg || compressible || vdens || vof_on) {
            return Err(diag(
                "solver.coupled_schur",
                "\"row_sum\" acts on the incompressible constant-density solver with solver.algorithm = \"coupled\"; this case does not run it",
            ));
        }
        cancel::point();
        let n_cells = geom.n_cells();
        let p_ref_cell = get_i(case, "solver.p_ref_cell").max(0) as usize;
        if !compressible && p_ref_cell >= n_cells {
            return Err(diag(
                "solver.p_ref_cell",
                format!("cell {p_ref_cell} does not exist (the mesh has {n_cells} cells)"),
            ));
        }
        let mut speeds: Vec<(String, Vec<f64>)> = Vec::new();
        if turb::enabled(case) {
            for n in case.tree.names("boundaries").unwrap_or_default() {
                if turb::role(case, &n) == turb::Role::Inlet {
                    if let Some(patch) = geom.mesh.patch(&n) {
                        let nf = patch.faces().count();
                        let v = match expr_bcs
                            .iter()
                            .find(|e| e.patch == n)
                            .and_then(|e| e.profile(&geom, 0.0, &mut udfs).ok())
                        {
                            // catalogue kinds (ADR 0022): the speed of the refreshed boundary velocity
                            _ if crate::bc_cat::kind(case, &n) != "none" => {
                                let bv = u.boundary_values(&geom);
                                patch.faces().map(|f| vec3::norm(bv[f - geom.n_internal])).collect()
                            }
                            Some(Profile::PerFace(v)) => v.iter().map(|x| vec3::norm(*x)).collect(),
                            Some(Profile::Uniform(v)) => vec![vec3::norm(v); nf],
                            None => {
                                vec![vec3::norm(get_v(case, &format!("boundaries.{n}.velocity_value"), [0.0; 3])); nf]
                            }
                        };
                        speeds.push((n, v));
                    }
                }
            }
        }
        // F-1503, ADR 1646: the variable-density solver holds its model itself
        let turb = if turb::enabled(case) && !vdens {
            Some(TurbState::new(case, &geom, &speeds)?)
        } else {
            None
        };
        // linear solver controls (0 keeps the algorithm default)
        macro_rules! linear_controls {
            ($s:expr) => {{
                let (mt, mi) = (
                    get_f(case, "solver.momentum_rel_tol"),
                    get_i(case, "solver.momentum_max_iter"),
                );
                let (pt, pi) = (
                    get_f(case, "solver.pressure_rel_tol"),
                    get_i(case, "solver.pressure_max_iter"),
                );
                if mt > 0.0 {
                    $s.momentum_solver.tol_rel = mt;
                }
                if mi > 0 {
                    $s.momentum_solver.max_iter = mi as usize;
                }
                if pt > 0.0 {
                    $s.pressure_solver.tol_rel = pt;
                }
                let pa = get_f(case, "solver.pressure_abs_tol");
                if pa > 0.0 {
                    $s.pressure_solver.tol_abs = pa;
                }
                if pi > 0 {
                    $s.pressure_solver.max_iter = pi as usize;
                }
                $s.linear = crate::linsolver::options(case);
            }};
        }
        let mut base_body: Option<BodyForce> = None;
        cancel::point();
        let engine = if compressible {
            Engine::Compressible(Box::new(CompState::new(case, &geom)?))
        } else if vdens {
            Engine::VarDensity(Box::new(VdState::new(case, &geom, u, p, temp.clone(), &speeds)?))
        } else if vof_on {
            Engine::Vof(Box::new(VofState::new(case, &geom, u, p)?))
        } else if coupled_alg {
            let mut s = CoupledSettings::new(nu);
            if row_sum {
                s.schur = SchurDiagonal::RowSum;
            }
            s.convection = conv;
            s.alpha_u = get_f(case, "solver.alpha_u");
            s.p_ref = (p_ref_cell, get_f(case, "solver.p_ref_value"));
            let (mt, mi) = (
                get_f(case, "solver.pressure_rel_tol"),
                get_i(case, "solver.pressure_max_iter"),
            );
            if mt > 0.0 {
                s.linear.tol_rel = mt;
            }
            if mi > 0 {
                s.linear.max_iter = mi as usize;
            }
            // solid zones are excluded from the pressure-velocity system (ADR 0029 D3)
            let mask = cht
                .as_ref()
                .filter(|m| m.has_solids)
                .map(|m| m.label.iter().map(|&l| l > 0).collect::<Vec<bool>>());
            let first_solid = cht.as_ref().and_then(|m| m.names.first().cloned());
            let mut solver = CoupledSolver::with_solids(geom.clone(), u, p, s, mask).map_err(|e| match e {
                rcfd_core::Error::InvalidValue { path, reason } => {
                    let path = match (path.as_str(), &first_solid) {
                        ("solids", Some(n)) => format!("solids.{n}.zone"),
                        _ => path,
                    };
                    diag(&path, reason)
                }
                e => diag("solver.algorithm", e.to_string()),
            })?;
            solver.speed_scale = speed_scale;
            let bf = get_v(case, "physics.body_force", [0.0; 3]);
            if vec3::norm(bf) > 0.0 {
                let b = BodyForce::uniform(&geom, bf);
                solver.body_force = Some(b.clone());
                base_body = Some(b);
            }
            Engine::Coupled(Box::new(solver))
        } else if steady_alg {
            let coupling = if alg == "simple" {
                Coupling::Simple
            } else {
                Coupling::Simplec
            };
            let mut s = SimpleSettings::new(nu, coupling);
            s.per_component_rau = crate::component_opt::per_component(case);
            let wall = get_s(case, crate::wall_force::KEY);
            s.simplec_wall_compensation = wall != "false";
            s.wall_compensation_if_closed = wall == "auto";
            s.convection = conv;
            s.alpha_u = get_f(case, "solver.alpha_u");
            s.alpha_p = get_f(case, "solver.alpha_p");
            s.non_orth_correctors = get_i(case, "solver.non_orthogonal_correctors") as usize;
            s.simplec_non_orth_compensation = get_b(case, "solver.simplec_non_orthogonal_compensation");
            s.resistance_at_inlets = crate::porous_inlet::on(case);
            s.resistance_at_edges = crate::porous_inlet::edges(case);
            s.p_ref = (p_ref_cell, get_f(case, "solver.p_ref_value"));
            match get_s(case, "solver.h_operator").as_str() {
                "from_solution" => s.h_from_solution = true,
                "previous_iterate" => s.h_from_solution = false,
                _ if turb.is_some() => s.h_from_solution = true,
                _ => {}
            }
            linear_controls!(s);
            let mut solver = SimpleSolver::new(geom.clone(), u, p, s);
            // ADR 0077 F-H0 (opt-in): the momentum gradient takes the partner cell on periodic faces
            solver.periodic_gradient_partner = get_s(case, "solver.periodic_gradient") == "partner_cell";
            // ADR 0081 part L (opt-in): Barth-Jespersen-limited linear-upwind extrapolation of the momentum equation
            if get_s(case, "solver.linear_upwind_limiter") == "barth_jespersen" {
                solver.linear_upwind_limiter = Some(rcfd_fv::gradient::Limiter::BarthJespersen);
            }
            // ADR 0084 (opt-in): cell velocity correction reconstructed from the face flux correction
            solver.reconstructed_correction = get_s(case, "solver.velocity_correction") == "face_flux";
            // ADR 0102 (opt-in): SIMPLEC flux compensation on fixed-pressure and periodic boundary faces
            solver.simplec_boundary_compensation = get_b(case, "solver.simplec_boundary_compensation");
            // ADR 0193 (opt-in): the pressure-interpolation variant
            solver.pressure_interpolation = pressure_interpolation(case);
            let bf = get_v(case, "physics.body_force", [0.0; 3]);
            if vec3::norm(bf) > 0.0 {
                let b = BodyForce::uniform(&geom, bf);
                solver.body_force = Some(b.clone());
                base_body = Some(b);
            }
            let bulk = get_f(case, "solver.bulk_velocity");
            if bulk != 0.0 {
                let dir = get_v(case, "solver.bulk_direction", [1.0, 0.0, 0.0]);
                if vec3::norm(dir) == 0.0 {
                    return Err(diag(
                        "solver.bulk_direction",
                        "the direction of the bulk velocity must not be zero",
                    ));
                }
                solver.driver = Some(MeanVelocityDriver {
                    dir: vec3::unit(dir),
                    target: bulk,
                    accel: 0.0,
                });
            }
            solver.pseudo = match get_s(case, "solver.pseudo_mode").as_str() {
                "auto" => Some(PseudoMode::Auto),
                "local" => Some(PseudoMode::Local {
                    cfl: get_f(case, "solver.pseudo_cfl"),
                }),
                "physical" => Some(PseudoMode::Physical {
                    dt: get_f(case, "solver.pseudo_dt"),
                }),
                _ => None,
            }
            .map(|mode| PseudoTransient {
                mode,
                factor: get_f(case, "solver.pseudo_factor"),
            });
            let ctl = get_s(case, "solver.pseudo_control");
            if ctl == "ser" || ctl == "ser2" {
                if solver.pseudo.is_none() {
                    return Err(diag(
                        "solver.pseudo_control",
                        "the pseudo-time-step controller needs solver.pseudo_mode = \"auto\", \"local\" or \"physical\"",
                    ));
                }
                let cap = get_f(case, "solver.pseudo_scale_max");
                solver.pseudo_control = Some(if ctl == "ser2" {
                    rcfd_fv::simple::PseudoController::new_symmetric(cap)
                } else {
                    rcfd_fv::simple::PseudoController::new(cap)
                });
            }
            match get_s(case, "solver.residual_norm").as_str() {
                "backward" => solver.residual_norm = rcfd_fv::simple::ResidualNorm::Backward,
                "scaled" => solver.residual_norm = rcfd_fv::simple::ResidualNorm::Scaled,
                "balance" => solver.residual_norm = rcfd_fv::simple::ResidualNorm::Balance,
                "auto" => solver.residual_norm = rcfd_fv::simple::ResidualNorm::Auto,
                _ => {}
            }
            Engine::Steady(Box::new(solver))
        } else {
            let mut s = if alg == "pimple" {
                PimpleSettings::pimple(nu, get_i(case, "solver.n_outer") as usize)
            } else {
                PimpleSettings::piso(nu)
            };
            s.per_component_rau = crate::component_opt::per_component(case);
            s.convection = conv;
            s.n_correctors = get_i(case, "solver.n_correctors") as usize;
            s.non_orth_correctors = get_i(case, "solver.non_orthogonal_correctors") as usize;
            s.alpha_u = get_f(case, "solver.alpha_u");
            s.alpha_p = get_f(case, "solver.alpha_p");
            s.p_ref = (p_ref_cell, get_f(case, "solver.p_ref_value"));
            s.wall_stress = crate::wall_opts::wall_stress(case); // ADR 1313
            s.ddt_correction = get_b(case, "solver.ddt_correction");
            // ADR 0074 W1: the key also selects the component-consistent split of the transient kernel (ADR 0069 F3)
            s.component_diagonal = get_s(case, "solver.component_diagonal") == "corrected";
            // F-1253, ADR 1318: the momentum half of the key; `TurbState::new` hands over the other (checked in `turb::check`)
            s.rotational_periodic_implicit = turb::implicit_partner(case);
            s.full_viscous_stress = get_s(case, "solver.viscous_stress") == "full";
            let dcl = get_f(case, "solver.divergence_courant_limit");
            if dcl > 0.0 {
                s.divergence_courant_limit = dcl;
            }
            if get_s(case, "solver.time_advance") == "fractional_step" {
                s.fractional = Some(rcfd_fv::pimple::fractional::FractionalSettings {
                    incremental: get_s(case, "solver.fractional_form") != "chorin",
                    kim_moin: get_s(case, "solver.fractional_boundary") != "plain",
                });
            }
            linear_controls!(s);
            s.time_scheme = solver_time_scheme(case);
            // ADR 1573: symmetry planes and slip walls at any angle
            s.implicit_symmetry = crate::symmetry_opt::implicit(case);
            s.resistance_at_inlets = crate::porous_inlet::on(case);
            s.resistance_at_edges = crate::porous_inlet::edges(case);
            // ADR 0156: the adaptive corrector count (validated with the other engines below)
            let adaptive = get_s(case, "solver.corrector_control") == "adaptive";
            if adaptive {
                let mut c = rcfd_fv::pimple::CorrectorControl::registered();
                if matches!(s.time_scheme, TimeScheme::Bdf2 | TimeScheme::Bdf2Bounded) {
                    c.start = 2;
                }
                s.corrector_control = Some(c);
            }
            // ADR 1505 D1: the time term on periodic faces (checked in `periodic_ddt_opt::check`)
            crate::periodic_ddt_opt::apply(case, &mut s);
            // ADR 1404 D2: the consistent correctors (validated below)
            if let Some(flags) = crate::consistent_opts::flags(case) {
                // ADR 1386 D7: the component diagonal also on periodic patches and on a moving mesh (`consistent_opts::refusals`
                // keeps the other combinations of the first opt-in refused)
                s.consistent_periodic_extensions = true;
                s.consistent_moving_component_diagonal = true;
                s.set_consistent(flags);
            }
            // ADR 1471 D2: the central convection in the matrix (checked in `central_opt::check`)
            s.central_implicit = get_b(case, crate::central_opt::KEY);
            // ADR 0352 T: the step-consistent face coefficient of ADR 0245 (validated below)
            s.rhie_chow_step_consistent = get_b(case, "solver.rhie_chow.step_consistent");
            // ADR 1388 D1: the outer-iteration criterion (checked in `outer_opts::check`)
            (s.outer_pressure_tolerance, s.outer_scale_window) = crate::outer_opts::settings(case);
            // ADR 0077 part C: one pressure-lag estimate per run (warn by default; read-only); amendment 3: one corrector only,
            // the regime of the ADR 0073 model; not with the adaptive count, which supersedes it (ADR 0156 D5)
            let lag = get_s(case, "solver.pressure_lag_check");
            if lag != "off" && s.n_correctors == 1 && !adaptive {
                use rcfd_fv::pimple::{LagAction, LagCheck};
                let mut c = LagCheck::new(
                    0,
                    if lag == "raise" {
                        LagAction::Raise
                    } else {
                        LagAction::Warn
                    },
                );
                if matches!(s.time_scheme, TimeScheme::Bdf2 | TimeScheme::Bdf2Bounded) {
                    c.start = 2;
                }
                s.pressure_lag_check = Some(c);
                // F-1273, ADR 1316: on every moving mesh, and again when the diffusion or the flow has grown
                s.moving_mesh_lag = true;
                s.lag_follow = Some(Default::default());
            }
            s.amg_pressure = geom.n_cells() > 2000;
            // ADR 0183 P-A (opt-in): the Barth-Jespersen-limited linear-upwind extrapolation of the momentum convection
            if get_s(case, "solver.linear_upwind_limiter") == "barth_jespersen" {
                s.linear_upwind_limiter = Some(rcfd_fv::gradient::Limiter::BarthJespersen);
            }
            // ADR 1544 D1: the scheme on periodic faces (checked in `periodic_scheme_opt::check`)
            crate::periodic_scheme_opt::apply(case, &geom, &mut s)?;
            Engine::Transient(Box::new(PimpleSolver::new(geom.clone(), u, p, s)))
        };
        let limiter_engine = matches!(engine, Engine::Steady(_) | Engine::VarDensity(_))
            || (matches!(engine, Engine::Transient(_)) && get_s(case, "solver.time_advance") != "fractional_step");
        if get_s(case, "solver.linear_upwind_limiter") != "none"
            && !(limiter_engine && conv == ConvScheme::LinearUpwind)
        {
            return Err(diag(
                "solver.linear_upwind_limiter",
                "the limiter applies only to solver.convection = \"linear_upwind\" with solver.algorithm = \"simple\", \"simplec\", \"piso\" or \"pimple\" (constant density, not with solver.time_advance = \"fractional_step\"; or a gas of variable density)",
            ));
        }
        if get_s(case, "solver.velocity_correction") != "gradient" && !matches!(engine, Engine::Steady(_)) {
            return Err(diag(
                "solver.velocity_correction",
                "face_flux applies only to the steady incompressible solver (solver.algorithm = \"simple\" or \"simplec\", constant density)",
            ));
        }
        if get_s(case, crate::wall_force::KEY) == "true" && !matches!(engine, Engine::Steady(_)) {
            return Err(diag(
                crate::wall_force::KEY,
                format!("acts on the steady incompressible solver only (solver.algorithm = \"simplec\" with constant density), not on \"{alg}\" as set up here (ADR 1539)"),
            ));
        }
        let compensates = match &engine {
            Engine::Steady(_) => true,
            Engine::VarDensity(v) => v.solver.settings.transient.is_none(),
            _ => false,
        };
        if get_b(case, "solver.simplec_boundary_compensation") && !compensates {
            return Err(diag(
                "solver.simplec_boundary_compensation",
                "the boundary compensation applies only to the steady solvers of constant and of variable density (solver.algorithm = \"simplec\")",
            ));
        }
        let steady = steady_alg || coupled_alg || matches!(&engine, Engine::Compressible(c) if c.steady);
        let transient_alg = matches!(alg.as_str(), "piso" | "pimple");
        let energy = if energy_on && !vdens && (steady_alg || transient_alg || coupled_alg) {
            let rho = get_f(case, "physics.rho");
            let (cp, kth) = (get_f(case, "physics.cp"), get_f(case, "physics.conductivity"));
            let mut solver = EnergySolver::new(geom.clone(), temp, kth / (rho * cp));
            solver.convection = conv;
            solver.relax = get_f(case, "energy.relax");
            // ADR 0190 K4: the gradient options of the diffusion term (None without the keys)
            solver.gradient = gradient_options(case);
            solver.coupled = crate::periodic_scheme_opt::internal(case); // ADR 1562 D2
            let turbulent = wall_heat::TurbulentHeat::from_case(case, &solver);
            solver.advective = turbulent.is_some(); // ADR 1852 D9
            if turbulent.is_some() && get_s(case, "solver.linear_upwind_limiter") == "barth_jespersen" {
                solver.limiter = Some(rcfd_fv::gradient::Limiter::BarthJespersen);
                // ADR 1852 D5
            }
            // ADR 1880 D1: its own key
            if !Quantity::Temperature.auto(case) {
                solver.limiter = Quantity::Temperature.limiter(case);
            }
            if transient_alg {
                // linear for the frozen flux, solved tightly every step
                solver.solver.tol_rel = 1e-10;
                solver.solver.tol_abs = 1e-300;
                solver.solver.max_iter = 2000;
            }
            if let Some(m) = &cht {
                m.configure(&geom, &mut solver);
            }
            let hold = Hold::temperature(case, &mut solver.relax, solver.ddt_weight.clone());
            Some(EnergyState {
                solver,
                beta: get_f(case, "physics.thermal_expansion"),
                gravity: get_v(case, "physics.gravity", [0.0; 3]),
                t_ref: get_f(case, "physics.reference_temperature"),
                buoyancy: get_b(case, "energy.buoyancy"),
                k: kth,
                rho_cp: rho * cp,
                res_t: 1.0,
                hold,
                settled: false,
                // a turbulent run has the rule of ADR 1852 D8 (`TurbulentHeat::grown`)
                guard: match &turbulent {
                    Some(_) => GrowthGuard::default(),
                    None => GrowthGuard::of(case, false),
                },
                turbulent,
                notice: None,
            })
        } else {
            None
        };
        let mut engine = engine;
        if let Some(phi) = cht.as_ref().and_then(|m| m.frozen_flux.as_ref()) {
            match &mut engine {
                Engine::Steady(s) => s.phi = phi.clone(),
                Engine::Transient(s) => s.phi = phi.clone(),
                _ => {}
            }
        }
        let dt = get_f(case, "solver.dt");
        let max_cfl = get_f(case, "solver.max_courant");
        for (name, role, flag) in [
            (&udf_momentum, "a momentum source", "momentum_source"),
            (&udf_viscosity, "a viscosity", "viscosity"),
            (&udf_conductivity, "a conductivity", "conductivity"),
            (&udf_energy, "an energy source", "energy_source"),
        ] {
            if let Some(n) = name {
                if !steady_alg {
                    return Err(diag(
                        &format!("udf.{n}.{flag}"),
                        format!("a user function can supply {role} only in steady SIMPLE/SIMPLEC runs"),
                    ));
                }
            }
        }
        if let (Some((sc, _)), false) = (udf_scalar.first(), steady_alg) {
            return Err(diag(
                &format!("scalars.{sc}.source_udf"),
                "a user function can supply a scalar source only in steady SIMPLE/SIMPLEC runs",
            ));
        }
        for (name, flag) in [(&udf_conductivity, "conductivity"), (&udf_energy, "energy_source")] {
            if let Some(n) = name {
                let path = format!("udf.{n}.{flag}");
                if !energy_on {
                    return Err(diag(&path, "needs energy.enabled = true"));
                }
                if cht.is_some() || crate::radiation::enabled(case) {
                    return Err(diag(
                        &path,
                        "cannot be combined with conjugate heat transfer or radiation in this version",
                    ));
                }
            }
        }
        if let Some(n) = &udf_conductivity {
            if let Some(b) = case
                .tree
                .names("boundaries")
                .unwrap_or_default()
                .into_iter()
                .find(|b| get_s(case, &format!("boundaries.{b}.temperature")) == "heat_flux")
            {
                return Err(diag(
                    &format!("udf.{n}.conductivity"),
                    format!("cannot be combined with the heat_flux boundary '{b}' (it uses physics.conductivity)"),
                ));
            }
        }
        if let (Some(n), false) = (&udf_init, crate::init::method(case) == "uniform") {
            return Err(diag(
                &format!("udf.{n}.initialise"),
                "an initialise user function needs initial.method = \"uniform\"",
            ));
        }
        if let (Some(n), true) = (&udf_viscosity, turb.is_some()) {
            return Err(diag(
                &format!("udf.{n}.viscosity"),
                "a user-function viscosity cannot be combined with a turbulence model",
            ));
        }
        let stats = Statistics::from_case(case, n_cells);
        if stats.is_some() && !matches!(engine, Engine::Transient(_)) {
            return Err(diag(
                "statistics.enabled",
                "statistics are collected by the transient incompressible algorithms (piso, pimple)",
            ));
        }
        let mut rheology = Rheology::from_case(case);
        // ADR 0212 D4: one viscosity per periodic pair for the viscosity law (R1' allows pair on a laminar run with a law); an
        // error of the pairing is located at the key (R3)
        if let Some(r) = rheology
            .as_mut()
            .filter(|_| get_s(case, turb::PERIODIC_SEAM_KEY) == "pair")
        {
            let pairs = geom
                .periodic_pairs()
                .map_err(|e| diag(turb::PERIODIC_SEAM_KEY, e.to_string()))?;
            r.set_seam_pairs(Some(pairs));
        }
        // ADR 0227 D4: the same for the property viscosity and the user-function viscosity (R1'' allows pair on a laminar run with
        // either); an error of the pairing is located at the key (R3)
        let seam_pair = get_s(case, turb::PERIODIC_SEAM_KEY) == "pair";
        let mut props = Properties::from_case(case);
        if let Some(pr) = props.as_mut().filter(|pr| seam_pair && pr.has_viscosity()) {
            let pairs = geom
                .periodic_pairs()
                .map_err(|e| diag(turb::PERIODIC_SEAM_KEY, e.to_string()))?;
            pr.set_seam_pairs(Some(pairs));
        }
        let udf_seam = match (seam_pair, &udf_viscosity) {
            (true, Some(_)) => Some(
                geom.periodic_pairs()
                    .map_err(|e| diag(turb::PERIODIC_SEAM_KEY, e.to_string()))?,
            ),
            _ => None,
        };
        if let (Some(_), Some(n)) = (&rheology, &udf_viscosity) {
            return Err(diag(
                &format!("udf.{n}.viscosity"),
                "a user-function viscosity cannot be combined with rheology.model / rheology.shift",
            ));
        }
        if (compressible || vdens || vof_on) && !udfs.is_empty() {
            return Err(diag(
                "udf",
                "user functions are not supported by the compressible solver",
            ));
        }
        if coupled_alg {
            for (present, path, what) in [
                (turb.is_some(), "turbulence.model", "a turbulence model"),
                (rheology.is_some(), "rheology.model", "non-Newtonian rheology"),
                (
                    udf_momentum.is_some() || udf_viscosity.is_some(),
                    "udf",
                    "user functions",
                ),
                (
                    crate::sources::enabled(case) && !crate::sources::all_mrf_transient_coupled(case),
                    "sources",
                    "momentum sources",
                ),
                (crate::lumped::enabled(case), "components", "lumped components"),
                (crate::radiation::enabled(case), "radiation.model", "radiation"),
            ] {
                if present {
                    return Err(diag(
                        path,
                        format!("{what} is not supported by solver.algorithm = \"coupled\" (closed-domain laminar flow only)"),
                    ));
                }
            }
        }
        let scalars = if compressible || vdens {
            None
        } else {
            ScalarState::from_case(case, &geom, conv, nu)?
        };
        let chem = if compressible || vdens {
            None
        } else {
            ChemState::from_case(case)?
        };
        let electric = if compressible || vdens {
            None
        } else {
            ElectricState::from_case(case, &geom, cht.as_ref())?
        };
        let phase = if compressible || vdens {
            None
        } else {
            PhaseState::from_case(case, cht.as_ref())?
        };
        let zone_sources = if compressible || vdens {
            None
        } else {
            ZoneSources::from_case(case, &geom)?
        };
        let sources = if compressible || vdens {
            None
        } else {
            Sources::from_case(case, &geom, init_fields.as_ref())?
        };
        // F-1484, ADR 1612: a rotating_frame zone that ends inside the mesh without a change of the frame
        let edges = crate::frame_change::open_edges(case, &geom, init_fields.as_ref());
        if !edges.is_empty() {
            return Err(edges);
        }
        // ADR 0183 P-C: a rotating frame on the transient engine (pimple; sources::check refuses it with piso) gets the seam
        // body-force pair mean of rAU (ADR 0080); other sources leave it off
        if let (Engine::Transient(s), Some(src)) = (&mut engine, &sources) {
            if src.has_rotating_frame() {
                s.settings.coupled_body_pair_mean = true;
            }
            src.start_frames(s)?;
            // F-126 (ADR 1109): an MRF zone on piso / pimple (sources::check lets one through only with transient_coupled)
            s.conv_flux_offset = src.frame_flux.clone();
        }
        if let (Engine::Coupled(s), Some(src)) = (&mut engine, &sources) {
            // F-126 (ADR 1109): an MRF zone on coupled, as above
            s.conv_flux_offset = src.frame_flux.clone();
        }
        let components = if compressible || vdens {
            None
        } else {
            Components::from_case(case, &geom)?
        };
        let radiation = match (&energy, compressible || vdens) {
            (Some(en), false) => Radiation::from_case(case, &geom, &en.solver.t.values),
            _ => None,
        };
        let dynmesh = crate::dynmesh::DynMesh::from_case(case, &geom)?;
        // F-1655, ADR 1736
        if dynmesh.is_some() {
            let mode = crate::dynmesh::uneven_steps(case);
            match &mut engine {
                Engine::Transient(s) => s.set_uneven_steps(mode),
                Engine::VarDensity(v) => v.solver.set_uneven_steps(mode),
                _ => {}
            }
        }
        // F-259, ADR 0191 W2: a transient compressible run moves its mesh too
        let moving_compressible = matches!(&engine, Engine::Compressible(c) if !c.steady);
        if dynmesh.is_some() && matches!(engine, Engine::Compressible(_)) && !moving_compressible {
            return Err(diag(
                "dynamic_mesh.enabled",
                "a moving mesh needs compressible.mode = \"transient\" (ADR 0191)",
            ));
        }
        // F-1504, ADR 1663: and the transient variable-density solver
        let moving_gas = matches!(&engine, Engine::VarDensity(v) if v.solver.settings.transient.is_some());
        if dynmesh.is_some() && !matches!(engine, Engine::Transient(_)) && !moving_compressible && !moving_gas {
            return Err(diag(
                "dynamic_mesh.enabled",
                "needs a transient incompressible run (solver.algorithm = piso or pimple)",
            ));
        }
        if dynmesh.as_ref().is_some_and(|d| d.layered()) && matches!(engine, Engine::Transient(_)) {
            // ADR 0257 D5 N6: a layer event changes the cell and face counts; these objects are sized to the mesh
            let sized = [
                (!expr_bcs.is_empty(), "a velocity expression on a patch"),
                (catalogue.is_some(), "a boundary-condition catalogue entry"),
                (components.is_some(), "lumped components"),
                (!marangoni.is_empty(), "a Marangoni stress"),
                (!udfs.is_empty(), "user functions"),
                (base_body.is_some(), "a body force"),
            ];
            if let Some((_, what)) = sized.iter().find(|(on, _)| *on) {
                return Err(diag(
                    "dynamic_mesh.deformation",
                    format!("layering with piso / pimple is not available with {what} (sized to the mesh, which a layer event replaces; ADR 0257)"),
                ));
            }
        }
        if dynmesh.as_ref().is_some_and(|d| d.changes_mesh()) {
            // F-1509, ADR 1673, amendment 3: as for a layer event, what is sized to the mesh
            let sized = [
                (!expr_bcs.is_empty(), "a velocity expression on a patch"),
                (catalogue.is_some(), "a boundary-condition catalogue entry"),
                (components.is_some(), "lumped components"),
                (!marangoni.is_empty(), "a Marangoni stress"),
                (!udfs.is_empty(), "user functions"),
            ];
            if let Some((_, what)) = sized.iter().find(|(on, _)| *on) {
                return Err(diag(
                    crate::dynmesh::MESHES,
                    format!("a change of mesh is not available with {what}, which is sized to the mesh (ADR 1673)"),
                ));
            }
        }
        if get_s(case, "solver.time_advance") == "fractional_step" {
            let why = if !matches!(&engine, Engine::Transient(_)) || alg != "piso" {
                Some("needs solver.algorithm = \"piso\" (a non-iterative step has no outer iterations)")
            } else if energy.is_some() {
                Some("is not available with energy.enabled (no body-force term in the projection)")
            } else if turb.is_some() {
                Some("is not available with a turbulence model")
            } else if rheology.is_some() {
                Some("is not available with rheology")
            } else if base_body.is_some() {
                Some("is not available with physics.body_force")
            } else if dynmesh.is_some() {
                Some("is not available with dynamic_mesh")
            } else if get_s(case, "solver.viscous_stress") == "full" {
                Some("is not available with solver.viscous_stress = \"full\"")
            } else if get_s(case, "solver.time_scheme") == "bdf2_bounded" {
                Some("is not available with solver.time_scheme = \"bdf2_bounded\" (use euler or bdf2)")
            } else {
                None
            };
            if let Some(w) = why {
                return Err(diag("solver.time_advance", format!("fractional_step {w}")));
            }
        }
        if get_s(case, "solver.corrector_control") == "adaptive" {
            // ADR 0156 D5: a property of the incompressible PISO/PIMPLE corrector loop
            let why = if !matches!(&engine, Engine::Transient(_)) || !matches!(alg.as_str(), "piso" | "pimple") {
                Some("needs the incompressible transient solver: solver.algorithm = \"piso\" or \"pimple\" with constant density, not VOF")
            } else if get_s(case, "solver.time_advance") == "fractional_step" {
                Some("is not available with solver.time_advance = \"fractional_step\" (a non-iterative step has no correctors)")
            } else if dynmesh.is_some() {
                Some("is not available with dynamic_mesh (the pressure-lag estimate is not defined on a moving mesh)")
            } else if get_f(case, "solver.error_tolerance") > 0.0 {
                Some("is not available with solver.error_tolerance (step doubling restores the state of trial steps)")
            } else {
                None
            };
            if let Some(w) = why {
                return Err(diag("solver.corrector_control", format!("adaptive {w}")));
            }
        }
        // ADR 0193 K3 R4, ADR 1404 D3: what gives the flow a body force
        let body = base_body.is_some()
            || energy
                .as_ref()
                .is_some_and(|e| e.buoyancy && vec3::norm(e.gravity) > 0.0)
            || udf_momentum.is_some()
            || sources.as_ref().is_some_and(|s| s.has_force())
            || get_f(case, "solver.bulk_velocity") != 0.0
            || crate::particles::two_way(case);
        if let Some(flags) = crate::consistent_opts::flags(case) {
            // ADR 0223 E5, ADR 1404 D3: the combinations the consistent correctors refuse, as located errors
            let solver = match &engine {
                Engine::Transient(s) if matches!(alg.as_str(), "piso" | "pimple") => Some(s),
                _ => None,
            };
            let ctx = solver.map(|s| rcfd_fv::pimple::ConsistentContext {
                fractional: s.settings.fractional.is_some(),
                non_orth_correctors: s.settings.non_orth_correctors,
                gradient_pressure: gradient_selected(case, "pressure").is_some(),
                component_diagonal: s.settings.component_diagonal,
                body_force: body,
                face_jump: components.is_some(),
                periodic_faces: (0..geom.mesh.patches().len())
                    .any(|i| geom.periodic_partner[i].is_some() && s.p.bc(i).is_coupled()),
                moving_mesh: dynmesh.is_some() || sliding::present(case),
            });
            let errs = crate::consistent_opts::refusals(&flags, ctx.as_ref());
            if !errs.is_empty() {
                return Err(errs);
            }
        }
        if get_b(case, "solver.rhie_chow.step_consistent") {
            // ADR 0352 T: the combinations the step-consistent face coefficient is not checked or has no effect with
            let why = if !matches!(&engine, Engine::Transient(_)) || !matches!(alg.as_str(), "piso" | "pimple") {
                Some("needs the incompressible transient solver: solver.algorithm = \"piso\" or \"pimple\" with constant density, not VOF or compressible")
            } else if get_s(case, "solver.time_advance") == "fractional_step" {
                Some("is not available with solver.time_advance = \"fractional_step\" (its face coefficient is uniform, so it would change nothing; ADR 0352 D5)")
            } else if components.is_some() {
                Some("is not available with lumped components (their face jumps; ADR 0352)")
            } else {
                None
            };
            if let Some(w) = why {
                return Err(diag("solver.rhie_chow.step_consistent", format!("true {w}")));
            }
        }
        {
            // ADR 0190 K5 R2 to R4: prescribed flow sweeps the energy only (Simulation::step)
            let frozen = cht.as_ref().is_some_and(|c| c.frozen_flux.is_some());
            let takes = (energy.is_some() && phase.is_none())
                || (!frozen && scalars.as_ref().is_some_and(ScalarState::sweeps_any));
            // ADR 0204 K5 R5 to R8, then ADR 0190's rules (R2 and R3 only without a selector)
            let selected = check_gradient_equations(
                case,
                conv,
                &EquationFacts {
                    flow_kernel: matches!(engine, Engine::Steady(_) | Engine::Transient(_))
                        && !frozen
                        && get_s(case, "solver.time_advance") != "fractional_step",
                    turbulence: turb.is_some() && !frozen,
                    electric: electric.is_some(),
                },
            )?;
            check_gradient_options(case, conv, takes, selected)?;
            // ADR 0204 K4: the options of the momentum Laplacian and of the pressure equation (`None` without the selectors)
            match &mut engine {
                Engine::Steady(s) => {
                    s.gradient_momentum = gradient_selected(case, "momentum");
                    s.gradient_pressure = gradient_selected(case, "pressure");
                }
                Engine::Transient(s) => {
                    s.settings.gradient_momentum = gradient_selected(case, "momentum");
                    s.settings.gradient_pressure = gradient_selected(case, "pressure");
                }
                _ => {}
            }
            // F-1447, ADR 1583
            let offset = crate::wall_opts::wall_cell_offset(case);
            match &mut engine {
                Engine::Steady(s) => s.wall_cell_offset = offset,
                Engine::Coupled(s) => s.wall_cell_offset = offset,
                Engine::Transient(s) => s.settings.wall_cell_offset = offset,
                _ => {}
            }
            // ADR 0193 K3 R2 to R4
            check_pressure_interpolation(
                case,
                matches!(engine, Engine::Steady(_)) && !frozen,
                body,
                sources.as_ref().is_some_and(|s| s.wall_pressure_trapezoid),
            )?;
        }
        let timectl = {
            let transient = matches!(engine, Engine::Transient(_)) && !compressible;
            let plain = energy.is_none()
                && turb.is_none()
                && scalars.is_none()
                && rheology.is_none()
                && sources.is_none()
                && components.is_none()
                && dynmesh.is_none()
                && stats.is_none()
                && expr_bcs.is_empty()
                && chem.is_none()
                && catalogue.is_none();
            crate::timectl::from_case(case, transient, plain, dt, get_f(case, "solver.end_time"))?
        };
        // ADR 0077 part A: the steady kernels are observed by the divergence guard
        let steady_guard = matches!(engine, Engine::Steady(_) | Engine::Coupled(_))
            .then(|| rcfd_fv::simple::SteadyGuard::new(get_s(case, "solver.steady_divergence_guard") != "off"));
        let mut sim = Simulation {
            case: case.clone(),
            geom,
            dynmesh,
            engine,
            wall_stress: crate::wall_opts::wall_stress(case),
            wall_cell_offset: crate::wall_opts::wall_cell_offset(case),
            monitors: MonitorStore::new(if steady { "iteration" } else { "time" }),
            no_value: Vec::new(),
            reports,
            expr_bcs,
            marangoni,
            catalogue,
            energy,
            turb,
            base_body,
            udfs,
            udf_momentum,
            udf_viscosity,
            udf_seam,
            udf_monitors,
            udf_conductivity,
            udf_energy,
            udf_scalar,
            udf_at_end,
            rheology,
            sources,
            components,
            radiation,
            scalars,
            chem,
            zone_sources,
            cht,
            electric,
            phase,
            particles: None,
            two_way: None,
            mixing: None,
            frozen_iter: 0,
            props,
            t_init: get_f(case, "initial.temperature"),
            stats,
            means: None,
            report_exprs,
            report_syms,
            nu,
            rho: get_f(case, "physics.rho"),
            max_iter: get_i(case, "solver.max_iterations") as usize,
            end_time: get_f(case, "solver.end_time"),
            dt,
            cfl: (!steady && !compressible && max_cfl > 0.0).then_some(CflController {
                max_cfl,
                max_dt: dt,
                min_dt: dt * 1e-3,
                growth: 1.2,
            }),
            timectl,
            landed_taken: 0,
            tol_u: get_f(case, "solver.tolerance_u"),
            tol_p: get_f(case, "solver.tolerance_p"),
            done: false,
            converged: false,
            last: None,
            conditions,
            combine: if get_s(case, "solver.stop_when") == "all" {
                Combine::All
            } else {
                Combine::Any
            },
            min_iterations: get_i(case, "solver.min_iterations").max(0) as usize,
            stop_reason: None,
            failure: None,
            steady_guard,
            steady_diverged: None,
            pace: Default::default(),
            growth: Default::default(),
            standing: Default::default(),
            range: Default::default(),
            range_stop: false,
            values: Default::default(),
            broken: None,
            fallback_said: None,
            lagging: None,
            loose: Default::default(),
            unsettled: Default::default(),
            pressure_floor: crate::pressure_floor::PressureFloor::new(get_f(case, "solver.pressure_abs_tol") > 0.0),
            steady_floor: Default::default(),
            flow_tol: crate::flow_tol_opt::settings(case),
            mode: Default::default(),
            start_speed: 0.0,
            lag_reported: 0,
            corrector_reported: 0,
            landing_warnings: Vec::new(),
            time_snap: None,
            limit_t,
            limit_s,
            clipped: 0,
            adapt: None,
            sliding: None,
            overset: None,
        };
        if let Some(sc) = &mut sim.scalars {
            let ctx = StepCtx {
                zone: None,
                temperature: sim.energy.as_ref().map(|e| e.solver.t.values.as_slice()),
                time: 0.0,
            };
            sc.update_algebraic(&ctx);
        }
        // F-1309, ADR 1409 D2: the key is the library's call
        if crate::numbering_opt::on(case) {
            sim.set_independent_of_numbering(true)
                .map_err(|e| diag(crate::numbering_opt::KEY, e))?;
        }
        sim.apply_initial_method(case)?;
        if crate::particles::enabled(case) {
            if sim.dynmesh.is_some() {
                return Err(diag(
                    "particles.enabled",
                    "particle tracking is not available with dynamic_mesh.enabled (the mesh moves under the tracker)",
                ));
            }
            let tracker = crate::particles::build_tracker(case, &sim)?;
            if matches!(sim.engine, Engine::Transient(_)) {
                sim.particles = Some(crate::particle_run::ParticleRun::new(case, tracker, sim.time()));
            } else if crate::particles::two_way(case) {
                if !matches!(sim.engine, Engine::Steady(_)) {
                    return Err(diag(
                        "particles.two_way",
                        "two-way coupling is available with the simple, simplec, piso and pimple algorithms",
                    ));
                }
                sim.two_way = Some(crate::particle_coupling::SteadyCoupling::new(
                    case,
                    sim.geom.mesh.n_cells(),
                ));
            }
        }
        if crate::mixing_run::enabled(case) {
            // F-126 (ADR 1109): with mixing_plane.transient_coupled also the transient and the coupled engine
            // F-1206 (ADR 1483): with compressible.mixing_plane also the compressible one
            let opt_in = match &sim.engine {
                Engine::Transient(_) | Engine::Coupled(_) => crate::mixing_run::transient_coupled(case),
                Engine::Compressible(_) => crate::mixing_run::compressible(case),
                _ => false,
            };
            if !matches!(sim.engine, Engine::Steady(_)) && !opt_in {
                return Err(diag(
                    "mixing_plane.enabled",
                    "the mixing plane is available with the steady simple and simplec algorithms",
                ));
            }
            sim.mixing = Some(crate::mixing_run::MixingRun::new(case, &sim.geom)?);
        }
        sim.means = sim.new_iteration_means(case)?;
        let mut post_diags = crate::postproc::check_sim(&sim);
        post_diags.extend(sim.level_refusals(case));
        post_diags.extend(crate::decomp::check_mesh(case, &sim.geom.mesh));
        if !post_diags.is_empty() {
            return Err(post_diags);
        }
        sim.take_planes_at_face_centres();
        if let Engine::Steady(s) = &sim.engine {
            let walls = s.u.boundary_values(&sim.geom);
            sim.start_speed =
                s.u.values
                    .iter()
                    .chain(&walls)
                    .map(|v| vec3::norm(*v))
                    .fold(0.0, f64::max);
        }
        Ok(sim)
    }

    /// `solver.symmetry_face_value = "face_centre"` (F-1762, ADR 1818), for the fields the run has now.
    fn take_planes_at_face_centres(&mut self) {
        let Engine::Steady(s) = &mut self.engine else { return };
        if !crate::symmetry_face_opt::on(&self.case) {
            return;
        }
        let (g, names) = (&self.geom, crate::symmetry_face_opt::planes(&self.geom, &s.u));
        let known = "the names are those of patches of this mesh";
        s.u.value_at_face_centre(g, &names).expect(known);
        if let Some(t) = &mut self.turb {
            let fields: Vec<&str> = t.model.scalars().iter().map(|(n, _)| *n).collect();
            for f in fields {
                if let Some(f) = t.model.scalar_mut(f) {
                    f.value_at_face_centre(g, &names).expect(known);
                }
            }
        }
        let scalars = self.scalars.iter_mut().flat_map(ScalarState::fields_mut);
        for f in scalars.chain(self.energy.iter_mut().map(|e| &mut e.solver.t)) {
            f.value_at_face_centre(g, &names).expect(known);
        }
    }

    /// The refusals of a steady run whose temperature or scalars have no level and no steady solution (F-1330, ADR 1401).
    fn level_refusals(&mut self, case: &Case) -> Vec<Diagnostic> {
        let geom = self.geom.clone();
        let (u, p, frozen) = match &self.engine {
            Engine::Steady(s) => (&s.u, &s.p, self.cht.as_ref().and_then(|c| c.frozen_flux.as_deref())),
            Engine::Coupled(s) => (&s.u, &s.p, None),
            Engine::Transient(_) => {
                let ctx = StepCtx {
                    zone: self.zone_sources.as_ref(),
                    temperature: self.energy.as_ref().map(|e| e.solver.t.values.as_slice()),
                    time: 0.0,
                };
                let sc = self.scalars.as_mut();
                return sc.map_or_else(Vec::new, |sc| sc.refusals(case, &ctx, false, true));
            }
            _ => return Vec::new(),
        };
        let boundary = geom.n_internal..geom.mesh.n_faces();
        let open = match frozen {
            Some(phi) => {
                let largest = phi.iter().fold(0.0f64, |m, x| m.max(x.abs()));
                let mut own = boundary.filter(|&f| !geom.empty[f] && !geom.coupled_face[f - geom.n_internal]);
                own.any(|f| phi[f].abs() > 1e-12 * largest)
            }
            None => {
                let bc = rcfd_fv::pressure::pressure_bc(&geom, u, p);
                let ub = u.boundary_values(&geom);
                let sf = geom.mesh.face_area_vectors();
                boundary.filter(|&f| !geom.empty[f]).any(|f| {
                    let i = f - geom.n_internal;
                    let through = rcfd_core::vec3::dot(ub[i], sf[f]).abs();
                    let full = rcfd_core::vec3::norm(ub[i]) * rcfd_core::vec3::norm(sf[f]);
                    bc.coupled[i].is_none() && (!bc.fixed_u[i] || through > 1e-9 * full)
                })
            }
        };
        let mut out = Vec::new();
        if let Some(en) = &self.energy {
            let s = &en.solver;
            let mut source = self
                .zone_sources
                .as_ref()
                .and_then(|z| z.terms(None, 0.0))
                .map(|z| z.source);
            // a second copy of the potential: solving the one of the run would change its first iterate
            if let Ok(Some(mut el)) = ElectricState::from_case(case, &geom, self.cht.as_ref()) {
                if let Ok(Some(heat)) = el.update(&geom, &s.t.values) {
                    let all = source.get_or_insert_with(|| vec![0.0; heat.len()]);
                    all.iter_mut().zip(&heat).for_each(|(a, h)| *a += h);
                }
            }
            let gamma = |f: usize| s.alpha_face.as_ref().map_or(s.alpha, |a| a[f]);
            let name = ("energy", "the temperature");
            out.extend(crate::level::refusal(
                case,
                &geom,
                &s.t,
                &gamma,
                source.as_deref(),
                name,
                open,
            ));
        }
        let ctx = StepCtx {
            zone: self.zone_sources.as_ref(),
            temperature: self.energy.as_ref().map(|e| e.solver.t.values.as_slice()),
            time: 0.0,
        };
        if let Some(sc) = &mut self.scalars {
            out.extend(sc.refusals(case, &ctx, open, false));
        }
        out.extend(self.radiation.as_ref().and_then(Radiation::refusal));
        out
    }

    /// Localised turbulence initialisation (`initial.patches` with a turbulence variable) and `initial.method`
    /// (potential flow, coarse pre-solve); ADR 0019 D1.
    fn apply_initial_method(&mut self, case: &Case) -> std::result::Result<(), Vec<Diagnostic>> {
        let mut errs = Vec::new();
        for n in case.tree.names("initial.patches").unwrap_or_default() {
            let path = |f: &str| format!("initial.patches.{n}.{f}");
            let var = get_s(case, &path("variable"));
            if !crate::registers::TURBULENCE_VARIABLES.contains(&var.as_str()) {
                continue;
            }
            let vals: Vec<f64> = case
                .tree
                .get(&path("value"))
                .ok()
                .and_then(|v| v.as_array().cloned())
                .map(|a| a.iter().filter_map(|x| x.as_f64()).collect())
                .unwrap_or_default();
            if vals.len() != 1 {
                errs.push(
                    diag(
                        &path("value"),
                        format!("expected 1 number for {var}, found {}", vals.len()),
                    )[0]
                    .clone(),
                );
                continue;
            }
            // F-1503, ADR 1646: the model of the variable-density solver
            let mut gas = match &self.engine {
                Engine::VarDensity(v) => v.sst(),
                _ => None,
            };
            if let Some(m) = gas.as_mut() {
                let q = match var.as_str() {
                    "k" => &mut m.k,
                    "omega" => &mut m.omega,
                    _ => {
                        let why = format!("the turbulence model 'k_omega_sst' has no field '{var}' (fields: k, omega)");
                        errs.extend(diag(&path("variable"), why));
                        continue;
                    }
                };
                match crate::registers::zone_from_setting(case, &path("register"), &self.geom.mesh, None) {
                    Ok(mask) => {
                        let cells = q.field.values.iter_mut().zip(&mask);
                        cells.filter(|(_, m)| **m).for_each(|(x, _)| *x = vals[0]);
                    }
                    Err(e) => errs.push(e),
                }
                continue;
            }
            drop(gas);
            let Some(t) = self.turb.as_mut() else {
                errs.push(
                    diag(
                        &path("variable"),
                        format!("{var} needs a turbulence model (turbulence.model)"),
                    )[0]
                    .clone(),
                );
                continue;
            };
            let mask = match crate::registers::zone_from_setting(case, &path("register"), &self.geom.mesh, None) {
                Ok(m) => m,
                Err(e) => {
                    errs.push(e);
                    continue;
                }
            };
            let field = if var == "nutilde" { "nuTilda" } else { var.as_str() };
            match t.model.scalar_mut(field) {
                Some(f) => {
                    for (v, m) in f.values.iter_mut().zip(&mask) {
                        if *m {
                            *v = vals[0];
                        }
                    }
                }
                None => {
                    let have: Vec<&str> = t.model.scalars().iter().map(|(n, _)| *n).collect();
                    errs.push(
                        diag(
                            &path("variable"),
                            format!(
                                "the turbulence model '{}' has no field '{var}' (fields: {})",
                                t.model.key(),
                                have.join(", ")
                            ),
                        )[0]
                        .clone(),
                    );
                }
            }
        }
        if !errs.is_empty() {
            return Err(errs);
        }
        let method = crate::init::method(case);
        if method == "uniform" {
            return Ok(());
        }
        if !matches!(self.engine, Engine::Steady(_)) {
            return Err(diag(
                "initial.method",
                format!("initial.method = \"{method}\" is available with the steady algorithms simple and simplec"),
            ));
        }
        if method == "potential" {
            let Engine::Steady(s) = &mut self.engine else {
                unreachable!()
            };
            let (u, p) = crate::init::potential_fields(case, &self.geom, &s.u)?;
            s.set_fields(u, p).map_err(|e| diag("initial.method", e.to_string()))?;
            return Ok(());
        }
        // coarse pre-solve
        let coarse_case = crate::init::coarse_case(case)?;
        let mut coarse = match crate::init::coarse_built_mesh(case)? {
            Some(mesh) => Simulation::on_mesh(&coarse_case, mesh)?,
            None => Simulation::new(&coarse_case)?,
        };
        let its = get_i(case, "initial.coarse_iterations").max(1) as usize;
        coarse.run(its);
        let me = |e: Error| diag("initial.method", e.to_string());
        let ip = Interpolator::new(&coarse.geom.mesh, &self.geom.mesh).map_err(me)?;
        let u = ip
            .vector(&coarse.velocity().values, InterpMode::NonConservative)
            .map_err(me)?;
        let p = ip
            .scalar(&coarse.pressure().values, InterpMode::NonConservative)
            .map_err(me)?;
        let t = match (&coarse.energy, &self.energy) {
            (Some(c), Some(_)) => Some(ip.scalar(&c.solver.t.values, InterpMode::NonConservative).map_err(me)?),
            _ => None,
        };
        if u.iter().any(|v| v.iter().any(|x| !x.is_finite())) || p.iter().any(|x| !x.is_finite()) {
            return Err(diag(
                "initial.coarse_iterations",
                "the coarse pre-solve produced non-finite values; lower the relaxation factors or the iteration count",
            ));
        }
        let Engine::Steady(s) = &mut self.engine else {
            unreachable!()
        };
        s.set_fields(u, p).map_err(me)?;
        if let (Some(en), Some(t)) = (self.energy.as_mut(), t) {
            en.solver.t.values = t;
        }
        Ok(())
    }

    /// Time of the next landed write time (`output.write_times` / `output.write_time_interval`, ADR 0050) not yet handed
    /// out, `None` when there is none.
    pub fn take_write_landing(&mut self) -> Option<f64> {
        let c = self.timectl.as_ref()?;
        let t = *c.landed.get(self.landed_taken)?;
        self.landed_taken += 1;
        Some(t)
    }

    /// Times at which steps landed on a write time or the end time so far.
    pub fn landed_times(&self) -> &[f64] {
        self.timectl.as_ref().map_or(&[], |c| c.landed.as_slice())
    }

    /// The step the adaptive controller proposes next (`None` without step control).
    pub fn proposed_dt(&self) -> Option<f64> {
        self.timectl.as_ref().map(|c| c.ctl.dt_next)
    }

    /// True for SIMPLE/SIMPLEC runs.
    pub fn is_steady(&self) -> bool {
        match &self.engine {
            Engine::Steady(_) | Engine::Coupled(_) => true,
            Engine::Transient(_) => false,
            Engine::Compressible(c) => c.steady,
            Engine::VarDensity(v) => v.solver.settings.transient.is_none(),
            Engine::Vof(_) => false,
        }
    }

    /// The RANS turbulence state, if any (ADR 0208: the particle random walk reads its `k` and `epsilon`).
    pub(crate) fn turb_state(&self) -> Option<&TurbState> {
        self.turb.as_ref()
    }

    /// The particle run driven by the transient step, if `particles.enabled` with a transient algorithm.
    pub fn particle_run(&self) -> Option<&crate::particle_run::ParticleRun> {
        self.particles.as_ref()
    }

    /// The steady two-way particle coupling, if active (ADR 0059).
    pub fn two_way(&self) -> Option<&crate::particle_coupling::SteadyCoupling> {
        self.two_way.as_ref()
    }

    /// The mixing plane of a steady run (`mixing_plane.enabled`).
    pub fn mixing(&self) -> Option<&crate::mixing_run::MixingRun> {
        self.mixing.as_ref()
    }

    /// Stop the built-in particle hook (the library hook `particles::track_transient` tracks by itself).
    pub fn detach_particles(&mut self) {
        self.particles = None;
    }

    /// Output directory of the run (numbered particle files during the run).
    pub fn set_output_dir(&mut self, dir: Option<std::path::PathBuf>) {
        if let Some(p) = &mut self.particles {
            p.set_output_dir(dir);
        }
    }

    /// The `chemistry.json` report of the current fields (`None` without chemistry), ADR 0037 D2.
    pub fn chemistry_report(&self) -> Option<Value> {
        let ch = self.chem.as_ref()?;
        let t = self.energy.as_ref().map(|e| e.solver.t.values.as_slice());
        Some(ch.report(self.scalars.as_ref()?, t, self.geom.mesh.cell_volumes(), self.rho))
    }

    /// Cell arrays of `chemistry.write_rates` (empty unless chemistry is on and the key is true).
    fn chemistry_rate_fields(&self) -> std::result::Result<Vec<(String, Vec<f64>)>, String> {
        let (Some(ch), Some(sc)) = (&self.chem, &self.scalars) else {
            return Ok(Vec::new());
        };
        if !get_b(&self.case, "chemistry.write_rates") {
            return Ok(Vec::new());
        }
        let t = self.energy.as_ref().map(|e| e.solver.t.values.as_slice());
        crate::chemistry::rate_fields(ch, sc, t, self.turb.as_ref())
    }

    /// Run finished?
    pub fn is_done(&self) -> bool {
        self.done
    }

    /// Steady residual targets reached?
    pub fn is_converged(&self) -> bool {
        self.converged
    }

    /// The SIMPLE/SIMPLEC solver of a steady run (diagnostics and tests), if that is the engine.
    pub fn simple_solver(&self) -> Option<&SimpleSolver> {
        match &self.engine {
            Engine::Steady(s) => Some(s),
            _ => None,
        }
    }

    /// Mutable access to the SIMPLE/SIMPLEC solver of a steady run (diagnostics and tests).
    pub fn simple_solver_mut(&mut self) -> Option<&mut SimpleSolver> {
        match &mut self.engine {
            Engine::Steady(s) => Some(s),
            _ => None,
        }
    }

    /// The solves of a `[mesh.adapt]` run (F-342, ADR 0262): one record per solve after the run, empty before it; `None`
    /// without the table.
    pub fn adaptive_cycles(&self) -> Option<&[rcfd_fv::adaptive::CycleRecord]> {
        self.adapt.as_ref().map(|a| a.cycles.as_slice())
    }

    /// The final lattice of a `[mesh.adapt]` run (ADR 0262), `None` before the run or without the table; the mesh of the
    /// simulation is its `to_mesh`.
    pub fn adaptive_lattice(&self) -> Option<&rcfd_mesh::adapt::AmrMesh> {
        self.adapt.as_ref().and_then(|a| a.lattice.as_ref())
    }

    /// The recorder of the motions the run advances (F-1072, ADR 1260); `None` for a run without one.
    pub(crate) fn motion_recorder(&self) -> Option<&crate::motion_history::Recorder> {
        // F-1298, ADR 1363: the solved motions of a dynamic mesh
        let sliding = self.sliding.as_ref().and_then(|s| s.history());
        sliding.or_else(|| self.dynmesh.as_ref().and_then(|d| d.history()))
    }

    /// The histories of the motions the run advances, one row for the start and one per step (F-1072, ADR 1260); empty
    /// for a run without one.
    pub fn motion_histories(&self) -> &[crate::motion_history::MotionHistory] {
        self.motion_recorder().map_or(&[], |r| r.histories())
    }

    /// Sub-iterate every step of the solved motion of a `[mesh.sliding]` run on the torque of the fluid (F-1067, ADR 1274),
    /// or step it explicitly with `None`, as a new run does. A step that does not converge within its cap stops the run
    /// with the flow, the turbulence state and the motion of its start. Refused for a run without a solved motion on
    /// `[mesh.sliding]` and for invalid settings.
    pub fn set_rotation_coupling(
        &mut self,
        coupling: Option<rcfd_fv::motion_coupling::RotationCoupling>,
    ) -> std::result::Result<(), String> {
        match self.sliding.as_mut() {
            Some(s) => s.set_coupling(coupling),
            None => Err("rotation coupling: the case has no [mesh.sliding]".into()),
        }
    }

    /// Take the velocity gradient along the walls from the wall cells (the default) or from the velocity of the walls themselves,
    /// for curved walls that turn in the frame of the run (F-1271, ADR 1313). It acts on the `force`, `moment` and
    /// `force_coefficient` reports, the load of a solved motion or body from the next step on, and `wall_shear` and `wall_y_plus`; the
    /// flow is the same unless a solved motion follows the load. Refused, with the run unchanged, for the compressible,
    /// multiphase and variable-density solvers. The case key is `solver.wall_loads.stress`, also for the wall of `[cosim]`.
    pub fn set_wall_stress(&mut self, wall_stress: WallStress) -> std::result::Result<(), String> {
        match &mut self.engine {
            Engine::Steady(_) | Engine::Coupled(_) => {}
            Engine::Transient(s) => s.settings.wall_stress = wall_stress,
            Engine::Compressible(_) | Engine::VarDensity(_) | Engine::Vof(_) => {
                return Err(
                    "wall stress: not available with the compressible, multiphase and variable-density solvers".into(),
                );
            }
        }
        self.wall_stress = wall_stress;
        Ok(())
    }

    /// Take the offset of the wall cells' centres from the normals of their wall faces into account, or not (the default; F-1447,
    /// ADR 1583): in every load and wall array of [`Simulation::set_wall_stress`], and from the next step on in the momentum
    /// equation where it leaves the term out. The case key is `solver.wall_loads.cell_offset`. Refused, with the run unchanged,
    /// for the compressible, multiphase and variable-density solvers and for a case with `[mesh.overset]`.
    pub fn set_wall_cell_offset(&mut self, on: bool) -> std::result::Result<(), String> {
        if self.overset.is_some() {
            return Err("wall cell offset: not available with [mesh.overset]".into());
        }
        match &mut self.engine {
            Engine::Steady(s) => s.wall_cell_offset = on,
            Engine::Coupled(s) => s.wall_cell_offset = on,
            Engine::Transient(s) => s.settings.wall_cell_offset = on,
            Engine::Compressible(_) | Engine::VarDensity(_) | Engine::Vof(_) => {
                return Err(
                    "wall cell offset: not available with the compressible, multiphase and variable-density solvers"
                        .into(),
                );
            }
        }
        self.wall_cell_offset = on;
        Ok(())
    }

    /// The choice of [`Simulation::set_wall_cell_offset`].
    pub fn wall_cell_offset(&self) -> bool {
        self.wall_cell_offset
    }

    /// The choice of [`Simulation::set_wall_stress`].
    pub fn wall_stress(&self) -> WallStress {
        self.wall_stress
    }

    /// Step a `[mesh.sliding]` run with BDF2, or with implicit Euler again (F-1047, ADR 1286); k-omega SST follows. The first
    /// step after the call is an Euler step. Refused, with the run unchanged, for every other scheme, a run without
    /// `[mesh.sliding]`, and what is not checked with BDF2: the planar slider, turning walls at rest, shaft walls, a radial
    /// inlet, a motion with an `angle_expression`, step doubling, the adaptive corrector count, the consistent correctors and
    /// the fractional-step advance. A case with `solver.time_scheme = "bdf2"` makes this call when it is built (ADR 1308).
    pub fn set_sliding_time_scheme(&mut self, scheme: TimeScheme) -> std::result::Result<(), String> {
        let (Some(run), Engine::Transient(s)) = (self.sliding.as_mut(), &mut self.engine) else {
            return Err("sliding time scheme: the case has no [mesh.sliding]".into());
        };
        let bdf2 = match scheme {
            TimeScheme::ImplicitEuler => false,
            TimeScheme::Bdf2 => true,
            _ => return Err("sliding time scheme: implicit Euler or BDF2 only".into()),
        };
        if bdf2 {
            let motion = get_s(&self.case, "mesh.sliding.motion");
            let angle = format!("motions.{motion}.angle_expression");
            let unchecked = [
                (
                    !motion.is_empty() && !get_s(&self.case, &angle).is_empty(),
                    "a motion with an angle_expression",
                ),
                (
                    get_f(&self.case, "solver.error_tolerance") > 0.0,
                    "solver.error_tolerance",
                ),
                (s.settings.corrector_control.is_some(), "the adaptive corrector count"),
                (s.settings.consistent_flags().enabled, "the consistent correctors"),
                (s.settings.fractional.is_some(), "the fractional-step advance"),
            ];
            if let Some((_, what)) = unchecked.iter().find(|x| x.0) {
                return Err(format!("sliding time scheme: BDF2 is not available with {what}"));
            }
        }
        run.set_bdf2(bdf2)?;
        s.settings.time_scheme = scheme;
        // F-1269, ADR 1311 D2: the check looks at the first BDF2 step
        if let Some(c) = &mut s.settings.pressure_lag_check {
            c.start = if bdf2 { 2 } else { 1 };
        }
        Ok(())
    }

    /// Keep the old flux and its Rhie-Chow defect on the interface faces of a `[mesh.sliding]` run in every step in which the
    /// rotor does not turn (F-1251, ADR 1292): a rotor at rest is then the run without the table. A new run does not. A rotor
    /// that starts after a rest gets a pressure pulse in its first turning step. Refused, with the run unchanged, for a run
    /// without `[mesh.sliding]`, the planar slider, the step-consistent Rhie-Chow form and the fractional step. A case with
    /// `mesh.sliding.keep_interface_flux = true` makes this call when it is built (F-1257, ADR 1327). Refused too with
    /// `mesh.sliding.sector_as_annulus = true`: the wrap pairs keep no defect (ADR 1357 D4).
    pub fn set_sliding_keep_interface_flux(&mut self, on: bool) -> std::result::Result<(), String> {
        let (Some(run), Engine::Transient(s)) = (self.sliding.as_mut(), &self.engine) else {
            return Err("keeping the interface flux: the case has no [mesh.sliding]".into());
        };
        if on {
            if sliding::sector_as_annulus(&self.case) {
                return Err(
                    "keeping the interface flux is not available with mesh.sliding.sector_as_annulus (ADR 1357)".into(),
                );
            }
            rcfd_fv::motion_mesh::keep_interface_flux_available(&s.settings)?;
        }
        run.set_keep_interface_flux(on)
    }

    /// Give the new interface faces of every step of a `[mesh.sliding]` run the old Rhie-Chow defect of the faces they overlap
    /// (F-1258, ADR 1340); a new run does not. With [`Self::set_sliding_keep_interface_flux`] on too, a rotor that starts after a rest
    /// has no pressure pulse that grows as the step shrinks. Refused, with the run unchanged, for a run without `[mesh.sliding]`, the
    /// planar slider, deforming rotor walls, the step-consistent Rhie-Chow form, the fractional step and `coupled_ddt_correction`,
    /// and with `mesh.sliding.sector_as_annulus = true`: the wrap pairs get no defect (ADR 1357 D4).
    /// A case with `mesh.sliding.carry_interface_defect = true` makes this call when it is built (F-1289, ADR 1356).
    pub fn set_sliding_carry_interface_defect(&mut self, on: bool) -> std::result::Result<(), String> {
        let (Some(run), Engine::Transient(s)) = (self.sliding.as_mut(), &self.engine) else {
            return Err("carrying the interface defect: the case has no [mesh.sliding]".into());
        };
        if on {
            if sliding::sector_as_annulus(&self.case) {
                return Err(
                    "carrying the interface defect is not available with mesh.sliding.sector_as_annulus (ADR 1357)"
                        .into(),
                );
            }
            rcfd_fv::motion_mesh::carry_interface_defect_available(&s.settings)?;
        }
        run.set_carry_interface_defect(on)
    }

    /// Take the symmetry planes, the smoothing and the volumes swept by the faces so that the result does not depend on how the
    /// mesh numbers its points and where the loops of its faces start, but for rounding (F-1268, ADR 1353); a new run may
    /// depend on it. For a steady (`simple`, `simplec`), transient (`piso`, `pimple`) or compressible run, with a sliding or
    /// dynamic mesh too; call it after [`Self::set_dynamic_mesh_of`]. Refused, with the run unchanged, for the coupled,
    /// variable-density and VOF solvers, for overset meshes, for rotor walls that are already displaced and for a
    /// `[mesh.adapt]` run that has not adapted yet, which builds its solvers from the case. A case with
    /// `solver.independent_of_numbering = true` makes this call when it is built, so these two run with it (F-1309, ADR 1409).
    pub fn set_independent_of_numbering(&mut self, on: bool) -> std::result::Result<(), String> {
        let refused = |what: &str| {
            Err(format!(
                "a run that does not depend on the mesh numbering is not available with {what}"
            ))
        };
        if self.overset.is_some() {
            return refused("overset meshes");
        }
        let key = crate::numbering_opt::KEY;
        if self.adapt_pending() {
            return refused(&format!(
                "[mesh.adapt] by a call before the mesh has adapted: write {key} = {on} in the case"
            ));
        }
        if let Some(run) = &mut self.sliding {
            if let Err(what) = run.set_independent_smoothing(on) {
                return refused(&format!("{what} by a call: write {key} = true in the case"));
            }
        }
        match &mut self.engine {
            Engine::Steady(s) => s.settings.rounded_symmetry = on,
            Engine::Transient(s) => s.settings.set_independent_of_numbering(on),
            Engine::Compressible(c) => {
                use rcfd_mesh::motion::EdgeCut;
                c.solver.edge_cut = if on { EdgeCut::Mean } else { EdgeCut::ByNumber };
            }
            Engine::Coupled(_) => return refused("the coupled solver"),
            Engine::VarDensity(_) => return refused("the variable-density solver"),
            Engine::Vof(_) => return refused("the VOF solver"),
        }
        if let Some(d) = &mut self.dynmesh {
            d.set_independent_of_numbering(on);
        }
        Ok(())
    }

    /// Whether [`Self::set_independent_of_numbering`] is on.
    pub fn independent_of_numbering(&self) -> bool {
        use rcfd_mesh::motion::EdgeCut;
        match &self.engine {
            Engine::Steady(s) => s.settings.rounded_symmetry,
            // not `rounded_symmetry`, which a deforming rotor sets by itself (ADR 1297)
            Engine::Transient(s) => s.settings.edge_cut == EdgeCut::Mean,
            Engine::Compressible(c) => c.solver.edge_cut == EdgeCut::Mean,
            Engine::Coupled(_) | Engine::VarDensity(_) | Engine::Vof(_) => false,
        }
    }

    /// Move the mesh of this k-omega SST run, which has not started, as the laminar case `moving` moves its own (F-1048,
    /// ADR 1295 D6). `moving` is the case of this run with a `[dynamic_mesh]` table and without the turbulence model; its
    /// other settings must be equal, but it may say `piso` when this run has `n_outer = 1`, which is the same step. Refused,
    /// with the run unchanged, for another model and layering. A six-degree-of-freedom body and a solved motion feel the turbulent
    /// wall shear (F-1260, ADR 1351). A case file with both tables is this run (F-1259, ADR 1309; F-1291, ADR 1354).
    pub fn set_dynamic_mesh_of(&mut self, moving: &Case) -> std::result::Result<(), Vec<Diagnostic>> {
        let (case, dynmesh) = dynmesh_turb::moved(self, moving)?;
        if let Engine::Transient(s) = &mut self.engine {
            s.set_uneven_steps(crate::dynmesh::uneven_steps(&case));
        }
        self.case = case;
        self.dynmesh = Some(dynmesh);
        Ok(())
    }

    /// The interface faces of the current joined mesh of a `[mesh.sliding]` run (F-303, ADR 0637); `None` without the table.
    pub fn sliding_interface_faces(&self) -> Option<&[usize]> {
        self.sliding.as_ref().map(|s| s.interface_faces())
    }

    /// The wrap pairs `(rotor copy, stator copy)` of the current joined mesh of a sector `[mesh.sliding]` run (F-711, ADR
    /// 0646 P1); `None` without the table or for the full annulus.
    pub fn sliding_wrap_pairs(&self) -> Option<&[(usize, usize)]> {
        self.sliding.as_ref().and_then(|s| s.wrap_pairs())
    }

    /// Set the rate [rad/s] that `radial_equilibrium_outlet` on `patch` adds to the swirl, in place of
    /// `boundaries.<patch>.radial_frame_rate`, from the next step on. For a rotating frame that a motion speeds up: the condition
    /// takes the velocity of the start of the step, so give the speed of that time before each step (F-1454, ADR 1593). An error if
    /// the patch has no such condition.
    pub fn set_radial_frame_rate(&mut self, patch: &str, rate: f64) -> Result<()> {
        let set = (self.catalogue.as_mut()).is_some_and(|c| c.set_radial_frame_rate(patch, rate));
        set.then_some(())
            .ok_or_else(|| Error::Other(format!("'{patch}' is no radial_equilibrium_outlet")))
    }

    /// The PISO/PIMPLE solver of a transient incompressible run (diagnostics and tests), if that is the engine.
    pub fn pimple_solver(&self) -> Option<&PimpleSolver> {
        match &self.engine {
            Engine::Transient(s) => Some(s),
            _ => None,
        }
    }

    /// Mutable access to the PISO/PIMPLE solver of a transient incompressible run (diagnostics and tests).
    pub fn pimple_solver_mut(&mut self) -> Option<&mut PimpleSolver> {
        match &mut self.engine {
            Engine::Transient(s) => Some(s),
            _ => None,
        }
    }

    /// The two-phase solver of a VOF run (diagnostics and tests; F-1393, ADR 1499 D3), if that is the engine.
    pub fn vof_solver(&self) -> Option<&rcfd_fv::vof::VofSolver> {
        match &self.engine {
            Engine::Vof(v) => Some(&v.solver),
            _ => None,
        }
    }

    /// Mutable access to the two-phase solver of a VOF run (diagnostics and tests). A setting changed here is not part of the
    /// case.
    pub fn vof_solver_mut(&mut self) -> Option<&mut rcfd_fv::vof::VofSolver> {
        match &mut self.engine {
            Engine::Vof(v) => Some(&mut v.solver),
            _ => None,
        }
    }

    /// Mutable access to the turbulence model of a RANS run (diagnostics and tests; F-300, ADR 0225 D5), for example to set a
    /// library option of the model that the case schema does not carry (`TurbulenceModel::set_option`). A change made here is
    /// not part of the case: [`Simulation::reconfigure_turbulence`] or a new simulation drops it. `None` without a turbulence
    /// model.
    pub fn turbulence_model_mut(&mut self) -> Option<&mut dyn rcfd_turb::TurbulenceModel> {
        match &mut self.turb {
            Some(t) => Some(t.model.as_mut()),
            None => None,
        }
    }

    /// Iterations or steps performed.
    pub fn iteration(&self) -> usize {
        self.last.map_or(0, |l| l.index)
    }

    /// Current simulation time (0 for steady runs). A fixed-step run that stopped within the end tolerance of
    /// `solver.end_time` reports `solver.end_time` (ADR 0160 D1, D2); [`solver_time`](Self::solver_time) is the solver's own.
    pub fn time(&self) -> f64 {
        let t = self.solver_time();
        match self.time_snap {
            Some((bits, end)) if bits == t.to_bits() => end,
            _ => t,
        }
    }

    /// The compressible solver of the run, to read what the fields do not show, such as the state of a mass-spring-damper wall
    /// (F-1378, ADR 1469); `None` for every other algorithm.
    pub fn compressible_solver(&self) -> Option<&rcfd_fv::compressible::CompressibleSolver> {
        match &self.engine {
            Engine::Compressible(c) => Some(&c.solver),
            _ => None,
        }
    }

    /// The solver's own time (0 for steady runs): the sum of the steps it took, never snapped onto the end time (ADR 0160 D2);
    /// the time to take differences of between steps.
    pub fn solver_time(&self) -> f64 {
        match &self.engine {
            Engine::Steady(_) | Engine::Coupled(_) => 0.0,
            Engine::VarDensity(v) => v.solver.time,
            Engine::Vof(v) => v.solver.time,
            Engine::Transient(s) => s.time,
            Engine::Compressible(c) => {
                if c.steady {
                    0.0
                } else {
                    c.solver.time
                }
            }
        }
    }

    /// Why the run stopped (`None` while it is still running).
    pub fn stop_reason(&self) -> Option<&str> {
        self.stop_reason.as_deref()
    }

    /// The six-degree-of-freedom body of a `dynamic_mesh` run (`motion = six_dof`), if any.
    pub fn dynamic_body(&self) -> Option<&rcfd_fv::sixdof::Body> {
        self.dynmesh.as_ref().and_then(|d| d.body())
    }

    /// The state of the solved motion of a `dynamic_mesh` run (`region_motion`, F-1070, ADR 1258), if any: position, rate,
    /// acceleration and the fluid torque or force of the last step.
    pub fn dynamic_motion(&self) -> Option<rcfd_fv::motion_mesh::DofState> {
        self.dynmesh.as_ref().and_then(|d| d.motion_state())
    }

    /// The worst cell of the mesh of the last step of a run with `[dynamic_mesh.wall_motions]` (F-1554, ADR 1662).
    pub fn worst_cell(&self) -> Option<&rcfd_fv::motion_mesh::WorstCell> {
        self.dynmesh.as_ref().and_then(|d| d.worst_cell())
    }

    /// The wall point that is farthest off the wall it slides along, in the mesh of the last step of a `dynamic_mesh` run with
    /// `deformation = "smoothing"` (F-1593, ADR 1678).
    pub fn wall_distance(&self) -> Option<&rcfd_mesh::wall_shape::WallDistance> {
        self.dynmesh.as_ref().and_then(|d| d.wall_distance())
    }

    /// The warnings `wall_off_shape` when points have gone farther off a wall (F-1593, ADR 1678), once.
    pub(crate) fn take_wall_warnings(&mut self) -> Vec<serde_json::Value> {
        self.dynmesh.as_mut().map_or_else(Vec::new, |d| d.take_wall_warnings())
    }

    /// The fixed-flux pressure gradient of the moving walls of the last step of a `dynamic_mesh` run (ADR 0269 D2): one
    /// entry per boundary face, `NaN` off the following and resting walls; empty without a moving mesh or before a step.
    pub fn dynamic_wall_gradients(&self) -> &[f64] {
        self.dynmesh.as_ref().map_or(&[], |d| d.wall_gradients())
    }

    /// The records of the strongly coupled steps of a six-DOF run (`[dynamic_mesh.six_dof.coupling] scheme = "strong"`,
    /// ADR 0266); empty otherwise.
    pub fn coupling_records(&self) -> &[crate::dynmesh::CouplingRecord] {
        self.dynmesh.as_ref().map_or(&[], |d| d.coupling_records())
    }

    /// Set when the run stopped because a user function failed (trap, fuel, bad value).
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    /// Whether the run ended because its moving mesh was pressed flat (F-1739, ADR 1795 D1).
    pub fn mesh_squeezed(&self) -> bool {
        let why = self.failure.as_deref().unwrap_or_default();
        self.dynmesh.as_ref().is_some_and(|dm| dm.pressed_flat(why))
    }

    /// Whether the run was ended because its time stood still or its step had collapsed (F-1748, ADR 1804).
    pub fn time_step_collapsed(&self) -> bool {
        self.pace.tripped
    }

    /// Whether the PIMPLE/PISO divergence guard (ADR 0067), the steady divergence guard (ADR 0077) or
    /// `turbulence.stop_on_runaway` (ADR 1425) stopped the run.
    pub fn diverged(&self) -> bool {
        self.range_stop
            || self.steady_diverged.is_some()
            || matches!(&self.engine, Engine::Transient(s) if s.diverged.is_some())
    }

    /// Steady divergence guard state (ADR 0077), `None` for engines it does not observe.
    pub fn steady_guard(&self) -> Option<&rcfd_fv::simple::SteadyGuard> {
        self.steady_guard.as_ref()
    }

    /// The first trip of the steady divergence guard (ADR 0077). The simulation keeps iterating when stepped; `runctl::drive`
    /// ends the run (state `diverged`).
    pub fn steady_divergence(&self) -> Option<&rcfd_fv::simple::SteadyDivergence> {
        self.steady_diverged.as_ref()
    }

    /// The closing advice of the steady divergence guard's message that replaces "lower the relaxation factors ..." (ADR 0172 D4):
    /// `Some` when the failing `cell` is a wall cell and the steady solver runs unlimited `linear_upwind` (ADR 0171: lowering the
    /// relaxation factors did not help there; the limiter did), else `None` (the unchanged text).
    pub fn steady_guard_hint(&self, cell: Option<usize>) -> Option<&'static str> {
        (cell.is_some_and(|c| c < self.geom.mesh.n_cells() && self.is_wall_cell(c)) && self.unlimited_linear_upwind()).then_some(
            "the failing cell is a wall cell and solver.convection = \"linear_upwind\" is unlimited: set \
             solver.linear_upwind_limiter = \"barth_jespersen\" (ADR 0171: lowering the relaxation factors did not help in the \
             trailing-edge divergence of the NACA 0012 at y+ about 2) or use a more dissipative convection scheme",
        )
    }

    /// Located message of [`Simulation::steady_divergence`].
    pub fn steady_divergence_message(&self) -> Option<String> {
        let d = self.steady_diverged.as_ref()?;
        if let ("residual_growth", Some(g)) = (d.kind, self.growth.found()) {
            return Some(format!("steady divergence guard: {}", g.message(true)));
        }
        // ADR 1393: on steep faces lower relaxation factors are no advice, neither for simplec nor for simple
        let steep = || {
            let faces = self.steep_faces("simplec").or_else(|| self.steep_faces("simple"));
            faces.is_some_and(|s| s.count > 0)
        };
        let limiter_hint = self
            .steady_guard_hint(d.cell)
            .or_else(|| steep().then_some(crate::steep_faces::GUARD_ADVICE));
        let mut m = d.message_with_hint(Some(self.geom.mesh.cell_centres()), limiter_hint);
        let conv = get_s(&self.case, "solver.convection");
        if conv == "linear_upwind" || conv == "tvd_van_leer" {
            // ADR 0077 part B (amendment 3): the safe-scheme rule
            m.push_str(&format!(
                "; note: solver.convection = \"{conv}\" diverged on the high-aspect, strongly non-orthogonal wall cells of the FAN-01 \
                 sector mesh where \"upwind\" and \"tvd_minmod\" were stable (ADR 0077 part B)"
            ));
            if conv == "linear_upwind" && get_s(&self.case, "solver.linear_upwind_limiter") == "none" {
                m.push_str(
                    ", as was \"linear_upwind\" with solver.linear_upwind_limiter = \"barth_jespersen\" (ADR 0081)",
                );
            }
        }
        // ADR 0105 D1: SIMPLEC without the boundary compensation on a fixed-pressure or periodic boundary (ADR 0102)
        if self.uncompensated_simplec(true) {
            m.push_str(
                "; hint: this SIMPLEC case has a fixed-pressure or periodic boundary and solver.simplec_boundary_compensation is \
                 false, so the SIMPLEC flux term (rAtU - rAU) grad(p) is not compensated on those faces; try \
                 solver.simplec_boundary_compensation = true (ADR 0102)",
            );
        }
        Some(m)
    }

    /// Machine-readable record of the divergence that stopped the run (ADR 0077): `solver`, `kind`, `quantity`, the
    /// iteration (steady) or step, outer iteration and stage (transient), `cell`, `position`, `value`, `limit`, `last_good`.
    pub fn divergence_json(&self) -> Option<serde_json::Value> {
        let num = |x: f64| serde_json::Number::from_f64(x).map_or(serde_json::Value::Null, serde_json::Value::Number);
        if let Some(r) = self.turbulence_stop() {
            let (solver, at) = if self.is_steady() {
                ("steady", "iteration")
            } else {
                ("transient", "step")
            };
            return Some(serde_json::json!({
                "solver": solver, "kind": "turbulence_range", "quantity": r.quantity, at: r.step, "cell": r.cell,
                "position": r.position.map(num), "value": num(r.value), "limit": num(r.limit),
                "last_good": r.step.saturating_sub(1),
            }));
        }
        if self.broken.is_some() {
            return self.breakdown_json();
        }
        let cc = self.geom.mesh.cell_centres();
        let pos = |c: Option<usize>| c.filter(|&c| c < cc.len()).map(|c| cc[c].map(num));
        if let Some(d) = &self.steady_diverged {
            return Some(serde_json::json!({
                "solver": "steady", "kind": d.kind, "quantity": d.quantity, "iteration": d.iteration,
                "cell": d.cell, "position": pos(d.cell), "value": num(d.value), "limit": num(d.limit),
                "last_good": d.last_good, "last_good_continuity": num(d.last_good_continuity),
            }));
        }
        let Engine::Transient(s) = &self.engine else {
            return None;
        };
        let d = s.diverged.as_ref()?;
        let kind = match d.quantity {
            "courant" => "courant",
            "lag amplification" => "lag_amplification",
            _ => "non_finite",
        };
        Some(serde_json::json!({
            "solver": "transient", "kind": kind, "quantity": d.quantity, "step": d.step,
            "outer": d.outer.map(|o| o + 1), "stage": d.stage, "cell": d.cell, "position": pos(d.cell),
            "value": num(d.value), "limit": num(if kind == "lag_amplification" { 1.0 } else { d.limit }),
            "last_good": d.step.saturating_sub(1),
        }))
    }

    /// Run-time warnings not handed out yet, as `warning` event bodies: the `short_last_step` warning of a fixed-step
    /// run (ADR 0145 D4), then the pressure-lag warnings of the transient solver (ADR 0077 part C).
    pub fn take_runtime_warnings(&mut self) -> Vec<serde_json::Value> {
        let mut out = std::mem::take(&mut self.landing_warnings);
        // F-350, ADR 0266 D2: the first strongly coupled step kept at its cap (at_cap = "continue")
        if let Some(w) = self.dynmesh.as_mut().and_then(|d| d.take_cap_warning()) {
            out.push(w);
        }
        out.extend(self.take_wall_warnings());
        // F-1655, ADR 1736: the first uneven step beside an accelerating wall
        let uneven = match (&mut self.overset, &mut self.engine) {
            (Some(o), _) => o.take_false_part(),
            (None, Engine::Transient(s)) => s.take_false_part(),
            (None, Engine::VarDensity(v)) => v.solver.take_false_part(),
            _ => None,
        };
        out.extend(uneven.map(|p| crate::dynmesh::uneven_warning(&p)));
        let Engine::Transient(s) = &self.engine else {
            return out;
        };
        let cc = self.geom.mesh.cell_centres();
        let nc = s.settings.n_correctors;
        out.extend(s.lag_warnings[self.lag_reported.min(s.lag_warnings.len())..]
            .iter()
            .map(|w| {
                let x = cc.get(w.cell).copied().unwrap_or([f64::NAN; 3]);
                serde_json::json!({
                    "message": format!(
                        "PIMPLE pressure-lag check: the lagged pressure error is amplified by {:.3} per step (>= 1) at step {}, cell {} at ({:.4e}, {:.4e}, {:.4e}); \
                         with solver.n_correctors = {nc} the run will diverge: use solver.n_correctors >= {} or a smaller solver.dt",
                        w.rho, w.step, w.cell, x[0], x[1], x[2], nc + 1
                    ),
                    "kind": "pressure_lag", "step": w.step, "rho": w.rho, "cell": w.cell, "position": x,
                })
            }));
        self.lag_reported = s.lag_warnings.len();
        // ADR 0156 D4: an estimate of the adaptive corrector count that ended at the cap
        if let Some(c) = s.settings.corrector_control {
            let est = &s.correctors.estimates;
            for e in est[self.corrector_reported.min(est.len())..]
                .iter()
                .filter(|e| e.cap_bound)
            {
                let x = cc.get(e.cell).copied().unwrap_or([f64::NAN; 3]);
                out.push(serde_json::json!({
                    "message": format!(
                        "solver.corrector_control = \"adaptive\": with the cap of {} pressure correctors the estimated pressure-lag \
                         amplification is still {:.3} per step (above {}) at step {}, cell {} at ({:.4e}, {:.4e}, {:.4e}); the run \
                         goes on with {} correctors and may develop grid-scale pressure oscillations there: lower solver.dt",
                        e.correctors, e.rho, c.target, e.step, e.cell, x[0], x[1], x[2], e.correctors
                    ),
                    "kind": "corrector_cap", "step": e.step, "rho": e.rho, "correctors": e.correctors, "cell": e.cell,
                    "position": x,
                }));
            }
            self.corrector_reported = est.len();
        }
        out
    }

    /// The corrector count of the last step and the number of cap-bound estimates so far, when the adaptive corrector count is
    /// on (ADR 0156 D4); `None` otherwise (every `fixed` run).
    pub fn corrector_status(&self) -> Option<(usize, usize)> {
        match &self.engine {
            Engine::Transient(s) if s.settings.corrector_control.is_some() => {
                Some((s.correctors.last, s.correctors.cap_bound))
            }
            _ => None,
        }
    }

    /// The outer iterations of the last step, and whether it ended at the cap `solver.n_outer` without meeting
    /// `solver.outer_tolerance` (F-692, ADR 1388 D5); `None` without the key.
    pub fn outer_status(&self) -> Option<(usize, bool)> {
        let r = self.pimple_solver()?.outer_record.last()?;
        Some((r.used, !r.met))
    }

    /// Run summary of `solver.outer_tolerance` (ADR 1388 D5): `steps`, `mean` and `max` of the outer iterations of a step, and
    /// `at_cap`, the steps that ended at the cap. A step taken again counts once, as it was taken last.
    pub fn outer_summary(&self) -> Option<serde_json::Value> {
        let record = &self.pimple_solver()?.outer_record;
        let steps: std::collections::BTreeMap<usize, _> = record.iter().map(|r| (r.step, r)).collect();
        let max = steps.values().map(|r| r.used).max()?;
        let sum: usize = steps.values().map(|r| r.used).sum();
        Some(serde_json::json!({
            "steps": steps.len(), "mean": sum as f64 / steps.len() as f64, "max": max,
            "at_cap": steps.values().filter(|r| !r.met).count(),
        }))
    }

    /// Run summary of the adaptive corrector count (ADR 0156 D4): `mode`, `steps`, `mean`, `max`, `last`, `estimates`,
    /// `cap_bound`, `triggered`, `dt_triggered` (ADR 0162) and the `log` of every estimate (`[step, correctors, rho, cap_bound,
    /// triggered, dt, dt_triggered, work]`); `None` for a `fixed` run.
    pub fn corrector_summary(&self) -> Option<serde_json::Value> {
        let Engine::Transient(s) = &self.engine else {
            return None;
        };
        s.settings.corrector_control?;
        let r = &s.correctors;
        let num = |x: f64| serde_json::Number::from_f64(x).map_or(serde_json::Value::Null, serde_json::Value::Number);
        let log: Vec<serde_json::Value> = r
            .estimates
            .iter()
            .map(|e| {
                serde_json::json!([
                    e.step,
                    e.correctors,
                    num(e.rho),
                    e.cap_bound,
                    e.triggered,
                    num(e.dt),
                    e.dt_triggered,
                    e.work
                ])
            })
            .collect();
        Some(serde_json::json!({
            "mode": "adaptive", "steps": r.steps, "mean": num(r.mean()), "max": r.max, "last": r.last,
            "estimates": r.estimates.len(), "cap_bound": r.cap_bound, "triggered": r.triggered,
            "dt_triggered": r.dt_triggered, "log": log,
        }))
    }

    /// ADR 0943 O1 (opt-in, library only): the pressure CG of the steady SIMPLE/SIMPLEC engine preconditioned by the
    /// aggregation AMG instead of DIC. It changes the iterates (not the converged solution beyond the solver tolerances), so
    /// a case never sets it. `false` (and nothing changed) for another engine.
    pub fn set_steady_amg_pressure(&mut self, on: bool) -> bool {
        match &mut self.engine {
            Engine::Steady(s) => {
                s.amg_pressure = on;
                true
            }
            _ => false,
        }
    }

    /// F-1130, ADR 1097 D2 (opt-in, library only): make the coupled engine (`solver.algorithm = "coupled"`) converge to the
    /// fixed point of the segregated default, SIMPLEC with `simplec` and SIMPLE without, at the case's `solver.alpha_u`:
    /// the coupled solver then runs without relaxation of its own and with the relative tolerance 0.1 of its linear solve.
    /// `false` (and nothing changed) for another engine, after the first step, or with a body force, energy, solid zones or
    /// `solver.coupled_schur = "row_sum"`.
    pub fn set_coupled_segregated_fixed_point(&mut self, simplec: bool) -> bool {
        if self.energy.is_some() || self.base_body.is_some() {
            return false;
        }
        match &mut self.engine {
            Engine::Coupled(s)
                if s.iterations() == 0
                    && s.settings.schur == SchurDiagonal::Diagonal
                    && s.body_force.is_none()
                    && !(0..s.geom.n_cells()).any(|c| s.is_solid(c)) =>
            {
                s.segregated = Some(rcfd_fv::coupled::SegregatedFixedPoint {
                    alpha_u: s.settings.alpha_u,
                    coupling: if simplec { Coupling::Simplec } else { Coupling::Simple },
                });
                s.settings.alpha_u = 1.0;
                s.settings.linear.tol_rel = 0.1;
                true
            }
            _ => false,
        }
    }

    /// Test switch of ADR 0162 (its control B): set the dt trigger's factor of the adaptive corrector count (0 turns the trigger
    /// off, ADR 0156's schedule). `false` (and nothing changed) when the run has no adaptive count.
    pub fn set_corrector_dt_factor(&mut self, factor: f64) -> bool {
        match &mut self.engine {
            Engine::Transient(s) => match &mut s.settings.corrector_control {
                Some(c) => {
                    c.dt_factor = factor;
                    true
                }
                None => false,
            },
            _ => false,
        }
    }

    /// Diagnostic of ADR 0162 (D5): the ADR 0073 pressure-lag estimate at the next step with the count in use (the adaptive
    /// count's current one, else `solver.n_correctors`) and `iterations` cold power iterations, on a copy of the solver (the
    /// simulation is not changed). The step is the controller's planned one, else the last step's, else `solver.dt`. `None`
    /// for another engine, the fractional step, a dynamic mesh or a stopped run.
    pub fn lag_estimate_next_step(&self, iterations: usize) -> Option<LagPreflight> {
        let Engine::Transient(s) = &self.engine else {
            return None;
        };
        if self.dynmesh.is_some() {
            return None;
        }
        let n = if s.settings.corrector_control.is_some() && s.correctors.current > 0 {
            s.correctors.current
        } else {
            s.settings.n_correctors
        };
        let dt = match &self.timectl {
            Some(c) if c.ctl.settings.error_tol <= 0.0 => c.plan(s, self.end_time).0,
            _ => s.history.last().map_or(self.dt, |h| h.dt),
        };
        let w = s.lag_trial(dt, iterations, n)?;
        let x = self
            .geom
            .mesh
            .cell_centres()
            .get(w.cell)
            .copied()
            .unwrap_or([f64::NAN; 3]);
        Some(LagPreflight {
            rho: w.rho,
            step: w.step,
            cell: w.cell,
            position: x,
            n_correctors: n,
            iterations,
        })
    }

    /// Add `dp` (one value per cell) to the kinematic pressure of the incompressible transient solver: a perturbation for
    /// stability checks (ADR 0156 B2c). Returns `false` (and changes nothing) for another engine or a wrong length.
    pub fn perturb_pressure(&mut self, dp: &[f64]) -> bool {
        match &mut self.engine {
            Engine::Transient(s) if dp.len() == s.p.values.len() => {
                for (p, d) in s.p.values.iter_mut().zip(dp) {
                    *p += d;
                }
                true
            }
            _ => false,
        }
    }

    /// Pre-run estimate of the pressure-lag amplification with the configured correctors (ADR 0156 D7, the setup rule SV301):
    /// made for the incompressible transient solver with `time_advance = "iterative"`, no dynamic mesh, `n_correctors >= 2`,
    /// `corrector_control = "fixed"` and `pressure_lag_check != "off"`, on a copy of the solver (the simulation is not changed)
    /// with [`LAG_PREFLIGHT_ITERATIONS`] power iterations at the settled step ([`Self::settled_dt_estimate`], ADR 0172 D1:
    /// `solver.dt` for a fixed step, so a fixed-step case is estimated exactly as before) (the second step from the start
    /// under bdf2).
    pub fn pressure_lag_preflight(&self) -> Option<LagPreflight> {
        self.pressure_lag_preflight_at(self.settled_dt_estimate())
    }

    /// [`pressure_lag_preflight`](Self::pressure_lag_preflight) at the step `dt` (ADR 0172 D1).
    pub fn pressure_lag_preflight_at(&self, dt: f64) -> Option<LagPreflight> {
        self.lag_preflight_until(dt, None)
    }

    /// The pre-run estimate for the question of SV301 alone (ADR 1408): as [`pressure_lag_preflight`](Self::pressure_lag_preflight),
    /// but it stops as soon as it is settled that `rho` stays below [`crate::rules::SV301_LEVEL`]. An estimate at or near the
    /// level makes all iterations and has the bits of `pressure_lag_preflight`; the `rho` of a stopped one is a rough value.
    pub fn pressure_lag_settled(&self) -> Option<LagPreflight> {
        self.lag_preflight_until(self.settled_dt_estimate(), Some(crate::rules::SV301_LEVEL))
    }

    fn lag_preflight_until(&self, dt: f64, level: Option<f64>) -> Option<LagPreflight> {
        let s = self.lag_watch_solver()?;
        // ADR 0160 D6: the trial step gets the face viscosity the next step would set (a law's error: no estimate)
        cancel::point();
        let nu = self.next_step_viscosity_of(s).ok()?;
        cancel::point();
        let all = LAG_PREFLIGHT_ITERATIONS;
        let (w, iterations) = match level {
            Some(l) => s.lag_preflight_below(dt, all, nu.as_deref(), l)?,
            None => (s.lag_preflight_with(dt, all, nu.as_deref())?, all),
        };
        let x = self
            .geom
            .mesh
            .cell_centres()
            .get(w.cell)
            .copied()
            .unwrap_or([f64::NAN; 3]);
        Some(LagPreflight {
            rho: w.rho,
            step: w.step,
            cell: w.cell,
            position: x,
            n_correctors: s.settings.n_correctors,
            iterations,
        })
    }

    /// The transient solver when the SV301 conditions hold (incompressible transient, `time_advance = "iterative"`, no dynamic
    /// mesh, `n_correctors >= 2`, `corrector_control = "fixed"`, `pressure_lag_check != "off"`), else `None`.
    fn lag_watch_solver(&self) -> Option<&PimpleSolver> {
        let Engine::Transient(s) = &self.engine else {
            return None;
        };
        if s.settings.fractional.is_some()
            || self.dynmesh.is_some()
            || s.settings.n_correctors < 2
            || s.settings.corrector_control.is_some()
            || get_s(&self.case, "solver.pressure_lag_check") == "off"
        {
            return None;
        }
        Some(s)
    }

    /// True when SV301 applies to this run (the conditions of [`pressure_lag_preflight`](Self::pressure_lag_preflight)): the
    /// run-time watch of `runctl::drive` runs only then (ADR 0172 D1).
    pub fn lag_watch_applies(&self) -> bool {
        self.lag_watch_solver().is_some()
    }

    /// Largest Courant number of the last step, relative to a sliding mesh, while the watch of SV301 may look inside a step (F-1276, ADR 1455 E2): where SV301
    /// applies, but not with `[mesh.overset]`, whose lag check looks at one corrector only.
    pub fn lag_look_courant(&self) -> Option<f64> {
        let s = self.lag_watch_solver().filter(|_| self.overset.is_none())?;
        s.lag_courant()
    }

    /// [`step`](Self::step) with the pressure-lag estimate made inside it by `iterations` power iterations, on the matrices of the
    /// step with the flux of a turning mesh (F-1276, ADR 1455 E1). The estimate changes no field. For a run with the conditions of
    /// SV301, whose solver has no pressure-lag check of its own; the settings are put back and the record is taken out again.
    pub(crate) fn step_with_lag_look(&mut self, iterations: usize) -> (StepSummary, Option<LagPreflight>) {
        use rcfd_fv::pimple::{LagAction, LagCheck};
        let Engine::Transient(s) = &mut self.engine else {
            return (self.step(), None);
        };
        let kept = (s.lag_estimates.len(), s.lag_warnings.len());
        let own = (s.settings.pressure_lag_check, s.settings.moving_mesh_lag);
        let mut check = LagCheck::new(1, LagAction::Warn);
        check.iterations = iterations;
        (s.settings.pressure_lag_check, s.settings.moving_mesh_lag) = (Some(check), true);
        let summary = self.step();
        let Engine::Transient(s) = &mut self.engine else {
            return (summary, None);
        };
        (s.settings.pressure_lag_check, s.settings.moving_mesh_lag) = own;
        let w = s.lag_estimates.get(kept.0..).and_then(|e| e.last()).copied();
        s.lag_estimates.truncate(kept.0);
        s.lag_warnings.truncate(kept.1);
        let n_correctors = s.settings.n_correctors;
        let look = w.map(|w| LagPreflight {
            rho: w.rho,
            step: w.step,
            cell: w.cell,
            position: (self.geom.mesh.cell_centres().get(w.cell).copied()).unwrap_or([f64::NAN; 3]),
            n_correctors,
            iterations,
        });
        (summary, look)
    }

    /// True for the steady incompressible `simple` / `simplec` solver with `solver.convection = "linear_upwind"` and no
    /// limiter (`solver.linear_upwind_limiter = "none"`): the set-up SV302 (ADR 0172 D3) and the guard hint (D4) apply.
    pub fn unlimited_linear_upwind(&self) -> bool {
        matches!(self.engine, Engine::Steady(_))
            && get_s(&self.case, "solver.convection") == "linear_upwind"
            && get_s(&self.case, "solver.linear_upwind_limiter") == "none"
    }

    /// The steep faces of the mesh (SV306, ADR 1393) if the steady incompressible solver runs `algorithm` with the gradient
    /// correction of the velocity.
    pub fn steep_faces(&self, algorithm: &str) -> Option<crate::steep_faces::SteepFaces> {
        let Engine::Steady(s) = &self.engine else { return None };
        (get_s(&self.case, "solver.algorithm") == algorithm && !s.reconstructed_correction)
            .then(|| crate::steep_faces::SteepFaces::of(&self.geom.mesh, self.start_speed, s.settings.nu))
    }

    /// The false flow of steady `simplec` beside walls that a body force pushes against (SV313, ADR 1539), for the state at hand.
    /// Before the first iteration it knows `physics.body_force` and the buoyancy of the present temperature only.
    pub fn wall_push(&self) -> Option<crate::wall_force::WallPush> {
        let Engine::Steady(s) = &self.engine else { return None };
        if self.sources.as_ref().is_some_and(|x| x.wall_pressure_trapezoid)
            || self.cht.as_ref().is_some_and(|c| c.frozen_flux.is_some())
        {
            return None;
        }
        let start = s.history.is_empty().then(|| {
            let buoyancy = self.energy.as_ref().filter(|e| e.buoyancy);
            let buoyancy = buoyancy.map(|e| boussinesq_force(&self.geom, &e.solver.t, e.beta, e.gravity, e.t_ref));
            match (self.base_body.clone(), buoyancy) {
                (Some(mut b), Some(t)) => {
                    b.add(&t);
                    Some(b)
                }
                (b, t) => b.or(t),
            }
        });
        crate::wall_force::WallPush::of(s, start.as_ref().unwrap_or(&s.body_force).as_ref())
    }

    /// Set-ups that run but cannot be meant (SV315, SV316, SV317, ADR 1597), from the state at hand, and SV323 (ADR 1730).
    pub fn setup_slips(&self) -> Vec<crate::rules::RuleDiagnostic> {
        match &self.engine {
            Engine::Steady(s) => {
                let mut slips = crate::setup_slips::of(&self.case, &self.geom, &s.u, &s.p);
                // SV331 (ADR 1818)
                let sums: Vec<f64> = s.u.planes().iter().flat_map(|p| p.sums()).map(|(_, sum)| sum).collect();
                let bounded = sums.iter().filter(|s| **s > 1.0).count();
                slips.extend((bounded > 0).then(|| crate::symmetry_face_opt::rule(bounded, sums.len())));
                slips
            }
            Engine::Transient(s) => crate::setup_slips::of(&self.case, &self.geom, &s.u, &s.p),
            // SV323 (ADR 1730)
            Engine::VarDensity(_) => {
                let flat = crate::flat_cells::Steepest::at_risk(&self.case, &self.geom.mesh);
                flat.iter().map(|s| s.rule()).collect()
            }
            _ => Vec::new(),
        }
    }

    /// The porous zone that slows the cells beside a prescribed velocity most (SV314, ADR 1582), for the state at hand.
    pub fn slow_inlet(&self) -> Option<crate::porous_inlet::SlowInlet> {
        let held = crate::porous_inlet::on(&self.case)
            || !crate::porous_inlet::refusals(&self.case).is_empty()
            || self.cht.as_ref().is_some_and(|c| c.frozen_flux.is_some());
        let sources = self.sources.as_ref().filter(|_| !held)?;
        match &self.engine {
            Engine::Steady(s) => crate::porous_inlet::SlowInlet::of(&self.geom, sources, &s.u, &s.p),
            Engine::Transient(s) => crate::porous_inlet::SlowInlet::of(&self.geom, sources, &s.u, &s.p),
            _ => None,
        }
    }

    /// The symmetry and slip patches of the start mesh that the solver in use leaves open because they lie oblique to the axes
    /// (SV308, ADR 1406): name, kind and faces. A plane that SV316 names is left to it: its remedy closes the plane too.
    pub fn oblique_open_planes(&self) -> Vec<(String, String, rcfd_fv::pressure::ObliqueOpen)> {
        if matches!(self.engine, Engine::Compressible(_))
            || get_b(&self.case, "solver.frozen_flow")
            || crate::symmetry_opt::implicit(&self.case)
        {
            return Vec::new();
        }
        let lagging = crate::setup_slips::lagging_planes(&self.case, &self.geom, self.velocity());
        rcfd_fv::pressure::oblique_open(&self.geom, self.velocity(), self.pressure())
            .into_iter()
            .filter(|o| !lagging.contains(&o.patch))
            .map(|o| {
                let name = self.geom.mesh.patches()[o.patch].name.clone();
                let kind = get_s(&self.case, &format!("boundaries.{name}.velocity"));
                (name, kind, o)
            })
            // the variable-density solver (ADR 0005) and VOF (ADR 1538) close `symmetry` planes at any angle; the first closes slip
            // walls only along the axes, the second takes none
            .filter(|(_, kind, _)| {
                !(matches!(self.engine, Engine::VarDensity(_) | Engine::Vof(_)) && kind == "symmetry")
            })
            .collect()
    }

    /// True when `cell` has a face on a wall patch (the turbulence role `Wall` of the patch's boundary entry).
    pub fn is_wall_cell(&self, cell: usize) -> bool {
        let n_int = self.geom.n_internal;
        self.geom
            .mesh
            .cell_faces(cell)
            .iter()
            .filter(|&&f| f >= n_int)
            .filter_map(|&f| self.geom.mesh.patch_of_face(f))
            .any(|p| crate::rules::is_wall_patch(&self.case, p))
    }

    /// The step of the last step taken (`None` before the first step or for another engine).
    pub fn last_step_dt(&self) -> Option<f64> {
        match &self.engine {
            Engine::Transient(s) => s.history.last().map(|h| h.dt),
            _ => None,
        }
    }

    /// The step the run will use once its step control has settled, estimated before the run (ADR 0172 D1): for the adaptive
    /// controller of ADR 0050 (not the error control) and the legacy `solver.max_courant` controller, the step at which the
    /// largest (or rms) Courant number of the present flux equals the controller's aim, `dt_ref aim / Co(dt_ref)` over the
    /// active criteria, clamped to the controller's `min_dt` / `max_dt`; the next proposed step when the present flux gives no
    /// Courant number (rest start) or the controller is not Courant-driven; `solver.dt` for a fixed step and for every other
    /// engine (bit-identical to the estimate before ADR 0172). A flow that has not developed yet is not seen: the
    /// run-time watch of `runctl::drive` covers that.
    pub fn settled_dt_estimate(&self) -> f64 {
        let Engine::Transient(s) = &self.engine else {
            return self.dt;
        };
        if let Some(c) = &self.timectl {
            let st = &c.ctl.settings;
            if st.error_tol > 0.0 {
                return self.dt;
            }
            let dt_ref = c.ctl.dt_next;
            let co = rcfd_fv::stepctl::courant_stats(&s.geom, &s.phi, dt_ref);
            let mut dt = f64::INFINITY;
            for (target, x) in [(st.co_max, co.max), (st.co_rms, co.rms)] {
                if target > 0.0 && x > 1e-300 {
                    dt = dt.min(dt_ref * st.safety * target / x);
                }
            }
            if !dt.is_finite() {
                return dt_ref;
            }
            return dt.min(st.max_dt).max(st.min_dt);
        }
        if let Some(c) = &self.cfl {
            let co = rcfd_fv::ddt::max_courant(&s.geom, &s.phi, self.dt);
            if co > 1e-300 {
                return (self.dt * c.max_cfl / co).min(c.max_dt).max(c.min_dt);
            }
        }
        self.dt
    }

    /// The face viscosity that [`step`](Self::step) would hand the incompressible transient solver before its next step,
    /// computed without changing the simulation (ADR 0160 D6): with a rheology law, the law on a copy of its state (the
    /// transient call: no temperature, relaxed against the copy's history) on the current velocity, which is what the step
    /// sets; else with a turbulence model, the model's present face viscosity (laminar zones masked), not the state after the
    /// step's own sweep; else `None` (the constant `physics.nu`). `None` also for other engines and when the law fails.
    pub fn next_step_viscosity(&self) -> Option<Vec<f64>> {
        match &self.engine {
            Engine::Transient(s) => self.next_step_viscosity_of(s).ok().flatten(),
            _ => None,
        }
    }

    fn next_step_viscosity_of(&self, s: &PimpleSolver) -> std::result::Result<Option<Vec<f64>>, String> {
        if let Some(r) = &self.rheology {
            return r.clone().nu_faces(&self.geom, &s.u, None, self.t_init).map(Some);
        }
        Ok(self.turb.as_ref().map(|t| t.nu_face()))
    }

    /// The face viscosity the incompressible transient solver holds now (`None`: the constant `physics.nu`; read only).
    pub fn solver_face_viscosity(&self) -> Option<Vec<f64>> {
        match &self.engine {
            Engine::Transient(s) => s.nu_face.clone(),
            _ => None,
        }
    }

    /// The face viscosity the momentum equation of the steady, coupled or transient incompressible solver used last
    /// (`None`: the constant `physics.nu`; read only). Used by the `*_effective` force components (ADR 0164).
    pub fn momentum_face_viscosity(&self) -> Option<Vec<f64>> {
        match &self.engine {
            Engine::Steady(s) => s.nu_face.clone(),
            Engine::Coupled(s) => s.nu_face.clone(),
            Engine::Transient(s) => s.nu_face.clone(),
            _ => None,
        }
    }

    /// Registry key and label of the active turbulence model (`None` for laminar runs).
    pub fn turbulence_model(&self) -> Option<(String, String)> {
        if vd::takes_sst(&self.case) {
            return Some(("k_omega_sst".into(), turb::model_label(&self.case)));
        }
        self.turb
            .as_ref()
            .map(|t| (t.model.key().to_string(), turb::model_label(&self.case)))
    }

    /// Coefficients (name, value) of the active turbulence model.
    pub fn turbulence_coefficients(&self) -> Vec<(String, f64)> {
        if vd::takes_sst(&self.case) {
            let table = rcfd_turb::sst_coefficient_table().into_iter();
            return table.map(|c| (c.name.to_string(), c.value)).collect();
        }
        self.turb.as_ref().map_or_else(Vec::new, |t| {
            t.model
                .coefficients()
                .into_iter()
                .map(|c| (c.name.to_string(), c.value))
                .collect()
        })
    }

    /// Change the turbulence model or its settings in a live simulation (F-044): the turbulence state is rebuilt from
    /// `new_case` while the velocity, pressure, flux, iteration counter and monitors are kept. The new model starts from
    /// the current eddy viscosity. Only RANS-to-RANS changes are possible (the laminar and RANS engines differ), and the
    /// rest of `new_case` must equal the case the simulation was built from. Errors leave the simulation unchanged.
    pub fn reconfigure_turbulence(&mut self, new_case: &Case) -> std::result::Result<(), Vec<Diagnostic>> {
        if vd::takes_sst(&self.case) {
            return Err(diag(
                "turbulence.model",
                "the turbulence settings of a running variable-density simulation cannot be changed: rebuild it",
            ));
        }
        let Some(old) = self.turb.as_ref() else {
            return Err(diag(
                "turbulence.model",
                "this simulation was built without a RANS turbulence model: rebuild it to switch from laminar",
            ));
        };
        if !turb::enabled(new_case) {
            return Err(diag(
                "turbulence.model",
                "a running RANS simulation cannot be switched to laminar: rebuild it",
            ));
        }
        let errs = turb::check(new_case);
        if !errs.is_empty() {
            return Err(errs);
        }
        // ADR 0166 amendment 1: the free-stream far-field default depends on the model, so the old model's inlet list is
        // filtered by the new roles and completed by the patches the new model makes free-stream inlets
        let mut speeds: Vec<(String, Vec<f64>)> = old
            .inlet_speeds
            .iter()
            .filter(|(n, _)| turb::role(new_case, n) == turb::Role::Inlet)
            .cloned()
            .collect();
        for n in new_case.tree.names("boundaries").unwrap_or_default() {
            if turb::freestream_role(new_case, &n) && !speeds.iter().any(|(m, _)| *m == n) {
                if let Some(patch) = self.geom.mesh.patch(&n) {
                    let u = vec3::norm(get_v(new_case, &format!("boundaries.{n}.velocity_value"), [0.0; 3]));
                    speeds.push((n, vec![u; patch.faces().count()]));
                }
            }
        }
        let mut st = TurbState::new(new_case, &self.geom, &speeds)?;
        st.model.initialize_from_nut(old.model.nut());
        self.turb = Some(st);
        self.case = new_case.clone();
        self.take_planes_at_face_centres();
        if std::mem::take(&mut self.range_stop) {
            // F-1349, ADR 1425 D7: the session goes on with a new watch
            self.range = Default::default();
            self.failure = None;
        }
        self.done = false;
        self.converged = false;
        self.stop_reason = None;
        Ok(())
    }

    /// Evaluate the user-function monitors (or, with `at_end`, the execute-at-end hooks) on the current fields;
    /// returns an error text on failure.
    fn udf_monitor_step(&mut self, x: f64, at_end: bool) -> Option<String> {
        let names = if at_end { &self.udf_at_end } else { &self.udf_monitors };
        if names.is_empty() || matches!(self.engine, Engine::Compressible(_) | Engine::VarDensity(_)) {
            return None;
        }
        let names = names.clone();
        let mut udfs = std::mem::take(&mut self.udfs);
        let mut sums = Vec::new();
        let mut error = None;
        {
            let geom = self.geom.clone();
            let (cc, vol) = (geom.mesh.cell_centres(), geom.mesh.cell_volumes());
            let (u, p) = (&self.velocity().values, &self.pressure().values);
            let tc = self.energy.as_ref().map(|e| &e.solver.t.values);
            'outer: for name in &names {
                let m = udfs.get_mut(name).expect("checked at build time");
                let mut sum = 0.0;
                for c in 0..cc.len() {
                    let tcell = tc.map_or(0.0, |t| t[c]);
                    let v = if at_end {
                        m.execute_at_end(cc[c], vol[c], u[c], p[c], tcell)
                    } else {
                        m.monitor(cc[c], vol[c], u[c], p[c], tcell)
                    };
                    match v {
                        Ok(v) => sum += v * vol[c],
                        Err(e) => {
                            error = Some(e);
                            break 'outer;
                        }
                    }
                }
                sums.push((format!("{}{name}", if at_end { "udf_end_" } else { "udf_" }), sum));
            }
        }
        self.udfs = udfs;
        for (n, v) in sums {
            self.monitors.push(&n, "", x, v);
        }
        error
    }

    /// Last step summary.
    pub fn last(&self) -> Option<StepSummary> {
        self.last
    }

    /// Velocity field.
    pub fn velocity(&self) -> &VectorField {
        match &self.engine {
            Engine::Steady(s) => &s.u,
            Engine::Coupled(s) => &s.u,
            Engine::Transient(s) => &s.u,
            Engine::Compressible(c) => &c.u,
            Engine::VarDensity(v) => &v.solver.u,
            Engine::Vof(v) => &v.solver.u,
        }
    }

    /// Kinematic pressure field (the modified pressure `p_rgh` [Pa] of a multiphase run; the pressure `p` is `field("p")`).
    pub fn pressure(&self) -> &ScalarField {
        match &self.engine {
            Engine::Steady(s) => &s.p,
            Engine::Coupled(s) => &s.p,
            Engine::Transient(s) => &s.p,
            Engine::Compressible(c) => &c.p,
            Engine::VarDensity(v) => &v.solver.p,
            Engine::Vof(v) => &v.solver.p_rgh,
        }
    }

    /// Face flux (volumetric for the incompressible algorithms, mass flux for the compressible solver).
    pub fn flux(&self) -> &[f64] {
        match &self.engine {
            Engine::Steady(s) => &s.phi,
            Engine::Coupled(s) => &s.phi,
            Engine::Transient(s) => &s.phi,
            Engine::Compressible(c) => &c.phi,
            Engine::VarDensity(v) => &v.solver.phi,
            Engine::Vof(v) => &v.solver.phi,
        }
    }

    /// Advance one iteration (steady) or time step (transient) and record monitors.
    pub fn step(&mut self) -> StepSummary {
        // F-342, ADR 0262 D3: the first step of a case with [mesh.adapt] is the whole adaptive loop
        if self.adapt_pending() {
            return self.step_adaptive();
        }
        self.time_snap = None;
        if self.broken.take().is_some() {
            // ADR 1731 D5: the caller goes on, for example with a new state
            self.range_stop = false;
            self.failure = None;
        }
        self.start_values();
        self.scale_floors();
        if let Some(t) = &self.turb {
            self.range.start(&self.geom, &t.wall_faces, &t.model.scalars());
        }
        if let Engine::VarDensity(v) = &self.engine {
            if let Some(m) = v.sst() {
                let walls: Vec<usize> = m.y_plus().iter().map(|w| w.0).collect();
                let fields = [("k", &m.k.field), ("omega", &m.omega.field)];
                self.range.start(&self.geom, &walls, &fields);
            }
        }
        // ADR 0160 D1: the step is one of `fixed_step`'s (fixed solver.dt or the legacy Courant controller)
        let mut fixed_end = false;
        self.update_marangoni();
        let mut reason_override: Option<String> = None;
        let mut udf_error: Option<String> = None;
        let mut passes = None;
        if let Some(mut tw) = self.two_way.take() {
            // steady two-way coupling (ADR 0059 D4): re-track on the current field when due
            if tw.due(self.iteration()) {
                if let Err(e) = tw.update(self) {
                    udf_error = Some(format!("particle coupling: {e}"));
                }
            }
            self.two_way = Some(tw);
        }
        let frozen = self.cht.as_ref().is_some_and(|c| c.frozen_flux.is_some());
        // F-1588 (ADR 1671 D2, D5): the boundary values of the step; without them the step is not taken
        // F-1509, ADR 1673 amendment 7: before them another mesh when its time has come, and a step that ends on the next change
        let mut changed = Ok(());
        let mut wanted = self.dt;
        let no_values = match &mut self.engine {
            Engine::VarDensity(v) => {
                changed = change_mesh_when_due(&mut self.dynmesh, &mut v.solver, &mut self.geom, &mut self.monitors);
                if let Some(dm) = &self.dynmesh {
                    wanted = dm.step_to_change(v.solver.time, wanted, self.end_time);
                }
                let dt = fixed_step(v.solver.time, wanted, self.end_time).0;
                v.set_values(dt).err().filter(|_| changed.is_ok())
            }
            _ => None,
        };
        let summary = match &mut self.engine {
            Engine::Steady(s) if frozen => {
                // prescribed flow (ADR 0024 D5): only the energy equation is iterated
                self.frozen_iter += 1;
                let iteration = self.frozen_iter;
                if let Some(en) = &mut self.energy {
                    let joule = joule_source(&mut self.electric, &self.geom, &en.solver.t.values, &mut udf_error);
                    if let Some(zs) = &self.zone_sources {
                        zs.apply_temperature(&mut en.solver, joule, 0.0);
                    } else if self.electric.is_some() {
                        en.solver.source = joule;
                    }
                    en.sweep(&s.phi, None);
                }
                let converged = self.energy.as_ref().is_none_or(|e| e.converged(self.tol_u));
                StepSummary {
                    index: iteration,
                    time: 0.0,
                    res_u: 0.0,
                    res_p: 0.0,
                    continuity: 0.0,
                    done: converged || iteration >= self.max_iter,
                    converged,
                }
            }
            Engine::Transient(s) if frozen => {
                // ADR 0145 D1: a rounding remainder is absorbed into the last whole step (no warning: no pressure here)
                let (dt, last) = fixed_step(s.time, self.dt, self.end_time);
                fixed_end = true;
                if let Some(en) = &mut self.energy {
                    let joule = joule_source(&mut self.electric, &self.geom, &en.solver.t.values, &mut udf_error);
                    if let Some(zs) = &self.zone_sources {
                        zs.apply_temperature(&mut en.solver, joule, s.time + dt);
                    } else if self.electric.is_some() {
                        en.solver.source = joule;
                    }
                    if let Some(ph) = &mut self.phase {
                        let src = en.solver.source.clone();
                        match ph.advance(
                            &self.geom,
                            &mut en.solver.t,
                            en.solver.alpha_face.as_deref(),
                            dt,
                            src.as_deref(),
                        ) {
                            Ok(res) => en.res_t = res,
                            Err(e) => udf_error = Some(e),
                        }
                        en.solver.history.push(en.solver.t.values.clone(), dt);
                    } else {
                        en.advance(&s.phi, dt, s.settings.time_scheme);
                    }
                }
                s.time += dt;
                let step = s.history.len() + 1;
                s.history.push(rcfd_fv::pimple::StepInfo {
                    step,
                    time: s.time,
                    dt,
                    courant: 0.0,
                    continuity: 0.0,
                    res_u: 0.0,
                    res_p: 0.0,
                    p_iters: 0,
                });
                StepSummary {
                    index: step,
                    time: s.time,
                    res_u: 0.0,
                    res_p: 0.0,
                    continuity: 0.0,
                    done: last || s.time >= self.end_time - 1e-12,
                    converged: false,
                }
            }
            Engine::Steady(s) => {
                if let Some(t) = &mut self.turb {
                    // eddy viscosity from the current flux, then the momentum step with it
                    if t.model.needs_wall_driving() {
                        t.model.set_wall_driving(&s.p, s.body_acceleration().as_deref());
                    }
                    t.change = t.model.update(&s.u, &s.phi);
                    s.nu_face = Some(t.nu_face());
                }
                let temp_cells: Option<&[f64]> = self.energy.as_ref().map(|en| en.solver.t.values.as_slice());
                if let Some(r) = &mut self.rheology {
                    match r.nu_faces(&self.geom, &s.u, temp_cells, self.t_init) {
                        Ok(v) => s.nu_face = Some(v),
                        Err(e) => udf_error = Some(e),
                    }
                }
                let mut udf_force = None;
                if let Some(name) = &self.udf_momentum {
                    let (cc, u) = (self.geom.mesh.cell_centres(), &s.u.values);
                    let u0 = self.udfs.get_mut(name).expect("checked at build time");
                    let cells: std::result::Result<Vec<Vec3>, String> =
                        (0..cc.len()).map(|c| u0.momentum_source(cc[c], 0.0, u[c])).collect();
                    match cells {
                        Ok(v) => udf_force = Some(BodyForce::from_cells(&self.geom, v)),
                        Err(e) => udf_error = Some(e),
                    }
                }
                if let (Some(name), None) = (&self.udf_viscosity, &udf_error) {
                    // the face loop of F-122, with one value per periodic pair for pair (ADR 0227 D1)
                    let u0 = self.udfs.get_mut(name).expect("checked at build time");
                    match crate::udf::face_viscosity(u0, &self.geom, &s.u.values, temp_cells, self.udf_seam.as_deref())
                    {
                        Ok(nu) => s.nu_face = Some(nu),
                        Err(e) => udf_error = Some(e),
                    }
                }
                if let (Some(pr), Some(en)) = (&self.props, &self.energy) {
                    if let Some(nu) = pr.nu_faces(&self.geom, &en.solver.t) {
                        s.nu_face = Some(nu);
                    }
                }
                let (src_force, src_sink) = match &self.sources {
                    Some(src) => src.evaluate(&self.geom, &s.u),
                    None => (None, None),
                };
                if let Some(cm) = &mut self.components {
                    s.face_jump = cm.face_jump(&self.geom, &s.phi);
                    if s.simplec_boundary_compensation {
                        s.lagged_outlet_pressure = cm.lagged_outlets(&self.geom);
                    }
                    for (patch, pk) in cm.network_pressures(&self.geom, &s.phi) {
                        let _ = s.p.set_bc(&self.geom, &patch, Box::new(FixedValue::scalar(pk)));
                    }
                }
                s.sink = src_sink;
                s.conv_flux_offset = self.sources.as_ref().and_then(|x| x.frame_flux.clone());
                s.component_diag_correction =
                    s.conv_flux_offset.is_some() || get_s(&self.case, "solver.component_diagonal") == "corrected";
                s.wall_pressure_trapezoid =
                    src_force.is_some() && self.sources.as_ref().is_some_and(|x| x.wall_pressure_trapezoid);
                s.coupled_body_pair_mean = s.wall_pressure_trapezoid;
                s.coupled_offdiag_in_h1 =
                    self.sources.as_ref().is_some_and(|x| x.cyclic_seams) || s.cyclic_partner_in_h1_test_only;
                let tw_force = self.two_way.as_ref().and_then(|t| t.force().cloned());
                if self.energy.is_some() || self.udf_momentum.is_some() || src_force.is_some() || tw_force.is_some() {
                    let bous = self.energy.as_ref().and_then(|en| {
                        en.buoyancy
                            .then(|| boussinesq_force(&self.geom, &en.solver.t, en.beta, en.gravity, en.t_ref))
                    });
                    let mut total = self.base_body.clone();
                    for part in [bous, udf_force, src_force, tw_force].into_iter().flatten() {
                        match &mut total {
                            Some(t) => t.add(&part),
                            None => total = Some(part),
                        }
                    }
                    s.body_force = total;
                }
                if let Some(e) = &udf_error {
                    reason_override = Some(e.clone());
                }
                if let Some(mx) = &mut self.mixing {
                    if mx.due(s.history.len()) {
                        if let Err(e) = mx.exchange(&self.geom, &mut s.u, &mut s.p, &s.phi) {
                            udf_error = Some(e);
                        }
                    }
                }
                if let Some(cat) = &mut self.catalogue {
                    cat.refresh(&self.geom, &mut s.u, &mut s.p, &s.phi);
                }
                let i = s.iterate();
                if self.steady_diverged.is_none() {
                    // ADR 0077 amendment 1: recorded here, the run-control driver ends the run
                    self.steady_diverged = self
                        .steady_guard
                        .as_mut()
                        .and_then(|gd| gd.check(&self.geom, &i, &s.u, &s.p.values, &s.phi));
                }
                let mut chem_heat: Option<Vec<f64>> = None;
                if let Some(ch) = &self.chem {
                    match crate::chemistry::apply_steady(
                        ch,
                        self.scalars.as_mut(),
                        self.energy.as_ref().map(|e| e.solver.t.values.as_slice()),
                        self.turb.as_ref(),
                    ) {
                        Ok(h) => chem_heat = h,
                        Err(e) => udf_error = Some(e),
                    }
                }
                let chem_on = chem_heat.is_some();
                if let Some(en) = &mut self.energy {
                    let mut base_alpha = None;
                    if let Some(pr) = &self.props {
                        if let Some(a) = pr.alpha_faces(&self.geom, &en.solver.t) {
                            base_alpha = Some(a.clone());
                            en.solver.alpha_face = Some(a);
                        }
                    }
                    if let Some(name) = &self.udf_conductivity {
                        let fc = self.geom.mesh.face_centres();
                        let tf = crate::properties::face_values(&self.geom, &en.solver.t);
                        let m = self.udfs.get_mut(name).expect("checked at build time");
                        let a: std::result::Result<Vec<f64>, String> = (0..fc.len())
                            .map(|f| m.thermal_conductivity(fc[f], 0.0, tf[f]).map(|k| k / en.rho_cp))
                            .collect();
                        match a {
                            Ok(a) => en.solver.alpha_face = Some(a),
                            Err(e) => udf_error = Some(e),
                        }
                    }
                    if let (Some(h), Some(t)) = (&en.turbulent, &self.turb) {
                        h.apply(t, self.nu, &mut en.solver);
                    }
                    if let Some(cm) = &mut self.components {
                        en.solver.source = cm.heat_sources(&self.geom, &s.phi, &en.solver.t);
                    }
                    if let Some(zs) = &self.zone_sources {
                        let base = if self.components.is_some() {
                            en.solver.source.clone()
                        } else {
                            None
                        };
                        zs.apply_temperature(&mut en.solver, base, 0.0);
                    }
                    if let Some(mut h) = chem_heat.take() {
                        // the other sources of this iteration were assigned above; add the heat release
                        if self.components.is_some() || self.zone_sources.is_some() {
                            if let Some(b) = &en.solver.source {
                                for (x, y) in h.iter_mut().zip(b) {
                                    *x += y;
                                }
                            }
                        }
                        en.solver.source = Some(h);
                    }
                    if let Some(q) = self.two_way.as_ref().and_then(|t| t.heat_source()) {
                        // heat given to the carrier by the parcels (ADR 0059 D7), K/s
                        let mut h = q.to_vec();
                        if self.components.is_some() || self.zone_sources.is_some() || chem_on {
                            if let Some(b) = &en.solver.source {
                                for (x, y) in h.iter_mut().zip(b) {
                                    *x += y;
                                }
                            }
                        }
                        en.solver.source = Some(h);
                    }
                    if let Some(name) = &self.udf_energy {
                        // W/m^3 -> K/s, added to the sources assigned above in this iteration (if any)
                        let fresh = self.components.is_some()
                            || self.zone_sources.is_some()
                            || chem_on
                            || self.two_way.as_ref().is_some_and(|t| t.heat_source().is_some());
                        let (cc, t) = (self.geom.mesh.cell_centres(), &en.solver.t.values);
                        let m = self.udfs.get_mut(name).expect("checked at build time");
                        let h: std::result::Result<Vec<f64>, String> = (0..cc.len())
                            .map(|c| m.energy_source(cc[c], 0.0, t[c]).map(|q| q / en.rho_cp))
                            .collect();
                        match h {
                            Ok(mut h) => {
                                if let (true, Some(b)) = (fresh, &en.solver.source) {
                                    for (x, y) in h.iter_mut().zip(b) {
                                        *x += y;
                                    }
                                }
                                en.solver.source = Some(h);
                            }
                            Err(e) => udf_error = Some(e),
                        }
                    }
                    let before = en.turbulent.is_some().then(|| en.solver.t.values.clone());
                    en.sweep(&s.phi, self.radiation.as_mut().map(|r| (r, base_alpha)));
                    if let (Some(h), Some(before), None) = (&mut en.turbulent, before, &udf_error) {
                        udf_error = h.grown(&before, &en.solver, &self.case); // ADR 1852 D8
                        let heat = wall_heat::TurbulentHeat::mass_error(&en.solver, &s.phi, en.rho_cp); // D9
                        self.monitors.push("mass_error_heat", "W", i.iteration as f64, heat);
                    }
                }
                if let Some(cm) = &self.components {
                    for (name, v) in cm.values() {
                        self.monitors.push(&name, "", i.iteration as f64, v);
                    }
                }
                if let Some(sc) = self.scalars.as_mut() {
                    let cc = self.geom.mesh.cell_centres();
                    for (name, module) in &self.udf_scalar {
                        let vals = sc.field(name).unwrap_or_default();
                        let m = self.udfs.get_mut(module).expect("checked at build time");
                        let v: std::result::Result<Vec<f64>, String> =
                            (0..vals.len()).map(|c| m.scalar_source(cc[c], 0.0, vals[c])).collect();
                        match v {
                            Ok(v) => sc.set_udf_source(name, v),
                            Err(e) => udf_error = Some(e),
                        }
                    }
                }
                let sctx = StepCtx {
                    zone: self.zone_sources.as_ref(),
                    temperature: self.energy.as_ref().map(|e| e.solver.t.values.as_slice()),
                    time: 0.0,
                };
                if let Some(sc) = &mut self.scalars {
                    sc.iterate(&s.phi, s.nu_face.as_deref(), &sctx);
                }
                let converged = i.res_u < self.tol_u
                    && i.res_p < self.tol_p
                    && self.scalars.as_ref().is_none_or(|sc| sc.converged(self.tol_u))
                    && self.energy.as_ref().is_none_or(|e| e.converged(self.tol_u))
                    && self.turb.as_ref().is_none_or(|t| t.change < self.tol_u)
                    && self.two_way.as_ref().is_none_or(|t| t.converged())
                    && self.mixing.as_ref().is_none_or(|m| m.converged());
                StepSummary {
                    index: i.iteration,
                    time: 0.0,
                    res_u: i.res_u,
                    res_p: i.res_p,
                    continuity: i.continuity,
                    done: converged || i.iteration >= self.max_iter,
                    converged,
                }
            }
            Engine::Coupled(s) => {
                if self.energy.is_some() || self.sources.is_some() {
                    // uniform body force plus Boussinesq buoyancy of the current temperature (ADR 0029 D2, D5), plus the
                    // MRF acceleration -Omega x u of the current iterate (F-126, ADR 1109)
                    let bous = self.energy.as_ref().and_then(|en| {
                        en.buoyancy
                            .then(|| boussinesq_force(&self.geom, &en.solver.t, en.beta, en.gravity, en.t_ref))
                    });
                    let src = self.sources.as_ref().and_then(|x| x.evaluate(&self.geom, &s.u).0);
                    let mut total = self.base_body.clone();
                    for part in [bous, src].into_iter().flatten() {
                        match &mut total {
                            Some(t) => t.add(&part),
                            None => total = Some(part),
                        }
                    }
                    s.body_force = total;
                }
                if let Some(mx) = &mut self.mixing {
                    // F-126 (ADR 1109): the exchange before the iteration, as on the steady path
                    if mx.due(s.iterations()) {
                        if let Err(e) = mx.exchange(&self.geom, &mut s.u, &mut s.p, &s.phi) {
                            udf_error = Some(e);
                        }
                    }
                }
                let known = s.mass_unsolved_at;
                let i = s.iterate();
                if let (None, Some(at)) = (known, s.mass_unsolved_at) {
                    let tol = s.settings.linear.tol_rel;
                    self.landing_warnings.push(serde_json::json!({
                        "kind": "mass_balance_unsolved", "iteration": at, "tolerance": tol,
                        "message": format!(
                            "iteration {at}: the coupled linear solve meets solver.pressure_rel_tol = {tol:e} by the momentum equations \
                             alone and leaves a growing part of the mass balance unsolved, as it can on a mesh one cell deep; the run may \
                             diverge or settle on a wrong flow. Set a smaller solver.pressure_rel_tol, for example 1e-10"
                        ),
                    }));
                }
                if self.steady_diverged.is_none() {
                    // ADR 0077 amendment 1: recorded here, the run-control driver ends the run
                    self.steady_diverged = self
                        .steady_guard
                        .as_mut()
                        .and_then(|gd| gd.check(&self.geom, &i, &s.u, &s.p.values, &s.phi));
                }
                if let Some(ch) = &self.chem {
                    if let Err(e) = crate::chemistry::apply_steady(ch, self.scalars.as_mut(), None, self.turb.as_ref())
                    {
                        udf_error = Some(e);
                    }
                }
                if let Some(en) = &mut self.energy {
                    en.sweep(&s.phi, None);
                }
                if let Some(sc) = &mut self.scalars {
                    sc.iterate(&s.phi, None, &StepCtx::default());
                }
                let converged = i.res_u < self.tol_u
                    && i.res_p < self.tol_p
                    && self.scalars.as_ref().is_none_or(|sc| sc.converged(self.tol_u))
                    && self.energy.as_ref().is_none_or(|e| e.converged(self.tol_u))
                    && self.mixing.as_ref().is_none_or(|m| m.converged());
                StepSummary {
                    index: i.iteration,
                    time: 0.0,
                    res_u: i.res_u,
                    res_p: i.res_p,
                    continuity: i.continuity,
                    done: converged || i.iteration >= self.max_iter,
                    converged,
                }
            }
            Engine::Compressible(c) => {
                let t_end = (!c.steady).then_some(self.end_time);
                // F-259, ADR 0191 W4: the ALE step on a moving mesh; a failure of the mesh motion stops the run as on the
                // incompressible path
                let moved = match &mut self.mixing {
                    // F-1206 (ADR 1483 D3): a failure of the exchange stops the run as one of the mesh motion does
                    Some(mx) if mx.due(c.solver.steps) => mx.exchange_gas(&mut c.solver).err().map(Err),
                    _ => None,
                }
                .or_else(|| self.dynmesh.as_mut().map(|dm| c.advance_moving(t_end, dm)));
                let a = match moved {
                    None => c.advance(t_end),
                    Some(Ok(a)) => {
                        self.geom = Arc::new(c.solver.geom.clone());
                        a
                    }
                    Some(Err(e)) => {
                        udf_error = Some(e);
                        crate::comp::Advance {
                            res_rho: f64::NAN,
                            res_p: f64::NAN,
                            mass_drift: f64::NAN,
                            dt: 0.0,
                            error: None,
                        }
                    }
                };
                c.refresh();
                let index = c.solver.steps;
                let (done, converged) = if let Some(e) = &a.error {
                    reason_override = Some(format!("compressible solver failed at step {index}: {e}"));
                    (true, false)
                } else if c.steady {
                    let conv = a.res_rho < c.tol && self.mixing.as_ref().is_none_or(|m| m.converged());
                    if conv {
                        reason_override = Some(format!(
                            "steady state: largest relative density change per step {:.3e} < {:.3e}",
                            a.res_rho, c.tol
                        ));
                    }
                    (conv || index >= self.max_iter, conv)
                } else {
                    (c.solver.time >= self.end_time - 1e-12 * self.end_time.max(1.0), false)
                };
                self.monitors.push("dt", "s", index as f64, a.dt);
                self.monitors
                    .push("courant", "", index as f64, get_f(&self.case, "compressible.cfl"));
                self.monitors.push("res_rho", "", index as f64, a.res_rho);
                // F-1554, ADR 1662: the worst cell of a mesh whose walls have motions of their own
                let worst = self.dynmesh.as_ref().and_then(|d| d.worst_cell());
                if let Some(w) = worst.filter(|_| udf_error.is_none()) {
                    self.monitors.push("worst_cell_ratio", "", index as f64, w.ratio);
                    self.monitors.push("worst_cell", "", index as f64, w.cell as f64);
                }
                StepSummary {
                    index,
                    time: if c.steady { 0.0 } else { c.solver.time },
                    res_u: a.res_rho,
                    res_p: a.res_p,
                    continuity: a.mass_drift,
                    done,
                    converged,
                }
            }
            Engine::VarDensity(v) if no_values.is_some() => {
                reason_override = no_values.map(|e| format!("variable-density solver stopped before a step: {e}"));
                StepSummary {
                    index: v.steps,
                    time: v.solver.time,
                    res_u: f64::NAN,
                    res_p: f64::NAN,
                    continuity: f64::NAN,
                    done: true,
                    converged: false,
                }
            }
            Engine::VarDensity(v) if v.solver.settings.transient.is_some() => {
                // transient variable density (ADR 0009): one time step of SIMPLE-inner iterations; a rounding remainder is
                // absorbed into the last whole step (ADR 0145 D1)
                let (dt, last) = fixed_step(v.solver.time, wanted, self.end_time);
                fixed_end = true;
                let step = match &mut self.dynmesh {
                    None => v.solver.advance(dt).map_err(|e| e.to_string()),
                    // F-1504, ADR 1663: a failure stops the run as on the incompressible path
                    Some(dm) => changed.and_then(|()| dm.step_gas(&mut v.solver, dt)).map_err(|e| {
                        let e = crate::dynmesh::failure_message(v.steps + 1, v.solver.time + dt, &e);
                        udf_error = Some(e.clone());
                        e
                    }),
                };
                if self.dynmesh.is_some() {
                    self.geom = v.solver.geom.clone();
                }
                match step {
                    Ok(si) => {
                        v.steps += 1;
                        v.last = Some(si.last);
                        v.max_du = si.last.max_du;
                        let l = si.last;
                        let finite =
                            si.change.is_finite() && l.res_u.is_finite() && l.res_p.is_finite() && l.res_h.is_finite();
                        if !finite {
                            let flat = crate::flat_cells::Steepest::at_risk(&self.case, &v.solver.geom.mesh);
                            reason_override = Some(format!(
                                "variable-density solver diverged at time {} (non-finite inner iteration); {}",
                                si.time,
                                crate::vd::divergence_advice(
                                    &v.solver,
                                    &flat.map_or_else(
                                        || "lower solver.dt or the relaxation factors".into(),
                                        |s| s.advice()
                                    )
                                )
                            ));
                        }
                        if let Some(w) = short_last_step(v.steps, si.time, dt, wanted, self.end_time) {
                            self.landing_warnings.push(w);
                        }
                        self.landing_warnings
                            .extend(short_step_before_change(v.steps, si.time, wanted, self.dt));
                        if let (true, Some(left)) = (finite, si.held_back) {
                            if crate::held_back::Lagging::count(&mut self.lagging, v.steps, left) {
                                self.landing_warnings
                                    .extend(self.lagging.as_ref().map(|l| l.notice().warning()));
                            }
                        }
                        // F-1756, ADR 1812 D1, D4: a step that is held back has its own notice
                        let tr = v.solver.settings.transient.filter(|_| finite && si.held_back.is_none());
                        passes = tr.map(|tr| crate::unsettled_steps::Passes {
                            settled: si.converged,
                            change: si.change,
                            tolerance: tr.tol,
                            asked: tr.tol != crate::vd::INNER_TOLERANCE,
                            tolerance_key: "fluid.inner_tolerance",
                            most: tr.max_inner,
                            most_key: "fluid.inner_iterations",
                        });
                        if let (true, Some(rest), Some(tr)) = (finite, &si.rest, &v.solver.settings.transient) {
                            if self.loose.add(v.steps, tr.tol, rest) {
                                self.landing_warnings.extend(self.loose.notice().map(|n| n.warning()));
                            }
                        }
                        self.monitors.push("res_T", "", si.time, l.res_h);
                        self.monitors.push("inner_iterations", "", si.time, si.inner as f64);
                        self.monitors.push("dt", "s", si.time, dt);
                        // F-1554, ADR 1662: the worst cell of a mesh whose walls have motions of their own
                        if let Some(w) = self.dynmesh.as_ref().and_then(|d| d.worst_cell()) {
                            self.monitors.push("worst_cell_ratio", "", si.time, w.ratio);
                            self.monitors.push("worst_cell", "", si.time, w.cell as f64);
                        }
                        push_spaces(&mut self.monitors, self.dynmesh.as_ref(), si.time);
                        StepSummary {
                            index: v.steps,
                            time: si.time,
                            res_u: l.res_u,
                            res_p: l.res_p,
                            continuity: l.continuity,
                            done: !finite || last || si.time >= self.end_time - 1e-12,
                            converged: false,
                        }
                    }
                    Err(e) => {
                        reason_override = Some(e);
                        StepSummary {
                            index: v.steps,
                            time: v.solver.time,
                            res_u: f64::NAN,
                            res_p: f64::NAN,
                            continuity: f64::NAN,
                            done: true,
                            converged: false,
                        }
                    }
                }
            }
            Engine::VarDensity(v) => {
                let i = v.solver.iterate();
                v.max_du = i.max_du;
                v.last = Some(i);
                let finite = i.max_du.is_finite() && i.res_u.is_finite() && i.res_p.is_finite() && i.res_h.is_finite();
                if !finite {
                    let flat = crate::flat_cells::Steepest::at_risk(&self.case, &v.solver.geom.mesh);
                    reason_override = Some(format!(
                        "variable-density solver diverged at iteration {} (non-finite residuals); {}",
                        i.iteration,
                        crate::vd::divergence_advice(
                            &v.solver,
                            &flat.map_or_else(
                                || "lower solver.alpha_u / alpha_p / energy.relax".into(),
                                |s| s.advice()
                            )
                        )
                    ));
                }
                let converged = finite
                    && i.res_u < self.tol_u
                    && i.res_p < self.tol_p
                    && i.res_h < self.tol_u
                    && (v.solver.closure.is_none() || v.solver.closure_change() < self.tol_u);
                self.monitors.push("res_T", "", i.iteration as f64, i.res_h);
                StepSummary {
                    index: i.iteration,
                    time: 0.0,
                    res_u: i.res_u,
                    res_p: i.res_p,
                    continuity: i.continuity,
                    done: !finite || converged || i.iteration >= self.max_iter,
                    converged,
                }
            }
            Engine::Vof(v) => {
                // two-phase free-surface step (ADR 0049): alpha sub-cycled, then PISO / PIMPLE on the mixture; a rounding
                // remainder is absorbed into the last whole step (ADR 0145 D1)
                let (dt, last) = fixed_step(v.solver.time, self.dt, self.end_time);
                fixed_end = true;
                match v.solver.step(dt) {
                    Ok(si) => {
                        v.steps += 1;
                        let finite = si.res_u.is_finite() && si.res_p.is_finite() && si.continuity.is_finite();
                        if !finite {
                            reason_override = Some(format!(
                                "free-surface solver diverged at time {} (non-finite residual); lower solver.dt",
                                si.time
                            ));
                        }
                        if let Some(w) = short_last_step(si.step, si.time, dt, self.dt, self.end_time) {
                            self.landing_warnings.push(w);
                        }
                        self.monitors.push("courant", "", si.time, si.courant);
                        self.monitors.push("alpha_courant", "", si.time, si.alpha_courant);
                        self.monitors.push("dt", "s", si.time, si.dt);
                        StepSummary {
                            index: si.step,
                            time: si.time,
                            res_u: si.res_u,
                            res_p: si.res_p,
                            continuity: si.continuity,
                            done: !finite || last || si.time >= self.end_time - 1e-12,
                            converged: false,
                        }
                    }
                    Err(e) => {
                        reason_override = Some(e.to_string());
                        StepSummary {
                            index: v.steps,
                            time: v.solver.time,
                            res_u: f64::NAN,
                            res_p: f64::NAN,
                            continuity: f64::NAN,
                            done: true,
                            converged: false,
                        }
                    }
                }
            }
            Engine::Transient(s) => {
                // F-1509, ADR 1673: another mesh when its time has come
                let changed = change_mesh_when_due(&mut self.dynmesh, s.as_mut(), &mut self.geom, &mut self.monitors);
                if let Some(mx) = &mut self.mixing {
                    // F-126 (ADR 1109): the exchange before the step, every `every` completed steps
                    if mx.due(s.history.len()) {
                        if let Err(e) = mx.exchange(&self.geom, &mut s.u, &mut s.p, &s.phi) {
                            udf_error = Some(e);
                        }
                    }
                }
                let dt_prev = s.history.last().map_or(self.dt, |h| h.dt);
                // ADR 0050: planned step and landing target of the adaptive controller (error control runs its own loop)
                let planned = match &self.timectl {
                    Some(c) if c.ctl.settings.error_tol <= 0.0 => Some(c.plan(s, self.end_time)),
                    _ => None,
                };
                let mut dt = match (&planned, &self.cfl) {
                    (Some(p), _) => p.0,
                    (None, Some(c)) if !s.history.is_empty() => c.next_dt(&s.geom, &s.phi, dt_prev),
                    _ => self.dt,
                };
                // ADR 0145 D1: the solver's own fixed or legacy-Courant step absorbs a rounding remainder into the last
                // whole step; the step-doubling error control lands by itself (ADR 0050), its local clamp is unchanged
                let fixed = planned.is_none() && !self.timectl.as_ref().is_some_and(|c| c.ctl.settings.error_tol > 0.0);
                // F-1509, ADR 1673: equal steps up to the time of the next mesh
                let wanted = dt;
                if let Some(dm) = &self.dynmesh {
                    dt = dm.step_to_change(s.time, dt, self.end_time);
                }
                let before_change = dt;
                let proposed = dt;
                let mut last = false;
                if fixed {
                    (dt, last) = fixed_step(s.time, dt, self.end_time);
                    fixed_end = true;
                } else if planned.is_none() {
                    dt = dt.min((self.end_time - s.time).max(1e-12));
                }
                // ADR 0162 D2: a step landed on a write or end time (or the fixed step's short last step) is not compared by the
                // adaptive corrector count's dt trigger
                if s.settings.corrector_control.is_some()
                    && (planned.is_some_and(|p| p.1.is_some()) || dt.to_bits() != proposed.to_bits())
                {
                    s.correctors.mark_landing_step();
                }
                if let (Some(c), Some(_)) = (&self.timectl, &planned) {
                    if c.extrapolate {
                        rcfd_fv::stepctl::extrapolate_initial(s, dt);
                    }
                }
                for eb in &self.expr_bcs {
                    match eb.profile(&self.geom, s.time + dt, &mut self.udfs) {
                        Ok(prof) => {
                            let _ = s.u.set_bc(&self.geom, &eb.patch, Box::new(FixedValue(prof)));
                        }
                        Err(e) => {
                            udf_error = Some(e);
                            break;
                        }
                    }
                }
                if let Some(e) = &udf_error {
                    reason_override = Some(e.clone());
                }
                if let Some(pr) = &mut self.particles {
                    if pr.is_two_way() {
                        // ADR 0059 D2: the particles first, over this step, on the field of the old time level
                        let temp = self.energy.as_ref().map(|e| e.solver.t.values.as_slice());
                        // ADR 0208 D2: and on the turbulence fields of the old time level
                        let mut refreshed = pr.refresh_dispersion(&self.case, self.turb.as_ref());
                        if let Some(name) = pr.vapour_species() {
                            // ADR 0348 D3: and on the vapour species of the old time level
                            if let Some(y) = self.scalars.as_ref().and_then(|sc| sc.field(name)) {
                                refreshed = refreshed.and_then(|()| pr.set_carrier_vapour(&y));
                            }
                        }
                        if let Err(e) = refreshed.and_then(|()| pr.pre_step(&self.case, &self.geom, &s.u, temp, dt)) {
                            let e = format!("particle tracking: {e}");
                            reason_override = Some(e.clone());
                            udf_error = Some(e);
                        }
                    }
                }
                // F-286 (ADR 0199 D2): a model that updates in the outer iterations (k-omega SST; k-epsilon and SA without DES,
                // F-294, ADR 0210 D3) makes its sweep at the start of every outer iteration of pimple, in the hook below; here
                // the step only starts (old levels) and the solver gets the present face viscosity
                let outer_turb = self
                    .turb
                    .as_ref()
                    .is_some_and(|t| t.model.updates_in_outer_iterations());
                // ADR 1286: a sub-iterated sliding step that stops leaves the run at its start, both old levels of BDF2 included
                let turb_start = (outer_turb
                    && s.settings.time_scheme == TimeScheme::Bdf2
                    && self.sliding.as_ref().is_some_and(|x| x.is_coupled()))
                .then(|| self.turb.as_ref().and_then(|t| t.duplicate()))
                .flatten();
                if let Some(t) = self.turb.as_mut().filter(|_| outer_turb) {
                    t.model.begin_time_step(dt, s.settings.time_scheme);
                    s.nu_face = Some(t.nu_face());
                } else if let Some(t) = &mut self.turb {
                    // algebraic models (subgrid scale, mixing length; ADR 0026): evaluated explicitly from the
                    // velocity and flux of the old time level, no relaxation
                    t.model.begin_step(dt);
                    t.change = t.model.update(&s.u, &s.phi);
                    s.nu_face = Some(t.nu_face());
                    if let Some(src) = t.model.momentum_source(&s.u) {
                        // stress-transport closure (ADR 0032): the Reynolds stress divergence enters as a body acceleration
                        let b = rcfd_turb::rsm::body_force_from_cells(&self.geom, &src);
                        let mut total = self.base_body.clone();
                        match &mut total {
                            Some(x) => x.add(&b),
                            None => total = Some(b),
                        }
                        s.body_force = total;
                    }
                }
                if let Some(r) = &mut self.rheology {
                    match r.nu_faces(&self.geom, &s.u, None, self.t_init) {
                        Ok(v) => s.nu_face = Some(v),
                        Err(e) => udf_error = Some(e),
                    }
                }
                let tw_heat_cfg = self.particles.as_ref().is_some_and(|p| p.is_two_way())
                    && crate::particles::heat_transfer(&self.case);
                let tw_heat: Option<Vec<f64>> = self
                    .particles
                    .as_ref()
                    .and_then(|p| p.two_way_heat().map(|q| q.to_vec()));
                if let Some(en) = &mut self.energy {
                    // temperature first, on the flux of the previous step; the flow then sees the new buoyancy
                    if let Some(cm) = &mut self.components {
                        // lumped heat exchangers: duty from the flux and temperature of the previous step (ADR 0045)
                        en.solver.source = cm.heat_sources(&self.geom, &s.phi, &en.solver.t);
                    }
                    if let Some(zs) = &self.zone_sources {
                        let base = if self.components.is_some() {
                            en.solver.source.clone()
                        } else {
                            None
                        };
                        zs.apply_temperature(&mut en.solver, base, s.time + dt);
                    }
                    if tw_heat_cfg {
                        // heat given to the carrier by the parcels over this step (ADR 0059 D7), K/s
                        if self.components.is_some() || self.zone_sources.is_some() {
                            if let Some(mut h) = tw_heat {
                                if let Some(b) = &en.solver.source {
                                    for (x, y) in h.iter_mut().zip(b) {
                                        *x += y;
                                    }
                                }
                                en.solver.source = Some(h);
                            }
                        } else {
                            en.solver.source = tw_heat;
                        }
                    }
                    en.advance(&s.phi, dt, s.settings.time_scheme);
                    let bous = en
                        .buoyancy
                        .then(|| boussinesq_force(&self.geom, &en.solver.t, en.beta, en.gravity, en.t_ref));
                    let mut total = self.base_body.clone();
                    if let Some(b) = bous {
                        match &mut total {
                            Some(t) => t.add(&b),
                            None => total = Some(b),
                        }
                    }
                    s.body_force = total;
                }
                if let Some(cat) = &mut self.catalogue {
                    cat.refresh(&self.geom, &mut s.u, &mut s.p, &s.phi);
                }
                // F-1071 (ADR 1259): the frames that a motion turns, at the speed of the end of this step
                let frame_error = self.sources.as_mut().and_then(|x| x.begin_step(s, dt).err());
                let i = match &mut self.dynmesh {
                    None if frame_error.is_some() => {
                        udf_error = frame_error;
                        rcfd_fv::pimple::StepInfo {
                            step: s.history.len() + 1,
                            time: s.time,
                            dt,
                            courant: 0.0,
                            continuity: 0.0,
                            res_u: 0.0,
                            res_p: 0.0,
                            p_iters: 0,
                        }
                    }
                    // F-1048, ADR 1295 D6: with the turbulence state of an SST run in the outer iterations
                    Some(dm) => {
                        match changed.and_then(|()| sliding_turb::lend(s, &mut self.turb, |s| dm.step(s, dt))) {
                            Ok(i) => {
                                self.geom = s.geom.clone();
                                // F-350, ADR 0266 D2: a strongly coupled step at its cap with at_cap = "stop" ends the run
                                if let Some(e) = dm.take_stop() {
                                    udf_error = Some(crate::dynmesh::failure_message(s.history.len(), s.time, &e));
                                }
                                // F-1554, ADR 1662: the worst cell of a mesh whose walls have motions of their own
                                if let Some(w) = dm.worst_cell() {
                                    self.monitors.push("worst_cell_ratio", "", i.time, w.ratio);
                                    self.monitors.push("worst_cell", "", i.time, w.cell as f64);
                                }
                                push_spaces(&mut self.monitors, Some(dm), i.time);
                                i
                            }
                            // F-1336, ADR 1410 D6: the guard's message below, on the mesh of the failed step
                            Err(_) if s.diverged.is_some() => sliding::diverged_step(s, &mut self.geom),
                            Err(e) => {
                                udf_error = Some(crate::dynmesh::failure_message(s.history.len() + 1, s.time + dt, &e));
                                rcfd_fv::pimple::StepInfo {
                                    step: s.history.len() + 1,
                                    time: s.time,
                                    dt,
                                    courant: 0.0,
                                    continuity: 0.0,
                                    res_u: 0.0,
                                    res_p: 0.0,
                                    p_iters: 0,
                                }
                            }
                        }
                    }
                    // F-312, ADR 1163 D4: the overset component (no dynamic mesh with it, D5)
                    None if self.overset.is_some() => {
                        let ov = self.overset.as_mut().expect("checked");
                        match ov.step(s, dt) {
                            Ok((i, rec)) => {
                                self.geom = s.geom.clone();
                                for (name, v) in [
                                    ("overset_holes", rec.n_hole as f64),
                                    (
                                        "overset_fringes",
                                        (rec.n_fringe_background + rec.n_fringe_component) as f64,
                                    ),
                                    ("overset_changed", rec.n_changed as f64),
                                    ("overset_delta", rec.delta),
                                    ("overset_unconverged", rec.unconverged as f64),
                                ] {
                                    self.monitors.push(name, "", i.time, v);
                                }
                                i
                            }
                            Err(e) => {
                                udf_error = Some(format!(
                                    "[mesh.overset] step {} (t = {}): {e}",
                                    s.history.len() + 1,
                                    s.time + dt
                                ));
                                rcfd_fv::pimple::StepInfo {
                                    step: s.history.len() + 1,
                                    time: s.time,
                                    dt,
                                    courant: 0.0,
                                    continuity: 0.0,
                                    res_u: 0.0,
                                    res_p: 0.0,
                                    p_iters: 0,
                                }
                            }
                        }
                    }
                    // F-303, ADR 0637 D3: the sliding rotor-stator interface (no dynamic mesh with it, D5)
                    None if self.sliding.is_some() => {
                        let sl = self.sliding.as_mut().expect("checked");
                        // F-1046, ADR 1273: with the turbulence state of an SST run in the outer iterations
                        match sliding_turb::step(sl, s, &mut self.turb, dt) {
                            Err(_) if s.diverged.is_some() => sliding::diverged_step(s, &mut self.geom),
                            Ok((i, rec)) => {
                                self.geom = s.geom.clone();
                                // F-729, ADR 1035 P1p: the planar slider's offset in place of the angle
                                let first = if rec.planar { "sliding_offset" } else { "sliding_angle" };
                                for (name, v) in [
                                    (first, rec.angle),
                                    ("sliding_interface_flux", rec.interface_flux),
                                    ("sliding_gcl", rec.gcl),
                                    ("sliding_non_orthogonality", rec.non_orthogonality),
                                ] {
                                    self.monitors.push(name, "", i.time, v);
                                }
                                // F-1046, ADR 1273 D8: the k flux balance over the interface
                                if let Some(b) = self.turb.as_ref().and_then(|t| t.model.interface_k_balance()) {
                                    self.monitors.push("sliding_k_flux", "", i.time, b);
                                }
                                // F-711, ADR 0646 P1: the image of a sector rotor
                                if let Some(k) = rec.image {
                                    self.monitors.push("sliding_image", "", i.time, k as f64);
                                }
                                // F-730, ADR 0654 S3: the coupled sector step's remap residual
                                if let Some(r) = rec.flux_residual {
                                    self.monitors.push("sliding_flux_residual", "", i.time, r);
                                }
                                i
                            }
                            Err(e) => {
                                if turb_start.is_some() {
                                    self.turb = turb_start;
                                }
                                udf_error = Some(format!(
                                    "[mesh.sliding] step {} (t = {}): {e}",
                                    s.history.len() + 1,
                                    s.time + dt
                                ));
                                rcfd_fv::pimple::StepInfo {
                                    step: s.history.len() + 1,
                                    time: s.time,
                                    dt,
                                    courant: 0.0,
                                    continuity: 0.0,
                                    res_u: 0.0,
                                    res_p: 0.0,
                                    p_iters: 0,
                                }
                            }
                        }
                    }
                    None if self.sources.is_some()
                        || self.components.is_some()
                        || self.particles.as_ref().is_some_and(|p| p.is_two_way())
                        || outer_turb =>
                    {
                        // momentum sources and lumped pressure components (ADR 0045): one evaluation per outer iteration;
                        // the two-way particle acceleration of the step (ADR 0059) is added to the source force
                        let tw_force: Option<BodyForce> =
                            self.particles.as_ref().and_then(|p| p.two_way_force().cloned());
                        let (geom, sources, components) = (&self.geom, &self.sources, &mut self.components);
                        // F-286 (ADR 0199 D2): the turbulence sweep of this outer iteration and its face viscosity
                        let mut turb_outer = self.turb.as_mut().filter(|_| outer_turb);
                        let mut hook = |u: &VectorField, phi: &[f64]| {
                            let mut up = rcfd_fv::pimple::OuterUpdate::default();
                            if let Some(src) = sources {
                                let (f, sk) = src.evaluate(geom, u);
                                up.source_force = f;
                                up.sink = sk;
                            }
                            if let Some(tf) = &tw_force {
                                match &mut up.source_force {
                                    Some(x) => x.add(tf),
                                    None => up.source_force = Some(tf.clone()),
                                }
                            }
                            if let Some(cm) = components.as_mut() {
                                up.face_jump = cm.face_jump(geom, phi);
                                up.patch_pressures = cm.network_pressures(geom, phi);
                            }
                            if let Some(t) = turb_outer.as_mut() {
                                t.change = t.model.update(u, phi);
                                up.nu_face = Some(t.nu_face());
                            }
                            up
                        };
                        s.step_with(dt, Some(&mut hook))
                    }
                    None if self.timectl.as_ref().is_some_and(|c| c.ctl.settings.error_tol > 0.0) => {
                        let c = self.timectl.as_mut().expect("checked");
                        c.advance(s, self.end_time)
                    }
                    None => s.step(dt),
                };
                if let (Some(c), Some((dtp, target))) = (&mut self.timectl, planned) {
                    c.finish(s, dtp, target);
                }
                // F-1358, ADR 1437 D2: the coupled step has put the solver back; its error says where, the guard says what
                if let (Some(d), Some(e)) = (s.trial_divergence.take(), &mut udf_error) {
                    *e = format!("{e}; {}", d.message(Some(s.geom.mesh.cell_centres())));
                    s.diverged = Some(d);
                }
                if let Some(d) = &s.diverged {
                    // divergence guard (ADR 0067): the run stops with a located message
                    if udf_error.is_none() {
                        udf_error = Some(d.message(Some(self.geom.mesh.cell_centres())));
                    }
                }
                let i = if self.timectl.as_ref().is_some_and(|c| !c.landed.is_empty()) {
                    // a landing snaps the time onto the target
                    rcfd_fv::pimple::StepInfo { time: s.time, ..i }
                } else {
                    i
                };
                if let Some(x) = self.sources.as_mut().filter(|_| udf_error.is_none()) {
                    for (n, angle, speed) in x.accept_step(dt) {
                        self.monitors.push(&format!("frame_angle_{n}"), "rad", i.time, angle);
                        self.monitors.push(&format!("frame_speed_{n}"), "rad/s", i.time, speed);
                    }
                }
                if let Some(cm) = &self.components {
                    for (name, v) in cm.values() {
                        self.monitors.push(&name, "", i.time, v);
                    }
                }
                if let Some(sc) = &mut self.scalars {
                    if let Some((name, src)) = self.particles.as_ref().and_then(|p| p.vapour_source()) {
                        // ADR 0348 D4: the vapour of the parcels over this step
                        sc.set_particle_source(name, src.to_vec());
                    }
                    let sctx = StepCtx {
                        zone: self.zone_sources.as_ref(),
                        temperature: self.energy.as_ref().map(|e| e.solver.t.values.as_slice()),
                        time: s.time,
                    };
                    sc.advance(&s.phi, dt, s.settings.time_scheme, s.nu_face.as_deref(), &sctx);
                    if let Some(why) = sc.take_failure() {
                        udf_error.get_or_insert(why);
                    }
                }
                if let Some(ch) = &self.chem {
                    if let Err(e) = crate::chemistry::apply_split(
                        ch,
                        self.scalars.as_mut(),
                        self.energy.as_mut().map(|e| &mut e.solver),
                        self.turb.as_ref(),
                        dt,
                    ) {
                        udf_error = Some(e);
                    }
                }
                if fixed {
                    if let Some(w) = short_last_step(i.step, i.time, dt, proposed, self.end_time) {
                        self.landing_warnings.push(w);
                    }
                    self.landing_warnings
                        .extend(short_step_before_change(i.step, i.time, before_change, wanted));
                }
                // F-1756, ADR 1812 D1: only solver.outer_tolerance gives the passes of a step something to reach
                let tolerance = s.settings.outer_pressure_tolerance.filter(|_| udf_error.is_none());
                passes = tolerance
                    .zip(s.outer_record.last())
                    .map(|(tolerance, r)| crate::unsettled_steps::Passes {
                        settled: r.met,
                        change: r.ratio,
                        tolerance,
                        asked: true,
                        tolerance_key: "solver.outer_tolerance",
                        most: s.settings.n_outer,
                        most_key: "solver.n_outer",
                    });
                self.monitors.push("courant", "", i.time, i.courant);
                self.monitors.push("dt", "s", i.time, i.dt);
                StepSummary {
                    index: i.step,
                    time: i.time,
                    res_u: i.res_u,
                    res_p: i.res_p,
                    continuity: i.continuity,
                    done: last || i.time >= self.end_time - 1e-12,
                    converged: false,
                }
            }
        };
        self.note_pressure_ends(summary.index);
        if let Some(p) = passes {
            if self.unsettled.add(summary.index, summary.time, p) {
                self.landing_warnings
                    .extend(self.unsettled.notice().map(|n| n.warning()));
            }
        }
        let x = if self.is_steady() {
            summary.index as f64
        } else {
            summary.time
        };
        self.monitors.push("res_u", "", x, summary.res_u);
        self.monitors.push("res_p", "", x, summary.res_p);
        self.monitors.push("continuity", "", x, summary.continuity);
        if let Some(en) = &self.energy {
            self.monitors.push("res_T", "", x, en.res_t);
        }
        if let Some(t) = &self.turb {
            self.monitors.push("res_nut", "", x, t.change);
        }
        if let Engine::VarDensity(v) = &self.engine {
            if v.solver.closure.is_some() {
                self.monitors.push("res_nut", "", x, v.solver.closure_change());
            }
        }
        if let Some(t) = &self.two_way {
            self.monitors.push("res_particles", "", x, t.change());
        }
        if let Some(m) = &self.mixing {
            self.monitors.push("res_mixing", "", x, m.change());
        }
        if let Some(sc) = &self.scalars {
            for (n, v) in sc.residuals() {
                self.monitors.push(&format!("res_{n}"), "", x, v);
            }
        }
        let in_window = self.means.as_mut().is_some_and(|m| m.begin(summary.index));
        self.no_value.clear();
        for (r, v) in self.reports.clone().iter().zip(self.eval_all_reports()) {
            if let Ok(v) = v {
                self.monitors.push(&r.name, &r.unit(), x, v);
                if let (true, Some(m)) = (in_window, &mut self.means) {
                    m.add_report(&r.name, v);
                }
            } else if self.flow_cancels(r) {
                self.no_value.push(r.name.clone());
            }
        }
        // taken only inside the window: before it the collector stays where it is
        if let Some(mut m) = in_window.then(|| self.means.take()).flatten() {
            let vals: Vec<Vec<f64>> = m.fields().iter().map(|n| self.field(n).unwrap_or_default()).collect();
            m.add_fields(&vals);
            self.means = Some(m);
        }
        if let Some(names) = self.stats.as_ref().map(|s| s.names().to_vec()) {
            if matches!(self.engine, Engine::Transient(_)) {
                let vals: Vec<Vec<f64>> = names.iter().filter_map(|n| self.field(n).ok()).collect();
                if let Some(st) = self.stats.as_mut() {
                    st.accumulate(summary.time, &vals);
                }
            }
        }
        self.apply_solution_limits();
        let mut summary = summary;
        if udf_error.is_none() {
            udf_error = self.udf_monitor_step(x, false);
        }
        if udf_error.is_none() && summary.done {
            udf_error = self.udf_monitor_step(x, true);
        }
        let mut ended_by_time = false;
        if let Some(e) = udf_error {
            summary.done = true;
            summary.converged = false;
            self.stop_reason = Some(e.clone());
            self.failure = Some(e);
        } else if let Some(r) = reason_override {
            if summary.converged {
                self.stop_reason = Some(r);
            } else {
                // F-1650, ADR 1731 D1: a solver's own reason that is no steady state is a step that failed
                self.break_down(&mut summary, r, None, None);
            }
        } else if summary.converged {
            self.stop_reason = Some(format!(
                "residual targets met: res_u {:.3e} < {:.3e}, res_p {:.3e} < {:.3e}",
                summary.res_u, self.tol_u, summary.res_p, self.tol_p
            ));
        } else if summary.done {
            ended_by_time = !self.is_steady();
            self.stop_reason = Some(if self.is_steady() {
                format!(
                    "iteration limit {} reached without meeting the residual targets",
                    self.max_iter
                )
            } else {
                format!("end time {} reached", self.end_time)
            });
        } else if summary.index >= self.min_iterations {
            if let Some(reason) = convergence::evaluate(&self.conditions, self.combine, |n| self.unbroken(n)) {
                summary.done = true;
                summary.converged = !reason.starts_with("interrupt");
                self.stop_reason = Some(reason);
            }
        }
        if let Some(mut pr) = self.particles.take() {
            let r = pr.after_step(self);
            self.particles = Some(pr);
            if let Err(e) = r {
                let e = format!("particle tracking: {e}");
                summary.done = true;
                summary.converged = false;
                self.stop_reason = Some(e.clone());
                self.failure = Some(e);
            }
        }
        // ADR 0160 D1, D2: a fixed-step run that the end test stopped within its tolerance of solver.end_time reports
        // solver.end_time: the step's summary, `time()` and the step's monitor abscissae. Applied after every reader above;
        // the solver's own time, and everything computed from it, is unchanged.
        if fixed_end && ended_by_time && self.failure.is_none() {
            if let Some(t) = end_snap(summary.time, self.end_time) {
                self.monitors.retime_last(summary.time, t);
                self.time_snap = Some((self.solver_time().to_bits(), t));
                summary.time = t;
            }
        }
        self.watch_time(&mut summary);
        self.done = summary.done;
        self.converged = summary.converged;
        // F-1593, ADR 1678: how far the points are off the walls they slide along, with [dynamic_mesh.slide]
        let off = self.dynmesh.as_ref().and_then(|d| d.wall_monitor());
        if let Some(off) = off.filter(|_| self.failure.is_none()) {
            let x = match &self.engine {
                Engine::Compressible(_) => summary.index as f64,
                _ => summary.time,
            };
            self.monitors.push("wall_distance", "m", x, off);
        }
        self.watch_growth(&summary);
        self.watch_range(&mut summary);
        self.watch_carried(&mut summary);
        self.watch_finite(&mut summary);
        self.watch_values(&mut summary);
        self.say_time_fallback(summary.index);
        self.watch_pressure_mode(&summary);
        self.watch_squeeze(&summary);
        if summary.done {
            if let Some(w) = self.means.as_ref().and_then(|m| m.empty_warning()) {
                self.landing_warnings.push(w);
            }
        }
        self.last = Some(summary);
        summary
    }

    /// F-1686, ADR 1770: warns once of a squeezed cell of a moving mesh, and adds it to the message of a run that broke down or
    /// whose mesh failed.
    fn watch_squeeze(&mut self, step: &StepSummary) {
        let broke = self.diverged() || !step.res_u.is_finite() || !step.res_p.is_finite();
        let Some(dm) = &mut self.dynmesh else { return };
        self.landing_warnings.extend(dm.look(&self.geom.mesh, step.time));
        let Some(why) = self.failure.as_mut() else { return };
        if broke || why.starts_with(crate::dynmesh::FAILURE) {
            if let Some(note) = dm.squeeze_note(dm.pressed_flat(why)) {
                *why = format!("{why}; {note}");
                self.stop_reason = Some(why.clone());
            }
        }
    }

    /// F-1748, ADR 1804: ends a run in time that cannot reach its end any more.
    fn watch_time(&mut self, step: &mut StepSummary) {
        if step.done || self.is_steady() {
            return;
        }
        let Some(why) = self.pace.step(step.time, self.end_time) else {
            return;
        };
        let volumes = self.geom.mesh.cell_volumes();
        let least = (0..volumes.len()).min_by(|a, b| volumes[*a].total_cmp(&volumes[*b]));
        let cell = least.map(|c| {
            let [x, y, z] = self.geom.mesh.cell_centres()[c];
            format!(
                "; the smallest cell of the mesh is cell {c} at ({x:.4e}, {y:.4e}, {z:.4e}) m with {:.3e} m^3",
                volumes[c]
            )
        });
        let why = format!("step {}: {why}{}", step.index, cell.unwrap_or_default());
        step.done = true;
        self.stop_reason = Some(why.clone());
        self.failure = Some(why);
    }

    /// F-1315, ADR 1387: looks at the residuals of a steady iteration and hands out one warning when they have grown; with
    /// `solver.steady_divergence_guard = "residual_growth"` the growth is recorded as a trip of the guard as well.
    fn watch_growth(&mut self, step: &StepSummary) {
        if !self.is_steady() {
            return;
        }
        if self.last.is_none() {
            // the first iteration, also after a restart or a warm start
            self.growth = Default::default();
            self.standing = Default::default();
        }
        self.standing.push(step.res_u, step.res_p);
        if !self.growth.observe(step.index, step.res_u, step.res_p) {
            return;
        }
        let advice = crate::residual_growth::advice(
            &get_s(&self.case, "solver.algorithm"),
            &get_s(&self.case, "solver.velocity_correction"),
            || rcfd_mesh::quality::check_mesh(&self.geom.mesh).max_non_orthogonality,
        );
        self.growth.advise(advice);
        let Some(g) = self.growth.found() else { return };
        if get_s(&self.case, "solver.steady_divergence_guard") == "residual_growth" && self.steady_diverged.is_none() {
            self.steady_diverged = Some(rcfd_fv::simple::SteadyDivergence {
                iteration: step.index,
                kind: "residual_growth",
                quantity: g.quantity,
                cell: None,
                value: g.largest.0,
                limit: crate::residual_growth::FACTOR * g.level,
                last_good: g.lowest.1,
                last_good_continuity: f64::NAN,
            });
            return;
        }
        let mut w = g.to_json(false);
        w["kind"] = json!("residual_growth");
        self.landing_warnings.push(w);
    }

    /// F-1340, ADR 1415: looks at the turbulence quantities after an iteration or step and hands out one warning when one of them
    /// has left its range. `turbulence.stop_on_runaway` ends the run here, unless it is false (F-1349, ADR 1425, ADR 1534);
    /// a step that already ends with a message of its own keeps it.
    fn watch_range(&mut self, step: &mut StepSummary) {
        let mut range = std::mem::take(&mut self.range);
        let left = if let Some(t) = &self.turb {
            range.observe(&self.geom, self.velocity(), &t.model.scalars(), step.index)
        } else if let Engine::VarDensity(v) = &self.engine {
            v.sst().is_some_and(|m| {
                let fields = [("k", &m.k.field), ("omega", &m.omega.field)];
                range.observe(&self.geom, &v.solver.u, &fields, step.index)
            })
        } else {
            false
        };
        if left {
            range.advise(&self.case);
            let own = self.failure.is_some() || self.diverged() || !step.res_u.is_finite() || !step.res_p.is_finite();
            if let (Some(r), true) = (range.found(), !own && get_b(&self.case, "turbulence.stop_on_runaway")) {
                (step.done, step.converged) = (true, false);
                (self.done, self.converged, self.range_stop) = (true, false, true);
                self.stop_reason = Some(r.message());
                self.failure = Some(r.message());
            } else if let Some(r) = range.found() {
                let mut w = r.to_json();
                w["kind"] = json!("turbulence_range");
                self.landing_warnings.push(w);
            }
        }
        self.range = range;
    }

    /// The warning of `turbulence.time_fallback` of this run, with its `step` (F-1490, ADR 1619).
    pub fn time_fallback_notice(&self) -> Option<&serde_json::Value> {
        self.fallback_said.as_ref()
    }

    /// F-1490, ADR 1619: one warning at the first step in which cells took the Euler step of `turbulence.time_fallback`.
    fn say_time_fallback(&mut self, step: usize) {
        let cells = self.turb.as_ref().and_then(|t| t.model.time_fallbacks());
        let Some([k, omega]) = cells.filter(|c| self.fallback_said.is_none() && *c != [0, 0]) else {
            return;
        };
        let n = self.geom.n_cells();
        let w = json!({
            "message": format!(
                "turbulence.time_fallback: at step {step}, {k} of {n} cells took the implicit Euler step for k and {omega} for omega, because \
                 their old values sum below zero under bdf2; such a cell is of first order in time in that step (ADR 1619). This is said \
                 once; later steps can have more such cells, and a smaller solver.dt fewer"
            ),
            "kind": "time_fallback", "step": step, "cells": n, "k": k, "omega": omega,
        });
        self.landing_warnings.push(w.clone());
        self.fallback_said = Some(w);
    }

    /// What makes the values of this run in time not right in time: steps that `fluid.convective_diagonal = "kept"` held back
    /// (F-1623, ADR 1704 D7) or that `fluid.inner_tolerance` ended too early (F-1644, ADR 1725 D4), or pressure solves that
    /// `solver.pressure_abs_tol` did (F-1646, ADR 1727 D4), or steps that used up their passes (F-1756, ADR 1812 D2). And that
    /// this floor kept a steady run from converging, once it has ended (F-1647, ADR 1728 D5).
    pub fn time_notices(&self) -> Vec<crate::held_back::TimeNotice> {
        let held = self.lagging.as_ref().map(|l| l.notice());
        let unsolved = self.is_steady() && self.is_done() && !self.is_converged();
        let steady = unsolved.then(|| self.steady_floor.notice(self.iteration())).flatten();
        let others = [
            held,
            self.loose.notice(),
            self.pressure_floor.notice(),
            self.unsettled.notice(),
            steady,
        ];
        others.into_iter().flatten().collect()
    }

    /// How many steps of this run in time used up their passes, also where no notice says so (F-1756, ADR 1812 D5).
    pub fn unsettled_steps(&self) -> Option<Value> {
        self.unsettled.count()
    }

    /// ADR 1728 D1: `solver.flow_abs_tol` of the flow before this step or iteration as the floors of its linear solves.
    fn scale_floors(&mut self) {
        let Some((part, own)) = self.flow_tol else {
            return;
        };
        let (geom, phi, u, pressure, momentum) = match &mut self.engine {
            Engine::Steady(s) => {
                let c = &mut s.settings;
                (&s.geom, &s.phi, &s.u, &mut c.pressure_solver, &mut c.momentum_solver)
            }
            Engine::Transient(s) => {
                let c = &mut s.settings;
                (&s.geom, &s.phi, &s.u, &mut c.pressure_solver, &mut c.momentum_solver)
            }
            Engine::VarDensity(v) => {
                let s = &mut v.solver;
                let c = &mut s.settings;
                (&s.geom, &s.phi, &s.u, &mut c.pressure_solver, &mut c.momentum_solver)
            }
            Engine::Vof(v) => {
                let s = &mut v.solver;
                let c = &mut s.settings;
                (&s.geom, &s.phi, &s.u, &mut c.pressure_solver, &mut c.momentum_solver)
            }
            Engine::Coupled(_) | Engine::Compressible(_) => return,
        };
        let floors = crate::flow_tol_opt::floors(geom, phi, &u.values, part);
        (pressure.tol_abs, momentum.tol_abs) = (floors.0.min(own), floors.1);
    }

    /// ADR 1727 D2 and ADR 1728 D5: judge how the pressure solves of time step or iteration `step` ended.
    fn note_pressure_ends(&mut self, step: usize) {
        let steady = match &self.engine {
            Engine::Steady(s) => s.pressure_end.map(|e| (s.settings.pressure_solver.tol_abs, e)),
            Engine::VarDensity(v) if v.solver.settings.transient.is_none() => {
                let s = &v.solver;
                s.pressure_ends.last().map(|e| (s.settings.pressure_solver.tol_abs, *e))
            }
            _ => None,
        };
        if let Some((tolerance, end)) = steady {
            self.steady_floor.add(tolerance, &end);
            return;
        }
        let (ends, pressure, momentum, geom, phi, u) = match &self.engine {
            Engine::Transient(s) => {
                let c = &s.settings;
                (
                    &s.pressure_ends,
                    &c.pressure_solver,
                    &c.momentum_solver,
                    &s.geom,
                    &s.phi,
                    &s.u,
                )
            }
            Engine::VarDensity(v) => {
                let s = &v.solver;
                let c = &s.settings;
                (
                    &s.pressure_ends,
                    &c.pressure_solver,
                    &c.momentum_solver,
                    &s.geom,
                    &s.phi,
                    &s.u,
                )
            }
            Engine::Vof(v) => {
                let s = &v.solver;
                let c = &s.settings;
                (
                    &s.pressure_ends,
                    &c.pressure_solver,
                    &c.momentum_solver,
                    &s.geom,
                    &s.phi,
                    &s.u,
                )
            }
            _ => return,
        };
        if ends.is_empty() {
            return;
        }
        let flow = crate::pressure_floor::flow_norms(geom, phi, &u.values);
        if self
            .pressure_floor
            .add(step, (pressure.tol_abs, momentum.tol_abs), ends, flow)
        {
            self.landing_warnings
                .extend(self.pressure_floor.notice().map(|n| n.warning()));
        }
    }

    /// The first turbulence quantity that left its range in this run (F-1340, ADR 1415).
    pub fn turbulence_runaway(&self) -> Option<&crate::turbulence_range::Runaway> {
        self.range.found()
    }

    /// The runaway with which `turbulence.stop_on_runaway` ended this run (F-1349, ADR 1425).
    pub fn turbulence_stop(&self) -> Option<&crate::turbulence_range::Runaway> {
        self.range.found().filter(|_| self.range_stop && self.broken.is_none())
    }

    /// A steady `simplec` run without `solver.simplec_boundary_compensation` whose boundary sets the pressure on a face that is not
    /// empty (ADR 0102), or, with `periodic`, has a periodic face.
    pub fn uncompensated_simplec(&self, periodic: bool) -> bool {
        let Engine::Steady(s) = &self.engine else { return false };
        if s.settings.coupling != Coupling::Simplec || s.simplec_boundary_compensation {
            return false;
        }
        let pbc = rcfd_fv::pressure::pressure_bc(&self.geom, &s.u, &s.p);
        (0..pbc.coeffs.len()).any(|i| {
            let sets = if pbc.coupled[i].is_some() {
                periodic
            } else {
                pbc.coeffs[i].c != 0.0
            };
            !self.geom.empty[self.geom.n_internal + i] && !pbc.fixed_u[i] && sets
        })
    }

    /// F-1346, ADR 1421: looks at the pressure of a steady `simple` or `simplec` iteration with the gradient correction, or with a
    /// boundary that sets the pressure of `simplec` (F-1443, ADR 1580), and hands out one warning when its swing grows. Reads only.
    fn watch_pressure_mode(&mut self, step: &StepSummary) {
        let Engine::Steady(s) = &self.engine else { return };
        // with the opt-in stop of ADR 1387 the reason of the end says it
        if get_s(&self.case, "solver.steady_divergence_guard") == "residual_growth" {
            return;
        }
        if self.last.is_none() {
            // the first iteration, also after a restart or a warm start
            self.mode = Default::default();
            self.mode.open = self.uncompensated_simplec(false);
            self.mode.face_flux = s.reconstructed_correction;
        }
        if s.reconstructed_correction && !self.mode.open {
            return;
        }
        if self.mode.observe(step.index, &s.p.values, &self.geom) {
            self.landing_warnings.extend(self.mode.found().map(|n| n.to_json()));
        }
    }

    /// The period-two pressure mode, if it was noticed in this steady run (F-1346, ADR 1421).
    pub fn pressure_mode(&self) -> Option<&crate::pressure_mode::Notice> {
        self.mode.found()
    }

    /// The growth of the residuals a steady run is in (F-1315, ADR 1387); `None` for a converged run and for every other one.
    pub fn residual_growth(&self) -> Option<&crate::residual_growth::Growth> {
        self.growth.found().filter(|_| !self.converged)
    }

    /// The outlet with one pressure behind a rotor that may keep this steady run from settling (F-1350, ADR 1426), at its present
    /// state; `None` for a run that has a diagnosis of its own.
    pub fn rotor_outlet(&self) -> Option<crate::rotor_outlet::Finding> {
        if self.converged || self.diverged() || self.failure.is_some() {
            return None;
        }
        if self.residual_growth().is_some() || self.turbulence_runaway().is_some() {
            return None;
        }
        crate::rotor_outlet::find(&self.case, &self.geom.mesh, self.flux(), self.standing.level()?)
    }

    /// Refresh the thermocapillary stress of every `marangoni` patch from the current temperature field (the
    /// tangential part of the boundary-cell least-squares gradient times d sigma/d T over the viscosity).
    fn update_marangoni(&mut self) {
        if self.marangoni.is_empty() {
            return;
        }
        let Some(en) = &self.energy else { return };
        let t = &en.solver.t;
        let grad = rcfd_fv::gradient::least_squares(&self.geom, &t.values, &t.boundary_values(&self.geom));
        let mu = get_f(&self.case, "physics.rho") * get_f(&self.case, "physics.nu");
        let u = match &mut self.engine {
            Engine::Steady(s) => &mut s.u,
            Engine::Transient(s) => &mut s.u,
            _ => return,
        };
        for (patch, coeff) in &self.marangoni {
            let stress = wall_motion::marangoni_stress(&self.geom, patch, &grad, *coeff, mu);
            let _ = u.set_bc(&self.geom, patch, wall_motion::marangoni_bc(stress));
        }
    }

    /// Clip temperature and transported scalars to the configured bands (off by default). Clipping after the solve is
    /// a robustness measure that breaks conservation locally; the count is reported in the status.
    fn apply_solution_limits(&mut self) {
        let (on_t, lo_t, hi_t) = self.limit_t;
        if on_t {
            if let Some(en) = &mut self.energy {
                for v in en.solver.t.values.iter_mut() {
                    if *v < lo_t || *v > hi_t {
                        *v = v.clamp(lo_t, hi_t);
                        self.clipped += 1;
                    }
                }
            }
        }
        let (on_s, lo_s, hi_s) = self.limit_s;
        if on_s {
            if let Some(sc) = &mut self.scalars {
                self.clipped += sc.clip(lo_s, hi_s);
            }
        }
    }

    /// Cells clipped by the solution limits so far.
    pub fn clipped_cells(&self) -> usize {
        self.clipped
    }

    /// Step until done or `max_steps` have been taken; returns steps taken.
    pub fn run(&mut self, max_steps: usize) -> usize {
        let mut n = 0;
        while !self.done && n < max_steps {
            self.step();
            n += 1;
        }
        n
    }

    /// Cell values of a named field.
    pub fn field(&self, name: &str) -> Result<Vec<f64>> {
        if let Some(v) = self.wall_heat_cells(name) {
            return v;
        }
        let u = &self.velocity().values;
        if let Engine::Compressible(c) = &self.engine {
            if let Some(v) = c.field(name) {
                return Ok(v);
            }
        }
        if let Engine::Vof(v) = &self.engine {
            if let Some(f) = v.field(name) {
                return Ok(f);
            }
        }
        if let Engine::VarDensity(v) = &self.engine {
            if name == "T" {
                return Ok(v.solver.t.values.clone());
            }
            if let Some(f) = v.field(name) {
                return Ok(f);
            }
        }
        if let Some(t) = &self.turb {
            match name {
                "k" | "epsilon" | "omega" | "nuTilda" if t.scalar(name).is_some() => {
                    return Ok(t.scalar(name).map(|f| f.values.clone()).unwrap_or_default())
                }
                "nut" => return Ok(t.model.nut().to_vec()),
                // Reynolds stress model (ADR 0032): the stress components and k = tr(R)/2
                "Rxx" | "Ryy" | "Rzz" | "Rxy" | "Rxz" | "Ryz" if t.scalar(name).is_some() => {
                    return Ok(t.scalar(name).map(|f| f.values.clone()).unwrap_or_default())
                }
                "k" if t.model.key() == "rsm" => {
                    let g = |n: &str| t.scalar(n).map(|f| f.values.clone()).unwrap_or_default();
                    let (a, b, c) = (g("Rxx"), g("Ryy"), g("Rzz"));
                    return Ok((0..a.len()).map(|i| 0.5 * (a[i] + b[i] + c[i])).collect());
                }
                "wall_distance" => return Ok(t.model.wall_distance().to_vec()),
                "y_plus" => return Ok(t.y_plus_cells()),
                _ => {}
            }
        } else if matches!(name, "k" | "epsilon" | "omega" | "nuTilda" | "nut" | "y_plus") {
            return Err(Error::InvalidValue {
                path: name.into(),
                reason: format!(
                    "field '{name}' needs a turbulence model (turbulence.model = \"k_epsilon\", \"k_omega_sst\", \"k_omega_wilcox\", \"spalart_allmaras\", \"smagorinsky\", \"wale\", \"mixing_length\" or \"plugin\")"
                ),
            });
        }
        if let Some(v) = self.stats.as_ref().and_then(|s| s.get(name)) {
            return Ok(v);
        }
        if let Some(v) = self.means.as_ref().and_then(|m| m.get(name)) {
            return Ok(v);
        }
        if let Some(v) = self.scalars.as_ref().and_then(|s| s.field(name)) {
            return Ok(v);
        }
        if let Some(v) = self.sources.as_ref().and_then(|s| s.lorentz_field(name)) {
            return Ok(v);
        }
        Ok(match name {
            "ux" => u.iter().map(|v| v[0]).collect(),
            "uy" => u.iter().map(|v| v[1]).collect(),
            "uz" => u.iter().map(|v| v[2]).collect(),
            "speed" => u.iter().map(|v| vec3::norm(*v)).collect(),
            "p" => self.pressure().values.clone(),
            "electric_potential" | "joule_heat" | "electric_conductivity" if self.electric.is_none() => {
                return Err(Error::InvalidValue {
                    path: name.into(),
                    reason: "needs electric.enabled = true".into(),
                })
            }
            "liquid_fraction" => match (&self.phase, &self.energy) {
                (Some(ph), Some(en)) => ph.liquid_fraction(&en.solver.t.values),
                _ => {
                    return Err(Error::InvalidValue {
                        path: name.into(),
                        reason: "needs phase_change.enabled = true".into(),
                    })
                }
            },
            "electric_potential" => self.electric.as_ref().map_or(vec![], |e| e.potential().to_vec()),
            "joule_heat" => self.electric.as_ref().map_or(vec![], |e| e.heat().to_vec()),
            "electric_conductivity" => match (&self.electric, &self.energy) {
                (Some(e), Some(en)) => e.conductivity_cells(&en.solver.t.values),
                _ => vec![],
            },
            "T" => match &self.energy {
                Some(en) => en.solver.t.values.clone(),
                None => {
                    return Err(Error::InvalidValue {
                        path: "T".into(),
                        reason: "the energy equation is not enabled (energy.enabled)".into(),
                    })
                }
            },
            "G" => match self.radiation.as_ref().and_then(|r| r.incident()) {
                Some(g) => g.to_vec(),
                None => {
                    return Err(Error::InvalidValue {
                        path: "G".into(),
                        reason: "the incident radiation needs radiation.model = \"p1\"".into(),
                    })
                }
            },
            "vorticity_z" => {
                let g = &self.geom;
                let ub = self.velocity().boundary_values(g);
                let comp = |k: usize| {
                    let cells: Vec<f64> = u.iter().map(|v| v[k]).collect();
                    let bv: Vec<f64> = ub.iter().map(|v| v[k]).collect();
                    green_gauss(g, &cells, &bv, 0)
                };
                let (gx, gy) = (comp(0), comp(1));
                (0..u.len()).map(|c| gy[c][0] - gx[c][1]).collect()
            }
            other => {
                return Err(Error::InvalidValue {
                    path: other.into(),
                    reason: format!("field '{other}' is not available in this simulation"),
                })
            }
        })
    }

    /// Boundary-face values (indexed `f - n_internal`) of a named field.
    pub fn boundary_field(&self, name: &str) -> Result<Vec<f64>> {
        let g = &self.geom;
        if let Some(v) = self.wall_heat_boundary(name) {
            return v;
        }
        if let Some(t) = &self.turb {
            match name {
                "y_plus" => return Ok(t.y_plus_boundary()),
                "k" | "epsilon" | "omega" | "nuTilda" => {
                    if let Some(f) = t.scalar(name) {
                        return Ok(f.boundary_values(g));
                    }
                }
                _ => {}
            }
        }
        if let Engine::VarDensity(v) = &self.engine {
            if name == "T" {
                return Ok(v.solver.t.boundary_values(g));
            }
            if let Some(m) = v.sst() {
                match name {
                    "k" => return Ok(m.k.field.boundary_values(g)),
                    "omega" => return Ok(m.omega.field.boundary_values(g)),
                    _ => {}
                }
            }
            if let (Some(y), "y_plus") = (v.y_plus_boundary(), name) {
                return Ok(y);
            }
        }
        if matches!(
            self.engine,
            Engine::Compressible(_) | Engine::VarDensity(_) | Engine::Vof(_)
        ) {
            // first-order face values: the adjacent cell state
            let cells = self.field(name)?;
            let own = g.mesh.owner();
            return Ok((g.n_internal..g.mesh.n_faces()).map(|f| cells[own[f]]).collect());
        }
        let ub = self.velocity().boundary_values(g);
        Ok(match name {
            "ux" => ub.iter().map(|v| v[0]).collect(),
            "uy" => ub.iter().map(|v| v[1]).collect(),
            "uz" => ub.iter().map(|v| v[2]).collect(),
            "speed" => ub.iter().map(|v| vec3::norm(*v)).collect(),
            "p" => self.pressure_face_values(),
            "T" if self.energy.is_some() => self.energy.as_ref().map_or(vec![], |e| e.solver.t.boundary_values(g)),
            "electric_potential" if self.electric.is_some() => {
                self.electric.as_ref().map_or(vec![], |e| e.boundary_potential(g))
            }
            "electric_current_density" if self.electric.is_some() => {
                self.electric.as_ref().map_or(vec![], |e| e.boundary_current_density(g))
            }
            other => {
                return Err(Error::InvalidValue {
                    path: other.into(),
                    reason: format!("field '{other}' has no boundary values here"),
                })
            }
        })
    }

    /// Kinematic pressure on boundary faces (with the velocity-boundary logic applied).
    pub fn pressure_face_values(&self) -> Vec<f64> {
        let mut pbc = pressure_bc(&self.geom, self.velocity(), self.pressure());
        if let Some(sources) = self.sources.as_ref().filter(|_| crate::porous_inlet::on(&self.case)) {
            crate::porous_inlet::add_slopes(&self.geom, sources, self.velocity(), &mut pbc);
        }
        boundary_values(&self.geom, &pbc.coeffs, &self.pressure().values)
    }

    /// The face pressure of the force, moment and force-coefficient reports (F-440, ADR 0342 D2):
    /// [`pressure_face_values`](Self::pressure_face_values), except with `[dynamic_mesh.force_reports] wall_pressure =
    /// "prescribed_gradient"`, where every boundary face with a finite entry of the kept fixed-flux gradient `g`
    /// ([`dynamic_wall_gradients`](Self::dynamic_wall_gradients), the following and resting walls) takes the face pressure
    /// of `rcfd_fv::sixdof::patch_force_moment_wall_gradient`, `p_c + G . d + (g - G . n)(d . n)` with the same operations
    /// (ADR 0252). Before the first step (no vector) the stored values are kept.
    pub fn report_pressure_face_values(&self) -> Vec<f64> {
        let mut pf = self.pressure_face_values();
        let Some(dm) = self.dynmesh.as_ref().filter(|d| d.report_wall_gradient()) else {
            return pf;
        };
        let g = &self.geom;
        let w = dm.wall_gradients();
        if w.len() != g.mesh.n_boundary_faces() {
            return pf;
        }
        let p = self.pressure();
        let grad_p = rcfd_fv::gradient::least_squares(g, &p.values, &p.boundary_values(g));
        let mesh = &g.mesh;
        let n_int = g.n_internal;
        for (i, gw) in w.iter().enumerate() {
            let f = n_int + i;
            if !gw.is_finite() || g.empty[f] {
                continue;
            }
            let c = mesh.owner()[f];
            let s = mesh.face_area_vectors()[f];
            let area = vec3::norm(s);
            let n = vec3::scale(s, 1.0 / area.max(1e-300));
            let d = vec3::sub(mesh.face_centres()[f], mesh.cell_centres()[c]);
            let mut v = p.values[c] + vec3::dot(grad_p[c], d);
            v += (gw - vec3::dot(grad_p[c], n)) * vec3::dot(d, n);
            pf[i] = v;
        }
        pf
    }

    /// Minimum, maximum, mean (volume-weighted) and RMS of a field.
    pub fn field_stats(&self, name: &str) -> Result<Value> {
        let f = self.field(name)?;
        let mean = ig::volume_average(&self.geom, &f);
        let rms = (ig::volume_average(&self.geom, &f.iter().map(|x| x * x).collect::<Vec<_>>())).sqrt();
        Ok(json!({
            "field": name,
            "min": f.iter().cloned().fold(f64::INFINITY, f64::min),
            "max": f.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            "mean": mean,
            "rms": rms,
            "cells": f.len(),
        }))
    }

    /// Net radiative heat flow (W) out of the domain through a patch (`radiation.model` of `p1` or `rosseland`); the
    /// conductive part is the `heat_flow` report.
    pub fn radiative_heat_flow(&self, patch: &str) -> Result<f64> {
        let (Some(r), Some(en)) = (&self.radiation, &self.energy) else {
            return Err(Error::Other("no radiation model is active (radiation.model)".into()));
        };
        if self.geom.mesh.patch(patch).is_none() {
            return Err(Error::PathNotFound(format!("patch '{patch}'")));
        }
        Ok(r.wall_flow_out(patch, &en.solver))
    }

    /// Net radiative absorption `integral a (G - 4 sigma n^2 T^4) dV` (W) of the P1 model.
    pub fn radiative_absorption(&self) -> Result<f64> {
        match (&self.radiation, &self.energy) {
            (Some(r), Some(en)) => r
                .absorbed_power(&en.solver.t.values)
                .ok_or_else(|| Error::Other("the absorbed power needs radiation.model = \"p1\"".into())),
            _ => Err(Error::Other("no radiation model is active (radiation.model)".into())),
        }
    }

    /// `component = "total_second_order"` of a `force` or `force_coefficient` report (F-1145, ADR 1044): the whole force of
    /// `rcfd_post::integrals::wall_force_and_moment_second_order` (ADR 1024) with the cell pressure, `physics.nu` and
    /// `physics.rho`. Refused for moment and other reports, with a turbulence model, a viscosity that is not constant and a
    /// dynamic mesh (the integral takes one molecular viscosity on a fixed mesh).
    fn eval_second_order_force(&self, r: &ReportDef) -> Result<f64> {
        if !matches!(r.kind, ReportKind::Force | ReportKind::ForceCoefficient) {
            return Err(Error::Other(format!(
                "report '{}': component = \"total_second_order\" is for force and force_coefficient reports only (ADR 1044)",
                r.name
            )));
        }
        let deforming = matches!(self.sliding, Some(sliding::SlidingRun::Deforming(_)));
        if self.turb.is_some() || self.dynmesh.is_some() || deforming || self.momentum_face_viscosity().is_some() {
            return Err(Error::Other(format!(
                "report '{}': component = \"total_second_order\" needs laminar flow with constant viscosity on a static mesh (ADR 1044)",
                r.name
            )));
        }
        let (f, _) = ig::wall_force_and_moment_second_order(
            &self.geom,
            &r.patch,
            self.velocity(),
            &self.pressure().values,
            self.nu,
            self.rho,
            r.origin,
        )?;
        // F-1271, ADR 1313
        let f = match self.wall_stress {
            WallStress::OwnerCell => f,
            WallStress::WallVelocity => {
                ig::wall_force_and_moment_second_order_wall_velocity(
                    &self.geom,
                    &r.patch,
                    self.velocity(),
                    &self.pressure().values,
                    self.nu,
                    self.rho,
                    r.origin,
                )?
                .0
            }
        };
        // F-1447, ADR 1583
        let f = if self.wall_cell_offset {
            ig::wall_force_and_moment_second_order_offset(
                &self.geom,
                &r.patch,
                self.velocity(),
                &self.pressure().values,
                self.nu,
                self.rho,
                r.origin,
                self.wall_stress == WallStress::WallVelocity,
            )?
            .0
        } else {
            f
        };
        Ok(match r.kind {
            ReportKind::ForceCoefficient => ig::force_coefficient(f.total(), r.direction, self.rho, r.u_ref, r.a_ref),
            _ => vec3::dot(f.total(), vec3::unit(r.direction)),
        })
    }

    /// The coefficients of an opening (F-1499, ADR 1624 D3).
    fn eval_opening(&self, r: &ReportDef) -> Result<f64> {
        let g = &self.geom;
        let out = match &self.engine {
            Engine::Compressible(_) => ig::mass_flux(g, &r.patch, self.flux(), 1.0)?,
            Engine::VarDensity(v) => v.solver.mass_flow(&r.patch)?,
            _ => ig::mass_flux(g, &r.patch, self.flux(), self.rho)?,
        };
        r.opening
            .coefficient(&r.patch, out, r.kind == ReportKind::FlowCoefficient)
    }

    /// Density of every cell in a run with one phase (F-1499, ADR 1624 D3).
    fn cell_density(&self) -> Result<Vec<f64>> {
        match &self.engine {
            Engine::Compressible(_) | Engine::VarDensity(_) => self.field("rho"),
            _ => Ok(vec![self.rho; self.geom.n_cells()]),
        }
    }

    /// Evaluate one report definition on the current solution.
    pub fn eval_report(&self, r: &ReportDef) -> Result<f64> {
        let g = &self.geom;
        if r.part.has_region() && r.kind.is_over_faces() {
            return self.eval_on_part_of_patch(r);
        }
        if matches!(self.engine, Engine::Compressible(_)) {
            match r.kind {
                ReportKind::Force | ReportKind::Moment | ReportKind::ForceCoefficient | ReportKind::HeatFlow => {
                    return Err(Error::Other(
                        "force, moment and heat-flow reports are not available with the compressible solver".into(),
                    ))
                }
                ReportKind::MassFlow => return ig::mass_flux(g, &r.patch, self.flux(), 1.0),
                _ => {}
            }
        }
        if matches!(self.engine, Engine::Vof(_)) {
            if let ReportKind::Force
            | ReportKind::Moment
            | ReportKind::ForceCoefficient
            | ReportKind::YPlus
            | ReportKind::HeatFlow
            | ReportKind::MassFlow
            | ReportKind::MassWeightedAverage
            | ReportKind::VectorFlux = r.kind
            {
                return Err(Error::Other(
                    "force, moment, y_plus, heat_flow, mass_flow, mass_weighted_average and vector_flux reports are not available with multiphase.enabled (they assume one density)".into(),
                ));
            }
        }
        if let Engine::VarDensity(v) = &self.engine {
            match r.kind {
                ReportKind::Force | ReportKind::Moment | ReportKind::ForceCoefficient => {
                    return Err(Error::Other(
                        "force and moment reports are not available with the variable-density solver".into(),
                    ))
                }
                ReportKind::MassFlow => return v.solver.mass_flow(&r.patch),
                ReportKind::HeatFlow => return v.solver.heat_flow_out(&r.patch),
                ReportKind::VectorFlux => {
                    return Err(Error::Other(
                        "vector_flux is not available with the variable-density solver".into(),
                    ))
                }
                _ => {}
            }
        }
        // F-1145, ADR 1044: the second-order wall force of ADR 1024, opt-in; no case without the value enters here
        if r.component == "total_second_order" {
            return self.eval_second_order_force(r);
        }
        // ADR 0164: the `*_effective` components take the viscous stress with the momentum equation's face viscosity.
        // ADR 0166 D1 and ADR 0170 D1: so do the default `total` and `viscous` of force, force-coefficient and moment
        // reports when a turbulence model is active; `*_molecular` and `pressure` keep `physics.nu`, the computation
        // these had before (a moment report gives the whole moment whatever its component, ADR 0170 D2)
        let effective = match r.component.as_str() {
            "total_effective" | "viscous_effective" => true,
            "total" | "viscous" => self.turb.is_some(),
            _ => false,
        };
        // F-440, ADR 0342 D2: `pressure_face_values` itself without `[dynamic_mesh.force_reports]`
        let wall = |origin: Vec3| {
            // F-1447, ADR 1583: the normal derivative corrected for the offset of the wall cells
            if self.wall_cell_offset {
                return ig::wall_force_and_moment_offset(
                    g,
                    &r.patch,
                    self.velocity(),
                    &self.report_pressure_face_values(),
                    self.nu,
                    effective.then(|| self.momentum_face_viscosity()).flatten().as_deref(),
                    self.rho,
                    origin,
                    self.wall_stress == WallStress::WallVelocity,
                );
            }
            // F-1271, ADR 1313: the gradient along the wall from the wall's own velocity
            if self.wall_stress == WallStress::WallVelocity {
                return ig::wall_force_and_moment_wall_velocity(
                    g,
                    &r.patch,
                    self.velocity(),
                    &self.report_pressure_face_values(),
                    self.nu,
                    effective.then(|| self.momentum_face_viscosity()).flatten().as_deref(),
                    self.rho,
                    origin,
                );
            }
            if effective {
                if let Some(nu_face) = self.momentum_face_viscosity() {
                    return ig::wall_force_and_moment_face_viscosity(
                        g,
                        &r.patch,
                        self.velocity(),
                        &self.report_pressure_face_values(),
                        &nu_face,
                        self.rho,
                        origin,
                    );
                }
            }
            ig::wall_force_and_moment(
                g,
                &r.patch,
                self.velocity(),
                &self.report_pressure_face_values(),
                self.nu,
                self.rho,
                origin,
            )
        };
        let pick = |f: ig::PatchForce| match r.component.as_str() {
            "pressure" => f.pressure,
            "viscous" | "viscous_effective" | "viscous_molecular" => f.viscous,
            _ => f.total(),
        };
        Ok(match r.kind {
            ReportKind::Force => vec3::dot(pick(wall(r.origin)?.0), vec3::unit(r.direction)),
            ReportKind::ForceCoefficient => {
                ig::force_coefficient(pick(wall(r.origin)?.0), r.direction, self.rho, r.u_ref, r.a_ref)
            }
            ReportKind::Moment => vec3::dot(wall(r.origin)?.1, vec3::unit(r.direction)),
            // F-1605, ADR 1690: over a part of the volume
            ReportKind::VolumeAverage if r.part.has_region() => r.part.cells(&g.mesh)?.mean(&self.field(&r.field)?),
            ReportKind::MassAverage => r
                .part
                .cells(&g.mesh)?
                .mass_mean(&self.cell_density()?, &self.field(&r.field)?),
            ReportKind::AngularMomentum => {
                r.part
                    .angular_momentum(&g.mesh, &self.cell_density()?, &self.velocity().values)?
            }
            ReportKind::VolumeAverage => ig::volume_average(g, &self.field(&r.field)?),
            ReportKind::VolumeIntegral => ig::volume_integral(g, &self.field(&r.field)?),
            ReportKind::AreaAverage => ig::patch_average(g, &r.patch, &self.boundary_field(&r.field)?)?,
            ReportKind::AreaIntegral => ig::patch_integral(g, &r.patch, &self.boundary_field(&r.field)?)?,
            ReportKind::MassFlow => ig::mass_flux(g, &r.patch, self.flux(), self.rho)?,
            ReportKind::HeatFlow => {
                let en = self.energy.as_ref().ok_or_else(|| {
                    Error::Other("heat_flow needs the energy equation (set energy.enabled = true)".into())
                })?;
                if g.mesh.patch(&r.patch).is_none() {
                    return Err(Error::PathNotFound(format!("patch '{}'", r.patch)));
                }
                if let Some(m) = self.cht.as_ref().filter(|m| m.has_solids) {
                    if r.conductivity > 0.0 {
                        return Err(Error::Other(
                            "heat_flow: a report-level conductivity is not used with solid zones (each face takes the conductivity of its cell)".into(),
                        ));
                    }
                    return m
                        .heat_flow_out(g, &en.solver, &r.patch)
                        .ok_or_else(|| Error::PathNotFound(format!("patch '{}'", r.patch)));
                }
                // conductive heat flow out of the domain; a report-level conductivity overrides physics.conductivity
                match &self.props {
                    Some(pr) if pr.has_conductivity() => en.solver.heat_flow_out_var(&r.patch, &|t| pr.conductivity(t)),
                    _ if en.turbulent.is_some() => ig::patch_integral(g, &r.patch, &self.wall_heat_flux_faces()?)?,
                    _ => en
                        .solver
                        .heat_flow_out(&r.patch, if r.conductivity > 0.0 { r.conductivity } else { en.k }),
                }
            }
            ReportKind::ScalarFlux => {
                let sc = self.scalars.as_ref().ok_or_else(|| {
                    Error::Other(
                        "scalar_flux needs a passive scalar or species (scalars.<name>, species.<name>)".into(),
                    )
                })?;
                sc.flux(&r.scalar, &r.patch, self.flux())?
            }
            ReportKind::ScalarAverage => ig::volume_average(g, &self.field(&r.scalar)?),
            ReportKind::VolumeStd => rcfd_post::stats::volume_stats(&g.mesh, &self.field(&r.field)?)?.std,
            ReportKind::AreaStd => {
                rcfd_post::stats::patch_stats(&g.mesh, &r.patch, &self.boundary_field(&r.field)?)?.std
            }
            ReportKind::AreaMin => {
                rcfd_post::stats::patch_stats(&g.mesh, &r.patch, &self.boundary_field(&r.field)?)?.min
            }
            ReportKind::AreaMax => {
                rcfd_post::stats::patch_stats(&g.mesh, &r.patch, &self.boundary_field(&r.field)?)?.max
            }
            ReportKind::MassWeightedAverage => rcfd_post::stats::mass_weighted_average(
                &g.mesh,
                &r.patch,
                self.flux(),
                &self.boundary_field(&r.field)?,
            )?,
            ReportKind::VectorFlux => {
                let (ux, uy, uz) = (
                    self.boundary_field("ux")?,
                    self.boundary_field("uy")?,
                    self.boundary_field("uz")?,
                );
                let uf: Vec<Vec3> = (0..ux.len()).map(|i| [ux[i], uy[i], uz[i]]).collect();
                let m = rcfd_post::stats::vector_flux(&g.mesh, &r.patch, self.flux(), &uf)?;
                let d = vec3::unit(r.direction);
                // incompressible fluxes are volumetric, the compressible flux is a mass flux
                let scale = if matches!(self.engine, Engine::Compressible(_)) {
                    1.0
                } else {
                    self.rho
                };
                scale * vec3::dot(m, d)
            }
            ReportKind::Probe => ig::Probe::new(g, r.point).sample(g, &self.field(&r.field)?, None),
            ReportKind::SwirlMax => {
                let cells: Vec<usize> = match r.zone.as_str() {
                    "" => (0..g.n_cells()).collect(),
                    z => g
                        .mesh
                        .cell_zone(z)
                        .ok_or_else(|| Error::PathNotFound(format!("cell zone '{z}'")))?
                        .ids
                        .clone(),
                };
                rcfd_fv::sliding_check::swirl_max(
                    g.mesh.cell_centres(),
                    &self.velocity().values,
                    &cells,
                    r.origin,
                    r.direction,
                )
            }
            ReportKind::DischargeCoefficient | ReportKind::FlowCoefficient => self.eval_opening(r)?,
            ReportKind::Minimum => self.field(&r.field)?.into_iter().fold(f64::INFINITY, f64::min),
            ReportKind::Maximum => self.field(&r.field)?.into_iter().fold(f64::NEG_INFINITY, f64::max),
            ReportKind::YPlus => {
                let faces = match &self.engine {
                    Engine::VarDensity(v) => v.y_plus_boundary(),
                    _ => self.turb.as_ref().map(TurbState::y_plus_boundary),
                };
                let all = faces.ok_or_else(|| {
                    Error::Other("y_plus needs a RANS turbulence model (turbulence.model other than laminar)".into())
                })?;
                let patch = g
                    .mesh
                    .patch(&r.patch)
                    .ok_or_else(|| Error::PathNotFound(format!("patch '{}'", r.patch)))?;
                let vals: Vec<f64> = patch.faces().map(|f| all[f - g.n_internal]).collect();
                if vals.is_empty() {
                    return Err(Error::Other(format!("patch '{}' has no faces", r.patch)));
                }
                match r.statistic.as_str() {
                    "min" => vals.iter().cloned().fold(f64::INFINITY, f64::min),
                    "max" => vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                    _ => ig::patch_average(g, &r.patch, &all)?,
                }
            }
            ReportKind::Expression => {
                let i = self
                    .reports
                    .iter()
                    .position(|d| d.name == r.name)
                    .ok_or_else(|| Error::PathNotFound(format!("reports.{}", r.name)))?;
                self.eval_all_reports().swap_remove(i)?
            }
        })
    }

    /// Evaluate every report: first the plain ones, then the expression reports
    /// that combine them. An expression whose input report cannot be evaluated fails.
    pub fn eval_all_reports(&self) -> Vec<Result<f64>> {
        let mut out: Vec<Result<f64>> = self
            .reports
            .iter()
            .map(|r| {
                if r.kind == ReportKind::Expression {
                    Ok(f64::NAN)
                } else {
                    self.eval_report(r)
                }
            })
            .collect();
        // slot order of the report context equals `report_syms` order
        let slots: Vec<f64> = self
            .report_syms
            .iter()
            .map(|n| {
                self.reports
                    .iter()
                    .position(|r| &r.name == n)
                    .and_then(|i| out[i].as_ref().ok().copied())
                    .unwrap_or(f64::NAN)
            })
            .collect();
        for (i, c) in self.report_exprs.iter().enumerate() {
            if let Some(c) = c {
                let v = c.eval(&slots);
                out[i] = if v.is_nan() {
                    Err(Error::Other(
                        "expression is not finite (an input report may be unavailable)".into(),
                    ))
                } else {
                    Ok(v)
                };
            }
        }
        out
    }

    /// Whether `r` has no value now because the flow through its patch cancels (ADR 1791 D1).
    fn flow_cancels(&self, r: &ReportDef) -> bool {
        r.kind == ReportKind::MassWeightedAverage
            && !matches!(self.engine, Engine::Vof(_))
            && self.boundary_field(&r.field).is_ok_and(|q| {
                matches!(
                    rcfd_post::stats::flow_mean(&self.geom.mesh, &r.patch, self.flux(), &q),
                    Ok(Err(_))
                )
            })
    }

    /// The reports without a value at the last step because the flow through their patch cancels (ADR 1791 D3); they are not
    /// among [`Self::step_report_values`].
    pub fn step_reports_without_value(&self) -> &[String] {
        &self.no_value
    }

    /// The samples of monitor `name` that a stop condition is judged on: of a report those since the last step without a
    /// value (ADR 1791 D4), of anything else all.
    fn unbroken(&self, name: &str) -> Option<&[f64]> {
        let s = self.monitors.get(name)?;
        let steps = self.monitors.get("res_u").map_or(&s.x, |r| &r.x);
        if steps.len() == s.x.len() || !self.reports.iter().any(|r| r.name == name) {
            return Some(&s.y);
        }
        let same = |(a, b): &(&f64, &f64)| a.to_bits() == b.to_bits();
        let n = s.x.iter().rev().zip(steps.iter().rev()).take_while(same).count();
        Some(&s.y[s.y.len() - n..])
    }

    /// Values of the case's reports at the last step, as `step` appended them to the monitor store (the series
    /// `monitors.json` is written from), without evaluating anything (ADR 0130 D5). A report whose evaluation failed
    /// at that step is left out.
    pub fn step_report_values(&self) -> Vec<(String, f64)> {
        let Some(x) = self.monitors.get("res_u").and_then(|s| s.x.last().copied()) else {
            return Vec::new();
        };
        self.reports
            .iter()
            .filter_map(|r| {
                let s = self.monitors.get(&r.name)?;
                if s.x.last().map(|v| v.to_bits()) != Some(x.to_bits()) {
                    return None;
                }
                s.y.last().map(|y| (r.name.clone(), *y))
            })
            .collect()
    }

    /// Evaluate every report of the case.
    pub fn report_values(&self) -> Vec<(String, std::result::Result<ReportValue, String>)> {
        self.reports
            .iter()
            .zip(self.eval_all_reports())
            .map(|(r, v)| {
                (
                    r.name.clone(),
                    v.map(|v| ReportValue {
                        name: r.name.clone(),
                        value: v,
                        unit: r.unit(),
                    })
                    .map_err(|e| e.to_string()),
                )
            })
            .collect()
    }

    /// Self-contained HTML report (summary, residual plots, report table, monitor plots).
    pub fn html_report(&self) -> String {
        let mut summary = vec![
            ("Case".to_string(), get_s(&self.case, "title")),
            ("Algorithm".to_string(), get_s(&self.case, "solver.algorithm")),
            (
                "Turbulence".to_string(),
                match &self.turb {
                    Some(_) => turb::model_label(&self.case),
                    None => "laminar".into(),
                },
            ),
            ("Cells".to_string(), self.geom.n_cells().to_string()),
            ("Iterations / steps".to_string(), self.iteration().to_string()),
            ("Time".to_string(), format!("{}", self.time())),
            ("Converged".to_string(), self.converged.to_string()),
            (
                "Stopped because".to_string(),
                self.stop_reason.clone().unwrap_or_else(|| "still running".into()),
            ),
        ];
        if let Some(g) = self.residual_growth() {
            summary.push(("Not a solution".to_string(), g.message(true)));
        }
        if let Some(r) = self.turbulence_runaway() {
            summary.push(("Turbulence ran away".to_string(), r.message()));
        }
        for l in self.time_notices() {
            let what = match l.key {
                "steady_floor" => "Not converged",
                "unsettled_steps" => "Steps not settled",
                _ => "Wrong in time",
            };
            summary.push((what.to_string(), l.message));
        }
        if let Some(f) = self.rotor_outlet() {
            summary.push(("Not settled".to_string(), f.message()));
        }
        for r in self.reports.iter().filter(|r| self.flow_cancels(r)) {
            if let Err(e) = self.eval_report(r) {
                summary.push((format!("Report {}", r.name), e.to_string()));
            }
        }
        let values: Vec<ReportValue> = self.report_values().into_iter().filter_map(|(_, v)| v.ok()).collect();
        rcfd_post::monitors::html_report(&get_s(&self.case, "title"), &summary, &self.monitors, &values)
    }

    /// Short JSON status.
    pub fn status_json(&self) -> Value {
        let l = self.last;
        let mut v = json!({
            "algorithm": get_s(&self.case, "solver.algorithm"),
            "steady": self.is_steady(),
            "cells": self.geom.n_cells(),
            "iteration": self.iteration(),
            "time": self.time(),
            "done": self.done,
            "converged": self.converged,
            "stop_reason": self.stop_reason,
            "clipped_cells": self.clipped,
            "res_u": l.map(|s| s.res_u),
            "res_p": l.map(|s| s.res_p),
            "continuity": l.map(|s| s.continuity),
            "turbulence": self.turb.as_ref().map(|t| {
                let y = t.y_plus_faces();
                json!({
                    "model": get_s(&self.case, "turbulence.model"),
                    "key": turb::model_key(&self.case),
                    "variant": match get_s(&self.case, "turbulence.model").as_str() {
                        "k_omega_sst" => "menter_2003".to_string(),
                        "k_omega_wilcox" if get_b(&self.case, "turbulence.low_re") => "wilcox_2006_lrn".to_string(),
                        "k_omega_wilcox" => "wilcox_2006".to_string(),
                        "spalart_allmaras" => "sa_noft2".to_string(),
                        m @ ("smagorinsky" | "wale" | "mixing_length") => m.to_string(),
                        "plugin" => get_s(&self.case, "turbulence.plugin"),
                        _ => get_s(&self.case, "turbulence.variant"),
                    },
                    "wall_patches": t.walls,
                    "y_plus_min": y.iter().cloned().fold(f64::INFINITY, f64::min),
                    "y_plus_max": y.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                    "nut_change": t.change,
                })
            }),
        });
        self.add_carried(&mut v);
        if let Some(g) = self.residual_growth() {
            v["residual_growth"] = g.to_json(self.done);
        }
        if let Some(r) = self.turbulence_runaway() {
            v["turbulence_runaway"] = r.to_json();
        }
        if let Some(n) = self.unsettled_steps() {
            v["unsettled_steps"] = n;
        }
        for l in self.time_notices() {
            v[l.key] = l.fields;
        }
        if let Some(f) = self.done.then(|| self.rotor_outlet()).flatten() {
            v["rotor_outlet"] = f.to_json();
        }
        v
    }

    /// Whether [`save_checkpoint`](Self::save_checkpoint) works for this run (steady SIMPLE/SIMPLEC,
    /// laminar, with or without the energy equation, and not refused by [`restart_refusal`](Self::restart_refusal)).
    pub fn supports_checkpoint(&self) -> bool {
        matches!(self.engine, Engine::Steady(_)) && self.turb.is_none() && self.restart_refusal().is_none()
    }

    /// Write a restart file (F-121 `continue-from`): velocity, pressure, face flux, temperature
    /// and the iteration counter in the checksummed container, tied to the mesh by its hash.
    pub fn save_checkpoint(&self, path: &Path) -> Result<()> {
        let Engine::Steady(s) = &self.engine else {
            return Err(Error::Other(
                "checkpoints are available for steady SIMPLE/SIMPLEC runs only".into(),
            ));
        };
        if self.turb.is_some() {
            return Err(Error::Other(
                "the k-epsilon / k-omega SST state is not part of a checkpoint yet".into(),
            ));
        }
        if let Some((why, _)) = self.restart_refusal() {
            return Err(Error::Other(format!("no restart file for this run: {why}")));
        }
        let st = s.snapshot();
        let mut c = rcfd_io::container::Container::new();
        let mut meta = json!({
            "kind": "rcfd-sim-checkpoint", "version": 1,
            "iteration": st.iteration,
            "mesh_hash": format!("{:016x}", self.geom.mesh.content_hash()),
            "n_cells": st.p.len(), "n_faces": st.phi.len(),
            "energy": self.energy.is_some(),
        });
        self.put_lagged(&mut c, &mut meta);
        c.put("meta", meta.to_string().into_bytes());
        c.put_f64s("u", &st.u.iter().flatten().copied().collect::<Vec<_>>());
        c.put_f64s("p", &st.p);
        c.put_f64s("phi", &st.phi);
        if let Some(en) = &self.energy {
            c.put_f64s("T", &en.solver.t.values);
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        c.write_file(path)
    }

    /// Restore a restart file written by [`save_checkpoint`](Self::save_checkpoint) into this
    /// freshly built simulation (same mesh and physics); the run continues from its iteration.
    pub fn load_checkpoint(&mut self, path: &Path) -> Result<()> {
        let c = rcfd_io::container::Container::read_file(path)?;
        let meta: Value = serde_json::from_slice(
            c.get("meta")
                .ok_or_else(|| Error::Io("checkpoint: no meta section".into()))?,
        )
        .map_err(|e| Error::Io(format!("checkpoint meta: {e}")))?;
        restart::check_laminar(&meta)?;
        self.check_means_window(&meta)?;
        let rounding = self.check_mesh_of_file(&c, &meta)?;
        if meta["energy"].as_bool().unwrap_or(false) != self.energy.is_some() {
            return Err(Error::Io(
                "checkpoint and case disagree about the energy equation".into(),
            ));
        }
        if self.turb.is_some() {
            return Err(Error::Other(
                "the k-epsilon / k-omega SST state is not part of a checkpoint yet".into(),
            ));
        }
        let lagged = self.read_lagged(&c)?;
        let Engine::Steady(s) = &mut self.engine else {
            return Err(Error::Other(format!(
                "checkpoints are available for steady SIMPLE/SIMPLEC runs only; {}",
                restart::START_IN_TIME
            )));
        };
        let u = c.get_f64s("u")?;
        let state = SimpleState {
            iteration: meta["iteration"].as_u64().unwrap_or(0) as usize,
            u: u.chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect(),
            p: c.get_f64s("p")?,
            phi: c.get_f64s("phi")?,
        };
        s.restore(&state)?;
        if let Some(en) = &mut self.energy {
            let t = c.get_f64s("T")?;
            if t.len() != en.solver.t.values.len() {
                return Err(Error::Io("checkpoint temperature size does not match the mesh".into()));
            }
            en.solver.t.values = t;
        }
        self.set_lagged(lagged);
        self.note_rounding(rounding);
        self.done = false;
        self.converged = false;
        self.last = None;
        self.stop_reason = None;
        Ok(())
    }

    /// Initialise this simulation from a solution computed on another mesh (F-115, the
    /// Start the run from the given cell velocity and pressure (a warm start for the next point of an operating map, ADR 0067):
    /// the face flux is rebuilt, the iteration counter restarts at zero and the convergence flags are cleared. Available for the
    /// steady SIMPLE/SIMPLEC engine without scalar, energy or turbulence fields to carry over; other set-ups return `Err` and
    /// the caller starts cold.
    pub fn seed_fields(&mut self, u: Vec<Vec3>, p: Vec<f64>) -> std::result::Result<(), String> {
        if self.turb.is_some() || self.energy.is_some() {
            return Err(
                "warm start carries velocity and pressure only; this case has energy or turbulence fields".into(),
            );
        }
        let Engine::Steady(s) = &mut self.engine else {
            return Err("warm start is available for the steady SIMPLE and SIMPLEC algorithms".into());
        };
        s.set_fields(u, p).map_err(|e| e.to_string())?;
        self.done = false;
        self.converged = false;
        self.last = None;
        self.stop_reason = None;
        Ok(())
    }

    /// solution transfer between meshes for initialisation. `src_case`
    /// describes the source mesh and `checkpoint` is a checkpoint written for it; velocity,
    /// pressure and (when both cases solve the energy equation) temperature are interpolated onto
    /// this mesh, the face flux is rebuilt, and the iteration counter restarts at zero.
    pub fn interpolate_from(&mut self, src_case: &Case, checkpoint: &Path, mode: InterpMode) -> Result<Value> {
        if self.turb.is_some() {
            return Err(Error::Other(
                "interpolation initialises velocity, pressure and temperature only; turbulence runs are not supported yet".into(),
            ));
        }
        let src_mesh = build_mesh(src_case).map_err(|d| {
            Error::Mesh(format!(
                "source case mesh: {}",
                d.iter().map(|x| x.message.clone()).collect::<Vec<_>>().join("; ")
            ))
        })?;
        let c = rcfd_io::container::Container::read_file(checkpoint)?;
        let meta: Value = serde_json::from_slice(
            c.get("meta")
                .ok_or_else(|| Error::Io("checkpoint: no meta section".into()))?,
        )
        .map_err(|e| Error::Io(format!("checkpoint meta: {e}")))?;
        restart::check_laminar(&meta)?;
        if meta["mesh_hash"].as_str() != Some(format!("{:016x}", src_mesh.content_hash()).as_str()) {
            return Err(Error::Io(
                "the checkpoint was not written for the mesh of the given source case".into(),
            ));
        }
        let ip = Interpolator::new(&src_mesh, &self.geom.mesh)?;
        let u_src: Vec<Vec3> = c.get_f64s("u")?.chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect();
        let p_src = c.get_f64s("p")?;
        let u = ip.vector(&u_src, mode)?;
        let p = ip.scalar(&p_src, mode)?;
        let mut with_t = false;
        let t_new = if self.energy.is_some() && meta["energy"].as_bool().unwrap_or(false) {
            with_t = true;
            Some(ip.scalar(&c.get_f64s("T")?, mode)?)
        } else {
            None
        };
        let Engine::Steady(s) = &mut self.engine else {
            return Err(Error::Other(
                "interpolated initialisation is available for steady SIMPLE/SIMPLEC runs only".into(),
            ));
        };
        s.set_fields(u, p)?;
        if let (Some(en), Some(t)) = (&mut self.energy, t_new) {
            en.solver.t.values = t;
        }
        self.done = false;
        self.converged = false;
        self.last = None;
        self.stop_reason = None;
        Ok(json!({
            "mode": if mode == InterpMode::Conservative { "conservative" } else { "nonconservative" },
            "source_cells": src_mesh.n_cells(), "target_cells": self.geom.mesh.n_cells(),
            "temperature": with_t,
        }))
    }

    /// What `[iteration_means]` has collected (F-1622, ADR 1703); `None` without the table.
    pub fn iteration_means(&self) -> Option<&crate::iteration_means::IterationMeans> {
        self.means.as_ref()
    }

    /// The collector of `[iteration_means]`, with the refusals that need the simulation: a run in time, a field that it has not
    /// or whose mean would take the name of another field.
    fn new_iteration_means(
        &self,
        case: &Case,
    ) -> std::result::Result<Option<crate::iteration_means::IterationMeans>, Vec<Diagnostic>> {
        let all: Vec<(String, String)> = self.reports.iter().map(|r| (r.name.clone(), r.unit())).collect();
        let Some(m) = crate::iteration_means::IterationMeans::from_case(case, &all) else {
            return Ok(None);
        };
        if !self.is_steady() {
            return Err(crate::iteration_means::not_steady());
        }
        for f in m.fields() {
            let mean = format!("{f}{}", crate::iteration_means::SUFFIX);
            if let Err(e) = self.field(f) {
                return Err(diag("iteration_means.fields", format!("no mean of '{f}': {e}")));
            }
            if self.field(&mean).is_ok() {
                return Err(diag(
                    "iteration_means.fields",
                    format!("the case has a field '{mean}' already"),
                ));
            }
        }
        Ok(Some(m))
    }

    /// Averaging time accumulated by the run-time statistics (0 when they are off).
    pub fn statistics_time(&self) -> f64 {
        self.stats.as_ref().map_or(0.0, Statistics::time)
    }

    /// Write the current solution as `<dir>/<name>.vtu`; `output.fields` selects the variables.
    pub fn export_vtu(&self, dir: &Path, name: &str) -> Result<PathBuf> {
        use rcfd_io::vtk::{VtkField, VtkValues};
        std::fs::create_dir_all(dir)?;
        let speed = self.field("speed")?;
        let mut extra: Vec<(&'static str, Vec<f64>)> = Vec::new();
        if let Some(en) = &self.energy {
            extra.push(("T", en.solver.t.values.clone()));
        }
        let mut scalar_fields: Vec<(String, Vec<f64>)> = self
            .scalars
            .as_ref()
            .map(|s| {
                s.field_names()
                    .into_iter()
                    .filter_map(|n| s.field(&n).map(|v| (n, v)))
                    .collect()
            })
            .unwrap_or_default();
        scalar_fields.extend(self.chemistry_rate_fields().map_err(std::io::Error::other)?);
        if let Some(t) = &self.turb {
            for (name, f) in t.model.scalars() {
                extra.push((name, f.values.clone()));
            }
            extra.push(("nut", t.model.nut().to_vec()));
            extra.push(("wall_distance", t.model.wall_distance().to_vec()));
            extra.push(("y_plus", t.y_plus_cells()));
        }
        let asked = crate::stats::output_selection(&self.case);
        extra.extend(self.wall_heat_output(&asked).map_err(std::io::Error::other)?);
        if let Engine::Compressible(c) = &self.engine {
            for n in ["rho", "T", "mach"] {
                if let Some(v) = c.field(n) {
                    extra.push((n, v));
                }
            }
        }
        if let Engine::Vof(v) = &self.engine {
            for n in ["alpha", "p_rgh", "p", "rho"] {
                if let Some(f) = v.field(n) {
                    extra.push((n, f));
                }
            }
        }
        if let Engine::VarDensity(v) = &self.engine {
            extra.push(("T", v.solver.t.values.clone()));
            for n in ["rho", "mach", "p_abs", "k", "omega", "nut", "wall_distance", "y_plus"] {
                if let Some(f) = v.field(n) {
                    extra.push((n, f));
                }
            }
        }
        let sel = stats::output_selection(&self.case);
        let stat_fields = self.stats.as_ref().map(Statistics::fields).unwrap_or_default();
        let mut fields = Vec::new();
        if stats::keeps(&sel, "U", false) {
            fields.push(VtkField {
                name: "U",
                values: VtkValues::Vector(&self.velocity().values),
            });
        }
        if stats::keeps(&sel, "p", false) {
            fields.push(VtkField {
                name: "p",
                values: VtkValues::Scalar(&self.pressure().values),
            });
        }
        if stats::keeps(&sel, "speed", false) {
            fields.push(VtkField {
                name: "speed",
                values: VtkValues::Scalar(&speed),
            });
        }
        for (n, v) in &extra {
            if stats::keeps(&sel, n, false) {
                fields.push(VtkField {
                    name: n,
                    values: VtkValues::Scalar(v),
                });
            }
        }
        for (n, v) in &scalar_fields {
            if stats::keeps(&sel, n, false) {
                fields.push(VtkField {
                    name: n,
                    values: VtkValues::Scalar(v),
                });
            }
        }
        for (n, v) in &stat_fields {
            if stats::keeps(&sel, n, true) {
                fields.push(VtkField {
                    name: n,
                    values: VtkValues::Scalar(v),
                });
            }
        }
        let mean_fields = self.means.as_ref().map(|m| m.mean_fields()).unwrap_or_default();
        for (n, v) in &mean_fields {
            fields.push(VtkField {
                name: n,
                values: VtkValues::Scalar(v),
            });
        }
        let derived = crate::postproc::derived_cells(self).map_err(Error::Other)?;
        for (n, v) in &derived.vectors {
            fields.push(VtkField {
                name: n,
                values: VtkValues::Vector(v),
            });
        }
        for (n, v) in &derived.scalars {
            fields.push(VtkField {
                name: n,
                values: VtkValues::Scalar(v),
            });
        }
        let partition = if get_b(&self.case, "decomposition.write_field") {
            let report = crate::decomp::run(&self.case, &self.geom.mesh)
                .map_err(|d| Error::Other(d.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")))?;
            Some(crate::decomp::part_field(&report))
        } else {
            None
        };
        if let Some(p) = &partition {
            fields.push(VtkField {
                name: "partition",
                values: VtkValues::Scalar(p),
            });
        }
        let path = dir.join(format!("{name}.vtu"));
        rcfd_io::vtk::write_vtu(&path, &self.geom.mesh, &fields)?;
        Ok(path)
    }
}

impl Simulation {
    /// F-444 (ADR 0380 D1): the transient incompressible flow solver of a simulation that has nothing else to advance, for
    /// the co-simulation fluid participant of `[cosim]` (`crate::cosim_case`). Fails, naming the first model found, when
    /// the simulation would advance anything outside the flow solver. With `frame` (F-1440, ADR 1575 D3: the case has one
    /// rotating frame over the whole mesh at constant speed) the sources come back beside the solver, and velocity
    /// expressions that do not change in time are kept as the conditions they are at the start.
    pub(crate) fn into_cosim_flow(
        mut self,
        frame: bool,
    ) -> std::result::Result<(PimpleSolver, Option<Sources>), String> {
        let sources = if frame { self.sources.take() } else { None };
        if frame {
            for eb in std::mem::take(&mut self.expr_bcs) {
                let at = |t: f64| {
                    (eb.udf.is_none())
                        .then(|| eb.profile(&self.geom, t, &mut BTreeMap::new()).ok())
                        .flatten()
                        .map(|p| format!("{p:?}"))
                };
                let start = at(0.0);
                if start.is_none() || [0.3717, 11.93, 4321.7].iter().any(|t| at(*t) != start) {
                    return Err(format!(
                        "a co-simulation fluid participant in a rotating frame takes velocity expressions that do not change in time; that of patch '{}' does",
                        eb.patch
                    ));
                }
            }
        }
        let others: [(bool, &str); 29] = [
            (self.dynmesh.is_some(), "a dynamic mesh"),
            (self.sliding.is_some(), "a sliding interface"),
            (self.overset.is_some(), "an overset component"),
            (self.turb.is_some(), "a turbulence model"),
            (self.energy.is_some(), "the energy equation"),
            (self.scalars.is_some(), "transported scalars or species"),
            (self.chem.is_some(), "chemistry"),
            (self.zone_sources.is_some(), "zone sources"),
            (self.cht.is_some(), "conjugate heat transfer"),
            (self.electric.is_some(), "the electric potential"),
            (self.phase.is_some(), "phase change"),
            (self.particles.is_some(), "particles"),
            (self.two_way.is_some(), "particle coupling"),
            (self.mixing.is_some(), "a mixing plane"),
            (self.rheology.is_some(), "a rheology law"),
            (self.sources.is_some(), "sources"),
            (self.components.is_some(), "lumped components"),
            (self.radiation.is_some(), "radiation"),
            (self.props.is_some(), "property laws"),
            (self.catalogue.is_some(), "boundary-catalogue conditions"),
            (!self.expr_bcs.is_empty(), "expression or user-function boundary values"),
            (!self.marangoni.is_empty(), "Marangoni walls"),
            (!self.udfs.is_empty(), "user functions"),
            (self.base_body.is_some(), "a body force"),
            (self.stats.is_some(), "run-time statistics"),
            (self.adapt.is_some(), "mesh adaptation"),
            (
                self.timectl.is_some(),
                "adaptive time-step control (the coupler gives the step)",
            ),
            (
                self.cfl.is_some(),
                "Courant-number time-step control (the coupler gives the step)",
            ),
            (self.limit_t.0 || self.limit_s.0, "solution limits"),
        ];
        if let Some((_, what)) = others.iter().find(|(present, _)| *present) {
            return Err(format!(
                "a co-simulation fluid participant advances the incompressible flow alone; this case also has {what}"
            ));
        }
        match self.engine {
            Engine::Transient(s) => Ok((*s, sources)),
            _ => Err("a co-simulation fluid participant needs solver.algorithm = \"piso\" or \"pimple\" (incompressible, constant density)".into()),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests_support {
    pub(crate) const CAVITY_TOML: &str = r#"
title = "cavity"
[mesh]
generator = "cavity_2d"
nx = 12
ny = 12
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 400
tolerance_u = 1e-6
tolerance_p = 1e-6
[reports.lid_drag]
type = "force"
patch = "lid"
direction = [1.0, 0.0, 0.0]
component = "viscous"
[reports.mean_speed]
type = "volume_average"
field = "speed"
[reports.centre]
type = "probe"
field = "ux"
point = [0.5, 0.5, 0.05]
"#;
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::tests_support::CAVITY_TOML as CAVITY;

    /// ADR 0160 S7: the snap rule of the reported end time.
    #[test]
    fn s7_end_snap_rule() {
        let end = 0.3_f64;
        let up = f64::from_bits(end.to_bits() + 1);
        assert_eq!(end_snap(end - 1e-13, end), Some(end));
        assert_eq!(end_snap(up, end), Some(end));
        let big = 1e5_f64;
        assert_eq!(end_snap(f64::from_bits(big.to_bits() + 1), big), Some(big));
        assert_eq!(end_snap(end - 2e-12, end), None);
        assert_eq!(end_snap(end, end), None);
        assert_eq!(end_snap(f64::NAN, end), None);
    }

    #[test]
    fn cavity_case_runs_converges_and_records_monitors() {
        let case = Case::parse_toml(CAVITY).unwrap();
        let mut sim = Simulation::new(&case).unwrap();
        let n = sim.run(1000);
        assert!(sim.is_done() && sim.is_converged(), "{:?} after {n}", sim.last());
        assert!(n < 400);
        let res = sim.monitors.get("res_u").unwrap();
        assert_eq!(res.x.len(), n);
        assert!(res.y[0] > 1e3 * res.y[n - 1]);
        // reports: lid drag opposes the lid motion (the cavity fluid decelerates the lid) and is non-zero
        let drag = sim.monitors.last("lid_drag").unwrap();
        assert!(drag < 0.0, "{drag}");
        assert!(sim.monitors.last("mean_speed").unwrap() > 0.0);
        let stats = sim.field_stats("ux").unwrap();
        assert!(stats["max"].as_f64().unwrap() <= 1.0 + 1e-9);
        let vals = sim.report_values();
        assert_eq!(vals.len(), 3);
        assert!(vals.iter().all(|(_, v)| v.is_ok()));
        assert!(sim.field("vorticity_z").unwrap().iter().any(|w| w.abs() > 0.1));
        assert!(sim.field("T").is_err());
    }

    #[test]
    fn pseudo_transient_modes_are_selectable_from_the_settings_tree() {
        let mut steps = vec![];
        for extra in [
            "",
            "pseudo_mode = \"local\"\npseudo_cfl = 5.0\nalpha_u = 1.0\n",
            "pseudo_mode = \"physical\"\npseudo_dt = 0.2\nalpha_u = 1.0\n",
            "pseudo_mode = \"auto\"\npseudo_factor = 2.0\nalpha_u = 1.0\n",
        ] {
            let toml = CAVITY.replace("[solver]\n", &format!("[solver]\n{extra}"));
            let case = Case::parse_toml(&toml).unwrap();
            let mut sim = Simulation::new(&case).unwrap();
            let n = sim.run(2000);
            assert!(sim.is_converged(), "{extra:?}: not converged after {n}");
            steps.push(n);
        }
        println!("iterations (off, local, physical, auto): {steps:?}");
        let bad = CAVITY.replace("[solver]\n", "[solver]\npseudo_mode = \"fast\"\n");
        assert!(Case::parse_toml(&bad).is_err());
    }

    /// Differentially heated cavity through the settings tree (nondimensional units: alpha = 1,
    /// H = 1, g = Ra Pr), Ra = 1e3, 32x32 cells graded 4:1: Nu from the heat_flow reports against
    /// de Vahl Davis (1983), Nu = 1.118. The t_mid probe sits inside the cell left of and below the centre: (0.5, 0.5)
    /// is a vertex shared by four cells, so the nearest-centre pick was decided by last-ulp grading rounding (`powi`
    /// differs between platforms) and landed on a different cell on Linux than on Windows.
    #[test]
    fn heated_cavity_case_reproduces_the_benchmark_nusselt_number() {
        let toml = r#"
title = "heated cavity"
[mesh]
generator = "box_2d"
nx = 32
ny = 32
lx = 1.0
ly = 1.0
grading = 4.0
[physics]
nu = 0.71
rho = 1.0
cp = 1.0
conductivity = 1.0
reference_temperature = 0.5
thermal_expansion = 1.0
gravity = [0.0, -710.0, 0.0]
[energy]
enabled = true
[initial]
temperature = 0.5
[boundaries.xmin]
velocity = "fixed"
temperature = "fixed"
temperature_value = 1.0
[boundaries.xmax]
velocity = "fixed"
temperature = "fixed"
temperature_value = 0.0
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[solver]
algorithm = "simplec"
convection = "tvd_van_leer"
alpha_u = 0.8
max_iterations = 4000
tolerance_u = 1e-9
tolerance_p = 1e-9
[reports.q_hot]
type = "heat_flow"
patch = "xmin"
[reports.q_cold]
type = "heat_flow"
patch = "xmax"
[reports.nu]
type = "expression"
expression = "-q_hot / (conductivity * 1 [K] * 0.03125 [m])"
[reports.t_mid]
type = "probe"
field = "T"
point = [0.47, 0.47, 0.015]
"#;
        let case = Case::parse_toml(toml).unwrap();
        let mut sim = Simulation::new(&case).unwrap();
        let n = sim.run(4000);
        assert!(sim.is_converged(), "not converged after {n}: {:?}", sim.last());
        let q_hot = sim.monitors.last("q_hot").unwrap();
        let q_cold = sim.monitors.last("q_cold").unwrap();
        // depth of the box_2d mesh is lx / nx = 0.03125; heat flows in at the hot wall and out at the cold wall
        let nu = -q_hot / 0.03125;
        println!("{n} iterations, Nu = {nu:.4}, q_hot {q_hot:.5}, q_cold {q_cold:.5}");
        assert!((q_hot + q_cold).abs() < 1e-6 * q_hot.abs(), "{q_hot} {q_cold}");
        assert!((nu / 1.118 - 1.0).abs() < 0.02, "Nu {nu}");
        let nu_expr = sim.monitors.last("nu").unwrap();
        assert!((nu_expr - nu).abs() < 1e-9 * nu, "{nu_expr} vs {nu}");
        assert!((sim.monitors.last("t_mid").unwrap() - 0.5).abs() < 0.01);
        assert!(sim.monitors.get("res_T").is_some());
        let t = sim.field("T").unwrap();
        assert!(t.iter().all(|&v| (-1e-9..=1.0 + 1e-9).contains(&v)));
    }

    /// Temperature and heat-flux boundary expressions on a conduction problem (no flow, no gravity):
    /// the hot wall injects q(y) = 2 (1 + y) W/m^2, the cold wall is held at an expression-defined
    /// temperature; the integrated heat flow in equals the flow out and matches the exact integral.
    #[test]
    fn heat_flux_and_temperature_expressions_drive_conduction() {
        let toml = r#"
title = "conduction"
[mesh]
generator = "box_2d"
nx = 16
ny = 16
lx = 1.0
ly = 1.0
[physics]
conductivity = 1.0
cp = 1.0
rho = 1.0
[energy]
enabled = true
[initial]
temperature = 10.0
[boundaries.xmin]
velocity = "fixed"
temperature = "heat_flux"
heat_flux_expression = "2 [W/m^2] * (1 + y / 1 [m])"
[boundaries.xmax]
velocity = "fixed"
temperature = "fixed"
temperature_expression = "300 [K] + 0 [K/m] * y"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[solver]
algorithm = "simplec"
max_iterations = 3000
tolerance_u = 1e-10
tolerance_p = 1e-10
[reports.q_in]
type = "heat_flow"
patch = "xmin"
[reports.q_out]
type = "heat_flow"
patch = "xmax"
[reports.t_hot]
type = "area_average"
patch = "xmin"
field = "T"
"#;
        let case = Case::parse_toml(toml).unwrap();
        let mut sim = Simulation::new(&case).unwrap();
        let n = sim.run(3000);
        assert!(sim.is_converged(), "not converged after {n}: {:?}", sim.last());
        let depth = 1.0 / 16.0;
        let (qin, qout) = (sim.monitors.last("q_in").unwrap(), sim.monitors.last("q_out").unwrap());
        println!(
            "{n} its: q_in {qin:.8}, q_out {qout:.8}, expected {:.8}, last {:?}, res_T {:?}",
            3.0 * depth,
            sim.last(),
            sim.monitors.last("res_T")
        );
        // exact integral of 2 (1 + y) over y in [0, 1] is 3, times the span 1/16 of the mesh
        assert!((qin + 3.0 * depth).abs() < 1e-9, "{qin}");
        assert!((qout - 3.0 * depth).abs() < 1e-6, "{qout}");
        // the hot wall is hotter than the 300 K cold wall by roughly q L / k = 3 K
        let th = sim.monitors.last("t_hot").unwrap();
        assert!(th > 300.0 && (th - 303.0).abs() < 0.01, "{th}");
    }

    #[test]
    fn energy_settings_are_validated() {
        // energy with piso/pimple is accepted since the transient energy equation exists (F-050)
        let bad = CAVITY
            .replace("algorithm = \"simplec\"", "algorithm = \"piso\"")
            .replace("[solver]\n", "[energy]\nenabled = true\n[solver]\n");
        assert!(Case::parse_toml(&bad).is_ok());
        let e2 = CAVITY.replace(
            "[boundaries.lid]",
            "[boundaries.lid]\ntemperature = \"zero_gradient\"\ntemperature_expression = \"300 [K]\"",
        );
        assert!(Case::parse_toml(&e2).is_err());
        // heat_flow without the energy equation is a clear error, not a number
        let case = Case::parse_toml(CAVITY).unwrap();
        let sim = Simulation::new(&case).unwrap();
        assert!(sim.field("T").is_err());
    }

    #[test]
    fn html_report_from_a_real_run_has_residuals_and_integrals() {
        let mut sim = Simulation::new(&Case::parse_toml(CAVITY).unwrap()).unwrap();
        sim.run(60);
        let html = sim.html_report();
        assert!(html.contains("Normalised residuals") && html.contains("<polyline"));
        assert!(html.contains("lid_drag") && html.contains("mean_speed"));
        // the plotted residual series are the recorded ones
        let n = sim.monitors.get("res_u").unwrap().x.len();
        assert_eq!(n, 60);
        assert!(html.contains("<h1>cavity</h1>"));
        // monitor JSON and CSV exports describe the same run
        let j = sim.monitors.to_json();
        rcfd_core::settings::validate_json_schema(&rcfd_post::monitors::monitor_json_schema(), &j).unwrap();
        assert_eq!(sim.monitors.to_csv().lines().count(), 61);
    }

    #[test]
    fn missing_or_unknown_boundaries_are_reported_with_paths() {
        let mut case = Case::parse_toml(CAVITY).unwrap();
        case.tree.remove_named("boundaries", "walls").unwrap();
        case.tree.add_named("boundaries", "bogus").unwrap();
        let errs = Simulation::new(&case).err().unwrap();
        assert!(errs.iter().any(|e| e.path == "boundaries.walls"), "{errs:?}");
        assert!(errs.iter().any(|e| e.path == "boundaries.bogus"), "{errs:?}");
    }

    #[test]
    fn report_on_missing_patch_is_rejected() {
        let mut case = Case::parse_toml(CAVITY).unwrap();
        case.tree.set("reports.lid_drag.patch", json!("nowhere")).unwrap();
        let errs = Simulation::new(&case).err().unwrap();
        assert_eq!(errs[0].path, "reports.lid_drag.patch");
    }

    #[test]
    fn transient_cavity_approaches_the_steady_solution() {
        let mut steady = Simulation::new(&Case::parse_toml(CAVITY).unwrap()).unwrap();
        steady.run(1000);
        assert!(steady.is_converged());
        let mut case = Case::parse_toml(CAVITY).unwrap();
        for (k, v) in [
            ("solver.algorithm", json!("piso")),
            ("solver.dt", json!(0.05)),
            ("solver.end_time", json!(30.0)),
        ] {
            case.tree.set(k, v).unwrap();
        }
        let mut sim = Simulation::new(&case).unwrap();
        let n = sim.run(10_000);
        assert_eq!(n, 600);
        assert!(sim.is_done() && (sim.time() - 30.0).abs() < 1e-9);
        assert_eq!(sim.monitors.x_label, "time");
        assert!(sim.monitors.get("courant").is_some());
        let (a, b) = (steady.field("ux").unwrap(), sim.field("ux").unwrap());
        let err = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
        assert!(err < 5e-3, "max |ux_transient - ux_steady| = {err}");
        // kinetic energy rises monotonically while the cavity spins up
        let ke = &sim.monitors.get("mean_speed").unwrap().y;
        assert!(ke.windows(2).take(100).all(|w| w[1] >= w[0] - 1e-12));
    }

    #[test]
    fn adaptive_time_step_respects_the_courant_target() {
        let mut case = Case::parse_toml(CAVITY).unwrap();
        for (k, v) in [
            ("solver.algorithm", json!("piso")),
            ("solver.dt", json!(0.5)),
            ("solver.end_time", json!(3.0)),
            ("solver.max_courant", json!(0.4)),
        ] {
            case.tree.set(k, v).unwrap();
        }
        let mut sim = Simulation::new(&case).unwrap();
        sim.run(10_000);
        let co = sim.monitors.get("courant").unwrap();
        assert!(co.y.iter().skip(5).all(|&c| c < 0.5), "{:?}", co.y);
        assert!((sim.time() - 3.0).abs() < 1e-9);
    }

    #[test]
    fn reports_defined_in_the_settings_tree_return_analytic_values() {
        let text = r#"
[mesh]
generator = "channel_2d"
nx = 10
ny = 8
lx = 2.0
ly = 0.5
depth = 0.2
[physics]
nu = 0.01
rho = 2.0
[initial]
velocity = [1.5, 0.0, 0.0]
[boundaries.inlet]
velocity = "fixed"
velocity_value = [1.5, 0.0, 0.0]
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "fixed"
"#;
        let mut case = Case::parse_toml(text).unwrap();
        // reports are plain tree entries; define them through tree.set like any other setting
        let defs = [
            ("m_in", json!({"type": "mass_flow", "patch": "inlet"})),
            ("m_out", json!({"type": "mass_flow", "patch": "outlet"})),
            ("u_in", json!({"type": "area_average", "patch": "inlet", "field": "ux"})),
            ("u_avg", json!({"type": "volume_average", "field": "ux"})),
            ("u_max", json!({"type": "maximum", "field": "speed"})),
            ("vol", json!({"type": "volume_integral", "field": "ux"})),
            ("heat", json!({"type": "heat_flow", "patch": "walls"})),
        ];
        for (n, d) in defs {
            case.tree.add_named("reports", n).unwrap();
            for (k, v) in d.as_object().unwrap() {
                case.tree.set(&format!("reports.{n}.{k}"), v.clone()).unwrap();
            }
        }
        let sim = Simulation::new(&case).unwrap();
        let get = |n: &str| sim.report_values().into_iter().find(|(k, _)| k == n).unwrap().1;
        let area = 0.5 * 0.2;
        assert!((get("m_in").unwrap().value + 2.0 * 1.5 * area).abs() < 1e-12);
        assert!((get("m_in").unwrap().value + get("m_out").unwrap().value).abs() < 1e-12);
        assert!((get("u_in").unwrap().value - 1.5).abs() < 1e-12);
        assert!((get("u_avg").unwrap().value - 1.5).abs() < 1e-12);
        assert!((get("u_max").unwrap().value - 1.5).abs() < 1e-12);
        assert!((get("vol").unwrap().value - 1.5 * 2.0 * 0.5 * 0.2).abs() < 1e-12);
        assert_eq!(get("m_in").unwrap().unit, "kg/s");
        assert!(get("heat").unwrap_err().contains("energy"));
    }

    const CHANNEL_EXPR: &str = r#"
[mesh]
generator = "channel_2d"
nx = 10
ny = 8
lx = 2.0
ly = 0.5
depth = 0.2
[physics]
nu = 0.01
rho = 2.0
[expressions.u_peak]
definition = "1.5 [m/s]"
[boundaries.inlet]
velocity = "fixed"
velocity_expression_x = "u_peak * (1 - ((y - 0.25 [m]) / 0.25 [m])^2)"
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "fixed"
[reports.m_in]
type = "mass_flow"
patch = "inlet"
[reports.u_in]
type = "area_average"
patch = "inlet"
field = "ux"
[reports.q_in]
type = "expression"
expression = "m_in / rho"
[reports.ratio]
type = "expression"
expression = "u_in / u_peak"
"#;

    #[test]
    fn expression_inlet_profile_and_expression_reports() {
        let case = Case::parse_toml(CHANNEL_EXPR).unwrap();
        // expressions serialise in the settings tree and survive a round trip
        let again = Case::parse_toml(&case.to_toml()).unwrap();
        assert_eq!(again.tree.to_json(), case.tree.to_json());
        assert_eq!(case.get("expressions.u_peak.definition").unwrap(), json!("1.5 [m/s]"));
        let sim = Simulation::new(&case).unwrap();
        let get = |n: &str| {
            sim.report_values()
                .into_iter()
                .find(|(k, _)| k == n)
                .unwrap()
                .1
                .unwrap()
        };
        // exact face-centre values of the parabola on the 8 inlet faces
        let h = 0.5 / 8.0;
        let mid: f64 = (0..8)
            .map(|j| {
                let y = (j as f64 + 0.5) * h;
                1.5 * (1.0 - ((y - 0.25) / 0.25f64).powi(2))
            })
            .sum::<f64>()
            / 8.0;
        assert!(
            (get("u_in").value - mid).abs() < 1e-12,
            "{} vs {mid}",
            get("u_in").value
        );
        assert!(
            (mid - 1.0).abs() < 0.01,
            "midpoint rule is within 1 percent of the analytic mean"
        );
        // mass flow is minus rho * mean * area (inflow is negative)
        assert!((get("m_in").value + 2.0 * mid * 0.5 * 0.2).abs() < 1e-12);
        let q = get("q_in");
        assert!((q.value + mid * 0.5 * 0.2).abs() < 1e-12, "{}", q.value);
        assert_eq!(q.unit, "m^3 s^-1");
        let r = get("ratio");
        assert!((r.value - mid / 1.5).abs() < 1e-12 && r.unit.is_empty(), "{r:?}");
    }

    #[test]
    fn time_dependent_inlet_expression_is_updated_every_step() {
        let text = r#"
[mesh]
generator = "channel_2d"
nx = 6
ny = 4
lx = 1.0
ly = 0.5
depth = 0.2
[boundaries.inlet]
velocity = "fixed"
velocity_expression_x = "2 [m/s] * t / 1 [s]"
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "piso"
dt = 0.05
end_time = 0.5
[reports.u_in]
type = "area_average"
patch = "inlet"
field = "ux"
"#;
        let case = Case::parse_toml(text).unwrap();
        let mut sim = Simulation::new(&case).unwrap();
        sim.run(100);
        assert!((sim.time() - 0.5).abs() < 1e-9);
        let u = sim.monitors.get("u_in").unwrap();
        assert!((u.y.last().unwrap() - 1.0).abs() < 1e-12, "{:?}", u.y);
        assert!((u.y[0] - 0.1).abs() < 1e-12, "first step is at t = 0.05: {:?}", u.y);
    }

    #[test]
    fn bad_expressions_are_rejected_with_located_errors() {
        let bad = |extra: &str| {
            Case::parse_toml(&format!(
                "{}
{extra}",
                "[boundaries.lid]
velocity = \"fixed\""
            ))
            .unwrap_err()
        };
        // dimensionally inconsistent sum
        let e = bad("velocity_expression_x = \"1 [m/s] + 2 [K]\"");
        let d = e
            .iter()
            .find(|d| d.path == "boundaries.lid.velocity_expression_x")
            .unwrap();
        assert!(
            d.message.contains("dimension") || d.message.contains("mismatch"),
            "{}",
            d.message
        );
        assert!(d.message.contains('^'), "located: {}", d.message);
        assert_eq!(d.line, Some(3));
        // wrong result dimension
        let e = bad("velocity_expression_y = \"2 [m]\"");
        assert!(e
            .iter()
            .any(|d| d.path.ends_with("velocity_expression_y") && d.message.contains("required")));
        // syntax error
        let e = bad("velocity_expression_z = \"3 * (y + \"");
        assert!(e.iter().any(|d| d.path.ends_with("velocity_expression_z")));
        // unknown identifier in a report expression
        let e = Case::parse_toml(
            "[reports.r]
type = \"expression\"
expression = \"nothere * 2\"
",
        )
        .unwrap_err();
        assert!(e.iter().any(|d| d.path == "reports.r.expression"), "{e:?}");
        // expression velocity needs a fixed condition
        let e = Case::parse_toml(
            "[boundaries.lid]
velocity = \"zero_gradient\"
velocity_expression_x = \"1 [m/s]\"
",
        )
        .unwrap_err();
        assert!(e.iter().any(|d| d.path == "boundaries.lid.velocity"));
    }

    #[test]
    fn report_driven_convergence_condition_stops_the_run_and_records_why() {
        let mut case = Case::parse_toml(CAVITY).unwrap();
        // make the residual targets unreachable so only the drag condition can stop the run
        case.tree.set("solver.tolerance_u", json!(1e-14)).unwrap();
        case.tree.set("solver.tolerance_p", json!(1e-14)).unwrap();
        case.tree.set("solver.max_iterations", json!(3000)).unwrap();
        case.tree.add_named("convergence", "drag_flat").unwrap();
        for (k, v) in [
            ("monitor", json!("lid_drag")),
            ("type", json!("window_range")),
            ("tolerance", json!(1e-5)),
            ("window", json!(10)),
            ("relative", json!(true)),
        ] {
            case.tree.set(&format!("convergence.drag_flat.{k}"), v).unwrap();
        }
        let mut sim = Simulation::new(&case).unwrap();
        assert!(sim.stop_reason().is_none());
        let n = sim.run(5000);
        assert!(sim.is_done() && sim.is_converged());
        assert!(n < 3000, "stopped by the condition, not by the iteration cap: {n}");
        let reason = sim.stop_reason().unwrap();
        assert!(reason.contains("drag_flat") && reason.contains("lid_drag"), "{reason}");
        // the condition really holds on the recorded drag history
        let y = &sim.monitors.get("lid_drag").unwrap().y;
        let w = &y[y.len() - 10..];
        let (lo, hi) = w.iter().fold((f64::MAX, f64::MIN), |(l, h), &v| (l.min(v), h.max(v)));
        assert!((hi - lo) / hi.abs().max(lo.abs()) <= 1e-5, "range {}", hi - lo);
        // ... and it did not hold one step earlier (no premature stop)
        let w0 = &y[y.len() - 11..y.len() - 1];
        let (lo, hi) = w0.iter().fold((f64::MAX, f64::MIN), |(l, h), &v| (l.min(v), h.max(v)));
        assert!((hi - lo) / hi.abs().max(lo.abs()) > 1e-5);
        assert_eq!(sim.status_json()["stop_reason"], json!(reason));
        assert!(sim.html_report().contains("Stopped because"));
        println!("F-109: stopped after {n} iterations: {reason}");
    }

    #[test]
    fn interrupt_condition_and_builtin_reasons_are_recorded() {
        // interrupt: stop when the momentum residual exceeds a threshold (immediately, here)
        let mut case = Case::parse_toml(CAVITY).unwrap();
        case.tree.add_named("convergence", "guard").unwrap();
        case.tree.set("convergence.guard.monitor", json!("res_u")).unwrap();
        case.tree.set("convergence.guard.type", json!("above")).unwrap();
        case.tree.set("convergence.guard.tolerance", json!(0.0)).unwrap();
        let mut sim = Simulation::new(&case).unwrap();
        sim.run(100);
        assert!(sim.is_done() && !sim.is_converged());
        assert_eq!(sim.iteration(), 1);
        assert!(sim.stop_reason().unwrap().starts_with("interrupt condition 'guard'"));
        // min_iterations delays the check
        case.tree.set("solver.min_iterations", json!(7)).unwrap();
        let mut sim = Simulation::new(&case).unwrap();
        sim.run(100);
        assert_eq!(sim.iteration(), 7);
        // plain residual convergence and the iteration cap also say why
        let mut sim = Simulation::new(&Case::parse_toml(CAVITY).unwrap()).unwrap();
        sim.run(1000);
        assert!(sim.stop_reason().unwrap().starts_with("residual targets met"));
        let mut capped = Case::parse_toml(CAVITY).unwrap();
        capped.tree.set("solver.max_iterations", json!(5)).unwrap();
        let mut sim = Simulation::new(&capped).unwrap();
        sim.run(100);
        assert!(sim.stop_reason().unwrap().starts_with("iteration limit 5"));
        // validation: unknown monitor names are rejected with the dotted path
        let e = Case::parse_toml(
            "[convergence.c]
monitor = \"nope\"
",
        )
        .unwrap_err();
        assert!(e.iter().any(|d| d.path == "convergence.c.monitor"), "{e:?}");
    }

    #[test]
    fn all_combination_waits_for_every_condition() {
        let mut case = Case::parse_toml(CAVITY).unwrap();
        case.tree.set("solver.tolerance_u", json!(1e-14)).unwrap();
        case.tree.set("solver.tolerance_p", json!(1e-14)).unwrap();
        for (n, mon, tol) in [("a", "res_u", 1e-3), ("b", "res_p", 1e-5)] {
            case.tree.add_named("convergence", n).unwrap();
            case.tree.set(&format!("convergence.{n}.monitor"), json!(mon)).unwrap();
            case.tree.set(&format!("convergence.{n}.type"), json!("below")).unwrap();
            case.tree
                .set(&format!("convergence.{n}.tolerance"), json!(tol))
                .unwrap();
        }
        let first_any = {
            let mut sim = Simulation::new(&case).unwrap();
            sim.run(2000);
            sim.iteration()
        };
        case.tree.set("solver.stop_when", json!("all")).unwrap();
        let mut sim = Simulation::new(&case).unwrap();
        sim.run(2000);
        assert!(sim.iteration() >= first_any, "{} vs {first_any}", sim.iteration());
        let r = sim.monitors.last("res_p").unwrap();
        assert!(r <= 1e-5 && sim.monitors.last("res_u").unwrap() <= 1e-3);
        let reason = sim.stop_reason().unwrap();
        assert!(reason.contains("'a'") && reason.contains("'b'"), "{reason}");
    }

    #[test]
    fn export_vtu_writes_a_file() {
        let case = Case::parse_toml(CAVITY).unwrap();
        let mut sim = Simulation::new(&case).unwrap();
        sim.run(3);
        let dir = std::env::temp_dir().join(format!("rcfd_sim_{}", std::process::id()));
        let p = sim.export_vtu(&dir, "out").unwrap();
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("<VTKFile") && text.contains("Name=\"speed\""));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
