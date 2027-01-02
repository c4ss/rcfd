//! Wave 19C command line additions (ADR 0031): `rcfd restart`, `rcfd check`, the `--set` /
//! `--restart-from` / `--print-settings` options of `rcfd run`, setup rules and chained runs.

use super::{flag, opt, parse_opt, positionals, usage_error, BAD_MESH, FAIL, INVALID, OK, USAGE_ERR};
use rcfd_api::case::Case;
use rcfd_api::chain::{self, SetError};
use rcfd_api::rules::{self, RuleDiagnostic};
use rcfd_api::runctl::{self, RunOptions};
use rcfd_mesh::quality::QualityReport;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Value options of `rcfd run` that this module adds.
pub const EXTRA_VALUE_OPTS: &[&str] = &["--set", "--restart-from", "--source-case", "--method", "--mesh"];

/// All values of a repeatable option, in order.
pub(super) fn opt_all<'a>(args: &'a [String], name: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == name {
            if let Some(v) = args.get(i + 1) {
                out.push(v.as_str());
            }
            i += 1;
        }
        i += 1;
    }
    out
}

fn absolute(p: &str) -> String {
    let path = Path::new(p);
    if path.is_absolute() {
        return p.to_string();
    }
    std::env::current_dir()
        .map(|d| d.join(path).display().to_string())
        .unwrap_or_else(|_| p.to_string())
}

/// Apply `--set`, `--mesh`, `--restart-from`, `--source-case` and `--method` to the case. Returns the
/// exit code on failure (2 for a malformed `--set`, 3 for an unknown path or invalid value).
pub fn apply_overrides(case: &mut Case, args: &[String], label: &str) -> Result<(), u8> {
    let mut changed = false;
    for entry in opt_all(args, "--set") {
        match chain::apply_set(case, entry) {
            Ok(()) => changed = true,
            Err(SetError::Malformed(m)) => {
                eprintln!("error: --set {m}");
                return Err(USAGE_ERR);
            }
            Err(SetError::Invalid(m)) => {
                eprintln!("{label}: --set {m}");
                return Err(INVALID);
            }
        }
    }
    let mut set = |case: &mut Case, path: &str, v: Value| -> Result<(), u8> {
        case.set(path, v).map_err(|e| {
            eprintln!("{label}: {path}: {e}");
            INVALID
        })?;
        changed = true;
        Ok(())
    };
    if let Some(m) = opt(args, "--mesh") {
        set(case, "mesh.source", json!("file"))?;
        set(case, "mesh.file", json!(absolute(m)))?;
    }
    if let Some(f) = opt(args, "--restart-from") {
        set(case, "restart.from", json!(absolute(f)))?;
    }
    if let Some(f) = opt(args, "--source-case") {
        set(case, "restart.source_case", json!(absolute(f)))?;
    }
    if let Some(m) = opt(args, "--method") {
        set(case, "restart.method", json!(m))?;
    }
    if changed {
        let diags = case.semantic_errors();
        if !diags.is_empty() {
            super::print_refusals(label, &rcfd_api::setup_refusals::with_rest(case, diags));
            return Err(INVALID);
        }
    }
    Ok(())
}

/// Print the resolved settings (`--print-settings`).
pub fn print_settings(case: &Case) -> u8 {
    println!(
        "{}",
        serde_json::to_string_pretty(&case.tree.to_json()).unwrap_or_default()
    );
    OK
}

fn print_rules(label: &str, d: &[RuleDiagnostic]) {
    for x in d {
        eprintln!("{label}: {x}");
    }
}

/// One rule diagnostic of a `check` event as the line of `rcfd check`.
fn rule_line(label: &str, r: &Value) -> String {
    let s = |k: &str| r[k].as_str().unwrap_or("");
    format!(
        "{label}: {} [{}/{}] {}: {}",
        s("id"),
        s("severity"),
        s("category"),
        s("path"),
        s("message")
    )
}

