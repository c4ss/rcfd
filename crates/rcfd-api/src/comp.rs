//! The compressible solver in the case schema: settings, validation of
//! unsupported combinations and the runtime state of a compressible run.
//!
//! The density-based explicit Euler solver of `rcfd-fv` (HLLC / Roe / Rusanov /
//! AUSM+ fluxes, MUSCL reconstruction, SSP Runge-Kutta; Toro 2009, Shu and
//! Osher 1988) is selected with `solver.algorithm = "compressible"`.

use crate::bc_time::{replaces, CompValues};
use crate::case::{Case, Diagnostic};
use crate::dynmesh::DynMesh;
use crate::sim::{conv_scheme, get_b, get_f, get_i, get_s, get_v};
use rcfd_core::expr::Compiled;
use rcfd_core::units::Dimension;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::compressible::{
    to_prim, CompBc, CompSettings, CompressibleSolver, Cons, Gas, Prim, RiemannSolver, RkScheme,
};
use rcfd_fv::compressible_bc::{MassFlowInlet, MsdWall, MsdWallFrame, TotalInlet};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::field::rotate;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::vecops::{each_entry, map_indexed};
use rcfd_mesh::PatchKind;
use std::sync::Arc;

/// Is the compressible solver selected?
pub fn enabled(case: &Case) -> bool {
    get_s(case, "solver.algorithm") == "compressible"
}

