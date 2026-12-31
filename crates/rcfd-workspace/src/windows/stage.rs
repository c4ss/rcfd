//! The clock of the windows, the place selected in them, and who holds which control (F-1423, ADR 1552).
//!
//! All of it is one file of the project, `.rcfd/stage.json`: `{clock, selection?, held, lead, requests}`. Without it the
//! clock follows the newest snapshot and nobody holds anything. Where a playing clock stands follows from the file and the
//! time of day ([`stands`]); nothing is written while it plays.
//!
//! Four controls: `clock`, `selection`, and for each window its `camera` and the `window` itself (its place, and that it
//! stays open). The person takes one by touching it (the `by_hand` calls here, which are no tools), and then no tool moves
//! it: [`guard`] is asked by every one that would. It comes back when the person gives it ([`Workspace::hand_control`]) or
//! by a call that carries a new request of the person. Such a call leaves an entry in `taken`, which the windows show until
//! the person has seen it or takes the control back ([`Workspace::answer_taken`], ADR 1556).

use super::*;
use crate::view::live_canvases;
use rcfd_post::derived::{cell_at, nearest_inside};
use std::time::{SystemTime, UNIX_EPOCH};

/// The file of the clock and the controls.
pub const STAGE: &str = ".rcfd/stage.json";
/// Its `format`.
pub const STAGE_FORMAT: &str = "rcfd-stage";
/// The controls the person can hold.
pub const CONTROLS: [&str; 4] = ["camera", "clock", "selection", "window"];
/// The journal kinds.
pub const WINDOW_CLOCK: &str = "window_clock";
/// See [`WINDOW_CLOCK`].
pub const WINDOW_SELECTION: &str = "window_selection";
/// See [`WINDOW_CLOCK`].
pub const WINDOW_CONTROL: &str = "window_control";
/// How long a replay takes that names neither its duration nor its speed, seconds.
const REPLAY_S: f64 = 10.0;
/// Whether the windows go to what is read (F-1597, ADR 1682 D7): `false` in the stage when the person has switched it off,
/// else not there.
pub(super) const FOLLOW: &str = "follow";
/// Requests remembered, so that the same words do not count twice.
const REQUESTS: usize = 100;
/// Half the size of what is in view around a place, as a part of the scene's diagonal.
const AROUND: f64 = 0.15;

pub(super) type Stage = Map<String, Value>;

fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1e3)
}

/// Where a clock stands that began at `from` `elapsed` ms ago and goes to `to` at `rate` snapshots a second: the snapshot,
/// and the ms until the next one; `None` at the end.
pub fn stands(from: usize, to: usize, rate: f64, round: bool, elapsed: f64) -> (usize, Option<f64>) {
    let n = to.saturating_sub(from) + 1;
    let k = (elapsed.max(0.0) * rate / 1e3).floor();
    if n == 1 || (!round && k >= (n - 1) as f64) {
        return (from + n - 1, None);
    }
    let left = ((k + 1.0) * 1e3 / rate - elapsed.max(0.0)).max(1.0);
    (from + (k % n as f64) as usize, Some(left))
}

/// What all windows show, at one instant.
pub(super) struct Moment {
    /// The clock's run, the snapshot it stands at, its step and time; `None` while the newest is followed.
    pub(super) at: Option<(String, usize, u64, f64)>,
    pub(super) report: Value,
}

/// The runs that the open windows show, each with the name of its window; a window of curves shows those of the scene
/// whose probes it has.
fn shown_runs(files: &Files) -> Vec<(String, String)> {
    let mut all = Vec::new();
    for (name, o) in open_ones(files) {
        let of = o.get("curve").and_then(|c| c["of"].as_str());
        let of = of.and_then(|n| read_file(n, files.get(n)?).ok());
        all.extend(
            runs_of(of.as_ref().unwrap_or(&o))
                .into_iter()
                .map(|r| (name.clone(), r)),
        );
    }
    all
}

/// The runs a window shows.
fn runs_of(o: &Map<String, Value>) -> Vec<String> {
    let of = |k: &str| {
        o.get(k)
            .and_then(Value::as_object)
            .into_iter()
            .flat_map(|m| m.values().filter_map(|v| v["run"].as_str()))
            .map(String::from)
            .collect::<Vec<_>>()
    };
    let mut all: Vec<String> = o["scene"]["run"].as_str().map(String::from).into_iter().collect();
    all.extend(of("draw"));
    all.extend(of("probes"));
    all
}

/// Whether the person holds `control` (of `window`), and since when.
pub(super) fn held<'a>(stage: &'a Stage, control: &str, window: &str) -> Option<&'a Value> {
    let h = stage.get("held")?.get(control)?;
    match control {
        "camera" | "window" => h.get(window),
        _ => Some(h),
    }
}

/// The refusal of a call that would move what the person holds.
pub(super) fn guard(stage: &Stage, control: &str, window: &str) -> Result<(), RpcError> {
    let Some(h) = held(stage, control, window) else {
        return Ok(());
    };
    let what = match control {
        "camera" | "window" => format!("the {control} of window '{window}'"),
        _ => format!("the {control}"),
    };
    let how = match control {
        "clock" | "selection" => "call again with request, or call take_control",
        _ => "call take_control with request",
    };
    Err(RpcError {
        code: REFUSED,
        message: format!(
            "the person holds {what}, so no tool moves it; nothing was changed. It comes back when the person presses Follow Claude in the window. If the person has just asked for this, {how}: the person's own new words"
        ),
        data: Some(json!({"held_by": "person", "control": control, "window": window, "since": h["since"]})),
    })
}

/// The person's words of a new request, checked against those that have counted.
fn request_arg(args: &Value) -> Result<Option<String>, RpcError> {
    match args.get("request") {
        None | Some(Value::Null) => Ok(None),
        Some(v) => match v.as_str().map(str::trim) {
            Some(s) if (1..=500).contains(&s.chars().count()) => Ok(Some(s.to_string())),
            _ => Err(err(
                PARAMS,
                "request is what the person has just asked for, in their words: 1 to 500 characters",
            )),
        },
    }
}

