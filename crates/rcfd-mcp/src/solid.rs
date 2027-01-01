//! The solid case tools `solid_check` and `solid_run` (F-405, ADR 0873 D4): a solid case file (docs/solid-case-file.md)
//! loaded and built, or run through the library entry `run_solid_case_late`, inside the service's sandbox. They are not
//! service methods; the server calls the library, as `design_uq` does (ADR 0784).

use crate::policy::Access;
use crate::{obj, Tool};
use rcfd_api::case::Diagnostic;
use rcfd_api::service::{code, RpcError, Service};
use rcfd_api::solid_case::cost::{checked, Cost};
use rcfd_api::solid_case::{
    not_repeated, run_solid_case_late, CaseRun, IntermediateAnalysis, Part2Analysis, SolidAnalysis, SolidCase,
    SolidSetup,
};
use serde_json::{json, Value};
use std::path::{Component, Path, PathBuf};

/// The two tools, in the order of the list (right after `design_sobol`).
pub(crate) fn tools() -> [Tool; 2] {
    [
        Tool {
            name: "solid_check",
            description: "Check a solid case file (docs/solid-case-file.md) without solving it, as rcfd solid --check does: the file is read and its model built. Returns ok, the exit code the CLI would use (0 ok, 3 invalid), the analysis, the mesh counts and every diagnostic with its key and line.",
            access: Access::Read,
            schema: || {
                obj(
                    json!({"path": {"type": "string", "description": "the solid case file (.toml) inside the sandbox"}}),
                    &["path"],
                )
            },
        },
        Tool {
            name: "solid_run",
            description: "Run a solid case file (docs/solid-case-file.md) through the library entry run_solid_case_any, as rcfd solid does, and write its files (the .vtu, the report and any part file or table) into out_dir. Returns the JSON report of the run and the paths written; an invalid case is error 1003 with its diagnostics, a failed run -32000.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "path": {"type": "string", "description": "the solid case file (.toml) inside the sandbox"},
                        "out_dir": {"type": "string", "description": "folder of the files written, inside the sandbox (default: the case file's folder)"}
                    }),
                    &["path"],
                )
            },
        },
    ]
}

/// ADR 0873 D3: the analysis of a built case, in the order `run_solid_case_late` takes them.
fn analysis_name(setup: &SolidSetup) -> &'static str {
    if setup.growth.is_some() {
        return "growth";
    }
    if setup.layout.is_some() {
        return "layout";
    }
    if setup.reduction.is_some() {
        return "reduction";
    }
    if !setup.superelements.is_empty() {
        return "superelements";
    }
    if let Some(a) = &setup.time_random {
        return a.table();
    }
    if let Some(a) = &setup.advanced {
        return a.table();
    }
    if let Some(a) = &setup.dynamic {
        return a.table();
    }
    if let Some(a) = &setup.intermediate {
        return a.table();
    }
    if setup.nl_transient.is_some() {
        return "nonlinear_transient";
    }
    if setup.nonlinear.is_some() {
        return "nonlinear";
    }
    match setup.analysis {
        SolidAnalysis::Static(_) => "static",
        SolidAnalysis::Modal(_) => "modal",
    }
}

/// `path` with its `.` and `..` components taken out as the system does (the case's relative files, such as `../mesh.msh`,
/// are checked where they lead): [`rcfd_project::paths::parent`]. A `..` without an answer there, above the start of a
/// relative path (F-1306, ADR 1375 D2) or after a link that leads nowhere, is kept, and the sandbox refuses it.
fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => match rcfd_project::paths::parent(&out) {
                Some(p) => out = p,
                None => out.push(".."),
            },
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn err(c: i64, message: String) -> RpcError {
    RpcError {
        code: c,
        message,
        data: None,
    }
}

/// A file of the case at `key` through the sandbox (1004 naming the key), judged where the system opens it: on Windows a
/// path with a drive and no slash starts from that drive's working folder (F-1306, ADR 1375 D3).
fn in_sandbox(svc: &Service, key: &str, path: &Path) -> Result<(), RpcError> {
    let p = match svc.config().root {
        Some(_) => std::path::absolute(path).map_err(|e| {
            let m = format!(
                "{key}: path '{}' cannot be judged under the sandbox ({e})",
                path.display()
            );
            err(code::LIMIT, m)
        })?,
        None => path.to_path_buf(),
    };
    let p = lexical(&p);
    svc.sandbox_path(&p.to_string_lossy())
        .map(|_| ())
        .map_err(|e| err(e.code, format!("{key}: {}", e.message)))
}

