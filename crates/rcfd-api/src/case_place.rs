//! The settings of one `edit_case`, each placed in the file by itself (F-1753, ADR 1809): a table that the file does not
//! have yet is written as its own `[a.b]` behind its nearest kin, a table that is there gets its differences, and a setting
//! that cannot be written comes back with its reason. Every other line stays byte for byte; what was written is read again
//! and compared with the document that is wanted, so a wrong guess is a refusal and never a wrong file.

use crate::case::Case;
use crate::case_text::{header, json_set, key_literal, read_key, toml_literal, top_lines, value_span};
use crate::feature_toggle::{at, document};
use rcfd_core::settings::{Kind, Schema};
use serde_json::{Map, Value};

/// A setting that cannot be written, with its reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocked {
    /// The setting as it was given.
    pub setting: String,
    /// Why not, and what would work where something does.
    pub reason: String,
}

/// The case `text` with the settings of `set` that can be written, in order, and the others.
pub fn place(text: &str, is_json: bool, set: &Map<String, Value>) -> (String, Vec<Blocked>) {
    let (mut now, mut blocked) = (text.to_string(), Vec::new());
    for (setting, value) in set {
        match one(&now, is_json, setting, value) {
            Ok(t) => now = t,
            Err(reason) => blocked.push(Blocked {
                setting: setting.clone(),
                reason,
            }),
        }
    }
    (now, blocked)
}

/// The entry of a table of named entries that `path` itself names is made when it is not there (ADR 1809 D1); `Case::set`
/// makes the one of `<table>.<name>.<field>`.
pub fn new_entry(case: &mut Case, path: &str) -> rcfd_core::Result<()> {
    let Some((table, name)) = path.rsplit_once('.') else {
        return Ok(());
    };
    let named = |s: &Schema| matches!(s.kind, Kind::Named(_));
    if case.tree.schema_at(table).is_ok_and(named) && case.get(path).is_err() {
        if let Some((outer, _)) = table.rsplit_once('.') {
            new_entry(case, outer)?;
        }
        case.tree.add_named(table, name)?;
    }
    Ok(())
}

/// The line that tells a new entry, with the names `had` that were there.
pub fn entry_line(path: &str, had: Option<&Map<String, Value>>) -> String {
    let names: Vec<&str> = had.into_iter().flatten().map(|(k, _)| k.as_str()).collect();
    let had = if names.is_empty() {
        "none".into()
    } else {
        names.join(", ")
    };
    format!("'{path}' is a new entry; the file has {had}")
}

/// The entries of named tables that the settings `new` have and `old` have not (ADR 1809 D8).
pub fn new_entries(schema: &Schema, old: &Value, new: &Value) -> Vec<String> {
    fn walk(s: &Schema, old: Option<&Value>, new: &Value, path: &str, out: &mut Vec<String>) {
        let Some(new) = new.as_object() else { return };
        let old = old.and_then(Value::as_object);
        for (k, v) in new {
            let was = old.and_then(|o| o.get(k));
            let p = if path.is_empty() {
                k.clone()
            } else {
                format!("{path}.{k}")
            };
            match &s.kind {
                Kind::Named(_) if was.is_none() => out.push(entry_line(&p, old)),
                Kind::Named(item) => walk(item, was, v, &p, out),
                Kind::Object(fields) => {
                    if let Some(f) = fields.iter().find(|f| f.name == *k) {
                        walk(&f.schema, was, v, &p, out);
                    }
                }
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(schema, Some(old), new, "", &mut out);
    out
}

/// Equal, with numbers compared as numbers (1 and 1.0 are one value).
fn alike(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x == y || (x.is_f64() || y.is_f64()) && x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| alike(x, y)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| alike(v, w)))
        }
        _ => a == b,
    }
}

fn has_null(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Array(a) => a.iter().any(has_null),
        Value::Object(o) => o.values().any(has_null),
        _ => false,
    }
}

fn one(text: &str, is_json: bool, path: &str, value: &Value) -> Result<String, String> {
    let old = document(text, is_json).ok_or("the file cannot be read")?;
    let mut want = old.clone();
    let set = json_set(&mut want, path, value);
    if is_json {
        set.ok_or_else(|| why(text, &old, path, value))?;
        let out = serde_json::to_string_pretty(&want).map_err(|e| e.to_string())?;
        return Ok(out + "\n");
    }
    if has_null(value) {
        return Err("null is not a value of a TOML file, and edit_case takes no setting out".into());
    }
    let out = match value.as_object() {
        Some(table) => set_table(text, &old, path, table)?,
        None => set_line(text, path, value),
    };
    out.filter(|t| set.is_some() && document(t, false).is_some_and(|d| alike(&d, &want)))
        .ok_or_else(|| why(text, &old, path, value))
}