/// Let `control` go back to Claude; the clock and the selection as Claude led them, a replay from where it was stopped.
fn give(stage: &mut Stage, control: &str, window: &str) -> bool {
    if held(stage, control, window).is_none() {
        return false;
    }
    match control {
        "camera" | "window" => {
            if let Some(m) = stage["held"][control].as_object_mut() {
                m.remove(window);
                if m.is_empty() {
                    stage["held"].as_object_mut().map(|h| h.remove(control));
                }
            }
        }
        _ => {
            stage["held"].as_object_mut().map(|h| h.remove(control));
            let lead = stage.get_mut("lead").and_then(Value::as_object_mut);
            let Some(mut lead) = lead.and_then(|l| l.remove(control)) else {
                return true;
            };
            let mut v = lead["was"].take();
            if let (Some(began), Some(taken)) = (v["started"].as_f64(), lead["taken"].as_f64()) {
                v["started"] = json!(began + now_ms() - taken);
            }
            stage.insert(control.into(), v);
        }
    }
    true
}

/// The person takes `control`: what Claude led to is kept for the way back.
fn take(stage: &mut Stage, control: &str, window: &str) -> bool {
    if held(stage, control, window).is_some() {
        return false;
    }
    let since = json!({"by": "person", "since": rcfd_project::time::now()});
    let all = stage.entry("held").or_insert(json!({}));
    match control {
        "camera" | "window" => all[control][window] = since,
        _ => {
            all[control] = since;
            let was = stage.get(control).cloned().unwrap_or(Value::Null);
            stage.entry("lead").or_insert(json!({}))[control] = json!({"was": was, "taken": now_ms()});
        }
    }
    true
}

/// What a request gave back, as the windows and the journal say it (ADR 1556 D3). Whether the person said the words the
/// engine cannot know, and the sentence does not claim it.
fn says(controls: &[&str], window: &str, request: &str) -> String {
    let what: Vec<String> = controls
        .iter()
        .map(|c| match *c {
            "camera" => format!("the camera of window '{window}'"),
            "window" => format!("window '{window}'"),
            c => format!("the {c}"),
        })
        .collect();
    format!(
        "Claude moves {} again, because it says you asked: \"{request}\"",
        what.join(" and ")
    )
}

/// The entry of a request that gives the held ones of `which` back, with what the person had there.
fn note_taken(stage: &mut Stage, which: &[&str], window: &str, request: &str) {
    let controls: Vec<&str> = which
        .iter()
        .copied()
        .filter(|c| held(stage, c, window).is_some())
        .collect();
    let now = now_ms();
    let mut was = json!({});
    for c in controls.iter().filter(|c| ["clock", "selection"].contains(c)) {
        was[*c] = stage.get(*c).cloned().unwrap_or(Value::Null);
    }
    let of_window = controls.iter().any(|c| ["camera", "window"].contains(c));
    let all = stage.entry("taken").or_insert(json!([]));
    let id = all
        .as_array()
        .and_then(|a| a.last())
        .and_then(|e| e["id"].as_u64())
        .map_or(now as u64, |last| (now as u64).max(last + 1));
    if let Some(all) = all.as_array_mut() {
        all.push(
            json!({"id": id, "controls": controls, "window": if of_window { window } else { "" }, "request": request,
            "says": says(&controls, window, request), "at": now, "was": was}),
        );
    }
}

/// A call that moves the controls `which` of `window`: by the person's hand it takes them; a tool's is refused while the
/// person holds one, unless it carries a new request.
fn lead(
    stage: &mut Stage,
    which: &[&str],
    window: &str,
    by_hand: bool,
    request: &Option<String>,
) -> Result<(), RpcError> {
    if by_hand {
        for c in which {
            take(stage, c, window);
        }
        return Ok(());
    }
    if which.iter().any(|c| held(stage, c, window).is_some()) {
        if let Some(r) = request {
            let used = stage.entry("requests").or_insert(json!([]));
            let used = used
                .as_array_mut()
                .ok_or_else(|| err(INTERNAL, format!("{STAGE}: requests is not a list")))?;
            if used.iter().any(|u| u == r) {
                return Err(RpcError {
                    code: REFUSED,
                    message: format!("the request \"{r}\" has already given a control back once; only a new request of the person does. Nothing was changed"),
                    data: Some(json!({"held_by": "person", "control": which[0], "window": window, "request": r})),
                });
            }
            used.push(json!(r));
            let extra = used.len().saturating_sub(REQUESTS);
            used.drain(..extra);
            note_taken(stage, which, window, r);
            for c in which {
                give(stage, c, window);
            }
        }
    }
    which.iter().try_for_each(|c| guard(stage, c, window))
}

/// What a change of the stage writes and answers.
struct Change {
    stage: Stage,
    line: Option<(&'static str, Value)>,
    answer: Value,
}

/// The snapshot a caller asked for.
struct Found {
    i: usize,
    /// What was asked for, when it is no stored moment itself, and the two it lies between.
    asked: Option<Value>,
    between: Option<Value>,
    event: Option<Value>,
}

impl Workspace {
    pub(super) fn stage_bytes(&self) -> Result<Option<Vec<u8>>, RpcError> {
        let p = self.root().join(STAGE);
        if !p.is_file() {
            return Ok(None);
        }
        rcfd_project::atomic::read(&p).map(Some).map_err(project_error)
    }

    /// The stage as it is; empty when there is none.
    pub(super) fn stage(&self) -> Result<(Stage, Option<Vec<u8>>), RpcError> {
        let Some(b) = self.stage_bytes()? else {
            return Ok((Stage::new(), None));
        };
        let bad = |why: String| {
            err(
                VALIDATION,
                format!("{STAGE}: {why}; delete the file to follow the newest snapshot again"),
            )
        };
        match serde_json::from_slice(&b) {
            Ok(Value::Object(o))
                if o.get("format") == Some(&json!(STAGE_FORMAT)) && o.get("version") == Some(&json!(1)) =>
            {
                Ok((o, Some(b)))
            }
            Ok(_) => Err(bad("is not a stage this engine reads".into())),
            Err(e) => Err(bad(format!("does not read: {e}"))),
        }
    }

