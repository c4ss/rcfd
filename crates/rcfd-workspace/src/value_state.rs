//! What a value of a run is worth so far (F-1456, ADR 1595): one record, worked out here from the files of the run's folder and put
//! into every answer that carries a value of a run. `state` says what became of the run; none of its words says that a value is
//! right, because a run that did what its case asked can still be wrong (ADR 1579).

use crate::queries::tail_lines;
use crate::view::esc;
use crate::windows::probes::cell_values;
use crate::{text_len, Answer, RpcError, Workspace};
use rcfd_api::case::Case;
use rcfd_project::atomic;
use rcfd_project::records::{hash_bytes, RunState};
use rcfd_project::Project;
use rcfd_tsstore::Reader;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

/// The member of an answer or of a row about one run.
pub const KEY: &str = "value_state";
/// The member of an answer about several runs: the records by run id.
pub const KEYS: &str = "value_states";
/// The most bytes of an answer with its records; past it each record is its `state` alone.
pub(crate) const LIMIT: usize = 39_500;
/// The most runs of an answer whose records are whole.
pub(crate) const WHOLE: usize = 5;
/// What is read of the end of `residuals.jsonl`, and of the start of `events.jsonl`.
const TAIL: u64 = 1 << 20;
/// The fewest recorded steps a drift is worked out from.
const FEWEST: usize = 5;

/// What of a run does not change any more, or only when its record grows.
#[derive(Default)]
pub(crate) struct Known {
    /// By run: what tells its case from others but for the mesh, its cells and its two residual targets.
    cases: BTreeMap<String, Of>,
    /// By run: the length of `residuals.jsonl` and what was read from it.
    tails: BTreeMap<String, (u64, Value, Value)>,
}

#[derive(Clone)]
pub(crate) struct Of {
    /// `None` for a case that does not read.
    case: Option<String>,
    cells: u64,
    /// Of `u` and `p`; `None` for a run in time.
    pub(crate) targets: Option<[f64; 2]>,
}

/// The stored value that an answer shows.
pub(crate) struct Shown {
    field: String,
    snapshot: usize,
    /// `None`: the whole field.
    cells: Option<Vec<usize>>,
}

/// The first recorded step of the last fifth of the steps `first` to `last`.
fn last_fifth(first: u64, last: u64) -> u64 {
    last - last.saturating_sub(first) / 5
}

/// `change` over `size`; null where that says nothing.
fn relative(change: f64, size: f64) -> Value {
    if change == 0.0 {
        json!(0.0)
    } else {
        json!(change / size)
    }
}

fn first_line(p: &Path) -> Option<Value> {
    let mut line = String::new();
    BufReader::new(std::fs::File::open(p).ok()?).read_line(&mut line).ok()?;
    serde_json::from_str(&line).ok()
}

/// The first sentence of `m`, at most 300 characters.
fn sentence(m: &str) -> String {
    m.split(". ").next().unwrap_or(m).chars().take(300).collect()
}

/// The warnings of one of `kinds` among the events of the run in `dir`: kind and message.
fn warnings(dir: &Path, kinds: &[&str]) -> Vec<(String, String)> {
    let text = std::fs::read(dir.join("events.jsonl")).unwrap_or_default();
    String::from_utf8_lossy(&text)
        .lines()
        .filter(|l| kinds.iter().any(|k| l.contains(k)))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["solver"]["event"] == "warning")
        .filter_map(|v| {
            let kind = v["solver"]["kind"].as_str().filter(|k| kinds.contains(k))?;
            Some((kind.to_string(), v["solver"]["message"].as_str()?.to_string()))
        })
        .collect()
}

/// The sentences of `state`, for a person or a model.
fn says(state: &str, finish: &Value) -> String {
    let own = "That does not show that the value is right: the mesh, the scheme and the set-up can still be wrong.";
    match state {
        "ran_away" => "The run ran away: its values are not a solution.".into(),
        "running" => "The run has not ended: the value still changes.".into(),
        "stopped_early" => "The run was stopped before its own end: the value is that of the moment it stopped.".into(),
        "own_rule_not_met" => {
            "The run ended without meeting its own stopping rule: the value has not settled by that rule.".into()
        }
        "own_rule_met" if finish["state"] == "converged" => format!("The run met its own stopping rule. {own}"),
        "own_rule_met" => format!("The run reached its own end. {own}"),
        _ => "What became of the run is not recorded, so nothing is known about the value.".into(),
    }
}

