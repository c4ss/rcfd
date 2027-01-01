//! F-1142 (ADR 1002): the nonlinear transient study of the solid case file, `[nonlinear]` with `study = "transient"`, and
//! its step `step = "energy_momentum"`. The keys are fields of `[nonlinear]` ([`fields`], D1), refused where they do not
//! apply (D2); the run dispatches to `rcfd_fem::nl_transient::Integrator` (ADR 0479, ADR 0514) from the start of D4: the
//! undeformed body or the steady spin of ADR 0479 D5. A case without the keys reads none of this.

use super::{
    diag, f64_at, floats, match_tolerance, point_arrays_vtu, sorted_names, str_at, surface_force, write_report_any,
    Output, SolidCase, SolidSetup, REPORT_FORMAT,
};
use crate::case::Diagnostic;
use rcfd_core::settings::Schema;
use rcfd_core::units::Dimension;
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::mass::consistent;
use rcfd_fem::nl_transient::{Integrator, NlTransientOptions, StepKind, StepReport};
use rcfd_fem::nonlinear::{solve_with, Contribution, DriverExtensions, NewtonOptions};
use rcfd_fem::solve::DirectFactor;
use rcfd_fem::transient::{LoadHistory, LoadTable};
use rcfd_fem::{FemError, SolidModel};
use rcfd_linalg::CsrMatrix;
use serde_json::{json, Map, Value};
use std::path::PathBuf;

/// The keys of D1 that apply only with `study = "transient"`.
const TRANSIENT_KEYS: [&str; 6] = [
    "step",
    "time_step",
    "initial",
    "spin_speed",
    "spin_origin",
    "initial_velocity",
];

/// ADR 1002 D1: the seven fields of the study, appended to the table `[nonlinear]`.
pub(super) fn fields(nonlinear: Schema) -> Schema {
    nonlinear
        .field(
            "study",
            Schema::enumeration("static", &["static", "transient"])
                .doc("static: the load-stepping driver; transient: the nonlinear transient integrator (ADR 1002)"),
        )
        .field(
            "step",
            Schema::enumeration("method", &["method", "energy_momentum"])
                .doc("study = transient: the step, Newmark (method) or energy-momentum conserving (ADR 0514)"),
        )
        .field(
            "time_step",
            Schema::float(0.0).doc("study = transient: the time step, s (required, positive)"),
        )
        .field(
            "initial",
            Schema::enumeration("undeformed", &["undeformed", "steady_spin"])
                .doc("study = transient: the start, undeformed or the steady spin of a free body (ADR 0479 D5)"),
        )
        .field(
            "spin_speed",
            Schema::float(0.0).doc("study = transient: the spin of the start about +z, rad/s"),
        )
        .field(
            "spin_origin",
            Schema::list(Schema::float(0.0).dim(Dimension::LENGTH))
                .doc("study = transient: a point on the spin axis (3 lengths); empty = the origin"),
        )
        .field(
            "initial_velocity",
            Schema::list(Schema::float(0.0))
                .doc("study = transient: the translation of the start, m/s (3 numbers); empty = zero"),
        )
}

/// The nonlinear transient study of a built case (ADR 1002 D3).
#[derive(Debug, Clone, PartialEq)]
pub struct NlTransientSetup {
    /// The options of the integrator.
    pub options: NlTransientOptions,
    /// The number of time steps (`steps`).
    pub steps: u64,
    /// `step` as given (or its default).
    pub step: String,
    /// `initial` as given (or its default).
    pub initial: String,
    /// `spin_speed`, rad/s.
    pub spin_speed: f64,
    /// `spin_origin` (the origin when empty).
    pub spin_origin: [f64; 3],
    /// `initial_velocity` (zero when empty).
    pub initial_velocity: [f64; 3],
}

/// A run of the nonlinear transient study: the setup, the integrator after the run, its step reports, the iterations of the
/// steady spin solve, the report and the files written.
#[derive(Debug, Clone)]
pub struct NlTransientRun {
    /// The setup.
    pub setup: SolidSetup,
    /// The integrator after the last step.
    pub integrator: Integrator,
    /// The report of each step.
    pub steps: Vec<StepReport>,
    /// The Newton corrections of the steady spin solve (`None` for an undeformed start).
    pub steady_iterations: Option<usize>,
    /// The JSON report.
    pub report: Value,
    /// The files written.
    pub written: Vec<PathBuf>,
}

fn three(v: &Value, key: &str) -> [f64; 3] {
    let x = floats(v, key);
    if x.len() == 3 {
        [x[0], x[1], x[2]]
    } else {
        [0.0; 3]
    }
}

