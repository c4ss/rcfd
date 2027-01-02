//! Solver service: JSON-RPC 2.0 over newline-delimited streams (TCP or
//! stdio) with sessions, run control, monitors, field access, rendering and
//! an event log (F-085). Protocol version 1.1 (identifier `rcfd-service/1`); see `docs/service-protocol.md`. Version 1.1
//! added the co-simulation methods `cosim.*` ([`crate::cosim_service`], F-360).
//!
//! The same [`Service`] object can be driven in-process through
//! [`Service::call`], which is how the MCP server uses it.

use crate::case::{Case, Diagnostic};
use crate::point_rules::{self, PointRules};
use crate::requests::{self, Requests};
use crate::rules::RuleDiagnostic;
use crate::runctl;
use crate::schema::case_schema;
use crate::sim::Simulation;
use crate::workflow::{self, Task, TaskState, Workflow};
use rcfd_core::vec3::Vec3;
use rcfd_post::monitors::monitor_json_schema;
use rcfd_post::render::{overlay_vectors, render_scalar, RenderOptions};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Protocol identifier reported by `service.info`.
pub const PROTOCOL: &str = "rcfd-service/1";

/// Version of the service protocol reported by `service.info` (`protocol_version`). The identifier [`PROTOCOL`] names the
/// major version; 1.1 added the `cosim.*` methods and changed no earlier one (ADR 0345).
pub const PROTOCOL_VERSION: &str = "1.1";

/// JSON-RPC error codes used by the service.
pub mod code {
    /// Invalid JSON.
    pub const PARSE: i64 = -32700;
    /// Not a valid request object.
    pub const INVALID_REQUEST: i64 = -32600;
    /// Unknown method.
    pub const METHOD_NOT_FOUND: i64 = -32601;
    /// Bad or missing parameters.
    pub const INVALID_PARAMS: i64 = -32602;
    /// Unknown session id.
    pub const NO_SESSION: i64 = 1001;
    /// Operation not allowed in the current run state.
    pub const BAD_STATE: i64 = 1002;
    /// Settings failed validation; `data.diagnostics` lists the problems.
    pub const VALIDATION: i64 = 1003;
    /// A configured limit was exceeded or a path left the sandbox.
    pub const LIMIT: i64 = 1004;
    /// A hosted co-simulation participant returned an error; the message is the participant's.
    pub const PARTICIPANT: i64 = 1005;
    /// No hosted co-simulation participant of that name.
    pub const NO_PARTICIPANT: i64 = 1006;
    /// A `settings.set` or `settings.remove` with a base (`base_value` or `base_hash`) found the session's settings
    /// changed since that base was read (ADR 0736 P2); `data: {path, current_value, current_hash}`. Only a caller that
    /// sent a base gets it.
    pub const CONFLICT: i64 = 1007;
    /// A file changed since it was read; `data.current_hash` is its hash now (`case.save`, ADR 0737 P4). Apart from
    /// 1007, which is a session's setting changed since its base (`data.current_value`): this one is a file on disk.
    pub const FILE_CONFLICT: i64 = 1008;
    /// Refine x2 of a case whose mesh is a file (`mesh.refine`, `refine_case_mesh`; ADR 0737, change of 2026-11-17):
    /// the engine does not split a mesh file's cells. The other refusals of a refine stay 1004.
    pub const MESH_FILE: i64 = 1009;
    /// Anything else.
    pub const INTERNAL: i64 = -32000;
}

/// Error returned by service calls.
#[derive(Debug, Clone, PartialEq)]
pub struct RpcError {
    /// Numeric code (see [`code`]).
    pub code: i64,
    /// Message.
    pub message: String,
    /// Optional structured data.
    pub data: Option<Value>,
}

impl RpcError {
    pub(crate) fn new(code: i64, message: impl Into<String>) -> Self {
        RpcError {
            code,
            message: message.into(),
            data: None,
        }
    }

    pub(crate) fn params(message: impl Into<String>) -> Self {
        Self::new(code::INVALID_PARAMS, message)
    }

    pub(crate) fn validation(diags: Vec<Diagnostic>) -> Self {
        let text = diags.iter().map(|d| d.to_string()).collect::<Vec<_>>().join("; ");
        RpcError {
            code: code::VALIDATION,
            message: format!("validation failed: {text}"),
            data: Some(json!({"diagnostics": diags})),
        }
    }

    fn to_json(&self) -> Value {
        let mut e = json!({"code": self.code, "message": self.message});
        if let Some(d) = &self.data {
            e["data"] = d.clone();
        }
        e
    }
}

impl std::fmt::Display for RpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

pub(crate) type Rpc<T = Value> = std::result::Result<T, RpcError>;

/// The series names and the lower bound of `monitors.get` (ADR 0353): `names` ignored unless an array, non-string entries
/// skipped, `since` ignored unless a number.
fn monitors_selection(p: &Value) -> (Option<Vec<&str>>, Option<f64>) {
    let since = p.get("since").and_then(Value::as_f64);
    let names = p
        .get("names")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect());
    (names, since)
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// `root` as an absolute path, from the working folder of this moment (F-1306, ADR 1375 D1): a path that holds a relative root
/// already would be joined to it once more by [`Service::sandbox_path`]. An absolute one is kept as given.
fn absolute_root(root: PathBuf) -> PathBuf {
    if root.is_absolute() {
        return root;
    }
    let given = if root.as_os_str().is_empty() {
        Path::new(".")
    } else {
        &root
    };
    match std::path::absolute(given) {
        // Unix leaves `..` in the path; the system takes it out, links first
        Ok(p) if p.components().any(|c| matches!(c, Component::ParentDir)) => p.canonicalize().unwrap_or(p),
        Ok(p) => p.components().collect(),
        Err(_) => root,
    }
}

/// Limits and sandbox of a service instance.
#[derive(Debug, Clone)]
pub struct ServiceConfig {
    /// Directory all file paths must stay inside (`None` = unrestricted). [`Service::new`] makes a relative one absolute.
    pub root: Option<PathBuf>,
    /// Refuse to build simulations with more cells than this.
    pub max_cells: usize,
    /// The same limit for the runs a `design.*` call makes on a project's runner (F-1359, ADR 1439 D5); `None` = none.
    pub runner_max_cells: Option<usize>,
    /// Largest `max_steps` / `count` accepted in one run or step request.
    pub max_steps_per_call: usize,
    /// Event log capacity.
    pub event_capacity: usize,
    /// Wall-clock cap for one `run.start` (seconds); the run is stopped when exceeded.
    pub max_run_seconds: Option<f64>,
    /// Largest number of case runs one `design.*` call may start (operating-map points, study evaluations; ADR 0067).
    pub max_design_evaluations: usize,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        ServiceConfig {
            root: None,
            max_cells: 2_000_000,
            runner_max_cells: None,
            max_steps_per_call: 10_000_000,
            event_capacity: 20_000,
            max_run_seconds: None,
            max_design_evaluations: 1000,
        }
    }
}

/// Run state of a session.
#[derive(Debug, Clone, PartialEq)]
pub enum RunState {
    /// Case defined, no simulation built.
    Defined,
    /// Simulation built, ready to run.
    Ready,
    /// Worker thread is stepping.
    Running,
    /// Worker paused.
    Paused,
    /// Run completed (`converged` tells whether the targets were met).
    Finished {
        /// Residual targets met (steady) or end time reached (transient), and no turbulence quantity ran away.
        converged: bool,
        /// The record of the turbulence quantity that ran away (ADR 1534).
        runaway: Option<Value>,
    },
    /// Run stopped by the client.
    Stopped,
    /// Worker failed.
    Failed(String),
    /// The run diverged (F-1357, ADR 1436): `failed` in the protocol, with `diverged: true` beside the message.
    Diverged(String),
}

impl RunState {
    fn name(&self) -> &'static str {
        match self {
            RunState::Defined => "defined",
            RunState::Ready => "ready",
            RunState::Running => "running",
            RunState::Paused => "paused",
            RunState::Finished { .. } => "finished",
            RunState::Stopped => "stopped",
            RunState::Failed(_) | RunState::Diverged(_) => "failed",
        }
    }
}

struct Event {
    seq: u64,
    value: Value,
}

struct EventLog {
    cap: usize,
    inner: Mutex<(u64, VecDeque<Event>)>,
    cv: Condvar,
}

impl EventLog {
    fn emit(&self, session: &str, kind: &str, data: Value) {
        let mut g = lock(&self.inner);
        g.0 += 1;
        let seq = g.0;
        let value = json!({"seq": seq, "session": session, "kind": kind, "data": data});
        g.1.push_back(Event { seq, value });
        while g.1.len() > self.cap {
            g.1.pop_front();
        }
        self.cv.notify_all();
    }

    fn poll(&self, after: u64, session: Option<&str>, timeout: Duration, limit: usize) -> (Vec<Value>, u64) {
        let deadline = Instant::now() + timeout;
        let mut g = lock(&self.inner);
        loop {
            let found: Vec<Value> =
                g.1.iter()
                    .filter(|e| e.seq > after && session.is_none_or(|s| e.value["session"] == s))
                    .take(limit)
                    .map(|e| e.value.clone())
                    .collect();
            if !found.is_empty() || Instant::now() >= deadline {
                let next = found
                    .last()
                    .map_or(g.0.max(after), |v| v["seq"].as_u64().unwrap_or(after));
                return (found, next);
            }
            let left = deadline.saturating_duration_since(Instant::now());
            let (ng, _) = self.cv.wait_timeout(g, left).unwrap_or_else(|e| e.into_inner());
            g = ng;
        }
    }
}

struct RunCtl {
    state: Mutex<RunState>,
    cv: Condvar,
    stop: AtomicBool,
    pause: AtomicBool,
}

struct SessionInner {
    case: Case,
    sim: Option<Arc<Mutex<Simulation>>>,
    log: VecDeque<String>,
    journal: Vec<Value>,
    workflow: Option<Workflow>,
}

struct Session {
    id: String,
    /// `{kind, path, hash}` of the create entry's source (ADR 0735 Q1 (a)).
    source: Value,
    /// The session's journal file when the service keeps them (`--journal-dir`, ADR 0735 Q5 (a)).
    file: Option<PathBuf>,
    inner: Mutex<SessionInner>,
    ctl: Arc<RunCtl>,
    worker: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl Session {
    fn state(&self) -> RunState {
        lock(&self.ctl.state).clone()
    }

    fn set_state(&self, s: RunState) {
        *lock(&self.ctl.state) = s;
        self.ctl.cv.notify_all();
    }

    /// Sets the state and logs the event of the change as one act (F-1357, ADR 1436 D4): who waits for the state finds the
    /// event, and who gets the event and asks for the state gets the new one.
    fn change(&self, events: &EventLog, state: RunState, kind: &str, data: Value) {
        let mut g = lock(&self.ctl.state);
        *g = state;
        events.emit(&self.id, kind, data);
        drop(g);
        self.ctl.cv.notify_all();
    }

    /// Ends the run with the error `m`.
    fn fail(&self, events: &EventLog, m: String, diverged: bool) {
        lock(&self.inner).log.push_back(format!("error: {m}"));
        let mut data = json!({"message": m});
        let state = if diverged {
            data["diverged"] = json!(true);
            RunState::Diverged(m)
        } else {
            RunState::Failed(m)
        };
        self.change(events, state, "error", data);
    }

    /// Ends the run as finished. One whose turbulence quantities ran away has not converged and has the record (ADR 1534).
    fn finish(&self, events: &EventLog, converged: bool, runaway: Option<&crate::turbulence_range::Runaway>) {
        let converged = converged && runaway.is_none();
        let runaway = runaway.map(crate::turbulence_range::Runaway::to_json);
        let mut data = json!({"converged": converged});
        if let Some(r) = &runaway {
            data["turbulence_runaway"] = r.clone();
        }
        self.change(events, RunState::Finished { converged, runaway }, "finished", data);
    }
}

/// The message with which a run ends that did not end well, and whether it diverged, in the order of `runctl::drive`
/// (F-1357, ADR 1436 D2). `step` is the step just made.
fn bad_end(sim: &Simulation, step: Option<&crate::sim::StepSummary>) -> Option<(String, bool)> {
    if let Some(m) = sim.steady_divergence_message() {
        return Some((m, true));
    }
    let failure = sim.failure().map(String::from);
    let flat = sim.mesh_squeezed();
    if !flat && step.is_some_and(|s| !s.res_u.is_finite() || !s.res_p.is_finite()) {
        // F-1739, ADR 1795 D2: whatever ended the step is said, such as an error of the moving mesh
        return Some((
            failure.unwrap_or_else(|| "residual is not finite (diverged)".into()),
            true,
        ));
    }
    failure.map(|m| (m, sim.diverged()))
}

/// The solver service.
pub struct Service {
    cfg: ServiceConfig,
    sessions: Mutex<HashMap<String, Arc<Session>>>,
    next: AtomicU64,
    events: Arc<EventLog>,
    /// Hosted co-simulation participants (F-360); empty unless the embedding program hosts one.
    pub(crate) cosim: crate::cosim_service::Hosts,
    /// The bulk data channel (F-447, ADR 0350); off unless the embedding program calls `enable_data`.
    pub(crate) data: crate::data_service::Channel,
    /// The UI metadata of `settings.schema {ui: true}`, the `help.*` methods (F-826, F-830, ADR 0730) and `mesh.preview`
    /// (F-836, ADR 0732); off unless the embedding program calls `enable_ui` (`rcfd serve --ui`).
    ui: AtomicBool,
    /// The folder of the session journal files (ADR 0735); off unless `enable_journal_files` was called.
    journal_dir: std::sync::OnceLock<PathBuf>,
}

fn s_param<'a>(p: &'a Value, key: &str) -> Rpc<&'a str> {
    p.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| RpcError::params(format!("missing string parameter '{key}'")))
}

fn u_param(p: &Value, key: &str, default: u64) -> Rpc<u64> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_u64()
            .ok_or_else(|| RpcError::params(format!("parameter '{key}' must be a non-negative integer"))),
    }
}

/// Base64 (standard alphabet, padded) used for image payloads.
pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

/// What a headless run gives: its outcome, its events and the set-up diagnostics (none when it continues a run).
type Headless = (runctl::RunOutcome, Vec<Value>, Option<Vec<RuleDiagnostic>>);

