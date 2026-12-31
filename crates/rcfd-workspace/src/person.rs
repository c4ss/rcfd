//! What the engine asks the person before it does it (F-1458, ADR 1596): one request with a number for everything that a
//! client may not do alone, and the budget of the project's runs.
//!
//! A request is a file `.rcfd/requests/<n>.json`. It holds one sentence and `binds`, a hash over everything the answer
//! depends on. Only [`release`] lets it through, for one call with the same `binds` within [`RELEASE_S`]; the command
//! `rcfd project release` calls it after it has made sure of a terminal. No command of [`crate::Workspace::call`] and no
//! MCP tool calls [`release`], [`refuse`] or [`set_budget`].
//!
//! The budget is `.rcfd/budget.json`. Without that file nothing here changes a run. A file that is not exactly a budget
//! counts as a budget of zero, so that damage to it asks more and never less.
//!
//! This holds for the tools of the project, not for a shell: a program that can write files can write these.

use crate::journal::{append, Origin, Reader};
use crate::{err, project_error, RpcError, BAD_STATE, NOT_FOUND, PARAMS};
use rcfd_project::atomic::{self, EditGuard};
use rcfd_project::ProjectError;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// Error code: only the person can let this through; `data.request` holds the request.
pub const ASK_PERSON: i64 = 1210;
/// How long a release or a refusal holds, s.
pub const RELEASE_S: f64 = 86_400.0;
/// The span the budget of the day counts, s (the last 24 hours: midnight frees nothing).
pub const DAY_S: f64 = 86_400.0;
/// Most requests that are open at the same time.
pub const MAX_OPEN: usize = 20;
/// The budget's file.
pub const BUDGET: &str = ".rcfd/budget.json";
/// The folder of the requests.
pub const REQUESTS: &str = ".rcfd/requests";
/// How the budget is set, for the texts.
pub const HOW_TO_SET: &str = "rcfd project budget <dir> --run <time> --day <time>";

const SCHEMA: u64 = 1;

/// Hours of computing that need no question, in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Budget {
    /// One run.
    pub run_s: Option<f64>,
    /// All runs of the last 24 hours, of all clients.
    pub day_s: Option<f64>,
}

impl Budget {
    /// `{run_s, day_s}`.
    pub fn to_json(self) -> Value {
        json!({"run_s": self.run_s, "day_s": self.day_s})
    }
}

/// The object `v` when its keys are exactly known ones and all of `need` are there.
fn exact<'a>(v: &'a Value, need: &[&str], may: &[&str]) -> Option<&'a Map<String, Value>> {
    let o = v.as_object()?;
    let known = o
        .keys()
        .all(|k| need.contains(&k.as_str()) || may.contains(&k.as_str()));
    (known && need.iter().all(|k| o.contains_key(*k)) && o.get("schema")? == &json!(SCHEMA)).then_some(o)
}

fn read_budget(bytes: &[u8]) -> Option<Budget> {
    let v: Value = serde_json::from_slice(bytes).ok()?;
    let o = exact(&v, &["schema"], &["run_s", "day_s"])?;
    let get = |k: &str| match o.get(k) {
        None => Some(None),
        Some(v) => v.as_f64().filter(|x| x.is_finite() && *x > 0.0).map(Some),
    };
    let b = Budget {
        run_s: get("run_s")?,
        day_s: get("day_s")?,
    };
    (b.run_s.is_some() || b.day_s.is_some()).then_some(b)
}

/// The project's budget; `None` when it has none. A budget that cannot be read is zero.
pub fn budget(root: &Path) -> Option<Budget> {
    let path = root.join(BUDGET);
    match atomic::read(&path) {
        Err(e) if missing(&e) && std::fs::symlink_metadata(&path).is_err() => None,
        r => Some(r.ok().and_then(|b| read_budget(&b)).unwrap_or(Budget {
            run_s: Some(0.0),
            day_s: Some(0.0),
        })),
    }
}