pub(crate) fn diag(path: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

/// Riemann solver of a `compressible.flux` name.
pub fn flux_of(name: &str) -> RiemannSolver {
    match name {
        "rusanov" => RiemannSolver::Rusanov,
        "roe" => RiemannSolver::Roe,
        "ausm_plus" => RiemannSolver::AusmPlus,
        _ => RiemannSolver::Hllc,
    }
}

/// Settings of the solver from the case.
pub fn settings_of(case: &Case) -> CompSettings {
    let limiter = match conv_scheme(&get_s(case, "compressible.reconstruction")) {
        Some(ConvScheme::Tvd(l)) => Some(l),
        _ => None,
    };
    CompSettings {
        solver: flux_of(&get_s(case, "compressible.flux")),
        limiter,
        rk: match get_i(case, "compressible.rk_order") {
            1 => RkScheme::Euler,
            2 => RkScheme::Rk2,
            _ => RkScheme::Rk3,
        },
        cfl: get_f(case, "compressible.cfl"),
    }
}

pub(crate) fn state_of(case: &Case, which: &str) -> Prim {
    Prim {
        rho: get_f(case, &format!("compressible.initial.{which}.density")),
        u: get_v(case, &format!("compressible.initial.{which}.velocity"), [0.0; 3]),
        p: get_f(case, &format!("compressible.initial.{which}.pressure")),
    }
}

/// Fixed state of a `compressible_bc = fixed` boundary.
pub fn boundary_state(case: &Case, patch: &str) -> Prim {
    let b = format!("boundaries.{patch}");
    let p = get_f(case, &format!("{b}.pressure_value"));
    let rho_set = get_f(case, &format!("{b}.density_value"));
    let rho = if rho_set > 0.0 {
        rho_set
    } else {
        p / (get_f(case, "compressible.gas_constant") * get_f(case, &format!("{b}.temperature_value")))
    };
    Prim {
        rho,
        u: get_v(case, &format!("{b}.velocity_value"), [0.0; 3]),
        p,
    }
}

/// Semantic checks of the compressible settings and of combinations the solver does not support.
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let names = case.tree.names("boundaries").unwrap_or_default();
    if !enabled(case) {
        for n in &names {
            let p = format!("boundaries.{n}.compressible_bc");
            if get_s(case, &p) != "auto" {
                out.push(diag(&p, "compressible_bc needs solver.algorithm = \"compressible\""));
            }
            let p = format!("boundaries.{n}.sponge_form");
            if get_s(case, &p) != "none" {
                out.push(diag(&p, "a sponge layer needs solver.algorithm = \"compressible\""));
            }
        }
        return out;
    }
    if get_s(case, "turbulence.model") != "laminar" {
        out.push(diag(
            "turbulence.model",
            "turbulence models are not available with the compressible solver (inviscid Euler equations)",
        ));
    }
    if get_b(case, "energy.enabled") {
        out.push(diag(
            "energy.enabled",
            "the Boussinesq energy equation cannot be combined with the compressible solver (the energy is part of the Euler system)",
        ));
    }
    if get_s(case, "solver.pseudo_mode") != "off" {
        out.push(diag(
            "solver.pseudo_mode",
            "pseudo-transient stepping applies to SIMPLE / SIMPLEC only; use compressible.mode = \"steady\" to march to a steady state",
        ));
    }
    for f in ["mesh.periodic_x", "mesh.periodic_y"] {
        if get_b(case, f) {
            out.push(diag(f, "periodic meshes are not supported by the compressible solver"));
        }
    }
    if get_i(case, "compressible.rk_order") == 1 && get_s(case, "compressible.reconstruction") != "first_order" {
        out.push(diag(
            "compressible.rk_order",
            "forward Euler (rk_order = 1) with a limited second-order reconstruction is not supported: use rk_order 2 or 3, or compressible.reconstruction = \"first_order\"",
        ));
    }
    if get_s(case, "compressible.mode") == "transient" && get_f(case, "solver.end_time") <= 0.0 {
        out.push(diag(
            "solver.end_time",
            "a transient compressible run needs solver.end_time > 0",
        ));
    }
    let riemann = get_s(case, "compressible.initial.mode") == "riemann";
    for which in if riemann { vec!["left", "right"] } else { vec!["left"] } {
        for f in ["density", "pressure"] {
            let p = format!("compressible.initial.{which}.{f}");
            if get_f(case, &p) <= 0.0 {
                out.push(diag(&p, format!("the initial {f} must be positive")));
            }
        }
        let p = format!("compressible.initial.{which}.velocity");
        if !get_v_ok(case, &p) {
            out.push(diag(&p, "expected 3 components [x, y, z] (or an empty list for zero)"));
        }
    }
    if let Err(e) = InitialField::compile(case) {
        out.extend(e);
    }
    crate::sponge_opts::check(case, &names, &mut out);
    for n in &names {
        let p = format!("boundaries.{n}.wall_frame");
        if get_s(case, &p) != "static"
            && get_s(case, &format!("boundaries.{n}.compressible_bc")) != "mass_spring_damper"
        {
            out.push(diag(&p, "wall_frame needs compressible_bc = \"mass_spring_damper\""));
        }
    }
    for n in &names {
        let b = format!("boundaries.{n}");
        if get_s(case, &format!("{b}.compressible_bc")) == "fixed" {
            if get_f(case, &format!("{b}.pressure_value")) <= 0.0 && !replaces(case, n, "pressure_expression") {
                out.push(diag(
                    &format!("{b}.pressure_value"),
                    "a fixed compressible state needs a positive static pressure_value [Pa]",
                ));
            }
            if get_f(case, &format!("{b}.density_value")) <= 0.0
                && get_f(case, &format!("{b}.temperature_value")) <= 0.0
                && !replaces(case, n, "temperature_expression")
            {
                out.push(diag(
                    &format!("{b}.density_value"),
                    "a fixed compressible state needs density_value > 0, or a positive temperature_value to derive it",
                ));
            }
        }
        check_characteristic(case, &b, &mut out);
        if get_s(case, &format!("{b}.turbulence")) != "auto" {
            out.push(diag(
                &format!("{b}.turbulence"),
                "turbulence roles do not apply to the compressible solver",
            ));
        }
        for c in ["x", "y", "z"] {
            let p = format!("{b}.velocity_expression_{c}");
            if !get_s(case, &p).trim().is_empty() && get_s(case, &format!("{b}.compressible_bc")) != "fixed" {
                out.push(diag(
                    &p,
                    "velocity expressions are not used by the compressible solver: use compressible_bc = \"fixed\" with velocity_value",
                ));
            }
        }
    }
    for r in case.tree.names("reports").unwrap_or_default() {
        let ty = get_s(case, &format!("reports.{r}.type"));
        if matches!(
            ty.as_str(),
            "force" | "moment" | "force_coefficient" | "heat_flow" | "y_plus"
        ) {
            out.push(diag(
                &format!("reports.{r}.type"),
                format!("report type '{ty}' is not available with the compressible solver (use mass_flow, area/volume averages, probes or expressions)"),
            ));
        }
    }
    out
}

