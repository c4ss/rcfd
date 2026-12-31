//! The window of a chart (F-1532, ADR 1637): curves of named series over one named axis, limits as lines, and the state in a
//! sentence. The scene of such a window has `chart: {of, run, watch?}` in place of `objects`; what is drawn is worked out at
//! each look and never kept in the window's file.
//!
//! There is one source so far, [`OF`]`[0]`: the progress of one run, from the lines of its `residuals.jsonl`, its case, its
//! events and its `value_state` (F-1456). The form of the answer knows nothing of residuals, so a further source is a
//! further `of`.

use super::*;
use crate::queries::state_name;
use crate::series::decimate_minmax;
use crate::view::fmt_glance;
use rcfd_api::sim::{ReportDef, ReportKind};
use rcfd_project::records::{RunState, RunStatus};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// What a chart can be of.
pub const OF: [&str; 1] = ["progress"];
/// Most watched values of a chart.
pub const MAX_WATCH: usize = 8;
/// The watched values of a chart that names none.
const WATCH: usize = 4;
/// The fewest steps after the first recorded one from which the time left is told.
const FEWEST: u64 = 10;
/// Runs whose lines are kept in memory.
const KEPT: usize = 8;

/// The chart of a window's file, or `None` for a window of objects or of curves.
pub(super) fn chart_of(o: &Map<String, Value>) -> Option<&Value> {
    o.get("scene")?.get("chart")
}

/// What the case of a run says of its end and of its reports; it does not change.
#[derive(Clone, Default)]
struct Asked {
    end_time: Option<f64>,
    max_iterations: Option<u64>,
    max_steps: Option<u64>,
    /// Name and unit, empty where the engine gives none.
    reports: Vec<(String, String)>,
}

/// The lines of a run's `residuals.jsonl` as far as they have been read.
#[derive(Default)]
pub(super) struct Lines {
    /// The bytes read, up to the end of a line.
    read: u64,
    /// Step and simulated time of each line.
    rows: Vec<(u64, f64)>,
    residuals: BTreeMap<String, Vec<(usize, f64)>>,
    monitors: BTreeMap<String, Vec<(usize, f64)>>,
    asked: Option<Asked>,
}

impl Lines {
    /// Read on from where the last look ended, whole lines only; a file that became shorter is read again.
    fn read_on(&mut self, file: &Path) -> std::io::Result<()> {
        let mut f = match std::fs::File::open(file) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                self.start_again();
                return Ok(());
            }
            Err(e) => return Err(e),
        };
        if f.metadata()?.len() < self.read {
            self.start_again();
        }
        f.seek(SeekFrom::Start(self.read))?;
        let mut new = Vec::new();
        f.read_to_end(&mut new)?;
        let whole = new.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        for (i, line) in new[..whole].split(|&b| b == b'\n').enumerate() {
            rcfd_api::cancel::step(i);
            let Ok(v) = serde_json::from_slice::<Value>(line) else {
                continue;
            };
            let Some(step) = v["step"].as_u64() else {
                continue;
            };
            let row = self.rows.len();
            self.rows.push((step, v["time"].as_f64().unwrap_or(f64::NAN)));
            for (group, at) in [("residuals", &mut self.residuals), ("monitors", &mut self.monitors)] {
                for (k, x) in v[group].as_object().into_iter().flatten() {
                    // a value that is not finite is null in the file
                    at.entry(k.clone())
                        .or_default()
                        .push((row, x.as_f64().unwrap_or(f64::NAN)));
                }
            }
        }
        self.read += whole as u64;
        Ok(())
    }

    fn start_again(&mut self) {
        *self = Lines {
            asked: self.asked.take(),
            ..Lines::default()
        };
    }

    /// Whether the run goes in time: a steady one records time 0.
    fn timed(&self) -> bool {
        self.rows.iter().any(|r| r.1.is_finite() && r.1 != 0.0)
    }

    /// Series `name` with its last value, and with its points, at most `most`.
    fn series(&self, name: &str, values: Option<&Vec<(usize, f64)>>, timed: bool, most: Option<usize>) -> Value {
        let empty = Vec::new();
        let values = values.unwrap_or(&empty);
        let x = |row: usize| {
            if timed {
                self.rows[row].1
            } else {
                self.rows[row].0 as f64
            }
        };
        let last = values.last();
        let mut s = json!({"name": name, "x": last.map(|l| x(l.0)), "value": last.map(|l| l.1)});
        if let Some(most) = most {
            let all: Vec<[f64; 2]> = values.iter().map(|&(row, y)| [x(row), y]).collect();
            let few = decimate_minmax(&all, most);
            s["points"] = json!({"x": few.iter().map(|p| p[0]).collect::<Vec<_>>(),
                "y": few.iter().map(|p| p[1]).collect::<Vec<_>>(), "of": all.len()});
        }
        s
    }
}

