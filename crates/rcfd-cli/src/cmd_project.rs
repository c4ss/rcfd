//! `rcfd project init <dir> [--name <name>]` (ADR 0731 P2): make a project folder with
//! `rcfd_workspace::create_project`, which calls `rcfd_project::Project::create` unchanged. `rcfd project hash <path>`
//! (ADR 0734 P4): the hash of a mesh file or folder by `rcfd_project::filehash` (re-exported by the workspace), the rule
//! of `hash_project_file`.
//!
//! `rcfd project trash|trash-list|restore|empty-trash <dir> ...` (ADR 0736 P1, G16): the CLI twins of the MCP project
//! tools `trash_run`, `trash_results`, `trash_case`, `list_trash`, `restore_trash` and `empty_trash`, through the same
//! workspace commands (`rcfd_workspace::Workspace::call`), their journal lines naming the actor `cli` of this process.
//!
//! `rcfd project window-open|window-change|window-close|window-list|window-pin <dir> ...` (ADR 1533 D5, F-1421, G16): the
//! CLI twins of the MCP project tools `open_window`, `change_scene`, `close_window` and `list_windows`, and the person's
//! pin, which is no tool. `rcfd project window-probe|sample <dir> ...` (ADR 1543 D2, D3, F-1422): the twins of
//! `place_probe` and `sample_field`.
//!
//! `rcfd project budget|requests|release|refuse|estimate <dir> ...` (ADR 1596, F-1458): the person's side of the requests
//! that a client's call makes. `release`, `refuse` and a new budget need a terminal; no tool does the same.
//!
//! `rcfd project migrate-case <dir> <case> [--name <name>] [--reason <text>]` (ADR 1555 D1, F-1102): the CLI twin of
//! `migrate_case`. `rcfd project build-mesh <dir> <name> ...` (ADR 1623 D9, F-1497): the CLI twin of `build_mesh`.
//!
//! `rcfd project mesh-making <dir> <mesh> ...` (ADR 1681 amendment 1, F-1596): how a script outside rcfd tells the windows
//! what it is doing with a mesh. It is no tool.

use crate::{usage_error, FAIL, OK};
use std::path::Path;

/// `rcfd project ...`.
pub(crate) fn cmd_project(args: &[String]) -> u8 {
    match args.first().map(String::as_str) {
        Some("init") => cmd_init(&args[1..]),
        Some("hash") => cmd_hash(&args[1..]),
        Some(c @ ("trash" | "trash-list" | "restore" | "empty-trash")) => cmd_trash(c, &args[1..]),
        Some(
            c @ ("window-open" | "window-change" | "window-close" | "window-list" | "window-pin" | "window-probe"
            | "sample" | "window-seek" | "window-play" | "window-control" | "window-answer" | "window-follow"),
        ) => cmd_window(c, &args[1..]),
        Some(c @ ("budget" | "requests" | "release" | "refuse" | "estimate")) => cmd_person(c, &args[1..]),
        Some("run-state") => cmd_run_state(&args[1..]),
        Some("migrate-case") => cmd_migrate(&args[1..]),
        Some("mesh-making") => cmd_mesh_making(&args[1..]),
        Some("build-mesh") => cmd_build_mesh(&args[1..]),
        Some(other) => usage_error(&format!(
            "unknown project command '{other}' (project init|hash|trash|trash-list|restore|empty-trash|window-open|window-change|window-close|window-list|window-pin|window-probe|sample|migrate-case|build-mesh|mesh-making|run-state; see rcfd --help)"
        )),
        None => usage_error("project needs a command: project init <dir> [--name <name>], project hash <path>"),
    }
}

/// `project run-state` (F-1456, ADR 1595 D6): `{run, value_state}` as one JSON line, the record that every tool answer with a
/// value of the run carries; exit 0, 1 when there is no such project or run, 2 on a usage error.
fn cmd_run_state(args: &[String]) -> u8 {
    let [dir, run] = args else {
        return usage_error("project run-state takes a folder and a run: project run-state <dir> <run>");
    };
    let ws = match rcfd_workspace::Workspace::open(Path::new(dir)) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("error: {e}");
            return FAIL;
        }
    };
    match ws.run_state(&serde_json::json!({ "run": run })) {
        Ok(v) => {
            println!("{v}");
            OK
        }
        Err(e) => {
            eprintln!(
                "{}",
                serde_json::json!({"code": e.code, "message": e.message, "data": e.data})
            );
            FAIL
        }
    }
}

