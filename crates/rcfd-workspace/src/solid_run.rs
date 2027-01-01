//! The solid driver of a project run (F-990, ADR 0840 D2, D3): what the runner launches instead of `rcfd` for a run whose
//! `case.snapshot` is a solid case file (`rcfd_runner::mesh::solid_case`, ADR 0840 D1), with the arguments it gives
//! `rcfd run`. It solves the case with the library entry of `rcfd_api::solid_case` (the solver unchanged), writes the
//! `.vtu` and the report into `--out` as `run_solid_case_file` writes them, the displacement and stress of a static result
//! as cell fields into the run's field store (`--store-dir`), and its status stream (`--status-file`, `rcfd-status`
//! events): one `iteration` event whose `monitors` are the report's values, then `finish`. Before them a contact solve gives
//! one `solve` event per iteration, and the same as a line to standard error (ADR 1720).
//!
//! F-1472 (ADR 1605): every other analysis runs through `run_solid_case_read`, which writes the files `rcfd solid` writes.
//! When the stop file (`--stop-file`) appears, the run ends as `interrupted`, before its first file or with all of them
//! whole. F-1661 (ADR 1743 D8): a static case with contacts saves the state of its solve in `--checkpoint` and goes on from
//! `--continue-from`; for any other case the first is passed over and the second refused.
//!
//! With `--max-memory` (F-1668, ADR 1750) it does not start when the estimate is above that, and ends itself before it holds
//! more: exit code 9, state `failed`.

use rcfd_api::cancel::{self, Token};
use rcfd_api::case::Diagnostic;
use rcfd_api::runctl::exit::{INTERRUPTED, MEMORY_LIMIT, NOT_CONVERGED};
use rcfd_api::runctl::make_event;
use rcfd_api::solid_case::cost::{counting, ended, Cost, TELL_BYTES};
use rcfd_api::solid_case::memory;
use rcfd_api::solid_case::{
    cell_labels, is_plain, modal_vtu_string, not_repeated, run, run_solid_case_read, static_vtu_string, stop::on_file,
    takes_checkpoint, watching, with_checkpoint, with_labels, write_last_state, write_mass_properties, write_whole,
    Checkpoint, SolidCase, SolidOutcome, SolidRun, SolidSetup, SolveLine, AT_FLOOR,
};
use rcfd_post::solid_output::solid_fields;
use rcfd_tsstore::{Location, Precision, WriteOptions, Writer};
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

/// Exit code of a refused case or command line (ADR 0840 D2).
pub const EXIT_INVALID: i32 = 2;
/// Exit code of a failed solve or a file that could not be written.
pub const EXIT_FAIL: i32 = 1;

/// The names of the stored cell fields, in their order (ADR 0840 D2).
pub const FIELDS: [&str; 11] = [
    "ux",
    "uy",
    "uz",
    "u_magnitude",
    "von_mises",
    "sxx",
    "syy",
    "szz",
    "sxy",
    "syz",
    "szx",
];

/// The report values sent as monitors, with their place in the report.
pub const MONITORS: [(&str, &str, &str); 3] = [
    ("displacement_max_magnitude", "displacement", "max_magnitude"),
    ("von_mises_max", "stress", "von_mises_max"),
    ("element_von_mises_max", "stress", "element_von_mises_max"),
];