    /// What the windows show now, by the clock and the open windows.
    pub(super) fn moment(&self, files: &Files) -> Result<Moment, RpcError> {
        let (stage, _) = self.stage()?;
        let clock = stage.get("clock").cloned().unwrap_or(Value::Null);
        let runs: Vec<String> = shown_runs(&self.shown_files(files))
            .into_iter()
            .map(|(_, r)| r)
            .collect();
        // a clock whose run no window shows any more says nothing about the others
        let own = clock["run"].as_str().filter(|r| runs.iter().any(|x| x == r));
        let mut report = json!({"mode": "live"});
        let run = own.map(String::from).or_else(|| runs.first().cloned());
        let Some(run) = run else {
            return Ok(Moment { at: None, report });
        };
        let r = self
            .project()
            .run_dir(&run)
            .ok()
            .and_then(|d| Reader::open(&d.join("fields")).ok());
        let Some(r) = r.filter(|r| !r.snapshots().is_empty()) else {
            return Ok(Moment { at: None, report });
        };
        let last = r.snapshots().len() - 1;
        let get = |k: &str| (clock[k].as_u64().unwrap_or(0) as usize).min(last);
        let mut at = last;
        if own.is_some() && clock["mode"] != "live" {
            at = get("snapshot");
            report["mode"] = json!("held");
            if clock["mode"] == "playing" {
                let (from, to, rate) = (get("from"), get("to"), clock["rate"].as_f64().unwrap_or(1.0));
                let since = now_ms() - clock["started"].as_f64().unwrap_or(0.0);
                let (i, next) = stands(from, to, rate, clock["loop"] == true, since);
                at = i;
                if next.is_some() {
                    report["mode"] = json!("playing");
                    report["next_ms"] = json!(next);
                }
                for k in ["from", "to", "rate", "loop"] {
                    report[k] = clock[k].clone();
                }
            }
            for k in ["asked", "between"] {
                if let Some(v) = clock.get(k) {
                    report[k] = v.clone();
                }
            }
        }
        let s = r.snapshots()[at];
        report["run"] = json!(run);
        report["snapshot"] = json!(at);
        report["snapshots"] = json!(last + 1);
        report["step"] = json!(s.step);
        report["time"] = json!(s.time);
        report["x"] = json!(if r.snapshots().iter().any(|s| s.time != 0.0) {
            "time"
        } else {
            "step"
        });
        Ok(Moment {
            at: (report["mode"] != "live").then_some((run, at, s.step, s.time)),
            report,
        })
    }

    /// The moment, the controls held and the place selected, for `list_windows`.
    pub(super) fn stage_report(&self, m: &Moment) -> Result<Value, RpcError> {
        let (stage, _) = self.stage()?;
        let mut v = json!({"clock": m.report, "held": stage.get("held").cloned().unwrap_or(json!({}))});
        // what the person has not seen yet; what they had there is the engine's own business
        if let Some(all) = stage.get("taken").and_then(Value::as_array).filter(|a| !a.is_empty()) {
            let mut all = all.clone();
            for e in all.iter_mut().filter_map(Value::as_object_mut) {
                e.remove("was");
            }
            v["taken"] = json!(all);
        }
        if let Some(f) = stage.get(FOLLOW) {
            v[FOLLOW] = f.clone();
        }
        if let Some(s) = stage.get("selection").filter(|s| s.is_object()) {
            let mut s = s.clone();
            if s["cell"].is_u64() && s["field"].is_string() {
                let run = s["run"].clone();
                let i = run.as_str().and_then(|r| self.shown_at(m, r));
                let now = self.probe_now(&run, &s, i, None);
                if let Some(s) = s.as_object_mut() {
                    s.extend(now);
                }
            }
            v["selection"] = s;
        }
        Ok(v)
    }

    /// Work out a change of the stage and write it if stage and windows still are as they were, under the lock.
    fn commit_stage(
        &self,
        who: &str,
        reason: Option<String>,
        plan: impl Fn(Stage, &Files) -> Result<Change, RpcError>,
    ) -> Result<Value, RpcError> {
        for _ in 0..TRIES {
            let (old, bytes) = self.stage()?;
            let files = self.window_files()?;
            let c = plan(old.clone(), &files)?;
            let mut hash = bytes.as_ref().map(|b| hash_bytes(b));
            if c.stage != old || c.line.is_some() {
                rcfd_api::cancel::begin_write();
                std::fs::create_dir_all(self.root().join(DIR)).map_err(|e| err(INTERNAL, format!("{DIR}: {e}")))?;
                let _held = rcfd_project::atomic::lock_edit(self.root(), DIR, who).map_err(project_error)?;
                if self.stage_bytes()? != bytes || self.window_files()? != files {
                    continue;
                }
                let mut s = c.stage;
                let entry = |s: &Stage| s.get("taken").and_then(|t| t.as_array()?.last().cloned());
                let gave = entry(&s).filter(|e| entry(&old).is_none_or(|o| o["id"].as_u64() < e["id"].as_u64()));
                s.insert("format".into(), json!(STAGE_FORMAT));
                s.insert("version".into(), json!(1));
                let new = serde_json::to_vec_pretty(&Value::Object(s)).map_err(|e| err(INTERNAL, e.to_string()))?;
                rcfd_project::atomic::atomic_write(&self.root().join(STAGE), &new).map_err(project_error)?;
                hash = Some(hash_bytes(&new));
                if let Some((kind, Value::Object(mut line))) = c.line {
                    line.insert("path".into(), json!(STAGE));
                    if let Some(e) = gave {
                        line.insert("gave_back".into(), e["controls"].clone());
                        line.insert("says".into(), e["says"].clone());
                    }
                    line.insert("hash".into(), json!(hash));
                    journal::append(self.root(), kind, &self.origin(who, reason.clone()), line);
                }
            }
            let mut answer = c.answer;
            answer["path"] = json!(STAGE);
            answer["hash"] = json!(hash);
            answer["studios"] = json!(live_canvases(self.root()));
            return Ok(answer);
        }
        Err(err(
            CONFLICT,
            "another client changed the windows at the same time; nothing was written, call again",
        ))
    }

