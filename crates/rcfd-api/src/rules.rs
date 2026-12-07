//! Setup-validation rules (F-240, ADR 0031 D6): plain functions over the case and, when a mesh is available, its quality
//! report. A rule that fires yields a categorised diagnostic (error, warning or info) with a located path, before anything
//! is solved. Evaluation is pure and deterministic.

use crate::case::Case;
use crate::spec::{Algorithm, Reader, Turbulence};
use rcfd_mesh::quality::QualityReport;
use serde::Serialize;
use serde_json::{json, Value};

/// Severity of a diagnostic, in sort order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The case cannot run as set up.
    Error,
    /// The case runs but is probably not what was meant.
    Warning,
    /// Worth knowing.
    Info,
}

impl Severity {
    /// Lower-case name.
    pub fn name(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }
}

/// The part of the set-up a diagnostic is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    /// The mesh.
    Mesh,
    /// Boundary conditions.
    Boundaries,
    /// Material properties.
    Materials,
    /// Physical models.
    Models,
    /// Solver controls.
    Solver,
    /// Output and reports.
    Output,
    /// Anything else.
    Setup,
}

impl Category {
    /// Lower-case name.
    pub fn name(self) -> &'static str {
        match self {
            Category::Mesh => "mesh",
            Category::Boundaries => "boundaries",
            Category::Materials => "materials",
            Category::Models => "models",
            Category::Solver => "solver",
            Category::Output => "output",
            Category::Setup => "setup",
        }
    }
}

/// A suggested change, never applied.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fix {
    /// Settings path.
    pub path: String,
    /// The value to set.
    pub value: Value,
}

/// One rule diagnostic.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleDiagnostic {
    /// Rule id (`SVnnn`, `MT101`).
    pub id: &'static str,
    /// Severity.
    pub severity: Severity,
    /// Category.
    pub category: Category,
    /// Located settings path.
    pub path: String,
    /// What is wrong.
    pub message: String,
    /// Suggested change.
    pub fix: Option<Fix>,
}

impl RuleDiagnostic {
    fn new(
        id: &'static str,
        severity: Severity,
        category: Category,
        path: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        RuleDiagnostic {
            id,
            severity,
            category,
            path: path.into(),
            message: message.into(),
            fix: None,
        }
    }

    fn fix(mut self, path: impl Into<String>, value: Value) -> Self {
        self.fix = Some(Fix {
            path: path.into(),
            value,
        });
        self
    }

    /// JSON object with the keys `id severity category path message` (and `fix` when the rule has one).
    pub fn to_json(&self) -> Value {
        let mut v = json!({
            "id": self.id, "severity": self.severity.name(), "category": self.category.name(),
            "path": self.path, "message": self.message,
        });
        if let Some(f) = &self.fix {
            v["fix"] = json!(f);
        }
        v
    }
}

impl std::fmt::Display for RuleDiagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} [{}/{}] {}: {}",
            self.id,
            self.severity.name(),
            self.category.name(),
            self.path,
            self.message
        )
    }
}

/// A mesh quality above `limit` (a value that is not finite never is).
fn above(x: f64, limit: f64) -> bool {
    x.is_finite() && x > limit
}

