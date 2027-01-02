//! What the set-up refuses from the case alone, in one list (F-1832, ADR 1888): which solver runs, and the settings that it or
//! the physics beside it do not take. A refusal that needs the mesh or a built object stays where that object is built.

use crate::case::{Case, Diagnostic};
use crate::sim::{get_b, get_f, get_s, get_v};
use crate::{
    cht, comp, consistent_opts, dynmesh, init, lumped, mixing_run, particles, radiation, rheology, sources, stats,
    timectl, turb, vd, vof,
};
use rcfd_core::vec3;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::pimple::ConsistentContext;

/// Said after refusals (ADR 1888, point 5).
pub const MORE: &str =
    "the later checks have not run: when this is repaired, they may refuse more settings that are not named here";

/// The solver that the set-up builds for a case.
#[derive(Clone, Copy, PartialEq)]
enum Solver {
    Compressible,
    Gas,
    Vof,
    Coupled,
    Steady,
    Transient,
}

/// A refusal and the other settings it rests on: it says nothing new when one of them is refused itself.
struct Refusal {
    what: Diagnostic,
    rests: Vec<String>,
}

#[derive(Default)]
struct List(Vec<Refusal>);

impl List {
    fn add(&mut self, path: &str, message: impl Into<String>, rests: &[&str]) {
        let what = Diagnostic {
            path: path.into(),
            line: None,
            message: message.into(),
        };
        self.add_all(vec![what], rests);
    }

    fn add_all(&mut self, all: Vec<Diagnostic>, rests: &[&str]) {
        let rests: Vec<String> = rests.iter().map(|r| r.to_string()).collect();
        self.0.extend(all.into_iter().map(|what| Refusal {
            what,
            rests: rests.clone(),
        }));
    }

    /// `found` and behind it the refusals that are news beside it.
    fn behind(self, mut found: Vec<Diagnostic>) -> Vec<Diagnostic> {
        for r in self.0 {
            let named = |key: &str| {
                let below = |p: &str| {
                    p.strip_prefix(key)
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
                };
                found.iter().any(|d| below(&d.path))
            };
            if !found.iter().any(|d| d.path == r.what.path) && !r.rests.iter().any(|k| named(k)) {
                found.push(r.what);
            }
        }
        found
    }
}

/// The facts of a case that the refusals ask for, as the set-up finds them.
struct Facts {
    solver: Solver,
    /// The setting that selects the solver.
    selects: &'static str,
    algorithm: String,
    fractional: bool,
    energy: bool,
    turbulence: bool,
    conjugate: bool,
    frozen: bool,
    components: bool,
    moving: bool,
}

impl Facts {
    fn of(case: &Case) -> Facts {
        let algorithm = get_s(case, "solver.algorithm");
        let steady = matches!(algorithm.as_str(), "simple" | "simplec");
        let (solver, selects) = if comp::enabled(case) {
            (Solver::Compressible, "solver.algorithm")
        } else if vd::enabled(case) {
            (Solver::Gas, "fluid.density")
        } else if vof::enabled(case) {
            (Solver::Vof, "multiphase.enabled")
        } else if algorithm == "coupled" {
            (Solver::Coupled, "solver.algorithm")
        } else if steady {
            (Solver::Steady, "solver.algorithm")
        } else {
            (Solver::Transient, "solver.algorithm")
        };
        let gas = vd::enabled(case);
        let of_constant_density = solver != Solver::Compressible && !gas;
        let conjugate = of_constant_density && cht::enabled(case);
        Facts {
            fractional: get_s(case, "solver.time_advance") == "fractional_step",
            energy: get_b(case, "energy.enabled") && of_constant_density,
            turbulence: turb::enabled(case) && !gas,
            conjugate,
            frozen: conjugate && cht::frozen(case),
            components: of_constant_density && lumped::enabled(case),
            moving: dynmesh::enabled(case) && !crate::sim::has_mesh_sliding(case),
            solver,
            selects,
            algorithm,
        }
    }

    fn steady_algorithm(&self) -> bool {
        matches!(self.algorithm.as_str(), "simple" | "simplec")
    }
}

/// `found`, then what the set-up refuses from the case alone. `udfs` are the names of the loaded user functions.
pub(crate) fn of_set_up(case: &Case, udfs: &[String], found: Vec<Diagnostic>) -> Vec<Diagnostic> {
    moved(case, &Facts::of(case), udfs).behind(found)
}

