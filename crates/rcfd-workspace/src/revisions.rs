//! Case revisions (F-1034, ADR 1081 and ADR 1250): the bytes of an accepted case write kept as the immutable file
//! `.rcfd/revisions/<16 hex>`, named by the hash its journal line records (`fnv64:<16 hex>`), and beside it
//! `<16 hex>.validation.json`, the last result of `validate_case` for those bytes. `start_run` keeps and validates the
//! revision it starts and refuses it (1003) while an error-level diagnostic stands ([`Workspace::gate`]).
//!
//! A revision is never replaced, and nothing here takes one away: that is `Workspace::trash_revision`, through the
//! project trash (ADR 0736). `.rcfd/` is not watched and not read by the project's own validation.
//!
//! The gate checks the case as the run will see it, with the entries of `run_time` and `set` (F-1685, ADR 1769).
//!
//! Limit: a write of the file between the gate's reading and
//! the submission is not seen (the run's `case.snapshot` says what ran).

use crate::create::is_json_text;
use crate::{err, project_error as perr, text_len, RpcError, Workspace, TEXT_BUDGET, VALIDATION};
use rcfd_api::validate_case::{validate_as_run, Input, Report};
use rcfd_project::records::hash_bytes;
use rcfd_project::{atomic, ProjectError};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Project-relative folder of the revisions.
pub const DIR: &str = ".rcfd/revisions";
/// The error-level diagnostics a refusal's message names (its data has them all, under the text budget).
const NAMED: usize = 10;