/// The rule diagnostics of a `check` event on standard output, one line each: the plain form of `rcfd check` and of
/// `rcfd run --check-only` (F-1320, ADR 1390).
pub fn print_rule_lines(label: &str, rules: &Value) {
    for r in rules.as_array().into_iter().flatten() {
        println!("{}", rule_line(label, r));
    }
}

/// The field `rules` of a study, a map or a workflow run on standard error (F-1329, ADR 1400 D5), with the points or tasks (`key`)
/// of a diagnostic that does not apply to all of them.
pub fn eprint_point_rules(label: &str, rules: &Value, key: &str) {
    let name = |v: &Value| v.as_str().map_or_else(|| v.to_string(), String::from);
    for r in rules.as_array().into_iter().flatten() {
        let mut notes = Vec::new();
        if let Some(p) = r[key].as_array() {
            notes.push(format!("{key} {}", p.iter().map(name).collect::<Vec<_>>().join(", ")));
        }
        if !r["message_of"].is_null() {
            notes.push(format!(
                "message of {} {}",
                key.trim_end_matches('s'),
                name(&r["message_of"])
            ));
        }
        let tail = if notes.is_empty() {
            String::new()
        } else {
            format!(" ({})", notes.join("; "))
        };
        eprintln!("{}{tail}", rule_line(label, r));
    }
}

/// Evaluate the setup rules for `case` with the mesh quality `q`; print them to stderr. Returns the
/// warning objects for the status stream, or the exit code 3 when a rule reports an error.
pub fn rules_gate(case: &Case, q: &QualityReport, label: &str) -> Result<Value, u8> {
    let d = rules::check_case(case, Some(&rules::mesh_context(q)));
    print_rules(label, &d);
    if rules::has_errors(&d) {
        return Err(INVALID);
    }
    Ok(rules::warnings_json(&d))
}

/// Rules without a built simulation, for `rcfd validate`: errors give exit 3.
pub fn validate_rules(case: &Case, label: &str) -> u8 {
    let mesh = rcfd_api::sim::build_mesh(case).ok();
    let ctx = mesh
        .as_ref()
        .map(|m| rules::mesh_context(&rcfd_mesh::quality::check_mesh(m)));
    let d = rules::check_case(case, ctx.as_ref());
    print_rules(label, &d);
    // ADR 1400 D8
    eprintln!("{label}: warnings computed from the built simulation (such as SV301) are not evaluated here; `rcfd check` shows them");
    if rules::has_errors(&d) {
        INVALID
    } else {
        OK
    }
}

/// `rcfd restart <case> --from <file> ...`: `rcfd run` starting from a restart file.
pub fn cmd_restart(args: &[String]) -> u8 {
    let Some(from) = opt(args, "--from") else {
        return usage_error("restart needs --from <restart file>");
    };
    let mut a: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--from" {
            a.push("--restart-from".into());
        } else {
            a.push(args[i].clone());
        }
        i += 1;
    }
    let _ = from;
    super::cmd_run(&a)
}

/// One file of an input: a file input is itself (`path` empty); a folder input (an OpenFOAM mesh) lists every file
/// below it, `/` between path components, sorted.
fn input_files(path: &Path) -> Result<Vec<Value>, String> {
    let hash = |p: &Path| rcfd_project::filehash::hash_path(p).map_err(|e| format!("{}: {e}", p.display()));
    if !path.is_dir() {
        let h = hash(path)?;
        return Ok(vec![json!({"path": "", "hash": h.hash, "bytes": h.bytes})]);
    }
    let mut out = Vec::new();
    let mut stack = vec![(path.to_path_buf(), String::new())];
    while let Some((dir, rel)) = stack.pop() {
        let rd = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let r = if rel.is_empty() { name } else { format!("{rel}/{name}") };
            let ft = e.file_type().map_err(|x| format!("{}: {x}", e.path().display()))?;
            if ft.is_dir() {
                stack.push((e.path(), r));
            } else {
                let h = hash(&e.path())?;
                out.push(json!({"path": r, "hash": h.hash, "bytes": h.bytes}));
            }
        }
    }
    out.sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    Ok(out)
}