/// The setup rules SV001 to SV203 (ADR 0031 D6); the mesh rules only with the mesh's quality report.
fn setup_rules(case: &Case, mesh: Option<&QualityReport>) -> Vec<RuleDiagnostic> {
    use Category::*;
    use Severity::*;
    let tree = case.tree();
    let r = Reader(tree);
    let spec = case.spec();
    let alg = spec.algorithm;
    let laminar = spec.turbulence == Turbulence::Laminar;
    let names = |c: &str| tree.names(c).unwrap_or_default();
    let reports = names("reports");
    let report = |n: &str, k: &str| format!("reports.{n}.{k}");
    let mut out = Vec::new();

    let solids = !names("solids").is_empty();
    if solids && !r.b("solver.frozen_flow") {
        out.push(
            RuleDiagnostic::new(
                "SV001",
                Error,
                Models,
                "solver.frozen_flow",
                "solid zones are defined (solids) but the flow is not frozen: solids are solved on a prescribed flow field",
            )
            .fix("solver.frozen_flow", json!(true)),
        );
    }
    if solids && !r.b("energy.enabled") {
        out.push(
            RuleDiagnostic::new(
                "SV002",
                Error,
                Models,
                "energy.enabled",
                "solid zones are defined (solids) but the energy equation is off",
            )
            .fix("energy.enabled", json!(true)),
        );
    }
    let variable_density = matches!(r.s("fluid.density").as_str(), "ideal_gas" | "real_gas");
    for n in &reports {
        if variable_density && r.s(&report(n, "type")) == "heat_flow" && r.f(&report(n, "conductivity")) > 0.0 {
            out.push(
                RuleDiagnostic::new(
                    "SV003",
                    Error,
                    Materials,
                    report(n, "conductivity"),
                    format!(
                        "the variable-density solver takes its conductivity from fluid.* and does not read the conductivity of report '{n}'"
                    ),
                )
                .fix(report(n, "conductivity"), json!(0)),
            );
        }
    }
    let moving_boundary = spec
        .boundaries
        .iter()
        .any(|(n, b)| b.velocity_value.iter().any(|&x| x != 0.0) || r.s(&format!("boundaries.{n}.bc_kind")) != "none");
    if matches!(spec.turbulence, Turbulence::KEpsilon(_) | Turbulence::KOmegaSst)
        && r.f("turbulence.k_initial") == 0.0
        && r.v("initial.velocity", [0.0; 3]) == [0.0; 3]
        && !moving_boundary
    {
        out.push(RuleDiagnostic::new(
            "SV004",
            Error,
            Models,
            "turbulence.k_initial",
            "the initial k is derived from the largest initial or boundary velocity, and there is none: set turbulence.k_initial together with the initial epsilon or omega",
        ));
    }
    let end_time = r.f("solver.end_time");
    if alg.is_transient() && end_time > 0.0 && r.f("solver.dt") > end_time {
        out.push(RuleDiagnostic::new(
            "SV005",
            Error,
            Solver,
            "solver.dt",
            "solver.dt is larger than solver.end_time: the run would take less than one step",
        ));
    }
    let unsteady = alg.is_transient() || alg == Algorithm::Compressible;
    if unsteady && r.f("solver.bulk_velocity") != 0.0 {
        out.push(RuleDiagnostic::new(
            "SV006",
            Error,
            Solver,
            "solver.bulk_velocity",
            "solver.bulk_velocity is used by the steady algorithms only",
        ));
    }
    if unsteady && r.v("physics.body_force", [0.0; 3]) != [0.0; 3] {
        out.push(RuleDiagnostic::new(
            "SV007",
            Error,
            Solver,
            "physics.body_force",
            "physics.body_force is used by the steady algorithms only",
        ));
    }
    let method = r.s("decomposition.method");
    if method == "none" && r.f("decomposition.parts") > 1.0 {
        out.push(RuleDiagnostic::new(
            "SV008",
            Error,
            Solver,
            "decomposition.method",
            "decomposition.parts is greater than 1 but decomposition.method is none: choose a method",
        ));
    }
    let stages = names("chain.stages");
    let sequence = tree.get("chain.sequence").ok();
    for (i, s) in sequence.iter().filter_map(Value::as_array).flatten().enumerate() {
        if !s.as_str().is_some_and(|s| stages.iter().any(|t| t == s)) {
            out.push(RuleDiagnostic::new(
                "SV009",
                Error,
                Setup,
                format!("chain.sequence.{i}"),
                "the chain sequence names a stage that is not defined in chain.stages",
            ));
        }
    }
    if r.b("statistics.enabled") && (alg.is_simple() || alg == Algorithm::Compressible) {
        out.push(RuleDiagnostic::new(
            "SV010",
            Error,
            Output,
            "statistics.enabled",
            "run-time statistics are available for the transient algorithms piso and pimple only",
        ));
    }
    if let Some(q) = mesh {
        if above(q.max_non_orthogonality, 85.0) {
            out.push(RuleDiagnostic::new(
                "SV011",
                Error,
                Mesh,
                "mesh",
                "the maximum non-orthogonality exceeds 85 degrees",
            ));
        }
    }
    for n in &reports {
        if laminar && r.s(&report(n, "type")) == "y_plus" {
            out.push(RuleDiagnostic::new(
                "SV012",
                Error,
                Models,
                report(n, "type"),
                format!("report '{n}' is a y_plus report but the run is laminar (turbulence.model = laminar)"),
            ));
        }
    }
    for n in spec.boundaries.keys() {
        if laminar && r.s(&format!("boundaries.{n}.turbulence")) != "auto" {
            out.push(RuleDiagnostic::new(
                "SV013",
                Error,
                Boundaries,
                format!("boundaries.{n}.turbulence"),
                format!("boundary '{n}' sets a turbulence role but the run is laminar (turbulence.model = laminar)"),
            ));
        }
    }
    if let Some(q) = mesh {
        if above(q.max_non_orthogonality, 70.0) && q.max_non_orthogonality <= 85.0 {
            out.push(RuleDiagnostic::new(
                "SV101",
                Warning,
                Mesh,
                "mesh",
                "the maximum non-orthogonality exceeds 70 degrees: expect slower convergence and reduced accuracy",
            ));
        }
        if above(q.max_skewness, 4.0) {
            out.push(RuleDiagnostic::new(
                "SV102",
                Warning,
                Mesh,
                "mesh",
                "the maximum face skewness exceeds 4",
            ));
        }
        if above(q.max_aspect_ratio, 1000.0) {
            out.push(RuleDiagnostic::new(
                "SV103",
                Warning,
                Mesh,
                "mesh",
                "the maximum cell aspect ratio exceeds 1000",
            ));
        }
        if above(q.max_volume_ratio, 100.0) {
            out.push(RuleDiagnostic::new(
                "SV104",
                Warning,
                Mesh,
                "mesh",
                "the maximum volume ratio between neighbouring cells exceeds 100",
            ));
        }
    }
    let (tol_u, tol_p) = (r.f("solver.tolerance_u") > 0.01, r.f("solver.tolerance_p") > 0.01);
    if alg.is_simple() && (tol_u || tol_p) {
        out.push(RuleDiagnostic::new(
            "SV105",
            Warning,
            Solver,
            if tol_u {
                "solver.tolerance_u"
            } else {
                "solver.tolerance_p"
            },
            "a residual tolerance above 1e-2 stops the run long before the solution has converged",
        ));
    }
    if method != "none" {
        out.push(RuleDiagnostic::new(
            "SV201",
            Info,
            Solver,
            "decomposition.method",
            "the solver runs in one process and ignores the decomposition (it is used by rcfd partition and write_field)",
        ));
    }
    if spec.boundaries.is_empty() {
        out.push(RuleDiagnostic::new(
            "SV202",
            Info,
            Boundaries,
            "boundaries",
            if alg == Algorithm::Compressible {
                "no boundary conditions are set: the compressible solver makes every patch a slip wall, except a patch of kind outlet, which it extrapolates"
            } else {
                "no boundary conditions are set: this solver refuses the case, since every mesh patch that is not empty or cyclic needs an entry boundaries.<patch>; an entry without keys is a fixed no-slip wall"
            },
        ));
    }
    for n in &reports {
        if r.f(&report(n, "conductivity")) > 0.0 && r.s(&report(n, "type")) != "heat_flow" {
            out.push(RuleDiagnostic::new(
                "SV203",
                Info,
                Materials,
                report(n, "conductivity"),
                format!("report '{n}' sets a conductivity, which only heat_flow reports use"),
            ));
        }
    }
    out
}