/// The ms since 1970 of a time as the runner writes it, `yyyy-mm-ddThh:mm:ss.mmmZ` (`rcfd_project::time::rfc3339_ms`).
fn ms_of(t: &str) -> Option<f64> {
    let part = |r: std::ops::Range<usize>| t.get(r)?.parse::<i64>().ok();
    let (y, m, d) = (part(0..4)?, part(5..7)?, part(8..10)?);
    let clock = part(11..13)? * 3600 + part(14..16)? * 60 + part(17..19)?;
    // the inverse of `civil_from_days`, from the same algorithms
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some(((days * 86_400 + clock) * 1000 + part(20..23)?) as f64)
}

/// How long the solver has computed by the events `events` up to `until`, seconds, without the pauses; and how often one
/// has started. `None` before the first start.
fn computed(events: &[Value], until: &str) -> (Option<f64>, usize) {
    let at = |v: &Value| v["t"].as_str().and_then(ms_of);
    let starts: Vec<f64> = events
        .iter()
        .filter(|v| v["solver"]["event"] == "start")
        .filter_map(at)
        .collect();
    let (Some(&start), Some(end)) = (starts.first(), ms_of(until)) else {
        return (None, starts.len());
    };
    let mut paused = 0.0;
    let mut since = None;
    for v in events.iter().filter(|v| v["event"] == "state") {
        let now = at(v).unwrap_or(end).clamp(start, end.max(start));
        if let Some(s) = since.take() {
            paused += now - s;
        }
        if v["to"] == "paused" {
            since = Some(now);
        }
    }
    paused += since.map_or(0.0, |s| end.max(start) - s);
    (Some(((end - start - paused) / 1e3).max(0.0)), starts.len())
}

/// D3: the time left after `elapsed` seconds if the mean speed so far lasts: `{seconds, to, at_most}`.
fn left(lines: &Lines, asked: &Asked, elapsed: f64) -> Value {
    let (Some(&(s0, t0)), Some(&(s, t))) = (lines.rows.first(), lines.rows.last()) else {
        return Value::Null;
    };
    if s < s0 + FEWEST {
        return Value::Null;
    }
    let timed = lines.timed();
    let steps = |end: u64| (end.saturating_sub(s) as f64, (s - s0) as f64);
    let ends = [
        asked
            .end_time
            .filter(|e| timed && *e > 0.0)
            .map(|e| ("end_time", ((e - t).max(0.0), t - t0))),
        asked
            .max_iterations
            .filter(|_| !timed)
            .map(|n| ("max_iterations", steps(n))),
        asked
            .max_steps
            .map(|n| ("max_steps", steps((s0 + n).saturating_sub(1)))),
    ];
    let best = ends
        .into_iter()
        .flatten()
        .map(|(to, (rest, done))| (to, elapsed * rest / done))
        .filter(|(_, seconds)| seconds.is_finite())
        .min_by(|a, b| a.1.total_cmp(&b.1));
    // a steady run ends sooner when it meets its targets
    best.map_or(
        Value::Null,
        |(to, seconds)| json!({"seconds": seconds, "to": to, "at_most": !timed}),
    )
}

/// A duration in words.
fn span(s: f64) -> String {
    let whole = s.round() as u64;
    match whole {
        _ if s < 10.0 => format!("{} s", (s * 10.0).round() / 10.0),
        0..=59 => format!("{whole} s"),
        60..=3599 => format!("{} min {} s", whole / 60, whole % 60),
        _ => format!("{} h {} min", whole / 3600, whole % 3600 / 60),
    }
}

