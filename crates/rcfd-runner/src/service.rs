//! Which solver a project's run service calculates with, and the hand-over between two builds (ADR 1761, F-1677).
//!
//! A service starts the file at its `rcfd_bin` (`.rcfd/runner.json`) at every launch, so that file, as it is now, is its
//! solver. The solver of the tools is the one a service started by them would use: `RCFD_BIN`, else the `rcfd` beside
//! their runner. Two solvers are the same build when their paths or the hashes of their bytes are equal. The file a
//! record names is hashed and never started: a project folder must not choose a program (ADR 0128 finding 1).
//!
//! An idle service of another build is shut down and replaced. `.rcfd/service-order.json` holds the builds that served the
//! project, in the order of their first service, and gives every pair of builds one direction, so that two versions used
//! side by side do not replace each other in turn.

use crate::build;
use crate::client::Client;
use crate::records;
use crate::runner::{dot_dir, Config};
use crate::sys;
use rcfd_project::filehash::hash_path;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

/// The builds that served the project, in `.rcfd`.
const ORDER_FILE: &str = "service-order.json";
/// What the live service says of its solver, `{pid, version, git_rev}` (a file of its own: the keys of `runner.json` are
/// held by tests).
pub(crate) const SOLVER_FILE: &str = "service-solver.json";
/// The longest a hand-over waits for the old service to let go.
const LET_GO: Duration = Duration::from_secs(10);

/// A live service whose solver is another build than that of the tools.
struct Other {
    /// Its `rcfd_bin`.
    bin: String,
    /// The hash of that file; `None` when it is gone.
    hash: Option<String>,
    /// Its [`SOLVER_FILE`]; null for a service of before ADR 1761.
    said: Value,
}

impl Other {
    /// Its build as [`may_take`] weighs it: `None` when its solver is gone or it is a service of before ADR 1761.
    fn weighed(&self) -> Option<&str> {
        self.hash.as_deref().filter(|_| !self.said.is_null())
    }
}

/// `fnv64:` of the bytes of the file at `p`, links followed; `None` when it cannot be read.
fn hash(p: &Path) -> Option<String> {
    hash_path(&p.canonicalize().ok()?).ok().map(|h| h.hash)
}

/// Is the solver at `theirs` (a service's) the same build as the one at `ours`? `None` when that cannot be told: `ours`
/// is not there, or `theirs` is relative to a folder that is not known. A solver that is gone is another build.
fn same_build(theirs: &Path, ours: &Path) -> Option<bool> {
    if theirs == ours {
        return Some(true);
    }
    let own = std::fs::metadata(ours).ok().filter(|m| m.is_file())?;
    if !theirs.is_absolute() {
        return None;
    }
    match std::fs::metadata(theirs) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(false),
        Err(_) => None,
        Ok(m) if m.len() != own.len() => Some(false),
        Ok(_) => Some(hash(theirs)? == hash(ours)?),
    }
}

/// May the build `own` take over from the build `serving` by itself (ADR 1761 D6)? A build that is not in `order` is newer
/// than any that is; a listed one goes before those listed ahead of it. `serving` is `None` when its solver is gone or it is
/// a service of before ADR 1761, whose tools take over from nobody.
fn may_take(order: &[String], own: &str, serving: Option<&str>) -> bool {
    let at = |b: &str| order.iter().position(|x| x == b);
    match serving.map(at) {
        None => true,
        Some(theirs) => match (at(own), theirs) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some(o), Some(t)) => o > t,
        },
    }
}

/// `order` after `own` took over from `serving`: both are in it, `own` behind `serving`; `last` puts `own` at the end.
fn after(mut order: Vec<String>, own: &str, serving: Option<&str>, last: bool) -> Vec<String> {
    if let Some(s) = serving.filter(|s| !order.iter().any(|x| x == s)) {
        order.push(s.into());
    }
    if last {
        order.retain(|x| x != own);
    }
    if !order.iter().any(|x| x == own) {
        order.push(own.into());
    }
    order
}

/// Write [`SOLVER_FILE`] with the `facts` of this service's solver. Without it the solver's version is unknown to others.
pub(crate) fn note_solver(dot: &Path, mut facts: Value) {
    facts["pid"] = std::process::id().into();
    let _ = records::atomic_write(&dot.join(SOLVER_FILE), facts.to_string().as_bytes());
}

/// [`SOLVER_FILE`] of the service with this `runner.json`; null without one.
fn said(dot: &Path, record: &Value) -> Value {
    std::fs::read(dot.join(SOLVER_FILE))
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .filter(|v| v["pid"] == record["pid"])
        .unwrap_or_default()
}

fn write_order(dot: &Path, builds: &[String]) -> std::io::Result<()> {
    records::atomic_write(&dot.join(ORDER_FILE), json!({"builds": builds}).to_string().as_bytes())
}

fn read_order(dot: &Path) -> Vec<String> {
    std::fs::read(dot.join(ORDER_FILE))
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .and_then(|v| serde_json::from_value(v["builds"].clone()).ok())
        .unwrap_or_default()
}

/// A solver, the size and time of its file, and its [`build::describe`].
type Kept = (PathBuf, Option<(u64, Option<SystemTime>)>, Value);