/// The command line the runner gives (`run <case> --case-dir <dir> ...`).
#[derive(Debug, Default)]
struct Args {
    case: Option<PathBuf>,
    case_dir: Option<PathBuf>,
    check_only: bool,
    out: Option<PathBuf>,
    status_file: Option<PathBuf>,
    store_dir: Option<PathBuf>,
    stop_file: Option<PathBuf>,
    keep: Checkpoint,
    max_memory: Option<u64>,
    refused: Vec<String>,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut a = Args::default();
    let mut it = args.iter();
    match it.next().map(String::as_str) {
        Some("run") => {}
        _ => return Err("usage: rcfd-solid-run run <case> --case-dir <dir> [options of rcfd run]".into()),
    }
    while let Some(x) = it.next() {
        let mut value = || it.next().cloned().ok_or_else(|| format!("{x} needs a value"));
        match x.as_str() {
            "--case-dir" => a.case_dir = Some(value()?.into()),
            "--out" => a.out = Some(value()?.into()),
            "--status-file" => a.status_file = Some(value()?.into()),
            "--store-dir" => a.store_dir = Some(value()?.into()),
            // accepted and not read: one solve has no step to hold between (ADR 0840, not covered)
            "--status-every" | "--threads" | "--pause-file" => {
                value()?;
            }
            "--stop-file" => a.stop_file = Some(value()?.into()),
            "--max-memory" => a.max_memory = Some(memory::size(&value()?).map_err(|m| format!("{x}: {m}"))?),
            "--check-only" => a.check_only = true,
            "--status-json" | "--quiet" | "--status-monitors" => {}
            "--checkpoint" => a.keep.file = Some(value()?.into()),
            "--continue-from" => a.keep.from = Some(value()?.into()),
            "--set" | "--max-steps" => {
                value()?;
                a.refused.push(x.clone());
            }
            s if s.starts_with("--") => return Err(format!("{s}: not an option of a solid run")),
            s if a.case.is_none() => a.case = Some(s.into()),
            s => return Err(format!("{s}: a solid run takes one case file")),
        }
    }
    if a.case.is_none() {
        return Err("a solid run takes one case file".into());
    }
    Ok(a)
}

fn diag_json(d: &[Diagnostic]) -> Value {
    json!(d
        .iter()
        .map(|x| json!({"path": x.path, "line": x.line, "message": x.message}))
        .collect::<Vec<_>>())
}

fn diag_text(d: &[Diagnostic]) -> String {
    d.iter()
        .take(3)
        .map(|x| format!("{}: {}", x.path, x.message))
        .collect::<Vec<_>>()
        .join("; ")
}

/// The parsed case of `args`: its text read from `--case-dir`'s point of view.
fn load(a: &Args) -> Result<SolidCase, Vec<Diagnostic>> {
    let case = a.case.as_ref().expect("checked by parse");
    let text = std::fs::read_to_string(case).map_err(|e| {
        vec![Diagnostic {
            path: String::new(),
            line: None,
            message: format!("cannot read {}: {e}", case.display()),
        }]
    })?;
    let dir = a
        .case_dir
        .clone()
        .or_else(|| case.parent().map(Path::to_path_buf))
        .unwrap_or_default();
    // the look at the joints comes after the refusal by the estimate (ADR 1779, amendment 1)
    SolidCase::parse_toml_in(&text, &dir).map(SolidCase::fits_later)
}

/// The status stream: one JSON line per event, appended.
struct Stream {
    file: Option<std::fs::File>,
    seq: u64,
    t0: Instant,
    /// The last event is written.
    ended: bool,
}

impl Stream {
    fn open(p: Option<&Path>) -> Stream {
        let file = p.and_then(|p| std::fs::OpenOptions::new().create(true).append(true).open(p).ok());
        Stream {
            file,
            seq: 0,
            t0: Instant::now(),
            ended: false,
        }
    }
    fn put(&mut self, kind: &str, body: Value) {
        let ev = make_event(kind, &mut self.seq, self.t0.elapsed().as_secs_f64(), body);
        if let Some(f) = &mut self.file {
            let _ = writeln!(f, "{ev}");
        }
    }
    fn finish(&mut self, code: i32, reason: &str) -> i32 {
        let state = match code {
            0 => "finished",
            c if c == i32::from(INTERRUPTED) => "interrupted",
            c if c == i32::from(NOT_CONVERGED) => "not_converged",
            _ => "failed",
        };
        self.put(
            "finish",
            json!({"state": state, "exit_code": code, "reason": reason, "ok": code == 0, "steps": 1}),
        );
        self.ended = true;
        code
    }
}

/// The stream, for the solve and for the watch of the memory.
fn lock(s: &Mutex<Stream>) -> MutexGuard<'_, Stream> {
    s.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Ends this process before it holds more than the limit of `a`, if it has one (ADR 1750 D3): `last` says it.
