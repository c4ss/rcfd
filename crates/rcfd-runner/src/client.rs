//! Client library: submit runs, control them and start the project's runner when none is alive.
//!
//! Every call works on the project folder; only [`Client::ensure_runner`] starts a process. Control calls
//! write request files the solver and the runner watch, so they also work while no runner is alive.

use crate::records::{LaunchSettings, RunSettings, RunState, RunStatus};
use crate::runner::{dot_dir, sibling_exe, EXIT_ALREADY_RUNNING};
use crate::started_by::{self, StartedBy};
use crate::store::{extra, FsStore, RunStore, RunTags};
use crate::sys;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// Where a runner that [`Client::ensure_runner`] starts writes its standard output and error (ADR 0146). Its standard
/// input is the null device in every mode.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum RunnerOutput {
    /// Appended to `<project>/.rcfd/runner.log` (created when missing), where the runner also writes its own log lines.
    #[default]
    ProjectLog,
    /// Appended to this file (created when missing; its folder must exist). A relative path is taken from the caller's
    /// working folder. The runner's own log lines stay in `.rcfd/runner.log`.
    File(PathBuf),
    /// The caller's own standard output and error. A caller that reads them to the end waits until the runner exits.
    Caller,
    /// Discarded: the null device.
    Null,
}

/// The standard output and error a runner is started with, and for a file its path and its length before the start (the
/// early-exit report reads what the runner appended).
struct StartOutput {
    stdout: sys::Stream,
    stderr: sys::Stream,
    file: Option<(PathBuf, u64)>,
}

/// The scheduling settings a rerun changes (ADR 0734 P3); each `None` keeps the original run's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RerunOptions {
    /// `--priority`.
    pub priority: Option<i32>,
    /// `--threads`.
    pub threads: Option<usize>,
    /// `--mem-mb`.
    pub mem_mb: Option<u64>,
}

/// A client of one project's run service.
#[derive(Debug, Clone)]
pub struct Client {
    store: FsStore,
    runner_exe: PathBuf,
    output: RunnerOutput,
    /// The surface a runner this client starts records as `started_by` (unless this process's
    /// [`crate::started_by::ENV`] says otherwise).
    started_by: Option<StartedBy>,
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// What a start finds of the lock's holder (ADR 0229 D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Holder {
    /// A runner holds the lock and was not asked to shut down: it scans again.
    Alive,
    /// Nobody holds the lock: a runner is started.
    Gone,
    /// The runner was asked to shut down and still held the lock when the wait ended.
    Stuck,
}