/// The file name of revision `hash` (`fnv64:<16 hex>`); `None` for another form.
pub fn file_name(hash: &str) -> Option<&str> {
    hash.strip_prefix("fnv64:")
        .filter(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// The file name of the validation record of the revision file `name`.
pub fn record_name(name: &str) -> String {
    format!("{name}.validation.json")
}

fn path_of(root: &Path, hash: &str) -> PathBuf {
    root.join(DIR).join(hash.trim_start_matches("fnv64:"))
}

/// Keep `bytes` as a revision and return its hash. An existing revision is left as it is; one with other bytes under the
/// same hash is an error, and nothing is written.
pub fn keep(root: &Path, bytes: &[u8]) -> Result<String, ProjectError> {
    let hash = hash_bytes(bytes);
    let path = path_of(root, &hash);
    let dir = root.join(DIR);
    rcfd_api::cancel::begin_write();
    std::fs::create_dir_all(&dir).map_err(|source| ProjectError::Io {
        op: "create directory",
        path: dir,
        source,
    })?;
    match atomic::write_new(&path, bytes) {
        Ok(()) => Ok(hash),
        Err(ProjectError::Exists { .. }) => {
            if atomic::read(&path)? == bytes {
                Ok(hash)
            } else {
                Err(ProjectError::Invalid {
                    path,
                    msg: format!("this revision holds other bytes with the same hash {hash}; nothing was written"),
                })
            }
        }
        Err(e) => Err(e),
    }
}

/// Whether `bytes` are a kept revision.
pub fn is_kept(root: &Path, bytes: &[u8]) -> bool {
    let path = path_of(root, &hash_bytes(bytes));
    path.is_file() && atomic::read(&path).is_ok_and(|b| b == bytes)
}

/// The text of the kept revision `hash`; `None` when it is not kept, not whole or not UTF-8.
pub fn text(root: &Path, hash: &str) -> Option<String> {
    file_name(hash)?;
    let bytes = atomic::read(&path_of(root, hash)).ok()?;
    (hash_bytes(&bytes) == hash).then(|| String::from_utf8(bytes).ok())?
}

/// The number of diagnostics of `report` with `severity`.
fn count(report: &Report, severity: &str) -> usize {
    report.diagnostics.iter().filter(|d| d["severity"] == severity).count()
}

/// Store `report`, the check of case `rel` at revision `hash`, beside the revision (in place of the last one: the mesh a
/// case reads may have changed since).
pub fn record(root: &Path, rel: &str, hash: &str, report: &Report) -> Result<(), ProjectError> {
    record_as_run(root, rel, hash, report, &[])
}

/// [`record`] of a check made with the entries `set`, which the record names when there are any (ADR 1769 D3).
fn record_as_run(root: &Path, rel: &str, hash: &str, report: &Report, set: &[String]) -> Result<(), ProjectError> {
    let errors = count(report, "error");
    let mut v = json!({
        "revision": hash, "case": rel, "kind": report.kind, "ok": errors == 0,
        "counts": {"error": errors, "warning": count(report, "warning"), "info": count(report, "info")},
        "diagnostics": report.diagnostics,
    });
    if !set.is_empty() {
        v["set"] = json!(set);
    }
    let name = record_name(hash.trim_start_matches("fnv64:"));
    atomic::write_json(&root.join(DIR).join(name), &v)
}

/// `validate_case`'s check of the case file at `path` with the content `bytes` (`text`), its mesh and data files
/// confined to the project.
pub fn check(root: &Path, path: &Path, bytes: &[u8], text: &str, is_json: bool) -> Report {
    check_as_run(root, path, bytes, text, is_json, &[])
}

/// [`check`] of the case as a run with the entries `set` sees it (F-1685, ADR 1769 D1).
fn check_as_run(root: &Path, path: &Path, bytes: &[u8], text: &str, is_json: bool, set: &[String]) -> Report {
    with_input(root, path, bytes, text, is_json, |i| validate_as_run(i, set))
}

/// Whether the flow case `text` at `path` with the settings `settings` uses a mesh of which no unit is known (ADR 1769 D4).
pub(crate) fn unit_not_stated(root: &Path, path: &Path, text: &str, settings: &Value) -> bool {
    with_input(root, path, text.as_bytes(), text, is_json_text(text), |i| {
        rcfd_api::rotor_rules::unit_not_stated(i, settings)
    })
}

/// What `ask` says of the case at `path`, its mesh and data files confined to the project.
fn with_input<T>(
    root: &Path,
    path: &Path,
    bytes: &[u8],
    text: &str,
    is_json: bool,
    ask: impl FnOnce(&Input) -> T,
) -> T {
    let base = path.parent().unwrap_or(root);
    let confine = |key: &str, file: &str| {
        crate::meshes::resolve_mesh_file(root, base, file)
            .map(|_| ())
            .map_err(|m| crate::meshes::at_key(key, &m))
    };
    ask(&Input {
        text,
        is_json,
        solid: !is_json && rcfd_runner::mesh::solid_case(bytes, path),
        base_dir: base,
        root,
        confine: &confine,
    })
}

/// A case checked by the gate and not yet kept.
#[derive(Debug, Clone)]
pub(crate) struct Checked {
    rel: String,
    bytes: Vec<u8>,
    report: AsRun,
}

/// The check of a case with the entries `set` that it was made with (F-1685, ADR 1769).
#[derive(Debug, Clone)]
struct AsRun {
    report: Report,
    set: Vec<String>,
}

impl std::ops::Deref for AsRun {
    type Target = Report;

    fn deref(&self) -> &Report {
        &self.report
    }
}

impl Checked {
    /// Whether the gate refuses it: an error-level diagnostic stands.
    pub(crate) fn refuses(&self) -> bool {
        count(&self.report, "error") > 0
    }

    /// The error-level diagnostics: the first [`NAMED`] in words, and `data` with `diagnostics`, as many as the text budget
    /// takes.
    pub(crate) fn found(&self, mut data: Value) -> (String, Value) {
        let errors = count(&self.report, "error");
        let mut found: Vec<&Value> = self
            .report
            .diagnostics
            .iter()
            .filter(|d| d["severity"] == "error")
            .collect();
        let str_of = |v: &Value| v.as_str().unwrap_or_default().to_string();
        let mut named: Vec<String> = found
            .iter()
            .take(NAMED)
            .map(|d| {
                format!(
                    "{} at {}: {}",
                    str_of(&d["code"]),
                    str_of(&d["path"]),
                    str_of(&d["message"])
                )
            })
            .collect();
        if errors > NAMED {
            named.push(format!("and {} more", errors - NAMED));
        }
        data["diagnostics"] = json!(found);
        while !found.is_empty() && text_len(&data) > TEXT_BUDGET / 2 {
            found.pop();
            data["diagnostics"] = json!(found);
            data["diagnostics_omitted"] = json!(errors - found.len());
        }
        (named.join("; "), data)
    }
}

impl Workspace {
    /// The gate of `start_run`: keep the case file at `path` as a revision, validate it, store the result with it, and
    /// return the reply's `validation` `{revision, errors, warnings}`, or the refusal (1003) when an error-level
    /// diagnostic stands. `created`: the `new_case` result when this call made the case.
    ///
    /// The check comes first and writes nothing (F-1281, ADR 1370 D6): a cancel during it leaves the folder as it was.
    pub(crate) fn gate(&self, path: &Path, set: &[String], created: Option<&Value>) -> Result<Value, RpcError> {
        self.pass(
            &self.check_to_run(path, atomic::read(path).map_err(perr)?, set)?,
            created,
        )
    }

    /// The check of a case at `path` with the content `bytes`; writes nothing.
    pub(crate) fn check_revision(&self, path: &Path, bytes: Vec<u8>) -> Result<Checked, RpcError> {
        self.check_to_run(path, bytes, &[])
    }

    /// The first half of [`Workspace::gate`]: [`Workspace::check_revision`] of the case as a run with the entries `set`
    /// sees it (F-1685, ADR 1769 D1).
    pub(crate) fn check_to_run(&self, path: &Path, bytes: Vec<u8>, set: &[String]) -> Result<Checked, RpcError> {
        let check = |root: &Path, path: &Path, bytes: &[u8], text: &str, is_json| AsRun {
            report: check_as_run(root, path, bytes, text, is_json, set),
            set: set.to_vec(),
        };
        let rel = self.rel(path);
        let text =
            std::str::from_utf8(&bytes).map_err(|e| err(VALIDATION, format!("{rel} is not UTF-8 text ({e})")))?;
        let report = check(self.project.root(), path, &bytes, text, is_json_text(text));
        Ok(Checked { rel, bytes, report })
    }

    /// Where the case `nc`, not yet written, can be checked: its path, or `None` when the check needs a file that writing
    /// the case makes (a data file, the folder), or when the case is there already and writing it refuses.
    pub(crate) fn checkable(&self, nc: &crate::create::NewCase) -> Option<PathBuf> {
        let path = self.project.resolve(&nc.rel).ok()?;
        let there = |rel: &str| self.project.root().join(rel).is_file();
        let ready = path.parent().is_some_and(Path::is_dir) && nc.companions.iter().all(|(rel, _)| there(rel));
        (ready && std::fs::symlink_metadata(&path).is_err()).then_some(path)
    }

    /// The second half of [`Workspace::gate`]: keep the checked bytes as a revision, store the check with it, and pass or
    /// refuse.
    pub(crate) fn pass(&self, checked: &Checked, created: Option<&Value>) -> Result<Value, RpcError> {
        let Checked { rel, bytes, report } = checked;
        let record =
            |root: &Path, rel: &str, hash: &str, report: &AsRun| record_as_run(root, rel, hash, report, &report.set);
        let root = self.project.root();
        let hash = keep(root, bytes).map_err(perr)?;
        record(root, rel, &hash, report).map_err(perr)?;
        let (errors, warnings) = (count(report, "error"), count(report, "warning"));
        let summary = json!({"revision": hash, "errors": errors, "warnings": warnings});
        if errors == 0 {
            return Ok(summary);
        }
        let (named, mut data) = checked.found(summary);
        let made = match created {
            Some(c) => {
                data["created"] = c.clone();
                " (the case was made)"
            }
            None => "",
        };
        Err(RpcError {
            code: VALIDATION,
            message: format!(
                "{rel}: revision {hash}: {errors} error-level diagnostic{}; nothing was queued{made}: {}",
                if errors == 1 { "" } else { "s" },
                named
            ),
            data: Some(data),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR 1250 R2: equal bytes leave the revision's file as it is; other bytes under its name are an error.
    #[test]
    fn keep_never_replaces() {
        let root = std::env::temp_dir().join(format!("rcfd-ws-f1034-r2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let hash = keep(&root, b"a = 1\n").unwrap();
        let path = root.join(DIR).join(file_name(&hash).unwrap());
        let time = || std::fs::metadata(&path).unwrap().modified().unwrap();
        let t0 = time();
        std::thread::sleep(std::time::Duration::from_millis(50));
        let again = keep(&root, b"a = 1\n");
        let same = again.is_ok_and(|h| h == hash) && std::fs::read(&path).unwrap() == b"a = 1\n" && time() == t0;
        // a collision, made by hand: the file of these bytes' hash holds others
        std::fs::write(&path, b"other").unwrap();
        let t1 = time();
        std::thread::sleep(std::time::Duration::from_millis(50));
        let refused = keep(&root, b"a = 1\n").is_err();
        let left = std::fs::read(&path).unwrap() == b"other" && time() == t1;
        let files = std::fs::read_dir(root.join(DIR)).unwrap().count();
        let met = same && refused && left && files == 1;
        println!(
            "R2: equal bytes left as they were: {same}; a collision refused: {refused}, its file as it was: {left}; {files} file: {}",
            if met { "met" } else { "MISSED" }
        );
        let _ = std::fs::remove_dir_all(&root);
        assert!(met);
    }
}