fn hold_limit(a: &Args, last: impl FnOnce(&str) + Send + 'static) -> Result<(), String> {
    let Some(limit) = a.max_memory else { return Ok(()) };
    counting(true);
    let end = move |held| last(&ended(held, limit));
    let lost = || eprintln!("warning: the memory of this run is no longer watched; it goes on without its limit");
    memory::watch(limit, end, lost).map_err(|m| format!("--max-memory: {m}"))
}

/// The line of a check that refuses the case with `message`.
fn refused(message: &str) -> Value {
    json!({"ok": false, "diagnostics": [{"path": "", "line": null, "message": message}]})
}

/// `rcfd-solid-run` with `args` (without the program name); returns the exit code.
pub fn main_args(args: &[String]) -> i32 {
    let a = match parse(args) {
        Ok(a) => a,
        Err(m) => {
            eprintln!("error: {m}");
            return EXIT_INVALID;
        }
    };
    if a.check_only {
        let end = |m: &str| {
            println!("{}", refused(m));
            std::process::exit(MEMORY_LIMIT.into());
        };
        if let Err(m) = hold_limit(&a, end) {
            println!("{}", refused(&m));
            return EXIT_FAIL;
        }
        let mut code = EXIT_INVALID;
        let line = match (a.refused.first(), load(&a).and_then(|c| c.build().map(|s| (c, s)))) {
            (Some(r), _) => refused(&format!("{r}: a solid case file takes no {r}")),
            (None, Ok((c, mut s))) => {
                let mut v = json!({"ok": true, "cells": s.model.mesh().n_elements()});
                // ADR 1713 D7: the runner books it
                let cost = Cost::of(&s);
                let refusal = over(&a, cost.as_ref());
                if refusal.is_none() {
                    counting(false);
                    c.joint_fits(&mut s);
                }
                let mut warnings = s.mesh_warning_texts();
                warnings.extend(close(&a, cost.as_ref()));
                if !warnings.is_empty() {
                    v["warnings"] = json!(warnings);
                }
                if let Some(m) = cost.as_ref().map(|c| c.memory_bytes).filter(|&m| m >= TELL_BYTES) {
                    v["mem_mb"] = json!(m.div_ceil(1 << 20));
                }
                if let Some(m) = refusal {
                    v = refused(&m);
                    code = MEMORY_LIMIT.into();
                }
                v
            }
            (None, Err(d)) => json!({"ok": false, "diagnostics": diag_json(&d)}),
        };
        println!("{line}");
        return if line["ok"] == true { 0 } else { code };
    }
    let s = Arc::new(Mutex::new(Stream::open(a.status_file.as_deref())));
    if let Some(r) = a.refused.first() {
        eprintln!("error: {r}: a solid case file takes no {r}");
        return lock(&s).finish(EXIT_INVALID, &format!("{r}: a solid case file takes no {r}"));
    }
    let stream = s.clone();
    let end = move |m: &str| {
        let mut s = lock(&stream);
        // a run that has just said its last word keeps it
        if !s.ended {
            eprintln!("error: {m}");
            std::process::exit(s.finish(MEMORY_LIMIT.into(), m));
        }
    };
    if let Err(m) = hold_limit(&a, end) {
        eprintln!("error: {m}");
        return lock(&s).finish(EXIT_FAIL, &m);
    }
    let token = Token::new().stops_twice();
    if let Some(stop) = a.stop_file.clone() {
        // ADR 1868 D7: who waits for the end of this run learns that it takes a pass
        let stream = s.clone();
        on_file(stop, token.clone(), move || {
            lock(&stream).put("stopping", json!({"after": "the pass in hand"}));
        });
    }
    let stream = s.clone();
    // ADR 1720 D4: every iteration of a contact solve, in the log and in the stream
    let say = move |l: &SolveLine| {
        eprintln!("{}", l.text);
        lock(&stream).put("solve", l.value.clone());
    };
    // F-1662 (ADR 1744 D9): a run in rounds that was stopped has its files, and `run` gives no answer then
    let ended = RefCell::new(None);
    let done = cancel::run(&token, || {
        let d = watching(say, || solve(&a));
        if cancel::asked() {
            let said = d.as_ref().map(|d| (d.reason.clone(), d.repeated));
            *ended.borrow_mut() = Some(said.map_err(Clone::clone));
        }
        d
    });
    let mut s = lock(&s);
    // a cancel after the first write: every file is whole, and the run still ends as cancelled
    let stopped = a.stop_file.as_ref().is_some_and(|f| f.exists());
    match done {
        Some(Err((code, m))) => {
            if code == EXIT_INVALID || code == i32::from(MEMORY_LIMIT) {
                eprintln!("error: {m}");
            }
            s.finish(code, &m)
        }
        Some(Ok(d)) if !stopped => {
            s.put(
                "iteration",
                json!({"index": 1, "time": 0.0, "monitors": Value::Object(d.monitors)}),
            );
            let code = if d.unrepeated { NOT_CONVERGED.into() } else { 0 };
            s.finish(code, &d.reason)
        }
        Some(Ok(_)) => s.finish(
            INTERRUPTED.into(),
            "stop requested while the files were written; they are whole",
        ),
        None => match (ended.take(), a.keep.file.as_ref().filter(|f| f.exists())) {
            // ADR 1868 D5: the pass in hand was the one that repeats
            (Some(Ok((reason, true))), _) => s.finish(0, &reason),
            (Some(Ok((reason, false))), _) => s.finish(INTERRUPTED.into(), &reason),
            (Some(Err((code, m))), _) => s.finish(code, &m),
            (None, Some(f)) => {
                let state = format!("the state to continue from is in {}", f.display());
                s.finish(
                    INTERRUPTED.into(),
                    &format!("stop requested; no result was written, {state}"),
                )
            }
            (None, None) => s.finish(INTERRUPTED.into(), "stop requested; nothing was written"),
        },
    }
}

