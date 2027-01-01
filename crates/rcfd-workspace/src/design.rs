//! Design study evaluations on the project's runner (ADR 0189, ADR 0173 W7; ADR 0200). In project mode the MCP tools
//! `design_run_study`, `design_evaluate` and `design_run_operating_map` evaluate each candidate of a study at each operating
//! condition, or each point of a map, as one run of the project's runner, a study's runs tagged with its study, variant and
//! condition (`run.json`), and read the result from the run's `metrics.json`; so the runs are counted by the runner's
//! budget, outlive the server and show in the Studio.
//!
//! [`Workspace::design_call`] runs `design.run_study`, `design.evaluate` or `design.run_map` through
//! `rcfd_api::design::tools::call_with`, the same code as in process (loading the study, the allowance, the store, the map's
//! table, the result), with [`RunnerSource`] choosing the evaluator: [`RunnerEvaluator`] or [`RunnerMapEvaluator`] when the
//! base case lies in the project, else the in-process evaluator, as before, with the reason in the result (ADR 0189 S7). A
//! run is the base case file with `rcfd run --set` entries ([`entries`]) whose settings tree is checked to be the candidate's
//! case before it is queued (ADR 0189 S4); its result follows the in-process status rule on the solver's `finish` event
//! ([`cond_result`], ADR 0189 S5). A chained condition, or a map point after a converged one, continues from the run before
//! it when its restart file fits ([`start_from`], ADR 0200 S6), its iterations counted from the restart (ADR 0200 S7); a
//! study's own step cap is the runs' `max_steps` (ADR 0200 S5). Before a study's run is submitted, a run of the project
//! that already is that evaluation ([`RunKey`], a run left by a server stopped during the study) is adopted instead:
//! waited for, or read from its `metrics.json` ([`choose`], ADR 0201).
//!
//! The project journal (ADR 0794): a submitted run writes its `run_submitted` line with its tags, each evaluation that the
//! study's store gained and each point that the map's table gained one `design_recorded` line ([`Recorder`]), written at the
//! start of the next evaluation and after the call, so after the store holds it; a study or variant made by the design tools
//! one `design_created` line.

use crate::build::variant::ProjectMeshes;
use crate::evaluation_runs::{Links, READ};
use crate::journal::{append, put_list, Origin};
use crate::runs::RunService;
use crate::{err, Workspace, INTERNAL};
use rcfd_api::case::Case;
use rcfd_api::design::case_eval::{CaseEvaluator, CaseRun, RunLimits};
use rcfd_api::design::case_rules::{CaseRules, Short};
use rcfd_api::design::meshes::{is_build, Builder};
use rcfd_api::design::opmap::{MapPoint, PointEvaluator, PointResult, PointStatus};
use rcfd_api::design::store::{key_of, CondResult};
use rcfd_api::design::study::{Condition, Evaluator, StudyDef};
use rcfd_api::design::tools::{call_with, EvaluatorSource, MapRun, StudyRun};
use rcfd_api::mesh_preview::run_over_limit;
use rcfd_api::rules::{RuleDiagnostic, Severity};
use rcfd_api::runctl::exit;
use rcfd_api::service::{RpcError, Service};
use rcfd_project::records::hash_bytes;
use rcfd_runner::client::state_name;
use rcfd_runner::records::{LaunchSettings, RunRecord, RunSettings, RunState, RunStatus};
use rcfd_runner::store::{extra, RunTags};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

/// The design methods that [`Workspace::design_call`] evaluates on the runner.
pub const ON_RUNNER: [&str; 3] = ["design.run_study", "design.evaluate", "design.run_map"];
/// The design methods that [`Workspace::design_call`] takes: those on the runner, and those that only write journal lines for
/// what they store (ADR 0794 D6).
pub const JOURNALED: [&str; 6] = [
    "design.run_study",
    "design.evaluate",
    "design.run_map",
    "design.record",
    "design.create_study",
    "design.create_variant",
];
/// The design methods that only read, and whose answers carry values of runs (ADR 1610 D3).
pub const OF_RUNS: [&str; 5] = READ;
/// Most runs a result lists in `runs` (`runs_total` counts them all).
pub const MAX_LISTED_RUNS: usize = 50;
/// Period of reading a run's status while waiting for it.
pub const POLL: Duration = Duration::from_millis(100);
/// Period of making sure a runner holds the project's lock while waiting.
pub const RUNNER_CHECK: Duration = Duration::from_secs(1);

/// A number written to a settings path, as `CaseEvaluator::build_case` writes a parameter value.
fn num(x: f64) -> Value {
    serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
}

/// The `rcfd run --set` entry for `value` at `path` that gives the tree `rcfd_api::study::apply_value` gives (S4): a whole
/// number below 9e15 in magnitude as an integer (what `apply_value` tries first), any other number in serde_json's shortest
/// form, any other value as its JSON text.
pub fn set_entry(path: &str, value: &Value) -> String {
    if let Some(x) = value.as_f64() {
        if x.fract() == 0.0 && x.abs() < 9.0e15 {
            return format!("{path}={}", x as i64);
        }
    }
    format!("{path}={value}")
}

/// The entries of candidate `x` at `cond`: each parameter target (`scale * x + offset`) in parameter and target order,
/// then the condition's settings in their order, as `CaseEvaluator::build_case` applies them.
pub fn entries(def: &StudyDef, x: &[f64], cond: &Condition) -> Vec<String> {
    entries_on(def, x, &[], cond)
}

/// [`entries`] of a candidate with a mesh of its own (F-1292, ADR 1371 D2): `mesh`, the settings that name it
/// (`CaseEvaluator::mesh_settings`), stands for the build parameters, after the other targets.
pub fn entries_on(def: &StudyDef, x: &[f64], mesh: &[(String, Value)], cond: &Condition) -> Vec<String> {
    let mut out = Vec::new();
    for (p, &v) in def.params.iter().zip(x) {
        for t in p.targets.iter().filter(|t| !is_build(&t.path)) {
            out.push(set_entry(&t.path, &num(t.scale * v + t.offset)));
        }
    }
    out.extend(mesh.iter().chain(&cond.set).map(|(path, v)| set_entry(path, v)));
    out
}

/// The `variant` tag of candidate `x` (S6): `<parameter>=<value>` per parameter in definition order, joined by `,`.
pub fn variant_name(def: &StudyDef, x: &[f64]) -> String {
    def.params
        .iter()
        .zip(x)
        .map(|(p, v)| format!("{}={}", p.name, num(*v)))
        .collect::<Vec<_>>()
        .join(",")
}

/// The solver's result of an ended run as the in-process evaluator's [`CaseRun`] (ADR 0189 S5): from the `finish` event
/// in `metrics.json` (`solver_finish`), the finite report values as metrics (a non-finite one named in the message), the
/// iterations counted from `start_iteration`, the iteration a continued run started at (ADR 0200 S7); `None` when the run
/// has no `finish` event.
pub fn case_run(metrics: &Value, reason: &str, start_iteration: u64) -> Option<CaseRun> {
    let fin = metrics.get("solver_finish").filter(|f| f.is_object())?;
    let exit_code = fin["exit_code"]
        .as_u64()
        .and_then(|c| u8::try_from(c).ok())
        .unwrap_or(exit::FAIL);
    let mut values = BTreeMap::new();
    let mut notes = Vec::new();
    for (name, v) in metrics["reports"].as_object().into_iter().flatten() {
        match v.as_f64() {
            Some(x) if x.is_finite() => {
                values.insert(name.clone(), x);
            }
            _ => notes.push(format!("report {name}: not finite")),
        }
    }
    if exit_code != exit::OK {
        notes.insert(0, fin["reason"].as_str().unwrap_or(reason).to_string());
    } else if let Some(m) = fin["turbulence_runaway"]["message"].as_str() {
        // ADR 1534: as the in-process evaluator has it
        notes.insert(0, m.to_string());
    }
    Some(CaseRun {
        exit_code,
        state: fin["state"].as_str().unwrap_or("").to_string(),
        iterations: fin["iterations"].as_u64().unwrap_or(0).saturating_sub(start_iteration) as usize,
        metrics: values,
        message: notes.join("; "),
        fields: None,
        warm: false,
    })
}

