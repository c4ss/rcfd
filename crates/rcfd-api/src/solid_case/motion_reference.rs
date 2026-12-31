//! F-1074 (ADR 1300): `[transient.speed_history]` that names the motion history of a flow run in place of `times` and
//! `speeds`: `run` (a run of the project the case lies in) with `motion`, or `file`. The times and speeds are the rows of
//! the file `motions/<name>.csv` of F-1072 (D6); the axis and origin of the motion come from the case the run had (D4) and
//! are compared with the solid case's (CP007, D5). The files are read when the model is built, not when the case is read.

use super::{diag, str_at, Diagnostic, DynamicAnalysis, SolidCase, SpeedHistory};
use crate::case::Case;
use crate::motion_history::DIR;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fem::mesh::SolidMesh;
use rcfd_project::project::Project;
use rcfd_project::records::{hash_bytes, RunRecord, RunState, RunStatus};
use rcfd_runner::store::extra::OUTPUT;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The table.
const TABLE: &str = "transient.speed_history";
/// The keys that belong to a reference.
pub(super) const REFERENCE_KEYS: [&str; 4] = ["file", "flow_case", "motion", "run"];
/// How the message of a differing axis or origin starts (ADR 0941; `validate_case` makes it the code).
pub(crate) const CP007: &str = "CP007: ";
/// The tolerance of the axis (the sine of the angle) and of the origin (over the part's largest radius) (D5).
const TOLERANCE: f64 = 1e-6;
/// How far a run may end after the last row, relative to it: the round-off of the flow run's sum of steps (D7).
const END_ROUND_OFF: f64 = 1e-9;
/// The most names a refusal lists.
const MAX_LISTED: usize = 20;

/// A refusal at a key of the table.
type Refusal = (&'static str, String);

fn listed(names: &[String]) -> String {
    match names.len() {
        0 => "none".into(),
        n if n > MAX_LISTED => format!("{} and {} more", names[..MAX_LISTED].join(", "), n - MAX_LISTED),
        _ => names.join(", "),
    }
}

/// The motions with a history in the output directory `output`, sorted.
fn motions_in(output: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(output.join(DIR))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(".csv").map(String::from))
        .collect();
    names.sort();
    names
}

/// A run whose results may be read: it finished, or it was cancelled between two steps (D3).
fn ended(id: &str, state: RunState) -> Result<(), String> {
    let why = match state {
        RunState::Finished | RunState::Cancelled => return Ok(()),
        RunState::Queued => "is queued: it has no history yet",
        RunState::Running => "is running: its history is written when it ends",
        RunState::Paused => "is paused: its history is written when it ends",
        RunState::Failed => "failed: the last speeds of its history are not to be used",
    };
    Err(format!("the run {id} {why}"))
}

/// The case the run in the folder `dir` had: its snapshot with the `set` entries of its record.
fn case_of_run(dir: &Path, record: &RunRecord) -> Result<Case, String> {
    let set = record.settings["set"].as_array().into_iter().flatten();
    let set: Vec<&str> = set.filter_map(Value::as_str).collect();
    read_case(&dir.join("case.snapshot"), record.case.ends_with(".json"), &set)
}

/// A flow case read for its motions; what its other keys mean is not checked.
fn read_case(path: &Path, is_json: bool, set: &[&str]) -> Result<Case, String> {
    let what = || format!("the flow case {}", path.display());
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", what()))?;
    let base = path.parent().unwrap_or(Path::new(""));
    let mut case = crate::validate_case::read_flow(&text, is_json, base, None).map_err(|d| {
        let first = d.first().map(|d| format!("{}: {}", d.path, d.message));
        format!("{} is not valid: {}", what(), first.unwrap_or_default())
    })?;
    for entry in set {
        crate::chain::apply_set(&mut case, entry).map_err(|e| format!("{}: {e}", what()))?;
    }
    Ok(case)
}

/// Where a reference leads.
struct Source {
    /// The run, if the file is in the folder of one.
    run: Option<String>,
    motion: String,
    /// The history's file, and as the report names it.
    path: PathBuf,
    shown: String,
    case: Case,
    /// The key a problem of the file is told at.
    key: &'static str,
}