fn sort(out: &mut [RuleDiagnostic]) {
    out.sort_by(|a, b| (a.severity, a.id, &a.path).cmp(&(b.severity, b.id, &b.path)));
}

/// The setup rules for `case`, the mesh rules with the mesh's quality report `mesh`, sorted by (severity, id, path).
pub fn check_case(case: &Case, mesh: Option<&QualityReport>) -> Vec<RuleDiagnostic> {
    let mut out = setup_rules(case, mesh);
    sort(&mut out);
    // ADR 0155 D6: MT101, only while the case rotates its mesh
    let mt = crate::mesh_transform::world_coordinate_warnings(case);
    if !mt.is_empty() {
        out.extend(mt);
        sort(&mut out);
    }
    out
}

/// Level of the computed setup rule SV301 (ADR 0156 D7): a pre-run pressure-lag estimate at or above it warns. It lies between
/// the largest step-1 estimate of a clean run (1.166) and the smallest of a spoky or diverged one (2.418) in ADR 0154's DG1.
pub const SV301_LEVEL: f64 = 1.3;

/// The computed setup rule SV301 (ADR 0156 D7) for the pre-run pressure-lag estimate of a transient case
/// ([`crate::sim::Simulation::pressure_lag_preflight`]): a warning at `solver.corrector_control` with the fix `adaptive` when the
/// estimate is at least [`SV301_LEVEL`]. Not in `setup_rules.json` because it needs a built simulation.
pub fn lag_preflight_rule(p: &crate::sim::LagPreflight) -> Option<RuleDiagnostic> {
    if p.rho.is_nan() || p.rho < SV301_LEVEL {
        return None;
    }
    let x = p.position;
    Some(RuleDiagnostic {
        id: "SV301",
        severity: Severity::Warning,
        category: Category::Solver,
        path: "solver.corrector_control".into(),
        message: format!(
            "with solver.n_correctors = {} the pressure-velocity coupling is likely unstable on this mesh at this solver.dt: \
             a lagged pressure error is amplified by {:.2} per step (pressure-lag estimate, ADR 0073; warning level {}), its \
             largest entry in cell {} at ({:.4e}, {:.4e}, {:.4e}), typically a thin wall cell; the run would develop grid-scale \
             pressure oscillations (spokes) there or diverge. Remedy: set solver.corrector_control = \"adaptive\" (the solver \
             then adds pressure correctors until the estimate is at most 0.5)",
            p.n_correctors, p.rho, SV301_LEVEL, p.cell, x[0], x[1], x[2]
        ),
        fix: Some(Fix {
            path: "solver.corrector_control".into(),
            value: json!("adaptive"),
        }),
    })
}