/// What a solved case gives the status stream.
struct Done {
    monitors: Map<String, Value>,
    reason: String,
    /// A cycle of states that repeats.
    repeated: bool,
    /// One that does not (ADR 1868).
    unrepeated: bool,
}

/// Reads, builds, solves and writes the case of `a`; an error is the exit code and its reason.
fn solve(a: &Args) -> Result<Done, (i32, String)> {
    let invalid = |d: Vec<Diagnostic>| (EXIT_INVALID, diag_text(&d));
    let failed = |d: Vec<Diagnostic>| (EXIT_FAIL, diag_text(&d));
    let case = load(a).map_err(invalid)?;
    let setup = case.build().map_err(invalid)?;
    let out = a.out.clone().unwrap_or_else(|| PathBuf::from("."));
    if is_plain(&setup) {
        return solve_plain(a, &case, setup, &out);
    }
    let mut before = || {
        cancel::begin_write();
        std::fs::create_dir_all(&out).map_err(|e| {
            let message = format!("{}: {e}", out.display());
            vec![Diagnostic {
                path: "--out".into(),
                line: None,
                message,
            }]
        })
    };
    if a.keep.from.is_some() {
        takes_checkpoint(&setup, "--continue-from").map_err(|d| invalid(vec![d]))?;
    }
    let mut setup = setup;
    let left_out = ask_memory(a, &case, &mut setup)?;
    // ADR 1873 B1: a cycle of load states saves its state after every pass
    let keep = match takes_checkpoint(&setup, "--checkpoint") {
        Ok(()) => a.keep.clone(),
        Err(_) => Checkpoint::default(),
    };
    let r = with_checkpoint(&keep, || run_solid_case_read(&case, setup, &out, &mut before))
        .and_then(|done| done)
        .map_err(failed)?;
    let (what, report) = r.analysis();
    let mut reason = format!("{what} analysis of the solid case done");
    // a run in rounds says in its own block how it ended
    let rounds = report["analysis"].as_str().map_or(&Value::Null, |a| &report[a]);
    if rounds["ended"] == "stopped" {
        reason = format!(
            "stop requested; the files of round {} of {} are written",
            rounds["rounds"], rounds["rounds_asked"]
        );
    }
    let (passes, unrepeated) = (&report["passes"], not_repeated(report));
    if let Some(how) = unrepeated {
        if how == "stopped" {
            reason = format!("stop requested; the files of pass {} are written", passes["number"]);
        }
        let mut list = report["warnings"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str);
        if let Some(why) = list.find(|w| w.starts_with("NOT REPEATED")) {
            reason += &format!("; warning: {why}");
        }
    }
    for w in &left_out {
        reason += &format!("; warning: {w}");
    }
    reason += &floor_text(report);
    Ok(Done {
        monitors: monitors(report),
        reason,
        repeated: passes["verdict"] == "repeated",
        unrepeated: unrepeated.is_some(),
    })
}