/// The rows of a history: the times and the speeds.
fn read_rows(text: &str) -> Result<(Vec<f64>, Vec<f64>), String> {
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().unwrap_or("").split(',').collect();
    let column = |name: &str| {
        header
            .iter()
            .position(|c| *c == name)
            .ok_or_else(|| format!("no column {name} in its first line"))
    };
    let (it, iw) = (column("time_s")?, column("speed_rad_s")?);
    let (mut times, mut speeds) = (Vec::new(), Vec::new());
    for (i, line) in lines.enumerate() {
        let cells: Vec<&str> = line.split(',').collect();
        let number = |k: usize| {
            let x = cells.get(k).and_then(|c| c.trim().parse::<f64>().ok());
            x.filter(|x| x.is_finite())
                .ok_or_else(|| format!("line {}: {} is not a finite number", i + 2, header[k]))
        };
        let (t, w) = (number(it)?, number(iw)?);
        if times.last().is_some_and(|last| t <= *last) {
            return Err(format!(
                "line {}: the time {t:?} does not follow the one before: the times increase",
                i + 2
            ));
        }
        times.push(t);
        speeds.push(w);
    }
    if times.len() < 2 {
        return Err(format!("{} rows (at least 2)", times.len()));
    }
    Ok((times, speeds))
}

impl SolidCase {
    /// Whether `[transient.speed_history]` names a history in place of a table.
    pub(super) fn speed_history_is_reference(&self) -> bool {
        let t = &self.raw["transient"]["speed_history"];
        t.get("run").is_some() || t.get("file").is_some()
    }

    /// The form of a reference's keys (D1), without reading a file.
    pub(super) fn reference_key_errors(&self) -> Vec<Diagnostic> {
        let table = &self.raw["transient"]["speed_history"];
        let mut out = Vec::new();
        let mut refuse = |k: &str, m: String| out.push(diag(&self.text, &format!("{TABLE}.{k}"), m));
        let has = |k: &str| table.get(k).is_some();
        for k in REFERENCE_KEYS {
            if table.get(k).is_some_and(|v| v.as_str().unwrap_or("").trim().is_empty()) {
                refuse(k, format!("{}: expected a name", table[k]));
            }
        }
        if !self.speed_history_is_reference() {
            for k in ["flow_case", "motion"] {
                if has(k) {
                    refuse(
                        k,
                        "for a motion history: with run or file, not with times and speeds".into(),
                    );
                }
            }
            return out;
        }
        // a complete table: the reference is the key too many (amendment 1)
        let complete = has("times") && has("speeds");
        if complete {
            let k = if has("run") { "run" } else { "file" };
            refuse(
                k,
                "names a motion history, which has the times and the speeds: not with times and speeds".into(),
            );
        }
        for k in ["times", "speeds"] {
            if has(k) && !complete {
                refuse(
                    k,
                    "not with run or file, whose history has the times and the speeds".into(),
                );
            }
        }
        if has("run") {
            if has("file") {
                refuse(
                    "file",
                    "a history is named by run and motion or by file, not by both".into(),
                );
            }
            if has("flow_case") {
                refuse("flow_case", "not with run: the run has its own case".into());
            }
            let id = str_at(table, "run");
            if !id.trim().is_empty() && !rcfd_project::runid::is_run_id(id) {
                refuse("run", format!("'{id}' is not a run id (r-<yyyymmddThhmmss>-<4 hex>)"));
            }
        }
        out
    }

    /// The files `[transient.speed_history]`, `[temperature]` (ADR 1669), `[damage]` (ADR 1740), `[bodies]` (ADR 1677), `[cut_out]` (ADR 1741) and `[layout]` (ADR 1745) name, `(key, file)`, for a caller that confines them before the build (D10):
    /// `file` and `flow_case` as written, and for `run` the folder of the run.
    pub fn speed_history_files(&self) -> Vec<(String, String)> {
        let table = &self.raw["transient"]["speed_history"];
        let named = ["file", "flow_case"].into_iter().filter_map(|k| {
            let v = table.get(k)?.as_str()?;
            Some((format!("{TABLE}.{k}"), v.to_string()))
        });
        let run = table.get("run").and_then(Value::as_str).and_then(|id| {
            let root = self.project_root()?;
            let dir = root.join("runs").join(id);
            Some((format!("{TABLE}.run"), dir.to_string_lossy().into_owned()))
        });
        named
            .chain(run)
            .chain(self.temperature_file())
            .chain(self.damage_files())
            .chain(self.body_files())
            .chain(self.cut_out_files())
            .chain(self.layout_files())
            .collect()
    }

