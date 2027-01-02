//! The workspace layer of a project folder (ADR 0173, registered for F-270 by ADR 0185): the commands, queries and write
//! rule that the MCP server's project tools and the Studio share, so that both reach the folder through one
//! implementation.
//!
//! [`Workspace`] is one open project with its run service and change watcher. [`Workspace::call`] runs one command or
//! query by the name of its MCP project tool (`project_info`, `list_runs`, ..., `edit_case`, `write_note`, `new_case`,
//! the mesh commands of [`meshes`], the run service's budgets of [`runner_config`] (ADR 0733), `start_run`, `wait_run`, the project trash of [`trash`] (ADR 0736), the canvas of [`view`] (ADR 0805)) with that tool's arguments and returns the tool's result
//! object ([`Answer`]); errors are
//! [`RpcError`]s with the codes of ADR 0135 ([`CONFLICT`], [`LOCK_BUSY`], [`NOT_FOUND`] and the service codes). The MCP
//! descriptors (names, schemas, access classes) stay in `rcfd-mcp`, which wraps these answers as MCP results.
//!
//! Paths are project-relative and resolved with `rcfd_project::paths::resolve_in` (refusals are error 1004); run
//! arguments must be run ids. Results stay under [`TEXT_BUDGET`] bytes of text: lists are paged, series decimated
//! (the min/max rule of the frozen GUI's monitors, ADR 0025 M3), files read in pages, and a residual set or image
//! over the budget is written under `runs/<id>/` and returned as a path. Writes of existing files use the base-hash
//! compare-and-replace of `rcfd_project::atomic::replace_if_hash` (ADR 0135 W48-15 (a)): under the file's edit lock,
//! one `.rcfd/edits.jsonl` line per accepted write ([`write`]; the Studio's save, [`save`]). New case files are created
//! without ever replacing one ([`cases`]), from the shipped [`examples`], the built-in [`templates`], text, settings or a
//! copy (`new_case`, ADR 0186). A case's mesh is checked, drawn, imported into `meshes/` and listed by [`meshes`]
//! (ADR 0187), with its mesh file confined to the project; [`inventory`] lists its regions read-only (`inspect_mesh`,
//! ADR 0938); [`recipes`] appends region steps to a mesh recipe (`define_region`, ADR 0946). Runs go through one handle on the project's run service
//! ([`runs::RunService`]), with the start plan of [`plan`] (ADR 0173 D7) when asked.
//!
//! Every accepted write, case creation, mesh import, run submission and run control request leaves one line in the
//! project journal with its command, its [`journal::Actor`] when the workspace has one ([`Workspace::with_actor`]), the
//! caller's `reason` and what changed ([`journal`], ADR 0188); [`feed::Feed`] merges the journal, the runs' events and
//! the watcher's changes into one ordered feed ([`Workspace::changes`], the `read_feed` query).
//!
//! Accepted case writes are kept as immutable [`revisions`] with the result of their validation, and `start_run` refuses a
//! case with an error-level diagnostic (F-1034, ADR 1250).
//!
//! The crate has no UI and no MCP types.

/// Moved to `rcfd-api` (ADR 0737 P4: `case.save` of the service writes the same lines); re-exported here unchanged.
pub use rcfd_api::case_text;
mod admit;
pub mod build;
pub mod cases;
mod create;
pub mod derive;
pub mod design;
pub mod duct_line;
mod edit_solid;
pub mod estimate;
mod evaluation_runs;
pub mod examples;
mod facts;
pub mod feed;
pub mod import_report;
mod init;
pub mod inventory;
pub mod journal;
pub mod layer_report;
pub mod making;
pub mod meshes;
pub mod person;
pub mod plan;
mod queries;
pub mod recipes;
pub mod revisions;
pub mod runner_config;
pub mod runs;
pub mod save;
pub mod series;
pub mod set_feature;
pub mod shape;
pub mod solid_run;
pub mod studio;
pub mod surfaces;
pub mod templates;
pub mod trash;
mod unread;
pub mod value_state;
pub mod view;
pub mod windows;
pub mod write;

use rcfd_project::{Project, ProjectError, Watcher};
use runs::RunService;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub use create::SOURCES;
pub use init::{create_project, MAX_NAME, SOLVER_VERSION};
pub use rcfd_api::service::RpcError;
/// ADR 0734 P4: the mesh hash rule of `hash_project_file`, `rcfd project hash` and the runner's `run.json` `mesh_hash`.
pub use rcfd_project::filehash;
pub use save::{save_case, SaveError, SaveForm, Saved};
pub use series::{decimate_minmax, residual_series};