/// The case of run `id` of `project`, whose folder is `dir`, as it ran: its snapshot with the run's overrides.
pub(crate) fn case_as_run(project: &Project, id: &str, dir: &Path) -> Option<Case> {
    let rec = project.read_run(id).ok()?;
    let text = std::fs::read_to_string(dir.join("case.snapshot")).ok()?;
    let root = project.root();
    let from = root.join(Path::new(&rec.case.replace('\\', "/")).parent()?);
    let mut case = crate::plan::parse_case(&text, &from, Some(root)).ok()?;
    for s in rec.settings["set"].as_array().into_iter().flatten() {
        rcfd_api::chain::apply_set(&mut case, s.as_str()?).ok()?;
    }
    Some(case)
}

impl Workspace {
    /// D1: what became of run `id`, and its solver's finish event (null before it).
    fn became(&self, id: &str, dir: &Path) -> (&'static str, Value) {
        let metrics = atomic::read_json::<Value>(&dir.join("metrics.json")).unwrap_or(Value::Null);
        let finish = metrics["solver_finish"].clone();
        let Ok(status) = self.project().read_status(id) else {
            return ("not_known", finish);
        };
        let solver = finish["state"].as_str().unwrap_or_default();
        let away = ["turbulence_runaway", "residual_growth"]
            .iter()
            .any(|k| finish[*k].is_object());
        let state = match status.state {
            _ if away || solver == "diverged" => "ran_away",
            RunState::Queued | RunState::Running | RunState::Paused => {
                if warnings(dir, &["turbulence_range", "residual_growth"]).is_empty() {
                    "running"
                } else {
                    "ran_away"
                }
            }
            RunState::Failed | RunState::Cancelled => "stopped_early",
            RunState::Finished => match solver {
                "interrupted" | "time_limit" | "step_limit" | "failed" => "stopped_early",
                "not_converged" => "own_rule_not_met",
                "converged" | "finished" => "own_rule_met",
                _ => "not_known",
            },
        };
        (state, finish)
    }

    /// What run `id` computes; `None` before its solver has said how many cells it has.
    pub(crate) fn case_of(&self, id: &str, dir: &Path) -> Option<Of> {
        let lock = || self.known.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(of) = lock().cases.get(id) {
            return Some(of.clone());
        }
        let mut head = Vec::new();
        std::fs::File::open(dir.join("events.jsonl"))
            .ok()?
            .take(TAIL)
            .read_to_end(&mut head)
            .ok()?;
        let start = String::from_utf8_lossy(&head)
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .find(|v| v["solver"]["event"] == "start")?;
        let cells = start["solver"]["cells"].as_u64()?;
        let case = self.settings_of(id, dir);
        let target = |k: &str| case.as_ref().and_then(|c| c.get(k).ok()?.as_f64());
        let steady = start["solver"]["steady"] == true;
        let targets = target("solver.tolerance_u").zip(target("solver.tolerance_p"));
        let of = Of {
            case: case.as_ref().map(but_for_the_mesh),
            cells,
            targets: targets.filter(|_| steady).map(|(u, p)| [u, p]),
        };
        lock().cases.insert(id.to_string(), of.clone());
        Some(of)
    }

    /// The case of run `id` as it ran: its snapshot with the run's overrides.
    pub(crate) fn settings_of(&self, id: &str, dir: &Path) -> Option<Case> {
        case_as_run(self.project(), id, dir)
    }

