//! The gate in front of everything that computes (F-1458, ADR 1596 D2, D4, D7): in a project with a budget a client's
//! call goes through when the budget holds it or the person has released it; else it is a request ([`crate::person`]).
//! In a project without a budget, and for the Studio and the command line, nothing here is asked.

use crate::estimate::{estimate, Estimate, Planned};
use crate::journal::{Actor, STUDIO};
use crate::person::{self, ask, consume, say_time, standing, used_by, waits, Budget, Request, Standing};
use crate::runs::RunService;
use crate::{err, project_error, RpcError, Workspace, CONFLICT};
use rcfd_project::atomic::{self, EditGuard};
use rcfd_project::records::hash_bytes;
use serde_json::{json, Value};
use std::path::Path;

/// What lets one run through. The lock is held until the run is submitted, so that two clients cannot both take the last
/// place of the day.
pub(crate) struct Admission {
    _held: EditGuard,
    release: Option<Request>,
    upper: Option<f64>,
    bytes: String,
    reply: Option<Value>,
}

/// `budget` of a reply: the budget with what the last 24 hours have used.
pub(crate) fn budget_json(root: &Path, b: Budget) -> Value {
    let mut v = b.to_json();
    v["used_s"] = json!(person::used_today(root));
    v
}

/// Put `estimate` and `budget` into the reply of a run that was let through.
pub(crate) fn add_cost(out: &mut Value, cost: Option<Value>) {
    if let Some(c) = cost {
        out["estimate"] = c["estimate"].clone();
        out["budget"] = c["budget"].clone();
    }
}

/// Why `upper` does not fit into the budget `b` with `used` s gone; `None` when it does.
fn above(b: Budget, upper: Option<f64>, used: f64) -> Option<String> {
    let run = b.run_s.map(|r| format!("the budget for one run is {}", say_time(r)));
    let day = b.day_s.map(|d| {
        format!(
            "the budget for one day is {}, of which {} are used",
            say_time(d),
            say_time(used)
        )
    });
    let Some(u) = upper else { return run.or(day) };
    if b.run_s.is_some_and(|r| u > r) {
        return run;
    }
    day.filter(|_| b.day_s.is_some_and(|d| used + u > d))
}

impl Workspace {
    /// The person's own programs, the Studio and the command line, are not asked; any other caller is, also one without
    /// a name.
    pub(crate) fn is_client(&self) -> bool {
        !matches!(self.actor(), Some(Actor { client, .. }) if client == STUDIO || client == "cli")
    }

    /// Whether this caller's runs are held against a budget.
    pub(crate) fn asks(&self) -> bool {
        self.is_client() && person::budget(self.root()).is_some()
    }

    /// Whether a run of this caller on `site` is held against a budget or leaves the machine (ADR 1596 E5).
    pub(crate) fn asks_run(&self, site: Option<&str>) -> bool {
        self.asks() || site.is_some() && self.is_client()
    }

    /// The estimate of `p` for this project.
    pub(crate) fn estimate_of(&self, p: &Planned<'_>) -> Estimate {
        let version = self.runs().solver_version();
        estimate(
            self.runs(),
            &self.origin("estimate", None),
            p,
            version.as_deref(),
            false,
        )
    }

    /// What a run of the case file `rel` with the entries `set` on `threads` threads would cost: `rcfd project estimate`.
    /// The entries are taken as they are, without the start plan of `start_run`.
    pub fn estimate_case(&self, rel: &str, set: Vec<String>, threads: usize) -> Result<Estimate, RpcError> {
        let path = self.project().resolve(rel).map_err(project_error)?;
        let bytes = atomic::read(&path).map_err(project_error)?;
        let disk = crate::plan::parse_case(
            &String::from_utf8_lossy(&bytes),
            path.parent().unwrap_or(self.root()),
            Some(self.root()),
        )
        .ok()
        .and_then(|c| crate::plan::Plan::with_set(c, &set).ok()?.estimated_bytes());
        let settings = rcfd_runner::records::RunSettings {
            threads,
            set,
            ..Default::default()
        };
        Ok(self.estimate_of(&Planned {
            rel: self.rel(&path),
            bytes: &bytes,
            dir: path.parent().unwrap_or(self.root()).into(),
            companions: &[],
            settings: &settings,
            launch: &Default::default(),
            site: None,
            disk,
        }))
    }