/// D4: the state, where the run is, the time so far and the time left, in one sentence.
fn sentence(status: &RunStatus, lines: &Lines, asked: &Asked, elapsed: Option<f64>, left: &Value) -> String {
    let word = match status.state {
        RunState::Queued => "Waiting to start",
        RunState::Running => "Running",
        RunState::Paused => "Paused",
        RunState::Finished => "Ended",
        RunState::Failed => "Failed",
        RunState::Cancelled => "Stopped",
    };
    let mut parts = Vec::new();
    if let Some(&(step, time)) = lines.rows.last() {
        if lines.timed() {
            let end = asked.end_time.filter(|e| *e > 0.0);
            let end = end.map_or(String::new(), |e| format!(" of {} s", fmt_glance(e)));
            parts.push(format!("t = {} s{end}, step {step}", fmt_glance(time)));
        } else {
            let most = asked
                .max_iterations
                .map_or(String::new(), |n| format!(" of at most {n}"));
            parts.push(format!("iteration {step}{most}"));
        }
    }
    if let Some(s) = elapsed {
        let so_far = if status.state.is_terminal() { "in all" } else { "so far" };
        parts.push(format!("{} {so_far}", span(s)));
    }
    if let Some(s) = left["seconds"].as_f64() {
        let most = if left["at_most"] == true { "at most " } else { "" };
        parts.push(format!("{most}about {} left", span(s)));
    }
    if parts.is_empty() {
        format!("{word}.")
    } else {
        format!("{word}: {}.", parts.join(", "))
    }
}

impl Workspace {
    /// The scene, view and draw of a window file for the chart in `scene`, or every wrong key (ADR 1637 D1).
    pub(super) fn check_chart(&self, scene: &Map<String, Value>) -> Result<Map<String, Value>, RpcError> {
        let mut i = Issues::new();
        // a scene as `list_windows` gives it has no objects, by an empty list
        let mut own = scene.clone();
        if own.get("objects") == Some(&json!({})) {
            own.remove("objects");
        }
        known_keys(&own, &["version", "chart"], "scene", &mut i);
        if own.get("version") != Some(&json!(VERSION)) {
            let v = own.get("version").cloned().unwrap_or(Value::Null);
            let reason = format!("{v} is not a version of a scene");
            issue(&mut i, "scene.version", reason, Some(json!([VERSION])));
        }
        let none = Map::new();
        let chart = own.get("chart").and_then(Value::as_object);
        if chart.is_none() {
            let keys = json!(["of", "run", "watch"]);
            issue(&mut i, "scene.chart", "is an object", Some(keys));
            return Err(refused(&i));
        }
        let c = chart.unwrap_or(&none);
        known_keys(c, &["of", "run", "watch"], "scene.chart", &mut i);
        if !c.get("of").and_then(Value::as_str).is_some_and(|of| OF.contains(&of)) {
            let v = c.get("of").cloned().unwrap_or(Value::Null);
            let reason = format!("{v} is nothing a chart is of");
            issue(&mut i, "scene.chart.of", reason, Some(json!(OF)));
        }
        let run = c.get("run").and_then(Value::as_str).unwrap_or_default();
        match self.run_arg(&json!({ "run": run }), "run") {
            Err(_) => {
                let mut ids = self.project().run_ids().unwrap_or_default();
                ids.sort_by(|a, b| b.cmp(a));
                ids.truncate(20);
                let v = c.get("run").cloned().unwrap_or(Value::Null);
                issue(&mut i, "scene.chart.run", format!("{v} is no run"), Some(json!(ids)));
            }
            Ok((id, dir)) => {
                if let Some(w) = c.get("watch") {
                    let names = self.with_lines(&id, &dir, watchable)?;
                    let list = w.as_array().filter(|a| (1..=MAX_WATCH).contains(&a.len()));
                    match list {
                        None => {
                            let reason = format!("is a list of 1 to {MAX_WATCH} names of watched values");
                            issue(&mut i, "scene.chart.watch", reason, Some(json!(names)));
                        }
                        Some(list) => {
                            for (k, v) in list.iter().enumerate() {
                                let key = format!("scene.chart.watch[{k}]");
                                if !v.as_str().is_some_and(|n| names.iter().any(|x| x == n)) {
                                    let reason = format!("{v} is no watched value of the run");
                                    issue(&mut i, key, reason, Some(json!(names)));
                                } else if list[..k].contains(v) {
                                    issue(&mut i, key, format!("{v} is there twice"), None);
                                }
                            }
                        }
                    }
                }
            }
        }
        if !i.is_empty() {
            return Err(refused(&i));
        }
        Ok(Map::from_iter([
            (
                "scene".into(),
                json!({"version": VERSION, "chart": own["chart"], "objects": {}}),
            ),
            ("view".into(), json!({})),
            ("draw".into(), json!({})),
        ]))
    }