/// [`build::describe`] of the tools' own solver, kept for the life of the process per file state.
fn described(solver: &Path) -> Value {
    static KEPT: Mutex<Option<Kept>> = Mutex::new(None);
    let state = std::fs::metadata(solver).ok().map(|m| (m.len(), m.modified().ok()));
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((p, s, v)) = kept.as_ref() {
        if p == solver && *s == state {
            return v.clone();
        }
    }
    let v = build::describe(solver);
    *kept = Some((solver.to_path_buf(), state, v.clone()));
    v
}

/// The build in words: its path, and its commit when known.
fn named(path: &str, git_rev: &Value) -> String {
    match git_rev.as_str() {
        Some(r) => format!("{path} (commit {r})"),
        None => path.to_string(),
    }
}

impl Client {
    /// The solver a service started by this client would use, as `Config::solver` of that service finds it.
    pub(crate) fn tools_solver(&self) -> PathBuf {
        std::env::var_os("RCFD_BIN")
            .map(PathBuf::from)
            .unwrap_or_else(|| self.solver())
    }

    /// The record of the live service, `None` without one.
    fn service_record(&self) -> Option<Value> {
        if !self.runner_running() {
            return None;
        }
        let dot = dot_dir(self.project());
        let v: Value = serde_json::from_slice(&std::fs::read(dot.join("runner.json")).ok()?).ok()?;
        let pid = v["pid"].as_u64().and_then(|p| u32::try_from(p).ok())?;
        sys::holds_project(&dot, pid).then_some(v)
    }

    fn other_of(&self, record: &Value) -> Option<Other> {
        let bin = record["rcfd_bin"].as_str()?;
        (same_build(Path::new(bin), &self.tools_solver()) == Some(false)).then(|| Other {
            bin: bin.into(),
            hash: hash(Path::new(bin)),
            said: said(&dot_dir(self.project()), record),
        })
    }

    /// The version text of the live service's solver when that is another build than the tools': `Some(None)` when its
    /// record does not give it. `None`: the tools' own version holds.
    pub(crate) fn other_version(&self) -> Option<Option<String>> {
        let o = self.other_of(&self.service_record()?)?;
        Some(o.said["version"].as_str().map(String::from))
    }

    /// The number of runs that are queued, running or paused. A run whose status does not read is not counted.
    fn runs_not_over(&self) -> Result<usize, String> {
        let ids = self.run_ids()?;
        let open = |id: &String| self.status(id).is_ok_and(|s| !s.state.is_terminal());
        Ok(ids.iter().filter(|id| open(id)).count())
    }

    /// Why a service of this client could not start, looked at before the old one is let go.
    fn cannot_serve(&self) -> Option<String> {
        if !self.runner_program().is_file() {
            return Some(format!("there is no {}", self.runner_program().display()));
        }
        Config::load(self.project()).err()
    }

    /// Shut the live service down when it is of another build, idle, and this build may take its place (`by_word`: the
    /// user asked for it, so the order does not hold it back). `true`: the lock is free, and a service is to be started.
    pub(crate) fn retire_other(&self, by_word: bool) -> Result<bool, String> {
        let Some(o) = self.service_record().and_then(|r| self.other_of(&r)) else {
            return Ok(false);
        };
        let Some(own) = hash(&self.tools_solver()) else {
            return Ok(false);
        };
        let dot = dot_dir(self.project());
        let order = read_order(&dot);
        if !by_word && !may_take(&order, &own, o.weighed()) {
            return Ok(false);
        }
        let open = self.runs_not_over()?;
        let cannot = self.cannot_serve();
        if by_word {
            if open > 0 {
                return Err(format!(
                    "the service stays: {open} run(s) are queued, running or paused"
                ));
            }
            if let Some(why) = cannot {
                return Err(format!("the service stays, since this version cannot take over: {why}"));
            }
        } else if open > 0 || cannot.is_some() {
            return Ok(false);
        }
        // before the shutdown, so that a client of the other build finds its place in it
        let builds = after(order, &own, o.hash.as_deref(), by_word);
        write_order(&dot, &builds).map_err(|e| format!("{}: {e}", dot.join(ORDER_FILE).display()))?;
        self.shutdown(LET_GO)?;
        Ok(true)
    }

    /// After this client started a service: its build is in the order, behind those that served before. Without the file the
    /// next hand-over has no direction yet, so a failed write is not an error of the start.
    pub(crate) fn note_build(&self) {
        let dot = dot_dir(self.project());
        let order = read_order(&dot);
        if let Some(own) = hash(&self.tools_solver()).filter(|h| !order.contains(h)) {
            let _ = write_order(&dot, &after(order, &own, None, false));
        }
    }

    /// `rcfd-runner ensure --take-over`: the service of the project is one of this build afterwards. An error when a run
    /// is not over; without a service, or with one of this build, [`Client::ensure_runner`].
    pub fn take_over(&self) -> Result<(), String> {
        self.retire_other(true)?;
        self.ensure_runner()
    }

