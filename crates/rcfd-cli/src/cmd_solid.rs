//! `rcfd solid <case.toml> [--out <dir>] [--check] [--json] [--max-memory <size>]` (F-405, ADR 0873 D1 to D3): a solid
//! case file (docs/solid-case-file.md) run through the library entry `run_solid_case_any`, which writes its files; `--check` loads
//! and builds the case without solving. Exit 3 for a case the reader or the build refuses, 1 for a run or a file that
//! failed, 2 for a usage error, 5 for a cycle of states that did not repeat (F-1812, ADR 1868), 7 for a run that `--stop-file` ended, 9 for a run that needs more than `--max-memory`
//! (F-1668, ADR 1750). F-1661 (ADR 1743 D8): `--checkpoint`, `--checkpoint-every` and `--continue-from` for a static case with
//! contacts.

use crate::{usage_error, FAIL, INVALID, OK};
use rcfd_api::cancel;
use rcfd_api::case::Diagnostic;
use rcfd_api::runctl::exit::{INTERRUPTED, MEMORY_LIMIT, NOT_CONVERGED};
use rcfd_api::solid_case::cost::{checked, counting, ended, expected, say, say_took, took, Cost};
use rcfd_api::solid_case::memory::{size, watch};
use rcfd_api::solid_case::{
    not_repeated, run_solid_case_any, run_solid_case_late, stop::on_file, takes_checkpoint, watching, with_checkpoint,
    CaseRun, Checkpoint, SolidAnalysis, SolidCase, SolidSetup, SolveLine,
};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// ADR 0873 D3: the analysis of a built case, in the order `run_solid_case_any` takes them.
pub(crate) fn analysis_name(setup: &SolidSetup) -> &'static str {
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

/// One accepted increment as the summary shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Increment {
    pub step: usize,
    pub load_factor: f64,
    pub halvings: usize,
    pub iterations: usize,
    pub inertia: Option<usize>,
    pub retried: bool,
}

/// ADR 0873 D2: the inertia field of an increment line.
fn inertia_text(inc: &Increment, opt_in: bool) -> String {
    match (opt_in, inc.inertia) {
        (false, _) => "not computed".to_string(),
        (true, Some(nu)) => nu.to_string(),
        (true, None) => "unknown".to_string(),
    }
}

/// ADR 0873 D2: the increment lines of the summary, `k` counted from 1.
pub(crate) fn increment_lines(incs: &[Increment], opt_in: bool) -> Vec<String> {
    incs.iter()
        .enumerate()
        .map(|(i, s)| {
            format!(
                "increment {}: step {}, load factor {:?}, halvings {}, iterations {}, inertia {}, retried {}",
                i + 1,
                s.step,
                s.load_factor,
                s.halvings,
                s.iterations,
                inertia_text(s, opt_in),
                s.retried
            )
        })
        .collect()
}