/// Validation of the characteristic boundary conditions of one patch (ADR 0006).
fn check_characteristic(case: &Case, b: &str, out: &mut Vec<Diagnostic>) {
    let bc = get_s(case, &format!("{b}.compressible_bc"));
    let positive = |key: &str, what: &str, out: &mut Vec<Diagnostic>| {
        let p = format!("{b}.{key}");
        let over_time = replaces(
            case,
            b.trim_start_matches("boundaries."),
            &key.replace("_value", "_expression"),
        );
        if !over_time && get_f(case, &p).partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            out.push(diag(&p, format!("{bc} needs a positive {what} ({key})")));
        }
    };
    match bc.as_str() {
        "total_inlet" => {
            positive("total_pressure_value", "total pressure [Pa]", out);
            positive("temperature_value", "total temperature [K]", out);
            let p = format!("{b}.flow_direction");
            let d = get_v(case, &p, [0.0; 3]);
            if !get_v_ok(case, &p) {
                out.push(diag(&p, "expected 3 components [x, y, z]"));
            } else if d != [0.0; 3] && !(vec3::norm(d) > 0.0 && vec3::norm(d).is_finite()) {
                out.push(diag(&p, "flow_direction must have a finite non-zero length"));
            }
        }
        "pressure_outlet" => positive("pressure_value", "static pressure [Pa]", out),
        "mass_flow" => positive("temperature_value", "total temperature [K]", out),
        "nonreflecting" => {
            positive("pressure_value", "target static pressure [Pa]", out);
            let p = format!("{b}.reflection_value");
            let s = get_f(case, &p);
            if !(0.0..=1.0).contains(&s) {
                out.push(diag(&p, format!("reflection_value must lie in [0, 1], got {s}")));
            }
        }
        "impedance" => {
            positive("pressure_value", "ambient static pressure [Pa]", out);
            let p = format!("{b}.impedance_value");
            let z = get_f(case, &p);
            if !(z.is_finite() && z >= 0.0) {
                out.push(diag(
                    &p,
                    format!("impedance needs a specific acoustic impedance impedance_value >= 0 [Pa s/m], got {z}"),
                ));
            }
        }
        "mass_spring_damper" => {
            positive("pressure_value", "ambient static pressure [Pa]", out);
            let w = msd_wall(case, b);
            for (key, x) in [("wall_mass", w.m), ("wall_stiffness", w.k), ("wall_damping", w.r)] {
                if !(x.is_finite() && x >= 0.0) {
                    out.push(diag(
                        &format!("{b}.{key}"),
                        format!("{key} must be finite and >= 0, got {x}"),
                    ));
                }
            }
            if w.m == 0.0 && w.k == 0.0 && w.r == 0.0 {
                out.push(diag(
                    &format!("{b}.compressible_bc"),
                    "mass_spring_damper needs at least one of wall_mass, wall_stiffness and wall_damping",
                ));
            }
            crate::sponge_opts::check_frame(
                case,
                &format!("{b}.wall_frame"),
                &format!("{b}.compressible_bc"),
                "a mass_spring_damper wall is not available on a moving mesh (dynamic_mesh) with wall_frame = \"static\"; wall_frame = \"mesh\" fixes it to the moving face, and impedance needs no frame",
                out,
            );
        }
        "farfield" => {
            positive("pressure_value", "free-stream static pressure [Pa]", out);
            positive("temperature_value", "free-stream static temperature [K]", out);
            let p = format!("{b}.mach_value");
            if get_f(case, &p).partial_cmp(&0.0) == Some(std::cmp::Ordering::Less) {
                out.push(diag(&p, "mach_value must be >= 0"));
            }
        }
        _ => {}
    }
}

/// Per patch, whether it turns with an MRF zone behind it (ADR 1531 D2): the slip walls, also those that `auto` or no section
/// leaves to the kind of the patch ([`CompressibleSolver::new`]), but not the two patches of a mixing plane or the sides of a
/// periodic pair.
pub(crate) fn turning_patches(case: &Case, geom: &FvGeometry) -> Vec<bool> {
    let plane = crate::mixing_run::enabled(case);
    let on_plane = |n: &str| {
        plane
            && ["upstream_patch", "downstream_patch"]
                .iter()
                .any(|k| get_s(case, &format!("mixing_plane.{k}")) == n)
    };
    let named = case.tree.names("boundaries").unwrap_or_default();
    let slip = |p: &rcfd_mesh::Patch| {
        let bc = if named.contains(&p.name) {
            get_s(case, &format!("boundaries.{}.compressible_bc", p.name))
        } else {
            "auto".into()
        };
        p.kind != PatchKind::Cyclic && (bc == "slip" || bc == "auto" && p.kind != PatchKind::Outlet)
    };
    let patches = geom.mesh.patches().iter();
    patches.map(|p| slip(p) && !on_plane(&p.name)).collect()
}