/// Error code: the file changed since its base hash was read (`data.current_hash`, null when absent).
pub const CONFLICT: i64 = 1200;
/// Error code: another cooperating writer held the file's edit lock.
pub const LOCK_BUSY: i64 = 1201;
/// Error code: no such run, file, field or snapshot.
pub const NOT_FOUND: i64 = 1202;
pub(crate) const BAD_STATE: i64 = 1002;
pub(crate) const VALIDATION: i64 = 1003;
pub(crate) const REFUSED: i64 = 1004;
/// The service's 1009 `MESH_FILE`: Refine x2 of a case whose mesh is a file (`refine_case_mesh`, ADR 0737).
pub(crate) const MESH_FILE: i64 = rcfd_api::service::code::MESH_FILE;
pub(crate) const INTERNAL: i64 = -32000;
pub(crate) const PARAMS: i64 = -32602;

/// Largest result text (bytes of the JSON text) a command or query returns; ADR 0135 F8 limits a whole MCP result to
/// 40 000.
pub const TEXT_BUDGET: usize = 36_000;
/// Largest page of `read_project_file`.
pub const FILE_PAGE: usize = 32_000;
/// Longest `wait_run`.
pub const MAX_WAIT_S: f64 = 60.0;

/// The names [`Workspace::call`] answers, in the order of the MCP project tools.
pub const COMMANDS: [&str; 38] = [
    "project_info",
    "list_runs",
    "run_status",
    "read_metrics",
    "read_residuals",
    "field_summary",
    "render_field",
    "derive_picture",
    "compare_runs",
    "list_changes",
    "read_feed",
    "read_project_file",
    "hash_project_file",
    "edit_case",
    "write_note",
    "new_case",
    "check_case_mesh",
    "preview_mesh",
    "import_mesh",
    "list_meshes",
    "runner_config",
    "set_runner_config",
    "case_facts",
    "refine_case_mesh",
    "list_sites",
    "start_run",
    "pause_run",
    "resume_run",
    "cancel_run",
    "wait_run",
    "list_trash",
    "trash_run",
    "trash_results",
    "trash_case",
    "restore_trash",
    "empty_trash",
    "show_view",
    "read_view",
];

/// The answer of a command or query.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// A result object (what the MCP tool returns as `structuredContent`).
    Value(Value),
    /// A PNG image (base64) with its metadata object (`render_field` under the size budget).
    Image {
        /// The PNG file, base64-encoded.
        png_base64: String,
        /// The metadata object.
        meta: Value,
    },
}

pub(crate) fn err(code: i64, message: impl Into<String>) -> RpcError {
    RpcError {
        code,
        message: message.into(),
        data: None,
    }
}

/// A project-library error as a command error: a refused path 1004, a missing file 1202, a conflict 1200 with
/// `data.current_hash`, a busy edit lock 1201, anything else -32000.
pub fn project_error(e: ProjectError) -> RpcError {
    let code = match &e {
        ProjectError::PathRefused { .. } => REFUSED,
        ProjectError::Io { source, .. } | ProjectError::Retry { source, .. }
            if source.kind() == std::io::ErrorKind::NotFound =>
        {
            NOT_FOUND
        }
        ProjectError::Conflict { current, .. } => {
            return RpcError {
                code: CONFLICT,
                message: e.to_string(),
                data: Some(json!({"current_hash": current})),
            }
        }
        ProjectError::LockBusy { .. } => LOCK_BUSY,
        _ => INTERNAL,
    };
    err(code, e.to_string())
}

/// One open project folder: the project, its run service, the change watcher and the change feed (each made on first
/// use), and the actor its journal lines name (none unless [`Workspace::with_actor`]).
pub struct Workspace {
    project: Project,
    runs: RunService,
    watcher: Mutex<Option<Watcher>>,
    feed: Mutex<Option<feed::Feed>>,
    /// F-1422: what the windows show of a run, by snapshot.
    live: Mutex<windows::probes::Live>,
    /// F-1456: what is known of a run's case and series.
    known: Mutex<value_state::Known>,
    actor: Option<journal::Actor>,
    /// F-1458: what this server's client has read and written.
    seen: Mutex<unread::Known>,
    /// The most cells of a mesh the project tools build (F-1365, ADR 1448 D3); `usize::MAX` = no limit.
    max_cells: usize,
    /// The Studio program a tool may start (F-1521, ADR 1625 D5).
    studio: Option<PathBuf>,
    /// This server's Studio is reading the project for the first time (F-1689, ADR 1773 D8).
    opening: std::sync::atomic::AtomicBool,
    /// The server only reads the project: no picture of a mesh is made or removed (F-1596, ADR 1681 R1), and nothing of what
    /// is read is kept (F-1597, ADR 1682 D2).
    read_only: bool,
}