/// The computed setup rule SV301 found while the run is going (ADR 0172 D1): the estimate `p` made at the step the controller
/// settled on (`dt`, after `step` steps of this launch). Same id, path and fix as [`lag_preflight_rule`].
pub fn lag_watch_rule(p: &crate::sim::LagPreflight, step: usize, dt: f64) -> Option<RuleDiagnostic> {
    if p.rho.is_nan() || p.rho < SV301_LEVEL {
        return None;
    }
    let x = p.position;
    Some(RuleDiagnostic {
        id: "SV301",
        severity: Severity::Warning,
        category: Category::Solver,
        path: "solver.corrector_control".into(),
        message: format!(
            "with solver.n_correctors = {} the pressure-velocity coupling has become unstable on this mesh at the time step the \
             run has reached (step {} of this launch, dt = {:.4e}): a lagged pressure error is amplified by {:.2} per step \
             (pressure-lag estimate, ADR 0073, on the present state; warning level {}), its largest entry in cell {} at \
             ({:.4e}, {:.4e}, {:.4e}), typically a thin wall cell; the run may develop grid-scale pressure oscillations (spokes) \
             there or diverge. Remedy: set solver.corrector_control = \"adaptive\" (the solver then adds pressure correctors until \
             the estimate is at most 0.5)",
            p.n_correctors, step, dt, p.rho, SV301_LEVEL, p.cell, x[0], x[1], x[2]
        ),
        fix: Some(Fix {
            path: "solver.corrector_control".into(),
            value: json!("adaptive"),
        }),
    })
}

/// Level of the computed setup rule SV302 (ADR 0172 D3): a wall-cell `aspect ratio x tan(non-orthogonality)` at or above it
/// warns when `linear_upwind` is unlimited. It lies between ADR 0171's values for M1w15 (about 1 600, clean at 6 degrees) and
/// M1w05 (about 6 900, diverged at 6 degrees); a judgement, not a fit.
pub const SV302_LEVEL: f64 = 3000.0;