/// What a mesh with periodic patches cannot be combined with on the compressible solver (F-1424, ADR 1540 D5); empty on a mesh
/// without any.
fn check_seams(case: &Case, geom: &FvGeometry) -> Vec<Diagnostic> {
    let sides: Vec<&rcfd_mesh::Patch> = geom
        .mesh
        .patches()
        .iter()
        .filter(|p| p.kind == PatchKind::Cyclic)
        .collect();
    let mut out = Vec::new();
    if sides.is_empty() {
        return out;
    }
    for p in &sides {
        if p.rotation.is_none() || p.periodic_with.is_none() {
            out.push(diag(
                "mesh",
                format!(
                    "patch '{}' is periodic without a rotation; the compressible solver takes rotationally periodic pairs only",
                    p.name
                ),
            ));
        }
    }
    let seam = |n: &str| sides.iter().any(|p| p.name == n);
    if crate::dynmesh::enabled(case) {
        out.push(diag(
            "dynamic_mesh.enabled",
            "the compressible solver has no moving meshes with rotationally periodic patches",
        ));
    }
    if crate::mixing_run::enabled(case) {
        for key in ["mixing_plane.upstream_patch", "mixing_plane.downstream_patch"] {
            let n = get_s(case, key);
            if seam(&n) {
                out.push(diag(
                    key,
                    format!("patch '{n}' is a side of a rotationally periodic pair and cannot be a side of the mixing plane"),
                ));
            }
        }
    }
    for n in case.tree.names("boundaries").unwrap_or_default() {
        let key = format!("boundaries.{n}.compressible_bc");
        let bc = get_s(case, &key);
        if seam(&n) && bc != "auto" {
            out.push(diag(
                &key,
                format!("patch '{n}' is a side of a rotationally periodic pair and takes no condition: leave compressible_bc at \"auto\""),
            ));
        } else if bc == "mass_spring_damper" {
            out.push(diag(
                &key,
                "a mass_spring_damper wall is not available on a mesh with rotationally periodic patches",
            ));
        }
        let key = format!("boundaries.{n}.sponge_form");
        if get_s(case, &key) != "none" {
            out.push(diag(
                &key,
                "a sponge layer is not available on a mesh with rotationally periodic patches",
            ));
        }
    }
    out
}

/// The wall of `compressible_bc = "mass_spring_damper"` on the boundary `b` (ADR 0243, ADR 1429 D2).
fn msd_wall(case: &Case, b: &str) -> MsdWall {
    let f = |key: &str| get_f(case, &format!("{b}.{key}"));
    MsdWall {
        p: f("pressure_value"),
        r: f("wall_damping"),
        m: f("wall_mass"),
        k: f("wall_stiffness"),
    }
}

/// The expressions of `compressible.initial.mode = "expression"` (ADR 1429 D5): density, pressure and the velocity
/// components, `None` where the left state holds.
struct InitialField([Option<Compiled>; 5]);

impl InitialField {
    /// `None` for the other modes; located errors for an expression that does not compile to its dimension or that stands
    /// beside another mode.
    fn compile(case: &Case) -> Result<Option<Self>, Vec<Diagnostic>> {
        let on = get_s(case, "compressible.initial.mode") == "expression";
        let mut ctx = crate::exprs::constants_context(case);
        for n in ["x", "y", "z"] {
            ctx.add_var(n, Dimension::LENGTH);
        }
        let mut errs = Vec::new();
        let field = [
            ("density_expression", Dimension::DENSITY),
            ("pressure_expression", Dimension::PRESSURE),
            ("velocity_expression_x", Dimension::VELOCITY),
            ("velocity_expression_y", Dimension::VELOCITY),
            ("velocity_expression_z", Dimension::VELOCITY),
        ]
        .map(|(key, dim)| {
            let p = format!("compressible.initial.{key}");
            if !on {
                if !get_s(case, &p).trim().is_empty() {
                    errs.push(diag(
                        &p,
                        format!("{key} needs compressible.initial.mode = \"expression\""),
                    ));
                }
                return None;
            }
            crate::exprs::compile_bc(case, &p, dim, &ctx).unwrap_or_else(|e| {
                errs.extend(e);
                None
            })
        });
        match (errs.is_empty(), on) {
            (false, _) => Err(errs),
            (true, true) => Ok(Some(Self(field))),
            (true, false) => Ok(None),
        }
    }