/// The setting `path` in its line, or in a new line of its table, or in a new table.
fn set_line(text: &str, path: &str, value: &Value) -> Option<String> {
    let lit = toml_literal(value)?;
    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
    if let Some((n, whole)) = written(text, path) {
        let line = lines[n - 1];
        let (from, to) = value_span(line).filter(|_| whole)?;
        let new = format!("{}{lit}{}", &line[..from], &line[to..]);
        lines[n - 1] = &new;
        return Some(lines.concat());
    }
    let (table, key) = path.rsplit_once('.').unwrap_or(("", path));
    let new = format!("{} = {lit}", key_literal(key));
    let heads = headers(text);
    // the first line of the table and the header that ends it
    let (start, next) = match heads.iter().position(|(_, h)| h.as_deref() == Some(table)) {
        _ if table.is_empty() => (0, heads.first()),
        Some(k) => (heads[k].0 + 1, heads.get(k + 1)),
        None => return insert(text, table, &[format!("[{}]", quoted(table)), new]),
    };
    let mut at = behind(&lines, start, next.map(|h| h.0));
    if at == start {
        // nothing but comments: below them
        let end = next.map_or(lines.len(), |h| h.0);
        at = (start..end)
            .rev()
            .find(|i| !lines[*i].trim().is_empty())
            .map_or(start, |i| i + 1);
    }
    let eol = line_end(text);
    let gap = if at > 0 && !lines[at - 1].ends_with('\n') {
        eol
    } else {
        ""
    };
    Some(format!(
        "{}{gap}{new}{eol}{}",
        lines[..at].concat(),
        lines[at..].concat()
    ))
}

/// The line ends of `text`.
fn line_end(text: &str) -> &'static str {
    match text.split_once('\n') {
        Some((first, _)) if first.ends_with('\r') => "\r\n",
        _ => "\n",
    }
}

/// The line behind the last one of a table that begins at `start`. The comments directly above the `next` header are that
/// header's, and the blank lines above them stay with it.
fn behind(lines: &[&str], start: usize, next: Option<usize>) -> usize {
    let mut i = next.unwrap_or(lines.len());
    while next.is_some() && i > start && lines[i - 1].trim_start().starts_with('#') {
        i -= 1;
    }
    while i > start && lines[i - 1].trim().is_empty() {
        i -= 1;
    }
    i
}

/// The table `path` with the settings `table`; `Ok(None)` when it cannot be placed.
fn set_table(text: &str, old: &Value, path: &str, table: &Map<String, Value>) -> Result<Option<String>, String> {
    let Some(there) = at(old, path) else {
        let mut lines = Vec::new();
        return Ok(table_lines(path, table, &mut lines).and_then(|()| insert(text, path, &lines)));
    };
    if written(text, path).is_some() {
        return Ok(set_line(text, path, &Value::Object(table.clone()))); // inline
    }
    let Some(there) = there.as_object() else {
        return Ok(None);
    };
    let left: Vec<String> = there
        .keys()
        .filter(|k| !table.contains_key(*k))
        .map(|k| format!("'{path}.{k}'"))
        .collect();
    if !left.is_empty() {
        return Err(format!(
            "the value leaves out {}, which the file has, and edit_case takes nothing out; give only what is new or changes, by its own path such as '{path}.<name>'",
            left.join(", ")
        ));
    }
    let mut now = text.to_string();
    for (k, v) in table {
        if !there.get(k).is_some_and(|w| alike(v, w)) {
            let key = format!("{path}.{k}");
            now = one(&now, false, &key, v).map_err(|r| format!("at '{key}': {r}"))?;
        }
    }
    Ok(Some(now))
}

/// The lines of a new table: its own settings, then the tables in it.
fn table_lines(path: &str, table: &Map<String, Value>, out: &mut Vec<String>) -> Option<()> {
    let (inner, own): (Vec<_>, Vec<_>) = table.iter().partition(|(_, v)| v.is_object());
    if !own.is_empty() || inner.is_empty() {
        out.push(format!("[{}]", quoted(path)));
        for (k, v) in own {
            out.push(format!("{} = {}", key_literal(k), toml_literal(v)?));
        }
    }
    for (k, v) in inner {
        if !out.is_empty() {
            out.push(String::new());
        }
        table_lines(&format!("{path}.{k}"), v.as_object()?, out)?;
    }
    Some(())
}

fn quoted(path: &str) -> String {
    path.split('.').map(key_literal).collect::<Vec<_>>().join(".")
}