/// A case file through the sandbox: its path, its folder and the case loaded and built (or the diagnostics).
struct Loaded {
    path: PathBuf,
    base_dir: PathBuf,
    setup: Result<SolidSetup, Vec<Diagnostic>>,
}

/// `Err` is a JSON-RPC error (the sandbox), the diagnostics of the reader and the build are in `setup`.
fn load(svc: &Service, args: &Value) -> Result<Loaded, RpcError> {
    let path = svc.sandbox_path(args["path"].as_str().unwrap_or_default())?;
    let base_dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let case = match SolidCase::load(&path) {
        Ok(c) => c,
        Err(d) => {
            return Ok(Loaded {
                path,
                base_dir,
                setup: Err(d),
            })
        }
    };
    // ADR 0873 D4: the files the case reads, before the build reads them
    let tree = case.tree.to_json();
    if tree["mesh"]["source"].as_str() == Some("file") {
        let file = tree["mesh"]["file"].as_str().unwrap_or_default();
        in_sandbox(svc, "mesh.file", &case.base_dir.join(file))?;
    }
    if let Some(parts) = tree["superelements"].as_object() {
        for (name, e) in parts {
            let file = e["file"].as_str().unwrap_or_default();
            in_sandbox(svc, &format!("superelements.{name}.file"), &case.base_dir.join(file))?;
        }
    }
    // F-1074 (ADR 1300 D10)
    for (key, file) in case.speed_history_files() {
        in_sandbox(svc, &key, &case.base_dir.join(file))?;
    }
    let setup = case.build();
    Ok(Loaded { path, base_dir, setup })
}

/// `solid_check {path}`.
pub(crate) fn check(svc: &Service, args: &Value) -> Result<Value, RpcError> {
    Ok(match load(svc, args)?.setup {
        Ok(s) => {
            let mesh = s.model.mesh();
            let mut v = json!({"ok": true, "exit_code": 0, "analysis": analysis_name(&s),
                   "mesh": {"nodes": mesh.nodes().len(), "elements": mesh.n_elements()}, "diagnostics": []});
            // F-1651 (ADR 1732 D4)
            let warnings = s.mesh_warning_texts();
            if !warnings.is_empty() {
                v["warnings"] = json!(warnings);
            }
            // ADR 1799 D4
            let notes = s.flat_face_notes();
            if !notes.is_empty() {
                v["notes"] = json!(notes);
            }
            // ADR 1779
            s.joints_to(&mut v);
            // ADR 1713 D5
            if let Some(e) = checked(&Cost::counted(&s)) {
                v["estimate"] = e;
            }
            v
        }
        Err(d) => json!({"ok": false, "exit_code": 3, "diagnostics": d}),
    })
}

fn report_of(run: &CaseRun) -> (&Value, &[PathBuf]) {
    match run {
        CaseRun::Growth(r) => (&r.report, &r.written),
        CaseRun::Layout(r) => (&r.report, &r.written),
        CaseRun::Solid(r) => (&r.report, &r.written),
        CaseRun::Superelements(r) => (&r.report, &r.written),
        CaseRun::Reduction(r) => (&r.report, &r.written),
        CaseRun::Intermediate(r) => (&r.report, &r.written),
        CaseRun::Dynamic(r) => (&r.report, &r.written),
        CaseRun::Nonlinear(r) => (&r.report, &r.written),
        CaseRun::NlTransient(r) => (&r.report, &r.written),
        CaseRun::Advanced(r) => (&r.report, &r.written),
        CaseRun::Part2(r) => (&r.report, &r.written),
        _ => (&NO_REPORT, &[]),
    }
}

/// The report of a run of a kind this code does not know (`CaseRun` is non-exhaustive).
static NO_REPORT: Value = Value::Null;

fn diagnostics_error(c: i64, what: &str, diags: Vec<Diagnostic>) -> RpcError {
    let text = diags.iter().map(|d| d.to_string()).collect::<Vec<_>>().join("; ");
    RpcError {
        code: c,
        message: format!("{what}: {text}"),
        data: Some(json!({"diagnostics": diags})),
    }
}