/// Look at the lock (`held`) and the shutdown request (`asked`) every 20 ms until the holder is settled, at most
/// `limit`: a runner that holds the lock while a shutdown request is pending will not scan again, so a start waits
/// for it to let go instead of taking it as alive (ADR 0229 D2).
pub(crate) fn wait_out_shutdown(held: impl Fn() -> bool, asked: impl Fn() -> bool, limit: Duration) -> Holder {
    let t0 = Instant::now();
    loop {
        if !held() {
            return Holder::Gone;
        }
        if !asked() {
            return Holder::Alive;
        }
        if t0.elapsed() >= limit {
            return Holder::Stuck;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The `pid` of `<dot>/runner.json` when it is the record of the live runner there; `None` while there is none, or only
/// one that a killed runner left behind ([`sys::holds_project`]).
fn record_pid(dot: &Path) -> Option<u32> {
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(dot.join("runner.json")).ok()?).ok()?;
    v["pid"]
        .as_u64()
        .and_then(|p| u32::try_from(p).ok())
        .filter(|&p| sys::holds_project(dot, p))
}

/// The error of a start that found the lock held and no record of its holder in time.
fn no_record(dot: &Path, log: &Path) -> String {
    format!(
        "a runner holds the project's lock, but {} was not written in 10 s (see {})",
        dot.join("runner.json").display(),
        log.display()
    )
}

impl Client {
    /// A client of `project` that starts runners from `runner_exe`.
    pub fn new(project: impl Into<PathBuf>, runner_exe: impl Into<PathBuf>) -> Self {
        Client {
            store: FsStore::new(project),
            runner_exe: runner_exe.into(),
            output: RunnerOutput::default(),
            started_by: None,
        }
    }

    /// The same client, whose runner starts record `by` as `started_by` in `.rcfd/runner.json` (Q-RL-2, ADR 0801). This
    /// process's [`crate::started_by::ENV`], when valid, wins: the Studio sets it on the processes it starts.
    pub fn with_started_by(mut self, by: Option<StartedBy>) -> Self {
        self.started_by = by;
        self
    }

    /// Who a runner started by this client is recorded as having been started by.
    pub fn started_by(&self) -> Option<StartedBy> {
        StartedBy::from_env().or(self.started_by)
    }

    /// The same client, with the output of the runners it starts going to `output` (default:
    /// [`RunnerOutput::ProjectLog`]).
    pub fn with_output(mut self, output: RunnerOutput) -> Self {
        self.output = output;
        self
    }

    /// Where the runners this client starts write their output.
    pub fn output(&self) -> &RunnerOutput {
        &self.output
    }

    /// Like [`Client::new`] with the runner executable from `RCFD_RUNNER_BIN`, else next to the current
    /// executable.
    pub fn with_default_runner(project: impl Into<PathBuf>) -> Self {
        let exe = std::env::var_os("RCFD_RUNNER_BIN")
            .map(PathBuf::from)
            .unwrap_or_else(|| sibling_exe("rcfd-runner"));
        Client::new(project, exe)
    }

    /// The project folder.
    pub fn project(&self) -> &Path {
        self.store.project()
    }

    /// Does a live runner hold the project's lock?
    pub fn runner_running(&self) -> bool {
        sys::lock_held(&dot_dir(self.project()).join("runner.lock"))
    }

    /// Start the project's runner, detached, unless one is alive; waits up to 10 s for it to hold the lock and to have
    /// written `.rcfd/runner.json` (F-1239, ADR 1244), so a caller can read the record of a runner this call started
    /// as soon as it returns. A runner found alive that has not written its record yet is waited for in the same way.
    pub fn ensure_runner(&self) -> Result<(), String> {
        self.ensure_runner_pid().map(|_| ())
    }

    /// [`Client::ensure_runner`], returning the pid of the process this call started (`None`: a runner was alive).
    /// That process is `rcfd-runner serve` itself, started directly (ADR 0143: no PowerShell or shell in between), with
    /// its output where [`Client::output`] says (ADR 0146). It may have lost a start race and exited (exit 3) while the
    /// other runner holds the lock. A runner that exits otherwise before the lock is seen held is reported at once, with
    /// its exit code and the end of its output. The started process is reaped when it exits (`sys::keep_started`).
    // Windows: the runner inherits its three standard handles only, no other handle of the caller (F-997, ADR 0865).
    ///
    /// A runner that holds the lock while a shutdown request is pending is waited for (at most 10 s), and another is
    /// started once it has let go: it would not scan a run queued just now (ADR 0229 D2). Likewise when a runner found
    /// between its lock and its record dies there, and when the runner calculates with another build of the solver and
    /// nothing runs or waits (the hand-over of ADR 1761, [`crate::service`]).
    pub fn ensure_runner_pid(&self) -> Result<Option<u32>, String> {
        // ADR 1761: an idle service of another build lets go here, and this client's is started below
        self.retire_other(false)?;
        let dot = dot_dir(self.project());
        let request = dot.join("shutdown");
        match wait_out_shutdown(|| self.runner_running(), || request.exists(), Duration::from_secs(10)) {
            Holder::Alive => {
                if self.await_record(&dot)? {
                    return Ok(None);
                }
            }
            Holder::Gone => {}
            Holder::Stuck => {
                return Err(format!(
                    "the runner was asked to shut down ({}) and still holds the project's lock after 10 s; no other \
                     runner was started (see {})",
                    request.display(),
                    dot.join("runner.log").display()
                ))
            }
        }
        std::fs::create_dir_all(&dot).map_err(err)?;
        let project = std::env::current_dir().map_err(err)?.join(self.project());
        let args = ["serve".into(), "--project".into(), project.display().to_string()];
        let StartOutput {
            stdout,
            stderr,
            file: log,
        } = self.start_output(&dot)?;
        // Q-RL-2 (ADR 0801): who starts it, for runner.json; removed when unknown, so nothing stale is inherited
        let by = [(started_by::ENV, self.started_by().map(|b| b.env_value()))];
        let mut child = sys::spawn_detached_env(&self.runner_exe, &args, stdout, stderr, &by)
            .map_err(|e| format!("cannot start {}: {e}", self.runner_exe.display()))?;
        let pid = child.id();
        // The child stays here while the lock is awaited: `runner_running` reaps the kept children, which would take its
        // exit status away.
        let t0 = Instant::now();
        let mut exited: Option<ExitStatus> = None;
        let held = loop {
            // F-1239 (ADR 1244): the runner writes runner.json after it takes the lock (`runner::serve`); held means
            // both, the record being this runner's, or another's when this one lost the start race (exit 3). A record
            // a killed runner left behind names another pid and is waited out.
            if self.runner_running() && record_pid(&dot).is_some_and(|p| p == pid || exited.is_some()) {
                break true;
            }
            if exited.is_none() {
                if let Ok(Some(status)) = child.try_wait() {
                    exited = Some(status);
                }
            }
            // exit 3: another runner holds the lock; it is awaited like this one. Any other exit ends the wait as soon as
            // the lock is free, also when the runner had held it and died before its record
            if exited.is_some_and(|s| s.code() != Some(EXIT_ALREADY_RUNNING)) && !self.runner_running() {
                break false;
            }
            if t0.elapsed() >= Duration::from_secs(10) {
                break false;
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        if exited.is_none() {
            sys::keep_started(child);
        }
        if held {
            self.note_build();
            return Ok(Some(pid));
        }
        let see = log.as_ref().map_or_else(|| dot.join("runner.log"), |(p, _)| p.clone());
        if self.runner_running() {
            return Err(no_record(&dot, &see));
        }
        Err(match exited {
            Some(status) if status.code() == Some(EXIT_ALREADY_RUNNING) => format!(
                "the runner (pid {pid}) exited with exit code {EXIT_ALREADY_RUNNING} (another runner held the project's \
                 lock), and no runner holds the lock now (see {})",
                see.display()
            ),
            Some(status) => self.early_exit(pid, status, log.as_ref()),
            None => format!("the runner did not take the lock in time (see {})", see.display()),
        })
    }

    /// Wait, at most 10 s, for the record of the runner that holds the lock (F-1239): `true` when it is there, or when the
    /// holder is not one that will write it ([`sys::record_expected`]); `false` when the lock is free, the runner died.
    fn await_record(&self, dot: &Path) -> Result<bool, String> {
        let t0 = Instant::now();
        let mut unexpected = 0;
        loop {
            if record_pid(dot).is_some() {
                return Ok(true);
            }
            if !self.runner_running() {
                return Ok(false);
            }
            // two looks: a runner that dies lets go of its files one after the other
            unexpected = if sys::record_expected(dot) { 0 } else { unexpected + 1 };
            if unexpected == 2 {
                return Ok(true);
            }
            if t0.elapsed() >= Duration::from_secs(10) {
                return Err(no_record(dot, &dot.join("runner.log")));
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// The started runner's stdout and stderr for [`Client::output`]; a file is opened (append, create) before the start.
    fn start_output(&self, dot: &Path) -> Result<StartOutput, String> {
        let streams = |stdout, stderr| StartOutput {
            stdout,
            stderr,
            file: None,
        };
        let path = match &self.output {
            RunnerOutput::Caller => return Ok(streams(sys::Stream::Caller, sys::Stream::Caller)),
            RunnerOutput::Null => return Ok(streams(sys::Stream::Null, sys::Stream::Null)),
            RunnerOutput::ProjectLog => dot.join("runner.log"),
            RunnerOutput::File(p) => p.clone(),
        };
        let open = || -> std::io::Result<(std::fs::File, std::fs::File, u64)> {
            let f = std::fs::OpenOptions::new().create(true).append(true).open(&path)?;
            let len = f.metadata()?.len();
            let g = f.try_clone()?;
            Ok((f, g, len))
        };
        let (f, g, len) = open().map_err(|e| format!("the runner's output file {}: {e}", path.display()))?;
        Ok(StartOutput {
            stdout: sys::Stream::File(f),
            stderr: sys::Stream::File(g),
            file: Some((path, len)),
        })
    }

    /// The report of a runner that exited (not with exit 3) before it was ready (ADR 0146 decision 2).
    fn early_exit(&self, pid: u32, status: ExitStatus, log: Option<&(PathBuf, u64)>) -> String {
        let how = status
            .code()
            .map_or_else(|| status.to_string(), |c| format!("exit code {c}"));
        let output = match (log, &self.output) {
            (Some((path, from)), _) => match tail_since(path, *from) {
                Some(t) => format!("its output ({}): {t}", path.display()),
                None => format!("it wrote nothing to {}", path.display()),
            },
            (None, RunnerOutput::Caller) => "its output went to this program's standard output and error".into(),
            (None, _) => "its output was discarded".into(),
        };
        format!(
            "the runner (pid {pid}) exited with {how} before it was ready (lock held, runner.json written); {output}"
        )
    }

    /// This client, whose new runs of solid cases end themselves before they hold more than `mb`
    /// ([`FsStore::with_max_mem_mb`]).
    pub fn with_max_mem_mb(mut self, mb: Option<u64>) -> Self {
        self.store = self.store.with_max_mem_mb(mb);
        self
    }

    /// The checks of a run's launch settings (ADR 0200 S2): `continue_from` the id of a run folder of this project,
    /// `max_steps` at least 1.
    fn check_launch(&self, launch: &LaunchSettings) -> Result<(), String> {
        if let Some(src) = &launch.continue_from {
            check_id(src).map_err(|e| format!("continue_from: {e}"))?;
            if !self.store.run_dir(src).join("run.json").is_file() {
                return Err(format!("continue_from: no run {src} in this project"));
            }
        }
        if launch.max_steps == Some(0) {
            return Err("max_steps: must be at least 1".into());
        }
        Ok(())
    }

    /// Queue a run of `case` without starting a runner; returns the run id.
    pub fn submit(&self, case: &Path, settings: &RunSettings) -> Result<String, String> {
        self.submit_tagged(case, settings, &RunTags::default())
    }

    /// [`Client::submit`] with the run's design-study `tags` in `run.json` (ADR 0189 S6).
    pub fn submit_tagged(&self, case: &Path, settings: &RunSettings, tags: &RunTags) -> Result<String, String> {
        self.submit_with(case, settings, &LaunchSettings::default(), tags)
    }

    /// The `solver_version` a run submitted now records, that of the solver that will calculate it (ADR 1761 D3): of the
    /// live service when it is of another build, else the output of `rcfd --version` of the tools' solver, trimmed
    /// (`None` when it does not run or the service did not record it; the record then says `unknown`).
    pub fn solver_version(&self) -> Option<String> {
        if let Some(theirs) = self.other_version() {
            return theirs;
        }
        version_cmd(&self.tools_solver())
            .0
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    }

    /// The solver beside the runner that the runs of this client use.
    pub fn solver(&self) -> PathBuf {
        sibling_of(&self.runner_exe, "rcfd")
    }

    /// The runner program this client starts.
    pub(crate) fn runner_program(&self) -> &Path {
        &self.runner_exe
    }

    /// The ids of the project's runs.
    pub(crate) fn run_ids(&self) -> Result<Vec<String>, String> {
        self.store.list_runs().map_err(err)
    }

    /// Before a run is queued: an idle service of another build hands over first, so that it does not take the run
    /// (ADR 1761 D5). A project without a live service stays without one.
    fn hand_over(&self) -> Result<(), String> {
        if self.retire_other(false)? {
            self.ensure_runner()?;
        }
        Ok(())
    }

    /// [`Client::submit_tagged`] with the run's launch settings (ADR 0200 S2): `continue_from` must be the id of a run
    /// folder of this project and `max_steps` at least 1, else nothing is written. Without launch settings the run is the
    /// one `submit_tagged` makes.
    pub fn submit_with(
        &self,
        case: &Path,
        settings: &RunSettings,
        launch: &LaunchSettings,
        tags: &RunTags,
    ) -> Result<String, String> {
        self.check_launch(launch)?;
        self.hand_over()?;
        let version = self.solver_version();
        self.store
            .create_run_with(case, settings, launch, version, tags)
            .map_err(|e| format!("{}: {e}", case.display()))
    }

    /// Whether site `site` may take a run now (ADR 0739): configured and checked, open to assistants when `assistant`
    /// (an MCP client asks; Q6 (a)), confirmed once by the user, and its `hello` admitted (protocol major, engine; Q10
    /// (a)). This starts the site's agent for the `hello` and ends it. Returns the site's `solver_version`.
    pub fn admit_site(&self, site: &str, assistant: bool) -> Result<String, String> {
        let (file, entry) = crate::site::sites::site(site)?;
        if assistant && !entry.assistant {
            return Err(format!(
                "site {site} is not open to assistants: the user can set assistant = true in [site.{site}] of {}",
                file.display()
            ));
        }
        if entry.confirmed.is_none() {
            return Err(format!(
                "site {site} is not confirmed: run `rcfd site check {site} --confirm` once (it shows the host key \
                 and the engine version)"
            ));
        }
        let mut link = crate::site::link::AgentLink::open(site, &entry).map_err(|e| e.to_string())?;
        let facts = crate::site::Site::hello(&mut link).map_err(|e| e.to_string())?;
        drop(link);
        let local = crate::site::remote::local_engine(&sibling_of(&self.runner_exe, "rcfd"));
        crate::site::remote::admit(site, &file, &entry, &facts, &local)?;
        Ok(facts.engine["version"].as_str().unwrap_or("unknown").to_string())
    }

    /// [`Client::submit_with`] for a run on the remote site `site` (ADR 0739): the site is admitted first
    /// ([`Client::admit_site`]; nothing is written when it is not), then the run is queued here with `site` in `run.json`
    /// and the site's engine as `solver_version`. The local runner sends it.
    pub fn submit_on_site(
        &self,
        case: &Path,
        settings: &RunSettings,
        launch: &LaunchSettings,
        tags: &RunTags,
        site: &str,
        assistant: bool,
    ) -> Result<String, String> {
        self.check_launch(launch)?;
        let version = self.admit_site(site, assistant)?;
        self.store
            .create_run_at(case, settings, launch, Some(version), tags, Some(site.to_string()))
            .map_err(|e| format!("{}: {e}", case.display()))
    }

    /// [`Client::rerun`] on the remote site `site` (ADR 0739 P6: `rcfd-runner rerun <id> --site <name>`).
    pub fn rerun_on_site(&self, id: &str, over: &RerunOptions, site: &str, assistant: bool) -> Result<String, String> {
        check_id(id)?;
        if !self.store.run_dir(id).join("run.json").is_file() {
            return Err(format!("no run {id} in this project"));
        }
        let rec = self.store.read_record(id).map_err(|e| format!("run {id}: {e}"))?;
        let mut settings = RunSettings::of(&rec).map_err(|e| format!("run {id}: {e}"))?;
        let launch = LaunchSettings::of(&rec).map_err(|e| format!("run {id}: {e}"))?;
        if let Some(p) = over.priority {
            settings.priority = p;
        }
        if let Some(t) = over.threads {
            settings.threads = t;
        }
        if let Some(m) = over.mem_mb {
            settings.mem_mb = Some(m);
        }
        self.check_launch(&launch)?;
        let version = self.admit_site(site, assistant)?;
        self.store
            .create_rerun_at(&rec, &settings, &launch, Some(version), Some(site.to_string()))
            .map_err(|e| format!("rerun of {id}: {e}"))
    }

    /// A new queued run of run `id`'s case as it was then (ADR 0734 P3, Q6 (a)): from `runs/<id>/case.snapshot` with
    /// the record's `settings` (its `set`, `continue_from`, `max_steps`, priority, threads and memory) and `case_dir`; the
    /// options given override the record's scheduling settings. The new `run.json` has `rerun_of: <id>`. The launch
    /// settings are checked as [`Client::submit_with`] checks them; nothing is written when refused.
    pub fn rerun(&self, id: &str, over: &RerunOptions) -> Result<String, String> {
        check_id(id)?;
        if !self.store.run_dir(id).join("run.json").is_file() {
            return Err(format!("no run {id} in this project"));
        }
        let rec = self.store.read_record(id).map_err(|e| format!("run {id}: {e}"))?;
        let mut settings = RunSettings::of(&rec).map_err(|e| format!("run {id}: {e}"))?;
        let launch = LaunchSettings::of(&rec).map_err(|e| format!("run {id}: {e}"))?;
        if let Some(p) = over.priority {
            settings.priority = p;
        }
        if let Some(t) = over.threads {
            settings.threads = t;
        }
        if let Some(m) = over.mem_mb {
            settings.mem_mb = Some(m);
        }
        self.check_launch(&launch)?;
        self.hand_over()?;
        let version = self.solver_version();
        self.store
            .create_rerun(&rec, &settings, &launch, version)
            .map_err(|e| format!("rerun of {id}: {e}"))
    }

    /// The latest launch record of run `id` (`runs/<id>/launch*.json`, ADR 0734 P1); `None` before its launch.
    pub fn launch(&self, id: &str) -> Result<Option<serde_json::Value>, String> {
        check_id(id)?;
        crate::store::latest_launch(&self.store.run_dir(id)).map_err(|e| format!("run {id}: {e}"))
    }

    /// Queue a run and make sure a runner is alive.
    pub fn start(&self, case: &Path, settings: &RunSettings) -> Result<String, String> {
        let id = self.submit(case, settings)?;
        self.ensure_runner()?;
        Ok(id)
    }

    /// Every run with its status.
    pub fn list(&self) -> Result<Vec<(String, RunStatus)>, String> {
        let ids = self.store.list_runs().map_err(err)?;
        ids.into_iter().map(|id| self.status(&id).map(|s| (id, s))).collect()
    }

    /// Status of run `id`.
    pub fn status(&self, id: &str) -> Result<RunStatus, String> {
        check_id(id)?;
        self.store.read_status(id).map_err(|e| format!("run {id}: {e}"))
    }

    fn request(&self, id: &str, name: &str, on: bool) -> Result<(), String> {
        let st = self.status(id)?;
        if st.state.is_terminal() {
            return Err(format!("run {id} is already {}", state_name(st.state)));
        }
        let p = self.store.run_dir(id).join(name);
        if on {
            // ADR 1868 D6: a second cancel is told from the first by what the file holds
            let again = name == extra::CANCEL && p.exists();
            std::fs::write(&p, if again { &b"again\n"[..] } else { b"" }).map_err(err)
        } else {
            match std::fs::remove_file(&p) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(err(e)),
                _ => Ok(()),
            }
        }
    }

    /// Hold run `id`: a queued run is not launched, a running one stops between two steps (in memory).
    pub fn pause(&self, id: &str) -> Result<(), String> {
        self.request(id, extra::PAUSE, true)
    }

    /// Release a held run.
    pub fn resume(&self, id: &str) -> Result<(), String> {
        self.request(id, extra::PAUSE, false)
    }

    /// Cancel run `id` (a running solver stops cleanly and writes its results).
    pub fn cancel(&self, id: &str) -> Result<(), String> {
        self.request(id, extra::CANCEL, true)
    }

    /// Wait until run `id` is finished, failed or cancelled.
    pub fn wait(&self, id: &str, timeout: Duration) -> Result<RunStatus, String> {
        let t0 = Instant::now();
        loop {
            let st = self.status(id)?;
            if st.state.is_terminal() {
                return Ok(st);
            }
            if t0.elapsed() > timeout {
                return Err(format!("run {id} is still {} after {timeout:?}", state_name(st.state)));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Ask the runner to exit cleanly (solvers keep running and are adopted by the next runner) and wait
    /// until it has released the lock.
    pub fn shutdown(&self, timeout: Duration) -> Result<(), String> {
        if !self.runner_running() {
            return Ok(());
        }
        std::fs::write(dot_dir(self.project()).join("shutdown"), b"").map_err(err)?;
        let t0 = Instant::now();
        while self.runner_running() {
            if t0.elapsed() > timeout {
                return Err(format!("the runner still holds the lock after {timeout:?}"));
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Ok(())
    }
}

/// `solver --version` (a console program: no window, ADR 0128 finding 17) and its creation flags.
pub(crate) fn version_cmd(solver: &Path) -> (Command, u32) {
    let (mut c, flags) = sys::console(solver, 0);
    c.arg("--version").stdin(Stdio::null()).stderr(Stdio::null());
    (c, flags)
}

/// The lines appended to `path` after its first `from` bytes: at most the last 8 lines and 2000 bytes, trimmed, blank
/// lines left out, joined with ` | `. `None` when nothing but blanks was appended.
fn tail_since(path: &Path, from: u64) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(from.min(len).max(len.saturating_sub(2000))))
        .ok()?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let tail = &lines[lines.len().saturating_sub(8)..];
    (!tail.is_empty()).then(|| tail.join(" | "))
}

fn sibling_of(exe: &Path, name: &str) -> PathBuf {
    exe.with_file_name(format!("{name}{}", std::env::consts::EXE_SUFFIX))
}

/// Run ids come from users and become path components: only the run-id form (`rcfd_project::runid::is_run_id`).
fn check_id(id: &str) -> Result<(), String> {
    if rcfd_project::runid::is_run_id(id) {
        Ok(())
    } else {
        Err(format!("'{id}' is not a run id"))
    }
}

/// The `status.json` spelling of `state`.
pub fn state_name(state: RunState) -> String {
    serde_json::to_value(state)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// ADR 0229 S1: the wait of a start as a function of the lock and the shutdown request.
    #[test]
    fn s1_a_start_waits_out_a_runner_that_was_asked_to_shut_down() {
        let looks = Cell::new(0u32);
        let look = || {
            looks.set(looks.get() + 1);
            looks.get()
        };
        let ten = Duration::from_secs(10);
        // held, no request: alive at the first look
        let a = wait_out_shutdown(|| look() >= 1, || false, ten);
        let a_looks = looks.replace(0);
        // held with a request for 3 looks, then free
        let b = wait_out_shutdown(|| look() <= 3, || true, ten);
        let b_looks = looks.replace(0);
        // held, the request gone after 2 looks
        let c = wait_out_shutdown(|| true, || look() <= 2, ten);
        let c_looks = looks.replace(0);
        // held with a request throughout
        let t0 = Instant::now();
        let d = wait_out_shutdown(|| true, || true, Duration::from_millis(100));
        let d_took = t0.elapsed();
        eprintln!(
            "S1: {a:?} after {a_looks} look(s); {b:?} after {b_looks}; {c:?} after {c_looks}; {d:?} after {d_took:?}"
        );
        assert_eq!((a, a_looks), (Holder::Alive, 1));
        assert_eq!((b, b_looks), (Holder::Gone, 4));
        assert_eq!((c, c_looks), (Holder::Alive, 3));
        assert_eq!(d, Holder::Stuck);
        assert!(d_took >= Duration::from_millis(100), "{d_took:?}");
    }

    /// ADR 0229 S2: with the lock held and a shutdown request pending, `ensure_runner` waits for the lock and then goes
    /// on to start a runner (here a program that does not exist, so the start's error says so). Control: without the
    /// request, the held lock answers `Ok` at once.
    #[cfg(windows)]
    #[test]
    fn s2_ensure_runner_starts_one_after_the_exiting_runner_let_go() {
        let dir = std::env::temp_dir().join(format!("rcfd_client_s2_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let dot = dot_dir(&dir);
        std::fs::create_dir_all(&dot).unwrap();
        let missing = dir.join("no-such-runner.exe");
        let client = Client::new(&dir, &missing).with_output(RunnerOutput::Null);
        let lock = sys::acquire_lock(&dot.join("runner.lock"))
            .unwrap()
            .expect("the lock is free");
        // control: held, no request
        let t0 = Instant::now();
        let control = client.ensure_runner_pid();
        let control_took = t0.elapsed();
        // the check: held, a request pending, the lock freed after 300 ms
        std::fs::write(dot.join("shutdown"), b"").unwrap();
        let freer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            drop(lock);
        });
        let t0 = Instant::now();
        let got = client.ensure_runner_pid();
        let took = t0.elapsed();
        freer.join().unwrap();
        eprintln!("S2: control {control:?} in {control_took:?}; with the request pending {got:?} in {took:?}");
        assert_eq!(control, Ok(None));
        assert!(control_took < Duration::from_millis(200), "{control_took:?}");
        let e = got.expect_err("a runner that does not exist was started");
        assert!(e.contains("cannot start") && e.contains("no-such-runner"), "{e}");
        assert!(took >= Duration::from_millis(300), "{took:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