    /// D3: `residual` and `drift` of run `id`.
    fn series_end(&self, id: &str, dir: &Path, targets: Option<[f64; 2]>) -> (Value, Value) {
        let lock = || self.known.lock().unwrap_or_else(|e| e.into_inner());
        let path = dir.join("residuals.jsonl");
        let len = std::fs::metadata(&path).map_or(0, |m| m.len());
        if let Some((_, r, d)) = lock().tails.get(id).filter(|t| t.0 == len) {
            return (r.clone(), d.clone());
        }
        let rows: Vec<Value> = tail_lines(&path, usize::MAX, TAIL)
            .iter()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();
        let (residual, drift) = match rows.last() {
            None => (Value::Null, Value::Null),
            Some(last) => {
                let first = first_line(&path).and_then(|v| v["step"].as_u64()).unwrap_or(0);
                (worst_residual(last, targets), drift(&rows, first))
            }
        };
        // the targets are known only once the solver has started
        if targets.is_some() || lock().cases.contains_key(id) {
            lock().tails.insert(id.into(), (len, residual.clone(), drift.clone()));
        }
        (residual, drift)
    }

    /// D3: whether another run has the case of run `id` on more cells, and the one with the most.
    fn finer_mesh(&self, id: &str, own: Option<&Of>) -> Value {
        let Some((own, case)) = own.and_then(|o| Some((o, o.case.as_ref()?))) else {
            return Value::Null;
        };
        let best = self
            .project()
            .run_ids()
            .unwrap_or_default()
            .into_iter()
            .filter(|r| r != id)
            .filter_map(|r| {
                let of = self.case_of(&r, &self.project().run_dir(&r).ok()?)?;
                (of.case.as_ref() == Some(case) && of.cells > own.cells).then_some((of.cells, r))
            })
            .max();
        match best.and_then(|(cells, r)| Some((cells, self.project().run_dir(&r).ok()?, r))) {
            None => json!({"exists": false}),
            Some((cells, dir, r)) => {
                json!({"exists": true, "run": r, "cells": cells, "state": self.became(&r, &dir).0})
            }
        }
    }

    /// D3: how far the stored value shown has moved since the newest snapshot at least a fifth of the steps before it.
    fn field_drift(&self, dir: &Path, shown: &Shown) -> Option<Value> {
        let mut r = Reader::open(&dir.join("fields")).ok()?;
        let steps: Vec<u64> = r.snapshots().iter().map(|s| s.step).collect();
        let to = *steps.get(shown.snapshot)?;
        let first = first_line(&dir.join("residuals.jsonl")).and_then(|v| v["step"].as_u64())?;
        let since = last_fifth(first, to);
        let before = (0..shown.snapshot).rev().find(|&i| steps[i] <= since)?;
        let mut read = |i: usize| -> Option<Vec<f64>> {
            match &shown.cells {
                Some(c) => cell_values(&mut r, i, &shown.field, c).ok(),
                None if shown.field == "speed" => {
                    let all: Vec<usize> = (0..r.n_cells()).collect();
                    cell_values(&mut r, i, "speed", &all).ok()
                }
                None => r.read_field(i, &shown.field).ok(),
            }
        };
        let (old, new) = (read(before)?, read(shown.snapshot)?);
        if old.len() != new.len() || old.iter().chain(&new).any(|v| !v.is_finite()) {
            return None;
        }
        let change = old.iter().zip(&new).fold(0.0f64, |m, (a, b)| m.max((b - a).abs()));
        let size = new.iter().chain(&old).fold(0.0f64, |m, v| m.max(v.abs()));
        Some(
            json!({"field": shown.field, "since_step": steps[before], "to_step": to, "change": change,
            "relative": relative(change, size)}),
        )
    }