    /// The state at `x`.
    fn at(&self, left: &Prim, x: Vec3) -> Prim {
        let v = |i: usize, default: f64| self.0[i].as_ref().map_or(default, |e| e.eval(&x));
        Prim {
            rho: v(0, left.rho),
            p: v(1, left.p),
            u: [v(2, left.u[0]), v(3, left.u[1]), v(4, left.u[2])],
        }
    }
}

/// Mean outward unit normal of a patch.
pub(crate) fn patch_normal(geom: &FvGeometry, patch: &str) -> Vec3 {
    let mesh = &geom.mesh;
    let sf = mesh.face_area_vectors();
    let mut sum = [0.0; 3];
    if let Some(p) = mesh.patches().iter().find(|p| p.name == patch) {
        for f in p.faces() {
            sum = vec3::add(sum, sf[f]);
        }
    }
    let n = vec3::norm(sum);
    if n > 0.0 {
        vec3::scale(sum, 1.0 / n)
    } else {
        [1.0, 0.0, 0.0]
    }
}

/// Characteristic boundary condition of a patch, if `compressible_bc` selects one.
fn characteristic_bc(case: &Case, geom: &FvGeometry, patch: &str) -> Option<CompBc> {
    let b = format!("boundaries.{patch}");
    let r = get_f(case, "compressible.gas_constant");
    let gamma = get_f(case, "compressible.gamma");
    let p = get_f(case, &format!("{b}.pressure_value"));
    Some(match get_s(case, &format!("{b}.compressible_bc")).as_str() {
        "total_inlet" => {
            let d = get_v(case, &format!("{b}.flow_direction"), [0.0; 3]);
            let dir = if vec3::norm(d) > 0.0 {
                vec3::scale(d, 1.0 / vec3::norm(d))
            } else {
                vec3::scale(patch_normal(geom, patch), -1.0)
            };
            CompBc::TotalInlet(TotalInlet {
                p0: get_f(case, &format!("{b}.total_pressure_value")),
                t0: get_f(case, &format!("{b}.temperature_value")),
                r_gas: r,
                dir,
            })
        }
        "pressure_outlet" => CompBc::PressureOutlet { p },
        "nonreflecting" => CompBc::NonReflecting {
            p,
            sigma: get_f(case, &format!("{b}.reflection_value")),
        },
        "impedance" => CompBc::Impedance {
            p,
            z: get_f(case, &format!("{b}.impedance_value")),
        },
        "farfield" => {
            let t = get_f(case, &format!("{b}.temperature_value"));
            let m = get_f(case, &format!("{b}.mach_value"));
            let ang = get_f(case, &format!("{b}.flow_angle")).to_radians();
            CompBc::FarField(free_stream(gamma, r, p, t, m, ang))
        }
        // the flux is set by the values over time, which know the area of the patch (ADR 1671 D3)
        "mass_flow" => CompBc::MassFlow(MassFlowInlet {
            flux: 0.0,
            t0: get_f(case, &format!("{b}.temperature_value")),
            r_gas: r,
        }),
        _ => return None,
    })
}

/// The state of a free stream with Mach number `m` at the angle `ang` [rad] in the x-y plane.
pub(crate) fn free_stream(gamma: f64, r: f64, p: f64, t: f64, m: f64, ang: f64) -> Prim {
    let a = (gamma * r * t).sqrt();
    Prim {
        rho: p / (r * t),
        u: [m * a * ang.cos(), m * a * ang.sin(), 0.0],
        p,
    }
}

pub(crate) fn get_v_ok(case: &Case, path: &str) -> bool {
    case.tree
        .get(path)
        .ok()
        .and_then(|v| v.as_array().map(|a| a.is_empty() || a.len() == 3))
        .unwrap_or(true)
}

/// The largest relative changes of density and pressure from `before` to `after`; `None` where a density or a pressure is not
/// finite and positive.
fn largest_changes(gas: Gas, after: &[Cons], before: &[Cons]) -> Option<(f64, f64)> {
    let changes = map_indexed(after.len(), |c| {
        let (a, b) = (&after[c], &before[c]);
        let (pa, pb) = (to_prim(gas, a), to_prim(gas, b));
        (pa.rho.is_finite() && pa.p.is_finite() && pa.rho > 0.0 && pa.p > 0.0)
            .then(|| ((a[0] - b[0]).abs() / b[0], (pa.p - pb.p).abs() / pb.p))
    });
    changes
        .into_iter()
        .try_fold((0.0, 0.0), |(rho, p): (f64, f64), change| {
            let (r, q) = change?;
            Some((rho.max(r), p.max(q)))
        })
}