/// The condition result of a finished run (S5): the status by the in-process rule (`CaseRun::status`) on the solver's
/// `finish` event in `metrics.json` (`solver_finish`), usable when converged with at least one finite report value, the
/// metrics kept only then; a run without a `finish` event (ended before launch, cancelled, killed) failed with `reason`, the
/// run's status reason.
pub fn cond_result(label: &str, metrics: &Value, reason: &str) -> CondResult {
    cond_result_from(label, metrics, reason, 0)
}

/// [`cond_result`] of a run that started at iteration `start_iteration` (a continued run, ADR 0200 S7): its `iterations`
/// are the steps of that run.
pub fn cond_result_from(label: &str, metrics: &Value, reason: &str, start_iteration: u64) -> CondResult {
    let Some(run) = case_run(metrics, reason, start_iteration) else {
        let why = if reason.is_empty() {
            "the run ended without a solver result"
        } else {
            reason
        };
        return CondResult::failure(label, "failed", why);
    };
    let status = run.status();
    let ok = status == PointStatus::Converged && !run.metrics.is_empty();
    CondResult {
        label: label.to_string(),
        ok,
        status: status.name().to_string(),
        iterations: run.iterations,
        metrics: if ok { run.metrics } else { BTreeMap::new() },
        message: run.message,
    }
}

/// The `meta` section of a restart file.
fn restart_meta(restart: &Path) -> Result<Value, String> {
    let c = rcfd_io::container::Container::read_file(restart).map_err(|e| e.to_string())?;
    let m = c.get("meta").ok_or("no meta section")?;
    serde_json::from_slice::<Value>(m).map_err(|e| e.to_string())
}

/// The iteration counter a restart file holds (`iteration` of its `meta`): where a run continued from it starts counting
/// (ADR 0200 S7, amendment 1); `None` when the file does not read.
pub fn restart_iteration(restart: &Path) -> Option<u64> {
    restart_meta(restart).ok()?["iteration"].as_u64()
}

/// How a run starts from a previous run's result (ADR 0200 S6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartFrom {
    /// From the previous run's restart file (`rcfd run --continue-from`), whose iteration counter is `iteration`.
    Continue {
        /// The `iteration` of the restart file's `meta`.
        iteration: u64,
    },
    /// Cold; with the note `cold start: <why>` when the in-process evaluator would also have tried a warm start.
    Cold(Option<String>),
}

/// Whether a run of `next` can continue from the restart file `restart` of the run before it (ADR 0200 S6 (b), (c)): a file
/// of the steady engine (SIMPLE/SIMPLEC) without a temperature field or a turbulence state, written for the mesh of `next`. A file of the
/// transient engine is no warm start, as in process (a transient run carries no fields), so it gives no note.
pub fn start_from(restart: &Path, next: &Case) -> StartFrom {
    let cold = |why: String| StartFrom::Cold(Some(format!("cold start: {why}")));
    if !restart.is_file() {
        return cold(format!("the run before left no restart file {}", restart.display()));
    }
    let meta = match restart_meta(restart) {
        Ok(m) => m,
        Err(e) => return cold(format!("the restart file {} does not read: {e}", restart.display())),
    };
    if meta["engine"].as_str().unwrap_or("steady") != "steady" {
        return StartFrom::Cold(None);
    }
    if let Some(model) = meta["turbulence"].as_str() {
        // ADR 1383 D6: as before such files existed, so that a study keeps its numbers
        return cold(format!(
            "a warm start carries velocity and pressure only; the restart file holds the state of the turbulence model {model}"
        ));
    }
    if meta["energy"].as_bool().unwrap_or(false) {
        return cold(
            "a warm start carries velocity and pressure only; the restart file holds a temperature field".into(),
        );
    }
    match rcfd_api::sim::build_mesh(next) {
        Ok(m) if meta["mesh_hash"].as_str() == Some(format!("{:016x}", m.content_hash()).as_str()) => {
            StartFrom::Continue {
                iteration: meta["iteration"].as_u64().unwrap_or(0),
            }
        }
        Ok(_) => cold("the restart file was written for another mesh".into()),
        Err(d) => cold(format!(
            "the mesh of the case does not build: {}",
            d.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")
        )),
    }
}

/// The names of the states between two iterations that `next` reads and the restart file `restart` lacks (F-1317, ADR 1395): a
/// run that continues from it starts them anew and reaches the same solution by other iterates. A file of an rcfd before that
/// ADR lacks them all, and `solver_version` does not tell the two apart, so an adopted run says it too.
pub fn start_lacks(restart: &Path, next: &Case) -> Vec<String> {
    let lacks = rcfd_api::sim::Simulation::new(next)
        .ok()
        .and_then(|s| s.restart_lacks(restart).ok())
        .unwrap_or_default();
    lacks.into_iter().map(String::from).collect()
}

/// What a run must record to be the evaluation of a study's candidate at a condition (ADR 0201 S1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunKey {
    /// The tags (ADR 0189 S6).
    pub tags: RunTags,
    /// `case` of `run.json`: the base case's project-relative path.
    pub case: String,
    /// `hash_bytes` of the base case file's bytes now.
    pub case_snapshot_hash: String,
    /// `settings.set`: the entries, in order.
    pub set: Vec<String>,
    /// `settings.continue_from` and `settings.max_steps` (ADR 0200).
    pub launch: LaunchSettings,
    /// The `solver_version` a new run would record.
    pub solver_version: String,
}

impl RunKey {
    /// Whether the record `rec` is this evaluation: every item of the key equal (absent as absent).
    pub fn matches(&self, rec: &RunRecord) -> bool {
        let set: Option<Vec<String>> = serde_json::from_value(rec.settings["set"].clone()).ok();
        rec.study == self.tags.study
            && rec.variant == self.tags.variant
            && rec.condition == self.tags.condition
            && rec.case == self.case
            && rec.case_snapshot_hash == self.case_snapshot_hash
            && set.as_ref() == Some(&self.set)
            && LaunchSettings::of(rec).ok().as_ref() == Some(&self.launch)
            && rec.solver_version == self.solver_version
    }
}

/// The run to adopt for `key` among `runs` (ADR 0201 S2): of the matches that are not `failed` or `cancelled`, the newest
/// `finished` one, else the newest of the others (`queued`, `running` or `paused`; newest: the largest run id).
pub fn choose<'a>(key: &RunKey, runs: &'a [(RunRecord, RunStatus)]) -> Option<&'a RunRecord> {
    let live = || {
        runs.iter()
            .filter(|(rec, st)| !matches!(st.state, RunState::Failed | RunState::Cancelled) && key.matches(rec))
    };
    live()
        .filter(|(_, st)| st.state == RunState::Finished)
        .map(|(rec, _)| rec)
        .max_by(|a, b| a.id.cmp(&b.id))
        .or_else(|| live().map(|(rec, _)| rec).max_by(|a, b| a.id.cmp(&b.id)))
}

/// The runs of a project as a study's call finds them (ADR 0201 S3): every run folder's `run.json` and `status.json`; a
/// folder that does not read is skipped.
#[derive(Debug, Default)]
pub struct RunIndex {
    runs: Vec<(RunRecord, RunStatus)>,
}