impl Service {
    /// New service with the given configuration.
    pub fn new(mut cfg: ServiceConfig) -> Arc<Service> {
        cfg.root = cfg.root.map(absolute_root);
        let cap = cfg.event_capacity;
        Arc::new(Service {
            cfg,
            sessions: Mutex::new(HashMap::new()),
            next: AtomicU64::new(1),
            events: Arc::new(EventLog {
                cap,
                inner: Mutex::new((0, VecDeque::new())),
                cv: Condvar::new(),
            }),
            cosim: crate::cosim_service::Hosts::default(),
            data: crate::data_service::Channel::default(),
            ui: AtomicBool::new(false),
            journal_dir: std::sync::OnceLock::new(),
        })
    }

    /// Keep a journal file of every session made from now on in `dir` (`rcfd serve --journal-dir`, ADR 0735 P2): the
    /// folder is sandboxed like every service path and made when missing. Returns its absolute path. Called once; a
    /// second call is refused.
    pub fn enable_journal_files(&self, dir: &str) -> Rpc<PathBuf> {
        let d = crate::session_journal::absolute(&self.sandbox_path(dir)?);
        std::fs::create_dir_all(&d).map_err(|e| {
            RpcError::new(
                code::INTERNAL,
                format!("cannot make the journal folder {}: {e}", d.display()),
            )
        })?;
        self.journal_dir
            .set(d.clone())
            .map_err(|_| RpcError::new(code::BAD_STATE, "journal files are already on"))?;
        Ok(d)
    }

    /// The `journal.get` document of a session.
    fn journal_doc(&self, s: &Session, inner: &SessionInner) -> Value {
        json!({
            "format": "rcfd-journal", "version": 1,
            "entries": inner.journal,
            "case_hash": format!("{:016x}", inner.case.tree.content_hash()),
            "source": s.source,
            "file": s.file.as_ref().map(|f| f.display().to_string()),
        })
    }

    /// Replace the session's journal file, when it has one. A failed write does not fail the request that changed the
    /// session (the change was accepted); it is said on standard error and in the session's log.
    fn write_journal_file(&self, s: &Session, inner: &mut SessionInner) {
        let Some(f) = &s.file else { return };
        if let Err(e) = crate::session_journal::write_atomic(f, &self.journal_doc(s, inner)) {
            let msg = format!("journal file {} not written: {e}", f.display());
            eprintln!("rcfd serve: session {}: {msg}", s.id);
            inner.log.push_back(msg);
        }
    }

    /// Switch the UI metadata and the `help.*` methods on (ADR 0730 P4): `settings.schema {ui: true}`, `help.glossary`,
    /// `help.errors`, the mesh preview `mesh.preview` (F-836, ADR 0732), ADR 0737's `case.facts`, `mesh.refine` and
    /// `case.save`, and `ui` with the names of [`crate::ui::UI_METHODS`] in `service.info`. A service without it answers
    /// every method as protocol 1.1 does.
    pub fn enable_ui(&self) {
        self.ui.store(true, Ordering::SeqCst);
    }

    /// True once [`Service::enable_ui`] was called.
    pub fn ui_enabled(&self) -> bool {
        self.ui.load(Ordering::SeqCst)
    }

    /// The configuration.
    pub fn config(&self) -> &ServiceConfig {
        &self.cfg
    }

    fn session(&self, p: &Value) -> Rpc<Arc<Session>> {
        let id = s_param(p, "session")?;
        lock(&self.sessions)
            .get(id)
            .cloned()
            .ok_or_else(|| RpcError::new(code::NO_SESSION, format!("no session '{id}'")))
    }

    /// The settings of a session as a case (for `design.create_study`).
    pub(crate) fn session_case(&self, p: &Value) -> Rpc<Case> {
        let s = self.session(p)?;
        let inner = lock(&s.inner);
        Ok(inner.case.clone())
    }