    /// The nearest folder above the case with a project's manifest (D2).
    fn project_root(&self) -> Option<PathBuf> {
        let base = match self.base_dir.as_os_str().is_empty() {
            true => Path::new("."),
            false => &self.base_dir,
        };
        crate::case_save::project_of(&rcfd_project::paths::canonicalize(base).ok()?.join("case"))
    }

    /// `history`, whose table is a reference, with the times, speeds, axis and origin of what it names, for the part `mesh`;
    /// and the entry of the report (D9).
    pub(super) fn read_reference(
        &self,
        mut h: SpeedHistory,
        mesh: &SolidMesh,
    ) -> Result<(SpeedHistory, Value), Diagnostic> {
        self.reference(&mut h, mesh)
            .map(|source| (h, source))
            .map_err(|(key, m)| diag(&self.text, &format!("{TABLE}.{key}"), m))
    }

    fn reference(&self, h: &mut SpeedHistory, mesh: &SolidMesh) -> Result<Value, Refusal> {
        let table = &self.raw["transient"]["speed_history"];
        let s = match table.get("run") {
            Some(_) => self.source_of_run(str_at(table, "run"), str_at(table, "motion"))?,
            None => self.source_of_file(table)?,
        };
        let at = |m: String| (s.key, m);
        let bytes = std::fs::read(&s.path).map_err(|e| at(format!("cannot read {}: {e}", s.path.display())))?;
        let text = std::str::from_utf8(&bytes).map_err(|e| at(format!("{} is not text: {e}", s.shown)))?;
        let (times, speeds) = read_rows(text).map_err(|m| at(format!("the history {}: {m}", s.shown)))?;
        let (start, end) = (times[0], times[times.len() - 1]);

        let (axis, origin) = crate::motions::axis_and_origin(&s.case, &s.motion).ok_or_else(|| {
            let m = format!("the motion '{}' has no axis in the flow case", s.motion);
            (if table.get("motion").is_some() { "motion" } else { s.key }, m)
        })?;
        let a = vec3::unit(axis);
        let off = |p: Vec3| vec3::norm(vec3::cross(vec3::sub(p, origin), a));
        if table.get("axis").is_none() {
            h.axis = axis;
        } else {
            let b = vec3::unit(h.axis);
            let sine = vec3::norm(vec3::cross(a, b));
            let same_way = vec3::dot(a, b) > 0.0;
            if !(sine <= TOLERANCE && same_way) {
                let how = match sine <= TOLERANCE {
                    true => "points the other way".to_string(),
                    false => format!("is off by {sine:.3e} (the sine of the angle, at most {TOLERANCE:e})"),
                };
                return Err((
                    "axis",
                    format!(
                        "{CP007}the axis {:?} {how} from the axis {axis:?} of the motion '{}'; use one axis, or leave the \
                         key out to take the motion's",
                        h.axis, s.motion
                    ),
                ));
            }
        }
        if table.get("origin").is_none() {
            h.origin = origin;
        } else {
            let radius = mesh.nodes().iter().fold(0.0f64, |m, p| m.max(off(*p)));
            let d = off(h.origin);
            if d.is_nan() || d > TOLERANCE * radius {
                return Err((
                    "origin",
                    format!(
                        "{CP007}the origin {:?} is {d:.3e} m off the axis of the motion '{}', {axis:?} through {origin:?} \
                         (at most {TOLERANCE:e} of the part's largest radius, {radius:.3e} m); use one axis, or leave the \
                         key out to take the motion's",
                        h.origin, s.motion
                    ),
                ));
            }
        }

        (h.times, h.speeds) = (times, speeds);
        // D7: the span, where the step is known before the run
        if let Some(DynamicAnalysis::Transient {
            time_step,
            relative_to_mode: 0,
            steps,
            ..
        }) = self.dynamic_analysis()
        {
            let run_end = steps as f64 * time_step;
            if !(start <= 0.0 && run_end <= end * (1.0 + END_ROUND_OFF)) {
                return Err(at(format!(
                    "the history does not cover the run: it goes from {start:?} to {end:?} s, the run from 0 to {run_end:?} s \
                     (steps time_step)"
                )));
            }
            let last = h.times.len() - 1;
            h.times[last] = end.max(run_end);
        }
        Ok(
            json!({"run": s.run, "motion": s.motion, "file": s.shown, "hash": hash_bytes(&bytes), "rows": h.times.len(),
                  "time": {"start": start, "end": end}, "motion_axis": axis, "motion_origin": origin}),
        )
    }