/// The wall cell of largest `aspect ratio x tan(non-orthogonality)` of a mesh (ADR 0172 D3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallRisk {
    /// `aspect * tan(non_orth)`.
    pub metric: f64,
    /// The cell.
    pub cell: usize,
    /// Its centre.
    pub position: [f64; 3],
    /// Its aspect ratio (longest over shortest edge, `rcfd_mesh::quality`).
    pub aspect: f64,
    /// Its largest face non-orthogonality, degrees (clamped to 89.9).
    pub non_orth_deg: f64,
}

/// True when the patch `p` is a wall for the case (ADR 0172 D3, amendment 1): the turbulence role `Wall` of its boundary entry
/// (defaults included: a fixed zero velocity), the definition the wall treatments use, on a patch that is not an empty,
/// symmetry or cyclic one.
pub fn is_wall_patch(case: &Case, p: &rcfd_mesh::mesh::Patch) -> bool {
    use rcfd_mesh::mesh::PatchKind;
    !matches!(p.kind, PatchKind::Empty | PatchKind::Symmetry | PatchKind::Cyclic)
        && crate::turb::role(case, &p.name) == crate::turb::Role::Wall
}

/// The wall cell with the largest `aspect x tan(non-orthogonality)` (ADR 0172 D3), `None` without a wall cell. The aspect
/// ratio of a cell and the non-orthogonality of its faces are `rcfd_mesh::quality::compute_metrics`'s; the angle is the largest
/// over all faces of the cell, clamped to 89.9 degrees.
pub fn wall_cell_risk(case: &Case, mesh: &rcfd_mesh::mesh::Mesh) -> Option<WallRisk> {
    let flags: Vec<bool> = mesh.patches().iter().map(|p| is_wall_patch(case, p)).collect();
    if !flags.iter().any(|&w| w) {
        return None;
    }
    let m = rcfd_mesh::quality::compute_metrics(mesh);
    let cc = mesh.cell_centres();
    let mut seen = vec![false; mesh.n_cells()];
    let mut best: Option<WallRisk> = None;
    for (p, _) in mesh.patches().iter().zip(&flags).filter(|(_, w)| **w) {
        for f in p.faces() {
            let c = mesh.owner()[f];
            if std::mem::replace(&mut seen[c], true) {
                continue;
            }
            let theta = mesh
                .cell_faces(c)
                .iter()
                .map(|&g| m.non_orthogonality[g])
                .fold(0.0_f64, f64::max)
                .min(89.9);
            let metric = m.aspect_ratio[c] * theta.to_radians().tan();
            let metric = if metric.is_nan() { 0.0 } else { metric };
            if best.is_none_or(|b| metric > b.metric) {
                best = Some(WallRisk {
                    metric,
                    cell: c,
                    position: cc[c],
                    aspect: m.aspect_ratio[c],
                    non_orth_deg: theta,
                });
            }
        }
    }
    best
}

/// The computed setup rule SV302 (ADR 0172 D3): a risk notice for unlimited `linear_upwind` on thin, strongly skewed wall cells.
/// A warning, no fix (the limiter costs accuracy), and honest about false positives.
pub fn linear_upwind_wall_rule(r: &WallRisk) -> Option<RuleDiagnostic> {
    if r.metric.is_nan() || r.metric < SV302_LEVEL {
        return None;
    }
    let x = r.position;
    Some(RuleDiagnostic {
        id: "SV302",
        severity: Severity::Warning,
        category: Category::Solver,
        path: "solver.linear_upwind_limiter".into(),
        message: format!(
            "solver.convection = \"linear_upwind\" is unlimited (solver.linear_upwind_limiter = \"none\") and the mesh has thin, \
             strongly skewed wall cells: aspect ratio x tan(non-orthogonality) reaches {:.0} (notice level {}) in cell {} at \
             ({:.4e}, {:.4e}, {:.4e}), aspect ratio {:.0}, non-orthogonality {:.1} degrees. This is a risk, not a prediction: in \
             ADR 0171's NACA 0012 runs (wall y+ about 2 to 5, metric 6900 to 21000) the unlimited extrapolation on such cells at \
             the trailing edge made the steady solver diverge within 30 iterations once the flow was off-axis (6 degrees), \
             while the same mesh at 0 degrees, with the same metric, converged, and a mesh with metric 1600 converged at 6 degrees; \
             lowering the relaxation factors did not help. If the run diverges at a wall cell, set \
             solver.linear_upwind_limiter = \"barth_jespersen\" (it limits the extrapolation in the convection term; cost in ADR \
             0171: about +3 % in cd_eff at 0 degrees, all in the pressure drag). The default is unchanged",
            r.metric, SV302_LEVEL, r.cell, x[0], x[1], x[2], r.aspect, r.non_orth_deg
        ),
        fix: None,
    })
}