const MAKING_USAGE: &str = "project mesh-making <dir> <mesh> --stage <surface|inside|layers|quality> --state <now|done|failed|not-made> [--surface <file.stl>] [--triangles <n>] [--cells <n>] [--points <n>] [--tool <text>] [--pid <n>] [--reason <text>]; project mesh-making <dir> <mesh> --end <done|failed> [--reason <text>]";

/// `project mesh-making`: the record of the making as one JSON line, exit 0. What the workspace refuses is exit 1 with
/// `{code, message, data}` on stderr, also a wrong value, so that a script can go on; a call of another form is exit 2.
fn cmd_mesh_making(args: &[String]) -> u8 {
    use serde_json::{json, Map};
    const TEXTS: [&str; 6] = ["stage", "state", "end", "surface", "tool", "reason"];
    const NUMBERS: [&str; 4] = ["triangles", "cells", "points", "pid"];
    let mut pos: Vec<&str> = Vec::new();
    let mut a = Map::new();
    let mut it = args.iter();
    while let Some(x) = it.next() {
        let Some(key) = x.strip_prefix("--") else {
            pos.push(x);
            continue;
        };
        if !TEXTS.contains(&key) && !NUMBERS.contains(&key) {
            return usage_error(&format!("unknown option '{x}' ({MAKING_USAGE})"));
        }
        let Some(v) = it.next() else {
            return usage_error(&format!("{x} needs a value"));
        };
        let value = match v.parse::<u64>() {
            Ok(n) if NUMBERS.contains(&key) => json!(n),
            _ => json!(v),
        };
        if a.insert(key.to_string(), value).is_some() {
            return usage_error(&format!("{x} given twice"));
        }
    }
    let [dir, mesh] = pos[..] else {
        return usage_error(&format!(
            "project mesh-making takes a folder and the name of the mesh ({MAKING_USAGE})"
        ));
    };
    a.insert("mesh".into(), json!(mesh));
    let ws = match rcfd_workspace::Workspace::open(Path::new(dir)) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("error: {e}");
            return FAIL;
        }
    };
    match ws.mesh_making(&a.into()) {
        Ok(v) => {
            println!("{v}");
            OK
        }
        Err(e) => {
            eprintln!("{}", json!({"code": e.code, "message": e.message, "data": e.data}));
            FAIL
        }
    }
}

/// Prints `{path, kind, hash, bytes, files}` as one JSON line; exit 0, 1 when the path cannot be hashed (missing, a
/// symbolic link, over the limit named in the message), 2 on a usage error.
fn cmd_hash(args: &[String]) -> u8 {
    let [path] = args else {
        return usage_error("project hash takes exactly one file or folder: project hash <path>");
    };
    if path.starts_with("--") {
        return usage_error(&format!("unknown option '{path}' for project hash"));
    }
    match rcfd_workspace::filehash::hash_path(Path::new(path)) {
        Ok(h) => {
            println!(
                "{}",
                serde_json::json!({"path": path, "kind": h.kind, "hash": h.hash, "bytes": h.bytes, "files": h.files})
            );
            OK
        }
        Err(e) => {
            eprintln!("error: {e}");
            FAIL
        }
    }
}

/// Prints the result as one JSON line; exit 0, 1 on a refusal or failure, 2 on a usage error (a bad name included).
fn cmd_init(args: &[String]) -> u8 {
    let mut dir: Option<&str> = None;
    let mut name: Option<&str> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--name" => {
                let Some(v) = args.get(i + 1) else {
                    return usage_error("--name needs a value");
                };
                name = Some(v);
                i += 2;
                continue;
            }
            a if a.starts_with("--") => return usage_error(&format!("unknown option '{a}' for project init")),
            a if dir.is_none() => dir = Some(a),
            _ => return usage_error("project init takes exactly one folder"),
        }
        i += 1;
    }
    let Some(dir) = dir else {
        return usage_error("project init needs a folder: project init <dir> [--name <name>]");
    };
    match rcfd_workspace::create_project(Path::new(dir), name) {
        Ok(v) => {
            println!("{v}");
            OK
        }
        Err(e) if e.code == -32602 => usage_error(&format!("{dir}: {}", e.message)),
        Err(e) => {
            eprintln!("error: {dir}: {}", e.message);
            FAIL
        }
    }
}