impl SolidCase {
    /// ADR 1002 D2: the refusals of the study's keys (called with the data of `[nonlinear]`).
    pub(super) fn nl_transient_errors(&self, n: &Value) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        if str_at(n, "study") != "transient" {
            for k in TRANSIENT_KEYS {
                let p = format!("nonlinear.{k}");
                if self.given(&p) {
                    out.push(diag(t, &p, "applies to study = transient"));
                }
            }
            return out;
        }
        if !self.given("nonlinear.time_step") {
            out.push(diag(
                t,
                "nonlinear.time_step",
                "required with study = transient: the time step, s",
            ));
        } else {
            let dt = f64_at(n, "time_step");
            if !(dt.is_finite() && dt > 0.0) {
                out.push(diag(
                    t,
                    "nonlinear.time_step",
                    format!("{dt:e}: must be finite and above 0"),
                ));
            }
        }
        for k in ["spin_origin", "initial_velocity"] {
            let p = format!("nonlinear.{k}");
            let len = floats(n, k).len();
            if self.given(&p) && len != 3 {
                out.push(diag(t, &p, format!("{len} numbers: 3 are needed")));
            }
        }
        if str_at(n, "initial") == "steady_spin" {
            let w = f64_at(n, "spin_speed");
            if !(w.is_finite() && w != 0.0) {
                out.push(diag(
                    t,
                    "nonlinear.spin_speed",
                    format!("{w:e}: initial = steady_spin needs a finite spin speed other than 0"),
                ));
            }
            let d = self.data();
            for table in ["constraints", "loads"] {
                if !sorted_names(&d[table]).is_empty() {
                    out.push(diag(
                        t,
                        "nonlinear.initial",
                        format!(
                            "steady_spin is the steady spin of a free, unloaded body (ADR 0479 D5): the case has [{table}]"
                        ),
                    ));
                }
            }
        }
        out
    }

    /// ADR 1002 D3: the study of `[nonlinear]` with `study = "transient"`, `None` otherwise.
    pub(super) fn nl_transient_setup(&self) -> Option<NlTransientSetup> {
        let n = self.nonlinear_data()?;
        if str_at(&n, "study") != "transient" {
            return None;
        }
        let int = |k: &str, d: i64| n[k].as_i64().unwrap_or(d).max(0) as usize;
        let mut newton = NewtonOptions::new(1)
            .max_iterations(int("max_iterations", 20))
            .factor(if str_at(&n, "factor") == "supernodal" {
                DirectFactor::SupernodalNestedDissection
            } else {
                DirectFactor::Envelope
            })
            .indefinite_tangent(n["indefinite_tangent"].as_bool().unwrap_or(false));
        newton.residual_tolerance = f64_at(&n, "residual_tolerance");
        newton.energy_tolerance = f64_at(&n, "energy_tolerance");
        newton.max_halvings = int("max_halvings", 5);
        let step = str_at(&n, "step").to_string();
        let kind = if step == "energy_momentum" {
            StepKind::EnergyMomentum
        } else {
            StepKind::Method
        };
        Some(NlTransientSetup {
            options: NlTransientOptions::new(f64_at(&n, "time_step"))
                .newton(newton)
                .step_kind(kind),
            steps: int("steps", 1) as u64,
            step,
            initial: str_at(&n, "initial").to_string(),
            spin_speed: f64_at(&n, "spin_speed"),
            spin_origin: three(&n, "spin_origin"),
            initial_velocity: three(&n, "initial_velocity"),
        })
    }
}

/// The centrifugal force of the frame turning at `omega` about `+z` (ADR 1002 D4, ADR 0479 D5): `-omega^2 M r` with `r_j =
/// offset_j + u_j` on the `x` and `y` equations and 0 on `z`, the tangent `-omega^2 M_ij` on the columns of `x` and `y`.
struct SteadySpin {
    m: CsrMatrix,
    offset: Vec<Option<f64>>,
    omega: f64,
}

impl Contribution for SteadySpin {
    fn name(&self) -> &str {
        "steady spin"
    }
    fn add(
        &self,
        u: &[f64],
        _load_factor: f64,
        force: &mut [f64],
        tangent: &mut Vec<(usize, usize, f64)>,
    ) -> rcfd_fem::Result<()> {
        let w2 = self.omega * self.omega;
        let r: Vec<f64> = (0..u.len()).map(|j| self.offset[j].map_or(0.0, |x| x + u[j])).collect();
        let mut mr = vec![0.0; u.len()];
        self.m.matvec(&r, &mut mr);
        for (f, x) in force.iter_mut().zip(&mr) {
            *f -= w2 * x;
        }
        for i in 0..self.m.n {
            for p in self.m.row_ptr[i]..self.m.row_ptr[i + 1] {
                let j = self.m.col[p];
                if self.offset[j].is_some() {
                    tangent.push((i, j, -w2 * self.m.val[p]));
                }
            }
        }
        Ok(())
    }
    fn in_residual_reference(&self) -> bool {
        true
    }
}