/// Outcome of one compressible step.
pub(crate) struct Advance {
    /// Largest relative density change in the step.
    pub res_rho: f64,
    /// Largest relative pressure change in the step.
    pub res_p: f64,
    /// Relative change of the total mass since the start.
    pub mass_drift: f64,
    /// Step size taken.
    pub dt: f64,
    /// Failure message (non-positive state, ...).
    pub error: Option<String>,
}

/// Runtime state of a compressible simulation.
pub(crate) struct CompState {
    /// Solver.
    pub solver: CompressibleSolver,
    /// Specific gas constant.
    pub r_gas: f64,
    /// Cell velocity (shadow field refreshed after each step).
    pub u: VectorField,
    /// Static pressure (shadow field).
    pub p: ScalarField,
    /// Mass flux `rho u . S` through every face (boundary faces from the adjacent cell).
    pub phi: Vec<f64>,
    /// March to a steady state.
    pub steady: bool,
    /// Steady-mode tolerance on the relative density change.
    pub tol: f64,
    mass0: f64,
    /// Boundary values over time (F-1588, ADR 1671).
    values: CompValues,
}

impl CompState {
    /// Build the solver from the case on `geom`.
    pub fn new(case: &Case, geom: &Arc<FvGeometry>) -> Result<Self, Vec<Diagnostic>> {
        let gamma = get_f(case, "compressible.gamma");
        let riemann = get_s(case, "compressible.initial.mode") == "riemann";
        let (left, right) = (state_of(case, "left"), state_of(case, "right"));
        let axis = match get_s(case, "compressible.initial.split_axis").as_str() {
            "y" => 1,
            "z" => 2,
            _ => 0,
        };
        let split = get_f(case, "compressible.initial.split_position");
        let field = InitialField::compile(case)?;
        let init = move |x: Vec3| match &field {
            Some(f) => f.at(&left, x),
            None if riemann && x[axis] >= split => right,
            None => left,
        };
        let mut solver = CompressibleSolver::new((**geom).clone(), Gas { gamma }, settings_of(case), init)
            .map_err(|e| vec![diag("compressible.initial", e.to_string())])?;
        // F-1424 (ADR 1540 D4): a rotationally periodic pair of the mesh is coupled
        let errs = check_seams(case, geom);
        if !errs.is_empty() {
            return Err(errs);
        }
        if geom.coupled_face.contains(&true) {
            solver
                .couple_rotational_pairs()
                .map_err(|e| vec![diag("mesh", e.to_string())])?;
        }
        for n in case.tree.names("boundaries").unwrap_or_default() {
            let b = format!("boundaries.{n}");
            let kind = get_s(case, &format!("{b}.compressible_bc"));
            if kind == "mass_spring_damper" && geom.mesh.patches().iter().any(|p| p.name == n) {
                solver
                    .set_msd_wall(&n, Some(msd_wall(case, &b)))
                    .map_err(|e| vec![diag(&format!("{b}.compressible_bc"), e.to_string())])?;
                // on a moving mesh every wall has this frame (check), elsewhere it changes nothing
                if get_s(case, &format!("{b}.wall_frame")) == "mesh" {
                    solver.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
                }
            }
            let bc = match kind.as_str() {
                "slip" => CompBc::Slip,
                "extrapolate" => CompBc::Extrapolate,
                "fixed" => CompBc::Fixed(boundary_state(case, &n)),
                _ => match characteristic_bc(case, geom, &n) {
                    Some(bc) => bc,
                    None => continue,
                },
            };
            // unknown patch names are reported by the caller
            let _ = solver.set_bc(&n, bc);
        }
        // after the walls: a wall is not set on a solver with a sponge (ADR 1429 D4)
        if let Some(sponge) = crate::sponge_opts::build(case, geom, solver.gas)? {
            solver
                .set_sponge_with_walls(sponge)
                .map_err(|e| vec![diag("boundaries", e.to_string())])?;
            solver.set_sponge_frame(crate::sponge_opts::frame(
                case,
                &case.tree.names("boundaries").unwrap_or_default(),
            ));
        }
        // F-1413 (ADR 1531 D2): the MRF zones, after the conditions of the patches, which say what turns
        let turning = turning_patches(case, geom);
        let zones = crate::sources::compressible_zones(case, geom, &turning)?;
        solver
            .set_rotating_zones(&zones, &turning)
            .map_err(|e| vec![diag("sources", e.to_string())])?;
        let n = geom.n_cells();
        let mut st = CompState {
            r_gas: get_f(case, "compressible.gas_constant"),
            u: VectorField::uniform("U", geom, [0.0; 3]),
            p: ScalarField::uniform("p", geom, 0.0),
            phi: vec![0.0; geom.mesh.n_faces()],
            steady: get_s(case, "compressible.mode") == "steady",
            tol: get_f(case, "compressible.steady_tolerance"),
            mass0: 0.0,
            values: CompValues::new(case, geom, |n| {
                match get_s(case, &format!("boundaries.{n}.compressible_bc")).as_str() {
                    "fixed" => Some(CompBc::Fixed(boundary_state(case, n))),
                    _ => characteristic_bc(case, geom, n),
                }
            })?,
            solver,
        };
        let _ = n;
        if st.steady {
            st.values
                .set(&mut st.solver, 0.0)
                .map_err(|e| vec![diag("boundaries", e)])?;
        }
        st.mass0 = st.solver.totals()[0];
        st.refresh();
        Ok(st)
    }