/// The usage of the trash commands.
const TRASH_USAGE: &str = "project trash <dir> (--run <id> | --results <id> [--parts fields,output] | --case <path> --base-hash <hash>) [--reason <text>]; project trash-list <dir>; project restore <dir> <token> [--reason <text>]; project empty-trash <dir> [--token <token>]... [--older-than-days <n>] [--reason <text>]";

/// The client name of this CLI's journal lines.
const CLI: &str = "cli";

/// `project trash`, `trash-list`, `restore`, `empty-trash`: the workspace command's result as one JSON line (exit 0);
/// a refusal as `{code, message, data}` on stderr (exit 1); a usage error exit 2.
fn cmd_trash(cmd: &str, args: &[String]) -> u8 {
    use serde_json::{json, Map, Value};
    let mut pos: Vec<&str> = Vec::new();
    let mut opts: Map<String, Value> = Map::new();
    let mut tokens: Vec<Value> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if let Some(key) = a.strip_prefix("--") {
            let known = match cmd {
                "trash" => ["run", "results", "parts", "case", "base-hash", "reason"].contains(&key),
                "restore" => key == "reason",
                "empty-trash" => ["token", "older-than-days", "reason"].contains(&key),
                _ => false,
            };
            if !known {
                return usage_error(&format!("unknown option '{a}' for project {cmd} ({TRASH_USAGE})"));
            }
            let Some(v) = args.get(i + 1) else {
                return usage_error(&format!("{a} needs a value"));
            };
            if key == "token" {
                tokens.push(json!(v));
            } else if opts.insert(key.to_string(), json!(v)).is_some() {
                return usage_error(&format!("{a} given twice"));
            }
            i += 2;
            continue;
        }
        pos.push(a);
        i += 1;
    }
    let want = if cmd == "restore" { 2 } else { 1 };
    if pos.len() != want {
        let what = if want == 2 {
            "a folder and a token"
        } else {
            "one folder"
        };
        return usage_error(&format!("project {cmd} takes {what} ({TRASH_USAGE})"));
    }
    let dir = pos[0];
    let reason = opts.remove("reason");
    let mut a = Map::new();
    let tool = match cmd {
        "trash-list" => "list_trash",
        "restore" => {
            a.insert("token".into(), json!(pos[1]));
            "restore_trash"
        }
        "empty-trash" => {
            if !tokens.is_empty() {
                a.insert("tokens".into(), Value::Array(tokens));
            }
            if let Some(d) = opts.remove("older-than-days") {
                let days = d.as_str().and_then(|s| s.parse::<f64>().ok());
                match days.filter(|d| d.is_finite() && *d >= 0.0) {
                    Some(d) => a.insert("older_than_days".into(), json!(d)),
                    None => return usage_error("--older-than-days needs a number of days, 0 or more"),
                };
            }
            "empty_trash"
        }
        _ => {
            let (run, results, case) = (opts.remove("run"), opts.remove("results"), opts.remove("case"));
            let parts = opts.remove("parts");
            let base = opts.remove("base-hash");
            match (run, results, case) {
                (Some(r), None, None) if parts.is_none() && base.is_none() => {
                    a.insert("run".into(), r);
                    "trash_run"
                }
                (None, Some(r), None) if base.is_none() => {
                    a.insert("run".into(), r);
                    let list: Vec<Value> = match &parts {
                        Some(p) => p
                            .as_str()
                            .unwrap_or_default()
                            .split(',')
                            .map(|s| json!(s.trim()))
                            .collect(),
                        None => vec![json!("fields"), json!("output")],
                    };
                    a.insert("parts".into(), Value::Array(list));
                    "trash_results"
                }
                (None, None, Some(c)) if parts.is_none() => {
                    let Some(b) = base else {
                        return usage_error(
                            "project trash --case needs --base-hash (the hash the file must still have)",
                        );
                    };
                    a.insert("path".into(), c);
                    a.insert("base_hash".into(), b);
                    "trash_case"
                }
                _ => {
                    return usage_error(&format!(
                        "project trash takes one of --run, --results or --case ({TRASH_USAGE})"
                    ))
                }
            }
        }
    };
    if let Some(r) = reason {
        a.insert("reason".into(), r);
    }
    let ws = match rcfd_workspace::Workspace::open(Path::new(dir)) {
        Ok(w) => w.with_actor(rcfd_workspace::journal::Actor::this_process(CLI)),
        Err(e) => {
            eprintln!("error: {e}");
            return FAIL;
        }
    };
    match ws.call(tool, &Value::Object(a)) {
        Some(Ok(rcfd_workspace::Answer::Value(v))) => {
            println!("{v}");
            OK
        }
        Some(Ok(rcfd_workspace::Answer::Image { meta, .. })) => {
            println!("{meta}");
            OK
        }
        Some(Err(e)) if e.code == -32602 => usage_error(&format!("{dir}: {}", e.message)),
        Some(Err(e)) => {
            eprintln!("{}", json!({"code": e.code, "message": e.message, "data": e.data}));
            FAIL
        }
        None => usage_error(&format!("project {cmd}: no such command")),
    }
}