impl RunIndex {
    /// Read the runs of `runs`' project.
    pub fn read(runs: &RunService) -> RunIndex {
        let root = runs.project().join("runs");
        let mut ids: Vec<String> = std::fs::read_dir(&root)
            .map(|rd| {
                rd.filter_map(|e| e.ok()?.file_name().into_string().ok())
                    .filter(|n| rcfd_project::runid::is_run_id(n))
                    .collect()
            })
            .unwrap_or_default();
        ids.sort();
        let read = |id: &str| -> Option<(RunRecord, RunStatus)> {
            let dir = root.join(id);
            let rec: RunRecord = rcfd_project::atomic::read_json(&dir.join("run.json")).ok()?;
            let st: RunStatus = rcfd_project::atomic::read_json(&dir.join("status.json")).ok()?;
            Some((rec, st))
        };
        RunIndex {
            runs: ids.iter().filter_map(|id| read(id)).collect(),
        }
    }

    /// Only the runs made under the numerical defaults `n` (`rcfd_project::records::NUMERIC_DEFAULTS`): with other defaults the
    /// same case text gives another result, so such a run is no evaluation of a study now (ADR 1386 D4).
    pub fn with_defaults(mut self, n: u64) -> RunIndex {
        self.runs
            .retain(|(rec, _)| rcfd_project::records::numeric_defaults_of(&rec.settings) == n);
        self
    }

    /// The number of runs read.
    pub fn len(&self) -> usize {
        self.runs.len()
    }

    /// No run read.
    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
    }

    /// The run to adopt for `key` ([`choose`]).
    pub fn adopt(&self, key: &RunKey) -> Option<&RunRecord> {
        choose(key, &self.runs)
    }

    /// [`RunIndex::adopt`] among the runs that `same` accepts (ADR 1673 amendment 4: the meshes that a run changes to).
    pub fn adopt_if(&self, key: &RunKey, same: impl Fn(&RunRecord) -> bool) -> Option<RunRecord> {
        let of_key = self.runs.iter().filter(|(rec, _)| key.matches(rec) && same(rec));
        let runs: Vec<(RunRecord, RunStatus)> = of_key.cloned().collect();
        choose(key, &runs).cloned()
    }
}

/// What the key of a study's runs takes from the project and the solver once per call (ADR 0201 S1, S3).
struct Adoption {
    index: RunIndex,
    case: String,
    case_snapshot_hash: String,
    solver_version: String,
}

/// The dotted path of the first place where `a` and `b` differ (`None` when equal).
fn first_difference(a: &Value, b: &Value, at: &str) -> Option<String> {
    let join = |k: &str| {
        if at.is_empty() {
            k.to_string()
        } else {
            format!("{at}.{k}")
        }
    };
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for (k, v) in x {
                match y.get(k) {
                    Some(w) => {
                        if let Some(d) = first_difference(v, w, &join(k)) {
                            return Some(d);
                        }
                    }
                    None => return Some(join(k)),
                }
            }
            y.keys().find(|k| !x.contains_key(*k)).map(|k| join(k))
        }
        _ if a == b => None,
        _ => Some(if at.is_empty() {
            "(the whole tree)".into()
        } else {
            at.to_string()
        }),
    }
}

/// One run made or adopted by an evaluator of this module.
#[derive(Debug, Clone, Default)]
struct Made {
    run: String,
    variant: Option<String>,
    condition: Option<String>,
    point: Option<usize>,
    continue_from: Option<String>,
    state: String,
    adopted: bool,
    /// What the restart file it continued from lacks ([`start_lacks`]).
    start_lacks: Vec<String>,
}

/// The set-up diagnostics of an ended run from its folder (ADR 1407 D3, D4): the `rules` of its pre-launch check, the list of
/// `rcfd check`; when that file does not give them, the set-up warnings of the `start` event of its status stream, or nothing,
/// with the reason.
fn rules_of_run(dir: &Path) -> (Vec<RuleDiagnostic>, Option<(Short, String)>) {
    let check = std::fs::read_to_string(dir.join(extra::CHECK))
        .map_err(|e| format!("cannot be read: {e}"))
        .and_then(|t| {
            let ev = t.lines().find_map(|l| serde_json::from_str::<Value>(l).ok());
            let ev = ev.ok_or("holds no whole check event")?;
            let rules = ev["rules"].as_array().ok_or("has no field rules")?;
            let list: Option<Vec<RuleDiagnostic>> = rules.iter().map(RuleDiagnostic::from_json).collect();
            list.ok_or_else(|| "has a rule entry of an unknown form".to_string())
        });
    let why = match check {
        Ok(list) => return (list, None),
        Err(m) => format!("{} {m}", extra::CHECK),
    };
    // the first line of the stream; the warnings as `rules::warnings_json` writes them
    let start = std::fs::File::open(dir.join(extra::SOLVER_STREAM)).ok().and_then(|f| {
        let line = std::io::BufRead::lines(std::io::BufReader::new(f)).next()?.ok()?;
        serde_json::from_str::<Value>(&line).ok()
    });
    let start = start.filter(|v| v["event"] == "start");
    let Some(warnings) = start.as_ref().and_then(|v| v["info"]["warnings"].as_array()) else {
        let why = format!("{why}; {} has no start event with warnings", extra::SOLVER_STREAM);
        return (Vec::new(), Some((Short::None, why)));
    };
    let text = |w: &Value, k: &str| w[k].as_str().unwrap_or_default().to_string();
    let list = warnings.iter().map(|w| RuleDiagnostic {
        id: text(w, "rule"),
        severity: Severity::Warning,
        category: text(w, "category"),
        path: text(w, "path"),
        message: text(w, "message"),
        fix: None,
    });
    (list.collect(), Some((Short::RunStart, why)))
}

/// What the two evaluators share: the run service, the base case file, the list of the runs they made, and for a study the
/// runs it may adopt (ADR 0201).
struct Queue<'s> {
    runs: &'s RunService,
    root: PathBuf,
    base_path: PathBuf,
    made: &'s Mutex<Vec<Made>>,
    adoption: Option<Adoption>,
    /// Takes the set-up diagnostics of the runs (ADR 1407 D3).
    rules: Arc<CaseRules>,
}

/// One run waited for: its result, its id, the iteration it started at (the restart file's, ADR 0200 S7, amendment 1) and,
/// when `rcfd run` could not load the restart file it was to continue from, the run's reason (ADR 0200 S6).
struct Ran {
    metrics: Value,
    reason: String,
    run: Option<String>,
    start_iteration: u64,
    load_failure: Option<String>,
}

