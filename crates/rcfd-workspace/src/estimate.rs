//! What a run will cost, before it starts (F-1458, ADR 1596 D3): cells, steps, time and disk. The time comes from an
//! earlier run of the same case on this machine, or from a short trial of the solver itself: `rcfd run` for a few seconds
//! of stepping in a scratch folder that is removed again. A run without either has no time, and a budget asks for it.

use crate::journal::Origin;
use crate::person::{age_s, computed, say_time};
use crate::runs::RunService;
use rcfd_api::cancel;
use rcfd_api::case::Case;
use rcfd_api::solid_case::cost::{Cost, Time};
use rcfd_api::solid_case::SolidCase;
use rcfd_project::records::hash_bytes;
use rcfd_project::RunRecord;
use rcfd_runner::client::Client;
use rcfd_runner::records::{LaunchSettings, RunSettings, RunState, RunStatus};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

/// Stepping time of a trial, s.
pub const TRIAL_S: f64 = 5.0;
/// A trial is ended after this, whatever it does, s.
pub const TRIAL_END_S: f64 = 60.0;
/// The range goes from the estimate over this to the estimate times this.
pub const FACTOR: f64 = 2.0;
/// Fewest steps a trial needs.
const FEWEST: usize = 3;
/// The folder of the trials.
const TRIAL: &str = ".rcfd/trial";

/// How the time was found.
#[derive(Debug, Clone, PartialEq)]
pub enum From {
    /// The run of this id.
    Run(String),
    /// A trial of so many steps.
    Trial(usize),
    /// The factorisations of a solid case (F-1632, ADR 1713 D3).
    Factorisations,
    /// No time, and why.
    None(String),
}

/// What a run is expected to cost.
#[derive(Debug, Clone, PartialEq)]
pub struct Estimate {
    /// Cells of the mesh.
    pub cells: Option<u64>,
    /// Steps, at most.
    pub steps: Option<u64>,
    /// Time from the start of the solver to its end, s.
    pub seconds: Option<f64>,
    /// How the time was found.
    pub from: From,
    /// The field store, bytes (its own estimate).
    pub disk: Option<u64>,
    /// Memory and factorisations of a solid case (ADR 1713 D5).
    pub solid: Option<Value>,
}

impl Estimate {
    fn none(why: impl Into<String>, disk: Option<u64>) -> Estimate {
        Estimate {
            cells: None,
            steps: None,
            seconds: None,
            from: From::None(why.into()),
            disk,
            solid: None,
        }
    }

    /// The upper end of the range, s: what the budget is compared with.
    pub fn upper(&self) -> Option<f64> {
        self.seconds.map(|s| s * FACTOR)
    }

    /// As the replies and the request hold it.
    pub fn to_json(&self) -> Value {
        let from = match &self.from {
            From::Run(id) => json!({"kind": "earlier_run", "run": id}),
            From::Trial(n) => json!({"kind": "trial", "steps": n}),
            From::Factorisations => json!({"kind": "factorisations"}),
            From::None(why) => json!({"kind": "none", "why": why}),
        };
        let mut v = json!({"cells": self.cells, "steps_at_most": self.steps, "seconds": self.seconds,
            "seconds_range": self.seconds.map(|s| [s / FACTOR, s * FACTOR]), "from": from, "disk_bytes": self.disk});
        for (k, x) in self.solid.iter().filter_map(Value::as_object).flatten() {
            v[k] = x.clone();
        }
        v
    }