/// `found`, the refusals of a stage that ended, then those of the later stages that read the case only. Nothing is added to an
/// empty list, or for a case that another command runs or that has a mesh of its own way.
pub fn with_rest(case: &Case, found: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let elsewhere =
        crate::solid_coupled::present(case) || crate::cosim_case::present(case) || crate::sim::has_mesh_overset(case);
    if found.is_empty() || elsewhere {
        return found;
    }
    let mut udfs = case.tree.names("udf").unwrap_or_default();
    udfs.sort();
    let facts = Facts::of(case);
    let found = moved(case, &facts, &udfs).behind(found);
    asked(case, &facts).behind(found)
}

/// The refusals that stand here only.
fn moved(case: &Case, f: &Facts, udfs: &[String]) -> List {
    let mut out = List::default();
    limits(case, &mut out);
    solver_options(case, f, &mut out);
    user_functions(case, f, udfs, &mut out);
    if stats::enabled(case) && f.solver != Solver::Transient {
        out.add(
            "statistics.enabled",
            "statistics are collected by the transient incompressible algorithms (piso, pimple)",
            &[f.selects],
        );
    }
    if let Some(n) = udfs.iter().find(|n| get_b(case, &format!("udf.{n}.viscosity"))) {
        if rheology::enabled(case) {
            out.add(
                &format!("udf.{n}.viscosity"),
                "a user-function viscosity cannot be combined with rheology.model / rheology.shift",
                &["rheology.model"],
            );
        }
    }
    if matches!(f.solver, Solver::Compressible | Solver::Gas | Solver::Vof) && !udfs.is_empty() {
        out.add(
            "udf",
            "user functions are not supported by the compressible solver",
            &[f.selects],
        );
    }
    if f.algorithm == "coupled" {
        coupled(case, f, udfs, &mut out);
    }
    moving_mesh(case, f, &mut out);
    time_step(case, f, &mut out);
    let method = init::method(case);
    if method != "uniform" && f.solver != Solver::Steady {
        out.add(
            "initial.method",
            format!("initial.method = \"{method}\" is available with the steady algorithms simple and simplec"),
            &[f.selects],
        );
    }
    particles_and_planes(case, f, &mut out);
    out
}

fn limits(case: &Case, out: &mut List) {
    for k in ["temperature", "scalar"] {
        let at = |x: &str| format!("limits.{k}.{x}");
        let (min, max) = (get_f(case, &at("min")), get_f(case, &at("max")));
        if get_b(case, &at("enabled")) && min >= max {
            out.add(&at("min"), format!("min {min} must be below max {max}"), &[]);
        }
    }
    if get_b(case, "limits.temperature.enabled") && !get_b(case, "energy.enabled") {
        out.add(
            "limits.temperature.enabled",
            "needs energy.enabled = true",
            &["energy.enabled"],
        );
    }
}

/// Settings of `[solver]` that only some of the solvers read.
fn solver_options(case: &Case, f: &Facts, out: &mut List) {
    // ADR 1615, ADR 1692
    for (key, value) in [("solver.residual_norm", "speed"), ("solver.coupled_schur", "row_sum")] {
        if get_s(case, key) == value && f.solver != Solver::Coupled {
            out.add(
                key,
                format!("\"{value}\" acts on the incompressible constant-density solver with solver.algorithm = \"coupled\"; this case does not run it"),
                &[f.selects],
            );
        }
    }
    let steady = f.solver == Solver::Steady;
    if steady
        && get_f(case, "solver.bulk_velocity") != 0.0
        && vec3::norm(get_v(case, "solver.bulk_direction", [1.0, 0.0, 0.0])) == 0.0
    {
        out.add(
            "solver.bulk_direction",
            "the direction of the bulk velocity must not be zero",
            &["solver.bulk_velocity"],
        );
    }
    let controlled = matches!(get_s(case, "solver.pseudo_control").as_str(), "ser" | "ser2");
    let pseudo = matches!(
        get_s(case, "solver.pseudo_mode").as_str(),
        "auto" | "local" | "physical"
    );
    if steady && controlled && !pseudo {
        out.add(
            "solver.pseudo_control",
            "the pseudo-time-step controller needs solver.pseudo_mode = \"auto\", \"local\" or \"physical\"",
            &["solver.pseudo_mode"],
        );
    }
    let limits = matches!(f.solver, Solver::Steady | Solver::Gas) || (f.solver == Solver::Transient && !f.fractional);
    if get_s(case, "solver.linear_upwind_limiter") != "none"
        && !(limits && crate::sim::solver_conv_scheme(case) == ConvScheme::LinearUpwind)
    {
        out.add(
            "solver.linear_upwind_limiter",
            "the limiter applies only to solver.convection = \"linear_upwind\" with solver.algorithm = \"simple\", \"simplec\", \"piso\" or \"pimple\" (constant density, not with solver.time_advance = \"fractional_step\"; or a gas of variable density)",
            &[f.selects, "solver.convection", "solver.time_advance"],
        );
    }
    if get_s(case, "solver.velocity_correction") != "gradient" && !steady {
        out.add(
            "solver.velocity_correction",
            "face_flux applies only to the steady incompressible solver (solver.algorithm = \"simple\" or \"simplec\", constant density)",
            &[f.selects],
        );
    }
    let alg = &f.algorithm;
    if get_s(case, crate::wall_force::KEY) == "true" && !steady {
        out.add(
            crate::wall_force::KEY,
            format!("acts on the steady incompressible solver only (solver.algorithm = \"simplec\" with constant density), not on \"{alg}\" as set up here (ADR 1539)"),
            &[f.selects],
        );
    }
    let compensates = steady || (f.solver == Solver::Gas && alg != "pimple");
    if get_b(case, "solver.simplec_boundary_compensation") && !compensates {
        out.add(
            "solver.simplec_boundary_compensation",
            "the boundary compensation applies only to the steady solvers of constant and of variable density (solver.algorithm = \"simplec\")",
            &[f.selects, "solver.algorithm"],
        );
    }
}