/// Before the solve: a run above its memory limit is refused (ADR 1750 D2), one that needs more than is free says so in a line
/// (ADR 1713 D6). What the mesh of the case leaves out of its file (F-1651, ADR 1732 D4) and how the surfaces of its joints lie
/// to each other (ADR 1779), the second after the refusal, is said here and returned; the report has it too.
fn ask_memory(a: &Args, case: &SolidCase, setup: &mut SolidSetup) -> Result<Vec<String>, (i32, String)> {
    let first = setup.mesh_warning_texts();
    for w in &first {
        eprintln!("warning: {w}");
    }
    // ADR 1799 D4
    for n in setup.flat_face_notes() {
        eprintln!("note: {n}");
    }
    let cost = Cost::of(setup);
    if let Some(m) = over(a, cost.as_ref()) {
        return Err((MEMORY_LIMIT.into(), m));
    }
    counting(false);
    case.joint_fits(setup);
    let said = setup.mesh_warning_texts();
    for w in said.iter().filter(|w| !first.contains(w)) {
        eprintln!("warning: {w}");
    }
    if let Some(w) = close(a, cost.as_ref()) {
        eprintln!("warning: {w}");
    }
    if let Some(w) = cost.and_then(|c| c.warning(c.free_memory())) {
        eprintln!("warning: {w}");
    }
    Ok(said)
}

/// Why the run of `a` may not start under its memory limit (ADR 1750 D2).
fn over(a: &Args, cost: Option<&Cost>) -> Option<String> {
    cost?.refusal(a.max_memory?)
}

/// What it says when it starts though its estimate is above that limit (ADR 1764 D6).
fn close(a: &Args, cost: Option<&Cost>) -> Option<String> {
    cost?.close(a.max_memory?)
}