    /// Let the run `p` through or ask the person. Nothing is started and no case is written before this returns.
    pub(crate) fn admit(&self, p: &Planned<'_>, reason: Option<String>) -> Result<Admission, RpcError> {
        let root = self.root();
        let version = self.runs().solver_version();
        let sent = p.sent(root);
        let binds = p.binds(version.as_deref(), &sent);
        let admission = |held, release: Option<Request>, upper, estimate: Value| Admission {
            _held: held,
            release,
            upper,
            bytes: hash_bytes(p.bytes),
            reply: person::budget(root).map(|b| json!({"estimate": estimate, "budget": budget_json(root, b)})),
        };
        // an answer that stands, or a question that does, needs no new trial
        let answered = |held: EditGuard| -> Result<Result<Admission, EditGuard>, RpcError> {
            match standing(root, &binds) {
                Standing::Released(r) => {
                    let r = consume(root, r)?;
                    let upper = r.estimate["seconds_range"][1].as_f64();
                    let e = r.estimate.clone();
                    Ok(Ok(admission(held, Some(r), upper, e)))
                }
                Standing::Waits(r) => {
                    // a question that the budget answers by now, because the person raised it or the day went on
                    let upper = r.estimate["seconds_range"][1].as_f64();
                    let fits = p.site.is_none()
                        && r.state == "open"
                        && upper.is_some()
                        && person::budget(root).is_none_or(|b| above(b, upper, person::used_today(root)).is_none());
                    if !fits {
                        return Err(waits(root, &r));
                    }
                    let (r, e) = (consume(root, r.clone())?, r.estimate);
                    Ok(Ok(admission(held, Some(r), upper, e)))
                }
                Standing::New => Ok(Err(held)),
            }
        };
        if let Ok(a) = answered(person::lock(root)?)? {
            return Ok(a);
        }
        let e = estimate(
            self.runs(),
            &self.origin("start_run", None),
            p,
            version.as_deref(),
            true,
        );
        let held = match answered(person::lock(root)?)? {
            Ok(a) => return Ok(a),
            Err(held) => held,
        };
        let why = person::budget(root).and_then(|b| above(b, e.upper(), person::used_today(root)));
        let (kind, sentence) = match (p.site, why) {
            // it fits, or the person took the budget away meanwhile
            (None, None) => return Ok(admission(held, None, e.upper(), e.to_json())),
            (None, Some(why)) => ("run", format!("run {}: {}; {why}", p.rel, e.say())),
            (Some(s), why) => {
                let names: Vec<&str> = sent.iter().map(|(name, _)| name.as_str()).collect();
                let files = match names.is_empty() {
                    true => "the case leaves".to_string(),
                    false => format!("the case and {} leave", names.join(", ")),
                };
                let why = why.map(|w| format!("; {w}")).unwrap_or_default();
                let text = format!("run {} on the site {s}: {files} this machine; {}{why}", p.rel, e.say());
                ("send", text)
            }
        };
        let origin = self.origin("start_run", reason);
        Err(ask(root, &origin, kind, sentence, &binds, e.to_json()))
    }

    /// Submit one run with `f`: under the lock of its admission, and only if the case file at `case` still holds the bytes
    /// that were admitted. The run's id, and `estimate` and `budget` for the reply.
    pub(crate) fn submit_admitted(
        &self,
        admitted: Option<Admission>,
        case: Option<&Path>,
        reason: Option<String>,
        f: impl FnOnce(RunService) -> Result<String, RpcError>,
    ) -> Result<(String, Option<Value>), RpcError> {
        let runs = self.runs().by("start_run", reason.clone());
        let Some(a) = admitted else {
            return f(runs).map(|id| (id, None));
        };
        let _case = match case {
            Some(path) => {
                let rel = self.rel(path);
                let held = atomic::lock_edit(self.root(), &rel, "start_run").map_err(project_error)?;
                let now = hash_bytes(&atomic::read(path).map_err(project_error)?);
                if now != a.bytes {
                    return Err(err(
                        CONFLICT,
                        format!("{rel}: changed while its cost was found; nothing was started"),
                    ));
                }
                Some(held)
            }
            None => None,
        };
        let id = f(runs.estimated(a.upper))?;
        if let Some(r) = a.release {
            used_by(self.root(), r, Some(&id), &self.origin("start_run", reason));
        }
        Ok((id, a.reply))
    }