/// The usage of the window commands.
const WINDOW_USAGE: &str = "project window-open <dir> <window> [--scene <json or file>] [--place <place>] [--reason <text>]; project window-change <dir> <window> (--object <name> (--set <json or file> | --remove) | --camera <json or file> | --place <place>) [--reason <text>]; project window-close <dir> <window> [--reason <text>]; project window-list <dir>; project window-pin <dir> <window> [--off] [--reason <text>]; project window-probe <dir> <window> <probe> (--set <json or file> | --remove) [--reason <text>]; project sample <dir> (<run> <field> (--points <json or file> | --line <json or file>) [--snapshot <n>] | --window <window>) [--history] [--max-points <n>] [--reason <text>]; project window-seek <dir> --to <json or file> [--window <window>] [--run <run>] [--by-hand] [--request <text>] [--reason <text>]; project window-play <dir> [--do <play, pause or live>] [--from <json or file>] [--to <json or file>] [--seconds <s> | --speed <n>] [--loop <on or off>] [--window <window>] [--run <run>] [--by-hand] [--request <text>] [--reason <text>]; project window-control <dir> <control> [--window <window>] (--take | --give | --request <text>) [--reason <text>]; project window-answer <dir> <id> (--seen | --back) [--reason <text>]; project window-follow <dir> (--on | --off) [--reason <text>]";

/// A JSON value given as itself (it begins with `{` or `[`) or as the file that holds it.
fn json_or_file(flag: &str, v: &str) -> Result<serde_json::Value, String> {
    let text = if v.trim_start().starts_with(['{', '[']) {
        v.to_string()
    } else {
        std::fs::read_to_string(v).map_err(|e| format!("{flag} {v}: {e}"))?
    };
    serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("{flag}: not JSON: {e}"))
}