fn user_functions(case: &Case, f: &Facts, udfs: &[String], out: &mut List) {
    let flagged = |flag: &str| {
        let on = |n: &&String| get_b(case, &format!("udf.{n}.{flag}"));
        udfs.iter().find(on).map(|n| format!("udf.{n}.{flag}"))
    };
    for (role, flag) in [
        ("a momentum source", "momentum_source"),
        ("a viscosity", "viscosity"),
        ("a conductivity", "conductivity"),
        ("an energy source", "energy_source"),
    ] {
        if let Some(path) = flagged(flag).filter(|_| !f.steady_algorithm()) {
            let why = format!("a user function can supply {role} only in steady SIMPLE/SIMPLEC runs");
            out.add(&path, why, &["solver.algorithm"]);
        }
    }
    let of_scalar = |n: &String| udfs.contains(&get_s(case, &format!("scalars.{n}.source_udf")));
    let scalar = case
        .tree
        .names("scalars")
        .unwrap_or_default()
        .into_iter()
        .find(of_scalar);
    if let Some(sc) = scalar.filter(|_| !f.steady_algorithm()) {
        out.add(
            &format!("scalars.{sc}.source_udf"),
            "a user function can supply a scalar source only in steady SIMPLE/SIMPLEC runs",
            &["solver.algorithm"],
        );
    }
    for path in ["conductivity", "energy_source"].into_iter().filter_map(flagged) {
        if !get_b(case, "energy.enabled") {
            out.add(&path, "needs energy.enabled = true", &["energy.enabled"]);
        } else if f.conjugate || radiation::enabled(case) {
            out.add(
                &path,
                "cannot be combined with conjugate heat transfer or radiation in this version",
                &["solids", "solver.frozen_flow", "radiation.model"],
            );
        }
    }
    if let Some(path) = flagged("conductivity") {
        let heated = |b: &String| get_s(case, &format!("boundaries.{b}.temperature")) == "heat_flux";
        let names = case.tree.names("boundaries").unwrap_or_default();
        if let Some(b) = names.into_iter().find(heated) {
            out.add(
                &path,
                format!("cannot be combined with the heat_flux boundary '{b}' (it uses physics.conductivity)"),
                &[&format!("boundaries.{b}.temperature")],
            );
        }
    }
    if let Some(path) = flagged("initialise").filter(|_| init::method(case) != "uniform") {
        out.add(
            &path,
            "an initialise user function needs initial.method = \"uniform\"",
            &["initial.method"],
        );
    }
    if let Some(path) = flagged("viscosity").filter(|_| f.turbulence) {
        out.add(
            &path,
            "a user-function viscosity cannot be combined with a turbulence model",
            &["turbulence.model"],
        );
    }
}