/// The warning of modes taken at the rounding floor, for the finish event (ADR 1607, amendment 2); empty without it.
fn floor_text(report: &Value) -> String {
    let mut list = report["warnings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str);
    list.find(|w| w.starts_with(AT_FLOOR))
        .map_or(String::new(), |w| format!("; warning: {w}"))
}

/// The values of [`MONITORS`] that `report` has.
fn monitors(report: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    for (name, group, key) in MONITORS {
        if let Some(v) = report.get(group).and_then(|g| g.get(key)) {
            out.insert(name.into(), v.clone());
        }
    }
    out
}

/// A static or a modal case; one with contacts saves its state and goes on from one as `a` says (ADR 1743 D8).
fn solve_plain(a: &Args, case: &SolidCase, setup: SolidSetup, out: &Path) -> Result<Done, (i32, String)> {
    let invalid = |d: Vec<Diagnostic>| (EXIT_INVALID, diag_text(&d));
    match (takes_checkpoint(&setup, "--continue-from"), &a.keep.from) {
        (Ok(()), _) => with_checkpoint(&a.keep, || solve_as_is(a, case, setup, out)).map_err(invalid)?,
        (Err(d), Some(_)) => Err(invalid(vec![d])),
        (Err(_), None) => solve_as_is(a, case, setup, out),
    }
}

/// The case as ADR 0840 runs it, with its file of `[mass_properties]` (ADR 1605 D1, D2).
fn solve_as_is(a: &Args, case: &SolidCase, mut setup: SolidSetup, out: &Path) -> Result<Done, (i32, String)> {
    let of_mesh = ask_memory(a, case, &mut setup)?;
    let vtu = setup.vtu.clone();
    let mut r = run(setup).map_err(|mut d| {
        // ADR 1720 D4: the last state of a contact solve without a solution, under a name that says so
        if std::fs::create_dir_all(out).is_ok() {
            write_last_state(&mut d, out, &vtu);
        }
        (EXIT_FAIL, diag_text(&d))
    })?;
    let left_out = shell_warnings(&mut r, a.store_dir.as_deref());
    for w in &left_out {
        eprintln!("warning: {w}");
    }
    cancel::begin_write();
    std::fs::create_dir_all(out).map_err(|e| (EXIT_FAIL, format!("{}: {e}", out.display())))?;
    write_mass_properties(case, &r.setup, out).map_err(|d| (EXIT_FAIL, diag_text(&d)))?;
    write_outputs(&mut r, out).map_err(|m| (EXIT_FAIL, m))?;
    // the store holds cells of volume elements: a case with shell sections has none (F-1040, ADR 1288)
    let store = a.store_dir.as_ref().filter(|_| r.setup.shell_sections.is_none());
    if let (Some(dir), SolidOutcome::Static { .. }) = (store, &r.outcome) {
        store_fields(&r, dir).map_err(|m| (EXIT_FAIL, format!("field store: {m}")))?;
    }
    let what = match &r.outcome {
        SolidOutcome::Static { .. } => "static solve",
        SolidOutcome::Modal(_) => "modal analysis",
    };
    let mut reason = format!("{what} of the solid case done");
    for w in of_mesh.iter().chain(&left_out) {
        reason += &format!("; warning: {w}");
    }
    reason += &floor_text(&r.report);
    Ok(Done {
        monitors: monitors(&r.report),
        reason,
        repeated: false,
        unrepeated: false,
    })
}

/// What this run was asked for and leaves out of a static case with shell sections (F-1040, ADR 1288 addendum 2): the field
/// store at `store` and the stress monitors. Each is added to the report's `warnings`; none for another case.
fn shell_warnings(r: &mut SolidRun, store: Option<&Path>) -> Vec<String> {
    if r.setup.shell_sections.is_none() || !matches!(r.outcome, SolidOutcome::Static { .. }) {
        return Vec::new();
    }
    let mut out = Vec::new();
    if let Some(dir) = store {
        out.push(format!(
            "--store-dir {}: no field store is written, it holds cells of volume elements and a case with shell sections has \
             none for them; the fields are in the .vtu",
            dir.display()
        ));
    }
    out.push(
        "the monitors von_mises_max and element_von_mises_max are not sent: the report of a case with shell sections has \
         shell_resultants in place of stress"
            .to_string(),
    );
    if let Value::Object(m) = &mut r.report {
        let list = m.entry("warnings").or_insert_with(|| json!([]));
        if let Some(l) = list.as_array_mut() {
            l.extend(out.iter().map(|w| json!(w)));
        }
    }
    out
}

/// The `.vtu` and the report of `r` in `dir`, as `run_solid_case_file` writes them (ADR 0438 D7).
pub fn write_outputs(r: &mut SolidRun, dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut outputs = Map::new();
    if !r.setup.vtu.is_empty() {
        let p = dir.join(&r.setup.vtu);
        let text = match &r.outcome {
            SolidOutcome::Static { result, .. } => static_vtu_string(&r.setup, result),
            SolidOutcome::Modal(m) => modal_vtu_string(&r.setup.model, m),
        }
        .and_then(|text| with_labels(&r.setup, text))
        .map_err(|e| format!("output.vtu: {e}"))?;
        write_whole(&p, &text).map_err(|e| format!("output.vtu: {}: {e}", p.display()))?;
        outputs.insert("vtu".into(), json!(p.to_string_lossy()));
        r.written.push(p);
    }
    let report = (!r.setup.report.is_empty()).then(|| dir.join(&r.setup.report));
    if let Some(p) = &report {
        outputs.insert("report".into(), json!(p.to_string_lossy()));
    }
    if let Value::Object(m) = &mut r.report {
        m.insert("outputs".into(), Value::Object(outputs));
    }
    if let Some(p) = report {
        let text = serde_json::to_string_pretty(&r.report).expect("a JSON value serialises");
        write_whole(&p, &text).map_err(|e| format!("output.report: {}: {e}", p.display()))?;
        r.written.push(p);
    }
    Ok(())
}

/// ADR 0840 D3: the cell values of a static result, in the order of [`FIELDS`], one per element; `None` for a modal
/// result.
pub fn cell_fields(r: &SolidRun) -> Result<Option<Vec<Vec<f64>>>, String> {
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        return Ok(None);
    };
    let model = &r.setup.model;
    let mesh = model.mesh();
    let f = solid_fields(model, result).map_err(|e| e.to_string())?;
    let n = mesh.n_elements();
    let mut out = vec![Vec::with_capacity(n); FIELDS.len()];
    for e in 0..n {
        let corners = element_kind_corners(mesh, e);
        let nodes = &mesh.element_nodes(e)[..corners];
        let mut u = [0.0; 3];
        for &a in nodes {
            for (c, uc) in u.iter_mut().enumerate() {
                *uc += f.displacement[3 * a + c];
            }
        }
        for uc in &mut u {
            *uc /= nodes.len() as f64;
        }
        let s: [f64; 6] = f.element_stress[6 * e..6 * e + 6].try_into().expect("6 per element");
        let mag = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt();
        let vm = rcfd_fem::recover::von_mises(&s);
        for (k, v) in [u[0], u[1], u[2], mag, vm, s[0], s[1], s[2], s[3], s[4], s[5]]
            .into_iter()
            .enumerate()
        {
            out[k].push(v);
        }
    }
    Ok(Some(out))
}