/// `rcfd check <case> --inputs [--json] [--case-dir <dir>] [--set path=value]...` (ADR 0739 P4): every file the case
/// reads (`rcfd_api::inputs::case_inputs`) with its `fnv64` hash and size (`rcfd_project::filehash`); exit 3 when one
/// is missing or unreadable, naming it.
fn check_inputs(path: &str, args: &[String]) -> u8 {
    let loaded = match opt(args, "--case-dir") {
        Some(dir) => super::load_case_in(path, Path::new(dir)),
        None => super::load_case(path),
    };
    let mut case = match loaded {
        Ok(c) => c,
        Err(code) => return code,
    };
    if let Err(code) = apply_overrides(&mut case, args, path) {
        return code;
    }
    let mut list = Vec::new();
    let mut code = OK;
    for i in rcfd_api::inputs::case_inputs(&case) {
        let mut v = json!({"key": i.key, "file": i.file, "path": i.path.display().to_string()});
        match input_files(&i.path) {
            Ok(files) => {
                let h = rcfd_project::filehash::hash_path(&i.path).ok();
                v["kind"] = json!(if i.path.is_dir() { "folder" } else { "file" });
                v["hash"] = json!(h.as_ref().map(|h| h.hash.clone()));
                v["bytes"] = json!(h.as_ref().map(|h| h.bytes));
                v["files"] = json!(files);
            }
            Err(e) => {
                eprintln!("{path}: {}: {e}", i.key);
                v["error"] = json!(e);
                code = INVALID;
            }
        }
        list.push(v);
    }
    if flag(args, "--json") {
        let out = json!({"ok": code == OK, "case": path, "inputs": list});
        println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
    } else {
        for v in &list {
            println!(
                "{}\t{}\t{}\t{}",
                v["key"].as_str().unwrap_or(""),
                v["file"].as_str().unwrap_or(""),
                v["hash"].as_str().unwrap_or("-"),
                v["bytes"].as_u64().map_or_else(|| "-".to_string(), |b| b.to_string())
            );
        }
    }
    code
}

/// `rcfd check <case> [--json] [--set ...]`.
pub fn cmd_check(args: &[String]) -> u8 {
    let value_opts = [EXTRA_VALUE_OPTS, &["--refine", "--case-dir", "--poses"]].concat();
    let pos = positionals(args, &value_opts);
    let [path] = pos[..] else {
        return usage_error("check takes exactly one case file");
    };
    // ADR 0739 P4: the files the case reads, with their hashes; nothing is run
    if flag(args, "--inputs") {
        return check_inputs(path, args);
    }
    // ADR 0737: the case facts and Refine x2, printed as JSON; nothing is written
    if flag(args, "--facts") || opt(args, "--refine").is_some() {
        return check_facts_or_refine(path, args);
    }
    // F-1690, ADR 1775: the mesh through its whole motion, without the flow
    if flag(args, "--motion") {
        return check_motion(path, args);
    }
    let json_out = flag(args, "--json");
    let report = |code: u8, diags: Value, rules_v: Value, mesh: Value, more: bool| {
        if json_out {
            let mut out = json!({
                "ok": code == 0, "exit_code": code, "diagnostics": diags,
                "rules": rules_v, "mesh": mesh,
            });
            if more {
                out["more_may_follow"] = json!(true); // ADR 1888
            }
            println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
        }
        code
    };
    let mut case = match Case::load(path) {
        Ok(c) => c,
        Err(d) => {
            super::print_refusals(path, &d);
            return report(
                INVALID,
                serde_json::to_value(&d).unwrap_or(Value::Null),
                json!([]),
                Value::Null,
                true,
            );
        }
    };
    if let Err(code) = apply_overrides(&mut case, args, path) {
        return code;
    }
    let (code, ev) = runctl::check_only(&case);
    if let Some(ds) = ev["diagnostics"].as_array() {
        for d in ds {
            eprintln!(
                "{path}: {}: {}",
                d["path"].as_str().unwrap_or(""),
                d["message"].as_str().unwrap_or("")
            );
        }
    }
    let more = ev["more_may_follow"] == true;
    if more {
        super::print_more(path);
    }
    let rules_v = ev["rules"].clone();
    if !json_out {
        print_rule_lines(path, &rules_v);
        println!(
            "{path}: {}",
            match code {
                0 => format!("ok, {} cells", ev["cells"]),
                BAD_MESH => "mesh failed its quality check".to_string(),
                _ => "invalid".to_string(),
            }
        );
    }
    report(code, ev["diagnostics"].clone(), rules_v, ev["mesh"].clone(), more)
}