impl Queue<'_> {
    fn run_dir(&self, id: &str) -> PathBuf {
        self.root.join("runs").join(id)
    }

    /// `runs/<id>/output/restart.rcfd`, the restart file run `id` leaves.
    fn restart_file(&self, id: &str) -> PathBuf {
        self.run_dir(id).join(extra::OUTPUT).join("restart.rcfd")
    }

    /// Record what run `id` started without ([`start_lacks`] of the restart file of run `from`), and the note for its message.
    fn note_lacks(&self, id: Option<&String>, from: &str, next: &Case) -> Option<String> {
        let lacks = start_lacks(&self.restart_file(from), next);
        if lacks.is_empty() {
            return None;
        }
        let note = format!(
            "the run continued without {} (not in the restart file)",
            lacks.join(", ")
        );
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(m) = made.iter_mut().rev().find(|m| Some(&m.run) == id) {
            m.start_lacks = lacks;
        }
        Some(note)
    }

    /// The base case file read as `rcfd run` reads it, with `set` applied as `rcfd run --set` applies it.
    fn case_of(&self, set: &[String]) -> Result<Case, String> {
        let text = std::fs::read_to_string(&self.base_path)
            .map_err(|e| format!("cannot read the base case {}: {e}", self.base_path.display()))?;
        let dir = self.base_path.parent().unwrap_or(&self.root);
        let mut case = crate::plan::parse_case(&text, dir, Some(&self.root)).map_err(|d| {
            format!(
                "the base case does not read: {}",
                d.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")
            )
        })?;
        for e in set {
            rcfd_api::chain::apply_set(&mut case, e).map_err(|e| e.to_string())?;
        }
        Ok(case)
    }

    /// Check that the base case file with `set` gives the settings tree of `want` (ADR 0189 S4).
    fn check_tree(&self, want: &Case, set: &[String], whose: &str) -> Result<(), String> {
        let got = self.case_of(set)?;
        if let Some((_, m)) = crate::meshes::later_outside(&self.root, &got) {
            return Err(format!("the {whose} case is refused: {m}; no run was made"));
        }
        match first_difference(&want.tree.to_json(), &got.tree.to_json(), "") {
            Some(at) => Err(format!(
                "the run's settings would differ from the {whose} case at {at}; no run was made"
            )),
            None => Ok(()),
        }
    }

    /// Queue a run of the base case file with `set`, `launch` and `tags`, recorded in the list of runs; for a study, a run
    /// of the project that already is this evaluation is adopted instead (ADR 0201 S1 to S3).
    fn queue(&self, set: &[String], launch: &LaunchSettings, tags: &RunTags, mut made: Made) -> Result<String, String> {
        if let Some(a) = self.adoption.as_ref().filter(|_| tags.study.is_some()) {
            let key = RunKey {
                tags: tags.clone(),
                case: a.case.clone(),
                case_snapshot_hash: a.case_snapshot_hash.clone(),
                set: set.to_vec(),
                launch: launch.clone(),
                solver_version: a.solver_version.clone(),
            };
            let text = std::fs::read(&self.base_path).unwrap_or_default();
            let dir = self.base_path.parent().unwrap_or(&self.root);
            let same = |rec: &RunRecord| rcfd_runner::mesh::same_meshes(rec, &text, &self.base_path, dir, set);
            if let Some(rec) = a.index.adopt_if(&key, same) {
                made.run = rec.id.clone();
                made.continue_from = launch.continue_from.clone();
                made.state = self.runs.status(&rec.id).map(|st| state_name(st.state))?;
                made.adopted = true;
                self.made.lock().unwrap_or_else(|e| e.into_inner()).push(made);
                return Ok(rec.id.clone());
            }
        }
        let settings = RunSettings {
            set: set.to_vec(),
            ..RunSettings::default()
        };
        let id = self
            .runs
            .submit_with(&self.base_path, &settings, launch, tags)
            .map_err(|e| format!("the run could not be queued: {e}"))?;
        made.run = id.clone();
        made.continue_from = launch.continue_from.clone();
        made.state = "queued".into();
        self.made.lock().unwrap_or_else(|e| e.into_inner()).push(made);
        Ok(id)
    }

    fn note_state(&self, id: &str, state: &str) {
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(m) = made.iter_mut().find(|m| m.run == id) {
            m.state = state.to_string();
        }
    }

    /// Wait for run `id` (no time limit, as in process; `cancel_run` ends it): its `metrics.json` and status reason.
    fn wait_end(&self, id: &str) -> Result<(Value, String), String> {
        let mut checked = Instant::now();
        loop {
            let st = self.runs.status(id)?;
            if st.state.is_terminal() {
                let file = self.run_dir(id).join("metrics.json");
                let metrics: Value = std::fs::read(&file)
                    .ok()
                    .and_then(|b| serde_json::from_slice(&b).ok())
                    .unwrap_or(Value::Null);
                self.note_state(id, &state_name(st.state));
                return Ok((metrics, st.reason.unwrap_or_default()));
            }
            if checked.elapsed() >= RUNNER_CHECK {
                checked = Instant::now();
                if !self.runs.runner_running() {
                    if let Err(e) = self.runs.ensure_runner() {
                        return Err(format!(
                            "the project's run service stopped and did not start again: {e}; run {id} stays queued"
                        ));
                    }
                }
            }
            std::thread::sleep(POLL);
        }
    }

    /// Wait for run `id` of `case` (its key and index in [`CaseRules`]), queued with `launch` and continued at
    /// `start_iteration` (0 for a cold run), and read what [`Ran`] holds; its set-up diagnostics are filed.
    fn ran(
        &self,
        id: String,
        launch: &LaunchSettings,
        start_iteration: u64,
        case: (&str, usize),
    ) -> Result<Ran, String> {
        let ended = self.wait_end(&id);
        match rules_of_run(&self.run_dir(&id)) {
            (list, None) => self.rules.file(case.0, case.1, list),
            (list, Some((from, why))) => self
                .rules
                .file_short(case.0, case.1, list, from, format!("run {id}: {why}")),
        }
        let (metrics, reason) = ended?;
        let continued = launch.continue_from.is_some();
        let no_result = metrics.get("solver_finish").filter(|f| f.is_object()).is_none();
        let load_failure =
            (continued && no_result && (reason.contains("--continue-from") || reason.contains("continue_from:")))
                .then(|| reason.clone());
        Ok(Ran {
            metrics,
            reason,
            run: Some(id),
            start_iteration,
            load_failure,
        })
    }
}

/// `note` before `message` (joined with `; `).
fn with_note(note: Option<String>, message: String) -> String {
    match note {
        Some(n) if message.is_empty() => n,
        Some(n) => format!("{n}; {message}"),
        None => message,
    }
}

/// The note of a continued run that ended at the iteration cap (ADR 0200 S7, Q6).
fn cap_note(start_iteration: u64) -> String {
    format!("the run continued at iteration {start_iteration} (--continue-from keeps the iteration cap)")
}

/// The evaluator of a study on the project's runner (ADR 0189 S4, ADR 0200 S5, S6): one tagged run per operating condition
/// of a candidate, all queued together, or with a chain one after another, each continued from the one before when its
/// restart file fits; each waited for and read from its `metrics.json`.
pub struct RunnerEvaluator<'s> {
    q: Queue<'s>,
    study: String,
    in_process: CaseEvaluator,
    chain: bool,
    max_steps: Option<u64>,
}