/// `project window-*`: the workspace method's result as one JSON line (exit 0); a refusal as `{code, message, data}` on
/// stderr (exit 1); a usage error exit 2.
fn cmd_window(cmd: &str, args: &[String]) -> u8 {
    use serde_json::{json, Map, Value};
    let allowed: &[&str] = match cmd {
        "window-open" => &["scene", "place", "reason"],
        "window-change" => &["object", "set", "remove", "camera", "place", "reason"],
        "window-close" => &["reason"],
        "window-pin" => &["off", "reason"],
        "window-probe" => &["set", "remove", "reason"],
        "sample" => &[
            "points",
            "line",
            "snapshot",
            "window",
            "history",
            "max-points",
            "reason",
        ],
        "window-seek" => &["to", "window", "run", "by-hand", "request", "reason"],
        "window-play" => &[
            "do", "from", "to", "seconds", "speed", "loop", "window", "run", "by-hand", "request", "reason",
        ],
        "window-control" => &["window", "take", "give", "request", "reason"],
        "window-answer" => &["seen", "back", "reason"],
        "window-follow" => &["on", "off", "reason"],
        _ => &[],
    };
    let mut pos: Vec<&str> = Vec::new();
    let mut a = Map::new();
    let mut it = args.iter();
    while let Some(x) = it.next() {
        let Some(key) = x.strip_prefix("--") else {
            pos.push(x);
            continue;
        };
        if !allowed.contains(&key) {
            return usage_error(&format!("unknown option '{x}' for project {cmd} ({WINDOW_USAGE})"));
        }
        let (key, value) = match key {
            "remove" | "history" | "by-hand" | "take" | "give" | "seen" | "back" => (key, json!(true)),
            "on" => ("follow", json!(true)),
            "off" if cmd == "window-follow" => ("follow", json!(false)),
            "off" => ("pinned", json!(false)),
            _ => {
                let Some(v) = it.next() else {
                    return usage_error(&format!("{x} needs a value"));
                };
                match key {
                    "snapshot" | "max-points" => match v.parse::<u64>() {
                        Ok(n) => (if key == "snapshot" { key } else { "max_points" }, json!(n)),
                        Err(_) => return usage_error(&format!("{x} needs a whole number, not '{v}'")),
                    },
                    "seconds" | "speed" => match v.parse::<f64>() {
                        Ok(n) => (key, json!(n)),
                        Err(_) => return usage_error(&format!("{x} needs a number, not '{v}'")),
                    },
                    "loop" if v == "on" || v == "off" => (key, json!(v == "on")),
                    "loop" => return usage_error(&format!("{x} is on or off, not '{v}'")),
                    "scene" | "set" | "camera" | "points" | "line" | "to" | "from" => match json_or_file(x, v) {
                        Ok(v) => (key, v),
                        Err(e) => return usage_error(&e),
                    },
                    _ => (key, json!(v)),
                }
            }
        };
        if a.insert(key.to_string(), value).is_some() {
            return usage_error(&format!("{x} given twice"));
        }
    }
    let dir = match (cmd, pos.as_slice()) {
        ("window-list", [dir]) => *dir,
        ("sample", [dir]) if a.contains_key("window") => *dir,
        ("sample", [dir, run, field]) if !a.contains_key("window") => {
            a.insert("run".into(), json!(run));
            a.insert("field".into(), json!(field));
            *dir
        }
        ("sample", _) => {
            return usage_error(&format!(
                "project sample takes a folder, a run and a field, or a folder and --window ({WINDOW_USAGE})"
            ))
        }
        ("window-probe", [dir, window, probe]) => {
            // the keys of --set are the tool's own arguments
            if let Some(Value::Object(set)) = a.remove("set") {
                a.extend(set);
            }
            a.insert("window".into(), json!(window));
            a.insert("probe".into(), json!(probe));
            *dir
        }
        ("window-probe", _) => {
            return usage_error(&format!(
                "project window-probe takes a folder, a window and the name of a probe ({WINDOW_USAGE})"
            ))
        }
        ("window-seek" | "window-play", [dir]) => *dir,
        ("window-follow", [dir]) if a.contains_key("follow") => *dir,
        ("window-follow", _) => {
            return usage_error(&format!(
                "project window-follow takes a folder and one of --on and --off ({WINDOW_USAGE})"
            ))
        }
        ("window-control", [dir, control]) => {
            a.insert("control".into(), json!(control));
            *dir
        }
        ("window-answer", [dir, id]) => {
            a.insert("id".into(), json!(id));
            *dir
        }
        ("window-answer", _) => {
            return usage_error(&format!(
                "project window-answer takes a folder and the id of an entry of window-list ({WINDOW_USAGE})"
            ))
        }
        ("window-control", _) => {
            return usage_error(&format!(
                "project window-control takes a folder and a control ({WINDOW_USAGE})"
            ))
        }
        ("window-list" | "window-seek" | "window-play", _) => {
            return usage_error(&format!("project {cmd} takes one folder ({WINDOW_USAGE})"))
        }
        (_, [dir, window]) => {
            a.insert("window".into(), json!(window));
            *dir
        }
        _ => {
            return usage_error(&format!(
                "project {cmd} takes a folder and the name of a window ({WINDOW_USAGE})"
            ))
        }
    };
    let ws = match rcfd_workspace::Workspace::open(Path::new(dir)) {
        Ok(w) => w.with_actor(rcfd_workspace::journal::Actor::this_process(CLI)),
        Err(e) => {
            eprintln!("error: {e}");
            return FAIL;
        }
    };
    let by_hand = a.remove("by-hand").is_some();
    let hands = (a.remove("take").is_some(), a.remove("give").is_some());
    if cmd == "window-control"
        && [hands.0, hands.1, a.contains_key("request")]
            .iter()
            .filter(|x| **x)
            .count()
            != 1
    {
        return usage_error(&format!(
            "project window-control takes one of --take, --give and --request ({WINDOW_USAGE})"
        ));
    }
    let answer = (a.remove("seen").is_some(), a.remove("back").is_some());
    let id = a.remove("id").and_then(|v| v.as_str()?.parse::<u64>().ok());
    if cmd == "window-answer" && (answer.0 == answer.1 || id.is_none()) {
        return usage_error(&format!(
            "project window-answer takes the number of an entry and one of --seen and --back ({WINDOW_USAGE})"
        ));
    }
    if hands.1 {
        a.insert("give".into(), json!(true));
    }
    let a = Value::Object(a);
    let r = match cmd {
        "window-seek" => ws.seek(&a, by_hand),
        "window-play" => ws.play(&a, by_hand),
        "window-control" if hands.0 || hands.1 => ws.hand_control(&a),
        "window-control" => ws.take_control(&a),
        "window-answer" => ws.answer_taken(id.unwrap_or_default(), answer.1, a["reason"].as_str().map(String::from)),
        "window-follow" => ws.follow_readings(a["follow"] == true, a["reason"].as_str().map(String::from)),
        "window-open" => ws.open_window(&a),
        "window-change" => ws.change_scene(&a),
        "window-close" => ws.close_window(&a),
        "window-pin" => ws.pin_window(&a),
        "window-probe" => ws.place_probe(&a),
        "sample" => ws.sample_field(&a),
        _ => ws.list_windows(&a),
    };
    match r {
        Ok(v) => {
            println!("{v}");
            OK
        }
        Err(e) if e.code == -32602 => usage_error(&format!("{dir}: {}", e.message)),
        Err(e) => {
            eprintln!("{}", json!({"code": e.code, "message": e.message, "data": e.data}));
            FAIL
        }
    }
}