    /// `run` and `motion` (D2).
    fn source_of_run(&self, id: &str, motion: &str) -> Result<Source, Refusal> {
        let root = self.project_root().ok_or_else(|| {
            let m =
                "the case is in no project (no folder above it holds rcfd-project.json): name the history with file";
            ("run", m.to_string())
        })?;
        let project = Project::open(&root).map_err(|e| ("run", e.to_string()))?;
        let dir = project.run_dir(id).map_err(|e| ("run", e.to_string()))?;
        if !dir.is_dir() {
            let runs = project.run_ids().map_err(|e| ("run", e.to_string()))?;
            let output = |r: &String| project.root().join("runs").join(r).join(OUTPUT);
            let with: Vec<String> = runs
                .into_iter()
                .filter(|r| !motions_in(&output(r)).is_empty())
                .collect();
            let m = format!(
                "no run {id} in the project; the runs with a motion history: {}",
                listed(&with)
            );
            return Err(("run", m));
        }
        let status = project.read_status(id).map_err(|e| ("run", e.to_string()))?;
        ended(id, status.state).map_err(|m| ("run", m))?;
        let valid = motions_in(&dir.join(OUTPUT));
        if !valid.iter().any(|m| m == motion) {
            let what = match motion {
                "" => "required: the motion".to_string(),
                m => format!("the run {id} has no history of a motion '{m}'"),
            };
            return Err(("motion", format!("{what}; its motions: {}", listed(&valid))));
        }
        let shown = format!("runs/{id}/{OUTPUT}/{DIR}/{motion}.csv");
        let path = project.resolve(&shown).map_err(|e| ("run", e.to_string()))?;
        let record = project.read_run(id).map_err(|e| ("run", e.to_string()))?;
        Ok(Source {
            run: Some(id.to_string()),
            motion: motion.to_string(),
            path,
            shown,
            case: case_of_run(&dir, &record).map_err(|m| ("run", m))?,
            key: "run",
        })
    }

    /// `file`, with `motion` and `flow_case` (D1, D4).
    fn source_of_file(&self, table: &Value) -> Result<Source, Refusal> {
        let shown = str_at(table, "file").to_string();
        let path = self.base_dir.join(&shown);
        if !path.is_file() {
            return Err(("file", format!("no file {}", path.display())));
        }
        let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned());
        let motion = match str_at(table, "motion") {
            "" => stem.unwrap_or_default(),
            m => m.to_string(),
        };
        // <run>/output/motions/<name>.csv
        let real = path.canonicalize().map_err(|e| ("file", format!("{shown}: {e}")))?;
        let run_dir = real.ancestors().nth(3).filter(|d| {
            real.parent().is_some_and(|m| m.ends_with(Path::new(OUTPUT).join(DIR)))
                && d.join("run.json").is_file()
                && d.join("case.snapshot").is_file()
        });
        let (run, case) = match (run_dir, table.get("flow_case")) {
            (Some(_), Some(_)) => {
                let m = "not for a file in the folder of a run, which has its own case";
                return Err(("flow_case", m.into()));
            }
            (Some(dir), None) => {
                let read = |name: &str| dir.join(name);
                let record: RunRecord =
                    rcfd_project::atomic::read_json(&read("run.json")).map_err(|e| ("file", e.to_string()))?;
                let status: RunStatus =
                    rcfd_project::atomic::read_json(&read("status.json")).map_err(|e| ("file", e.to_string()))?;
                ended(&record.id, status.state).map_err(|m| ("file", m))?;
                let case = case_of_run(dir, &record).map_err(|m| ("file", m))?;
                (Some(record.id), case)
            }
            (None, Some(_)) => {
                let p = self.base_dir.join(str_at(table, "flow_case"));
                let json = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("json"));
                (None, read_case(&p, json, &[]).map_err(|m| ("flow_case", m))?)
            }
            (None, None) => {
                let m = "the file is not in the folder of a run, so its axis is not known: name the case of the flow run with \
                         flow_case";
                return Err(("file", m.into()));
            }
        };
        let valid = crate::motions::names(&case, crate::motions::MOTIONS);
        if !valid.contains(&motion) {
            let m = format!(
                "the flow case has no motion '{motion}'; its motions: {}",
                listed(&valid)
            );
            return Err(("motion", m));
        }
        Ok(Source {
            run,
            motion,
            path,
            shown,
            case,
            key: "file",
        })
    }
}