/// A refusal of the library at the key of `[nonlinear]` it concerns (ADR 1002 D2).
fn library_diag(text: &str, nl: &NlTransientSetup, e: &FemError) -> Diagnostic {
    let path = match e {
        FemError::InvalidValue { key: "time step", .. } => "nonlinear.time_step",
        FemError::InvalidValue {
            key: "nl_transient", ..
        } if nl.step == "energy_momentum" => "nonlinear.step",
        _ => "nonlinear",
    };
    diag(text, path, e.to_string())
}

/// The start of a run: `(u0, v0, iterations of the steady solve)`.
type Start = (Vec<f64>, Vec<f64>, Option<usize>);

/// ADR 1002 D4: `(u0, v0, iterations of the steady solve)`.
fn start(model: &SolidModel, nl: &NlTransientSetup, text: &str) -> Result<Start, Diagnostic> {
    let omega = nl.spin_speed;
    let centre = nl.spin_origin;
    let velocity = nl.initial_velocity;
    let dofs = model.dof_map();
    let nodes = model.mesh().nodes().to_vec();
    let n = dofs.n_equations();
    let (u0, steady_iterations) = if nl.initial == "steady_spin" {
        let tol = match_tolerance(model.mesh());
        let near = |a: f64, b: f64| (a - b).abs() <= tol;
        let mut offset = vec![None; n];
        let mut prescribed = Vec::new();
        let mut held = [false; 3];
        for (i, p) in nodes.iter().enumerate() {
            for (comp, off) in [(0, p[0] - centre[0]), (1, p[1] - centre[1])] {
                if let Some(eq) = dofs.equation(i, comp) {
                    offset[eq] = Some(off);
                }
            }
            for c in 0..3 {
                if near(p[c], centre[c]) {
                    prescribed.push(Prescribed::new(i, c, 0.0));
                    held[c] = true;
                }
            }
        }
        if let Some(c) = held.iter().position(|h| !h) {
            return Err(diag(
                text,
                "nonlinear.spin_origin",
                format!(
                    "no node on the plane {} = {:e} through spin_origin: the steady spin holds the three planes of \
                     symmetry (ADR 0479 D5)",
                    ["x", "y", "z"][c],
                    centre[c]
                ),
            ));
        }
        let m = consistent(model).map_err(|e| diag(text, "nonlinear.initial", e.to_string()))?;
        let spin = SteadySpin { m, offset, omega };
        let ext = DriverExtensions {
            contributions: vec![&spin],
            step_control: None,
        };
        let steady = solve_with(model, &prescribed, &[], &NewtonOptions::new(1), ext)
            .map_err(|e| diag(text, "nonlinear.initial", format!("the steady spin solve: {e}")))?;
        let iterations = steady.steps.iter().map(|s| s.energies.len()).sum();
        (steady.result.displacement_values().to_vec(), Some(iterations))
    } else {
        (vec![0.0; n], None)
    };
    let mut v0 = vec![0.0; n];
    for (i, p) in nodes.iter().enumerate() {
        let ux = dofs.equation(i, 0).map_or(0.0, |e| u0[e]);
        let uy = dofs.equation(i, 1).map_or(0.0, |e| u0[e]);
        let rx = p[0] + ux - centre[0];
        let ry = p[1] + uy - centre[1];
        let w = [-omega * ry + velocity[0], omega * rx + velocity[1], velocity[2]];
        for (comp, wc) in w.iter().enumerate() {
            if let Some(eq) = dofs.equation(i, comp) {
                v0[eq] = *wc;
            }
        }
    }
    Ok((u0, v0, steady_iterations))
}

/// The energies and momenta of the integrator's state.
fn measures(it: &Integrator) -> rcfd_fem::Result<Value> {
    let (p, j) = it.momentum()?;
    Ok(
        json!({"time": it.time()?, "kinetic_energy": it.kinetic_energy()?, "strain_energy": it.strain_energy()?,
              "momentum": p, "angular_momentum": j}),
    )
}

/// Runs a built case with `study = "transient"` (no file written): ADR 1002 D3 and D4.
pub fn run_nl_transient(setup: SolidSetup) -> Result<NlTransientRun, Vec<Diagnostic>> {
    let t = setup.text.clone();
    let Some(nl) = setup.nl_transient.clone() else {
        return Err(vec![diag(&t, "nonlinear.study", "not a case with study = transient")]);
    };
    let model = &setup.model;
    let (u0, v0, steady_iterations) = start(model, &nl, &t).map_err(|d| vec![d])?;
    let lib = |e: FemError| vec![library_diag(&t, &nl, &e)];
    let histories = if model.loads().is_empty() {
        Vec::new()
    } else {
        let end = (nl.steps + 1) as f64 * nl.options.time_step;
        vec![LoadHistory::model_loads(model, LoadTable::constant(1.0, 0.0, end).map_err(lib)?).map_err(lib)?]
    };
    let mut it = Integrator::new(model, &histories, &nl.options).map_err(lib)?;
    it.start(0.0, &u0, &v0).map_err(lib)?;
    let first = measures(&it).map_err(lib)?;
    let steps = it.run(nl.steps).map_err(lib)?;
    let last = measures(&it).map_err(lib)?;
    let report = report(&setup, &nl, steady_iterations, &steps, first, last);
    Ok(NlTransientRun {
        setup,
        integrator: it,
        steps,
        steady_iterations,
        report,
        written: Vec::new(),
    })
}