fn missing(e: &ProjectError) -> bool {
    matches!(e, ProjectError::Io { source, .. } | ProjectError::Retry { source, .. }
        if source.kind() == std::io::ErrorKind::NotFound)
}

/// The one lock of the budget, the requests and the submission of a run that is counted.
pub(crate) fn lock(root: &Path) -> Result<EditGuard, RpcError> {
    atomic::lock_edit(root, BUDGET, "budget").map_err(project_error)
}

/// Set the budget, or take it away with `None`. For the person only.
pub fn set_budget(root: &Path, b: Option<Budget>, origin: &Origin) -> Result<(), RpcError> {
    let _held = lock(root)?;
    let path = root.join(BUDGET);
    let mut m = Map::new();
    match b {
        Some(b) => {
            m.insert("schema".into(), json!(SCHEMA));
            for (k, v) in [("run_s", b.run_s), ("day_s", b.day_s)] {
                if let Some(v) = v {
                    m.insert(k.into(), json!(v));
                }
            }
            let v = Value::Object(m.clone());
            if read_budget(v.to_string().as_bytes()).is_none() {
                return Err(err(
                    PARAMS,
                    "a budget is a time above zero for one run, for one day or for both",
                ));
            }
            atomic::write_json(&path, &v).map_err(project_error)?;
            m.remove("schema");
        }
        None => match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                return Err(err(crate::INTERNAL, format!("{BUDGET}: {e}")))
            }
            _ => {
                m.insert("off".into(), json!(true));
            }
        },
    }
    append(root, "budget_set", origin, m);
    Ok(())
}

/// One request to the person.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    /// Its number.
    pub n: u64,
    /// What is asked for: `run`, `compute`, `delete`, `overwrite` or `send`.
    pub kind: String,
    /// What the person reads.
    pub sentence: String,
    /// The client that asked.
    pub client: Option<String>,
    /// When.
    pub asked: String,
    /// The hash of everything the answer depends on.
    pub binds: String,
    /// What was estimated ([`crate::estimate`]).
    pub estimate: Value,
    /// `open`, `released`, `refused` or `used`.
    pub state: String,
    /// When the person answered.
    pub answered: Option<String>,
    /// The run that used the release.
    pub run: Option<String>,
}

impl Request {
    /// The request as its file and the tools' answer hold it.
    pub fn to_json(&self) -> Value {
        json!({"schema": SCHEMA, "n": self.n, "kind": self.kind, "sentence": self.sentence, "client": self.client,
            "asked": self.asked, "binds": self.binds, "estimate": self.estimate, "state": self.state,
            "answered": self.answered, "run": self.run})
    }

    fn read(path: &Path, n: u64) -> Option<Request> {
        let v: Value = serde_json::from_slice(&atomic::read(path).ok()?).ok()?;
        let need = [
            "schema", "n", "kind", "sentence", "client", "asked", "binds", "estimate", "state", "answered", "run",
        ];
        let o = exact(&v, &need, &[])?;
        let text = |k: &str| o[k].as_str().map(String::from);
        let maybe = |k: &str| match &o[k] {
            Value::Null => Some(None),
            Value::String(s) => Some(Some(s.clone())),
            _ => None,
        };
        let r = Request {
            n: o["n"].as_u64()?,
            kind: text("kind")?,
            sentence: text("sentence")?,
            client: maybe("client")?,
            asked: text("asked")?,
            binds: text("binds")?,
            estimate: o["estimate"].clone(),
            state: text("state")?,
            answered: maybe("answered")?,
            run: maybe("run")?,
        };
        let known = ["open", "released", "refused", "used"].contains(&r.state.as_str());
        (r.n == n && known).then_some(r)
    }

    /// Answered less than [`RELEASE_S`] ago (a time ahead of the clock does not count).
    fn fresh(&self) -> bool {
        self.answered
            .as_deref()
            .and_then(age_s)
            .is_some_and(|a| (0.0..RELEASE_S).contains(&a))
    }