/// What the coupled solver does not take.
fn coupled(case: &Case, f: &Facts, udfs: &[String], out: &mut List) {
    let acts = |n: &String| {
        ["momentum_source", "viscosity"]
            .iter()
            .any(|k| get_b(case, &format!("udf.{n}.{k}")))
    };
    for (present, path, what) in [
        (f.turbulence, "turbulence.model", "a turbulence model"),
        (rheology::enabled(case), "rheology.model", "non-Newtonian rheology"),
        (udfs.iter().any(acts), "udf", "user functions"),
        (
            sources::enabled(case) && !sources::all_mrf_transient_coupled(case),
            "sources",
            "momentum sources",
        ),
        (lumped::enabled(case), "components", "lumped components"),
        (radiation::enabled(case), "radiation.model", "radiation"),
    ] {
        if present {
            out.add(
                path,
                format!("{what} is not supported by solver.algorithm = \"coupled\" (closed-domain laminar flow only)"),
                &["solver.algorithm"],
            );
        }
    }
}

fn moving_mesh(case: &Case, f: &Facts, out: &mut List) {
    let in_time = match f.solver {
        Solver::Transient => true,
        Solver::Compressible => get_s(case, "compressible.mode") != "steady",
        Solver::Gas => f.algorithm == "pimple",
        _ => false,
    };
    if !f.moving || in_time {
        return;
    }
    let why = if f.solver == Solver::Compressible {
        "a moving mesh needs compressible.mode = \"transient\" (ADR 0191)"
    } else {
        "needs a transient incompressible run (solver.algorithm = piso or pimple)"
    };
    out.add(
        "dynamic_mesh.enabled",
        why,
        &[f.selects, "solver.algorithm", "compressible.mode"],
    );
}

/// The fractional step, the adaptive number of correctors and the step-consistent face coefficient, each with its first reason.
fn time_step(case: &Case, f: &Facts, out: &mut List) {
    let transient = f.solver == Solver::Transient;
    let mut first = |path: &str, value: &str, reasons: &[(bool, &str, &str)]| {
        if let Some((_, rests, why)) = reasons.iter().find(|(on, _, _)| *on) {
            out.add(path, format!("{value} {why}"), &[rests]);
        }
    };
    if f.fractional {
        first(
            "solver.time_advance",
            "fractional_step",
            &[
                (
                    !transient || f.algorithm != "piso",
                    f.selects,
                    "needs solver.algorithm = \"piso\" (a non-iterative step has no outer iterations)",
                ),
                (
                    f.energy,
                    "energy.enabled",
                    "is not available with energy.enabled (no body-force term in the projection)",
                ),
                (
                    f.turbulence,
                    "turbulence.model",
                    "is not available with a turbulence model",
                ),
                (
                    rheology::enabled(case),
                    "rheology.model",
                    "is not available with rheology",
                ),
                (f.moving, "dynamic_mesh.enabled", "is not available with dynamic_mesh"),
                (
                    get_s(case, "solver.viscous_stress") == "full",
                    "solver.viscous_stress",
                    "is not available with solver.viscous_stress = \"full\"",
                ),
                (
                    get_s(case, "solver.time_scheme") == "bdf2_bounded",
                    "solver.time_scheme",
                    "is not available with solver.time_scheme = \"bdf2_bounded\" (use euler or bdf2)",
                ),
            ],
        );
    }
    if get_s(case, "solver.corrector_control") == "adaptive" {
        // ADR 0156 D5: a property of the incompressible PISO/PIMPLE corrector loop
        first(
            "solver.corrector_control",
            "adaptive",
            &[
                (!transient, f.selects, "needs the incompressible transient solver: solver.algorithm = \"piso\" or \"pimple\" with constant density, not VOF"),
                (f.fractional, "solver.time_advance", "is not available with solver.time_advance = \"fractional_step\" (a non-iterative step has no correctors)"),
                (f.moving, "dynamic_mesh.enabled", "is not available with dynamic_mesh (the pressure-lag estimate is not defined on a moving mesh)"),
                (
                    get_f(case, "solver.error_tolerance") > 0.0,
                    "solver.error_tolerance",
                    "is not available with solver.error_tolerance (step doubling restores the state of trial steps)",
                ),
            ],
        );
    }
    if get_b(case, "solver.rhie_chow.step_consistent") {
        // ADR 0352 T: the combinations the step-consistent face coefficient is not checked or has no effect with
        first(
            "solver.rhie_chow.step_consistent",
            "true",
            &[
                (!transient, f.selects, "needs the incompressible transient solver: solver.algorithm = \"piso\" or \"pimple\" with constant density, not VOF or compressible"),
                (f.fractional, "solver.time_advance", "is not available with solver.time_advance = \"fractional_step\" (its face coefficient is uniform, so it would change nothing; ADR 0352 D5)"),
                (f.components, "components", "is not available with lumped components (their face jumps; ADR 0352)"),
            ],
        );
    }
}