    /// `2100000 cells, at most 4000 steps, about 3 h to 12 h (from a trial of 17 steps), 12 GB`.
    pub fn say(&self) -> String {
        let mut v = Vec::new();
        if let Some(n) = self.cells {
            v.push(format!("{n} cells"));
        }
        if let Some(n) = self.steps {
            v.push(format!("at most {n} steps"));
        }
        v.push(match (&self.from, self.seconds) {
            (From::Run(id), Some(s)) => format!("{} (from the earlier run {id})", range(s)),
            (From::Trial(n), Some(s)) => format!("{} (from a trial of {n} steps)", range(s)),
            (From::Factorisations, Some(s)) => format!("{} (from its factorisations)", range(s)),
            (From::None(why), _) => format!("time not known ({why})"),
            _ => "time not known".into(),
        });
        if let Some(m) = self.solid.as_ref().and_then(|s| s["memory_bytes"].as_f64()) {
            v.push(format!("{:.1} GB of memory", m / 1e9));
        }
        if let Some(b) = self.disk {
            v.push(if b < 1_000_000_000 {
                format!("{} MB", b.div_ceil(1_000_000))
            } else {
                format!("{} GB", (b as f64 / 1e8).round() / 10.0)
            });
        }
        v.join(", ")
    }
}

fn range(s: f64) -> String {
    format!("about {} to {}", say_time(s / FACTOR), say_time(s * FACTOR))
}

/// The time a run took or takes.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Spent {
    /// From the start of its solver to its end, or to now, s.
    pub seconds: f64,
    /// It has ended.
    pub ended: bool,
}

/// What run `id` has used, also from the trash; `None` when its record is gone.
pub(crate) fn spent(root: &Path, id: &str) -> Option<Spent> {
    use rcfd_project::trash;
    if !rcfd_project::runid::is_run_id(id) {
        return None;
    }
    let rel = format!("runs/{id}");
    spent_in(&root.join(&rel)).or_else(|| {
        let items = trash::list(root).ok()?.items;
        let item = items.iter().find(|i| i.path == rel && i.parts.is_empty())?;
        spent_in(&root.join(trash::DIR).join(&item.token).join(trash::DATA).join(id))
    })
}

fn spent_in(dir: &Path) -> Option<Spent> {
    let st: RunStatus = rcfd_project::atomic::read_json(&dir.join("status.json")).ok()?;
    let launch = rcfd_runner::store::latest_launch(dir).ok().flatten();
    let started = launch.and_then(|l| age_s(l["started"].as_str()?));
    let ended = st.state.is_terminal();
    let since_end = if ended { age_s(&st.updated).unwrap_or(0.0) } else { 0.0 };
    Some(Spent {
        seconds: started.map_or(0.0, |s| (s - since_end).max(0.0)),
        ended,
    })
}

/// A run that is about to be started.
pub(crate) struct Planned<'a> {
    /// Project-relative name for the texts.
    pub rel: String,
    /// The case's bytes.
    pub bytes: &'a [u8],
    /// The folder its relative paths start from.
    pub dir: PathBuf,
    /// Data files that will be written with it, by project-relative path.
    pub companions: &'a [(String, Vec<u8>)],
    /// Entries, threads and the rest.
    pub settings: &'a RunSettings,
    /// `continue_from`, `max_steps`.
    pub launch: &'a LaunchSettings,
    /// A remote site.
    pub site: Option<&'a str>,
    /// The field store's estimate.
    pub disk: Option<u64>,
}