    /// Resolve a client path inside the sandbox root.
    pub fn sandbox_path(&self, p: &str) -> Rpc<PathBuf> {
        let path = Path::new(p);
        let Some(root) = &self.cfg.root else {
            return Ok(path.to_path_buf());
        };
        if path.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err(RpcError::new(code::LIMIT, format!("path '{p}' leaves the sandbox")));
        }
        let full = if path.is_absolute() {
            path.to_path_buf()
        } else {
            root.join(path)
        };
        let canon_root = root.canonicalize().unwrap_or_else(|_| root.clone());
        let mut probe = full.clone();
        while !probe.exists() {
            if !probe.pop() {
                break;
            }
        }
        let canon = probe.canonicalize().unwrap_or(probe);
        if !canon.starts_with(&canon_root) {
            return Err(RpcError::new(code::LIMIT, format!("path '{p}' is outside the sandbox")));
        }
        Ok(full)
    }

    /// Refuse cases whose mesh file or output directory leave the sandbox.
    pub(crate) fn check_case_paths(&self, case: &Case) -> Rpc<()> {
        if self.cfg.root.is_none() {
            return Ok(());
        }
        // F-1509, ADR 1673: with the meshes that the run changes to
        let later = crate::dynmesh::later_meshes(case);
        let later = later
            .iter()
            .map(|(n, _)| format!("{}.{n}.file", crate::dynmesh::MESHES));
        for key in std::iter::once("mesh.file".to_string()).chain(later) {
            let Some(f) = case.get(&key).ok().and_then(|v| v.as_str().map(String::from)) else {
                continue;
            };
            if !f.is_empty() {
                let full = if Path::new(&f).is_absolute() {
                    f
                } else {
                    case.base_dir.join(&f).display().to_string()
                };
                self.sandbox_path(&full)?;
            }
        }
        if let Some(d) = case
            .get("output.directory")
            .ok()
            .and_then(|v| v.as_str().map(String::from))
        {
            if !d.is_empty() {
                self.sandbox_path(&d)?;
            }
        }
        Ok(())
    }

    /// Call a method in-process.
    pub fn call(self: &Arc<Self>, method: &str, params: &Value) -> Rpc {
        let null = Value::Null;
        let p = if params.is_null() { &null } else { params };
        match method {
            "service.info" => {
                let mut info = json!({
                    "name": "rcfd",
                    "version": env!("CARGO_PKG_VERSION"),
                    "protocol": PROTOCOL,
                    "protocol_version": PROTOCOL_VERSION,
                    "cosim": crate::cosim_service::COSIM_PROTOCOL,
                    "methods": METHODS,
                    "limits": {"max_cells": self.cfg.max_cells, "max_steps_per_call": self.cfg.max_steps_per_call, "max_run_seconds": self.cfg.max_run_seconds},
                    "sandbox_root": self.cfg.root.as_ref().map(|r| r.display().to_string()),
                });
                // protocol 1.2 (ADR 0350): only a service whose data methods were switched on reports them
                crate::data_service::extend_info(self, &mut info);
                // ADR 0730 P4: only a service started with --ui reports the UI metadata and the help methods
                if self.ui_enabled() {
                    info["ui"] = json!(crate::ui::UI_PROTOCOL);
                    if let Some(m) = info["methods"].as_array_mut() {
                        m.extend(crate::ui::UI_METHODS.iter().map(|n| json!(n)));
                    }
                }
                // ADR 0735: only a service with journal files on reports their folder and `journal.save`
                if let Some(d) = self.journal_dir.get() {
                    info["journal_dir"] = json!(d.display().to_string());
                    if let Some(m) = info["methods"].as_array_mut() {
                        m.push(json!(crate::session_journal::JOURNAL_SAVE));
                    }
                }
                Ok(info)
            }
            "settings.schema" if self.ui_enabled() => crate::ui::settings_schema(p, || {
                json!({
                    "case": case_schema().to_json_schema(),
                    "monitors": monitor_json_schema(),
                })
            }),
            "settings.schema" => Ok(json!({
                "case": case_schema().to_json_schema(),
                "monitors": monitor_json_schema(),
            })),
            "session.create" => self.session_create(p),
            "session.list" => {
                let s = lock(&self.sessions);
                let mut ids: Vec<&String> = s.keys().collect();
                ids.sort();
                let row = |id: &&String| {
                    let state = s[*id].state();
                    let mut v = json!({"session": id, "state": state.name(), "source": s[*id].source});
                    // F-1369 (ADR 1456): as run.status has it, absent for every other run
                    if let RunState::Diverged(_) = state {
                        v["diverged"] = json!(true);
                    }
                    v
                };
                let row = |id: &&String| {
                    let mut v = row(id);
                    if let (true, RunState::Finished { runaway: Some(r), .. }) =
                        (v["state"] == "finished", s[*id].state())
                    {
                        v["turbulence_runaway"] = r;
                    }
                    v
                };
                Ok(json!({"sessions": ids.iter().map(row).collect::<Vec<_>>()}))
            }
            "session.close" => {
                let s = self.session(p)?;
                self.stop_worker(&s, true);
                lock(&self.sessions).remove(&s.id);
                self.events.emit(&s.id, "closed", json!({}));
                Ok(json!({"closed": s.id}))
            }
            "settings.get" => {
                let s = self.session(p)?;
                let inner = lock(&s.inner);
                let v = match p.get("path").and_then(Value::as_str) {
                    Some(path) if !path.is_empty() => {
                        inner.case.get(path).map_err(|e| RpcError::params(e.to_string()))?
                    }
                    _ => inner.case.tree.to_json(),
                };
                Ok(json!({"value": v}))
            }
            "settings.set" => {
                let s = self.session(p)?;
                let path = s_param(p, "path")?;
                let value = p
                    .get("value")
                    .cloned()
                    .ok_or_else(|| RpcError::params("missing 'value'"))?;
                // turbulence settings of a built simulation that is Ready or Paused are applied live (F-044): the flow
                // field, the iteration counter and the monitors are kept and only the turbulence state is rebuilt
                let live_turb = path.starts_with("turbulence.")
                    && matches!(s.state(), RunState::Ready | RunState::Paused)
                    && lock(&s.inner).sim.is_some();
                if matches!(s.state(), RunState::Running) || (matches!(s.state(), RunState::Paused) && !live_turb) {
                    return Err(RpcError::new(code::BAD_STATE, "stop the run before changing settings"));
                }
                let mut inner = lock(&s.inner);
                check_base(&inner.case, path, p)?;
                let old = inner.case.get(path).unwrap_or(Value::Null);
                inner.case.set(path, value).map_err(|e| {
                    RpcError::validation(vec![Diagnostic {
                        path: path.into(),
                        line: None,
                        message: e.to_string(),
                    }])
                })?;
                if let Err(e) = self.check_case_paths(&inner.case) {
                    let _ = inner.case.set(path, old);
                    return Err(e);
                }
                if live_turb {
                    if let Some(sim) = inner.sim.clone() {
                        let new_case = inner.case.clone();
                        let res = lock(&sim).reconfigure_turbulence(&new_case);
                        if let Err(diags) = res {
                            let _ = inner.case.set(path, old);
                            return Err(RpcError::validation(diags));
                        }
                    }
                } else {
                    inner.sim = None;
                }
                if p.get("_workflow") != Some(&Value::Bool(true)) {
                    if let Some(w) = inner.workflow.as_mut() {
                        w.invalidate_all();
                    }
                }
                let stored = inner.case.get(path).unwrap_or(Value::Null);
                inner.journal.push(json!({"op": "set", "path": path, "value": stored}));
                self.write_journal_file(&s, &mut inner);
                drop(inner);
                if !live_turb {
                    s.set_state(RunState::Defined);
                }
                self.events
                    .emit(&s.id, "setting_changed", json!({"path": path, "live": live_turb}));
                Ok(json!({"path": path, "value": lock(&s.inner).case.get(path).ok()}))
            }
            "settings.remove" => {
                let s = self.session(p)?;
                let path = s_param(p, "path")?;
                if matches!(s.state(), RunState::Running | RunState::Paused) {
                    return Err(RpcError::new(code::BAD_STATE, "stop the run before changing settings"));
                }
                let (coll, name) = path
                    .rsplit_once('.')
                    .ok_or_else(|| RpcError::params("path must be '<collection>.<name>'"))?;
                let mut inner = lock(&s.inner);
                check_base(&inner.case, path, p)?;
                inner.case.tree.remove_named(coll, name).map_err(|e| {
                    RpcError::validation(vec![Diagnostic {
                        path: path.into(),
                        line: None,
                        message: e.to_string(),
                    }])
                })?;
                inner.sim = None;
                if let Some(w) = inner.workflow.as_mut() {
                    w.invalidate_all();
                }
                inner.journal.push(json!({"op": "remove", "path": path}));
                self.write_journal_file(&s, &mut inner);
                drop(inner);
                s.set_state(RunState::Defined);
                self.events.emit(&s.id, "setting_changed", json!({"path": path}));
                Ok(json!({"removed": path}))
            }
            "settings.validate" => {
                let s = self.session(p)?;
                let inner = lock(&s.inner);
                let mut diags = inner.case.semantic_errors();
                // F-1362 (ADR 1443 D3): nothing is built for a case over the limit
                match crate::mesh_preview::run_over_limit(&inner.case, self.cfg.max_cells) {
                    Some(message) => diags.push(Diagnostic {
                        path: "mesh".into(),
                        line: None,
                        message,
                    }),
                    None => diags.extend(Simulation::new(&inner.case).err().unwrap_or_default()),
                }
                Ok(json!({"ok": diags.is_empty(), "diagnostics": diags}))
            }
            "mesh.check" => {
                let s = self.session(p)?;
                let case = lock(&s.inner).case.clone();
                self.check_case_paths(&case)?;
                // F-1362 (ADR 1443 D2): nothing is built for a mesh over the limit
                let cells = crate::mesh_preview::mesh_cells(&case);
                if let Some(m) = cells.and_then(|n| crate::mesh_preview::over_limit(n, self.cfg.max_cells)) {
                    return Err(RpcError::new(code::LIMIT, m));
                }
                let mesh = crate::sim::build_mesh(&case).map_err(RpcError::validation)?;
                let q = crate::dynmesh::check_case_mesh(&case, &mesh);
                Ok(json!({
                    "ok": q.is_ok(),
                    "report": serde_json::to_value(&q).unwrap_or(Value::Null),
                    "patches": mesh.patches().iter().map(|p| json!({"name": p.name, "faces": p.size, "kind": format!("{:?}", p.kind)})).collect::<Vec<_>>(),
                }))
            }
            // F-836, ADR 0732: only a service started with --ui has the mesh preview; otherwise -32601 as before
            "mesh.preview" if self.ui_enabled() => {
                let req = crate::mesh_preview::Request::from_json(p)?;
                let case = self.session_case(p)?;
                self.check_case_paths(&case)?;
                let dir = self.sandbox_path(&req.dir)?;
                crate::mesh_preview::preview(&case, &dir, &req, self.cfg.max_cells)
            }
            "mesh.partition" => {
                let s = self.session(p)?;
                let case = lock(&s.inner).case.clone();
                self.check_case_paths(&case)?;
                let over: Vec<(String, Value)> = crate::decomp::OVERRIDE_KEYS
                    .iter()
                    .filter_map(|k| p.get(*k).map(|v| (k.to_string(), v.clone())))
                    .collect();
                let case = crate::decomp::with_overrides(&case, &over).map_err(RpcError::validation)?;
                self.within_limit(crate::mesh_preview::mesh_cells(&case))?;
                let mesh = crate::sim::build_mesh(&case).map_err(RpcError::validation)?;
                let report = crate::decomp::run(&case, &mesh).map_err(RpcError::validation)?;
                let with_parts = p.get("with_parts").and_then(Value::as_bool).unwrap_or(false);
                Ok(crate::decomp::report_json(&report, with_parts))
            }
            "mesh.inflate" => {
                let s = self.session(p)?;
                let case = lock(&s.inner).case.clone();
                self.check_case_paths(&case)?;
                self.within_limit(crate::mesh_preview::mesh_cells(&case))?;
                let mesh = crate::sim::build_mesh(&case).map_err(RpcError::validation)?;
                let req = crate::inflate::InflateRequest::from_json(p).map_err(|e| RpcError::params(e.to_string()))?;
                self.within_limit(crate::inflate::cells_after(&mesh, &req))?;
                crate::inflate::inflate(&mesh, &req)
                    .map(|(_, doc)| doc)
                    .map_err(|e| RpcError::params(e.to_string()))
            }
            "field.sample" => {
                let s = self.session(p)?;
                let sim = self.sim(&s)?;
                let sim = lock(&sim);
                let spec = crate::postproc::spec_from_json(p).map_err(RpcError::params)?;
                let set = crate::postproc::sample(&sim, &spec).map_err(RpcError::params)?;
                Ok(json!({
                    "names": set.names, "n_samples": set.len(), "n_inside": set.n_inside(),
                    "inside": set.cells.iter().map(Option::is_some).collect::<Vec<_>>(),
                    "csv": set.to_csv(),
                }))
            }
            "run.initialize" => {
                let s = self.session(p)?;
                self.require_idle(&s)?;
                self.initialize(&s)?;
                Ok(self.status(&s))
            }
            "run.start" => self.run_start(p),
            "run.pause" => {
                let s = self.session(p)?;
                if s.state() != RunState::Running {
                    return Err(RpcError::new(code::BAD_STATE, "session is not running"));
                }
                s.ctl.pause.store(true, Ordering::SeqCst);
                self.wait_state(&s, |st| *st == RunState::Paused, Duration::from_secs(5));
                Ok(self.status(&s))
            }
            "run.resume" => {
                let s = self.session(p)?;
                if s.state() != RunState::Paused {
                    return Err(RpcError::new(code::BAD_STATE, "session is not paused"));
                }
                s.ctl.pause.store(false, Ordering::SeqCst);
                s.set_state(RunState::Running);
                self.events.emit(&s.id, "resumed", json!({}));
                Ok(self.status(&s))
            }
            "run.stop" => {
                let s = self.session(p)?;
                self.stop_worker(&s, false);
                Ok(self.status(&s))
            }
            "run.step" => self.run_step(p),
            "run.status" => {
                let s = self.session(p)?;
                Ok(self.status(&s))
            }
            "run.wait" => {
                let s = self.session(p)?;
                let ms = u_param(p, "timeout_ms", 10_000)?;
                self.wait_state(&s, |st| !matches!(st, RunState::Running), Duration::from_millis(ms));
                Ok(self.status(&s))
            }
            "particles.report" => {
                let s = self.session(p)?;
                let sim = self.sim(&s)?;
                let sim = lock(&sim);
                if !crate::particles::enabled(&sim.case) {
                    return Err(RpcError::new(
                        code::BAD_STATE,
                        "particles.enabled is false in this session",
                    ));
                }
                let with_tracks = p.get("with_tracks").and_then(Value::as_bool).unwrap_or(false);
                match sim.particle_run() {
                    Some(pr) => Ok(pr.report(with_tracks)),
                    None => crate::particle_run::steady_run(&sim, None)
                        .map(|r| r.report(with_tracks))
                        .map_err(RpcError::validation),
                }
            }
            "monitors.get" => {
                let s = self.session(p)?;
                let sim = self.sim(&s)?;
                let sim = lock(&sim);
                let (names, since) = monitors_selection(p);
                Ok(sim.monitors.to_json_filtered(names.as_deref(), since))
            }
            "reports.get" => {
                let s = self.session(p)?;
                let sim = self.sim(&s)?;
                let sim = lock(&sim);
                let vals: Vec<Value> = sim
                    .report_values()
                    .into_iter()
                    .map(|(n, r)| match r {
                        Ok(v) => json!({"name": n, "value": v.value, "unit": v.unit}),
                        Err(e) => json!({"name": n, "error": e}),
                    })
                    .collect();
                Ok(json!({"reports": vals}))
            }
            "report.export" => {
                let s = self.session(p)?;
                let sim = self.sim(&s)?;
                let sim = lock(&sim);
                let fmt = p.get("format").and_then(Value::as_str).unwrap_or("html");
                let (mime, body) = match fmt {
                    "html" => ("text/html", sim.html_report()),
                    "csv" => ("text/csv", sim.monitors.to_csv()),
                    "json" => ("application/json", sim.monitors.to_json().to_string()),
                    other => return Err(RpcError::params(format!("unknown format '{other}' (html, csv, json)"))),
                };
                if let Some(path) = p.get("path").and_then(Value::as_str) {
                    let path = self.sandbox_path(path)?;
                    if let Some(dir) = path.parent() {
                        std::fs::create_dir_all(dir).map_err(|e| RpcError::new(code::INTERNAL, e.to_string()))?;
                    }
                    std::fs::write(&path, &body).map_err(|e| RpcError::new(code::INTERNAL, e.to_string()))?;
                    return Ok(json!({"mime": mime, "path": path.display().to_string(), "bytes": body.len()}));
                }
                Ok(json!({"mime": mime, "content": body}))
            }
            "field.stats" => {
                let s = self.session(p)?;
                let sim = self.sim(&s)?;
                let r = lock(&sim).field_stats(s_param(p, "name")?);
                r.map_err(|e| RpcError::params(e.to_string()))
            }
            "field.slice" => {
                let s = self.session(p)?;
                let sim = self.sim(&s)?;
                let sim = lock(&sim);
                let name = s_param(p, "name")?;
                let vals = sim.field(name).map_err(|e| RpcError::params(e.to_string()))?;
                let maxp = u_param(p, "max_points", 2000)?.max(1) as usize;
                let stride = vals.len().div_ceil(maxp).max(1);
                let cc = sim.geom.mesh.cell_centres();
                let idx: Vec<usize> = (0..vals.len()).step_by(stride).collect();
                Ok(json!({
                    "name": name, "n_cells": vals.len(), "stride": stride,
                    "x": idx.iter().map(|&i| cc[i][0]).collect::<Vec<_>>(),
                    "y": idx.iter().map(|&i| cc[i][1]).collect::<Vec<_>>(),
                    "z": idx.iter().map(|&i| cc[i][2]).collect::<Vec<_>>(),
                    "values": idx.iter().map(|&i| vals[i]).collect::<Vec<_>>(),
                }))
            }
            "field.export_vtk" => {
                let s = self.session(p)?;
                let dir = p.get("dir").and_then(Value::as_str).unwrap_or("results");
                let dir = self.sandbox_path(dir)?;
                let sim = self.sim(&s)?;
                let sim = lock(&sim);
                let name = p.get("name").and_then(Value::as_str).unwrap_or("solution");
                let path = sim
                    .export_vtu(&dir, name)
                    .map_err(|e| RpcError::new(code::INTERNAL, e.to_string()))?;
                Ok(json!({"path": path.display().to_string()}))
            }
            "render.png" => {
                let s = self.session(p)?;
                let sim = self.sim(&s)?;
                let sim = lock(&sim);
                let field = p.get("field").and_then(Value::as_str).unwrap_or("speed");
                let vals = sim.field(field).map_err(|e| RpcError::params(e.to_string()))?;
                let opt = RenderOptions {
                    width: u_param(p, "width", 640)?.clamp(64, 4096) as usize,
                    ..Default::default()
                };
                let mut r = render_scalar(&sim.geom.mesh, &vals, &opt).map_err(|e| RpcError::params(e.to_string()))?;
                if p.get("vectors").and_then(Value::as_bool).unwrap_or(false) {
                    let u: Vec<Vec3> = sim.velocity().values.clone();
                    overlay_vectors(&sim.geom.mesh, &u, &opt, 24, &mut r.image)
                        .map_err(|e| RpcError::params(e.to_string()))?;
                }
                let png = r
                    .image
                    .to_png()
                    .map_err(|e| RpcError::new(code::INTERNAL, e.to_string()))?;
                if let Some(path) = p.get("path").and_then(Value::as_str) {
                    let path = self.sandbox_path(path)?;
                    if let Some(dir) = path.parent() {
                        std::fs::create_dir_all(dir).map_err(|e| RpcError::new(code::INTERNAL, e.to_string()))?;
                    }
                    std::fs::write(&path, &png).map_err(|e| RpcError::new(code::INTERNAL, e.to_string()))?;
                }
                Ok(json!({
                    "mime": "image/png", "width": r.image.width, "height": r.image.height,
                    "field": field, "min": r.vmin, "max": r.vmax, "data_base64": base64(&png),
                }))
            }
            "render.glb" => {
                let s = self.session(p)?;
                let sim = self.sim(&s)?;
                let sim = lock(&sim);
                let field = p.get("field").and_then(Value::as_str);
                let vals = match field {
                    Some(f) => Some(sim.field(f).map_err(|e| RpcError::params(e.to_string()))?),
                    None => None,
                };
                let mesh = &sim.geom.mesh;
                let names: Vec<String> = match p.get("patches") {
                    Some(v) => v
                        .as_array()
                        .ok_or_else(|| RpcError::params("patches must be an array of names"))?
                        .iter()
                        .map(|x| {
                            x.as_str()
                                .map(str::to_string)
                                .ok_or_else(|| RpcError::params("patches must be an array of names"))
                        })
                        .collect::<Rpc<_>>()?,
                    None => mesh.patches().iter().map(|q| q.name.clone()).collect(),
                };
                let refs: Vec<&str> = names.iter().map(String::as_str).collect();
                let range = match (
                    p.get("min").and_then(Value::as_f64),
                    p.get("max").and_then(Value::as_f64),
                ) {
                    (Some(a), Some(b)) => Some((a, b)),
                    (None, None) => None,
                    _ => return Err(RpcError::params("give both min and max or neither")),
                };
                let opt = rcfd_post::gltf::GltfOptions {
                    range,
                    scalar_name: field.unwrap_or("").to_string(),
                };
                let (glb, st) = rcfd_post::gltf::glb_patches(
                    mesh,
                    &refs,
                    vals.as_deref().map(rcfd_post::gltf::GltfScalar::Cell),
                    &opt,
                )
                .map_err(|e| RpcError::params(e.to_string()))?;
                if let Some(path) = p.get("path").and_then(Value::as_str) {
                    let path = self.sandbox_path(path)?;
                    if let Some(dir) = path.parent() {
                        std::fs::create_dir_all(dir).map_err(|e| RpcError::new(code::INTERNAL, e.to_string()))?;
                    }
                    std::fs::write(&path, &glb).map_err(|e| RpcError::new(code::INTERNAL, e.to_string()))?;
                }
                let inline = p.get("inline").and_then(Value::as_bool).unwrap_or(false);
                let mut out = json!({
                    "mime": "model/gltf-binary", "bytes": glb.len(), "field": field,
                    "faces": st.faces, "triangles": st.triangles, "vertices": st.vertices,
                    "min": st.range.0, "max": st.range.1, "patches": names,
                });
                if inline {
                    if glb.len() > 4 << 20 {
                        return Err(RpcError::params("GLB larger than 4 MiB; write it with 'path' instead"));
                    }
                    out["data_base64"] = json!(base64(&glb));
                }
                Ok(out)
            }
            "field.grid" => {
                let s = self.session(p)?;
                let sim = self.sim(&s)?;
                let sim = lock(&sim);
                let name = s_param(p, "name")?;
                let vals = sim.field(name).map_err(|e| RpcError::params(e.to_string()))?;
                let cols = u_param(p, "cols", 40)?.clamp(2, 200) as usize;
                let rows = u_param(p, "rows", 20)?.clamp(2, 100) as usize;
                let cc = sim.geom.mesh.cell_centres();
                let ext = |a: usize| {
                    let lo = cc.iter().map(|c| c[a]).fold(f64::INFINITY, f64::min);
                    let hi = cc.iter().map(|c| c[a]).fold(f64::NEG_INFINITY, f64::max);
                    (lo, hi)
                };
                let mut axes = [0usize, 1, 2];
                axes.sort_by(|&a, &b| (ext(b).1 - ext(b).0).total_cmp(&(ext(a).1 - ext(a).0)));
                let (ax, ay) = (axes[0], axes[1]);
                let ((x0, x1), (y0, y1)) = (ext(ax), ext(ay));
                let mut sum = vec![0.0; cols * rows];
                let mut cnt = vec![0u32; cols * rows];
                for (c, v) in cc.iter().zip(vals.iter()) {
                    let fx = if x1 > x0 { (c[ax] - x0) / (x1 - x0) } else { 0.5 };
                    let fy = if y1 > y0 { (c[ay] - y0) / (y1 - y0) } else { 0.5 };
                    let i = ((fx * cols as f64) as usize).min(cols - 1);
                    let j = ((fy * rows as f64) as usize).min(rows - 1);
                    // first row is the top (largest coordinate)
                    let k = (rows - 1 - j) * cols + i;
                    sum[k] += v;
                    cnt[k] += 1;
                }
                let mut grid = Vec::with_capacity(sum.len());
                let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                for (s, &n) in sum.iter().zip(&cnt) {
                    if n > 0 {
                        let v = s / n as f64;
                        lo = lo.min(v);
                        hi = hi.max(v);
                        grid.push(json!(v));
                    } else {
                        grid.push(Value::Null);
                    }
                }
                let names = ["x", "y", "z"];
                Ok(json!({
                    "name": name, "cols": cols, "rows": rows, "values": grid,
                    "min": lo, "max": hi, "axes": format!("{}{}", names[ax], names[ay]),
                }))
            }
            "panel.snapshot" => {
                let s = self.session(p)?;
                let since = p.get("since").and_then(Value::as_f64);
                let mut out = json!({"status": self.status(&s)});
                let lines = u_param(p, "log_lines", 8)? as usize;
                {
                    let inner = lock(&s.inner);
                    let skip = inner.log.len().saturating_sub(lines);
                    out["log"] = json!(inner.log.iter().skip(skip).cloned().collect::<Vec<_>>());
                }
                let has_sim = lock(&s.inner).sim.is_some();
                if has_sim {
                    let mut m = json!({"session": s.id});
                    if let Some(x) = since {
                        m["since"] = json!(x);
                    }
                    out["monitors"] = self.call("monitors.get", &m)?;
                    if let Ok(r) = self.call("reports.get", &json!({"session": s.id})) {
                        out["reports"] = r["reports"].clone();
                    }
                    if let Some(f) = p.get("field").and_then(Value::as_str) {
                        let mut g = json!({"session": s.id, "name": f});
                        for k in ["cols", "rows"] {
                            if let Some(v) = p.get(k) {
                                g[k] = v.clone();
                            }
                        }
                        out["grid"] = self.call("field.grid", &g)?;
                    }
                }
                Ok(out)
            }
            "journal.get" => {
                let s = self.session(p)?;
                let inner = lock(&s.inner);
                Ok(self.journal_doc(&s, &inner))
            }
            // ADR 0735 P2: on a service with journal files on only
            "journal.save" if self.journal_dir.get().is_some() => {
                let s = self.session(p)?;
                let path = self.sandbox_path(s_param(p, "path")?)?;
                let doc = self.journal_doc(&s, &lock(&s.inner));
                crate::session_journal::write_atomic(&path, &doc)
                    .map_err(|e| RpcError::new(code::INTERNAL, format!("cannot write {}: {e}", path.display())))?;
                Ok(json!({"path": path.display().to_string()}))
            }
            "journal.replay" => {
                let j = p.get("journal").ok_or_else(|| RpcError::params("missing 'journal'"))?;
                if j["format"] != "rcfd-journal" || j["version"] != 1 {
                    return Err(RpcError::params("not an rcfd-journal version 1 document"));
                }
                let entries = j["entries"]
                    .as_array()
                    .ok_or_else(|| RpcError::params("journal has no entries"))?;
                let first = entries.first().filter(|e| e["op"] == "create");
                let src = first.map_or(json!({}), |e| e["source"].clone());
                let mut cp = Map::new();
                for k in ["toml", "settings", "path", "base_dir"] {
                    if !src[k].is_null() {
                        cp.insert(k.into(), src[k].clone());
                    }
                }
                let id = self.call("session.create", &Value::Object(cp))?["session"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                for e in entries.iter().skip(usize::from(first.is_some())) {
                    if e["op"] == "set" {
                        self.call(
                            "settings.set",
                            &json!({"session": id, "path": e["path"], "value": e["value"]}),
                        )?;
                    } else if e["op"] == "remove" {
                        self.call("settings.remove", &json!({"session": id, "path": e["path"]}))?;
                    }
                }
                let hash = self.call("journal.get", &json!({"session": id}))?["case_hash"].clone();
                let matches = j.get("case_hash").is_none_or(|h| *h == hash);
                Ok(json!({"session": id, "case_hash": hash, "matches": matches}))
            }
            "log.tail" => {
                let s = self.session(p)?;
                let n = u_param(p, "lines", 50)? as usize;
                let inner = lock(&s.inner);
                let skip = inner.log.len().saturating_sub(n);
                Ok(json!({"lines": inner.log.iter().skip(skip).cloned().collect::<Vec<_>>()}))
            }
            "events.poll" => {
                let after = u_param(p, "after", 0)?;
                let timeout = Duration::from_millis(u_param(p, "timeout_ms", 0)?.min(60_000));
                let limit = u_param(p, "limit", 500)?.clamp(1, 5000) as usize;
                let sess = p.get("session").and_then(Value::as_str);
                let (events, next) = self.events.poll(after, sess, timeout, limit);
                Ok(json!({"events": events, "next": next}))
            }
            "workflow.create" => {
                let s = self.session(p)?;
                let mut w = if let Some(doc) = p.get("workflow") {
                    Workflow::from_json(doc).map_err(RpcError::params)?
                } else {
                    let t = p.get("template").and_then(Value::as_str).unwrap_or("mesh_to_results");
                    Workflow::template(t).ok_or_else(|| {
                        RpcError::params(format!(
                            "unknown template '{t}' (known: {})",
                            workflow::TEMPLATES.iter().map(|x| x.0).collect::<Vec<_>>().join(", ")
                        ))
                    })?
                };
                if let Some(n) = p.get("name").and_then(Value::as_str) {
                    w.name = n.into();
                }
                let sum = w.summary();
                lock(&s.inner).workflow = Some(w);
                self.events.emit(
                    &s.id,
                    "workflow_created",
                    json!({"tasks": sum["tasks"].as_array().map_or(0, Vec::len)}),
                );
                Ok(sum)
            }
            "workflow.list" => {
                let s = self.session(p)?;
                let mut v = self.with_workflow(&s, |w| Ok(w.summary()))?;
                v["kinds"] = json!(workflow::KINDS
                    .iter()
                    .map(|k| json!({"kind": k.0, "description": k.1}))
                    .collect::<Vec<_>>());
                v["templates"] = json!(workflow::TEMPLATES
                    .iter()
                    .map(|k| json!({"name": k.0, "description": k.1}))
                    .collect::<Vec<_>>());
                Ok(v)
            }
            "workflow.get" => {
                let s = self.session(p)?;
                self.with_workflow(&s, |w| Ok(w.to_json()))
            }
            "workflow.run" => self.workflow_run(p),
            "workflow.insert" => {
                let s = self.session(p)?;
                let t = p.get("task").ok_or_else(|| RpcError::params("missing 'task'"))?;
                let task = workflow::task_from_json(t).map_err(RpcError::params)?;
                let after = p.get("after").and_then(Value::as_str);
                self.with_workflow(&s, |w| w.insert(task, after).map(|_| w.summary()))
            }
            "workflow.delete" => {
                let s = self.session(p)?;
                let id = s_param(p, "id")?;
                self.with_workflow(&s, |w| w.delete(id).map(|_| w.summary()))
            }
            "workflow.save" => {
                let s = self.session(p)?;
                let path = self.sandbox_path(s_param(p, "path")?)?;
                let doc = self.with_workflow(&s, |w| Ok(w.to_json()))?;
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir).map_err(|e| RpcError::new(code::INTERNAL, e.to_string()))?;
                }
                std::fs::write(&path, serde_json::to_string_pretty(&doc).unwrap_or_default())
                    .map_err(|e| RpcError::new(code::INTERNAL, e.to_string()))?;
                Ok(json!({"path": path.display().to_string()}))
            }
            "workflow.load" => {
                let s = self.session(p)?;
                let path = self.sandbox_path(s_param(p, "path")?)?;
                let text = std::fs::read_to_string(&path)
                    .map_err(|e| RpcError::params(format!("cannot read {}: {e}", path.display())))?;
                let doc: Value =
                    serde_json::from_str(&text).map_err(|e| RpcError::params(format!("workflow file: {e}")))?;
                let w = Workflow::from_json(&doc).map_err(RpcError::params)?;
                let sum = w.summary();
                lock(&s.inner).workflow = Some(w);
                Ok(sum)
            }
            "run.check" => {
                let case = if p.get("session").is_some() {
                    let s = self.session(p)?;
                    let c = lock(&s.inner).case.clone();
                    c
                } else {
                    let path = self.sandbox_path(s_param(p, "path")?)?;
                    Case::load_with(&path, self.cfg.root.as_deref()).map_err(RpcError::validation)?
                };
                self.check_case_paths(&case)?;
                // F-1365 (ADR 1448 D2): 1004, not an event; a case with faulty settings builds nothing
                if case.semantic_errors().is_empty() {
                    if let Some(m) = crate::mesh_preview::run_over_limit(&case, self.cfg.max_cells) {
                        return Err(RpcError::new(code::LIMIT, m));
                    }
                }
                let (code, ev) = runctl::check_only(&case);
                Ok(json!({"ok": code == runctl::exit::OK, "exit_code": code, "event": ev}))
            }
            "run.headless" => {
                let s = self.session(p)?;
                let (out, events, _) = self.headless(&s, p)?;
                Ok(
                    json!({"outcome": out.to_json(), "ok": out.exit_code == runctl::exit::OK, "events": events, "status": self.status(&s)}),
                )
            }
            "status.read" => {
                let path = self.sandbox_path(s_param(p, "path")?)?;
                let text = std::fs::read_to_string(&path)
                    .map_err(|e| RpcError::params(format!("cannot read {}: {e}", path.display())))?;
                runctl::summarize_stream(&text).map_err(RpcError::params)
            }
            m if m.starts_with("design.") => crate::design::tools::call(self, m, p),
            m if m.starts_with("cosim.") => crate::cosim_service::call(self, m, p),
            m if m.starts_with("data.") => crate::data_service::call(self, m, p),
            m if m.starts_with("help.") && self.ui_enabled() => crate::ui::call(m, p),
            // ADR 0737: the case facts, Refine x2 and the save outside a project, only with --ui (Q1 (a))
            "case.facts" if self.ui_enabled() => self.case_facts_call(p),
            "mesh.refine" if self.ui_enabled() => self.mesh_refine_call(p),
            "case.save" if self.ui_enabled() => self.case_save_call(p),
            other => Err(RpcError::new(
                code::METHOD_NOT_FOUND,
                format!("unknown method '{other}'"),
            )),
        }
    }

    /// 1004 for a mesh of `cells` cells over `max_cells` (F-1365, ADR 1448 D1); a mesh without a count passes.
    fn within_limit(&self, cells: Option<u64>) -> Rpc<()> {
        match cells.and_then(|n| crate::mesh_preview::over_limit(n, self.cfg.max_cells)) {
            Some(m) => Err(RpcError::new(code::LIMIT, m)),
            None => Ok(()),
        }
    }

    fn with_workflow<R>(&self, s: &Session, f: impl FnOnce(&mut Workflow) -> Result<R, String>) -> Rpc<R> {
        let mut inner = lock(&s.inner);
        let w = inner
            .workflow
            .as_mut()
            .ok_or_else(|| RpcError::new(code::BAD_STATE, "no workflow; call workflow.create first"))?;
        f(w).map_err(RpcError::params)
    }

    /// Run a session's simulation under the run-control driver (F-121): limits, stop file,
    /// continue-from, checkpoints, status stream. Blocks until the run ends.
    fn headless(&self, s: &Arc<Session>, p: &Value) -> Rpc<Headless> {
        self.require_idle(s)?;
        let opt_path = |key: &str| -> Rpc<Option<PathBuf>> {
            p.get(key)
                .and_then(Value::as_str)
                .map(|x| self.sandbox_path(x))
                .transpose()
        };
        let cont = opt_path("continue_from")?;
        let stop_file = opt_path("stop_file")?;
        let checkpoint = opt_path("checkpoint")?;
        let status_path = opt_path("status_path")?;
        let out_dir = opt_path("out_dir")?;
        if lock(&s.inner).sim.is_none()
            || cont.is_some()
            || matches!(
                s.state(),
                RunState::Finished { .. } | RunState::Stopped | RunState::Failed(_) | RunState::Diverged(_)
            )
        {
            self.initialize(s)?;
        }
        let sim = self.sim(s)?;
        if let Some(c) = &cont {
            lock(&sim)
                .load_restart(c)
                .map_err(|e| RpcError::params(format!("continue_from: {e}")))?;
        }
        if let Some(src) = opt_path("interpolate_case")? {
            let ck = opt_path("interpolate_checkpoint")?
                .ok_or_else(|| RpcError::params("interpolate_case needs interpolate_checkpoint"))?;
            if cont.is_some() {
                return Err(RpcError::params("interpolate_* cannot be combined with continue_from"));
            }
            let mode = rcfd_post::interpolate::InterpMode::parse(
                p.get("interpolate_mode")
                    .and_then(Value::as_str)
                    .unwrap_or("nonconservative"),
            )
            .ok_or_else(|| RpcError::params("interpolate_mode must be conservative or nonconservative"))?;
            let src_case = Case::load_with(&src, self.cfg.root.as_deref()).map_err(RpcError::validation)?;
            self.check_case_paths(&src_case)?;
            lock(&sim)
                .interpolate_from(&src_case, &ck, mode)
                .map_err(|e| RpcError::params(format!("interpolate: {e}")))?;
        }
        // ADR 0160 D5, ADR 0172 D2: the set-up diagnostics at the start of a run (no step taken yet: fresh, continued or
        // interpolated in this call), the warning-severity ones of the one list `rcfd run` shows (static rules, SV301 at the
        // settled step, SV302), as `rcfd run` shows them: a `warning` event after `start`; `info` gains `warnings` only when
        // there are any. A rule error does not refuse a headless call (it never did).
        let mut info = json!({"driver": "service", "continue_from": cont.as_ref().map(|c| c.display().to_string())});
        let mut rules = None;
        {
            let g = lock(&sim);
            if g.iteration() == 0 {
                let q = rcfd_mesh::quality::check_mesh(&g.geom.mesh);
                let all = crate::rules::setup_diagnostics(&g.case, &crate::rules::SimFacts::of(&g), &g.geom.mesh, &q);
                let w = crate::rules::warnings_json(&all);
                if w.as_array().is_some_and(|a| !a.is_empty()) {
                    info["warnings"] = w;
                }
                rules = Some(all);
            }
            // F-1851, ADR 1907: the settings that changed since the file of `continue_from` was written
            if let Some(d) = g.changed_settings().filter(|_| cont.is_some()) {
                let mut all = info["warnings"].as_array().cloned().unwrap_or_default();
                all.extend(
                    crate::rules::warnings_json(&[d])
                        .as_array()
                        .cloned()
                        .unwrap_or_default(),
                );
                info["warnings"] = Value::Array(all);
            }
        }
        let cap = self.cfg.max_steps_per_call;
        let max_steps = u_param(p, "max_steps", cap as u64)?.min(cap as u64) as usize;
        let max_elapsed = p
            .get("max_elapsed_s")
            .and_then(Value::as_f64)
            .into_iter()
            .chain(self.cfg.max_run_seconds)
            .fold(None, |a: Option<f64>, x| Some(a.map_or(x, |y| y.min(x))));
        let opts = runctl::RunOptions {
            max_steps: Some(max_steps),
            max_elapsed,
            stop_file,
            status_every: u_param(p, "status_every", 0)? as usize,
            checkpoint,
            checkpoint_every: u_param(p, "checkpoint_every", 0)? as usize,
            out_dir: out_dir.clone(),
            info,
            // `rcfd run` flags (ADR 0130); the service keeps its defaults
            store_dir: None,
            status_monitors: false,
        };
        let mut file = match &status_path {
            Some(f) => {
                if let Some(dir) = f.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                Some(std::fs::File::create(f).map_err(|e| RpcError::new(code::INTERNAL, format!("status_path: {e}")))?)
            }
            None => None,
        };
        s.ctl.stop.store(false, Ordering::SeqCst);
        s.ctl.pause.store(false, Ordering::SeqCst);
        s.set_state(RunState::Running);
        self.events
            .emit(&s.id, "started", json!({"max_steps": max_steps, "headless": true}));
        let mut events: Vec<Value> = Vec::new();
        // ADR 1434 D2: a cancelled `run_headless` ends as a stopped one
        let should_stop = || s.ctl.stop.load(Ordering::SeqCst) || rcfd_core::cancel::asked();
        let outcome = runctl::drive(&sim, &opts, &should_stop, &mut |ev: &Value| {
            if let Some(f) = file.as_mut() {
                let _ = writeln!(f, "{ev}");
            }
            if ev["event"] == "iteration" {
                let mut inner = lock(&s.inner);
                inner.log.push_back(format!(
                    "iter {:>6}  res_u {:.3e}  res_p {:.3e}",
                    ev["index"],
                    ev["res_u"].as_f64().unwrap_or(f64::NAN),
                    ev["res_p"].as_f64().unwrap_or(f64::NAN)
                ));
                while inner.log.len() > 2000 {
                    inner.log.pop_front();
                }
                drop(inner);
                self.events.emit(&s.id, "iteration", ev.clone());
            }
            events.push(ev.clone());
        });
        // the run has ended: a cancel from here on comes too late
        rcfd_core::cancel::begin_write();
        if events.len() > 60 {
            let skip = events.len() - 60;
            events.drain(1..=skip.min(events.len() - 1));
        }
        match outcome.state {
            "converged" | "finished" => {
                s.finish(&self.events, true, outcome.turbulence_runaway.as_ref());
            }
            "not_converged" => {
                s.finish(&self.events, false, outcome.turbulence_runaway.as_ref());
            }
            "step_limit" => {
                let data = json!({"steps": outcome.iterations});
                s.change(&self.events, RunState::Ready, "chunk_done", data);
            }
            "interrupted" | "time_limit" => {
                let data = json!({"reason": outcome.reason});
                s.change(&self.events, RunState::Stopped, "stopped", data);
            }
            state => s.fail(&self.events, outcome.reason.clone(), state == "diverged"),
        }
        if let Some(dir) = out_dir {
            let g = lock(&sim);
            runctl::write_results(&g, &dir).map_err(|e| RpcError::new(code::INTERNAL, e.to_string()))?;
        }
        Ok((outcome, events, rules))
    }

    /// Execute the planned tasks of `workflow.run`.
    fn workflow_run(self: &Arc<Self>, p: &Value) -> Rpc {
        let s = self.session(p)?;
        self.require_idle(&s)?;
        let with_pre = p.get("with_prerequisites").and_then(Value::as_bool).unwrap_or(true);
        let plan: Vec<String> = {
            let inner = lock(&s.inner);
            let w = inner
                .workflow
                .as_ref()
                .ok_or_else(|| RpcError::new(code::BAD_STATE, "no workflow; call workflow.create first"))?;
            match p.get("task").and_then(Value::as_str) {
                Some(t) => w.plan(t, with_pre).map_err(RpcError::params)?,
                None => {
                    let mut all: Vec<String> = Vec::new();
                    for t in w.tasks.iter().filter(|t| t.state != TaskState::Done) {
                        for id in w.plan(&t.id, true).map_err(RpcError::params)? {
                            if !all.contains(&id) {
                                all.push(id);
                            }
                        }
                    }
                    all
                }
            }
        };
        let mut results: Vec<Value> = Vec::new();
        let mut ok = true;
        // ADR 1400: the set-up diagnostics of the cases the solve tasks run, by the index of the task in `results`
        let rules = PointRules::default();
        for id in plan {
            let task = lock(&s.inner)
                .workflow
                .as_ref()
                .and_then(|w| w.task(&id).cloned())
                .ok_or_else(|| RpcError::params(format!("task '{id}' vanished")))?;
            self.events
                .emit(&s.id, "workflow_task", json!({"id": id, "state": "running"}));
            let r = self.execute_task(&s, &task, p, &|list| rules.file(results.len(), list));
            let (good, message, result) = match r {
                Ok((m, v)) => (true, m, v),
                Err((m, v)) => (false, m, v),
            };
            if let Some(w) = lock(&s.inner).workflow.as_mut() {
                // a set task changes the case under every other result
                w.finish(&id, good, message.clone(), result.clone());
                if task.kind == "set" && good {
                    w.invalidate_all();
                    if let Some(i) = w.index(&id) {
                        w.tasks[i].state = TaskState::Done;
                    }
                }
            }
            self.events.emit(
                &s.id,
                "workflow_task",
                json!({"id": id, "state": if good { "done" } else { "failed" }, "message": message}),
            );
            results.push(json!({"id": id, "ok": good, "message": message, "result": result}));
            if !good {
                ok = false;
                break;
            }
        }
        let summary = self.with_workflow(&s, |w| Ok(w.summary()))?;
        let rules = point_rules::to_json(&rules.grouped(), "tasks", &|i| results[i]["id"].clone());
        Ok(json!({"ok": ok, "ran": results, "workflow": summary, "rules": rules}))
    }

    fn execute_task(
        self: &Arc<Self>,
        s: &Arc<Session>,
        task: &Task,
        call: &Value,
        file: &dyn Fn(Vec<RuleDiagnostic>),
    ) -> Result<(String, Value), (String, Value)> {
        let sid = json!(s.id);
        let fail = |e: RpcError| (e.message.clone(), e.data.clone().unwrap_or(Value::Null));
        let tp = &task.params;
        match task.kind.as_str() {
            "check_mesh" => {
                let r = self.call("mesh.check", &json!({"session": sid})).map_err(fail)?;
                let cells = r["report"]["n_cells"].clone();
                if r["ok"] == true {
                    Ok((format!("mesh ok, {cells} cells"), json!({"report": r["report"]})))
                } else {
                    Err(("mesh failed its quality check".into(), json!({"report": r["report"]})))
                }
            }
            "validate" => {
                let r = self.call("settings.validate", &json!({"session": sid})).map_err(fail)?;
                if r["ok"] == true {
                    Ok(("settings valid".into(), Value::Null))
                } else {
                    let msgs: Vec<String> = r["diagnostics"]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .take(3)
                                .map(|d| {
                                    format!(
                                        "{}: {}",
                                        d["path"].as_str().unwrap_or(""),
                                        d["message"].as_str().unwrap_or("")
                                    )
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    Err((
                        format!("invalid set-up: {}", msgs.join("; ")),
                        json!({"diagnostics": r["diagnostics"]}),
                    ))
                }
            }
            "set" => {
                let r = self
                    .call(
                        "settings.set",
                        &json!({"session": sid, "path": tp["path"], "value": tp["value"], "_workflow": true}),
                    )
                    .map_err(fail)?;
                Ok((format!("{} = {}", tp["path"].as_str().unwrap_or(""), r["value"]), r))
            }
            "initialize" => {
                let r = self.call("run.initialize", &json!({"session": sid})).map_err(fail)?;
                Ok((format!("initialised, {} cells", r["simulation"]["cells"]), r))
            }
            "solve" => {
                let mut hp = json!({"max_steps": tp.get("max_steps").or_else(|| call.get("max_steps")).cloned().unwrap_or(Value::Null)});
                for k in [
                    "max_elapsed_s",
                    "stop_file",
                    "status_path",
                    "checkpoint",
                    "status_every",
                ] {
                    if let Some(v) = tp.get(k).or_else(|| call.get(k)) {
                        hp[k] = v.clone();
                    }
                }
                hp["session"] = sid.clone();
                if hp["max_steps"].is_null() {
                    hp.as_object_mut().map(|o| o.remove("max_steps"));
                }
                // the sim built by an earlier initialize task is continued, not rebuilt
                let (out, events, rules) = self.headless(s, &hp).map_err(fail)?;
                if let Some(list) = rules {
                    file(list);
                }
                let body =
                    json!({"outcome": out.to_json(), "last_events": events.iter().rev().take(3).collect::<Vec<_>>()});
                let msg = format!("{} after {} iterations ({})", out.state, out.iterations, out.reason);
                if matches!(out.state, "converged" | "finished") {
                    Ok((msg, body))
                } else {
                    Err((msg, body))
                }
            }
            "report" => {
                let r = self.call("reports.get", &json!({"session": sid})).map_err(fail)?;
                let mut body = json!({"reports": r["reports"]});
                if let Some(path) = tp.get("path").and_then(Value::as_str) {
                    let mut ep = json!({"session": sid, "path": path});
                    if let Some(f) = tp.get("format") {
                        ep["format"] = f.clone();
                    }
                    let e = self.call("report.export", &ep).map_err(fail)?;
                    body["file"] = e["path"].clone();
                }
                let n = r["reports"].as_array().map_or(0, Vec::len);
                Ok((format!("{n} report values"), body))
            }
            "export_vtk" => {
                let mut ep = json!({"session": sid});
                for k in ["dir", "name"] {
                    if let Some(v) = tp.get(k) {
                        ep[k] = v.clone();
                    }
                }
                let r = self.call("field.export_vtk", &ep).map_err(fail)?;
                Ok((format!("wrote {}", r["path"].as_str().unwrap_or("")), r))
            }
            other => Err((format!("unknown task kind '{other}'"), Value::Null)),
        }
    }

    fn sim(&self, s: &Session) -> Rpc<Arc<Mutex<Simulation>>> {
        lock(&s.inner)
            .sim
            .clone()
            .ok_or_else(|| RpcError::new(code::BAD_STATE, "no simulation yet; call run.initialize or run.start"))
    }

    fn require_idle(&self, s: &Session) -> Rpc<()> {
        if matches!(s.state(), RunState::Running | RunState::Paused) {
            Err(RpcError::new(code::BAD_STATE, "a run is in progress; stop it first"))
        } else {
            Ok(())
        }
    }

    fn session_create(&self, p: &Value) -> Rpc {
        let mut create_entry = json!({"op": "create", "source": {
            "toml": p.get("toml"), "settings": p.get("settings"), "path": p.get("path"),
        }});
        // `base_dir` (optional, ADR 0144): the folder that relative data paths (mesh file, lookup tables) of a `toml` or
        // `settings` case resolve against, as a case file's own folder does for `path`; inside the sandbox when there is
        // one. Without it, as before: the sandbox root, else the working folder.
        let base_dir = match p.get("base_dir").and_then(Value::as_str) {
            Some(d) => {
                create_entry["source"]["base_dir"] = json!(d);
                Some(self.sandbox_path(d)?)
            }
            None => None,
        };
        let text_base = || {
            base_dir
                .clone()
                .or_else(|| self.cfg.root.clone())
                .unwrap_or_else(|| PathBuf::from("."))
        };
        let mut case = if let Some(path) = p.get("path").and_then(Value::as_str) {
            let path = self.sandbox_path(path)?;
            // ADR 0735 Q2 (a): the file the session read, by its resolved path and the hash of its bytes
            if let Ok(bytes) = std::fs::read(&path) {
                create_entry["source"]["resolved"] =
                    json!(crate::session_journal::absolute(&path).display().to_string());
                create_entry["source"]["hash"] = json!(crate::session_journal::hash_bytes(&bytes));
            }
            Case::load_with(&path, self.cfg.root.as_deref()).map_err(RpcError::validation)?
        } else if let Some(text) = p.get("toml").and_then(Value::as_str) {
            Case::parse_toml_with(text, &text_base(), self.cfg.root.as_deref()).map_err(RpcError::validation)?
        } else if let Some(obj) = p.get("settings") {
            Case::from_json_with(obj, &text_base(), self.cfg.root.as_deref()).map_err(RpcError::validation)?
        } else {
            Case::new()
        };
        if p.get("path").is_none() {
            if let Some(b) = &base_dir {
                case.base_dir = b.clone();
            } else if let Some(root) = &self.cfg.root {
                case.base_dir = root.clone();
            }
        }
        self.check_case_paths(&case)?;
        let id = format!("s{}", self.next.fetch_add(1, Ordering::SeqCst));
        let source = crate::session_journal::source_summary(&create_entry);
        let file = self.journal_dir.get().map(|d| {
            d.join(crate::session_journal::file_name(
                &id,
                &crate::session_journal::stamp(std::time::SystemTime::now()),
            ))
        });
        let session = Arc::new(Session {
            id: id.clone(),
            source,
            file,
            inner: Mutex::new(SessionInner {
                case,
                sim: None,
                log: VecDeque::new(),
                journal: vec![create_entry],
                workflow: None,
            }),
            ctl: Arc::new(RunCtl {
                state: Mutex::new(RunState::Defined),
                cv: Condvar::new(),
                stop: AtomicBool::new(false),
                pause: AtomicBool::new(false),
            }),
            worker: Mutex::new(None),
        });
        self.write_journal_file(&session, &mut lock(&session.inner));
        lock(&self.sessions).insert(id.clone(), session);
        self.events.emit(&id, "created", json!({}));
        Ok(json!({"session": id}))
    }

    fn initialize(&self, s: &Arc<Session>) -> Rpc<()> {
        let case = lock(&s.inner).case.clone();
        self.check_case_paths(&case)?;
        // F-1359 (ADR 1439 D2): by the estimate first, so that nothing is built for a case over the limit
        if let Some(m) = crate::mesh_preview::run_over_limit(&case, self.cfg.max_cells) {
            return Err(RpcError::new(code::LIMIT, m));
        }
        let sim = Simulation::new(&case).map_err(RpcError::validation)?;
        let n = sim.geom.n_cells();
        if let Some(m) = crate::mesh_preview::over_limit(n as u64, self.cfg.max_cells) {
            return Err(RpcError::new(code::LIMIT, m));
        }
        let mut inner = lock(&s.inner);
        inner.sim = Some(Arc::new(Mutex::new(sim)));
        inner.log.push_back(format!("initialised simulation with {n} cells"));
        drop(inner);
        s.ctl.stop.store(false, Ordering::SeqCst);
        s.ctl.pause.store(false, Ordering::SeqCst);
        s.set_state(RunState::Ready);
        self.events.emit(&s.id, "initialized", json!({"cells": n}));
        Ok(())
    }

    fn status(&self, s: &Session) -> Value {
        let state = s.state();
        let mut v = json!({"session": s.id, "state": state.name()});
        if let RunState::Failed(m) | RunState::Diverged(m) = &state {
            v["error"] = json!(m);
        }
        if let RunState::Diverged(_) = &state {
            v["diverged"] = json!(true);
        }
        if let RunState::Finished { converged, runaway } = &state {
            v["converged"] = json!(converged);
            if let Some(r) = runaway {
                v["turbulence_runaway"] = r.clone();
            }
        }
        if let Some(sim) = &lock(&s.inner).sim {
            v["simulation"] = lock(sim).status_json();
        }
        v
    }

    fn wait_state(&self, s: &Session, pred: impl Fn(&RunState) -> bool, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        let mut g = lock(&s.ctl.state);
        while !pred(&g) {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            let (ng, _) = s.ctl.cv.wait_timeout(g, left).unwrap_or_else(|e| e.into_inner());
            g = ng;
        }
    }

    fn stop_worker(&self, s: &Arc<Session>, silent: bool) {
        s.ctl.stop.store(true, Ordering::SeqCst);
        s.ctl.pause.store(false, Ordering::SeqCst);
        let handle = lock(&s.worker).take();
        if let Some(h) = handle {
            let _ = h.join();
        } else if matches!(s.state(), RunState::Ready | RunState::Paused) && !silent {
            s.set_state(RunState::Stopped);
            self.events.emit(&s.id, "stopped", json!({}));
        }
    }

    fn run_start(self: &Arc<Self>, p: &Value) -> Rpc {
        let s = self.session(p)?;
        self.require_idle(&s)?;
        let max_steps = u_param(p, "max_steps", u64::MAX)?;
        if max_steps != u64::MAX && max_steps > self.cfg.max_steps_per_call as u64 {
            return Err(RpcError::new(
                code::LIMIT,
                format!(
                    "max_steps {max_steps} exceeds the limit {}",
                    self.cfg.max_steps_per_call
                ),
            ));
        }
        let limit = max_steps.min(self.cfg.max_steps_per_call as u64);
        if lock(&s.inner).sim.is_none()
            || matches!(
                s.state(),
                RunState::Finished { .. } | RunState::Stopped | RunState::Failed(_) | RunState::Diverged(_)
            )
        {
            self.initialize(&s)?;
        }
        let sim = self.sim(&s)?;
        s.ctl.stop.store(false, Ordering::SeqCst);
        s.ctl.pause.store(false, Ordering::SeqCst);
        s.set_state(RunState::Running);
        self.events.emit(&s.id, "started", json!({"max_steps": limit}));
        let (svc, sess) = (self.clone(), s.clone());
        let h = std::thread::spawn(move || svc.worker(&sess, &sim, limit));
        *lock(&s.worker) = Some(h);
        Ok(self.status(&s))
    }

    fn worker(&self, s: &Arc<Session>, sim: &Arc<Mutex<Simulation>>, limit: u64) {
        let mut taken = 0u64;
        let started = Instant::now();
        loop {
            if self
                .cfg
                .max_run_seconds
                .is_some_and(|m| started.elapsed().as_secs_f64() > m)
            {
                self.events
                    .emit(&s.id, "limit", json!({"reason": "max_run_seconds exceeded"}));
                s.change(&self.events, RunState::Stopped, "stopped", json!({}));
                return;
            }
            if s.ctl.stop.load(Ordering::SeqCst) {
                s.change(&self.events, RunState::Stopped, "stopped", json!({}));
                return;
            }
            if s.ctl.pause.load(Ordering::SeqCst) {
                if s.state() == RunState::Running {
                    s.change(&self.events, RunState::Paused, "paused", json!({}));
                }
                std::thread::sleep(Duration::from_millis(5));
                continue;
            }
            if s.state() == RunState::Paused {
                s.set_state(RunState::Running);
            }
            if taken >= limit {
                s.change(&self.events, RunState::Ready, "chunk_done", json!({"steps": taken}));
                return;
            }
            let step = {
                let mut g = lock(sim);
                if g.is_done() {
                    let converged = g.is_converged() || !g.is_steady();
                    let outlet = g.rotor_outlet();
                    let runaway = g.turbulence_runaway().cloned();
                    drop(g);
                    if let Some(f) = outlet {
                        // F-1350, ADR 1426: said at the end, as `runctl::drive` does
                        let m = f.message();
                        lock(&s.inner).log.push_back(format!("warning: {m}"));
                        self.events
                            .emit(&s.id, "warning", json!({"kind": "rotor_outlet", "message": m}));
                    }
                    s.finish(&self.events, converged, runaway.as_ref());
                    return;
                }
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| g.step())) {
                    Ok(st) => st,
                    Err(_) => {
                        drop(g);
                        s.fail(&self.events, "solver panicked".into(), false);
                        return;
                    }
                }
            };
            taken += 1;
            self.record(s, sim, &step);
            self.say_time_fallback(s, sim, step.index);
            self.say_lagging(s, sim, step.index);
            let grown = lock(sim)
                .residual_growth()
                .filter(|g| g.found_at == step.index)
                .cloned();
            if let Some(g) = grown {
                // F-1315, ADR 1387: said once, as `runctl::drive` does
                let m = g.message(false);
                lock(&s.inner).log.push_back(format!("warning: {m}"));
                self.events
                    .emit(&s.id, "warning", json!({"kind": "residual_growth", "message": m}));
            }
            let ran_away = {
                let g = lock(sim);
                let r = g.turbulence_runaway().filter(|r| r.step == step.index);
                r.filter(|_| g.turbulence_stop().is_none()).cloned()
            };
            if let Some(r) = ran_away {
                // F-1340, ADR 1415: said once, as `runctl::drive` does
                let m = r.message();
                lock(&s.inner).log.push_back(format!("warning: {m}"));
                self.events
                    .emit(&s.id, "warning", json!({"kind": "turbulence_range", "message": m}));
            }
            let off = lock(sim).take_wall_warnings();
            for w in off {
                // F-1593, ADR 1678: as `runctl::drive` does
                lock(&s.inner)
                    .log
                    .push_back(format!("warning: {}", w["message"].as_str().unwrap_or_default()));
                self.events.emit(&s.id, "warning", w);
            }
            let out = lock(sim).take_value_warning();
            if let Some(m) = out {
                // F-1652, ADR 1733: said once, as `runctl::drive` does
                lock(&s.inner).log.push_back(format!("warning: {m}"));
                self.events
                    .emit(&s.id, "warning", json!({"kind": "value_range", "message": m}));
            }
            let mode = lock(sim).pressure_mode().filter(|n| n.iteration == step.index).cloned();
            if let Some(n) = mode {
                // F-1346, ADR 1421: said once, as `runctl::drive` does
                lock(&s.inner).log.push_back(format!("warning: {}", n.message()));
                self.events.emit(&s.id, "warning", n.to_json());
            }
            // before the limit of steps is looked at (F-1357, ADR 1436 D3)
            let ended = bad_end(&lock(sim), Some(&step));
            if let Some((m, diverged)) = ended {
                s.fail(&self.events, m, diverged);
                return;
            }
        }
    }

    fn record(&self, s: &Session, sim: &Mutex<Simulation>, step: &crate::sim::StepSummary) {
        let mut body = json!({
            "index": step.index, "time": step.time, "res_u": step.res_u, "res_p": step.res_p, "continuity": step.continuity,
        });
        let lowered = {
            let mut sim = lock(sim);
            sim.add_carried(&mut body);
            sim.take_lowered_relaxations()
        };
        let line = format!(
            "{} {:>6}  res_u {:.3e}  res_p {:.3e}  continuity {:.2e}{}",
            if step.time > 0.0 { "step" } else { "iter" },
            step.index,
            step.res_u,
            step.res_p,
            step.continuity,
            crate::runctl::carried_text(&body)
        );
        let mut inner = lock(&s.inner);
        inner.log.push_back(line);
        for w in &lowered {
            let m = w["message"].as_str().unwrap_or_default();
            inner.log.push_back(format!("warning: {m}"));
        }
        while inner.log.len() > 2000 {
            inner.log.pop_front();
        }
        drop(inner);
        self.events.emit(&s.id, "iteration", body);
        for w in lowered {
            // F-1797: said once, as `runctl::drive` does
            self.events.emit(&s.id, "warning", w);
        }
    }

    /// F-1490, ADR 1619: said once, as `runctl::drive` does.
    fn say_time_fallback(&self, s: &Session, sim: &Mutex<Simulation>, step: usize) {
        let notice = lock(sim).time_fallback_notice().filter(|w| w["step"] == step).cloned();
        if let Some(w) = notice {
            let line = format!("warning: {}", w["message"].as_str().unwrap_or_default());
            lock(&s.inner).log.push_back(line);
            self.events.emit(&s.id, "warning", w);
        }
    }

    /// F-1623, ADR 1704 D7 and F-1644, ADR 1725 D4, F-1646, ADR 1727 D4: said once, as `runctl::drive` does.
    fn say_lagging(&self, s: &Session, sim: &Mutex<Simulation>, step: usize) {
        let all = lock(sim).time_notices();
        for l in all.into_iter().filter(|l| l.first_step == step) {
            lock(&s.inner).log.push_back(format!("warning: {}", l.message));
            self.events.emit(&s.id, "warning", l.warning());
        }
    }

    fn run_step(&self, p: &Value) -> Rpc {
        let s = self.session(p)?;
        self.require_idle(&s)?;
        let count = u_param(p, "count", 1)?;
        if count > self.cfg.max_steps_per_call as u64 {
            return Err(RpcError::new(
                code::LIMIT,
                format!("count {count} exceeds the limit {}", self.cfg.max_steps_per_call),
            ));
        }
        if lock(&s.inner).sim.is_none()
            || matches!(
                s.state(),
                RunState::Finished { .. } | RunState::Stopped | RunState::Failed(_) | RunState::Diverged(_)
            )
        {
            self.initialize(&s)?;
        }
        let sim = self.sim(&s)?;
        for _ in 0..count {
            let step = {
                let mut g = lock(&sim);
                if g.is_done() {
                    break;
                }
                g.step()
            };
            self.record(&s, &sim, &step);
            self.say_time_fallback(&s, &sim, step.index);
            self.say_lagging(&s, &sim, step.index);
        }
        let (done, ended, converged, runaway) = {
            let g = lock(&sim);
            let converged = g.is_converged() || !g.is_steady();
            (
                g.is_done(),
                bad_end(&g, None),
                converged,
                g.turbulence_runaway().cloned(),
            )
        };
        match ended {
            Some((m, diverged)) if done => s.fail(&self.events, m, diverged),
            _ if done => s.finish(&self.events, converged, runaway.as_ref()),
            _ => {}
        }
        Ok(self.status(&s))
    }

    /// Handle one JSON-RPC request object; returns the response (None for notifications).
    pub fn handle_request(self: &Arc<Self>, req: &Value) -> Option<Value> {
        let id = req.get("id").cloned();
        let valid = req.get("jsonrpc") == Some(&json!("2.0")) && req.get("method").and_then(Value::as_str).is_some();
        let resp = if !valid {
            Err(RpcError::new(code::INVALID_REQUEST, "not a JSON-RPC 2.0 request"))
        } else {
            self.call(
                req["method"].as_str().unwrap_or(""),
                req.get("params").unwrap_or(&Value::Null),
            )
        };
        let id = id?;
        Some(match resp {
            Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
            Err(e) => json!({"jsonrpc": "2.0", "id": id, "error": e.to_json()}),
        })
    }

    /// The reply line of a valid `monitors.get` request that finds its session, built without a `Value` for the document:
    /// `Some(bytes)` (empty for a notification), `None` for any other request or an error, which take `handle_request`
    /// (ADR 0353). The bytes are those of `handle_request`'s response printed by `to_string()` plus a newline.
    fn monitors_get_line(self: &Arc<Self>, req: &Value) -> Option<Vec<u8>> {
        if req.get("jsonrpc") != Some(&json!("2.0"))
            || req.get("method").and_then(Value::as_str) != Some("monitors.get")
        {
            return None;
        }
        let null = Value::Null;
        let p = req.get("params").unwrap_or(&null);
        let s = self.session(p).ok()?;
        let sim = self.sim(&s).ok()?;
        let Some(id) = req.get("id") else {
            return Some(Vec::new()); // a notification: no reply, as before
        };
        let (names, since) = monitors_selection(p);
        let mut out = Vec::new();
        // keys in sorted order, as `Value`'s printer does without `preserve_order`: id, jsonrpc, result
        out.extend_from_slice(b"{\"id\":");
        out.extend_from_slice(id.to_string().as_bytes());
        out.extend_from_slice(b",\"jsonrpc\":\"2.0\",\"result\":");
        lock(&sim)
            .monitors
            .write_json_filtered(&mut out, names.as_deref(), since);
        out.extend_from_slice(
            b"}
",
        );
        Some(out)
    }

    /// The reply line of one request, with its newline; `None` for a notification.
    fn reply_line(self: &Arc<Self>, req: &Value) -> Option<Vec<u8>> {
        if let Some(bytes) = self.monitors_get_line(req) {
            // the document is written straight into the reply line, without a `Value` tree (ADR 0353)
            return Some(bytes).filter(|b| !b.is_empty());
        }
        self.handle_request(req).map(|r| format!("{r}\n").into_bytes())
    }

    /// [`Service::serve_stream`] for a client that can cancel a request with the notification `$/cancelRequest {id}`
    /// (F-1281, ADR 1370): a cancelled request gets no answer. A request that waits is not started; of the running ones
    /// [`STOPPABLE`] stop, and every other counts as begun to write when it starts, so it finishes and is answered. The
    /// answers and their order are those of `serve_stream`.
    pub fn serve_stream_cancellable(
        self: &Arc<Self>,
        reader: impl std::io::Read + Send + 'static,
        mut writer: impl Write,
    ) -> std::io::Result<()> {
        let requests = Requests::read(reader, requests::SERVE);
        while let Some(request) = requests.take() {
            let request = request?;
            let reply = match &request.message {
                Ok(req) => requests.work(&request, || {
                    if !req["method"].as_str().is_some_and(|m| STOPPABLE.contains(&m)) {
                        rcfd_core::cancel::begin_write();
                    }
                    self.reply_line(req)
                }),
                Err(e) => {
                    let error = RpcError::new(code::PARSE, format!("parse error: {e}")).to_json();
                    let r = json!({"jsonrpc": "2.0", "id": null, "error": error});
                    Some(Some(format!("{r}\n").into_bytes()))
                }
            };
            if let Some(bytes) = reply.flatten() {
                writer.write_all(&bytes)?;
                writer.flush()?;
            }
        }
        Ok(())
    }

    /// Serve one connection: newline-delimited JSON-RPC requests in, responses out.
    pub fn serve_stream(self: &Arc<Self>, reader: impl std::io::Read, mut writer: impl Write) -> std::io::Result<()> {
        for line in BufReader::new(reader).lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let resp = match serde_json::from_str::<Value>(&line) {
                Ok(req) => {
                    if let Some(bytes) = self.monitors_get_line(&req) {
                        // the document is written straight into the reply line, without a `Value` tree (ADR 0353)
                        if !bytes.is_empty() {
                            writer.write_all(&bytes)?;
                            writer.flush()?;
                        }
                        continue;
                    }
                    self.handle_request(&req)
                }
                Err(e) => Some(json!({
                    "jsonrpc": "2.0", "id": null,
                    "error": RpcError::new(code::PARSE, format!("parse error: {e}")).to_json(),
                })),
            };
            if let Some(r) = resp {
                // one buffer, one write (ADR 0345 amendment 1): the same bytes as `writeln!`, not in small pieces
                let mut text = r.to_string();
                text.push('\n');
                writer.write_all(text.as_bytes())?;
                writer.flush()?;
            }
        }
        Ok(())
    }

    /// Listen on `addr` (use port 0 for an ephemeral port); one thread per connection.
    pub fn serve_tcp(self: &Arc<Self>, addr: &str) -> std::io::Result<TcpServer> {
        let listener = TcpListener::bind(addr)?;
        let local = listener.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let (svc, flag) = (self.clone(), stop.clone());
        let accept = std::thread::spawn(move || {
            for conn in listener.incoming() {
                if flag.load(Ordering::SeqCst) {
                    break;
                }
                if let Ok(stream) = conn {
                    // replies are whole lines: send them at once (ADR 0345 amendment 1)
                    let _ = stream.set_nodelay(true);
                    let svc = svc.clone();
                    std::thread::spawn(move || {
                        if let (Ok(r), Ok(end)) = (stream.try_clone(), stream.try_clone()) {
                            // the reader thread holds the socket too: shut it when the worker ends, also by a panic
                            let _end = ShutOnDrop(end);
                            let _ = svc.serve_stream_cancellable(r, stream);
                        }
                    });
                }
            }
        });
        Ok(TcpServer {
            addr: local,
            stop,
            accept: Some(accept),
        })
    }

    /// Stop every running worker (used on shutdown).
    pub fn shutdown(&self) {
        let sessions: Vec<Arc<Session>> = lock(&self.sessions).values().cloned().collect();
        for s in sessions {
            s.ctl.stop.store(true, Ordering::SeqCst);
            if let Some(h) = lock(&s.worker).take() {
                let _ = h.join();
            }
        }
    }
}