    /// A tool that computes and has no estimate (ADR 1596 D7): in a project with a budget it needs the person, for these
    /// arguments and the case, design and mesh files as they are. `Ok(true)`: a release was used.
    pub fn admit_tool(&self, tool: &str, args: &Value) -> Result<bool, RpcError> {
        if !self.asks() {
            return Ok(false);
        }
        let root = self.root();
        let mut files = Vec::new();
        for d in ["cases", "designs", "meshes"] {
            state_of(root, &root.join(d), &mut files);
        }
        for s in strings(args) {
            let p = root.join(s);
            if s.len() < 1000 && p.exists() {
                state_of(root, &p, &mut files);
            }
        }
        let binds = hash_bytes(
            json!({"kind": "compute", "tool": tool, "args": args, "files": files})
                .to_string()
                .as_bytes(),
        );
        let origin = self.origin(tool, crate::journal::reason_arg(args).unwrap_or(None));
        let what = args.to_string();
        let cut: String = what.chars().take(300).collect();
        let more = if cut.len() < what.len() { "..." } else { "" };
        let why = person::budget(root).and_then(|b| above(b, None, person::used_today(root)));
        let sentence = format!(
            "{tool} with {cut}{more}: its time is not known; {}",
            why.unwrap_or_else(|| "the project has a budget".into())
        );
        let r = person::pass(root, &origin, "compute", &binds, sentence, Value::Null)?;
        used_by(root, r, None, &origin);
        Ok(true)
    }

    /// Count `seconds` that the released `tool` computed in the server.
    pub fn count_tool(&self, tool: &str, seconds: f64) {
        person::computed(self.root(), &self.origin(tool, None), tool, seconds);
    }

    /// Refuse an argument that names a place in the project's `.rcfd` (ADR 1596 D8), for a tool that does not resolve its
    /// paths as the project tools do. The deepest part that exists is compared, so another spelling of the folder is it too.
    pub fn outside_dot(&self, args: &Value) -> Result<(), RpcError> {
        let Ok(dot) = self.root().join(".rcfd").canonicalize() else {
            return Ok(());
        };
        for s in strings(args) {
            if s.len() >= 1000 || s.contains('\n') {
                continue;
            }
            let full = self.root().join(s);
            let there = full.ancestors().find_map(|p| p.canonicalize().ok());
            if there.is_some_and(|p| p.starts_with(&dot)) {
                return Err(err(
                    crate::REFUSED,
                    format!("'{s}': .rcfd belongs to the project's own programs"),
                ));
            }
        }
        Ok(())
    }
}

/// Every string in `v`.
fn strings(v: &Value) -> Vec<&str> {
    match v {
        Value::String(s) => vec![s],
        Value::Array(a) => a.iter().flat_map(strings).collect(),
        Value::Object(o) => o.values().flat_map(strings).collect(),
        _ => Vec::new(),
    }
}

/// The files at and under `path`, each with its hash; a large one with its size and time instead.
fn state_of(root: &Path, path: &Path, out: &mut Vec<Value>) {
    let Ok(m) = std::fs::symlink_metadata(path) else { return };
    if m.is_dir() {
        let mut names: Vec<_> = std::fs::read_dir(path)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect();
        names.sort();
        for p in names {
            state_of(root, &p, out);
        }
        return;
    }
    let rel = rcfd_project::paths::rel_string(root, path).unwrap_or_else(|| path.display().to_string());
    out.push(if m.len() <= 4_000_000 {
        json!([rel, std::fs::read(path).map(|b| hash_bytes(&b)).unwrap_or_default()])
    } else {
        let t = m.modified().ok().map(rcfd_project::time::rfc3339_ns);
        json!([rel, m.len(), t])
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_fits_into_a_budget() {
        let b = |run_s, day_s| Budget { run_s, day_s };
        assert_eq!(above(b(Some(10.0), Some(100.0)), Some(10.0), 90.0), None);
        assert!(above(b(Some(10.0), Some(100.0)), Some(10.1), 0.0)
            .unwrap()
            .contains("one run"));
        assert!(above(b(Some(10.0), Some(100.0)), Some(10.0), 90.1)
            .unwrap()
            .contains("one day"));
        assert!(above(b(None, Some(100.0)), None, 0.0).is_some());
        assert!(above(b(Some(10.0), None), None, 0.0).is_some());
        assert_eq!(above(b(None, Some(100.0)), Some(100.0), 0.0), None);
        assert!(above(b(Some(0.0), Some(0.0)), Some(1e-9), 0.0).is_some());
    }
}