    /// The whole record of run `id`; `shown` where the answer is of stored values.
    pub(crate) fn value_state(&self, id: &str, shown: &[Shown]) -> Value {
        let Ok(dir) = self.project().run_dir(id) else {
            return json!({"state": "not_known", "says": says("not_known", &Value::Null)});
        };
        let (state, finish) = self.became(id, &dir);
        let of = self.case_of(id, &dir);
        let (residual, drift) = self.series_end(id, &dir, of.as_ref().and_then(|o| o.targets));
        let mut v = json!({"state": state, "says": says(state, &finish), "residual": residual, "drift": drift,
            "finer_mesh": self.finer_mesh(id, of.as_ref())});
        if !shown.is_empty() {
            let size = |v: &Value| v["relative"].as_f64().unwrap_or(f64::INFINITY);
            let all = shown.iter().filter_map(|s| self.field_drift(&dir, s));
            v["field_drift"] = json!(all.max_by(|a, b| size(a).total_cmp(&size(b))));
        }
        let mut notices: Vec<Value> = Vec::new();
        let mut add = |kind: &str, m: &str| {
            if notices.iter().all(|n| n["kind"] != kind) {
                notices.push(json!({"kind": kind, "says": sentence(m)}));
            }
        };
        for (kind, of) in [
            ("turbulence_range", "turbulence_runaway"),
            ("residual_growth", "residual_growth"),
            ("rotor_outlet", "rotor_outlet"),
            ("held_back", "held_back"),
            ("loose_tolerance", "loose_tolerance"),
            ("pressure_floor", "pressure_floor"),
            ("unsettled_steps", "unsettled_steps"),
            ("steady_floor", "steady_floor"),
        ] {
            if let Some(m) = finish[of]["message"].as_str() {
                add(kind, m);
            }
        }
        for (kind, m) in warnings(
            &dir,
            &[
                "turbulence_range",
                "residual_growth",
                "pressure_mode",
                "held_back",
                "loose_tolerance",
                "pressure_floor",
                "unsettled_steps",
                "steady_floor",
            ],
        ) {
            add(&kind, &m);
        }
        if !notices.is_empty() {
            v["notices"] = json!(notices);
        }
        v
    }

    pub(crate) fn state_alone(&self, id: &str) -> Value {
        json!({"state": self.project().run_dir(id).map_or("not_known", |d| self.became(id, &d).0)})
    }

    /// The records of `runs`: whole for at most [`WHOLE`] of them.
    fn value_states(&self, runs: &BTreeMap<String, Vec<Shown>>) -> Map<String, Value> {
        let whole = runs.len() <= WHOLE;
        let one = |(id, shown): (&String, &Vec<Shown>)| {
            let v = if whole {
                self.value_state(id, shown)
            } else {
                self.state_alone(id)
            };
            (id.clone(), v)
        };
        runs.iter().map(one).collect()
    }

    /// ADR 1610 D4: what became of the runs whose files `sources` panel `p` of an exported page shows: the lines that stand under
    /// the panel, one for each run that did not meet its own rule, and the part of its folded provenance. `rows` are the
    /// project's runs.
    pub(crate) fn said_on_page(&self, p: &Value, sources: &[String], rows: &[Value]) -> (String, String) {
        let ids = sources
            .iter()
            .filter_map(|s| s.strip_prefix("runs/")?.split('/').next());
        let ids: BTreeSet<&str> = ids.collect();
        let whole = ids.len() <= WHOLE;
        let (mut lines, mut folded) = (String::new(), String::new());
        for id in &ids {
            let record = if whole {
                self.value_state(id, self.on_panel(p, id).as_slice())
            } else {
                self.state_alone(id)
            };
            let state = record["state"].as_str().unwrap_or("not_known");
            let short = match state {
                "running" => "still running",
                "stopped_early" => "stopped early",
                "own_rule_not_met" => "ended without meeting its own stopping rule",
                "own_rule_met" => "",
                "ran_away" => "ran away: not a solution",
                _ => "state not known",
            };
            if !short.is_empty() {
                // as the panel's table names its runs
                let row = rows.iter().find(|r| r["id"] == **id).filter(|_| ids.len() > 1);
                let of = row.map_or(String::new(), |r| {
                    let case = r["case"].as_str().unwrap_or_default();
                    let case = case.strip_prefix("cases/").unwrap_or(case);
                    format!("{}, step {}: ", case.strip_suffix(".toml").unwrap_or(case), r["step"])
                });
                lines.push_str(&format!(
                    "<div class=\"xv-keys\" data-worth-run=\"{id}\" data-value-state=\"{state}\">{}</div>\n",
                    esc(&format!("{of}{short}"))
                ));
            }
            let words = record["says"].as_str().unwrap_or(short);
            let words = if words.is_empty() {
                "met its own stopping rule"
            } else {
                words
            };
            folded.push_str(&format!(
                "<p class=\"xv-note\">Run {id}: {}</p><pre data-value-record=\"{id}\">{}</pre>",
                esc(words),
                esc(&record.to_string())
            ));
        }
        (lines, folded)
    }