/// The methods a cancel stops while they run (F-1281, ADR 1370 D5): long, and they change nothing.
const STOPPABLE: [&str; 2] = ["mesh.check", "run.check"];

/// Shuts a connection when dropped.
struct ShutOnDrop(TcpStream);

impl Drop for ShutOnDrop {
    fn drop(&mut self) {
        let _ = self.0.shutdown(std::net::Shutdown::Both);
    }
}

/// Handle to a listening TCP service.
pub struct TcpServer {
    /// Bound address.
    pub addr: SocketAddr,
    stop: Arc<AtomicBool>,
    accept: Option<std::thread::JoinHandle<()>>,
}

impl TcpServer {
    /// Block until the server is stopped (normally never).
    pub fn wait(mut self) {
        if let Some(h) = self.accept.take() {
            let _ = h.join();
        }
    }

    /// Stop accepting connections.
    pub fn stop(mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(h) = self.accept.take() {
            let _ = h.join();
        }
    }
}

/// JSON equality with numbers compared as numbers (`1` equals `1.0`), as a case reads them back.
fn same_json(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x == y || x.as_f64().zip(y.as_f64()).is_some_and(|(x, y)| x == y),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same_json(x, y)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same_json(v, w)))
        }
        _ => a == b,
    }
}

/// The compare-and-set of `settings.set` and `settings.remove` (ADR 0736 P2): with `base_value` (the value last read at
/// `path`, `null` for absent) the value at `path` must still equal it, with `base_hash` (`case_hash` of `journal.get`)
/// the whole tree must still have it; either or both may be given. A mismatch is [`code::CONFLICT`] with the current
/// value and hash, and nothing is changed. Without either the call is as before.
fn check_base(case: &Case, path: &str, p: &Value) -> Result<(), RpcError> {
    let base_value = p.get("base_value");
    let base_hash = match p.get("base_hash") {
        None => None,
        Some(Value::String(h)) => Some(h.as_str()),
        Some(_) => {
            return Err(RpcError::params(
                "base_hash must be the case_hash string of journal.get",
            ))
        }
    };
    if base_value.is_none() && base_hash.is_none() {
        return Ok(());
    }
    let current_value = case.get(path).unwrap_or(Value::Null);
    let current_hash = format!("{:016x}", case.tree.content_hash());
    let value_ok = base_value.is_none_or(|b| same_json(b, &current_value));
    let hash_ok = base_hash.is_none_or(|h| h == current_hash);
    if value_ok && hash_ok {
        return Ok(());
    }
    let what = if value_ok {
        "the session's settings changed since case_hash was read".to_string()
    } else {
        format!("{path} changed since it was read (now {current_value})")
    };
    Err(RpcError {
        code: code::CONFLICT,
        message: format!("{what}; nothing was changed, read it again"),
        data: Some(json!({"path": path, "current_value": current_value, "current_hash": current_hash})),
    })
}