/// `rcfd check <case> --motion [--poses <n>] [--json]` (F-1690, ADR 1775): the mesh of the case moved through its prescribed
/// motion, without the flow: the smallest share of its first size that a cell has left at each time, with the smoothing of the case
/// and with the others. Exit 0, 3 (the case does not build, or has no such motion) or the code of a bad mesh when a cell would be
/// pressed flat.
fn check_motion(path: &str, args: &[String]) -> u8 {
    let poses = match opt(args, "--poses").map_or(Ok(20), str::parse::<usize>) {
        Ok(n) if n > 0 => n,
        _ => return usage_error("--poses takes a number of times, at least 1"),
    };
    let told = |ds: &[rcfd_api::case::Diagnostic]| {
        super::print_refusals(path, ds);
        INVALID
    };
    let mut case = match Case::load(path) {
        Ok(c) => c,
        Err(d) => return told(&d),
    };
    if let Err(code) = apply_overrides(&mut case, args, path) {
        return code;
    }
    let found = match rcfd_api::dynmesh::check_motion(&case, poses) {
        Ok(f) => f,
        Err(d) => return told(&d),
    };
    let code = if found.is_ok() { 0 } else { BAD_MESH };
    if flag(args, "--json") {
        println!("{}", serde_json::to_string_pretty(&found.to_json()).unwrap_or_default());
        return code;
    }
    let title = |t: &rcfd_api::dynmesh::Tried| match t.exponent {
        Some(k) => format!("{} {k}", t.method),
        None => t.method.to_string(),
    };
    println!("{path}: the mesh through its motion, without the flow. The smallest share of its first size that a cell has left:");
    let heads = found.tried.iter().enumerate();
    let heads: Vec<String> = heads
        .map(|(i, t)| format!("{}{}", title(t), if i == 0 { " (case)" } else { "" }))
        .collect();
    println!("{:>12}  {}", "time [s]", heads.join("  "));
    for (i, time) in found.times.iter().enumerate() {
        let row: Vec<String> = found
            .tried
            .iter()
            .zip(&heads)
            .map(|(t, h)| format!("{:>1$.3}", t.left[i].ratio, h.len()))
            .collect();
        let mesh = found.meshes[i]
            .as_ref()
            .map_or(String::new(), |m| format!("  mesh '{m}'"));
        println!("{time:>12.5e}  {}{mesh}", row.join("  "));
    }
    let (time, w) = found.tried[0].worst(&found.times);
    let [x, y, z] = w.position;
    println!(
        "worst cell with the smoothing of the case: {:.3} at {time:.5e} s, cell {} at ({x:.4e}, {y:.4e}, {z:.4e}){}",
        w.ratio,
        w.cell,
        if found.is_ok() {
            ""
        } else {
            ": the run would end or break down there"
        }
    );
    for t in found.tried.iter().filter(|t| t.unsettled != 0.0) {
        println!(
            "{}: a displacement was not solved to its aim, so its numbers are not good",
            title(t)
        );
    }
    let best = found.best();
    if best != &found.tried[0] {
        let exponent = best
            .exponent
            .map_or(String::new(), |k| format!(", dynamic_mesh.smoothing.exponent = {k:?}"));
        println!(
            "most is left with dynamic_mesh.smoothing.method = \"{}\"{exponent}: {:.3}",
            best.method,
            best.worst(&found.times).1.ratio
        );
    }
    code
}