    /// The stored field of run `id` that panel `p` draws.
    fn on_panel(&self, p: &Value, id: &str) -> Option<Shown> {
        let field = p["field"].as_str()?;
        let last = || {
            Some(
                Reader::open(&self.project().run_dir(id).ok()?.join("fields"))
                    .ok()?
                    .snapshots()
                    .len(),
            )
        };
        let snapshot = match p["snapshot"].as_u64() {
            Some(i) => i as usize,
            None => last()?.checked_sub(1)?,
        };
        Some(Shown {
            field: field.into(),
            snapshot,
            cells: None,
        })
    }

    /// `rcfd project run-state` (D6): `{run, value_state}`.
    pub fn run_state(&self, args: &Value) -> Result<Value, RpcError> {
        let (id, _) = self.run_arg(args, "run")?;
        Ok(json!({"run": id, KEY: self.value_state(&id, &[])}))
    }

    /// D4: the answer `v` of tool `name` with its records; every other member stays as it is.
    pub(crate) fn said(&self, name: &str, mut v: Value) -> Value {
        match name {
            "run_status" | "wait_run" | "read_residuals" | "field_summary" | "render_field" | "derive_picture" => {
                self.said_of_one(&mut v, None);
            }
            "sample_field" if v.get("run").is_some() => {
                let cells = v["samples"].as_array().into_iter().flatten();
                let cells = cells.filter_map(|s| Some(s["cell"].as_u64()? as usize)).collect();
                self.said_of_one(&mut v, Some(cells));
            }
            "sample_field" | "list_windows" | "place_probe" | "seek" => {
                let mut runs = BTreeMap::new();
                shown_in(&v, &mut runs);
                if !runs.is_empty() {
                    v[KEYS] = Value::Object(self.value_states(&runs));
                }
            }
            "read_metrics" => {
                let ids = v["metrics"].as_object().into_iter().flat_map(Map::keys);
                let runs = ids.map(|r| (r.clone(), Vec::new())).collect();
                v[KEYS] = Value::Object(self.value_states(&runs));
                if text_len(&v) > LIMIT {
                    v[KEYS] = Value::Object(runs.keys().map(|r| (r.clone(), self.state_alone(r))).collect());
                }
            }
            "compare_runs" | "list_runs" => self.said_of_rows(name, &mut v),
            _ => {}
        }
        v
    }

    /// [`Workspace::said`] for an answer of either kind.
    pub(crate) fn said_answer(&self, name: &str, a: Answer) -> Answer {
        match a {
            Answer::Value(v) => Answer::Value(self.said(name, v)),
            Answer::Image { png_base64, meta } => Answer::Image {
                png_base64,
                meta: self.said(name, meta),
            },
        }
    }

    /// The record of the run that `v` is about. A stored field of it is that of `cells`, or the whole one.
    fn said_of_one(&self, v: &mut Value, cells: Option<Vec<usize>>) {
        let Some(id) = v["run"].as_str().map(String::from) else {
            return;
        };
        let snapshot = v["snapshot"]["index"].as_u64().or_else(|| v["snapshot"].as_u64());
        let shown = v["field"].as_str().zip(snapshot).map(|(f, i)| Shown {
            field: f.into(),
            snapshot: i as usize,
            cells: cells.clone(),
        });
        v[KEY] = self.value_state(&id, shown.as_slice());
        if text_len(v) > LIMIT {
            v[KEY] = self.state_alone(&id);
        }
    }