/// ADR 0873 D2 (the texts of ADR 0780 D3): one warning per accepted increment whose state has nu > 0, and, with the
/// opt-in, per increment whose inertia could not be determined.
pub(crate) fn warnings(incs: &[Increment], opt_in: bool) -> Vec<String> {
    if !opt_in {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (i, s) in incs.iter().enumerate() {
        let k = i + 1;
        match s.inertia {
            Some(nu) if nu > 0 => out.push(format!(
                "increment {k} (load factor {:?}): the accepted state has inertia nu = {nu} > 0, the equilibrium is not \
                 shown to be stable (ADR 0719 D2)",
                s.load_factor
            )),
            Some(_) => {}
            None => out.push(format!(
                "increment {k} (load factor {:?}): the inertia of the accepted state could not be determined (ADR 0719 D2)",
                s.load_factor
            )),
        }
    }
    out
}

/// The report and the files written of a run.
fn report_of(run: &CaseRun) -> (&Value, &[PathBuf]) {
    match run {
        CaseRun::Solid(r) => (&r.report, &r.written),
        CaseRun::Superelements(r) => (&r.report, &r.written),
        CaseRun::Reduction(r) => (&r.report, &r.written),
        CaseRun::Intermediate(r) => (&r.report, &r.written),
        CaseRun::Dynamic(r) => (&r.report, &r.written),
        CaseRun::Nonlinear(r) => (&r.report, &r.written),
        CaseRun::NlTransient(r) => (&r.report, &r.written),
        CaseRun::Advanced(r) => (&r.report, &r.written),
        CaseRun::Part2(r) => (&r.report, &r.written),
        CaseRun::Growth(r) => (&r.report, &r.written),
        CaseRun::Layout(r) => (&r.report, &r.written),
        _ => (&NO_REPORT, &[]),
    }
}

/// The report of a run of a kind this code does not know (`CaseRun` is non-exhaustive).
static NO_REPORT: Value = Value::Null;

/// The accepted increments of a nonlinear run and whether it had the opt-in of the retry (`None` for another run).
fn increments_of(run: &CaseRun) -> Option<(Vec<Increment>, bool)> {
    let CaseRun::Nonlinear(r) = run else {
        return None;
    };
    let incs = r
        .result
        .steps
        .iter()
        .map(|s| Increment {
            step: s.step,
            load_factor: s.load_factor,
            halvings: s.halvings,
            iterations: s.energies.len(),
            inertia: s.inertia,
            retried: s.retried,
        })
        .collect();
    let opt_in = r.setup.nonlinear.as_ref().is_some_and(|n| n.options.indefinite_retry);
    Some((incs, opt_in))
}

/// ADR 1771 D8: a line for each material and body of the report with its largest stress and its smallest safeties; none for
/// a report without these lists.
fn material_lines(report: &Value) -> Vec<String> {
    let place = |v: &Value| match v["position"].as_array().map(Vec::as_slice) {
        Some([x, y, z]) => format!(" at ({x}, {y}, {z})"),
        _ => String::new(),
    };
    let mut out = Vec::new();
    for (key, what) in [("materials", "material"), ("bodies", "body")] {
        for m in report[key].as_array().into_iter().flatten() {
            let name = m["name"].as_str().unwrap_or_default();
            let mut line = format!("{what} {} {name}: {} elements", m["number"], m["elements"]);
            for (key, label) in [
                ("von_mises_max", "largest von Mises stress"),
                ("rms_von_mises_max", "largest rms von Mises stress"),
            ] {
                let v = &m[key];
                if let Some(x) = v["value"].as_f64() {
                    let state = v["state"].as_str().map_or(String::new(), |s| format!(" in {s}"));
                    line += &format!(", {label} {x:.4e} Pa{}{state}", place(v));
                }
            }
            for (key, label) in [
                ("smallest_yield_safety_factor", "smallest safety against yield"),
                ("smallest_safety_factor", "smallest fatigue safety"),
            ] {
                if let Some(x) = m[key]["safety_factor"].as_f64() {
                    line += &format!(", {label} {x:.4}{}", place(&m[key]));
                }
            }
            if let Some(why) = m["not_judged"].as_str() {
                line += &format!(", not judged: {why}");
            }
            out.push(line);
        }
    }
    out
}

/// A line for each contact of the report with its force over its whole area, the closed share of that area and the largest
/// pressure of the points that are not on the outline (F-1736, ADR 1792).
fn contact_lines(report: &Value) -> Vec<String> {
    let of = |(name, c): (&String, &Value)| {
        let [mean, area, closed] = ["mean_pressure", "area", "closed_area_share"].map(|k| c[k].as_f64());
        let mut line = format!(
            "contact {name}: {:.4e} Pa as force over the whole area of {:.4e} m2, closed on {:.1} % of it",
            mean?,
            area?,
            100.0 * closed?
        );
        if let Some(p) = c["largest_pressure_inside"].as_f64() {
            line += &format!(", largest pressure off the outline {p:.4e} Pa");
        }
        if let Some(d) = c["drawn_distance_left_out"]["largest"].as_f64() {
            line += &format!(", distance of the meshes left out: up to {:.3e} m", d.abs());
        }
        Some(line)
    };
    report["contacts"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(of)
        .collect()
}

fn diagnostics_json(diags: &[Diagnostic]) -> Value {
    json!(diags)
}

fn print_diagnostics(path: &str, diags: &[Diagnostic]) {
    for d in diags {
        eprintln!("{path}: {d}");
    }
}

/// The run of `path` until it ends or the file `stop` appears; `None` for one that was stopped without a result (ADR 1743
/// D8). A run in rounds ends after its round with a result (ADR 1744 D9), a cycle after its pass (ADR 1868 D5).
fn run_until(path: &str, out: Option<&str>, stop: Option<&Path>) -> Option<Result<CaseRun, Vec<Diagnostic>>> {
    let Some(stop) = stop.map(Path::to_path_buf) else {
        return Some(run_solid_case_any(path, out.map(Path::new)));
    };
    let token = cancel::Token::new().stops_twice();
    // ADR 1868 D5, D6
    on_file(stop, token.clone(), || {
        eprintln!(
            "stop: the run ends after the pass in hand and writes it; write the stop file again to end it at once without a \
             result"
        );
    });
    let base = Path::new(path).parent().unwrap_or(Path::new(""));
    let mut before = || {
        cancel::begin_write();
        Ok(())
    };
    // work by steps that was asked to end has a result, which `run` does not hand on
    let mut result = None;
    cancel::run(&token, || {
        result = Some(run_solid_case_late(path, out.map_or(base, Path::new), &mut before));
    });
    result
}

/// Says that the run does not go on for its memory limit; the exit code.
fn over_limit(path: &str, as_json: bool, message: String) -> u8 {
    let diags = [Diagnostic {
        path: String::new(),
        line: None,
        message,
    }];
    if as_json {
        println!(
            "{}",
            json!({"ok": false, "exit_code": MEMORY_LIMIT, "diagnostics": diagnostics_json(&diags)})
        );
    } else {
        print_diagnostics(path, &diags);
    }
    MEMORY_LIMIT
}

/// Ends this process before it holds more than `limit` bytes (ADR 1750 D3, D5).
fn hold_limit(path: &str, as_json: bool, limit: u64) -> Result<(), String> {
    let path = path.to_string();
    let end = move |held| std::process::exit(over_limit(&path, as_json, ended(held, limit)).into());
    let lost = || eprintln!("warning: the memory of this run is no longer watched; it goes on without its limit");
    watch(limit, end, lost)
}

pub(crate) fn cmd_solid(args: &[String]) -> u8 {
    let begun = Instant::now();
    let mut pos: Vec<&str> = Vec::new();
    let mut out: Option<&str> = None;
    let (mut check, mut as_json) = (false, false);
    let mut keep = Checkpoint::default();
    let mut stop: Option<PathBuf> = None;
    let mut limit: Option<u64> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                let Some(v) = args.get(i + 1) else {
                    return usage_error("solid: --out needs a folder");
                };
                out = Some(v.as_str());
                i += 1;
            }
            "--checkpoint" | "--continue-from" | "--stop-file" => {
                let Some(v) = args.get(i + 1) else {
                    return usage_error(&format!("solid: {} needs a file", args[i]));
                };
                let place = match args[i].as_str() {
                    "--checkpoint" => &mut keep.file,
                    "--continue-from" => &mut keep.from,
                    _ => &mut stop,
                };
                *place = Some(v.into());
                i += 1;
            }
            "--checkpoint-every" => {
                let Some(n) = args.get(i + 1).and_then(|v| v.parse().ok()).filter(|n| *n > 0) else {
                    return usage_error("solid: --checkpoint-every needs a number of iterations, at least 1");
                };
                keep.every = Some(n);
                i += 1;
            }
            "--max-memory" => {
                let Some(v) = args.get(i + 1) else {
                    return usage_error("solid: --max-memory needs a size, like 12GB");
                };
                match size(v) {
                    Ok(n) => limit = Some(n),
                    Err(m) => return usage_error(&format!("solid: --max-memory: {m}")),
                }
                i += 1;
            }
            "--check" => check = true,
            "--json" => as_json = true,
            a if a.starts_with("--") => return usage_error(&format!("solid: unknown option '{a}'")),
            a => pos.push(a),
        }
        i += 1;
    }
    let [path] = pos[..] else {
        return usage_error("solid takes exactly one solid case file");
    };
    if keep.every.is_some() && keep.file.is_none() {
        return usage_error("solid: --checkpoint-every goes with --checkpoint");
    }
    // ADR 1750 D3: from here on, since the count of a large case takes memory too
    counting(true);
    if let Some(Err(m)) = limit.map(|n| hold_limit(path, as_json, n)) {
        eprintln!("error: --max-memory: {m}");
        return FAIL;
    }
    // D1 step 1: an invalid case is exit 3
    let built = SolidCase::load(path)
        .map(SolidCase::fits_later)
        .and_then(|case| case.build().map(|s| (case, s)));
    let (case, mut setup) = match built {
        Ok(s) => s,
        Err(diags) => {
            if as_json {
                println!(
                    "{}",
                    json!({"ok": false, "exit_code": INVALID, "diagnostics": diagnostics_json(&diags)})
                );
            } else {
                print_diagnostics(path, &diags);
            }
            return INVALID;
        }
    };
    let analysis = analysis_name(&setup);
    let options = [
        ("--checkpoint", keep.file.is_some()),
        ("--continue-from", keep.from.is_some()),
        ("--checkpoint-every", keep.every.is_some()),
    ];
    let mut given = options.iter().filter(|o| o.1);
    if let Some(d) = given.find_map(|o| takes_checkpoint(&setup, o.0).err()) {
        eprintln!("error: {}: {}", d.path, d.message);
        return crate::USAGE_ERR;
    }
    let mesh = setup.model.mesh();
    let (nodes, elements) = (mesh.nodes().len(), mesh.n_elements());
    // ADR 1799 D2, D4
    let (hints, notes) = (setup.flat_face_hints(), setup.flat_face_notes());
    for n in &notes {
        eprintln!("note: {n}");
    }
    // D1 step 2: --check solves nothing and writes nothing
    let cost = Cost::counted(&setup);
    if let Some(m) = limit.and_then(|n| cost.as_ref().ok()?.refusal(n)) {
        return over_limit(path, as_json, m);
    }
    counting(false);
    case.joint_fits(&mut setup);
    // F-1651 (ADR 1732 D4)
    let left_out = setup.mesh_warning_texts();
    let joints = setup.joints().to_vec();
    drop(setup);
    // ADR 1764 D6
    let close = limit.and_then(|n| cost.as_ref().ok()?.close(n));
    if let Some(m) = &close {
        eprintln!("warning: --max-memory: {m}");
    }
    if check {
        let mut v = json!({"ok": true, "exit_code": OK, "analysis": analysis,
                           "mesh": {"nodes": nodes, "elements": elements}, "diagnostics": []});
        let estimate = checked(&cost);
        if as_json {
            if let Some(e) = estimate {
                v["estimate"] = e;
            }
            // ADR 1779
            for j in &joints {
                v[j.table][&j.name] = j.json();
            }
            let warnings: Vec<_> = left_out.iter().chain(&close).collect();
            if !warnings.is_empty() {
                v["warnings"] = json!(warnings);
            }
            if !notes.is_empty() {
                v["notes"] = json!(notes);
            }
            println!("{v}");
        } else {
            println!("{path}: ok ({analysis}, {nodes} nodes, {elements} elements)");
            for j in &joints {
                println!("{}", j.line());
            }
            for w in &left_out {
                eprintln!("warning: {w}");
            }
            if let Some(e) = estimate {
                println!("{}", say(&e));
                if let Some(w) = e["warning"].as_str() {
                    eprintln!("warning: {w}");
                }
            }
        }
        return OK;
    }
    for h in &hints {
        eprintln!("warning: {h}");
    }
    // ADR 1713 D5: before the solve
    match (&cost, limit) {
        (Ok(c), _) => {
            if let Some(w) = c.warning(c.free_memory()) {
                eprintln!("warning: {w}");
            }
        }
        // ADR 1764 D1
        (Err(why), Some(_)) => eprintln!(
            "warning: --max-memory: the memory of this run is not known before it: {why}; it starts and ends itself before it \
             passes its limit"
        ),
        (Err(_), None) => {}
    }
    // D1 step 3: the library entry writes the files; a failure of the run or of a file is exit 1
    if let Some(dir) = out {
        if let Err(e) = std::fs::create_dir_all(dir) {
            eprintln!("error: --out {dir}: {e}");
            return FAIL;
        }
    }
    // ADR 1720 D4: a contact solve says every iteration
    let before = expected(&cost);
    eprintln!("expected: {}", say(&before));
    let say = |l: &SolveLine| eprintln!("{}", l.text);
    let work = || run_until(path, out, stop.as_deref());
    let run = match watching(say, || with_checkpoint(&keep, work)) {
        Ok(None) => {
            let m = "stopped by the stop file; no result was written";
            if as_json {
                println!("{}", json!({"ok": false, "exit_code": INTERRUPTED, "stopped": true}));
            }
            eprintln!("{path}: {m}");
            return INTERRUPTED;
        }
        Ok(Some(Ok(r))) => r,
        Ok(Some(Err(diags))) | Err(diags) => {
            if as_json {
                println!(
                    "{}",
                    json!({"ok": false, "exit_code": FAIL, "diagnostics": diagnostics_json(&diags)})
                );
            } else {
                print_diagnostics(path, &diags);
            }
            return FAIL;
        }
    };
    let (report, written) = report_of(&run);
    let (lines, warns) = match increments_of(&run) {
        Some((incs, opt_in)) => {
            let mut all = warnings(&incs, opt_in);
            all.extend(left_out);
            (increment_lines(&incs, opt_in), all)
        }
        // F-1040 (ADR 1288 addendum 2): the warnings of a report with shell sections
        None => {
            let list = report["warnings"].as_array().into_iter().flatten();
            let texts = list.filter_map(serde_json::Value::as_str).map(String::from);
            (Vec::new(), texts.collect())
        }
    };
    let written: Vec<String> = written.iter().map(|p| p.to_string_lossy().into_owned()).collect();
    let unrepeated = not_repeated(report);
    let stopped = match &run {
        CaseRun::Growth(r) => r.stopped,
        CaseRun::Layout(r) => r.stopped,
        _ => unrepeated == Some("stopped"),
    };
    let code = match unrepeated {
        _ if stopped => INTERRUPTED,
        Some(_) => NOT_CONVERGED,
        None => OK,
    };
    let cost = took(before, begun.elapsed().as_secs_f64());
    eprintln!("took: {}", say_took(&cost));
    if as_json {
        let mut v = json!({"ok": code == OK, "exit_code": code, "analysis": analysis, "report": report,
                           "written": written, "warnings": warns, "cost": cost});
        if stopped {
            v["stopped"] = json!(true);
        }
        println!("{v}");
    } else {
        println!("{path}: {analysis} ({nodes} nodes, {elements} elements)");
        for l in &lines {
            println!("{l}");
        }
        for l in material_lines(report).into_iter().chain(contact_lines(report)) {
            println!("{l}");
        }
        for w in &written {
            println!("wrote {w}");
        }
        for w in &warns {
            eprintln!("warning: {w}");
        }
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(load_factor: f64, inertia: Option<usize>) -> Increment {
        Increment {
            step: 1,
            load_factor,
            halvings: 0,
            iterations: 2,
            inertia,
            retried: false,
        }
    }

    /// W1 (ADR 0873, from ADR 0780 W1): the warnings and the inertia field of records with inertia 0, 1, 21 and none.
    #[test]
    fn w1_warnings_and_inertia_fields() {
        let incs = [
            rec(0.25, Some(0)),
            rec(0.5, Some(1)),
            rec(0.75, Some(21)),
            rec(1.0, None),
        ];
        let w = warnings(&incs, true);
        assert_eq!(
            w,
            [
                "increment 2 (load factor 0.5): the accepted state has inertia nu = 1 > 0, the equilibrium is not shown \
                 to be stable (ADR 0719 D2)",
                "increment 3 (load factor 0.75): the accepted state has inertia nu = 21 > 0, the equilibrium is not \
                 shown to be stable (ADR 0719 D2)",
                "increment 4 (load factor 1.0): the inertia of the accepted state could not be determined (ADR 0719 D2)",
            ]
        );
        assert!(warnings(&incs, false).is_empty(), "no warning without the opt-in");
        let fields = |opt_in: bool| -> Vec<String> {
            increment_lines(&incs, opt_in)
                .iter()
                .map(|l| {
                    l.split(", inertia ")
                        .nth(1)
                        .unwrap()
                        .split(", retried")
                        .next()
                        .unwrap()
                        .to_string()
                })
                .collect()
        };
        assert_eq!(fields(true), ["0", "1", "21", "unknown"]);
        assert_eq!(fields(false), ["not computed"; 4]);
        assert_eq!(
            increment_lines(&incs[..1], false)[0],
            "increment 1: step 1, load factor 0.25, halvings 0, iterations 2, inertia not computed, retried false"
        );
    }
}