/// `rcfd check <case> --facts` and `--refine 2` (ADR 0737 P1, P3; G16): the JSON of the service's `case.facts` and
/// `mesh.refine` for a case file (the run-time plan with the default settings, the memory estimate with the runner's
/// default budgets). Exit 0, 2 (a factor other than 2, both switches) or 3 (the case does not build, or is not refined:
/// the reason on standard error).
fn check_facts_or_refine(path: &str, args: &[String]) -> u8 {
    use rcfd_api::facts::{self, InText, RunTime};
    if flag(args, "--facts") && opt(args, "--refine").is_some() {
        return usage_error("check takes --facts or --refine, not both");
    }
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{path}: {e}");
            return INVALID;
        }
    };
    let mut case = match Case::load(path) {
        Ok(c) => c,
        Err(d) => {
            for x in &d {
                eprintln!("{path}: {x}");
            }
            return INVALID;
        }
    };
    if let Err(code) = apply_overrides(&mut case, args, path) {
        return code;
    }
    let budgets = facts::Budgets::default();
    let out = if let Some(f) = opt(args, "--refine") {
        let Ok(factor) = f.parse::<u64>() else {
            return usage_error("--refine takes the factor 2");
        };
        match rcfd_api::refine::count_refinement(&case, factor, None) {
            Ok(r) => {
                let mut v = r.to_json();
                v["memory_after"] = facts::memory_json(r.cells_after, &budgets, "runner_defaults");
                v
            }
            Err(rcfd_api::refine::Refusal::Factor(m)) => return usage_error(&m),
            Err(rcfd_api::refine::Refusal::MeshFile(m)) => {
                // exit 3 as the other refusals; the way out is the catalogue's line of the service's 1009 (ADR 0737,
                // change of 2026-11-17), since exit 3's own line is about invalid keys
                eprintln!("{path}: Refine x2: {m}");
                if let Some(e) = rcfd_api::errors::lookup_rpc(rcfd_api::service::code::MESH_FILE) {
                    eprintln!("{path}: {}", e.recovery);
                }
                return INVALID;
            }
            Err(rcfd_api::refine::Refusal::Refused(m)) => {
                eprintln!("{path}: Refine x2: {m}");
                return INVALID;
            }
            Err(rcfd_api::refine::Refusal::Invalid(d)) => {
                for x in &d {
                    eprintln!("{path}: {x}");
                }
                return INVALID;
            }
        }
    } else {
        let raw = facts::text_tree(&text).unwrap_or(Value::Null);
        match facts::case_facts(&case, InText::Text(&raw), None) {
            Ok(f) => {
                let mut v = f.to_json();
                v["run_time"] = facts::plan_json(path, &f, &RunTime::default());
                v["memory"] = facts::memory_json(f.cells, &budgets, "runner_defaults");
                v
            }
            Err(facts::FactsError::Invalid(d)) => {
                for x in &d {
                    eprintln!("{path}: {x}");
                }
                return INVALID;
            }
            Err(facts::FactsError::TooLarge { .. }) => unreachable!("no cell limit"),
        }
    };
    println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
    OK
}

/// True when `rcfd run` should run the chain of the case.
pub fn chain_requested(case: &Case, args: &[String]) -> bool {
    chain::is_chain(case) && !flag(args, "--no-chain")
}