    /// The run service and its solver (ADR 1761 D4): `{running, solver, tools, same_build, warning}`. `solver` and `tools`
    /// are `{path, version, build: {exe_hash, git_rev}}` as in a launch record; without a service `solver` is that of the
    /// next one. `same_build` is null when nothing can be said. `warning` is one sentence, or null.
    pub fn service(&self) -> Value {
        let tools = described(&self.tools_solver());
        let answer = |running: bool, solver: Value, same: Option<bool>, warning: Option<String>| json!({"running": running, "solver": solver, "tools": tools, "same_build": same, "warning": warning});
        let Some(record) = self.service_record() else {
            return answer(self.runner_running(), tools.clone(), None, None);
        };
        let Some(o) = self.other_of(&record) else {
            let bin = record["rcfd_bin"].as_str().unwrap_or_default();
            let same = same_build(Path::new(bin), &self.tools_solver());
            let mut solver = tools.clone();
            if same.is_none() {
                solver = json!({"version": null, "build": {"exe_hash": null, "git_rev": null}});
            }
            solver["path"] = record["rcfd_bin"].clone();
            return answer(true, solver, same, None);
        };
        let warning = self.warning(&o, &tools);
        let solver = json!({"path": o.bin, "version": o.said["version"],
                            "build": {"exe_hash": o.hash, "git_rev": o.said["git_rev"]}});
        answer(true, solver, Some(false), Some(warning))
    }

    /// [`Client::service`] when the live service is of another build, else `None`, without starting the tools' solver.
    pub fn other_service(&self) -> Option<Value> {
        self.other_of(&self.service_record()?)?;
        Some(self.service()).filter(|s| s["same_build"] == false)
    }

    /// The one sentence of [`Client::service`] about another build, with the way out.
    fn warning(&self, o: &Other, tools: &Value) -> String {
        let ours = named(tools["path"].as_str().unwrap_or_default(), &tools["build"]["git_rev"]);
        let gone = if o.hash.is_none() {
            ", which is no longer there"
        } else {
            ""
        };
        let what = format!(
            "the run service of this project calculates with another rcfd than these tools: {}{gone}, not {ours}",
            named(&o.bin, &o.said["git_rev"])
        );
        let own = tools["build"]["exe_hash"].as_str().unwrap_or_default();
        if let Some(why) = self.cannot_serve() {
            return format!("{what}; this version cannot take over until this is repaired: {why}");
        }
        let open = self.runs_not_over().unwrap_or(0);
        if !may_take(&read_order(&dot_dir(self.project())), own, o.weighed()) {
            return format!(
                "{what}; that version came to this project after this one, so it stays until `rcfd-runner ensure --take-over` \
                 of this version is run while no run is queued, running or paused (now {open})"
            );
        }
        match open {
            0 => {
                format!("{what}; no run is open, so the next start or `rcfd-runner ensure` hands over to this version")
            }
            n => format!(
                "{what}; {n} run(s) are queued, running or paused there, so it stays, and the first start or \
                 `rcfd-runner ensure` after they have ended hands over to this version"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR 1761 A9 (F-1677): the direction between two builds, every case.
    #[test]
    fn a9_each_pair_of_builds_has_one_direction() {
        let order: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
        for (own, serving, want) in [
            ("x", Some("y"), true), // both new: the one that asks
            ("x", Some("c"), true),
            ("a", Some("x"), false),
            ("b", Some("a"), true),
            ("a", Some("b"), false),
            ("c", Some("a"), true),
            ("a", None, true), // the solver of the service is gone, or the service is of before ADR 1761
        ] {
            assert_eq!(may_take(&order, own, serving), want, "{own} from {serving:?}");
        }
        // whatever took over, the other way is closed afterwards
        for (own, serving) in [("x", "y"), ("x", "a"), ("b", "a"), ("c", "a")] {
            let next = after(order.clone(), own, Some(serving), false);
            assert!(may_take(&next, own, Some(serving)), "{own} {serving} {next:?}");
            assert!(!may_take(&next, serving, Some(own)), "{own} {serving} {next:?}");
        }
        // the user's word turns the direction round
        let next = after(order.clone(), "a", Some("c"), true);
        assert_eq!(next, ["b", "c", "a"]);
        assert!(!may_take(&next, "c", Some("a")));
        // a new build whose predecessor is gone
        assert_eq!(after(vec![], "x", None, false), ["x"]);
    }

    /// ADR 1761 D1 (F-1677): what counts as the same build.
    #[test]
    fn the_same_build_is_the_same_path_or_the_same_bytes() {
        let dir = std::env::temp_dir().join(format!("rcfd_service_same_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = |name: &str, text: &str| {
            let p = dir.join(name);
            std::fs::write(&p, text).unwrap();
            p
        };
        let (a, copy, b) = (file("a", "one"), file("copy", "one"), file("b", "two"));
        let gone = dir.join("gone");
        let got = [
            same_build(&a, &a),
            same_build(&copy, &a),
            same_build(&b, &a),
            same_build(&gone, &a),
            same_build(&a, &gone),
            same_build(Path::new("rcfd"), &a),
        ];
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(got, [Some(true), Some(true), Some(false), Some(false), None, None]);
    }
}