impl RunnerEvaluator<'_> {
    fn fail(label: &str, message: String) -> CondResult {
        CondResult::failure(label, "failed", message)
    }

    fn tags(&self, variant: &str, label: &str) -> RunTags {
        RunTags {
            study: Some(self.study.clone()),
            variant: Some(variant.to_string()),
            condition: Some(label.to_string()),
        }
    }

    fn launch(&self, continue_from: Option<String>) -> LaunchSettings {
        LaunchSettings {
            continue_from,
            max_steps: self.max_steps,
        }
    }

    /// The candidate's case at `cond` and its entries, checked (ADR 0189 S4), or the condition's failure.
    fn prepare(&self, def: &StudyDef, x: &[f64], cond: &Condition) -> Result<(Case, Vec<String>), CondResult> {
        let label = &cond.label;
        let want = self
            .in_process
            .build_case(def, x, Some(cond))
            .map_err(|m| Self::fail(label, m))?;
        // ADR 1439 D5: over the runner's cell limit no run is submitted
        if let Some(m) = run_over_limit(&want, self.in_process.limits.max_cells) {
            return Err(Self::fail(label, m));
        }
        let mesh = self
            .in_process
            .mesh_settings(def, x)
            .map_err(|m| Self::fail(label, m))?;
        let set = entries_on(def, x, &mesh, cond);
        self.q
            .check_tree(&want, &set, "candidate's")
            .map_err(|m| Self::fail(label, m))?;
        Ok((want, set))
    }

    fn made(variant: &str, label: &str) -> Made {
        Made {
            variant: Some(variant.to_string()),
            condition: Some(label.to_string()),
            ..Made::default()
        }
    }

    /// Queue the run of a prepared condition, continued from `cont` (a run and the iteration of its restart file), and wait
    /// for it.
    fn run_one(
        &self,
        set: &[String],
        variant: &str,
        label: &str,
        cont: Option<(String, u64)>,
        case: (&str, usize),
    ) -> Result<Ran, String> {
        let (cont, start) = cont.map_or((None, 0), |(r, i)| (Some(r), i));
        let launch = self.launch(cont);
        let id = self
            .q
            .queue(set, &launch, &self.tags(variant, label), Self::made(variant, label))?;
        // a runner that cannot start is reported by the wait
        let _ = self.q.runs.ensure_runner();
        self.q.ran(id, &launch, start, case)
    }

    /// Condition `i` of a chained candidate (ADR 0200 S6): after the run of the condition before (`prev`, when it was
    /// usable) has ended, continued from it when its restart file fits, else cold; the condition's result and its run.
    fn chained(
        &self,
        def: &StudyDef,
        x: &[f64],
        i: usize,
        variant: &str,
        prev: Option<&str>,
    ) -> (CondResult, Option<String>) {
        let cond = &def.conditions[i];
        let label = &cond.label;
        let key = key_of(x);
        let case = (key.as_str(), i);
        let (want, set) = match self.prepare(def, x, cond) {
            Ok(v) => v,
            Err(r) => return (r, None),
        };
        let (cont, mut note) = match prev {
            None => (None, None),
            Some(p) => match start_from(&self.q.restart_file(p), &want) {
                StartFrom::Continue { iteration } => (Some((p.to_string(), iteration)), None),
                StartFrom::Cold(n) => (None, n),
            },
        };
        let continued = cont.is_some();
        let mut ran = match self.run_one(&set, variant, label, cont, case) {
            Ok(r) => r,
            Err(m) => return (Self::fail(label, m), None),
        };
        if let Some(why) = ran.load_failure.take() {
            // rcfd run could not load the restart file (an engine or a turbulence model it does not fit): once more, cold
            note = Some(format!("cold start: {why}"));
            ran = match self.run_one(&set, variant, label, None, case) {
                Ok(r) => r,
                Err(m) => return (Self::fail(label, m), None),
            };
        }
        if let (Some(p), true) = (prev, continued && note.is_none()) {
            note = self.q.note_lacks(ran.run.as_ref(), p, &want);
        }
        let mut r = cond_result_from(label, &ran.metrics, &ran.reason, ran.start_iteration);
        if ran.start_iteration > 0 && r.status == PointStatus::NotConverged.name() {
            r.message = with_note(Some(cap_note(ran.start_iteration)), r.message);
        }
        r.message = with_note(note, r.message);
        (r, ran.run)
    }
}

impl Evaluator for RunnerEvaluator<'_> {
    fn evaluate(&self, def: &StudyDef, x: &[f64]) -> Vec<CondResult> {
        let key = key_of(x);
        (0..def.conditions.len()).for_each(|i| self.q.rules.start(&key, i));
        // ADR 1371 D3, D4: a candidate without a usable mesh of its own makes no run
        if let Some(e) = self.in_process.mesh_over_limit(def, x) {
            return CondResult::all_failed(def, &e);
        }
        if let Err(e) = self.in_process.mesh_ready(def, x) {
            return CondResult::all_failed(def, &e);
        }
        // ADR 1758 D8: nor does one whose shape breaks a limit
        let shape = match self.in_process.shape(def, x) {
            Ok(s) => s,
            Err(e) => return CondResult::all_failed(def, &e),
        };
        if let Some(stopped) = shape.stopped(def) {
            return stopped;
        }
        let mut out = self.runs_of(def, x, &key);
        shape.add_to(&mut out);
        out
    }

    fn mesh_of(&self, def: &StudyDef, x: &[f64]) -> Option<Value> {
        self.in_process.mesh_of(def, x)
    }
}

impl RunnerEvaluator<'_> {
    /// The runs of candidate `x`, one result per condition.
    fn runs_of(&self, def: &StudyDef, x: &[f64], key: &str) -> Vec<CondResult> {
        let variant = variant_name(def, x);
        if self.chain && def.conditions.len() > 1 {
            let mut out = Vec::with_capacity(def.conditions.len());
            let mut prev: Option<String> = None;
            for i in 0..def.conditions.len() {
                let (r, run) = self.chained(def, x, i, &variant, prev.as_deref());
                prev = if r.ok { run } else { None };
                out.push(r);
            }
            return out;
        }
        // ADR 0189 S4: all conditions of the candidate queued together
        let launch = self.launch(None);
        let queued: Vec<Result<String, CondResult>> = def
            .conditions
            .iter()
            .map(|c| {
                let (_, set) = self.prepare(def, x, c)?;
                self.q
                    .queue(
                        &set,
                        &launch,
                        &self.tags(&variant, &c.label),
                        Self::made(&variant, &c.label),
                    )
                    .map_err(|m| Self::fail(&c.label, m))
            })
            .collect();
        if queued.iter().any(Result::is_ok) {
            // a runner that cannot start is reported by the wait, once per run
            let _ = self.q.runs.ensure_runner();
        }
        queued
            .into_iter()
            .zip(&def.conditions)
            .enumerate()
            .map(|(i, (q, c))| match q {
                Ok(id) => match self.q.ran(id, &launch, 0, (key, i)) {
                    Ok(ran) => cond_result_from(&c.label, &ran.metrics, &ran.reason, ran.start_iteration),
                    Err(m) => Self::fail(&c.label, m),
                },
                Err(r) => r,
            })
            .collect()
    }
}

/// The point evaluator of an operating map on the project's runner (ADR 0200 S8): one untagged run per point, the base case
/// file with the map's prefix entries and the point's own, continued from the previous converged point's run when its
/// restart file fits; the state carried to the next point is the id of a converged point's run.
pub struct RunnerMapEvaluator<'s> {
    q: Queue<'s>,
    recorder: &'s Recorder,
    prefix: Vec<(String, Value)>,
    base: Case,
    max_steps: Option<u64>,
    max_cells: usize,
}

impl RunnerMapEvaluator<'_> {
    fn run_one(&self, point: &MapPoint, set: &[String], cont: Option<(String, u64)>) -> Result<Ran, String> {
        let (cont, start) = cont.map_or((None, 0), |(r, i)| (Some(r), i));
        let launch = LaunchSettings {
            continue_from: cont,
            max_steps: self.max_steps,
        };
        let made = Made {
            point: Some(point.index),
            ..Made::default()
        };
        let id = self.q.queue(set, &launch, &RunTags::default(), made)?;
        let _ = self.q.runs.ensure_runner();
        self.q.ran(id, &launch, start, ("", point.index))
    }
}

impl PointEvaluator for RunnerMapEvaluator<'_> {
    type State = String;

    fn run(&self, point: &MapPoint, warm: Option<&String>) -> PointResult<String> {
        self.recorder.flush(false);
        self.q.rules.start("", point.index);
        // the point's case as `CaseMapEvaluator::run` builds it
        let mut want = self.base.clone();
        for (path, v) in &point.set {
            if let Err(e) = rcfd_api::study::apply_value(&mut want, path, v) {
                return PointResult::failed(format!("{path}: {e}"));
            }
        }
        let set: Vec<String> = self
            .prefix
            .iter()
            .chain(&point.set)
            .map(|(p, v)| set_entry(p, v))
            .collect();
        if let Err(m) = self.q.check_tree(&want, &set, "point's") {
            return PointResult::failed(m);
        }
        // ADR 1439 D5: over the runner's cell limit no run is submitted
        if let Some(m) = run_over_limit(&want, self.max_cells) {
            return PointResult {
                exit_code: exit::INVALID,
                ..PointResult::failed(m)
            };
        }
        let (cont, mut note) = match warm {
            None => (None, None),
            Some(p) => match start_from(&self.q.restart_file(p), &want) {
                StartFrom::Continue { iteration } => (Some((p.clone(), iteration)), None),
                StartFrom::Cold(n) => (None, n),
            },
        };
        let mut warm_applied = cont.is_some();
        let mut ran = match self.run_one(point, &set, cont) {
            Ok(r) => r,
            Err(m) => return PointResult::failed(m),
        };
        if let Some(why) = ran.load_failure.take() {
            note = Some(format!("cold start: {why}"));
            warm_applied = false;
            ran = match self.run_one(point, &set, None) {
                Ok(r) => r,
                Err(m) => return PointResult::failed(m),
            };
        }
        if let (Some(p), true) = (warm, warm_applied) {
            note = self.q.note_lacks(ran.run.as_ref(), p, &want);
        }
        let Some(run) = case_run(&ran.metrics, &ran.reason, ran.start_iteration) else {
            let why = if ran.reason.is_empty() {
                "the run ended without a solver result".to_string()
            } else {
                ran.reason.clone()
            };
            let mut r = PointResult::failed(with_note(note, why));
            r.warm_applied = warm_applied;
            return r;
        };
        let status = run.status();
        let usable = status == PointStatus::Converged;
        let mut message = run.message.clone();
        if ran.start_iteration > 0 && status == PointStatus::NotConverged {
            message = with_note(Some(cap_note(ran.start_iteration)), message);
        }
        PointResult {
            status,
            exit_code: run.exit_code,
            state_name: run.state.clone(),
            iterations: run.iterations,
            metrics: if usable {
                run.metrics.into_iter().collect()
            } else {
                Vec::new()
            },
            message: with_note(note, message),
            warm_applied,
            state: if usable { ran.run } else { None },
        }
    }
}

