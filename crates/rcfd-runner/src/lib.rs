//! Run service of the Studio (layer L2 of `docs/ui-restart-plan.md`, ADR 0123).
//!
//! One detached `rcfd-runner` process per project folder owns the runs: a queue in `runs/`, up to
//! `max_runs` concurrent `rcfd run` child processes under a thread and memory budget, pause, resume,
//! cancel and crash recovery. Clients ([`client::Client`]) and the runner talk through files only.

pub mod build;
pub mod client;
pub mod config;
pub mod mesh;
pub mod records;
pub mod runner;
pub mod site;
pub mod started_by;
pub mod store;
pub mod sys;

/// The absolute folder of a project as the solver's `--root` (F-1264, ADR 1310 D1): the solver's working folder is the run's,
/// not the runner's. The nearest folder upwards with a manifest: `rcfd-runner` without `--project` takes the current folder, which
/// may be `cases` (addendum 2); without a manifest the folder itself.
pub(crate) fn project_root(project: &std::path::Path) -> std::path::PathBuf {
    let own = rcfd_project::paths::canonicalize(project).unwrap_or_else(|_| project.to_path_buf());
    let found = own
        .ancestors()
        .find(|d| d.join(rcfd_project::project::MANIFEST).is_file())
        .map(std::path::Path::to_path_buf);
    found.unwrap_or(own)
}

/// `reason`, with how to bring the file in when a file of the case was refused for lying outside the project (ADR 1310 D4).
pub(crate) fn bring_in(reason: String) -> String {
    if !reason.contains("outside the sandbox") {
        return reason;
    }
    format!(
        "{reason}; a project run reads only files inside the project: import the mesh with import_mesh, or copy the file into \
         the project, and name it there in the case"
    )
}