/// The usage of the person's commands.
const PERSON_USAGE: &str = "project budget <dir> [--run <time>] [--day <time>] [--off]; project requests <dir>; project release <dir> <n>; project refuse <dir> <n>; project estimate <dir> <case> [--set path=value]... [--threads <n>]";

/// Show `what` and read the answer from the terminal; whether it is `word`. An error without a terminal on both sides.
fn asked_in_a_terminal(what: &str, word: &str) -> Result<bool, String> {
    use std::io::{stdin, stdout, IsTerminal, Write};
    if !stdin().is_terminal() || !stdout().is_terminal() {
        return Err("this command is the person's and runs only in a terminal; nothing was changed".into());
    }
    print!("{what}\nType {word} to confirm: ");
    let _ = stdout().flush();
    let mut line = String::new();
    stdin().read_line(&mut line).map_err(|e| format!("terminal: {e}"))?;
    Ok(line.trim() == word)
}

/// `project budget|requests|release|refuse|estimate`: exit 0; a refusal exit 1; a usage error exit 2.
fn cmd_person(cmd: &str, args: &[String]) -> u8 {
    use rcfd_workspace::journal::{Actor, Origin};
    use rcfd_workspace::person::{self, say_time, Budget};
    let usage = |m: String| usage_error(&format!("{m} ({PERSON_USAGE})"));
    let allowed: &[&str] = match cmd {
        "budget" => &["--run", "--day", "--off"],
        "estimate" => &["--set", "--threads"],
        _ => &[],
    };
    let mut pos: Vec<&str> = Vec::new();
    let (mut run_s, mut day_s, mut off) = (None, None, false);
    let (mut set, mut threads) = (Vec::new(), 1usize);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if !a.starts_with("--") {
            pos.push(a);
            continue;
        }
        if !allowed.contains(&a.as_str()) {
            return usage(format!("unknown option '{a}' for project {cmd}"));
        }
        if a == "--off" {
            off = true;
            continue;
        }
        let Some(v) = it.next() else {
            return usage(format!("{a} needs a value"));
        };
        match a.as_str() {
            "--set" if v.contains('=') => set.push(v.clone()),
            "--set" => return usage(format!("--set: '{v}' is not path=value")),
            "--threads" => match v.parse().ok().filter(|n| *n > 0) {
                Some(n) => threads = n,
                None => return usage(format!("--threads needs a whole number above 0, not '{v}'")),
            },
            _ => {
                let Some(t) = person::parse_time(v) else {
                    return usage(format!("{a} needs a time such as 90s, 30min, 1h or 2d, not '{v}'"));
                };
                *(if a == "--run" { &mut run_s } else { &mut day_s }) = Some(t);
            }
        }
    }
    let want = if matches!(cmd, "budget" | "requests") { 1 } else { 2 };
    if pos.len() != want || (off && (run_s.is_some() || day_s.is_some())) {
        return usage(format!("project {cmd}: wrong arguments"));
    }
    let actor = Actor::this_process(CLI);
    let ws = match rcfd_workspace::Workspace::open(Path::new(pos[0])) {
        Ok(w) => w.with_actor(actor.clone()),
        Err(e) => {
            eprintln!("error: {e}");
            return FAIL;
        }
    };
    let root = ws.root();
    let origin = Origin::new(cmd, Some(actor), None);
    let failed = |m: String| {
        eprintln!("error: {m}");
        FAIL
    };
    let say_budget = |b: Budget| {
        let one = |t: Option<f64>| t.map_or("no limit".to_string(), say_time);
        format!("one run {}, one day {}", one(b.run_s), one(b.day_s))
    };
    match cmd {
        "budget" if off || run_s.is_some() || day_s.is_some() => {
            let new = (!off).then_some(Budget { run_s, day_s });
            let what = match new {
                Some(b) => format!("The budget of {} becomes: {}.", root.display(), say_budget(b)),
                None => format!(
                    "{} has no budget any more; runs start without a question.",
                    root.display()
                ),
            };
            match asked_in_a_terminal(&what, "yes") {
                Err(m) => failed(m),
                Ok(false) => failed("not confirmed; nothing was changed".into()),
                Ok(true) => match person::set_budget(root, new, &origin) {
                    Ok(()) => OK,
                    Err(e) => failed(e.message),
                },
            }
        }
        "budget" => {
            match person::budget(root) {
                Some(b) => println!(
                    "budget: {}; used in the last 24 hours: {}",
                    say_budget(b),
                    say_time(person::used_today(root))
                ),
                None => println!("no budget; set one with {}", person::HOW_TO_SET),
            }
            OK
        }
        "requests" => {
            let open: Vec<_> = person::requests(root)
                .into_iter()
                .filter(|r| r.state == "open")
                .collect();
            if open.is_empty() {
                println!("nothing is open; the budget is set with {}", person::HOW_TO_SET);
            }
            for r in open {
                let who = r.client.as_deref().unwrap_or("a client without a name");
                println!("{}  {}  {who}: {}", r.n, r.asked, r.sentence);
            }
            OK
        }
        "estimate" => match ws.estimate_case(pos[1], set, threads) {
            Ok(e) => {
                println!("{}", e.to_json());
                OK
            }
            Err(e) => failed(e.message),
        },
        _ => {
            let Ok(n) = pos[1].parse::<u64>() else {
                return usage(format!("project {cmd} needs the number of a request, not '{}'", pos[1]));
            };
            let r = match person::open_request(root, n) {
                Ok(r) => r,
                Err(e) => return failed(e.message),
            };
            let verb = if cmd == "release" { "Release" } else { "Refuse" };
            match asked_in_a_terminal(&format!("{verb} request {n}: {}", r.sentence), &n.to_string()) {
                Err(m) => failed(m),
                Ok(false) => failed("not confirmed; the request stays open".into()),
                Ok(true) => {
                    let done = match cmd {
                        "release" => person::release(root, n, &origin),
                        _ => person::refuse(root, n, &origin),
                    };
                    match done {
                        Ok(_) => OK,
                        Err(e) => failed(e.message),
                    }
                }
            }
        }
    }
}