    fn said_of_rows(&self, name: &str, v: &mut Value) {
        let mut rows = v["runs"].as_array().cloned().unwrap_or_default();
        let mut whole = name == "compare_runs" && rows.len() <= WHOLE;
        loop {
            for r in &mut rows {
                let id = r["id"].as_str().unwrap_or_default().to_string();
                r[KEY] = if whole {
                    self.value_state(&id, &[])
                } else {
                    self.state_alone(&id)
                };
            }
            v["runs"] = json!(rows);
            if !whole || text_len(v) <= LIMIT {
                break;
            }
            whole = false;
        }
        // amendment 1: only a page that is full by its size loses rows, which the next page then has
        while name == "list_runs" && rows.len() > 1 && text_len(v) > LIMIT {
            rows.pop();
            v["runs"] = json!(rows);
            v["next_offset"] = json!(v["offset"].as_u64().unwrap_or(0) + rows.len() as u64);
        }
    }
}

/// The runs that the windows or probes in `v` show, each with its stored values: every object with a `run`, and the
/// field, cell and snapshot of those that have them.
fn shown_in(v: &Value, runs: &mut BTreeMap<String, Vec<Shown>>) {
    match v {
        Value::Array(a) => a.iter().for_each(|x| shown_in(x, runs)),
        Value::Object(o) => {
            // the person's own words and what was asked are no values
            o.iter()
                .filter(|(k, _)| !matches!(k.as_str(), "scene" | "taken" | "history"))
                .for_each(|(_, x)| shown_in(x, runs));
            if let Some(id) = v["run"].as_str() {
                let of = runs.entry(id.into()).or_default();
                if let (Some(f), Some(c), Some(i)) = (v["field"].as_str(), v["cell"].as_u64(), v["snapshot"].as_u64()) {
                    of.push(Shown {
                        field: f.into(),
                        snapshot: i as usize,
                        cells: Some(vec![c as usize]),
                    });
                }
            }
        }
        _ => {}
    }
}

/// What makes two runs the same case on different meshes (D3).
fn but_for_the_mesh(case: &Case) -> String {
    let mut t = case.tree.to_json();
    if let Some(o) = t.as_object_mut() {
        for k in ["mesh", "title", "output"] {
            o.remove(k);
        }
        if let Some(s) = o.get_mut("solver").and_then(Value::as_object_mut) {
            s.remove("dt");
            s.remove("max_iterations");
        }
    }
    hash_bytes(t.to_string().as_bytes())
}

/// Of `u` and `p` the one that is largest against its target.
fn worst_residual(last: &Value, targets: Option<[f64; 2]>) -> Value {
    let all = ["u", "p"].iter().enumerate().filter_map(|(i, name)| {
        let value = last["residuals"][*name].as_f64()?;
        let target = targets.map(|t| t[i]).filter(|t| *t > 0.0);
        Some((name, value, target, target.map_or(value, |t| value / t)))
    });
    let worst = all.max_by(|a, b| a.3.total_cmp(&b.3));
    worst.map_or(Value::Null, |(name, value, target, times)| {
        json!({"name": name, "value": value, "target": target, "times_target": target.map(|_| times)})
    })
}

/// How far the report that moved most went over the last fifth of the steps from `first` on.
fn drift(rows: &[Value], first: u64) -> Value {
    let step = |r: &Value| r["step"].as_u64().unwrap_or(0);
    let to = rows.last().map_or(0, step);
    let since = last_fifth(first, to);
    let part: Vec<&Value> = rows.iter().filter(|r| step(r) >= since).collect();
    let names = part.last().and_then(|r| r["monitors"].as_object());
    let all = names.into_iter().flat_map(Map::keys).filter_map(|n| {
        let at: Vec<(u64, f64)> = part
            .iter()
            .filter_map(|r| Some((step(r), r["monitors"][n].as_f64()?)))
            .collect();
        if at.len() < FEWEST {
            return None;
        }
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for (_, y) in &at {
            (lo, hi) = (lo.min(*y), hi.max(*y));
        }
        let of = relative(hi - lo, lo.abs().max(hi.abs()));
        Some(json!({"report": n, "since_step": at[0].0, "to_step": to, "range": hi - lo, "relative": of}))
    });
    let size = |v: &Value| v["relative"].as_f64().unwrap_or(f64::INFINITY);
    json!(all.max_by(|a, b| size(a).total_cmp(&size(b))))
}