    /// Update the shadow fields and the face mass flux from the conserved state.
    pub fn refresh(&mut self) {
        let prim = self.solver.primitives();
        each_entry(&mut self.u.values, |i, u| *u = prim[i].u);
        each_entry(&mut self.p.values, |i, p| *p = prim[i].p);
        let g = &self.solver.geom;
        let mesh = &g.mesh;
        let (own, nei) = (mesh.owner(), mesh.neighbour());
        let sf = mesh.face_area_vectors();
        each_entry(&mut self.phi, |f, phi| {
            let mf = |p: &Prim| p.rho * vec3::dot(p.u, sf[f]);
            *phi = if g.empty[f] {
                0.0
            } else if f < g.n_internal {
                0.5 * (mf(&prim[own[f]]) + mf(&prim[nei[f]]))
            } else {
                mf(&prim[own[f]])
            };
        });
        // F-1424 (ADR 1540 D6): a face of a periodic pair takes the mean of its two cells, as an inner face does
        for ((p, map), r) in mesh.patches().iter().zip(&g.periodic_partner).zip(&g.periodic_rot) {
            let (Some(map), Some(r)) = (map, r) else { continue };
            for (f, &partner) in p.faces().zip(map).filter(|(f, _)| !g.empty[*f]) {
                let q = &prim[own[partner]];
                self.phi[f] = 0.5 * (self.phi[f] + q.rho * vec3::dot(rotate(r, q.u), sf[f]));
            }
        }
    }

    /// The boundary values at the middle of the step `dt` from now (ADR 1671 D2); those of a steady run stay. The end of the step
    /// is asked for first, so that no step reaches beyond a table.
    fn set_values(&mut self, dt: f64) -> Result<(), String> {
        if self.steady {
            return Ok(());
        }
        let t = self.solver.time;
        self.values.set(&mut self.solver, t + dt)?;
        self.values.set(&mut self.solver, t + 0.5 * dt)
    }

    /// Advance one CFL-limited step, clipped to `t_end` for transient runs.
    pub fn advance(&mut self, t_end: Option<f64>) -> Advance {
        let gas = self.solver.gas;
        let before = self.solver.u.clone();
        let mut dt = self.solver.max_dt();
        if let Some(te) = t_end {
            dt = dt.min((te - self.solver.time).max(1e-300));
        }
        let fail = |msg: String, dt: f64| Advance {
            res_rho: f64::NAN,
            res_p: f64::NAN,
            mass_drift: f64::NAN,
            dt,
            error: Some(msg),
        };
        if !(dt.is_finite() && dt > 0.0) {
            return fail(format!("the stable time step is not positive and finite ({dt})"), dt);
        }
        if let Err(e) = self.set_values(dt) {
            return fail(e, dt);
        }
        if let Err(e) = self.solver.step(dt) {
            return fail(e.to_string(), dt);
        }
        let Some((res_rho, res_p)) = largest_changes(gas, &self.solver.u, &before) else {
            return fail(
                "non-positive or non-finite density / pressure after the step".into(),
                dt,
            );
        };
        let mass = self.solver.totals()[0];
        Advance {
            res_rho,
            res_p,
            mass_drift: (mass - self.mass0).abs() / self.mass0,
            dt,
            error: None,
        }
    }