    /// The run whose snapshots the clock counts: `run` if given, else that of `window`, else the clock's, else the first
    /// open window's.
    fn clock_run(&self, args: &Value, stage: &Stage, files: &Files) -> Result<String, RpcError> {
        let no = |key: &str, reason: String, possible: Vec<String>| {
            let mut i = Issues::new();
            issue(&mut i, key, reason, Some(json!(possible)));
            refused(&i)
        };
        if open_ones(files).is_empty() {
            return Err(err(
                BAD_STATE,
                "no window is open, so there is nothing to show at another moment: open one with open_window",
            ));
        }
        let of = shown_runs(&self.shown_files(files));
        let mut shown: Vec<String> = of.iter().map(|(_, r)| r.clone()).collect();
        shown.dedup();
        if let Some(r) = args.get("run").filter(|v| !v.is_null()) {
            return match r.as_str().filter(|r| shown.iter().any(|s| s == r)) {
                Some(r) => Ok(r.to_string()),
                None => Err(no("run", format!("{r} is shown in no open window"), shown)),
            };
        }
        if args.get("window").is_some_and(|v| !v.is_null()) {
            let name = window_arg(args)?;
            let run = of.iter().find(|(n, _)| *n == name).map(|(_, r)| r.clone());
            return run.ok_or_else(|| {
                let mut names: Vec<String> = of.iter().map(|(n, _)| n.clone()).collect();
                names.dedup();
                no("window", format!("'{name}' is no open window with a run"), names)
            });
        }
        let own = stage.get("clock").and_then(|c| c["run"].as_str());
        let own = own.filter(|r| shown.iter().any(|s| s == r));
        own.map(String::from)
            .or_else(|| shown.first().cloned())
            .ok_or_else(|| err(BAD_STATE, "the open windows show no run"))
    }

    fn reader_of(&self, run: &str) -> Result<Reader, RpcError> {
        let dir = self.project().run_dir(run).map_err(project_error)?.join("fields");
        let r = Reader::open(&dir).map_err(|e| err(NOT_FOUND, format!("the fields of {run} do not read: {e}")))?;
        if r.snapshots().is_empty() {
            return Err(err(NOT_FOUND, format!("run {run} has stored no snapshot yet")));
        }
        Ok(r)
    }

    /// The snapshot that `spec` names: `{snapshot | step | time | event: "first" or "last" | monitor with extreme}`.
    fn find(&self, run: &str, r: &Reader, spec: &Value, key: &str) -> Result<Found, RpcError> {
        let s = r.snapshots();
        let last = s.len() - 1;
        let no = |k: &str, reason: String, possible: Option<Value>| {
            let mut i = Issues::new();
            issue(&mut i, format!("{key}{k}"), reason, possible);
            refused(&i)
        };
        let is = |i: usize| Found {
            i,
            asked: None,
            between: None,
            event: None,
        };
        let one = |i: usize| json!({"snapshot": i, "step": s[i].step, "time": s[i].time});
        if let Some(v) = spec.get("snapshot") {
            return match v.as_u64().filter(|i| *i as usize <= last) {
                Some(i) => Ok(is(i as usize)),
                None => Err(no(
                    ".snapshot",
                    format!("{v} is not a snapshot of {run}"),
                    Some(json!({"from": 0, "to": last})),
                )),
            };
        }
        if let Some(v) = spec.get("event") {
            return match v.as_str() {
                Some("first") => Ok(is(0)),
                Some("last") => Ok(is(last)),
                _ => Err(no(".event", format!("{v} is no event"), Some(json!(["first", "last"])))),
            };
        }
        if let Some(v) = spec.get("time") {
            let t = v.as_f64().filter(|t| t.is_finite());
            let t = t.ok_or_else(|| no(".time", format!("{v} is not a time in seconds"), None))?;
            if s.iter().all(|s| s.time == 0.0) {
                let steps = json!({"steps": [s[0].step, s[last].step]});
                return Err(no(
                    ".time",
                    format!("{run} is steady: its snapshots have steps, not times"),
                    Some(steps),
                ));
            }
            let i = r.by_time(t, rcfd_tsstore::Pick::Nearest).unwrap_or(last);
            if (s[i].time - t).abs() <= 1e-9 * t.abs().max(s[last].time.abs()) {
                return Ok(is(i));
            }
            let k = s.partition_point(|s| s.time <= t);
            let between = (k > 0 && k <= last).then(|| json!([one(k - 1), one(k)]));
            return Ok(Found {
                asked: Some(json!({"time": t})),
                between,
                ..is(i)
            });
        }
        let (step, event) = if let Some(v) = spec.get("step") {
            let n = v
                .as_u64()
                .ok_or_else(|| no(".step", format!("{v} is not a step"), None))?;
            (n, None)
        } else if let Some(v) = spec.get("monitor") {
            let path = self
                .project()
                .run_dir(run)
                .map_err(project_error)?
                .join("residuals.jsonl");
            let bytes = std::fs::read(&path).unwrap_or_default();
            let (all, _, _) = crate::series::residual_series(&bytes, 0, None);
            let name = v.as_str().unwrap_or_default();
            let series = [name.to_string(), format!("monitors.{name}")]
                .iter()
                .find_map(|n| all.get_key_value(n));
            let Some((name, series)) = series else {
                let have: Vec<&str> = all.keys().map(|k| k.strip_prefix("monitors.").unwrap_or(k)).collect();
                return Err(no(
                    ".monitor",
                    format!("{v} is not recorded by {run}"),
                    Some(json!(have)),
                ));
            };
            let sign = match spec["extreme"].as_str() {
                Some("max") => 1.0,
                Some("min") => -1.0,
                _ => {
                    return Err(no(
                        ".extreme",
                        "is required with monitor".into(),
                        Some(json!(["max", "min"])),
                    ))
                }
            };
            let mut best: Option<[f64; 2]> = None;
            for p in series.iter().filter(|p| p[1].is_finite()) {
                if best.is_none_or(|b| sign * p[1] > sign * b[1]) {
                    best = Some(*p);
                }
            }
            let [x, y] = best.ok_or_else(|| no(".monitor", format!("{name} has no finite value yet"), None))?;
            let e = json!({"monitor": name, "extreme": spec["extreme"], "value": y, "step": x as u64});
            (x as u64, Some(e))
        } else {
            let possible = json!(["snapshot", "step", "time", "event", "monitor"]);
            return Err(no("", "names no moment".into(), Some(possible)));
        };
        let i = r.by_step(step, rcfd_tsstore::Pick::Nearest).unwrap_or(last);
        if s[i].step == step {
            return Ok(Found { event, ..is(i) });
        }
        let k = s.partition_point(|s| s.step <= step);
        let between = (k > 0 && k <= last).then(|| json!([one(k - 1), one(k)]));
        let asked = event.clone().unwrap_or(json!({"step": step}));
        Ok(Found {
            asked: Some(asked),
            between,
            event,
            ..is(i)
        })
    }

    /// `seek {to, window?, run?, request?, reason?}` (ADR 1552 D3): the clock to a moment, or a window to a place.
    /// `by_hand`: the person's, which takes the control.
    pub fn seek(&self, args: &Value, by_hand: bool) -> Result<Value, RpcError> {
        Ok(self.said("seek", self.sought(args, by_hand)?))
    }