/// `path` relative to the project `root`, both canonical (`None` when outside it); a path that does not exist yet is taken
/// from its nearest existing folder.
pub(crate) fn in_project(root: &Path, path: &Path) -> Option<String> {
    let root = rcfd_project::paths::canonicalize(root).ok()?;
    let mut rest = Vec::new();
    let mut at = path;
    let p = loop {
        match rcfd_project::paths::canonicalize(at) {
            Ok(c) => break rest.iter().rev().fold(c, |c: PathBuf, n| c.join(n)),
            Err(_) => {
                rest.push(at.file_name()?.to_os_string());
                at = at.parent()?;
            }
        }
    };
    rcfd_project::paths::rel_string(&root, &p).filter(|r| !r.is_empty())
}

/// The bytes of `path` and their hash.
fn read_hashed(path: &Path) -> Option<(Vec<u8>, String)> {
    let b = std::fs::read(path).ok()?;
    let h = hash_bytes(&b);
    Some((b, h))
}

/// What a design call stored and has no journal line yet (ADR 0794 D2, D3, D5).
#[derive(Debug)]
enum Stored {
    /// The records of a study's `evaluations.jsonl` from byte `pos` on.
    Study {
        store: PathBuf,
        path: String,
        study: String,
        params: Vec<String>,
        pos: usize,
    },
    /// The rows of an operating map's `map.json` from row `seen` on; `table` is the file as it stood when it was last looked
    /// at (its time and hash).
    Map {
        dir: PathBuf,
        path: String,
        seen: usize,
        table: Option<(Option<SystemTime>, String)>,
    },
}

/// Writes the `design_recorded` lines of one design call (ADR 0794): [`Recorder::flush`] writes one for each evaluation or map
/// point stored since the last one, in order. Best effort, as the journal is.
#[derive(Debug)]
struct Recorder {
    root: PathBuf,
    origin: Origin,
    stored: Mutex<Option<Stored>>,
}

impl Recorder {
    /// The recorder of a call that stores into the study at `dir` (`None` for a call that stores no evaluation there).
    fn new(root: &Path, origin: Origin, dir: Option<PathBuf>) -> Recorder {
        let stored = dir.and_then(|d| {
            let study = in_project(root, &d)?;
            let store = d.join("evaluations.jsonl");
            let before = std::fs::read(&store).unwrap_or_default();
            let params = std::fs::read(d.join("study.json"))
                .ok()
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                .and_then(|v| {
                    let names = v["parameters"].as_array()?.iter();
                    Some(names.filter_map(|p| p["name"].as_str().map(String::from)).collect())
                })
                .unwrap_or_default();
            Some(Stored::Study {
                path: format!("{study}/evaluations.jsonl"),
                store,
                study,
                params,
                pos: before.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1),
            })
        });
        Recorder {
            root: root.to_path_buf(),
            origin,
            stored: Mutex::new(stored),
        }
    }

    /// Record the points of the map about to run in `dir`.
    fn map(&self, dir: &Path) {
        let stored = in_project(&self.root, dir).map(|rel| Stored::Map {
            dir: dir.to_path_buf(),
            path: format!("{rel}/map.json"),
            seen: 0,
            table: map_table(dir).map(|(sig, _)| sig),
        });
        *self.stored.lock().unwrap_or_else(|e| e.into_inner()) = stored;
    }

    /// The line of a file the call wrote (ADR 0794 D4): `file`, and `more` beside it.
    fn created(&self, file: &Path, more: Option<&Path>, study: Option<String>) {
        let Some((path, (_, hash))) = in_project(&self.root, file).zip(read_hashed(file)) else {
            return;
        };
        let mut m = Map::new();
        m.insert("path".into(), json!(path));
        m.insert("hash".into(), json!(hash));
        if let Some(f) = more.and_then(|f| self.file(f)) {
            m.insert("files".into(), json!([f]));
        }
        if let Some(s) = study {
            m.insert("study".into(), json!(s));
        }
        append(&self.root, "design_created", &self.origin, m);
    }

    /// `{path, hash}` of a file of the project.
    fn file(&self, f: &Path) -> Option<Value> {
        let (path, (_, hash)) = in_project(&self.root, f).zip(read_hashed(f))?;
        Some(json!({"path": path, "hash": hash}))
    }

    /// One `design_recorded` line per evaluation or point stored since the last call. `end`: the call has returned, so a
    /// map's `map.meta.json` is written.
    fn flush(&self, end: bool) {
        let mut g = self.stored.lock().unwrap_or_else(|e| e.into_inner());
        match g.as_mut() {
            Some(Stored::Study {
                store,
                path,
                study,
                params,
                pos,
            }) => {
                let len = std::fs::metadata(&store).map_or(0, |m| m.len());
                if len <= *pos as u64 {
                    return;
                }
                let Ok(bytes) = std::fs::read(&store) else { return };
                while let Some(n) = bytes.get(*pos..).and_then(|b| b.iter().position(|&c| c == b'\n')) {
                    let line = &bytes[*pos..*pos + n];
                    *pos += n + 1;
                    // the header line has no index
                    let Some((rec, index)) = serde_json::from_slice::<Value>(line)
                        .ok()
                        .and_then(|r| r["index"].as_u64().map(|i| (r, i)))
                    else {
                        continue;
                    };
                    let mut m = Map::new();
                    m.insert("path".into(), json!(path));
                    m.insert("hash".into(), json!(hash_bytes(&bytes[..*pos])));
                    m.insert("study".into(), json!(study));
                    m.insert("variant".into(), json!(variant_of(params, &rec["params"])));
                    m.insert("index".into(), json!(index));
                    m.insert("source".into(), rec["source"].clone());
                    let conds = rec["conditions"].as_array().cloned().unwrap_or_default();
                    let ok = !conds.is_empty() && conds.iter().all(|c| c["ok"] == true);
                    m.insert("ok".into(), json!(ok));
                    let conds = conds
                        .iter()
                        .map(|c| json!({"condition": c["label"], "status": c["status"]}));
                    put_list(&mut m, "conditions", conds.collect());
                    append(&self.root, "design_recorded", &self.origin, m);
                }
            }
            Some(Stored::Map { dir, path, seen, table }) => {
                let Some((sig, v)) = map_table(dir) else { return };
                if table.as_ref() == Some(&sig) {
                    return;
                }
                let hash = sig.1.clone();
                *table = Some(sig);
                let rows = v["points"].as_array().cloned().unwrap_or_default();
                for (i, r) in rows.iter().enumerate().skip(*seen) {
                    let mut m = Map::new();
                    m.insert("path".into(), json!(path));
                    m.insert("hash".into(), json!(hash));
                    let mut files: Vec<Value> = self.file(&dir.join("map.csv")).into_iter().collect();
                    if end && i + 1 == rows.len() {
                        files.extend(self.file(&dir.join("map.meta.json")));
                    }
                    m.insert("files".into(), json!(files));
                    m.insert("point".into(), r["point"].clone());
                    m.insert("label".into(), r["label"].clone());
                    m.insert("ok".into(), json!(r["status"] == "converged"));
                    m.insert("status".into(), r["status"].clone());
                    append(&self.root, "design_recorded", &self.origin, m);
                }
                *seen = rows.len().max(*seen);
            }
            None => {}
        }
    }
}