impl Planned<'_> {
    fn is_json(&self) -> bool {
        self.bytes.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{')
    }

    /// The case with its entries applied.
    fn case(&self, root: &Path) -> Option<Case> {
        let text = std::str::from_utf8(self.bytes).ok()?;
        let mut c = crate::plan::parse_case(text, &self.dir, Some(root)).ok()?;
        for e in &self.settings.set {
            rcfd_api::chain::apply_set(&mut c, e).ok()?;
        }
        Some(c)
    }

    /// The cost of a solid case; `None` for another case and for one that does not build.
    fn solid_cost(&self) -> Option<Cost> {
        if !rcfd_runner::mesh::solid_case(self.bytes, Path::new(&self.rel)) {
            return None;
        }
        let text = std::str::from_utf8(self.bytes).ok()?;
        Cost::of(&SolidCase::parse_toml_in(text, &self.dir).ok()?.build().ok()?)
    }

    /// The case's mesh file and its hash, found as the run's record finds them; `None` for a mesh the case generates.
    fn mesh(&self) -> Option<Option<String>> {
        let m = rcfd_runner::mesh::case_mesh(self.bytes, Path::new(&self.rel), &self.dir, &self.settings.set)?;
        Some(rcfd_runner::mesh::mesh_hash(&m))
    }

    /// The files that leave the machine with the case when it runs on a site, by name, each with its hash (none when it
    /// cannot be read): what `rcfd check --inputs` lists, and the data of the run it continues from.
    pub(crate) fn sent(&self, root: &Path) -> Vec<(String, Option<String>)> {
        if self.site.is_none() {
            return Vec::new();
        }
        let hash = |p: &Path| rcfd_project::filehash::hash_path(p).ok().map(|h| h.hash);
        let mut v: Vec<(String, Option<String>)> = match self.case(root) {
            Some(c) => rcfd_api::inputs::case_inputs(&c)
                .into_iter()
                .map(|i| (i.file, hash(&i.path)))
                .collect(),
            None => vec![("the files it names".into(), None)],
        };
        if let Some(from) = &self.launch.continue_from {
            v.push((format!("the data of run {from}"), None));
        }
        v
    }

    /// The hash of everything the person's answer depends on (ADR 1596 D5); `sent`: [`Planned::sent`].
    pub(crate) fn binds(&self, version: Option<&str>, sent: &[(String, Option<String>)]) -> String {
        let companions: Vec<Value> = self.companions.iter().map(|(r, b)| json!([r, hash_bytes(b)])).collect();
        let mut v = json!({"kind": "run", "case": self.rel, "bytes": hash_bytes(self.bytes), "with": companions,
            "mesh": self.mesh(), "settings": self.settings, "launch": self.launch,
            "site": self.site, "version": version});
        if self.site.is_some() {
            v["sent"] = json!(sent);
        }
        hash_bytes(v.to_string().as_bytes())
    }
}

/// The estimate of `p` for the run service `runs`: from an earlier run, else from a trial. On the way of a start
/// (`starts`) the free memory is not asked (ADR 1713, amendment 8).
pub(crate) fn estimate(
    runs: &RunService,
    origin: &Origin,
    p: &Planned<'_>,
    version: Option<&str>,
    starts: bool,
) -> Estimate {
    let root = runs.project();
    if p.site.is_some() {
        return Estimate::none("it runs on another machine", p.disk);
    }
    let cost = p.solid_cost();
    let solid = cost.as_ref().map(|c| match starts {
        true => c.to_json_before_start(),
        false => c.to_json(c.free_memory()),
    });
    if let Some(e) = earlier(root, p, version) {
        return Estimate { solid, ..e };
    }
    if let Some(c) = cost {
        let (seconds, from) = match c.time() {
            Time::Known(s) => (Some(s), From::Factorisations),
            Time::Unknown(one, why) => {
                let one = one.map(|s| format!("; one factorisation takes {}", range(s)));
                (None, From::None(why + &one.unwrap_or_default()))
            }
        };
        return Estimate {
            cells: None,
            steps: None,
            seconds,
            from,
            disk: p.disk,
            solid,
        };
    }
    let Some(case) = p.case(root) else {
        return Estimate::none("it is not a flow case", p.disk);
    };
    let stages = case.get("chain.sequence").ok();
    if stages
        .and_then(|v| v.as_array().map(|a| !a.is_empty()))
        .unwrap_or(false)
    {
        return Estimate::none("it runs in stages", p.disk);
    }
    let t0 = Instant::now();
    let out = trial(root, &runs.solver(), p, &case);
    computed(root, origin, "trial", t0.elapsed().as_secs_f64());
    match out {
        Ok(e) => e,
        Err(why) => Estimate::none(why, p.disk),
    }
}