    /// `f` of the lines of run `id` as they are now, and of what its case asked for.
    fn with_lines<T>(&self, id: &str, dir: &Path, f: impl FnOnce(&Lines, &Asked) -> T) -> Result<T, RpcError> {
        let lock = || self.live.lock().unwrap_or_else(|e| e.into_inner());
        // out of the cache while it is read, so that nobody else waits; who comes meanwhile reads for themselves
        let mut lines = lock().lines.remove(id).unwrap_or_default();
        lines
            .read_on(&dir.join("residuals.jsonl"))
            .map_err(|e| err(INTERNAL, format!("runs/{id}/residuals.jsonl: {e}")))?;
        let asked = lines.asked.get_or_insert_with(|| self.asked(id, dir)).clone();
        let out = f(&lines, &asked);
        probes::keep(&mut lock().lines, KEPT, id.to_string(), lines);
        Ok(out)
    }

    fn asked(&self, id: &str, dir: &Path) -> Asked {
        let settings = self.project().read_run(id).map(|r| r.settings).unwrap_or_default();
        let max_steps = settings["max_steps"].as_u64();
        let Some(case) = self.settings_of(id, dir) else {
            return Asked::default();
        };
        let get = |k: &str| case.get(k).unwrap_or(Value::Null);
        Asked {
            end_time: get("solver.end_time").as_f64(),
            max_iterations: get("solver.max_iterations").as_u64(),
            max_steps,
            reports: ReportDef::from_case(&case)
                .iter()
                .map(|r| (r.name.clone(), r.unit()))
                .collect(),
        }
    }

    /// What run `id` itself recorded at `step` of the flow through `patch`, and of the mean of `field` weighted with it: the
    /// first report of each kind of its case, `{name, value, unit}` (F-1597, ADR 1682 D5).
    pub(super) fn patch_reports(
        &self,
        id: &str,
        patch: &str,
        field: &str,
        step: u64,
    ) -> (Option<Value>, Option<Value>) {
        let Ok(dir) = self.project().run_dir(id) else {
            return (None, None);
        };
        let Some(case) = self.settings_of(id, &dir) else {
            return (None, None);
        };
        let all = ReportDef::from_case(&case);
        let on = |r: &&ReportDef| r.patch == patch;
        let flow = all.iter().filter(on).find(|r| r.kind == ReportKind::MassFlow);
        let mean = all
            .iter()
            .filter(on)
            .find(|r| r.kind == ReportKind::MassWeightedAverage && r.field == field);
        if flow.is_none() && mean.is_none() {
            return (None, None);
        }
        let read = |r: Option<&ReportDef>| {
            let r = r?;
            let v = self.with_lines(id, &dir, |lines, _| {
                let of = lines.monitors.get(&r.name)?;
                let at = of.iter().rev().find(|(row, _)| lines.rows[*row].0 == step)?;
                Some(at.1).filter(|v| v.is_finite())
            });
            Some(json!({"name": r.name, "value": v.ok()??, "unit": r.unit()}))
        };
        (read(flow), read(mean))
    }