/// What the dynamic set-up rules (SV301, SV302) need from a built simulation, taken while the simulation is at hand
/// (ADR 0172 D2); [`crate::runctl::check_only`] builds the simulation, takes this and drops it before it builds its mesh.
#[derive(Debug, Clone, Copy)]
pub struct SimFacts {
    /// The pre-run pressure-lag estimate (SV301), at the settled step.
    pub lag: Option<crate::sim::LagPreflight>,
    /// The steady solver runs `linear_upwind` without a limiter (SV302 applies).
    pub unlimited_linear_upwind: bool,
}

impl SimFacts {
    /// The facts of `sim` now (a continued run's restarted state, a fresh run's initial state).
    pub fn of(sim: &crate::sim::Simulation) -> Self {
        SimFacts {
            lag: sim.pressure_lag_preflight(),
            unlimited_linear_upwind: sim.unlimited_linear_upwind(),
        }
    }
}

/// The dynamic set-up diagnostics, SV301 then SV302 (ADR 0172 D2): they need a built simulation or its mesh.
pub fn dynamic_diagnostics(case: &Case, facts: &SimFacts, mesh: &rcfd_mesh::mesh::Mesh) -> Vec<RuleDiagnostic> {
    let mut out = Vec::new();
    out.extend(facts.lag.as_ref().and_then(lag_preflight_rule));
    if facts.unlimited_linear_upwind {
        out.extend(wall_cell_risk(case, mesh).as_ref().and_then(linear_upwind_wall_rule));
    }
    out
}

/// [`dynamic_diagnostics`] of a built simulation and its own mesh.
pub fn dynamic_setup_diagnostics(sim: &crate::sim::Simulation) -> Vec<RuleDiagnostic> {
    dynamic_diagnostics(&sim.case, &SimFacts::of(sim), &sim.geom.mesh)
}

/// Every set-up diagnostic of a case about to run (ADR 0172 D2): the static rules ([`check_case`], with the mesh quality `q`)
/// followed by the dynamic ones ([`dynamic_diagnostics`]). The one list that `run.check`, `rcfd run`, `run.headless` and the
/// chain driver show.
pub fn setup_diagnostics(
    case: &Case,
    facts: &SimFacts,
    mesh: &rcfd_mesh::mesh::Mesh,
    q: &rcfd_mesh::quality::QualityReport,
) -> Vec<RuleDiagnostic> {
    let mut out = check_case(case, Some(q));
    out.extend(dynamic_diagnostics(case, facts, mesh));
    out
}

/// Rule diagnostics as a JSON array.
pub fn to_json(diags: &[RuleDiagnostic]) -> Value {
    Value::Array(diags.iter().map(RuleDiagnostic::to_json).collect())
}

/// True when any diagnostic is an error.
pub fn has_errors(diags: &[RuleDiagnostic]) -> bool {
    diags.iter().any(|d| d.severity == Severity::Error)
}

/// The warning-level diagnostics as objects for `warning` status events (`message`, `rule`, `path`).
pub fn warnings_json(diags: &[RuleDiagnostic]) -> Value {
    Value::Array(
        diags
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .map(|d| json!({"message": d.message, "rule": d.id, "path": d.path, "category": d.category}))
            .collect(),
    )
}