/// The usage of `project migrate-case`.
const MIGRATE_USAGE: &str = "project migrate-case <dir> <case> [--name <name>] [--reason <text>]";

/// `project migrate-case`: the workspace method's result as one JSON line (exit 0); a refusal as `{code, message, data}` on
/// stderr (exit 1); a usage error exit 2.
fn cmd_migrate(args: &[String]) -> u8 {
    use serde_json::{json, Map, Value};
    let mut pos: Vec<&str> = Vec::new();
    let mut a = Map::new();
    let mut it = args.iter();
    while let Some(x) = it.next() {
        match x.strip_prefix("--") {
            None => pos.push(x),
            Some(key @ ("name" | "reason")) => {
                let Some(v) = it.next() else {
                    return usage_error(&format!("{x} needs a value"));
                };
                if a.insert(key.into(), json!(v)).is_some() {
                    return usage_error(&format!("{x} given twice"));
                }
            }
            Some(_) => return usage_error(&format!("unknown option '{x}' ({MIGRATE_USAGE})")),
        }
    }
    let [dir, case] = pos[..] else {
        return usage_error(&format!(
            "project migrate-case takes a folder and a case ({MIGRATE_USAGE})"
        ));
    };
    a.insert("case".into(), json!(case));
    let ws = match rcfd_workspace::Workspace::open(Path::new(dir)) {
        Ok(w) => w.with_actor(rcfd_workspace::journal::Actor::this_process(CLI)),
        Err(e) => {
            eprintln!("error: {e}");
            return FAIL;
        }
    };
    match ws.migrate_case(&Value::Object(a)) {
        Ok(v) => {
            println!("{v}");
            OK
        }
        Err(e) if e.code == -32602 => usage_error(&format!("{dir}: {}", e.message)),
        Err(e) => {
            eprintln!("{}", json!({"code": e.code, "message": e.message, "data": e.data}));
            FAIL
        }
    }
}