    fn write(&self, root: &Path) -> Result<(), RpcError> {
        atomic::write_json(&file(root, self.n), &self.to_json()).map_err(project_error)
    }
}

/// Seconds since the UTC time `t`; `None` when it is not one.
pub(crate) fn age_s(t: &str) -> Option<f64> {
    use rcfd_project::time::{now, parse_utc};
    Some(parse_utc(&now())? - parse_utc(t)?)
}

fn file(root: &Path, n: u64) -> PathBuf {
    root.join(REQUESTS).join(format!("{n}.json"))
}

/// The numbers of the request files, in order.
fn numbers(root: &Path) -> Vec<u64> {
    let mut v: Vec<u64> = std::fs::read_dir(root.join(REQUESTS))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(".json")?.parse().ok())
        .collect();
    v.sort_unstable();
    v
}

/// Every request that can be read, in order. A damaged file is none.
pub fn requests(root: &Path) -> Vec<Request> {
    numbers(root)
        .into_iter()
        .filter_map(|n| Request::read(&file(root, n), n))
        .collect()
}

/// What stands about a call with these `binds`.
pub(crate) enum Standing {
    /// Released and not used.
    Released(Request),
    /// Asked and not answered, or refused a short time ago.
    Waits(Request),
    /// Nothing.
    New,
}

pub(crate) fn standing(root: &Path, binds: &str) -> Standing {
    let mut found = Standing::New;
    for r in requests(root).into_iter().filter(|r| r.binds == binds) {
        match r.state.as_str() {
            "released" if r.fresh() => return Standing::Released(r),
            "open" => found = Standing::Waits(r),
            "refused" if r.fresh() => found = Standing::Waits(r),
            _ => {}
        }
    }
    found
}

/// What did not happen, for the texts.
fn nothing(kind: &str) -> &'static str {
    match kind {
        "delete" => "Nothing was removed",
        "overwrite" => "Nothing was written",
        "send" => "Nothing was sent or started",
        _ => "Nothing was started",
    }
}

/// The answer of a tool whose call waits for the person.
pub(crate) fn waits(root: &Path, r: &Request) -> RpcError {
    let message = if r.state == "refused" {
        format!(
            "the person refused request {}: {}. {}.",
            r.n,
            r.sentence,
            nothing(&r.kind)
        )
    } else {
        let other = match r.kind.as_str() {
            "overwrite" => " Or read the file in full with read_project_file (runner_config for the run service's settings) and make the call again.",
            _ => "",
        };
        format!(
            "request {}: {}. {}. Only the person can release it, in a terminal: rcfd project release \"{}\" {}. After that the same call goes through once.{other}",
            r.n,
            r.sentence,
            nothing(&r.kind),
            root.display(),
            r.n
        )
    };
    RpcError {
        code: ASK_PERSON,
        message,
        data: Some(
            json!({"request": {"number": r.n, "kind": r.kind, "sentence": r.sentence, "state": r.state,
            "estimate": r.estimate}, "budget": budget(root).map(Budget::to_json)}),
        ),
    }
}