impl std::fmt::Debug for Workspace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Workspace").field("root", &self.project.root()).finish()
    }
}

impl Workspace {
    /// Open the project folder `dir` (a located error when it is not a project). Runs are started with the
    /// `rcfd-runner` next to the current executable or named by `RCFD_RUNNER_BIN`.
    pub fn open(dir: &Path) -> Result<Self, String> {
        let project =
            Project::open(dir).map_err(|e| format!("{} is not an rcfd project folder: {e}", dir.display()))?;
        let runs = RunService::with_default_runner(project.root());
        Ok(Workspace {
            project,
            runs,
            watcher: Mutex::new(None),
            feed: Mutex::new(None),
            live: Mutex::default(),
            known: Mutex::default(),
            actor: None,
            seen: Mutex::default(),
            max_cells: usize::MAX,
            studio: std::env::current_exe().ok().and_then(|p| studio::beside(&p)),
            opening: std::sync::atomic::AtomicBool::new(false),
            read_only: false,
        })
    }

    /// Only read the project: what a window needs and is not there is said, not made (ADR 1681 R1).
    pub fn with_read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Start runs with the runner executable `exe` instead.
    pub fn with_runner_exe(mut self, exe: impl Into<PathBuf>) -> Self {
        self.runs = RunService::new(self.project.root(), exe).with_actor(self.actor.clone());
        self
    }

    /// Name `actor` in the journal lines of this workspace's writes and runs (ADR 0188 J3).
    pub fn with_actor(mut self, actor: journal::Actor) -> Self {
        self.actor = Some(actor);
        self.runs = self.runs.with_actor(self.actor.clone());
        self
    }

    /// Refuse a mesh of more than `max_cells` cells before it is built, where its cells can be counted first (F-1365, ADR
    /// 1448 D3): `check_case_mesh`, `preview_mesh`, `edit_case`, `refine_case_mesh` and `build_mesh`. None by default.
    pub fn with_max_cells(mut self, max_cells: usize) -> Self {
        self.max_cells = max_cells;
        self
    }

    /// 1004 for a mesh of `cells` cells over the limit, `what` in front; a mesh without a count passes.
    pub(crate) fn within_limit(&self, what: &str, cells: Option<u64>) -> Result<(), RpcError> {
        match cells.and_then(|n| rcfd_api::mesh_preview::over_limit(n, self.max_cells)) {
            Some(m) => Err(err(REFUSED, format!("{what}: {m}"))),
            None => Ok(()),
        }
    }

    /// The actor of this workspace's journal lines.
    pub fn actor(&self) -> Option<&journal::Actor> {
        self.actor.as_ref()
    }

    /// The origin of a change by command `who` of this workspace.
    pub(crate) fn origin(&self, who: &str, reason: Option<String>) -> journal::Origin {
        journal::Origin::new(who, self.actor.clone(), reason)
    }

    /// Poll the change feed (made at the first call, from then on) and return its entries numbered after `since`, with
    /// the latest number (ADR 0173 "Middle layer", ADR 0188 J6).
    pub fn changes(&self, since: u64) -> Result<(Vec<feed::Change>, u64), RpcError> {
        let mut g = self.feed.lock().unwrap_or_else(|e| e.into_inner());
        if g.is_none() {
            *g = Some(feed::Feed::open(self.project.root()).map_err(project_error)?);
        }
        let f = g.as_mut().expect("made above");
        f.poll().map_err(project_error)?;
        Ok((f.since(since).0, f.cursor()))
    }

    /// Canonical project root.
    pub fn root(&self) -> &Path {
        self.project.root()
    }

    /// The open project.
    pub fn project(&self) -> &Project {
        &self.project
    }

    /// The project's run service.
    pub fn runs(&self) -> &RunService {
        &self.runs
    }

