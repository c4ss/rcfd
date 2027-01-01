//! A flow case coupled with a solid case (F-404, ADR 0307): the optional table `[solid]` names the solid case file, the
//! surface set of the interface, the map and the coupling; `[cosim]` of the same case names the moving wall patch and the
//! mesh motion ([`crate::cosim_case`]). [`run_coupled_file`] builds both participants from the two files and runs
//! `rcfd_fv::cosim::coupled_step` over the steps of `[transient]` of the solid case. The ordinary run path refuses a case
//! with the table. A case without it is not affected in any way.

use crate::case::{locate_line, Case, Diagnostic};
use crate::solid_case::{coupled_start, DynamicAnalysis, SolidAnalysis, SolidCase, SolidSetup};
use rcfd_core::settings::Schema;
use rcfd_core::vec3::Vec3;
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::transient::{LoadHistory, LoadTable};
use rcfd_fv::cosim::{coupled_step, CouplingSettings, Fluid, InterfaceMap, MapSettings, Participant, Structure};
use rcfd_post::solid_dynamic::DynamicSolid;
use serde_json::{json, Value};
use std::path::Path;

/// The format of the report.
pub const REPORT_FORMAT: &str = "rcfd-coupled-report";
/// The time steps of the two files may differ by this part of the step (the slack of `coupled_step`).
const STEP_SLACK: f64 = 1e-9;

/// Schema of the optional table `[solid]`.
pub fn schema() -> Schema {
    Schema::object()
        .optional()
        .doc("The solid a flow case is coupled with (F-404, ADR 0307): the solid case file, the interface, the map and the coupled iteration. It needs [cosim], which names the moving wall patch and its mesh motion. The time step and the number of steps are those of [transient] of the solid case; solver.dt must be the same. Run by the library entry rcfd_api::solid_coupled; rcfd run refuses the case. Absent = no solid")
        .field("case", Schema::string("").doc("The solid case file, relative to this case's folder; it needs a [transient] table (required)"))
        .field("surface_set", Schema::string("").doc("The surface set of the solid case that lies on the wall patch (required)"))
        .field(
            "start",
            Schema::enumeration("file", &["file", "release"])
                .doc("file: the solid starts as [transient] of its case says; release: it starts at rest in the static solution of its loads, which fall linearly to zero over the first step"),
        )
        .field(
            "mapping",
            Schema::enumeration("projection", &["projection", "bilinear_projection", "radial_basis"])
                .doc("How the displacement goes from the solid's nodes to the wall points; the forces take the transpose"),
        )
        .field(
            "support_radius",
            Schema::float(0.0).at_least(0.0).unit("m").doc("Support radius of mapping = radial_basis (required for it)"),
        )
        .field(
            "max_distance",
            Schema::float(1e-6).at_least(0.0).unit("m").doc("Largest distance of a wall point from the surface set; a point farther away is an error"),
        )
        .field(
            "update",
            Schema::enumeration("aitken", &["aitken", "least_squares"]).doc("The update of the interface force between two iterations"),
        )
        .field("relaxation", Schema::float(0.5).range(0.0, 2.0).doc("The first relaxation factor, above 0 and below 2"))
        .field(
            "tolerance",
            Schema::float(1e-6).range(0.0, 1.0).doc("A step is converged when the change of the interface force over its size (at least force_scale) is at most this"),
        )
        .field(
            "max_iterations",
            Schema::int(20).range(1.0, 1.0e4).doc("The most iterations of a step; a step that does not converge in them stops the run"),
        )
        .field(
            "force_scale",
            Schema::float(0.0).at_least(0.0).unit("N").doc("The least size of the interface force (norm over all nodes) that the convergence test takes"),
        )
}

/// True when the case has the table `[solid]`.
pub fn present(case: &Case) -> bool {
    case.tree.to_json().get("solid").is_some()
}

fn d(path: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

/// The checks that need neither file nor mesh (located errors; empty without the table).
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    if !present(case) {
        return out;
    }
    if !crate::cosim_case::present(case) {
        out.push(d(
            "solid",
            "needs the table [cosim], which names the moving wall patch and its mesh motion",
        ));
    }
    let tree = case.tree.to_json();
    let t = &tree["solid"];
    for (key, what) in [
        ("case", "the solid case file"),
        ("surface_set", "the surface set of the interface"),
    ] {
        if t[key].as_str().unwrap_or_default().trim().is_empty() {
            out.push(d(&format!("solid.{key}"), format!("name {what}")));
        }
    }
    let radius = t["support_radius"].as_f64().unwrap_or(0.0);
    match t["mapping"] == "radial_basis" {
        true if radius <= 0.0 => out.push(d(
            "solid.support_radius",
            "mapping = \"radial_basis\" needs a positive radius",
        )),
        false if radius > 0.0 => out.push(d("solid.support_radius", "applies to mapping = \"radial_basis\" only")),
        _ => {}
    }
    if let Err(e) = coupling(t).validate() {
        out.push(d("solid", e));
    }
    if tree["cosim"]["initial_displacement"]
        .as_array()
        .is_some_and(|a| !a.is_empty())
    {
        out.push(d(
            "cosim.initial_displacement",
            "the solid of [solid] gives the initial displacement",
        ));
    }
    out
}