fn particles_and_planes(case: &Case, f: &Facts, out: &mut List) {
    if particles::enabled(case) {
        if f.moving {
            out.add(
                "particles.enabled",
                "particle tracking is not available with dynamic_mesh.enabled (the mesh moves under the tracker)",
                &["dynamic_mesh.enabled"],
            );
        }
        if particles::two_way(case) && !matches!(f.solver, Solver::Steady | Solver::Transient) {
            out.add(
                "particles.two_way",
                "two-way coupling is available with the simple, simplec, piso and pimple algorithms",
                &[f.selects],
            );
        }
    }
    // F-126 (ADR 1109): with mixing_plane.transient_coupled also the transient and the coupled engine
    // F-1206 (ADR 1483): with compressible.mixing_plane also the compressible one
    let takes_plane = match f.solver {
        Solver::Steady => true,
        Solver::Transient | Solver::Coupled => mixing_run::transient_coupled(case),
        Solver::Compressible => mixing_run::compressible(case),
        Solver::Gas | Solver::Vof => false,
    };
    if mixing_run::enabled(case) && !takes_plane {
        out.add(
            "mixing_plane.enabled",
            "the mixing plane is available with the steady simple and simplec algorithms",
            &[f.selects],
        );
    }
}

/// Refusals whose place is a part of the set-up that also uses the mesh. Each is asked with the facts of the mesh that lead to no
/// refusal, so the list may lack one, and holds none that the set-up would not make.
fn asked(case: &Case, f: &Facts) -> List {
    let mut out = List::default();
    let transient = f.solver == Solver::Transient;
    let plain_mesh = get_s(case, "mesh.source") != "file"
        && !crate::sim::has_mesh_sliding(case)
        && !crate::sim::has_mesh_adapt(case);
    if plain_mesh {
        out.add_all(
            crate::sim::generator_refusals(case),
            &["mesh.generator", "physics.nu", "mesh.ny", "mesh.ly"],
        );
    }
    if let Some(flags) = consistent_opts::flags(case) {
        let ctx = transient.then(|| ConsistentContext {
            fractional: f.fractional,
            non_orth_correctors: crate::sim::get_i(case, "solver.non_orthogonal_correctors").max(0) as usize,
            gradient_pressure: crate::sim::gradient_selected(case, "pressure").is_some(),
            component_diagonal: get_s(case, "solver.component_diagonal") == "corrected",
            body_force: false,
            face_jump: f.components,
            periodic_faces: false,
            moving_mesh: dynmesh::enabled(case) || crate::sim::has_mesh_sliding(case),
        });
        out.add_all(
            consistent_opts::refusals(&flags, ctx.as_ref()),
            &[
                f.selects,
                "solver.time_advance",
                "solver.non_orthogonal_correctors",
                "solver.component_diagonal",
                "components",
                "dynamic_mesh.enabled",
            ],
        );
    }
    let steady = f.solver == Solver::Steady;
    let facts = crate::sim::EquationFacts {
        flow_kernel: (steady || transient) && !f.frozen && !f.fractional,
        turbulence: f.turbulence && !f.frozen,
        electric: matches!(
            f.solver,
            Solver::Vof | Solver::Coupled | Solver::Steady | Solver::Transient
        ) && crate::electric::enabled(case),
    };
    let conv = crate::sim::solver_conv_scheme(case);
    let gradients = crate::sim::check_gradient_equations(case, conv, &facts)
        .and_then(|selected| crate::sim::check_gradient_options(case, conv, true, selected));
    out.add_all(
        gradients.err().unwrap_or_default(),
        &[
            f.selects,
            "solver.convection",
            "solver.time_advance",
            "solver.frozen_flow",
            "solver.pressure_interpolation",
            "turbulence.model",
            "turbulence.convection",
            "electric.enabled",
        ],
    );
    let weighted = crate::sim::check_pressure_interpolation(case, steady && !f.frozen, true, false);
    out.add_all(weighted.err().unwrap_or_default(), &[f.selects, "solver.frozen_flow"]);
    let (dt, end) = (get_f(case, "solver.dt"), get_f(case, "solver.end_time"));
    out.add_all(
        timectl::from_case(case, transient, true, dt, end)
            .err()
            .unwrap_or_default(),
        &[f.selects, "solver.dt", "solver.end_time", "solver.time_scheme"],
    );
    let melting =
        crate::phase_change::material(case).filter(|_| !matches!(f.solver, Solver::Compressible | Solver::Gas));
    out.add_all(melting.into_iter().collect(), &["phase_change.enabled", "physics"]);
    out
}