/// Methods advertised by `service.info`.
pub const METHODS: &[&str] = &[
    "service.info",
    "settings.schema",
    "session.create",
    "session.list",
    "session.close",
    "settings.get",
    "settings.set",
    "settings.remove",
    "settings.validate",
    "mesh.check",
    "mesh.partition",
    "mesh.inflate",
    "field.sample",
    "run.initialize",
    "run.start",
    "run.pause",
    "run.resume",
    "run.stop",
    "run.step",
    "run.status",
    "run.wait",
    "monitors.get",
    "particles.report",
    "reports.get",
    "report.export",
    "field.stats",
    "field.slice",
    "field.export_vtk",
    "render.png",
    "render.glb",
    "log.tail",
    "journal.get",
    "journal.replay",
    "field.grid",
    "panel.snapshot",
    "events.poll",
    "workflow.create",
    "workflow.list",
    "workflow.get",
    "workflow.run",
    "workflow.insert",
    "workflow.delete",
    "workflow.save",
    "workflow.load",
    "run.check",
    "run.headless",
    "status.read",
    "design.create_study",
    "design.create_variant",
    "design.run_map",
    "design.run_study",
    "design.evaluate",
    "design.record",
    "design.get_metrics",
    "design.compare",
    "design.propose",
    "design.list_study",
    // wave 46D (ADR 0121)
    "design.ledger_append",
    "design.ledger_query",
    "design.ledger_export",
    "design.ledger_rerun_check",
    // protocol 1.1 (F-360, ADR 0345)
    "cosim.list",
    "cosim.open",
    "cosim.describe",
    "cosim.time",
    "cosim.checkpoint",
    "cosim.restore",
    "cosim.forces",
    "cosim.advance",
];