fn number(t: &Value, key: &str) -> f64 {
    t[key].as_f64().unwrap_or(0.0)
}

fn coupling(t: &Value) -> CouplingSettings {
    let first = number(t, "relaxation");
    CouplingSettings {
        tolerance: number(t, "tolerance"),
        force_scale: number(t, "force_scale"),
        max_iterations: t["max_iterations"].as_u64().unwrap_or(0) as usize,
        ..match t["update"] == "least_squares" {
            true => CouplingSettings::least_squares(first),
            false => CouplingSettings::aitken(first),
        }
    }
}

fn mapping(t: &Value) -> MapSettings {
    let far = number(t, "max_distance");
    match t["mapping"].as_str() {
        Some("bilinear_projection") => MapSettings::bilinear_projection(far),
        Some("radial_basis") => MapSettings::radial_basis(number(t, "support_radius"), far),
        _ => MapSettings::projection(far),
    }
}

/// A finished coupled run.
#[derive(Debug, Clone)]
pub struct CoupledRun {
    /// The time step, s.
    pub time_step: f64,
    /// The interface nodes of the solid case's mesh, ascending.
    pub nodes: Vec<usize>,
    /// The displacement of the interface nodes, m, at the start and after every step.
    pub displacement: Vec<Vec<Vec3>>,
    /// The report: the files, the interface and, for every step, its time, iterations, residuals and whether it converged.
    pub report: Value,
}

/// [`run_coupled`] of a case file. A problem of a TOML file has its line; a key the file does not give, that of its table.
pub fn run_coupled_file(path: impl AsRef<Path>) -> Result<CoupledRun, Vec<Diagnostic>> {
    let path = path.as_ref();
    let case = Case::load(path)?;
    run_coupled(&case).map_err(|mut errs| {
        let toml = path.extension().is_none_or(|e| e != "json");
        if let Some(text) = toml.then(|| std::fs::read_to_string(path).ok()).flatten() {
            for e in errs.iter_mut().filter(|e| e.line.is_none()) {
                e.line = locate_line(&text, &e.path).or_else(|| locate_line(&text, "solid"));
            }
        }
        errs
    })
}

/// The solid case of the table, built: a problem is at `solid.case` and quotes the file's own key and line.
fn solid_of(case: &Case, file: &str) -> Result<(SolidCase, SolidSetup), Vec<Diagnostic>> {
    let quote = |errs: Vec<Diagnostic>| {
        errs.iter()
            .map(|e| d("solid.case", format!("{file}: {e}")))
            .collect::<Vec<_>>()
    };
    let solid = crate::inertia_from::linked_case(&case.base_dir, case.sandbox.as_deref(), file).map_err(quote)?;
    let setup = solid.build().map_err(quote)?;
    if !matches!(setup.dynamic, Some(DynamicAnalysis::Transient { .. })) {
        return Err(vec![d(
            "solid.case",
            format!("{file} has no transient analysis: a coupled run needs its table [transient]"),
        )]);
    }
    if setup.speed_history.is_some() {
        return Err(vec![d(
            "solid.case",
            format!("{file}: [transient.speed_history] is not available in a coupled run"),
        )]);
    }
    Ok((solid, setup))
}