    /// What the chart `c` of a window's scene shows now (D2, D3); with `most`, the points of each series, at most so many.
    pub(super) fn chart_now(&self, c: &Value, most: Option<usize>) -> Value {
        let run = c["run"].as_str().unwrap_or_default();
        let mut v = json!({"of": c["of"], "run": run});
        match self.progress(run, c, most) {
            Ok(Value::Object(o)) => {
                if let Some(v) = v.as_object_mut() {
                    v.extend(o);
                }
            }
            Ok(_) => {}
            Err(e) => v["error"] = json!(e.message),
        }
        v
    }

    fn progress(&self, run: &str, c: &Value, most: Option<usize>) -> Result<Value, RpcError> {
        let (id, dir) = self.run_arg(&json!({ "run": run }), "run")?;
        let status = self.project().read_status(&id).map_err(project_error)?;
        let worth = self.value_state(&id, &[]);
        let targets = self.case_of(&id, &dir).and_then(|o| o.targets);
        let text = std::fs::read(dir.join("events.jsonl")).unwrap_or_default();
        let events: Vec<Value> = String::from_utf8_lossy(&text)
            .lines()
            .filter(|l| l.contains("\"start\"") || l.contains("\"state\""))
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();
        let (so_far, starts) = computed(&events, &status.updated);
        let finish = rcfd_project::atomic::read_json::<Value>(&dir.join("metrics.json")).unwrap_or(Value::Null);
        let own = finish["solver_finish"]["elapsed_s"].as_f64();
        let elapsed = own.filter(|_| status.state.is_terminal() && starts == 1).or(so_far);
        self.with_lines(&id, &dir, |lines, asked| {
            let left = match elapsed {
                Some(s) if status.state == RunState::Running && starts == 1 => left(lines, asked, s),
                _ => Value::Null,
            };
            let mut says = sentence(&status, lines, asked, elapsed, &left);
            if worth["state"] != "running" {
                says = format!("{says} {}", worth["says"].as_str().unwrap_or_default());
            }
            let reason = status.reason.clone().filter(|_| status.state == RunState::Failed);
            let notices = worth["notices"].as_array().into_iter().flatten();
            let mut unusual: Vec<String> = reason.into_iter().collect();
            unusual.extend(notices.filter_map(|n| n["says"].as_str().map(String::from)));
            let timed = lines.timed();
            let mut plots = vec![json!({"name": "residuals", "unit": "", "log": true, "limits": limits(targets),
                "series": lines.residuals.iter().map(|(n, s)| lines.series(n, Some(s), timed, most)).collect::<Vec<_>>()})];
            let all = watchable(lines, asked);
            let watch: Vec<String> = match c["watch"].as_array() {
                Some(w) => w.iter().filter_map(|n| n.as_str().map(String::from)).collect(),
                None => all.iter().take(WATCH).cloned().collect(),
            };
            for name in &watch {
                let unit = asked.reports.iter().find(|r| r.0 == *name).map(|r| r.1.as_str());
                let series = lines.series(name, lines.monitors.get(name), timed, most);
                plots.push(json!({"name": name, "unit": unit.filter(|u| !u.is_empty()), "log": false, "limits": [],
                    "series": [series]}));
            }
            let last = lines.rows.last();
            json!({"state": state_name(status.state), "says": says, "unusual": unusual,
                "step": last.map(|r| r.0), "time": last.filter(|_| timed).map(|r| r.1), "elapsed_s": elapsed, "left": left,
                "x": if timed { json!({"name": "time", "unit": "s"}) } else { json!({"name": "iteration", "unit": ""}) },
                "plots": plots, "left_out": all.iter().filter(|n| !watch.contains(n)).collect::<Vec<_>>()})
        })
    }
}

/// The names of the values a run watches, from its case and its lines.
fn watchable(lines: &Lines, asked: &Asked) -> Vec<String> {
    let mut all: Vec<String> = asked.reports.iter().map(|r| r.0.clone()).collect();
    all.extend(lines.monitors.keys().cloned());
    all.sort();
    all.dedup();
    all
}

/// The two targets of a steady run, one line when they are the same.
fn limits(targets: Option<[f64; 2]>) -> Value {
    match targets {
        Some([u, p]) if u == p => json!([{"name": "target of u and p", "value": u}]),
        Some([u, p]) => json!([{"name": "target of u", "value": u}, {"name": "target of p", "value": p}]),
        None => json!([]),
    }
}