    fn sought(&self, args: &Value, by_hand: bool) -> Result<Value, RpcError> {
        args_known(args, &["to", "window", "run", "request", "reason"])?;
        const MOMENTS: [&str; 6] = ["snapshot", "step", "time", "event", "monitor", "extreme"];
        const PLACES: [&str; 6] = ["object", "probe", "patch", "at", "field", "extreme"];
        let reason = journal::reason_arg(args)?;
        let request = request_arg(args)?;
        let to = args.get("to").and_then(Value::as_object).filter(|o| !o.is_empty());
        let possible = "{time | step | snapshot | event: first or last | monitor with extreme} or, with window, {object | probe | at: [x, y, z] | field with extreme and maybe object}";
        let to = to.ok_or_else(|| err(PARAMS, format!("to says where: {possible}")))?;
        let spec = Value::Object(to.clone());
        let mut i = Issues::new();
        let place = to
            .keys()
            .any(|k| ["object", "probe", "at", "field"].contains(&k.as_str()));
        known_keys(to, if place { &PLACES } else { &MOMENTS }, "to", &mut i);
        let ways = |all: &[&str]| all.iter().filter(|k| to.contains_key(**k)).count();
        if i.is_empty() && !place && ways(&["snapshot", "step", "time", "event", "monitor"]) > 1 {
            issue(&mut i, "to", "names more than one moment", None);
        }
        if i.is_empty() && place && ways(&["probe", "at", "field"]) > 1 {
            issue(&mut i, "to", "names more than one place", None);
        }
        if !i.is_empty() {
            return Err(refused(&i));
        }
        if place {
            return self.seek_place(args, &spec, by_hand, request, reason);
        }
        self.commit_stage("seek", reason, |mut stage, files| {
            let run = self.clock_run(args, &stage, files)?;
            let r = self.reader_of(&run)?;
            let f = self.find(&run, &r, &spec, "to")?;
            lead(&mut stage, &["clock"], "", by_hand, &request)?;
            let mut clock = json!({"mode": "held", "run": run, "snapshot": f.i});
            for (k, v) in [("asked", &f.asked), ("between", &f.between)] {
                if let Some(v) = v {
                    clock[k] = v.clone();
                }
            }
            stage.insert("clock".into(), clock.clone());
            let s = r.snapshots()[f.i];
            let mut answer = json!({"moved": "clock", "run": run, "snapshot": f.i, "snapshots": r.snapshots().len(),
                "step": s.step, "time": s.time, "stored": f.asked.is_none()});
            for (k, v) in [("asked", f.asked), ("between", f.between), ("event", f.event)] {
                if let Some(v) = v {
                    answer[k] = v;
                }
            }
            let line = line_of(json!({"clock": clock}), by_hand, &request);
            Ok(Change {
                stage,
                line: Some((WINDOW_CLOCK, line)),
                answer,
            })
        })
    }

    /// The place `to` in the scene of a window: it is selected, and the camera turns to it unless the person holds it.
    fn seek_place(
        &self,
        args: &Value,
        to: &Value,
        by_hand: bool,
        request: Option<String>,
        reason: Option<String>,
    ) -> Result<Value, RpcError> {
        let files = self.window_files()?;
        let scenes: Named = open_ones(&files)
            .into_iter()
            .filter(|(_, o)| !o.contains_key("curve") && chart::chart_of(o).is_none())
            .collect();
        let name = match args.get("window").filter(|v| !v.is_null()) {
            Some(_) => window_arg(args)?,
            None if scenes.len() == 1 => scenes[0].0.clone(),
            None => {
                let mut i = Issues::new();
                let names: Vec<&String> = scenes.iter().map(|(n, _)| n).collect();
                issue(
                    &mut i,
                    "window",
                    "is required: a place is in the scene of one window",
                    Some(json!(names)),
                );
                return Err(refused(&i));
            }
        };
        let o = self.as_shown(&name, &self.window_of(&files, &name)?);
        if !is(&o, "open") || o.contains_key("curve") || chart::chart_of(&o).is_some() {
            return Err(err(BAD_STATE, format!("window '{name}' shows no scene now")));
        }
        if o["scene"].get("mesh").is_some()
            && o["scene"].get("run").is_none()
            && (to.get("object").is_none() || to.get("field").is_some())
        {
            let m =
                format!("window '{name}' shows a mesh and no run yet: only an object of its scene is a place there");
            return Err(err(BAD_STATE, m));
        }
        let (mut place, size) = self.place_in(&o, to, &self.moment(&files)?)?;
        place["window"] = json!(name);
        let mut answer = self.commit_stage("seek", reason.clone(), |mut stage, _| {
            // a place needs the selection; the camera turns to it too, unless the person holds it and asks for nothing new
            let which: &[&str] = if by_hand || request.is_none() {
                &["selection"]
            } else {
                &["selection", "camera"]
            };
            lead(&mut stage, which, &name, by_hand, &request)?;
            stage.insert("selection".into(), place.clone());
            let mut answer = json!({"moved": "selection", "place": place, "window": name});
            if !by_hand {
                match held(&stage, "camera", &name) {
                    Some(_) => answer["held"] = json!(["camera"]),
                    None => answer["moved"] = json!("selection and camera"),
                }
            }
            let line = line_of(json!({"selection": place, "window": name}), by_hand, &request);
            Ok(Change {
                stage,
                line: Some((WINDOW_SELECTION, line)),
                answer,
            })
        })?;
        if answer["moved"] == "selection and camera" {
            let p = point(place.get("point")).unwrap_or_default();
            let view = &o["view"];
            let (eye, target) = (point(view.get("eye")), point(view.get("target")));
            let dir = eye.zip(target).map_or(THREE_QUARTER, |(e, t)| sub(e, t));
            let half = size / 3f64.sqrt();
            let v = framed(p.map(|x| x - half), p.map(|x| x + half), dir);
            // the middle of a box around the place is the place but for rounding
            let shift = sub(p, point(v.get("target")).unwrap_or(p));
            let eye = along(point(v.get("eye")).unwrap_or(p), shift, 1.0);
            let camera = json!({"eye": eye, "target": p, "up": v["up"]});
            match self.change_scene(&json!({"window": name, "camera": camera, "reason": reason})) {
                Ok(c) => answer["view"] = c["view"].clone(),
                // the person took it in the meantime
                Err(e) if e.code == REFUSED => {
                    answer["moved"] = json!("selection");
                    answer["held"] = json!(["camera"]);
                }
                Err(e) => return Err(e),
            }
        }
        Ok(answer)
    }