/// The files that the run of `args` would write (F-1458, ADR 1596 E4); none when the case is refused anyway.
pub(crate) fn outputs(svc: &Service, args: &Value) -> Vec<PathBuf> {
    let Ok(Loaded {
        base_dir,
        setup: Ok(setup),
        ..
    }) = load(svc, args)
    else {
        return Vec::new();
    };
    let out = match args.get("out_dir").and_then(Value::as_str) {
        Some(d) => match svc.sandbox_path(d) {
            Ok(d) => d,
            Err(_) => return Vec::new(),
        },
        None => base_dir,
    };
    let names = output_names(&setup).into_iter();
    names.filter(|(_, n)| !n.is_empty()).map(|(_, n)| out.join(n)).collect()
}

/// Every file a run of `setup` writes, by its case key.
fn output_names(setup: &SolidSetup) -> Vec<(&str, &str)> {
    let mut names: Vec<(&str, &str)> = vec![("output.vtu", &setup.vtu), ("output.report", &setup.report)];
    if let Some(r) = &setup.reduction {
        names.push(("reduction.file", &r.file));
    }
    if let Some(IntermediateAnalysis::Rotating { table, .. }) = &setup.intermediate {
        names.push(("rotating.table", table));
    }
    if let Some(Part2Analysis::Coriolis { table, .. }) = &setup.time_random {
        names.push(("rotating.table", table));
    }
    if let Some(m) = &setup.mode_stress {
        names.push(("mode_stress.vtu", &m.vtu));
    }
    if let Some(l) = &setup.layout {
        names.push(("output.surface", &l.surface_file));
    }
    names
}

/// `solid_run {path, out_dir?}`.
pub(crate) fn run(svc: &Service, args: &Value) -> Result<Value, RpcError> {
    let Loaded { path, base_dir, setup } = load(svc, args)?;
    let setup = setup.map_err(|d| diagnostics_error(code::VALIDATION, "the solid case is not valid", d))?;
    let out = match args.get("out_dir").and_then(Value::as_str) {
        Some(d) => svc.sandbox_path(d)?,
        None => base_dir,
    };
    // ADR 0873 D4: every file the run would write, before anything is written
    let names = output_names(&setup);
    for (key, name) in names.iter().filter(|(_, n)| !n.is_empty()) {
        in_sandbox(svc, key, &out.join(name))?;
    }
    let analysis = analysis_name(&setup);
    drop(setup);
    // ADR 1416 D1: the first change; until then a cancel ends the call and nothing is changed
    let mut no_folder = None;
    let mut before = || {
        rcfd_api::cancel::begin_write();
        std::fs::create_dir_all(&out).map_err(|e| {
            no_folder = Some(err(code::INTERNAL, format!("out_dir {}: {e}", out.display())));
            Vec::new()
        })
    };
    let run = run_solid_case_late(&path, &out, &mut before);
    if let Some(e) = no_folder {
        return Err(e);
    }
    let run = run.map_err(|d| diagnostics_error(code::INTERNAL, "the solid run failed", d))?;
    let (report, written) = report_of(&run);
    let written: Vec<String> = written.iter().map(|p| p.to_string_lossy().into_owned()).collect();
    // ADR 1868 D3: the report says what did not repeat
    let ok = not_repeated(report).is_none();
    Ok(json!({"ok": ok, "analysis": analysis, "report": report, "written": written}))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR 1375 (F-1306), L1: by itself, whatever the caller hands over.
    #[test]
    fn l1_only_the_name_of_a_folder_is_taken_away() {
        let mut met = true;
        for (given, want) in [
            ("../m", "../m"),
            ("../../m", "../../m"),
            ("../../../m", "../../../m"),
            ("../../../../m", "../../../../m"),
            ("./.././../m", "../../m"),
            ("a/../../../m", "../../m"),
            ("a/b/../../m", "m"),
            ("a/./b/../m", "a/m"),
            ("/a/b/../../m", "/m"),
            ("/a/../../../m", "/m"),
            ("/../m", "/m"),
        ] {
            let got = lexical(Path::new(given));
            let ok = got == Path::new(want);
            println!("L1 {given} -> {}: {}", got.display(), if ok { "met" } else { "MISSED" });
            met &= ok;
        }
        #[cfg(windows)]
        for (given, want) in [
            ("E:/a/../../../m", "E:/m"),
            ("E:../../m", "E:../../m"),
            ("E:a/../../../m", "E:../../m"),
        ] {
            let got = lexical(Path::new(given));
            println!("L1 {given} -> {}", got.display());
            met &= got == Path::new(want);
        }
        assert!(met, "L1");
    }
}