/// Run the chain of `case` (`rcfd run` with a non-empty `chain.sequence`).
pub fn run_chain_cli(case: &Case, args: &[String], label: &str) -> u8 {
    let status_json = flag(args, "--status-json");
    let quiet = flag(args, "--quiet");
    let say = |s: &str| {
        if status_json {
            eprintln!("{s}");
        } else {
            println!("{s}");
        }
    };
    let out_dir = opt(args, "--out")
        .map(PathBuf::from)
        .or_else(|| {
            case.get("output.directory")
                .ok()
                .and_then(|v| v.as_str().map(PathBuf::from))
        })
        .unwrap_or_else(|| PathBuf::from("results"));
    let (max_elapsed, status_every, ckpt_every) = match (
        parse_opt::<f64>(args, "--max-elapsed"),
        parse_opt::<usize>(args, "--status-every"),
        parse_opt::<usize>(args, "--checkpoint-every"),
    ) {
        (Ok(a), Ok(b), Ok(c)) => (a, b, c),
        (Err(m), ..) | (_, Err(m), _) | (_, _, Err(m)) => return usage_error(&m),
    };
    let mut status_file = match opt(args, "--status-file") {
        Some(f) => match std::fs::File::create(f) {
            Ok(h) => Some(h),
            Err(e) => {
                eprintln!("error: cannot create {f}: {e}");
                return FAIL;
            }
        },
        None => None,
    };
    let opts = RunOptions {
        max_steps: None,
        max_elapsed,
        stop_file: opt(args, "--stop-file").map(PathBuf::from),
        status_every: status_every.unwrap_or(0),
        checkpoint: None,
        checkpoint_every: ckpt_every.unwrap_or(0),
        out_dir: None,
        info: json!({"driver": "cli", "case": label, "chain": true}),
        // chains keep their own stream; `--store-dir` and `--status-monitors` apply to single runs (ADR 0130)
        store_dir: None,
        status_monitors: false,
    };
    say(&format!(
        "chain of {} stages: {}",
        chain::sequence(case).len(),
        chain::sequence(case).join(", ")
    ));
    let outcome = chain::run_chain(case, &opts, &out_dir, &|| false, &mut |ev| {
        if status_json {
            println!("{ev}");
        }
        if let Some(f) = status_file.as_mut() {
            use std::io::Write;
            let _ = writeln!(f, "{ev}");
        }
        let stage = ev["stage"].as_str().unwrap_or("");
        match ev["event"].as_str() {
            Some("iteration") if !quiet && !status_json => println!(
                "[{stage}] {:>6}  t={:<10.4e} res_u {:.3e}  res_p {:.3e}",
                ev["index"],
                ev["time"].as_f64().unwrap_or(0.0),
                ev["res_u"].as_f64().unwrap_or(f64::NAN),
                ev["res_p"].as_f64().unwrap_or(f64::NAN),
            ),
            Some("stage_start") => say(&format!(
                "stage {stage} ({}/{})",
                ev["index"].as_u64().unwrap_or(0) + 1,
                ev["of"]
            )),
            Some("stage_finish") => say(&format!(
                "stage {stage}: {} (exit {})",
                ev["state"].as_str().unwrap_or(""),
                ev["exit_code"]
            )),
            Some("restart") => eprintln!("[{stage}] restart: {}", ev["report"]),
            Some("warning") => eprintln!(
                "warning{}: {}",
                ev["rule"].as_str().map(|r| format!(" {r}")).unwrap_or_default(),
                ev["message"].as_str().unwrap_or("")
            ),
            Some("error") => eprintln!("error: {}", ev["message"].as_str().unwrap_or("")),
            _ => {}
        }
    });
    say(&format!(
        "chain {} (exit {}), results in {}",
        outcome.state,
        outcome.exit_code,
        Path::new(&out_dir).display()
    ));
    if let Some((stage, r)) = outcome.turbulence_runaway() {
        eprintln!("warning: stage {stage}: {}", r.message());
    }
    outcome.exit_code
}