/// Builds both participants of a case with `[solid]` and runs the coupled steps (ADR 0307 D3).
pub fn run_coupled(case: &Case) -> Result<CoupledRun, Vec<Diagnostic>> {
    if !present(case) {
        return Err(vec![d("solid", "the case has no table [solid]")]);
    }
    let mut errs = check(case);
    if crate::cosim_case::present(case) {
        errs.extend(crate::cosim_case::check(case));
        // ADR 1575 D3: the solid case does not know that its frame turns
        if let Ok(Some(f)) = crate::cosim_case::frame(case) {
            errs.push(d(
                &format!("sources.{}", f.source),
                "a flow in a rotating frame is not coupled with a solid case: the solid would miss the loads of the turning frame",
            ));
        }
    }
    if !errs.is_empty() {
        return Err(errs);
    }
    let tree = case.tree.to_json();
    let t = &tree["solid"];
    let file = t["case"].as_str().unwrap_or_default();
    let set = t["surface_set"].as_str().unwrap_or_default();
    let (solid_case, setup) = solid_of(case, file)?;
    let model = &setup.model;
    if model.mesh().surface_set(set).is_none() {
        return Err(vec![d(
            "solid.surface_set",
            format!("the solid case {file} has no surface set '{set}'"),
        )]);
    }
    let in_solid = |e: String| vec![d("solid.case", format!("{file}: {e}"))];
    let (mut start, steps) =
        coupled_start(&setup).map_err(|e| e.iter().flat_map(|x| in_solid(x.to_string())).collect::<Vec<_>>())?;
    let dt = start.time_step;
    let flow_dt = number(&tree["solver"], "dt");
    if (flow_dt - dt).abs() > STEP_SLACK * dt {
        let line =
            locate_line(&solid_case.text, "transient.time_step").map_or(String::new(), |l| format!("line {l}, "));
        return Err(vec![d(
            "solver.dt",
            format!(
                "{flow_dt:e} s is not the time step of the solid case, {dt:e} s ({file}, {line}transient.time_step)"
            ),
        )]);
    }
    if t["start"] == "release" {
        release(&setup, dt, steps, &mut start.displacement, &mut start.loads).map_err(|e| vec![d("solid.start", e)])?;
    }
    let u0 = std::mem::take(&mut start.displacement);
    let mut solid = DynamicSolid::new("solid", model, set, &start.loads, &start.options, 1).map_err(in_solid)?;
    let dofs = model.dof_map();
    let nodes = solid.interface().nodes().to_vec();
    let at = |n: usize, c: usize| dofs.equation(n, c).map_or(0.0, |e| u0[e]);
    let first: Vec<Vec3> = nodes.iter().map(|&n| [at(n, 0), at(n, 1), at(n, 2)]).collect();
    // one value per unknown of the integrator: the reference points of rigid sets come after the mesh's (ADR 1334 D1)
    let mut whole = u0.clone();
    whole.resize(solid.integrator().n_unknowns(), 0.0);
    solid.start(0.0, &whole, &vec![0.0; whole.len()]).map_err(in_solid)?;

    let prepared = crate::cosim_case::prepare(case)?;
    let reference = prepared.participant(case, &[])?;
    let (map, on_wall) = InterfaceMap::build(
        &solid.node_coordinates(),
        &solid.elements(),
        &reference.point_coordinates(),
        reference.face_points(),
        &mapping(t),
    )
    .map_err(|e| vec![d("solid.mapping", e)])?;
    let wall = map
        .displacement_to_points(&first)
        .map_err(|e| vec![d("solid.mapping", e)])?;
    let mut fluid = prepared.participant(case, &wall)?;

    let settings = coupling(t);
    let mut displacement = vec![first];
    let mut rows = Vec::new();
    for n in 1..=steps {
        rcfd_core::cancel::point();
        let s = coupled_step(&mut fluid, &mut solid, &map, dt, &settings)
            .map_err(|e| vec![d("solid", format!("step {n}: {e}"))])?;
        rows.push(json!({
            "step": n, "time": solid.time(), "iterations": s.iterations, "converged": s.converged, "residuals": s.residuals,
        }));
        displacement.push(s.node_displacements);
    }
    let mut report = json!({
        "format": REPORT_FORMAT,
        "title": tree["title"],
        "solid_case": file,
        "interface": {
            "patch": tree["cosim"]["patch"], "surface_set": set, "nodes": nodes.len(), "wall_points": map.n_points(),
            "wall_faces": map.n_faces(),
            "largest_distance": on_wall.distances.iter().fold(0.0f64, |m, x| m.max(*x)),
        },
        "time_step": dt,
        "tolerance": settings.tolerance,
        "steps": rows,
    });
    // F-1651 (ADR 1732 D4)
    if !setup.mesh_warnings.is_empty() {
        let said = setup.mesh_warnings.iter();
        report["warnings"] = said
            .map(|w| json!(format!("{file}: {}: {}", w.path, w.message)))
            .collect();
    }
    Ok(CoupledRun {
        time_step: dt,
        nodes,
        displacement,
        report,
    })
}

/// `start = "release"`: the static solution of the loads, and the loads falling to zero over the first step.
fn release(
    setup: &SolidSetup,
    dt: f64,
    steps: u64,
    u0: &mut Vec<f64>,
    loads: &mut [LoadHistory],
) -> Result<(), String> {
    if matches!(
        &setup.dynamic,
        Some(DynamicAnalysis::Transient { initial: Some(_), .. })
    ) {
        return Err(
            "\"release\" starts from the loads, and the solid case starts from a mode (transient.initial)".into(),
        );
    }
    let [load] = loads else {
        return Err("\"release\" needs loads in the solid case".into());
    };
    let options = match &setup.analysis {
        SolidAnalysis::Static(o) => o.clone(),
        SolidAnalysis::Modal(_) => StaticOptions::default(),
    };
    let table =
        LoadTable::new(vec![(0.0, 1.0), (dt, 0.0), ((steps + 1) as f64 * dt, 0.0)]).map_err(|e| e.to_string())?;
    *load = LoadHistory::model_loads(&setup.model, table).map_err(|e| e.to_string())?;
    *u0 = solve_static(&setup.model, &options)
        .map_err(|e| e.to_string())?
        .displacement_values()
        .to_vec();
    Ok(())
}