    /// The place `to` in window `o`: `{run, field?, point, cell?, ...}`, and half the size of what to show around it.
    fn place_in(&self, o: &Map<String, Value>, to: &Value, m: &Moment) -> Result<(Value, f64), RpcError> {
        let no = |k: &str, reason: String, possible: Option<Value>| {
            let mut i = Issues::new();
            issue(&mut i, format!("to{k}"), reason, possible);
            Err(refused(&i))
        };
        let none = Map::new();
        let draw = o["draw"].as_object().unwrap_or(&none);
        let corners = draw.values().flat_map(|d| {
            [point(d["box"].get("min")), point(d["box"].get("max"))]
                .into_iter()
                .flatten()
        });
        let (lo, hi) = box_of(corners).unwrap_or(([0.0; 3], [1.0; 3]));
        let diagonal = norm(sub(hi, lo));
        let object = match to.get("object") {
            None => None,
            Some(n) => match n.as_str().and_then(|n| draw.get(n)) {
                Some(d) => Some(d),
                None => {
                    return no(
                        ".object",
                        format!("{n} is no object of the scene"),
                        Some(json!(draw.keys().collect::<Vec<_>>())),
                    )
                }
            },
        };
        if let Some(n) = to.get("probe") {
            let probes = o.get("probes").and_then(Value::as_object).unwrap_or(&none);
            let Some(p) = n.as_str().and_then(|n| probes.get(n)) else {
                return no(
                    ".probe",
                    format!("{n} is no probe of the window"),
                    Some(json!(probes.keys().collect::<Vec<_>>())),
                );
            };
            let run = p.get("run").unwrap_or(&o["scene"]["run"]);
            return Ok((
                json!({"probe": n, "run": run, "field": p["field"], "point": p["point"], "cell": p["cell"]}),
                AROUND * diagonal,
            ));
        }
        let coloured = object.or_else(|| draw.values().find(|d| d["field"].is_string()));
        let run = object
            .map(|d| d["run"].clone())
            .or_else(|| o["scene"].get("run").cloned())
            .or_else(|| draw.values().next().map(|d| d["run"].clone()))
            .unwrap_or(Value::Null);
        if let (Some(d), None, None) = (object, to.get("at"), to.get("field")) {
            let (Some(lo), Some(hi)) = (point(d["box"].get("min")), point(d["box"].get("max"))) else {
                return no(".object", "has no box".into(), None);
            };
            let middle = [0, 1, 2].map(|k| 0.5 * (lo[k] + hi[k]));
            return Ok((
                json!({"object": to["object"], "run": d["run"], "point": middle}),
                0.5 * norm(sub(hi, lo)),
            ));
        }
        let mut out = Issues::new();
        let at = run.as_str().and_then(|r| self.shown_at(m, r));
        let Some(mut st) = self.stored_at(&run, "to.run", at, &mut out) else {
            return Err(refused(&out));
        };
        if let Some(v) = to.get("at") {
            let Some(q) = point(Some(v)) else {
                return no(".at", "is [x, y, z] of finite numbers (m)".into(), None);
            };
            // a place picked on the surface may lie outside by a rounding
            let cell = cell_at(&st.mesh, q).or_else(|| {
                nearest_inside(&st.mesh, q)
                    .filter(|(p, _)| norm(sub(*p, q)) <= 1e-3 * diagonal)
                    .map(|n| n.1)
            });
            let Some(cell) = cell else {
                let near = nearest_inside(&st.mesh, q).map(|(n, _)| json!({"nearest": n, "distance": norm(sub(n, q))}));
                return no(".at", format!("{v} is outside the mesh"), near);
            };
            let field = coloured.map_or(Value::Null, |d| d["field"].clone());
            return Ok((
                json!({"run": run, "field": field, "point": q, "cell": cell}),
                AROUND * diagonal,
            ));
        }
        let mut have: Vec<String> = st.cell_fields().into_iter().map(String::from).collect();
        if st.has_velocity() {
            have.push("speed".into());
        }
        let Some(field) = to["field"]
            .as_str()
            .filter(|f| have.iter().any(|h| h == f))
            .map(String::from)
        else {
            return no(
                ".field",
                format!("{} is not stored by the run", to["field"]),
                Some(json!(have)),
            );
        };
        let sign = match to["extreme"].as_str() {
            Some("max") => 1.0,
            Some("min") => -1.0,
            _ => return no(".extreme", "is required with field".into(), Some(json!(["max", "min"]))),
        };
        let cells: Vec<usize> = match object {
            None => (0..st.mesh.n_cells()).collect(),
            Some(d) if d["show"] == "surface" => {
                let own = d["patch"].as_str().and_then(|p| surfaces::faces(&st.mesh, p));
                let faces = own
                    .filter(|f| !f.is_empty())
                    .or_else(|| surfaces::faces_or_all(&st.mesh, None));
                faces
                    .unwrap_or_default()
                    .into_iter()
                    .map(|f| st.mesh.owner()[f])
                    .collect()
            }
            Some(_) => {
                return no(
                    ".object",
                    "is no surface: a largest value is found on a surface or in the whole mesh".into(),
                    None,
                )
            }
        };
        let values = if field == "speed" {
            speeds(&mut st)
        } else {
            st.values(&field)
        };
        let values = values.map_err(|e| err(INTERNAL, e))?;
        let mut best: Option<usize> = None;
        for c in cells.into_iter().filter(|c| values[*c].is_finite()) {
            if best.is_none_or(|b| sign * values[c] > sign * values[b]) {
                best = Some(c);
            }
        }
        let Some(c) = best else {
            return no(".field", "has no finite value".into(), None);
        };
        let mut v = json!({"run": run, "field": field, "extreme": to["extreme"], "point": st.mesh.cell_centres()[c],
            "cell": c, "snapshot": st.last, "value": values[c], "unit": st.unit(&field)});
        if object.is_some() {
            v["object"] = to["object"].clone();
        }
        Ok((v, AROUND * diagonal))
    }