    /// [`Self::advance`] on a moving mesh (F-259, ADR 0191 W4): the step `dt` of the current mesh (the mesh-speed step with
    /// `[dynamic_mesh.compressible] time_step = "mesh_speed"`, ADR 0257 D4), clipped as there; the ALE
    /// step to the mesh of `dm` at the end of the step; the step's changes before a layer event; the layer event of a layered
    /// piston; the shadow fields rebuilt when the cell count changed. `Err` is a failure of the mesh motion, already worded
    /// as the run's `dynamic_mesh:` message; a failure of the solver is the `error` of the result, as in [`Self::advance`].
    pub fn advance_moving(&mut self, t_end: Option<f64>, dm: &mut DynMesh) -> Result<Advance, String> {
        let gas = self.solver.gas;
        let before = self.solver.u.clone();
        // ADR 0257 D4: the mesh-speed step of ADR 0207 M1 and M2 only when the case asks for it
        let mut dt = if dm.mesh_speed_step() {
            self.solver.max_dt_ale()
        } else {
            self.solver.max_dt()
        };
        if let Some(te) = t_end {
            dt = dt.min((te - self.solver.time).max(1e-300));
        }
        let fail = |msg: String, dt: f64| Advance {
            res_rho: f64::NAN,
            res_p: f64::NAN,
            mass_drift: f64::NAN,
            dt,
            error: Some(msg),
        };
        if !(dt.is_finite() && dt > 0.0) {
            return Ok(fail(
                format!("the stable time step is not positive and finite ({dt})"),
                dt,
            ));
        }
        if let Err(e) = self.set_values(dt) {
            return Ok(fail(e, dt));
        }
        let (step, t_new) = (self.solver.steps + 1, self.solver.time + dt);
        let moved = |e: String| crate::dynmesh::failure_message(step, t_new, &e);
        let geom = dm.compressible_geometry(t_new).map_err(moved)?;
        if self.solver.msd_start_open() {
            // F-1378 (ADR 1469 DR2, DR3): the velocity of the faces at the start of the step, from the motion within the step;
            // a jump of the mesh to its place at that time takes the plates with it
            let t = self.solver.time;
            let (at, mid) = (
                dm.compressible_geometry(t).map_err(moved)?,
                dm.compressible_geometry(t + 0.5 * dt).map_err(moved)?,
            );
            let centres = [&self.solver.geom, &at, &mid, &geom].map(|g| g.mesh.face_centres());
            let w: Vec<[f64; 3]> = (geom.n_internal..geom.mesh.n_faces())
                .map(|f| {
                    let [stands, at, mid, end] = centres.map(|c| c[f]);
                    std::array::from_fn(|k| (4.0 * mid[k] - 2.0 * at[k] - stands[k] - end[k]) / dt)
                })
                .collect();
            if let Err(e) = self.solver.set_msd_start_velocity(&w) {
                return Ok(fail(e.to_string(), dt));
            }
        }
        if let Err(e) = self.solver.step_ale(geom, dt) {
            return Ok(fail(e.to_string(), dt));
        }
        let Some((res_rho, res_p)) = largest_changes(gas, &self.solver.u, &before) else {
            return Ok(fail(
                "non-positive or non-finite density / pressure after the step".into(),
                dt,
            ));
        };
        if let Some((g, u)) = dm.layer_event(&self.solver).map_err(moved)? {
            self.solver.replace_mesh(g, u).map_err(|e| moved(e.to_string()))?;
        }
        let g = &self.solver.geom;
        if self.u.values.len() != g.n_cells() {
            self.u = VectorField::uniform("U", g, [0.0; 3]);
            self.p = ScalarField::uniform("p", g, 0.0);
        }
        if self.phi.len() != g.mesh.n_faces() {
            self.phi = vec![0.0; g.mesh.n_faces()];
        }
        let mass = self.solver.totals()[0];
        Ok(Advance {
            res_rho,
            res_p,
            mass_drift: (mass - self.mass0).abs() / self.mass0,
            dt,
            error: None,
        })
    }

    /// Named cell field (`rho`, `p`, `T`, `mach`), if it is one of the compressible ones.
    pub fn field(&self, name: &str) -> Option<Vec<f64>> {
        let gas = self.solver.gas;
        let prim = self.solver.primitives();
        Some(match name {
            "rho" => prim.iter().map(|p| p.rho).collect(),
            "T" => prim.iter().map(|p| p.p / (p.rho * self.r_gas)).collect(),
            "mach" => prim.iter().map(|p| vec3::norm(p.u) / p.sound_speed(gas)).collect(),
            _ => return None,
        })
    }
}