/// Ask: the request that stands for `binds`, or a new one. Always an error, the answer of the tool. The caller holds
/// [`lock`].
pub(crate) fn ask(
    root: &Path,
    origin: &Origin,
    kind: &str,
    sentence: String,
    binds: &str,
    estimate: Value,
) -> RpcError {
    if let Standing::Waits(r) = standing(root, binds) {
        return waits(root, &r);
    }
    let open = requests(root).iter().filter(|r| r.state == "open").count();
    if open >= MAX_OPEN {
        return RpcError {
            code: ASK_PERSON,
            message: format!(
                "{open} requests wait for the person already, so no new one is made: {sentence}. {}. The person sees them with rcfd project requests \"{}\"",
                nothing(kind),
                root.display()
            ),
            data: Some(json!({"request": null, "open": open})),
        };
    }
    if let Err(e) = std::fs::create_dir_all(root.join(REQUESTS)) {
        return err(crate::INTERNAL, format!("{REQUESTS}: {e}; nothing was started"));
    }
    let mut r = Request {
        n: numbers(root).last().map_or(1, |n| n + 1),
        kind: kind.into(),
        sentence,
        client: origin.actor.as_ref().map(|a| a.client.clone()),
        asked: rcfd_project::time::now(),
        binds: binds.into(),
        estimate,
        state: "open".into(),
        answered: None,
        run: None,
    };
    loop {
        match atomic::write_json_new(&file(root, r.n), &r.to_json()) {
            Ok(()) => break,
            Err(ProjectError::Exists { .. }) => r.n += 1,
            Err(e) => return project_error(e),
        }
    }
    line(root, "person_asked", origin, &r);
    waits(root, &r)
}

fn line(root: &Path, kind: &str, origin: &Origin, r: &Request) {
    let mut m = Map::new();
    m.insert("request".into(), json!(r.n));
    m.insert("sentence".into(), json!(r.sentence));
    if let Some(id) = &r.run {
        m.insert("run".into(), json!(id));
    }
    append(root, kind, origin, m);
}

/// The request `n`, open: what [`release`] and [`refuse`] take.
pub fn open_request(root: &Path, n: u64) -> Result<Request, RpcError> {
    let r = Request::read(&file(root, n), n)
        .ok_or_else(|| err(NOT_FOUND, format!("request {n}: no such request in this project")))?;
    if r.state != "open" {
        return Err(err(
            BAD_STATE,
            format!("request {n} is {} already: {}", r.state, r.sentence),
        ));
    }
    Ok(r)
}

fn answer(root: &Path, n: u64, state: &str, kind: &str, origin: &Origin) -> Result<Request, RpcError> {
    let _held = lock(root)?;
    let mut r = open_request(root, n)?;
    r.state = state.into();
    r.answered = Some(rcfd_project::time::now());
    r.write(root)?;
    line(root, kind, origin, &r);
    Ok(r)
}

/// The person lets request `n` through, once. Only for a caller that has made sure of the person.
pub fn release(root: &Path, n: u64, origin: &Origin) -> Result<Request, RpcError> {
    answer(root, n, "released", "person_released", origin)
}

/// The person says no to request `n`.
pub fn refuse(root: &Path, n: u64, origin: &Origin) -> Result<Request, RpcError> {
    answer(root, n, "refused", "person_refused", origin)
}

/// Use the release `r`: written before what it lets through is done, so that it can never serve twice. The caller holds
/// [`lock`].
pub(crate) fn consume(root: &Path, mut r: Request) -> Result<Request, RpcError> {
    r.state = "used".into();
    r.write(root)?;
    Ok(r)
}

/// Name the run that used the release `r`.
pub(crate) fn used_by(root: &Path, mut r: Request, run: Option<&str>, origin: &Origin) {
    r.run = run.map(String::from);
    // the release is used whether or not this second write succeeds
    let _ = r.write(root);
    line(root, "person_release_used", origin, &r);
}

/// One call that needs the person for `binds`: its release, used now, or the request as an error. The caller writes the
/// journal line of what the release lets through.
pub(crate) fn pass(
    root: &Path,
    origin: &Origin,
    kind: &str,
    binds: &str,
    sentence: String,
    estimate: Value,
) -> Result<Request, RpcError> {
    let _held = lock(root)?;
    match standing(root, binds) {
        Standing::Released(r) => consume(root, r),
        Standing::Waits(r) => Err(waits(root, &r)),
        Standing::New => Err(ask(root, origin, kind, sentence, binds, estimate)),
    }
}