    /// `play {do?, from?, to?, seconds? | speed?, loop?, window?, run?, request?, reason?}` (ADR 1552 D3).
    pub fn play(&self, args: &Value, by_hand: bool) -> Result<Value, RpcError> {
        args_known(
            args,
            &[
                "do", "from", "to", "seconds", "speed", "loop", "window", "run", "request", "reason",
            ],
        )?;
        let reason = journal::reason_arg(args)?;
        let request = request_arg(args)?;
        let given = |k: &str| args.get(k).filter(|v| !v.is_null());
        let what = match given("do") {
            None => "play",
            Some(v) => match v
                .as_str()
                .and_then(|v| ["play", "pause", "live"].into_iter().find(|d| *d == v))
            {
                Some(d) => d,
                None => return Err(err(PARAMS, format!("do is play, pause or live, not {v}"))),
            },
        };
        if what != "play" {
            if let Some(k) = ["from", "to", "seconds", "speed", "loop"]
                .iter()
                .find(|k| given(k).is_some())
            {
                return Err(err(PARAMS, format!("'{k}' goes with do: play")));
            }
        }
        let number = |k: &str| match given(k) {
            None => Ok(None),
            Some(v) => match v.as_f64().filter(|x| x.is_finite() && *x > 0.0) {
                Some(x) => Ok(Some(x)),
                None => Err(err(PARAMS, format!("{k} must be a number above 0, not {v}"))),
            },
        };
        let (seconds, speed) = (number("seconds")?, number("speed")?);
        if seconds.is_some() && speed.is_some() {
            return Err(err(
                PARAMS,
                "give seconds for the whole range or speed in snapshots a second, not both",
            ));
        }
        let round = match given("loop") {
            None => None,
            Some(Value::Bool(b)) => Some(*b),
            Some(v) => return Err(err(PARAMS, format!("loop must be true or false, not {v}"))),
        };
        self.commit_stage("play", reason, |mut stage, files| {
            let run = self.clock_run(args, &stage, files)?;
            let r = self.reader_of(&run)?;
            let last = r.snapshots().len() - 1;
            let now = self.moment(files)?.report;
            let own = now["run"] == json!(run);
            lead(&mut stage, &["clock"], "", by_hand, &request)?;
            let old = stage.get("clock").cloned().unwrap_or(Value::Null);
            let at = if own {
                now["snapshot"].as_u64().unwrap_or(0) as usize
            } else {
                last
            };
            let clock = match what {
                "live" => json!({"mode": "live", "run": run}),
                "pause" => json!({"mode": "held", "run": run, "snapshot": at}),
                _ => {
                    let end = |k: &str| given(k).map(|v| self.find(&run, &r, v, k)).transpose();
                    let (a, b) = (end("from")?.map(|f| f.i), end("to")?.map(|f| f.i));
                    // without a range: from where it stands, or all of it again
                    let to = b.unwrap_or(last);
                    let start = a.unwrap_or(if at < to && now["mode"] != "live" { at } else { 0 });
                    if start > to {
                        let mut i = Issues::new();
                        issue(
                            &mut i,
                            "from",
                            format!("snapshot {start} is after {to}, the end of the range"),
                            None,
                        );
                        return Err(refused(&i));
                    }
                    let n = (to - start + 1) as f64;
                    let before = old["rate"].as_f64().filter(|_| a.is_none() && b.is_none());
                    let rate = speed.or(seconds.map(|s| n / s)).or(before).unwrap_or(n / REPLAY_S);
                    // a loop goes round the whole range, also when it begins inside
                    let round = round.unwrap_or(old["loop"] == true && a.is_none() && b.is_none());
                    let from = if round && a.is_none() { 0 } else { start };
                    let began = now_ms() - (start - from) as f64 * 1e3 / rate;
                    json!({"mode": "playing", "run": run, "from": from, "to": to, "rate": rate, "loop": round,
                        "started": began, "snapshot": start})
                }
            };
            stage.insert("clock".into(), clock.clone());
            let mut answer = json!({"moved": "clock", "did": what, "run": run, "snapshots": last + 1});
            for k in ["snapshot", "from", "to", "rate", "loop"] {
                if let Some(v) = clock.get(k) {
                    answer[k] = v.clone();
                }
            }
            if what == "play" {
                let n = clock["to"].as_u64().unwrap_or(0) - clock["from"].as_u64().unwrap_or(0) + 1;
                answer["seconds"] = json!(n as f64 / clock["rate"].as_f64().unwrap_or(1.0));
            }
            let line = line_of(json!({"clock": clock}), by_hand, &request);
            Ok(Change {
                stage,
                line: Some((WINDOW_CLOCK, line)),
                answer,
            })
        })
    }

    /// `take_control {control, window?, request, reason?}` (ADR 1552 D5): the person has asked for something new, so Claude
    /// leads again.
    pub fn take_control(&self, args: &Value) -> Result<Value, RpcError> {
        args_known(args, &["control", "window", "request", "reason"])?;
        let reason = journal::reason_arg(args)?;
        let request = request_arg(args)?;
        if request.is_none() {
            return Err(err(
                PARAMS,
                "missing 'request': what the person has just asked for, in their words",
            ));
        }
        let (control, window) = control_arg(args)?;
        self.commit_stage("take_control", reason, |mut stage, _| {
            let was = held(&stage, control, &window).is_some();
            let old = stage.clone();
            lead(&mut stage, &[control], &window, false, &request)?;
            let line = line_of(
                json!({"control": control, "window": window, "held_by": null}),
                false,
                &request,
            );
            Ok(Change {
                line: (stage != old).then_some((WINDOW_CONTROL, line)),
                stage,
                answer: json!({"control": control, "window": window, "held_by_person": false, "was_held": was}),
            })
        })
    }

    /// The holds of a window that is closed end with it.
    pub(super) fn let_go(&self, name: &str) -> Result<(), RpcError> {
        let of = |stage: &Stage, c: &str| held(stage, c, name).is_some();
        let (stage, _) = self.stage()?;
        if !of(&stage, "camera") && !of(&stage, "window") {
            return Ok(());
        }
        self.commit_stage("close_window", None, |mut stage, _| {
            give(&mut stage, "camera", name);
            give(&mut stage, "window", name);
            Ok(Change {
                stage,
                line: None,
                answer: json!({}),
            })
        })
        .map(drop)
    }