/// A map's `map.json`: its time and hash, and its content.
fn map_table(dir: &Path) -> Option<((Option<SystemTime>, String), Value)> {
    let file = dir.join("map.json");
    let t = std::fs::metadata(&file).ok()?.modified().ok();
    let (bytes, hash) = read_hashed(&file)?;
    Some(((t, hash), serde_json::from_slice(&bytes).ok()?))
}

/// The `variant` of a stored record, as its runs' tag ([`variant_name`]): its parameters in the order `names` of the study.
fn variant_of(names: &[String], params: &Value) -> String {
    let text = |n: &String| format!("{n}={}", params[n.as_str()]);
    names.iter().map(text).collect::<Vec<_>>().join(",")
}

/// An evaluator that first writes the journal lines of what was stored before it (ADR 0794 D5).
struct Journaled<'s> {
    inner: Box<dyn Evaluator + 's>,
    recorder: &'s Recorder,
    /// Links what it evaluates to the runs in `made` (ADR 1610 D1).
    links: Links,
    made: &'s Mutex<Vec<Made>>,
}

impl Evaluator for Journaled<'_> {
    fn evaluate(&self, def: &StudyDef, x: &[f64]) -> Vec<CondResult> {
        self.recorder.flush(false);
        let out = self.inner.evaluate(def, x);
        let variant = variant_name(def, x);
        for r in &out {
            let run = last_run(self.made, |m| {
                m.variant.as_ref() == Some(&variant) && m.condition.as_ref() == Some(&r.label)
            });
            self.links.evaluation(def, x, r, run);
        }
        out
    }

    fn mesh_of(&self, def: &StudyDef, x: &[f64]) -> Option<Value> {
        self.inner.mesh_of(def, x)
    }
}

/// The last run in `made` that `of` holds for: after a cold second try, the one whose result was taken.
fn last_run(made: &Mutex<Vec<Made>>, of: impl Fn(&Made) -> bool) -> Option<String> {
    let made = made.lock().unwrap_or_else(|e| e.into_inner());
    made.iter().rev().find(|m| of(m)).map(|m| m.run.clone())
}

/// A map's evaluator that links each point to its run (ADR 1610 D1).
struct LinkedPoints<'s> {
    inner: RunnerMapEvaluator<'s>,
    links: Links,
}

impl PointEvaluator for LinkedPoints<'_> {
    type State = String;

    fn run(&self, point: &MapPoint, warm: Option<&String>) -> PointResult<String> {
        let out = self.inner.run(point, warm);
        let run = last_run(self.inner.q.made, |m| m.point == Some(point.index));
        self.links.point(point, &out, run);
        out
    }
}

/// The MCP tool of a design method: the `who` of its journal lines.
fn tool_of(method: &str) -> String {
    match method {
        "design.run_map" => "design_run_operating_map".into(),
        m => m.replace('.', "_"),
    }
}

/// The evaluator source of a project (ADR 0189 S3, ADR 0200 S5, S8): the runner's evaluators when the base case lies in
/// the project, else the in-process evaluator with the reason; it keeps what it chose and the runs it made for the result,
/// and writes the journal lines of what the call stores.
pub struct RunnerSource<'w> {
    ws: &'w Workspace,
    runs: RunService,
    /// The tool, for the journal lines of what it makes.
    who: String,
    recorder: Recorder,
    made: Mutex<Vec<Made>>,
    chosen: Mutex<Option<Result<(), String>>>,
    /// The cell limit of the runs on the runner (ADR 1439 D5); `usize::MAX` = none.
    max_cells: usize,
}

impl<'w> RunnerSource<'w> {
    /// The source of `ws` for a call of `method` that stores into the study at `dir`, when it does.
    fn new(ws: &'w Workspace, method: &str, dir: Option<PathBuf>, max_cells: Option<usize>) -> Self {
        let who = tool_of(method);
        RunnerSource {
            ws,
            runs: ws.runs.by(&who, None),
            recorder: Recorder::new(ws.root(), ws.origin(&who, None), dir),
            who,
            made: Mutex::new(Vec::new()),
            chosen: Mutex::new(None),
            max_cells: max_cells.unwrap_or(usize::MAX),
        }
    }

    /// [`in_project`] of this project.
    fn in_project(&self, path: &Path) -> Option<String> {
        in_project(self.ws.root(), path)
    }

    /// Why the runner cannot make this study's evaluations (ADR 0200 S5), or its project-relative folder when it can.
    fn runner_folder(&self, study: &StudyRun<'_>) -> Result<String, String> {
        if self.in_project(study.base_path).is_none() {
            return Err(format!(
                "the base case {} is not in the project, so the runner cannot run it",
                study.base_path.display()
            ));
        }
        self.in_project(study.dir)
            .ok_or_else(|| format!("the study folder {} is not in the project", study.dir.display()))
    }

    /// Why the runner cannot run this map's points (ADR 0200 S8), or nothing.
    fn map_rule(&self, base_path: &Path, out_dir: &Path) -> Result<(), String> {
        if self.in_project(base_path).is_none() {
            return Err(format!(
                "the base case {} is not in the project, so the runner cannot run it",
                base_path.display()
            ));
        }
        if self.in_project(out_dir).is_none() {
            return Err(format!("the map folder {} is not in the project", out_dir.display()));
        }
        Ok(())
    }

    fn choose(&self, c: Result<(), String>) {
        *self.chosen.lock().unwrap_or_else(|e| e.into_inner()) = Some(c);
    }

    fn queue(&self, base_path: &Path, adoption: Option<Adoption>, rules: &Arc<CaseRules>) -> Queue<'_> {
        Queue {
            runs: &self.runs,
            root: self.ws.root().to_path_buf(),
            base_path: base_path.to_path_buf(),
            made: &self.made,
            adoption,
            rules: rules.clone(),
        }
    }

    /// What adopting a study's runs needs (ADR 0201 S3): the project's runs, read before the runner is made sure of, the
    /// base case's project-relative path and the hash of its bytes, and the solver version.
    fn adoption(&self, base_path: &Path) -> Result<Adoption, RpcError> {
        let bytes = std::fs::read(base_path).map_err(|e| {
            err(
                INTERNAL,
                format!("cannot read the base case {}: {e}", base_path.display()),
            )
        })?;
        Ok(Adoption {
            index: RunIndex::read(&self.ws.runs).with_defaults(rcfd_project::records::NUMERIC_DEFAULTS),
            case: self
                .in_project(base_path)
                .unwrap_or_else(|| base_path.display().to_string()),
            case_snapshot_hash: rcfd_project::records::hash_bytes(&bytes),
            solver_version: self
                .ws
                .runs
                .solver_version()
                .unwrap_or_else(|| rcfd_project::records::UNKNOWN_SOLVER_VERSION.to_string()),
        })
    }

    fn ensure_runner(&self) -> Result<(), RpcError> {
        self.ws
            .runs
            .ensure_runner()
            .map_err(|e| err(INTERNAL, format!("the project's run service did not start: {e}")))
    }

    /// Add what the source chose to the method's result (ADR 0189 S7, ADR 0200 S10; with `adopting`, a study's call, the
    /// count of the runs it adopted, ADR 0201 S4).
    fn annotate(&self, out: &mut Value, adopting: bool) {
        let chosen = self.chosen.lock().unwrap_or_else(|e| e.into_inner()).clone();
        match chosen {
            Some(Ok(())) => {
                let made = self.made.lock().unwrap_or_else(|e| e.into_inner());
                let adopted = made.iter().filter(|m| m.adopted).count();
                out["evaluator"] = json!("runner");
                out["runs"] = Value::Array(made.iter().take(MAX_LISTED_RUNS).map(run_object).collect());
                out["runs_total"] = json!(made.len() - adopted);
                if adopting {
                    out["runs_adopted"] = json!(adopted);
                }
            }
            Some(Err(note)) => {
                out["evaluator"] = json!("process");
                out["evaluator_note"] = json!(note);
            }
            None => {}
        }
    }
}