    /// Run command or query `name` (one of [`COMMANDS`]) with the arguments of its MCP project tool, which the caller
    /// has checked against that tool's input schema; `None` if `name` is not one.
    ///
    /// An answer that carries a value of a run says what became of that run (`value_state`, F-1456, ADR 1595).
    pub fn call(&self, name: &str, args: &Value) -> Option<Result<Answer, RpcError>> {
        Some(self.command(name, args)?.map(|a| self.said_answer(name, a)))
    }

    /// [`Workspace::call`] and [`Workspace::window_tool`] of the tools that only read, without `value_state`: what they
    /// answered before F-1456, for the check that nothing else has changed.
    #[doc(hidden)]
    pub fn unmarked(&self, name: &str, args: &Value) -> Option<Result<Answer, RpcError>> {
        match self.unmarked_window(name, args) {
            Some(r) => Some(r.map(Answer::Value)),
            None => self.command(name, args),
        }
    }

    fn command(&self, name: &str, args: &Value) -> Option<Result<Answer, RpcError>> {
        let value = |r: Result<Value, RpcError>| r.map(Answer::Value);
        Some(match name {
            "project_info" => value(self.project_info()),
            "list_runs" => value(self.list_runs(args)),
            "run_status" => value(self.run_status(args)),
            "read_metrics" => value(self.read_metrics(args)),
            "read_residuals" => value(self.read_residuals(args)),
            "field_summary" => value(self.field_summary(args)),
            "render_field" => self.render_field(args),
            "derive_picture" => value(self.derive_picture(args)),
            "compare_runs" => value(self.compare_runs(args)),
            "list_changes" => value(self.list_changes(args)),
            "read_feed" => value(self.read_feed_told(args)),
            "read_project_file" => value(self.read_project_file(args)),
            "hash_project_file" => value(self.hash_project_file(args)),
            "edit_case" => value(self.edit_case(args)),
            "write_note" => value(self.write_note(args)),
            "new_case" => value(self.new_case(args)),
            "check_case_mesh" => value(self.check_case_mesh(args)),
            "preview_mesh" => self.preview_mesh(args),
            "import_mesh" => value(self.import_mesh(args)),
            "list_meshes" => value(self.list_meshes(args)),
            "runner_config" => value(self.runner_config()),
            "set_runner_config" => value(self.set_runner_config(args)),
            "case_facts" => value(self.case_facts(args)),
            "refine_case_mesh" => value(self.refine_case_mesh(args)),
            "list_sites" => value(self.list_sites()),
            "start_run" => value(self.start_run(args)),
            "pause_run" | "resume_run" | "cancel_run" => value(self.control(name, args)),
            "wait_run" => value(self.wait_run(args)),
            "list_trash" => value(self.list_trash(args)),
            "trash_run" => value(self.trash_run(args)),
            "trash_results" => value(self.trash_results(args)),
            "trash_case" => value(self.trash_case(args)),
            "restore_trash" => value(self.restore_trash(args)),
            "empty_trash" => value(self.empty_trash(args)),
            // ADR 0805 (F-976): Claude's canvas
            "show_view" => value(self.show_view(args)),
            "read_view" => value(self.read_view()),
            _ => return None,
        })
    }

    /// Save a case file as the Studio's editor does ([`save::save_case_by`] on this project, with this workspace's
    /// actor).
    pub fn save_case(&self, rel: &str, base: &str, bytes: &[u8], form: SaveForm) -> Result<Saved, SaveError> {
        let origin = self.origin(save::SAVE_CASE, None);
        save::save_case_by(self.project.root(), rel, base, bytes, form, &origin)
    }

    fn rel(&self, p: &Path) -> String {
        rcfd_project::paths::rel_string(self.project.root(), p).unwrap_or_else(|| p.display().to_string())
    }

    /// A run argument: a run id whose folder holds `run.json`.
    fn run_arg(&self, args: &Value, key: &str) -> Result<(String, PathBuf), RpcError> {
        let id = str_arg(args, key);
        let dir = self.project.run_dir(id).map_err(project_error)?;
        if !dir.join("run.json").is_file() {
            return Err(err(
                NOT_FOUND,
                format!("run {id}: no such run (runs/{id}/run.json is missing)"),
            ));
        }
        Ok((id.to_string(), dir))
    }
}

pub(crate) fn u64_arg(args: &Value, k: &str) -> Option<u64> {
    args.get(k).and_then(Value::as_u64)
}

pub(crate) fn str_arg<'a>(args: &'a Value, k: &str) -> &'a str {
    args.get(k).and_then(Value::as_str).unwrap_or_default()
}

pub(crate) fn text_len(v: &Value) -> usize {
    v.to_string().len()
}