    /// The person takes `control` or gives it back (`give`): the window's touch and its button, or
    /// `rcfd project window-control`. It is not a tool. `control: "all"` gives back all that is held in a window, the clock
    /// and the selection.
    pub fn hand_control(&self, args: &Value) -> Result<Value, RpcError> {
        args_known(args, &["control", "window", "give", "reason"])?;
        let reason = journal::reason_arg(args)?;
        let back = args.get("give") == Some(&json!(true));
        let all = args.get("control") == Some(&json!("all"));
        let (which, window): (Vec<&str>, String) = if all {
            if !back {
                return Err(err(
                    PARAMS,
                    "all controls are given back together, and taken one by one",
                ));
            }
            let w = if args.get("window").is_some() {
                window_arg(args)?
            } else {
                String::new()
            };
            (CONTROLS.to_vec(), w)
        } else {
            let (c, w) = control_arg(args)?;
            (vec![c], w)
        };
        self.commit_stage("hand_control", reason, |mut stage, files| {
            if !window.is_empty() {
                self.window_of(files, &window)?;
            }
            let mut changed = Vec::new();
            for c in &which {
                if if back { give(&mut stage, c, &window) } else { take(&mut stage, c, &window) } {
                    changed.push(*c);
                }
            }
            let line = json!({"control": changed, "window": window, "held_by": if back { Value::Null } else { json!("person") }});
            Ok(Change {
                stage,
                line: (!changed.is_empty()).then_some((WINDOW_CONTROL, line_of(line, true, &None))),
                answer: json!({"changed": changed, "window": window, "held_by_person": !back}),
            })
        })
    }
}

impl Workspace {
    /// The person switches it on or off that the windows go to what is read (ADR 1682 D7): the switch in a window, or
    /// `rcfd project window-follow`. It is not a tool.
    pub fn follow_readings(&self, on: bool, reason: Option<String>) -> Result<Value, RpcError> {
        self.commit_stage("follow_readings", reason, |mut stage, _| {
            let was = stage.get(FOLLOW) != Some(&json!(false));
            match on {
                true => drop(stage.remove(FOLLOW)),
                false => drop(stage.insert(FOLLOW.into(), json!(false))),
            }
            let line = line_of(json!({"follow_readings": on}), true, &None);
            Ok(Change {
                stage,
                line: (was != on).then_some((WINDOW_CONTROL, line)),
                answer: json!({"follow_readings": on, "changed": was != on}),
            })
        })
    }

    /// The person's answer to an entry of `taken` (ADR 1556 D4, D5): seen, or with `back` its controls are theirs again, as
    /// they had them. A control they have touched since stays as it is. It is not a tool.
    pub fn answer_taken(&self, id: u64, back: bool, reason: Option<String>) -> Result<Value, RpcError> {
        self.commit_stage("hand_control", reason, |mut stage, files| {
            let all = stage
                .get("taken")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let Some(e) = all.iter().find(|e| e["id"] == json!(id)).cloned() else {
                let ids: Vec<&Value> = all.iter().map(|e| &e["id"]).collect();
                let mut i = Issues::new();
                issue(
                    &mut i,
                    if back { "back" } else { "seen" },
                    format!("{id} is no entry that waits"),
                    Some(json!(ids)),
                );
                return Err(refused(&i));
            };
            stage.insert("taken".into(), all.iter().filter(|x| **x != e).cloned().collect());
            let window = e["window"].as_str().unwrap_or_default().to_string();
            let open = open_ones(files).iter().any(|(n, _)| *n == window);
            let mut changed = Vec::new();
            for c in CONTROLS
                .iter()
                .filter(|c| back && e["controls"].as_array().is_some_and(|a| a.contains(&json!(c))))
            {
                let shared = ["clock", "selection"].contains(c);
                if !(shared || open) || !take(&mut stage, c, &window) {
                    continue;
                }
                changed.push(*c);
                if shared {
                    let mut was = e["was"][*c].clone();
                    if let (Some(began), Some(at)) = (was["started"].as_f64(), e["at"].as_f64()) {
                        was["started"] = json!(began + now_ms() - at);
                    }
                    stage.insert((*c).into(), was);
                } else {
                    // the page knows the camera that the person had
                    stage["held"][*c][&window]["back"] = json!(true);
                }
            }
            let mut line = json!({"control": changed, "window": window, "request": e["request"], "answered": id});
            line[if back { "taken_back" } else { "seen" }] = json!(true);
            if !changed.is_empty() {
                line["held_by"] = json!("person");
            }
            Ok(Change {
                stage,
                line: Some((WINDOW_CONTROL, line_of(line, true, &None))),
                answer: json!({"changed": changed, "window": window, "held_by_person": back, "request": e["request"]}),
            })
        })
    }
}

/// The fields of a journal line of the stage.
fn line_of(mut v: Value, by_hand: bool, request: &Option<String>) -> Value {
    if by_hand {
        v["by_hand"] = json!(true);
    }
    if let Some(r) = request {
        v["request"] = json!(r);
    }
    v
}

/// The control and, for one that each window has, its window.
fn control_arg(args: &Value) -> Result<(&'static str, String), RpcError> {
    let v = args.get("control").cloned().unwrap_or(Value::Null);
    let Some(c) = CONTROLS.into_iter().find(|c| v == *c) else {
        let mut i = Issues::new();
        issue(&mut i, "control", format!("{v} is no control"), Some(json!(CONTROLS)));
        return Err(refused(&i));
    };
    let window = if ["camera", "window"].contains(&c) {
        window_arg(args)?
    } else {
        String::new()
    };
    Ok((c, window))
}

#[cfg(test)]
mod tests {
    use super::stands;

    /// ADR 1552 C4 (F-1423): where a clock stands, by a table worked out by hand.
    #[test]
    fn c4_where_a_clock_stands() {
        // snapshots 3 to 6 at 2 a second: 500 ms each
        let once = |ms| stands(3, 6, 2.0, false, ms);
        assert_eq!(once(-5.0), (3, Some(500.0)));
        assert_eq!(once(0.0), (3, Some(500.0)));
        assert_eq!(once(499.0), (3, Some(1.0)));
        assert_eq!(once(500.0), (4, Some(500.0)));
        assert_eq!(once(1250.0), (5, Some(250.0)));
        assert_eq!(once(1500.0), (6, None));
        assert_eq!(once(1e9), (6, None));
        let round = |ms| stands(3, 6, 2.0, true, ms);
        assert_eq!(round(1500.0), (6, Some(500.0)));
        assert_eq!(round(2000.0), (3, Some(500.0)));
        assert_eq!(round(10_600.0), (4, Some(400.0)));
        assert_eq!(stands(2, 2, 5.0, true, 700.0), (2, None));
    }
}