/// The estimate from the newest finished run of the same case, entries, mesh, threads, launch settings and version.
fn earlier(root: &Path, p: &Planned<'_>, version: Option<&str>) -> Option<Estimate> {
    let version = version?;
    let bytes = hash_bytes(p.bytes);
    let mesh = match p.mesh() {
        None => None,
        // a mesh that cannot be hashed is not known to be the same
        Some(h) => Some(h?),
    };
    let c = Client::new(root, "rcfd-runner");
    let mut ids: Vec<String> = c.list().ok()?.into_iter().map(|(id, _)| id).collect();
    ids.sort_unstable();
    ids.into_iter().rev().find_map(|id| {
        let dir = root.join("runs").join(&id);
        let rec: RunRecord = rcfd_project::atomic::read_json(&dir.join("run.json")).ok()?;
        let s = RunSettings::of(&rec).ok()?;
        let same = rec.case_snapshot_hash == bytes
            && rec.solver_version == version
            && rec.site.is_none()
            && s.set == p.settings.set
            && s.threads == p.settings.threads
            && LaunchSettings::of(&rec).ok()? == *p.launch
            && rec.mesh_hash == mesh;
        if !same {
            return None;
        }
        let st = c.status(&id).ok().filter(|s| s.state == RunState::Finished)?;
        let seconds = spent(root, &id)?.seconds;
        let cells =
            first_event(&dir.join(rcfd_runner::store::extra::SOLVER_STREAM), "start").and_then(|e| e["cells"].as_u64());
        (seconds > 0.0).then_some(Estimate {
            cells,
            steps: Some(st.step),
            seconds: Some(seconds),
            from: From::Run(id),
            disk: p.disk,
            solid: None,
        })
    })
}

fn events(path: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

fn first_event(path: &Path, kind: &str) -> Option<Value> {
    events(path).into_iter().find(|e| e["event"] == kind)
}

/// The scratch folder and the solver of a trial; both are gone when this is dropped, also when a cancel ends the wait.
struct Scratch {
    dir: PathBuf,
    child: Option<Child>,
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Some(c) = &mut self.child {
            let _ = c.kill();
            let _ = c.wait();
        }
        for _ in 0..50 {
            match std::fs::remove_dir_all(&self.dir) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => std::thread::sleep(Duration::from_millis(20)),
                _ => break,
            }
        }
    }
}