/// The JSON report of ADR 1002 D3.
fn report(
    setup: &SolidSetup,
    nl: &NlTransientSetup,
    steady_iterations: Option<usize>,
    steps: &[StepReport],
    first: Value,
    last: Value,
) -> Value {
    let model = &setup.model;
    let mesh = model.mesh();
    let o = &nl.options.newton;
    let mut r = Map::new();
    r.insert("format".into(), json!(REPORT_FORMAT));
    r.insert("title".into(), json!(setup.title));
    r.insert(
        "mesh".into(),
        json!({"nodes": mesh.nodes().len(), "elements": mesh.n_elements()}),
    );
    surface_force::add_to_report(&mut r, setup);
    super::file_groups::add_to_report(&mut r, setup);
    super::by_material::add_to_report(&mut r, setup);
    r.insert("analysis".into(), json!("nonlinear_transient"));
    r.insert("unknowns".into(), json!(model.dof_map().n_equations()));
    r.insert(
        "study".into(),
        json!({"step": nl.step, "time_step": nl.options.time_step, "steps": nl.steps, "initial": nl.initial,
               "spin_speed": nl.spin_speed, "spin_origin": nl.spin_origin, "initial_velocity": nl.initial_velocity,
               "steady_iterations": steady_iterations}),
    );
    let factor = if o.factor == DirectFactor::SupernodalNestedDissection {
        "supernodal"
    } else {
        "envelope"
    };
    r.insert(
        "solver".into(),
        json!({"name": "newton", "factor": factor, "max_iterations": o.max_iterations,
               "residual_tolerance": o.residual_tolerance, "energy_tolerance": o.energy_tolerance,
               "max_halvings": o.max_halvings, "indefinite_tangent": o.indefinite_tangent}),
    );
    r.insert("start".into(), first);
    r.insert("end".into(), last);
    let increments: Vec<Value> = steps
        .iter()
        .enumerate()
        .map(
            |(k, s)| json!({"step": k + 1, "halvings": s.halvings, "iterations": s.iterations, "residual": s.residual}),
        )
        .collect();
    r.insert("increments".into(), Value::Array(increments));
    super::mesh_order::add_to_report(&mut r, setup);
    Value::Object(r)
}

/// The `.vtu` text of the end of a nonlinear transient run: the mesh with the point arrays `displacement` and `velocity`.
pub fn nl_transient_vtu_string(model: &SolidModel, integrator: &Integrator) -> rcfd_core::Result<String> {
    let dofs = model.dof_map();
    let n = model.mesh().nodes().len();
    let point = |full: &[f64]| -> Vec<f64> {
        (0..n)
            .flat_map(|node| (0..3).map(move |c| (node, c)))
            .map(|(node, c)| dofs.equation(node, c).map_or(0.0, |e| full[e]))
            .collect()
    };
    let u = integrator
        .displacement()
        .map_err(|e| rcfd_core::Error::Other(e.to_string()))?;
    let v = integrator
        .velocity()
        .map_err(|e| rcfd_core::Error::Other(e.to_string()))?;
    point_arrays_vtu(
        model,
        &["displacement".to_string(), "velocity".to_string()],
        &[point(&u), point(&v)],
    )
}

/// Writes the `.vtu` and the report of a nonlinear transient run into the folder of `out`.
pub(super) fn write_nl_transient(mut run: NlTransientRun, out: &mut Output) -> Result<NlTransientRun, Vec<Diagnostic>> {
    let t = run.setup.text.clone();
    let mut outputs = Map::new();
    if !run.setup.vtu.is_empty() {
        let p = out.path(&run.setup.vtu);
        let text = nl_transient_vtu_string(&run.setup.model, &run.integrator)
            .and_then(|text| super::with_labels(&run.setup, text))
            .map_err(|e| vec![diag(&t, "output.vtu", e.to_string())])?;
        out.write(&p, &text, &t, "output.vtu")?;
        outputs.insert("vtu".into(), json!(p.to_string_lossy()));
        run.written.push(p);
    }
    let name = run.setup.report.clone();
    write_report_any(&mut run.report, outputs, &name, out, &t, &mut run.written)?;
    Ok(run)
}