/// The object of one run in a result's `runs` (ADR 0189 S7, ADR 0200 S10).
fn run_object(m: &Made) -> Value {
    let mut o = json!({"run": m.run, "state": m.state});
    if let Some(v) = &m.variant {
        o["variant"] = json!(v);
    }
    if let Some(c) = &m.condition {
        o["condition"] = json!(c);
    }
    if let Some(p) = m.point {
        o["point"] = json!(p);
    }
    if let Some(c) = &m.continue_from {
        o["continue_from"] = json!(c);
    }
    if m.adopted {
        o["adopted"] = json!(true);
    }
    if !m.start_lacks.is_empty() {
        o["start_lacks"] = json!(m.start_lacks);
    }
    o
}

impl EvaluatorSource for RunnerSource<'_> {
    fn evaluator<'s>(&'s self, study: &StudyRun<'_>) -> Result<Option<Box<dyn Evaluator + 's>>, RpcError> {
        let links = Links::new(self.ws.root(), self.in_project(study.dir), study.signature);
        let folder = match self.runner_folder(study) {
            Ok(f) => f,
            Err(note) => {
                self.choose(Err(note));
                // the in-process evaluator as the call makes it, with the journal lines
                return Ok(Some(Box::new(Journaled {
                    inner: Box::new(
                        CaseEvaluator::new(study.base.clone(), study.limits, study.chain)
                            .with_meshes(study.meshes.clone())
                            .with_rules(study.rules.clone()),
                    ),
                    recorder: &self.recorder,
                    links,
                    made: &self.made,
                })));
            }
        };
        let adoption = self.adoption(study.base_path)?;
        self.ensure_runner()?;
        self.choose(Ok(()));
        // ADR 0200 S5: a study's own step cap is the in-process cap of its runs
        let max_steps = study.max_steps.and(study.limits.max_steps).map(|m| m as u64);
        let limits = RunLimits {
            max_cells: self.max_cells,
            ..study.limits
        };
        Ok(Some(Box::new(Journaled {
            inner: Box::new(RunnerEvaluator {
                q: self.queue(study.base_path, Some(adoption), &study.rules),
                study: folder,
                in_process: CaseEvaluator::new(study.base.clone(), limits, study.chain)
                    .with_meshes(study.meshes.clone()),
                chain: study.chain,
                max_steps,
            }),
            recorder: &self.recorder,
            links,
            made: &self.made,
        })))
    }

    fn map_evaluator<'s>(
        &'s self,
        map: &MapRun<'_>,
    ) -> Result<Option<Box<dyn PointEvaluator<State = String> + 's>>, RpcError> {
        // asked after the stored table was looked for, so only for a map that runs
        self.recorder.map(map.out_dir);
        let links = Links::new(self.ws.root(), self.in_project(map.out_dir), "");
        links.map_begins();
        if let Err(note) = self.map_rule(map.base_path, map.out_dir) {
            self.choose(Err(note));
            return Ok(None);
        }
        self.ensure_runner()?;
        self.choose(Ok(()));
        let inner = RunnerMapEvaluator {
            q: self.queue(map.base_path, None, &map.rules),
            recorder: &self.recorder,
            prefix: map.prefix.to_vec(),
            base: map.base.clone(),
            max_steps: map.max_steps.map(|m| m as u64),
            max_cells: self.max_cells,
        };
        Ok(Some(Box::new(LinkedPoints { inner, links })))
    }

    fn map_max_cells(&self, base_path: &Path, out_dir: &Path, max_cells: usize) -> usize {
        match self.map_rule(base_path, out_dir) {
            Ok(()) => self.max_cells,
            Err(_) => max_cells,
        }
    }

    fn meshes(&self) -> Result<Option<Builder>, RpcError> {
        let mut ws = Workspace::open(self.ws.root()).map_err(|e| err(INTERNAL, e))?;
        if let Some(a) = self.ws.actor() {
            ws = ws.with_actor(a.clone());
        }
        Ok(Some(Arc::new(ProjectMeshes::for_tool(ws, &self.who))))
    }
}

impl Workspace {
    /// `design.run_study`, `design.evaluate` or `design.run_map` of the MCP server `svc` in project mode (ADR 0189 S1, ADR
    /// 0200 S8): the candidates or points are evaluated on the project's runner when [`RunnerSource`] can, else in the server
    /// process as before; the result has the method's keys plus `evaluator` and, for the runner, `runs` and `runs_total`
    /// (and for a study `runs_adopted`, ADR 0201 S4), or `evaluator_note` (ADR 0189 S7, ADR 0200 S10). Any other design
    /// method is the service's. Each evaluation the call stored has its journal line when it returns, also with an error, and
    /// so has a study or variant it made (ADR 0794). An answer with values of runs says what became of them (ADR 1610).
    pub fn design_call(&self, svc: &Arc<Service>, method: &str, args: &Value) -> Result<Value, RpcError> {
        let dir = args.get("dir").and_then(Value::as_str);
        let stores = matches!(method, "design.run_study" | "design.evaluate" | "design.record");
        let study = dir.filter(|_| stores).and_then(|d| svc.sandbox_path(d).ok());
        let source = RunnerSource::new(self, method, study, svc.config().runner_max_cells);
        let res = call_with(svc, method, args, &source);
        source.recorder.flush(true);
        let mut out = res?;
        if ON_RUNNER.contains(&method) {
            source.annotate(&mut out, method != "design.run_map");
        }
        let file = |key: &str| out[key].as_str().map(PathBuf::from);
        match method {
            "design.create_study" => {
                if let Some(f) = file("study") {
                    // made from a session: its case is `base.toml` beside it
                    let base = f.with_file_name("base.toml");
                    let base = args.get("base").is_none_or(Value::is_null).then_some(base.as_path());
                    let study = f.parent().and_then(|d| in_project(self.root(), d));
                    source.recorder.created(&f, base, study);
                }
            }
            "design.create_variant" => {
                if let Some(f) = file("path") {
                    source.recorder.created(&f, None, None);
                }
            }
            _ => {}
        }
        self.say_runs(svc, method, args, &mut out);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_difference_names_the_setting() {
        let a = json!({"physics": {"nu": 0.01}, "mesh": {"nx": 2}});
        assert_eq!(first_difference(&a, &a.clone(), ""), None);
        let b = json!({"physics": {"nu": 0.02}, "mesh": {"nx": 2}});
        assert_eq!(first_difference(&a, &b, "").as_deref(), Some("physics.nu"));
        let c = json!({"physics": {"nu": 0.01}, "mesh": {"nx": 2.0}});
        assert_eq!(first_difference(&a, &c, "").as_deref(), Some("mesh.nx"));
        let d = json!({"physics": {"nu": 0.01}});
        assert_eq!(first_difference(&a, &d, "").as_deref(), Some("mesh"));
        assert_eq!(first_difference(&d, &a, "").as_deref(), Some("mesh"));
    }
}