/// The usage of `project build-mesh`.
const BUILD_USAGE: &str =
    "project build-mesh <dir> <name> (--family <family> [--param <key=value>]... | --verify) [--reason <text>]";

/// `project build-mesh`: the project tool `build_mesh` with its arguments; the answer as one JSON line, a refusal as one JSON
/// line on stderr with exit status 1. A value is read as JSON and, where it is none, as text.
fn cmd_build_mesh(args: &[String]) -> u8 {
    use serde_json::{json, Map, Value};
    let mut pos: Vec<&str> = Vec::new();
    let (mut a, mut params) = (Map::new(), Map::new());
    let mut it = args.iter();
    while let Some(x) = it.next() {
        let Some(key) = x.strip_prefix("--") else {
            pos.push(x);
            continue;
        };
        if key == "verify" {
            a.insert("verify".into(), json!(true));
            continue;
        }
        if !matches!(key, "family" | "param" | "reason") {
            return usage_error(&format!("unknown option '{x}' ({BUILD_USAGE})"));
        }
        let Some(v) = it.next() else {
            return usage_error(&format!("{x} needs a value"));
        };
        let twice = if key == "param" {
            let Some((k, v)) = v.split_once('=') else {
                return usage_error(&format!("--param takes key=value, not '{v}'"));
            };
            let value = serde_json::from_str(v).unwrap_or_else(|_| json!(v));
            params.insert(k.to_string(), value).is_some()
        } else {
            a.insert(key.into(), json!(v)).is_some()
        };
        if twice {
            return usage_error(&format!("{x} given twice"));
        }
    }
    let [dir, name] = pos[..] else {
        return usage_error(&format!("project build-mesh takes a folder and a name ({BUILD_USAGE})"));
    };
    a.insert("name".into(), json!(name));
    if !params.is_empty() {
        a.insert("params".into(), Value::Object(params));
    }
    let ws = match rcfd_workspace::Workspace::open(Path::new(dir)) {
        Ok(w) => w.with_actor(rcfd_workspace::journal::Actor::this_process(CLI)),
        Err(e) => {
            eprintln!("error: {e}");
            return FAIL;
        }
    };
    match ws.build_mesh(&Value::Object(a)) {
        Ok(v) => {
            println!("{v}");
            OK
        }
        Err(e) if e.code == -32602 => usage_error(&format!("{dir}: {}", e.message)),
        Err(e) => {
            eprintln!("{}", json!({"code": e.code, "message": e.message, "data": e.data}));
            FAIL
        }
    }
}