/// The number of corner nodes of element `e`.
fn element_kind_corners(mesh: &rcfd_fem::SolidMesh, e: usize) -> usize {
    mesh.element_kind(e).corners()
}

/// ADR 0840 D3: the FE mesh of `r` as a finite-volume mesh: one cell per element, its faces the kind's local faces by
/// their corner nodes, its points the corner nodes in node order; its outer faces by the surface sets (ADR 1699).
pub fn cell_mesh(r: &SolidRun) -> Result<rcfd_mesh::Mesh, String> {
    crate::surfaces::named_mesh(r.setup.model.mesh())
}

/// The field store of a static result `r` at `dir`: the mesh of [`cell_mesh`], one snapshot (step 1, time 0) of the cell
/// fields of [`cell_fields`], f64 (ADR 0840 D2), then the numbers of `cell_labels` (ADR 1771).
pub fn store_fields(r: &SolidRun, dir: &Path) -> Result<(), String> {
    let Some(values) = cell_fields(r)? else {
        return Ok(());
    };
    let mesh = cell_mesh(r)?;
    let mut w = Writer::create(dir, &mesh, WriteOptions::default()).map_err(|e| e.to_string())?;
    {
        let mut snap = w.snapshot(1, 0.0).map_err(|e| e.to_string())?;
        for (name, v) in FIELDS.iter().zip(&values) {
            let unit = if name.starts_with('u') { "m" } else { "Pa" };
            snap.field(name, unit, Location::Cell, v, Precision::F64)
                .map_err(|e| e.to_string())?;
        }
        // ADR 1771 D8: the numbers of the material, the body and the element set
        for l in cell_labels(&r.setup) {
            let v: Vec<f64> = l.values.iter().map(|&k| f64::from(k)).collect();
            snap.field(&l.name, "1", Location::Cell, &v, Precision::F64)
                .map_err(|e| e.to_string())?;
        }
        snap.commit().map_err(|e| e.to_string())?;
    }
    w.finish().map_err(|e| e.to_string())
}