/// The header lines of `text`, each with the table it opens where that can be read.
fn headers(text: &str) -> Vec<(usize, Option<String>)> {
    let top = top_lines(text);
    let path = |l: &str| match l.trim().strip_prefix("[[") {
        Some(rest) => rest.split_once("]]").and_then(|(p, _)| read_key(p)),
        None => header(l).flatten(),
    };
    let lines = text.split_inclusive('\n').enumerate();
    let open = lines.filter(|(i, l)| top[*i] && l.trim_start().starts_with('['));
    open.map(|(i, l)| (i, path(l))).collect()
}

/// `text` with the `block` of the new table `path` behind the last table of its nearest kin, or at the end (ADR 1809 D3).
fn insert(text: &str, path: &str, block: &[String]) -> Option<String> {
    let segs: Vec<&str> = path.split('.').collect();
    if segs.iter().any(|s| s.is_empty()) {
        return None;
    }
    let eol = line_end(text);
    let block: String = block.iter().map(|l| format!("{l}{eol}")).collect();
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let heads = headers(text);
    let kin = (1..=segs.len()).rev().find_map(|n| {
        let p = segs[..n].join(".");
        heads.iter().rposition(|(_, h)| {
            let rest = h.as_deref().and_then(|h| h.strip_prefix(p.as_str()));
            rest.is_some_and(|r| r.is_empty() || r.starts_with('.'))
        })
    });
    let Some((own, next)) = kin.and_then(|k| Some((heads[k].0, heads.get(k + 1)?.0))) else {
        let gap = if text.is_empty() || text.ends_with('\n') {
            ""
        } else {
            eol
        };
        return Some(format!("{text}{gap}{eol}{block}"));
    };
    let at = behind(&lines, own + 1, Some(next));
    let gap = if lines[at].trim().is_empty() { "" } else { eol };
    Some(format!(
        "{}{eol}{block}{gap}{}",
        lines[..at].concat(),
        lines[at..].concat()
    ))
}

/// Where the file gives `path` a value (`key = ...`, also with a dotted key): the line, counted from 1, and whether the
/// value ends on it.
fn written(text: &str, path: &str) -> Option<(usize, bool)> {
    assigned(text).find_map(|(n, p, whole)| (p == path).then_some((n, whole)))
}

/// The settings that the lines of the file write, each with its line and whether its value ends there.
fn assigned(text: &str) -> impl Iterator<Item = (usize, String, bool)> + '_ {
    let (top, heads) = (top_lines(text), headers(text));
    let mut table = Some(String::new());
    text.split_inclusive('\n').enumerate().filter_map(move |(i, l)| {
        if let Some((_, h)) = heads.iter().find(|h| h.0 == i) {
            table.clone_from(h);
            return None;
        }
        if !top[i] || l.trim_start().starts_with('#') {
            return None;
        }
        let key = read_key(&l[..l.find('=')?])?;
        let path = match table.as_deref()? {
            "" => key,
            t => format!("{t}.{key}"),
        };
        Some((i + 1, path, value_span(l).is_some()))
    })
}

/// Why `path` cannot be set to `value` in `text`, whose document is `old`.
fn why(text: &str, old: &Value, path: &str, value: &Value) -> String {
    if let Some((line, whole)) = written(text, path) {
        return match whole {
            false => format!("its value is written over several lines (from line {line})"),
            true => format!("line {line}, which holds it, cannot be read"),
        };
    }
    let segs: Vec<&str> = path.split('.').collect();
    for n in (1..segs.len()).rev() {
        let p = segs[..n].join(".");
        match at(old, &p) {
            Some(Value::Object(_)) | None => {}
            Some(Value::Array(_)) => return format!("'{p}' is a list; give '{p}' as a whole"),
            Some(_) => return format!("'{p}' holds a value and not a table"),
        }
        if let Some((line, whole)) = written(text, &p) {
            return match whole {
                true => format!(
                    "'{p}' is written as one value on line {line}; give '{p}' as a whole, with its other settings"
                ),
                false => format!("'{p}' is written as one value over several lines (from line {line})"),
            };
        }
    }
    let table = if value.is_object() {
        path
    } else {
        path.rsplit_once('.').map_or("", |p| p.0)
    };
    let near = |p: &str| p.strip_prefix(table).is_some_and(|r| r.starts_with('.'));
    if let Some((line, p, _)) = assigned(text).find(|(_, p, _)| near(p)) {
        return format!(
            "the file writes '{p}' as it does on line {line}, and edit_case adds nothing beside a dotted key"
        );
    }
    "its place in the file was not found".into()
}