/// What was used of the last 24 hours, s: every run of the journal whoever sent it (ADR 1596 D4), and what was computed
/// outside the runner (trials, the tools that compute in the server).
pub fn used_today(root: &Path) -> f64 {
    let whole = budget(root).and_then(|b| b.run_s);
    let mut sum = 0.0;
    for l in Reader::at_start(root).read() {
        let recent = l["t"].as_str().and_then(age_s).is_some_and(|a| a < DAY_S);
        match l["kind"].as_str() {
            Some("run_submitted") => {
                let Some(id) = l["run"].as_str() else { continue };
                let guess = l["estimate_s"].as_f64().or(whole);
                let spent = crate::estimate::spent(root, id);
                // a run of an earlier day that still computes counts too
                let going = spent.as_ref().is_some_and(|s| !s.ended);
                if !(recent || going) {
                    continue;
                }
                sum += match spent {
                    Some(s) if s.ended => s.seconds,
                    Some(s) => s.seconds.max(guess.unwrap_or(0.0)),
                    None => guess.or(budget(root).and_then(|b| b.day_s)).unwrap_or(0.0),
                };
            }
            Some("computed") if recent => sum += l["seconds"].as_f64().unwrap_or(0.0),
            _ => {}
        }
    }
    sum
}

/// Record `seconds` computed outside the runner by `what`.
pub fn computed(root: &Path, origin: &Origin, what: &str, seconds: f64) {
    let mut m = Map::new();
    m.insert("what".into(), json!(what));
    m.insert("seconds".into(), json!(seconds));
    append(root, "computed", origin, m);
}

/// A time as the person writes it: `90s`, `30min`, `1h`, `2d`, or seconds without a unit.
pub fn parse_time(s: &str) -> Option<f64> {
    let s = s.trim();
    let at = s.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(s.len());
    let f = match s[at..].trim() {
        "" | "s" => 1.0,
        "m" | "min" => 60.0,
        "h" => 3600.0,
        "d" => 86_400.0,
        _ => return None,
    };
    let x = s[..at].trim().parse::<f64>().ok()? * f;
    (x.is_finite() && x > 0.0).then_some(x)
}

/// A time for a sentence.
pub fn say_time(s: f64) -> String {
    if s < 90.0 {
        format!("{} s", (s.max(0.0) * 10.0).round() / 10.0)
    } else if s < 5400.0 {
        format!("{} min", (s / 60.0).round())
    } else {
        format!("{} h", (s / 360.0).round() / 10.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_budget_is_read_exactly_or_not_at_all() {
        let ok = |t: &str| read_budget(t.as_bytes());
        assert_eq!(
            ok(r#"{"schema":1,"run_s":60}"#),
            Some(Budget {
                run_s: Some(60.0),
                day_s: None
            })
        );
        for bad in [
            r#"{"schema":1,"run_s":60"#,
            r#"{"schema":1}"#,
            r#"{"run_s":60}"#,
            r#"{"schema":1,"run_s":60,"more":1}"#,
            r#"{"schema":1,"run_s":-1}"#,
            r#"{"schema":1,"run_s":1e999}"#,
            r#"{"schema":1,"run_s":"60"}"#,
            "[]",
        ] {
            assert_eq!(ok(bad), None, "{bad}");
        }
    }

    #[test]
    fn times_are_read_and_said() {
        assert_eq!(parse_time("90s"), Some(90.0));
        assert_eq!(parse_time("1.5 h"), Some(5400.0));
        assert_eq!(parse_time("30min"), Some(1800.0));
        assert_eq!(parse_time("2"), Some(2.0));
        for bad in ["", "h", "0", "-1h", "1 week", "nan", "inf"] {
            assert_eq!(parse_time(bad), None, "{bad}");
        }
        assert_eq!(say_time(12.34), "12.3 s");
        assert_eq!(say_time(1800.0), "30 min");
        assert_eq!(say_time(21_600.0), "6 h");
    }
}