/// One request line handed to `w` with one call (F-444, ADR 0380 D4): `writeln!` on the socket would hand it over in
/// pieces, each its own `send`. The bytes are those `writeln!` wrote.
fn write_request<W: Write>(w: &mut W, id: u64, method: &str, params: Value) -> std::io::Result<()> {
    let mut line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string();
    line.push('\n');
    w.write_all(line.as_bytes())
}

/// Minimal blocking client for the line protocol (tests, CLI, scripts).
pub struct Client {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    next: u64,
}

impl Client {
    /// Connect to a service.
    pub fn connect(addr: SocketAddr) -> std::io::Result<Client> {
        let stream = TcpStream::connect(addr)?;
        stream.set_read_timeout(Some(Duration::from_secs(120)))?;
        Ok(Client {
            reader: BufReader::new(stream.try_clone()?),
            writer: stream,
            next: 1,
        })
    }

    /// Call a method; returns the result or the RPC error.
    pub fn call(&mut self, method: &str, params: Value) -> std::result::Result<Value, RpcError> {
        let id = self.next;
        self.next += 1;
        write_request(&mut self.writer, id, method, params)
            .map_err(|e| RpcError::new(code::INTERNAL, e.to_string()))?;
        let mut line = String::new();
        self.reader
            .read_line(&mut line)
            .map_err(|e| RpcError::new(code::INTERNAL, e.to_string()))?;
        let v: Value = serde_json::from_str(&line).map_err(|e| RpcError::new(code::PARSE, e.to_string()))?;
        if let Some(e) = v.get("error") {
            return Err(RpcError {
                code: e["code"].as_i64().unwrap_or(code::INTERNAL),
                message: e["message"].as_str().unwrap_or("").into(),
                data: e.get("data").cloned(),
            });
        }
        Ok(v["result"].clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::tests_support::CAVITY_TOML;

    fn started() -> (Arc<Service>, String) {
        let svc = Service::new(ServiceConfig::default());
        let r = svc.call("session.create", &json!({"toml": CAVITY_TOML})).unwrap();
        (svc, r["session"].as_str().unwrap().to_string())
    }

    #[test]
    fn base64_matches_known_vectors() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn in_process_run_to_convergence_with_monitors_reports_and_render() {
        let (svc, id) = started();
        let r = svc.call("run.start", &json!({"session": id})).unwrap();
        assert_eq!(r["state"], "running");
        let done = svc
            .call("run.wait", &json!({"session": id, "timeout_ms": 60000}))
            .unwrap();
        assert_eq!(done["state"], "finished", "{done}");
        assert_eq!(done["converged"], true);
        let m = svc
            .call("monitors.get", &json!({"session": id, "names": ["res_u"], "since": 5}))
            .unwrap();
        let xs = m["series"]["res_u"]["x"].as_array().unwrap();
        assert!(xs[0].as_f64().unwrap() > 5.0);
        assert!(m["series"].get("res_p").is_none());
        let rep = svc.call("reports.get", &json!({"session": id})).unwrap();
        assert!(rep["reports"][0]["value"].as_f64().unwrap() < 0.0);
        let img = svc
            .call("render.png", &json!({"session": id, "field": "speed", "vectors": true}))
            .unwrap();
        assert_eq!(img["mime"], "image/png");
        assert!(img["data_base64"].as_str().unwrap().starts_with("iVBORw0KGgo"));
        let glb = svc
            .call("render.glb", &json!({"session": id, "field": "speed", "inline": true}))
            .unwrap();
        assert_eq!(glb["mime"], "model/gltf-binary");
        assert!(glb["data_base64"].as_str().unwrap().starts_with("Z2xU"));
        assert!(glb["faces"].as_u64().unwrap() > 0 && glb["max"].as_f64().unwrap() > glb["min"].as_f64().unwrap());
        assert!(svc
            .call("render.glb", &json!({"session": id, "patches": ["nope"]}))
            .is_err());
        let html = svc.call("report.export", &json!({"session": id})).unwrap();
        assert!(html["content"].as_str().unwrap().contains("<polyline"));
        let stats = svc.call("field.stats", &json!({"session": id, "name": "p"})).unwrap();
        assert!(stats["max"].as_f64().unwrap() > stats["min"].as_f64().unwrap());
        let log = svc.call("log.tail", &json!({"session": id, "lines": 3})).unwrap();
        assert_eq!(log["lines"].as_array().unwrap().len(), 3);
        svc.shutdown();
    }

    #[test]
    fn pause_resume_stop_and_state_errors() {
        let (svc, id) = started();
        svc.call(
            "settings.set",
            &json!({"session": id, "path": "solver.max_iterations", "value": 100000}),
        )
        .unwrap();
        svc.call(
            "settings.set",
            &json!({"session": id, "path": "solver.tolerance_u", "value": 1e-14}),
        )
        .unwrap();
        svc.call(
            "settings.set",
            &json!({"session": id, "path": "solver.tolerance_p", "value": 1e-14}),
        )
        .unwrap();
        svc.call("run.start", &json!({"session": id})).unwrap();
        let p = svc.call("run.pause", &json!({"session": id})).unwrap();
        assert_eq!(p["state"], "paused");
        let it1 = p["simulation"]["iteration"].as_u64().unwrap();
        std::thread::sleep(Duration::from_millis(60));
        let it2 = svc.call("run.status", &json!({"session": id})).unwrap()["simulation"]["iteration"]
            .as_u64()
            .unwrap();
        assert_eq!(it1, it2, "no progress while paused");
        let e = svc
            .call("settings.set", &json!({"session": id, "path": "mesh.nx", "value": 8}))
            .unwrap_err();
        assert_eq!(e.code, code::BAD_STATE);
        let e = svc.call("run.start", &json!({"session": id})).unwrap_err();
        assert_eq!(e.code, code::BAD_STATE);
        assert_eq!(
            svc.call("run.resume", &json!({"session": id})).unwrap()["state"],
            "running"
        );
        let s = svc.call("run.stop", &json!({"session": id})).unwrap();
        assert_eq!(s["state"], "stopped");
        let e = svc.call("run.pause", &json!({"session": id})).unwrap_err();
        assert_eq!(e.code, code::BAD_STATE);
        // settings can change again after a stop, which discards the simulation
        svc.call("settings.set", &json!({"session": id, "path": "mesh.nx", "value": 8}))
            .unwrap();
        assert_eq!(
            svc.call("run.status", &json!({"session": id})).unwrap()["state"],
            "defined"
        );
        svc.shutdown();
    }

    #[test]
    fn synchronous_steps_validation_and_limits() {
        let svc = Service::new(ServiceConfig {
            max_cells: 100,
            max_steps_per_call: 50,
            ..Default::default()
        });
        let id = svc.call("session.create", &json!({"toml": CAVITY_TOML})).unwrap()["session"]
            .as_str()
            .unwrap()
            .to_string();
        // 12x12 = 144 cells > 100
        let e = svc.call("run.step", &json!({"session": id})).unwrap_err();
        assert_eq!(e.code, code::LIMIT);
        svc.call("settings.set", &json!({"session": id, "path": "mesh.nx", "value": 8}))
            .unwrap();
        let st = svc.call("run.step", &json!({"session": id, "count": 3})).unwrap();
        assert_eq!(st["simulation"]["iteration"], 3);
        let e = svc.call("run.step", &json!({"session": id, "count": 51})).unwrap_err();
        assert_eq!(e.code, code::LIMIT);
        let e = svc
            .call(
                "settings.set",
                &json!({"session": id, "path": "solver.alpha_u", "value": 9.0}),
            )
            .unwrap_err();
        assert_eq!(e.code, code::VALIDATION);
        assert!(e.data.unwrap()["diagnostics"][0]["path"] == "solver.alpha_u");
        let e = svc
            .call("session.create", &json!({"toml": "[mesh]\nnx = \"x\"\n"}))
            .unwrap_err();
        assert_eq!(e.code, code::VALIDATION);
        assert_eq!(svc.call("nope", &json!({})).unwrap_err().code, code::METHOD_NOT_FOUND);
        assert_eq!(
            svc.call("run.status", &json!({"session": "zzz"})).unwrap_err().code,
            code::NO_SESSION
        );
        assert_eq!(
            svc.call("run.status", &json!({})).unwrap_err().code,
            code::INVALID_PARAMS
        );
    }

    #[test]
    fn sandbox_blocks_paths_outside_the_root() {
        let root = std::env::temp_dir().join(format!("rcfd_sbx_{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let svc = Service::new(ServiceConfig {
            root: Some(root.clone()),
            ..Default::default()
        });
        assert!(svc.sandbox_path("a/b.vtu").is_ok());
        assert_eq!(svc.sandbox_path("../x").unwrap_err().code, code::LIMIT);
        let outside = std::env::temp_dir().join("elsewhere.toml");
        assert_eq!(
            svc.sandbox_path(outside.to_str().unwrap()).unwrap_err().code,
            code::LIMIT
        );
        let e = svc
            .call("session.create", &json!({"path": "../../etc/passwd"}))
            .unwrap_err();
        assert_eq!(e.code, code::LIMIT);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn mesh_file_outside_sandbox_and_runtime_cap_are_enforced() {
        let root = std::env::temp_dir().join(format!("rcfd_sbx2_{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let svc = Service::new(ServiceConfig {
            root: Some(root.clone()),
            // zero cap: the worker checks `elapsed > cap` before its first step, so the cap trips on any clock and any
            // machine load; the run (tolerance 1e-14, 1e6 iterations) could never finish by itself (ADR 0068)
            max_run_seconds: Some(0.0),
            ..Default::default()
        });
        let id = svc.call("session.create", &json!({"toml": CAVITY_TOML})).unwrap()["session"]
            .as_str()
            .unwrap()
            .to_string();
        let e = svc
            .call(
                "settings.set",
                &json!({"session": id, "path": "mesh.file", "value": "../../secret.msh"}),
            )
            .unwrap_err();
        assert_eq!(e.code, code::LIMIT);
        assert_eq!(
            svc.call("settings.get", &json!({"session": id, "path": "mesh.file"}))
                .unwrap()["value"],
            ""
        );
        svc.call(
            "settings.set",
            &json!({"session": id, "path": "solver.tolerance_u", "value": 1e-14}),
        )
        .unwrap();
        svc.call(
            "settings.set",
            &json!({"session": id, "path": "solver.tolerance_p", "value": 1e-14}),
        )
        .unwrap();
        svc.call(
            "settings.set",
            &json!({"session": id, "path": "solver.max_iterations", "value": 1000000}),
        )
        .unwrap();
        svc.call("settings.set", &json!({"session": id, "path": "mesh.nx", "value": 40}))
            .unwrap();
        svc.call("settings.set", &json!({"session": id, "path": "mesh.ny", "value": 40}))
            .unwrap();
        svc.call("run.start", &json!({"session": id})).unwrap();
        let st = svc
            .call("run.wait", &json!({"session": id, "timeout_ms": 20000}))
            .unwrap();
        assert_eq!(st["state"], "stopped");
        // read every page of events (the worker emits one `iteration` event per step, so the number of events before
        // the `limit` event depends on how many steps ran) and look for the cap event and its reason. `run.wait` returns
        // as soon as the state is Stopped, and the worker emits `limit` and then `stopped` just after setting it, so on a
        // fast machine the first poll can run in between: keep polling until the `stopped` event is seen (10 s at most)
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut after = 0u64;
        let mut reasons = Vec::new();
        let mut stopped = false;
        loop {
            let ev = svc
                .call("events.poll", &json!({"after": after, "session": id, "limit": 5000}))
                .unwrap();
            let list = ev["events"].as_array().unwrap();
            if list.is_empty() {
                if stopped || Instant::now() > deadline {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
                continue;
            }
            reasons.extend(
                list.iter()
                    .filter(|e| e["kind"] == "limit")
                    .map(|e| e["data"]["reason"].as_str().unwrap_or("").to_string()),
            );
            stopped |= list.iter().any(|e| e["kind"] == "stopped");
            after = ev["next"].as_u64().unwrap();
        }
        assert!(stopped, "no `stopped` event within 10 s of the run stopping");
        assert_eq!(reasons, vec!["max_run_seconds exceeded".to_string()]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn panel_snapshot_and_field_grid() {
        let (svc, id) = started();
        svc.call("run.step", &json!({"session": id, "count": 4})).unwrap();
        let snap = svc
            .call(
                "panel.snapshot",
                &json!({"session": id, "since": 1, "field": "ux", "cols": 10, "rows": 6, "log_lines": 2}),
            )
            .unwrap();
        assert_eq!(snap["status"]["simulation"]["iteration"], 4);
        assert_eq!(snap["log"].as_array().unwrap().len(), 2);
        assert_eq!(snap["monitors"]["series"]["res_u"]["x"].as_array().unwrap().len(), 3);
        let g = &snap["grid"];
        let vals = g["values"].as_array().unwrap();
        assert_eq!(vals.len(), 60);
        assert!(vals.iter().all(|v| !v.is_null()));
        // the moving lid is the top row and carries the largest ux
        let mean = |r: &[Value]| r.iter().map(|v| v.as_f64().unwrap()).sum::<f64>() / r.len() as f64;
        assert!(mean(&vals[..10]) > mean(&vals[50..]));
        let empty = svc.call("session.create", &json!({})).unwrap()["session"]
            .as_str()
            .unwrap()
            .to_string();
        let s = svc.call("panel.snapshot", &json!({"session": empty})).unwrap();
        assert_eq!(s["status"]["state"], "defined");
        assert!(s.get("monitors").is_none());
    }

    #[test]
    fn named_entries_can_be_removed_and_replay_reproduces_it() {
        let (svc, id) = started();
        svc.call(
            "settings.set",
            &json!({"session": id, "path": "reports.m.type", "value": "volume_average"}),
        )
        .unwrap();
        svc.call(
            "settings.set",
            &json!({"session": id, "path": "reports.m.field", "value": "speed"}),
        )
        .unwrap();
        svc.call("settings.remove", &json!({"session": id, "path": "reports.m"}))
            .unwrap();
        let names = svc
            .call("settings.get", &json!({"session": id, "path": "reports"}))
            .unwrap();
        assert!(names["value"].get("m").is_none());
        assert!(names["value"].get("lid_drag").is_some());
        // removing something absent is a validation error, not a crash
        assert_eq!(
            svc.call("settings.remove", &json!({"session": id, "path": "reports.m"}))
                .unwrap_err()
                .code,
            1003
        );
        let j = svc.call("journal.get", &json!({"session": id})).unwrap();
        let r = svc.call("journal.replay", &json!({"journal": j})).unwrap();
        assert_eq!(r["matches"], true);
    }

    #[test]
    fn recorded_journal_replays_to_the_same_case_hash() {
        let (svc, id) = started();
        for (path, value) in [
            ("mesh.nx", json!(20)),
            ("solver.alpha_u", json!(0.7)),
            ("boundaries.inlet.velocity", json!("zero_gradient")),
            ("reports.m.type", json!("volume_average")),
            ("reports.m.field", json!("speed")),
        ] {
            svc.call("settings.set", &json!({"session": id, "path": path, "value": value}))
                .unwrap();
        }
        // a rejected change is not journaled
        svc.call(
            "settings.set",
            &json!({"session": id, "path": "solver.alpha_u", "value": 9.0}),
        )
        .unwrap_err();
        let j = svc.call("journal.get", &json!({"session": id})).unwrap();
        assert_eq!(j["entries"].as_array().unwrap().len(), 6);
        // through text, as a saved file would be
        let saved: Value = serde_json::from_str(&j.to_string()).unwrap();
        let r = svc.call("journal.replay", &json!({"journal": saved})).unwrap();
        assert_eq!(r["matches"], true);
        assert_eq!(r["case_hash"], j["case_hash"]);
        let other = r["session"].as_str().unwrap();
        assert_eq!(
            svc.call("settings.get", &json!({"session": other, "path": "solver.alpha_u"}))
                .unwrap()["value"],
            0.7
        );
        // a tampered journal no longer matches
        let mut bad = j.clone();
        bad["entries"][1]["value"] = json!(25);
        assert_eq!(
            svc.call("journal.replay", &json!({"journal": bad})).unwrap()["matches"],
            false
        );
    }

    #[test]
    fn mesh_check_and_validate() {
        let (svc, id) = started();
        let m = svc.call("mesh.check", &json!({"session": id})).unwrap();
        assert_eq!(m["ok"], true);
        assert_eq!(m["report"]["n_cells"], 144);
        let v = svc.call("settings.validate", &json!({"session": id})).unwrap();
        assert_eq!(v["ok"], true);
        svc.call(
            "settings.set",
            &json!({"session": id, "path": "reports.lid_drag.patch", "value": "nowhere"}),
        )
        .unwrap();
        let v = svc.call("settings.validate", &json!({"session": id})).unwrap();
        assert_eq!(v["ok"], false);
        assert_eq!(v["diagnostics"][0]["path"], "reports.lid_drag.patch");
    }

    #[test]
    fn handle_request_follows_json_rpc_rules() {
        let svc = Service::new(ServiceConfig::default());
        let r = svc
            .handle_request(&json!({"jsonrpc": "2.0", "id": 7, "method": "service.info"}))
            .unwrap();
        assert_eq!(r["id"], 7);
        assert_eq!(r["result"]["protocol"], PROTOCOL);
        assert!(svc
            .handle_request(&json!({"jsonrpc": "2.0", "method": "service.info"}))
            .is_none());
        let bad = svc.handle_request(&json!({"id": 1, "method": "x"})).unwrap();
        assert_eq!(bad["error"]["code"], code::INVALID_REQUEST);
    }

    /// A writer that counts the calls of `write`.
    #[derive(Default)]
    struct Counting {
        calls: usize,
        bytes: Vec<u8>,
    }

    impl Write for Counting {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.calls += 1;
            self.bytes.extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// ADR 0380 C1: `Client::call` hands a request to the socket with one call, and the bytes are the request's JSON and a
    /// newline.
    #[test]
    fn c1_f444_client_writes_a_request_with_one_call() {
        let forces: Vec<Value> = (0..200).map(|i| json!([i as f64 * 0.1, -1.5e-7, 3.0])).collect();
        let params = json!({"participant": "structure", "lease": 1, "dt": 0.01, "forces": forces});
        let mut w = Counting::default();
        write_request(&mut w, 42, "cosim.advance", params.clone()).unwrap();
        let expected = format!(
            "{}\n",
            json!({"jsonrpc": "2.0", "id": 42, "method": "cosim.advance", "params": params})
        );
        println!("C1: {} write call(s), {} bytes", w.calls, w.bytes.len());
        assert_eq!(w.calls, 1);
        assert_eq!(String::from_utf8(w.bytes).unwrap(), expected);
    }
}

#[cfg(test)]
mod monitors_f456;

mod case_tools;