/// Make the one scratch folder of the project's trials, waiting for another trial to end. The folder is the lock; one
/// that is older than two trials can last is left over.
fn scratch(root: &Path) -> Result<Scratch, String> {
    let dir = root.join(TRIAL);
    let t0 = Instant::now();
    loop {
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok(Scratch { dir, child: None }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                std::fs::create_dir_all(root.join(".rcfd")).map_err(|e| format!("no trial: {e}"))?;
            }
            Err(_) => {
                let age = std::fs::metadata(&dir).and_then(|m| m.modified()).ok();
                let old = age.and_then(|t| t.elapsed().ok()).map_or(0.0, |d| d.as_secs_f64());
                if old > 2.0 * TRIAL_END_S {
                    let _ = std::fs::remove_dir_all(&dir);
                }
            }
        }
        if t0.elapsed().as_secs_f64() > 2.0 * TRIAL_END_S {
            return Err("another trial did not end".into());
        }
        cancel::point();
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// A trial of `p`: [`TRIAL_S`] of stepping, then the time of the whole run from its steps.
fn trial(root: &Path, solver: &Path, p: &Planned<'_>, case: &Case) -> Result<Estimate, String> {
    let mut s = scratch(root)?;
    let io = |e: std::io::Error| format!("no trial: {e}");
    let file = s.dir.join(if p.is_json() { "case.json" } else { "case.toml" });
    std::fs::write(&file, p.bytes).map_err(io)?;
    // a case that brings its data files is tried beside them
    let mut dir = p.dir.clone();
    if !p.companions.is_empty() {
        for (rel, bytes) in p.companions {
            let name = Path::new(rel)
                .file_name()
                .ok_or("no trial: a data file without a name")?;
            std::fs::write(s.dir.join(name), bytes).map_err(io)?;
        }
        dir.clone_from(&s.dir);
    }
    let stream = s.dir.join("status.jsonl");
    let (mut cmd, _) = rcfd_runner::sys::console(solver, 0);
    cmd.arg("run").arg(&file).arg("--case-dir").arg(&dir);
    for e in &p.settings.set {
        cmd.arg("--set").arg(e);
    }
    cmd.arg("--out")
        .arg(s.dir.join("output"))
        .arg("--store-dir")
        .arg(s.dir.join("fields"))
        .arg("--status-file")
        .arg(&stream)
        .args(["--status-every", "1", "--quiet", "--status-monitors", "--max-elapsed"])
        .arg(TRIAL_S.to_string())
        .arg("--threads")
        .arg(p.settings.threads.max(1).to_string());
    if let Some(n) = p.launch.max_steps {
        cmd.arg("--max-steps").arg(n.to_string());
    }
    cmd.current_dir(&s.dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let t0 = Instant::now();
    s.child = Some(cmd.spawn().map_err(io)?);
    let ended = loop {
        let child = s.child.as_mut().expect("set above");
        if child.try_wait().map_err(io)?.is_some() {
            s.child = None;
            break Some(t0.elapsed().as_secs_f64());
        }
        if t0.elapsed().as_secs_f64() > TRIAL_END_S {
            let _ = child.kill();
            let _ = child.wait();
            s.child = None;
            break None;
        }
        cancel::point();
        std::thread::sleep(Duration::from_millis(10));
    };
    let ev = events(&stream);
    from_trial(&ev, ended, case, p).ok_or_else(|| "a trial of a minute gave too few steps".to_string())
}

/// Steps by the iteration cap: the runs that end by it and not by an end time.
fn by_steps(case: &Case) -> bool {
    let text = |k: &str| {
        case.get(k)
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default()
    };
    let end = case.get("solver.end_time").ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
    let a = text("solver.algorithm");
    matches!(a.as_str(), "simple" | "simplec" | "coupled")
        || (a == "compressible" && text("compressible.mode") == "steady")
        || end <= 0.0
}

/// The estimate from the events of a trial that took `ended` s (`None`: it was ended from outside).
fn from_trial(ev: &[Value], ended: Option<f64>, case: &Case, p: &Planned<'_>) -> Option<Estimate> {
    let cells = ev
        .iter()
        .find(|e| e["event"] == "start")
        .and_then(|e| e["cells"].as_u64());
    let steps: Vec<(f64, f64)> = ev
        .iter()
        .filter(|e| e["event"] == "iteration")
        .filter_map(|e| Some((e["wall_s"].as_f64()?, e["time"].as_f64().unwrap_or(0.0))))
        .collect();
    let finish = ev.iter().rev().find(|e| e["event"] == "finish");
    let done = finish.is_some_and(|f| f["state"] != "time_limit");
    let k = steps.len();
    let whole = |n: u64, seconds: f64| Estimate {
        cells,
        steps: Some(n),
        seconds: Some(seconds),
        from: From::Trial(k),
        disk: p.disk,
        solid: None,
    };
    if let (true, Some(t)) = (done, ended) {
        // the trial was the whole run
        return Some(whole(k as u64, t));
    }
    if k < FEWEST {
        return None;
    }
    let (first, last) = (steps[0], steps[k - 1]);
    let each = (last.0 - first.0) / (k - 1) as f64;
    // everything that is not stepping: the start of the program, the mesh and the results at the end
    let around = ended.map_or(0.0, |t| {
        (t - finish.and_then(|f| f["wall_s"].as_f64()).unwrap_or(last.0)).max(0.0)
    });
    let cap = |n: u64| p.launch.max_steps.map_or(n, |m| n.min(m));
    let n = if by_steps(case) {
        case.get("solver.max_iterations").ok()?.as_u64()?
    } else {
        // the steps still to go at the size of the later half of the trial, where a growing step has grown
        let end = case.get("solver.end_time").ok()?.as_f64()?;
        let half = steps[(k - 1) / 2];
        let dt = (last.1 - half.1) / (k - 1 - (k - 1) / 2) as f64;
        if !(dt > 0.0 && dt.is_finite()) {
            return None;
        }
        k as u64 + ((end - last.1).max(0.0) / dt).ceil() as u64
    };
    let n = cap(n.max(1));
    Some(whole(n, around + first.0 + n.saturating_sub(1) as f64 * each))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn planned<'a>(settings: &'a RunSettings, launch: &'a LaunchSettings) -> Planned<'a> {
        Planned {
            rel: "cases/a.toml".into(),
            bytes: b"",
            dir: PathBuf::new(),
            companions: &[],
            settings,
            launch,
            site: None,
            disk: None,
        }
    }

    /// The first step and the time around the stepping count once, the mean of the other steps for each other step.
    #[test]
    fn a_trial_is_carried_on_by_its_later_steps() {
        let (s, l) = (RunSettings::default(), LaunchSettings::default());
        let p = planned(&s, &l);
        let mut c = Case::new();
        c.set("solver.algorithm", json!("simplec")).unwrap();
        c.set("solver.max_iterations", json!(101)).unwrap();
        let mut ev = vec![json!({"event": "start", "cells": 7})];
        for i in 0..5 {
            ev.push(json!({"event": "iteration", "wall_s": 3.0 + 0.5 * i as f64, "time": 0.0}));
        }
        ev.push(json!({"event": "finish", "state": "time_limit", "wall_s": 5.0}));
        let e = from_trial(&ev, Some(7.0), &c, &p).unwrap();
        assert_eq!((e.cells, e.steps, e.from.clone()), (Some(7), Some(101), From::Trial(5)));
        // 2 s around, 3 s to the end of the first step, 100 steps of 0.5 s
        assert!((e.seconds.unwrap() - 55.0).abs() < 1e-12, "{e:?}");
        assert!(
            e.say().contains("from a trial of 5 steps") && e.say().contains("about 27.5 s to 2 min"),
            "{}",
            e.say()
        );
        assert_eq!(from_trial(&ev[..3], None, &c, &p), None, "two steps are too few");
        // a trial that finished is the run
        ev.pop();
        ev.push(json!({"event": "finish", "state": "converged", "wall_s": 5.0}));
        let e = from_trial(&ev, Some(7.0), &c, &p).unwrap();
        assert_eq!((e.steps, e.seconds), (Some(5), Some(7.0)));
    }

    /// A run with an end time: the steps still to go at the later step size.
    #[test]
    fn the_steps_of_a_run_with_an_end_time() {
        let (s, l) = (RunSettings::default(), LaunchSettings::default());
        let p = planned(&s, &l);
        let mut c = Case::new();
        c.set("solver.algorithm", json!("piso")).unwrap();
        c.set("solver.end_time", json!(10.0)).unwrap();
        let times = [0.1, 0.2, 0.3, 0.8, 1.3];
        let ev: Vec<Value> = times
            .iter()
            .enumerate()
            .map(|(i, t)| json!({"event": "iteration", "wall_s": i as f64, "time": t}))
            .collect();
        // 5 steps to 1.3, then 8.7 at 0.5 a step
        assert_eq!(from_trial(&ev, None, &c, &p).unwrap().steps, Some(5 + 18));
    }

    /// W7 and W9 of ADR 1596: the answer is bound to the entries and to the mesh file's bytes.
    #[test]
    fn a_release_is_bound_to_the_entries_and_the_mesh() {
        let dir = std::env::temp_dir().join(format!("rcfd-f1458-binds-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("m.msh"), "one").unwrap();
        let (mut s, l) = (RunSettings::default(), LaunchSettings::default());
        let bytes = b"[mesh]\nsource = \"file\"\nfile = \"m.msh\"\n";
        let hash = |s: &RunSettings| {
            let mut p = planned(s, &l);
            p.bytes = bytes;
            p.dir.clone_from(&dir);
            p.binds(Some("rcfd 1"), &[])
        };
        let first = hash(&s);
        assert_eq!(hash(&s), first);
        std::fs::write(dir.join("m.msh"), "two").unwrap();
        let second = hash(&s);
        assert_ne!(second, first, "the mesh file");
        s.set.push("solver.max_iterations=9".into());
        assert_ne!(hash(&s), second, "the entries");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
