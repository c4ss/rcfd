//! `rcfd post <results-dir> --along <points>` (F-1733, ADR 1789): the total pressure on cuts along a line through a duct,
//! by `rcfd_workspace::duct_line`, which the project tool `sample_field` uses too.

use crate::{flag, opt, positionals, usage_error, FAIL, OK};
use rcfd_workspace::duct_line::{along, csv, points_of, source_at, text, CUTS};
use serde_json::Value;
use std::path::Path;

const VALUE_OPTS: [&str; 7] = [
    "--along",
    "--cuts",
    "--against",
    "--case",
    "--against-case",
    "--format",
    "--out",
];

/// Exit 0 with the table, JSON or CSV on stdout or in `--out`; 1 when there is no answer; 2 on a usage error.
pub(crate) fn cmd_along(args: &[String]) -> u8 {
    let known = |a: &&String| !a.starts_with("--") || VALUE_OPTS.contains(&a.as_str()) || a.as_str() == "--json";
    if let Some(a) = args.iter().find(|a| !known(a)) {
        return usage_error(&format!("post --along has no option '{a}'"));
    }
    let pos = positionals(args, &VALUE_OPTS);
    let [dir] = pos[..] else {
        return usage_error("post --along takes exactly one results directory");
    };
    if let Some(name) = VALUE_OPTS.iter().find(|o| flag(args, o) && opt(args, o).is_none()) {
        return usage_error(&format!("{name} needs a value"));
    }
    let given = opt(args, "--along").unwrap_or_default();
    let list = if given.trim_start().starts_with('[') {
        given.to_string()
    } else {
        match std::fs::read_to_string(given) {
            Ok(t) => t,
            Err(e) => return usage_error(&format!("--along {given}: {e}")),
        }
    };
    let list: Value = match serde_json::from_str(list.trim_start_matches('\u{feff}')) {
        Ok(v) => v,
        Err(e) => return usage_error(&format!("--along is not JSON: {e}")),
    };
    let points = match points_of(&list) {
        Ok(p) => p,
        Err(e) => return usage_error(&format!("--along {e}")),
    };
    let n = match opt(args, "--cuts").map(str::parse::<usize>) {
        None => CUTS,
        Some(Ok(n)) => n,
        Some(Err(_)) => return usage_error("--cuts needs a whole number"),
    };
    let format = match (opt(args, "--format"), flag(args, "--json")) {
        (None, false) => "text",
        (None | Some("json"), true) => "json",
        (Some(f @ ("text" | "json" | "csv")), false) => f,
        (Some(f), _) => {
            return usage_error(&format!(
                "--format {f}: it is one of text, json and csv, without --json"
            ))
        }
    };
    let case = |name: &str| opt(args, name).map(Path::new);
    if case("--against-case").is_some() && opt(args, "--against").is_none() {
        return usage_error("--against-case goes with --against");
    }
    let answer = || {
        let other = match opt(args, "--against") {
            Some(o) => Some(source_at(Path::new(o), case("--against-case"))?),
            None => None,
        };
        along(&source_at(Path::new(dir), case("--case"))?, other.as_ref(), &points, n)
    };
    let v = match answer() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {}", e.message);
            return FAIL;
        }
    };
    let body = match format {
        "json" => format!("{v:#}\n"),
        "csv" => csv(&v),
        _ => text(&v),
    };
    match opt(args, "--out") {
        None => print!("{body}"),
        Some(p) => {
            if let Err(e) = std::fs::write(p, body) {
                eprintln!("error: {p}: {e}");
                return FAIL;
            }
            println!("wrote {p}");
        }
    }
    OK
}
