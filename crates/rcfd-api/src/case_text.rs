//! Smallest-change edits of case files: the write rule of `edit_case` (ADR 0135 amendment 1 item 5), moved here from
//! `rcfd-mcp` (ADR 0185 E2) so that every writer of a case can use it, and from `rcfd-workspace` into `rcfd-api` (ADR 0737
//! P4) so that the service's `case.save` writes by the same rule; `rcfd_workspace::case_text` re-exports it.
//!
//! A TOML case gets the `key = value` line of each dotted setting replaced in place (comments and layout kept), or
//! added to its table; a JSON case gets the value set in its parsed document. The caller re-parses the result and
//! compares it with the expected settings tree; anything this module cannot place returns `None` and the caller
//! refuses the edit (`edit_case`) or writes the whole text it was given (`save_case` in its `Lines` form, ADR 0185 Q2),
//! so a wrong guess here can never reach the disk.

use crate::case::Case;
use serde_json::Value;
use std::path::Path;

/// `value` as a TOML literal (`None` for `null`, which TOML cannot write).
pub fn toml_literal(value: &Value) -> Option<String> {
    Some(match value {
        Value::Null => return None,
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        // JSON string escapes are a subset of TOML basic-string escapes
        Value::String(s) => serde_json::to_string(s).ok()?,
        Value::Array(a) => {
            let items: Option<Vec<String>> = a.iter().map(toml_literal).collect();
            format!("[{}]", items?.join(", "))
        }
        Value::Object(o) => {
            let items: Option<Vec<String>> = o
                .iter()
                .map(|(k, v)| Some(format!("{} = {}", key_literal(k), toml_literal(v)?)))
                .collect();
            if o.is_empty() {
                "{}".into()
            } else {
                format!("{{ {} }}", items?.join(", "))
            }
        }
    })
}

fn bare(k: &str) -> bool {
    !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub(crate) fn key_literal(k: &str) -> String {
    if bare(k) {
        k.to_string()
    } else {
        serde_json::to_string(k).unwrap_or_default()
    }
}

/// A dotted key as written in the file (`a . "b"` -> `a.b`); `None` if it has a form this module does not read.
pub(crate) fn read_key(s: &str) -> Option<String> {
    let mut parts = Vec::new();
    for p in s.split('.') {
        let p = p.trim();
        let p = if p.len() >= 2
            && ((p.starts_with('"') && p.ends_with('"')) || (p.starts_with('\'') && p.ends_with('\'')))
        {
            &p[1..p.len() - 1]
        } else if bare(p) {
            p
        } else {
            return None;
        };
        if p.contains(['"', '\'', '\\']) {
            return None;
        }
        parts.push(p.to_string());
    }
    Some(parts.join("."))
}

/// The table a header line opens (`[a.b]` -> `a.b`); `Some(None)` for an array-of-tables header, `None` for no header.
pub(crate) fn header(line: &str) -> Option<Option<String>> {
    let t = line.trim();
    if t.starts_with("[[") {
        return Some(None);
    }
    let inner = t.strip_prefix('[')?;
    let end = inner.find(']')?;
    let rest = inner[end + 1..].trim();
    if !(rest.is_empty() || rest.starts_with('#')) {
        return Some(None);
    }
    Some(read_key(&inner[..end]))
}

/// Byte range of the value of `key = value` on one line, and whether the value is complete on that line.
pub(crate) fn value_span(line: &str) -> Option<(usize, usize)> {
    let eq = line.find('=')?;
    let b = line.as_bytes();
    let start = eq + 1 + (line[eq + 1..].len() - line[eq + 1..].trim_start().len());
    let rest = &line[start..];
    if rest.starts_with("\"\"\"") || rest.starts_with("'''") {
        return None; // multi-line string
    }
    let (mut depth, mut i) = (0i32, start);
    let mut end = b.len();
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
                if i >= b.len() {
                    return None;
                }
            }
            b'\'' => {
                i += 1;
                while i < b.len() && b[i] != b'\'' {
                    i += 1;
                }
                if i >= b.len() {
                    return None;
                }
            }
            b'[' | b'{' => depth += 1,
            b']' | b'}' => depth -= 1,
            b'#' if depth == 0 => {
                end = i;
                break;
            }
            _ => {}
        }
        i += 1;
    }
    if depth != 0 {
        return None; // a value that continues on the next line
    }
    let trimmed_end = start + line[start..end].trim_end().len();
    Some((start, trimmed_end))
}

/// For each line of a TOML `text`, whether it begins outside a value written over several lines (ADR 1809 D7): a row of
/// numbers in a list is no header, and a line of a long string no setting.
pub(crate) fn top_lines(text: &str) -> Vec<bool> {
    let b = text.as_bytes();
    let mut out = vec![true];
    let (mut i, mut depth) = (0, 0i32);
    let mut open: &[u8] = b""; // the quotes that end the string we are in
    while i < b.len() {
        let rest = &b[i..];
        if !open.is_empty() {
            if rest.starts_with(open) {
                i += open.len();
                // a long string may end in one or two quotes of its own
                while open.len() == 3 && b.get(i) == Some(&open[0]) {
                    i += 1;
                }
                open = b"";
                continue;
            }
            match b[i] {
                b'\\' if open[0] == b'"' && b.get(i + 1).is_some_and(|c| *c != b'\n') => i += 1,
                b'\n' => {
                    if open.len() == 1 {
                        open = b""; // no TOML; the line rule goes on
                    }
                    out.push(open.is_empty() && depth == 0);
                }
                _ => {}
            }
            i += 1;
            continue;
        }
        match b[i] {
            q @ (b'"' | b'\'') => {
                open = if rest.starts_with(&[q; 3]) {
                    &rest[..3]
                } else {
                    &rest[..1]
                };
                i += open.len() - 1;
            }
            b'#' => i += rest.iter().position(|c| *c == b'\n').unwrap_or(rest.len()) - 1,
            b'[' | b'{' => depth += 1,
            b']' | b'}' => depth -= 1,
            b'\n' => out.push(depth == 0),
            _ => {}
        }
        i += 1;
    }
    out
}

/// Set dotted `path` to `value` in TOML `text`; `None` when the place cannot be found with confidence.
pub fn toml_set(text: &str, path: &str, value: &Value) -> Option<String> {
    let lit = toml_literal(value)?;
    let (table, key) = match path.rsplit_once('.') {
        Some((t, k)) => (t.to_string(), k.to_string()),
        None => (String::new(), path.to_string()),
    };
    if path.split('.').any(|s| s.is_empty()) {
        return None;
    }
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let top = top_lines(text);
    let headers: Vec<(usize, Option<String>)> = lines
        .iter()
        .enumerate()
        .filter(|(i, _)| top[*i])
        .filter_map(|(i, l)| header(l).map(|h| (i, h)))
        .collect();
    let next_header = |after: usize| headers.iter().map(|h| h.0).find(|&i| i > after).unwrap_or(lines.len());
    // [first body line, end) of the target table
    let region = if table.is_empty() {
        Some((0, headers.first().map_or(lines.len(), |h| h.0)))
    } else {
        let mut found = headers.iter().filter(|h| h.1.as_deref() == Some(table.as_str()));
        match (found.next(), found.next()) {
            (Some(h), None) => Some((h.0 + 1, next_header(h.0))),
            (None, _) => None,
            (Some(_), Some(_)) => return None, // the table appears twice: not a valid file anyway
        }
    };
    let mut out: Vec<String> = lines.iter().map(|s| s.to_string()).collect();
    match region {
        Some((s, e)) => {
            for (i, l) in lines.iter().enumerate().take(e).skip(s) {
                let t = l.trim_start();
                if !top[i] || t.starts_with('#') || t.is_empty() {
                    continue;
                }
                let Some(eq) = l.find('=') else { continue };
                if read_key(&l[..eq]).as_deref() == Some(key.as_str()) {
                    let (vs, ve) = value_span(l)?;
                    out[i] = format!("{}{}{}", &l[..vs], lit, &l[ve..]);
                    return Some(out.concat());
                }
            }
            // not present: add after the table's last non-blank line
            let mut at = s;
            for (i, l) in lines.iter().enumerate().take(e).skip(s) {
                if !l.trim().is_empty() {
                    at = i + 1;
                }
            }
            let nl = if at > 0 && !lines[at - 1].ends_with('\n') {
                "\n"
            } else {
                ""
            };
            out.insert(at, format!("{nl}{} = {lit}\n", key_literal(&key)));
            Some(out.concat())
        }
        None => {
            let mut s = text.to_string();
            if !s.is_empty() && !s.ends_with('\n') {
                s.push('\n');
            }
            let head: Vec<String> = table.split('.').map(key_literal).collect();
            s.push_str(&format!("\n[{}]\n{} = {lit}\n", head.join("."), key_literal(&key)));
            Some(s)
        }
    }
}

/// Set dotted `path` to `value` in a parsed JSON case document.
pub fn json_set(doc: &mut Value, path: &str, value: &Value) -> Option<()> {
    let segs: Vec<&str> = path.split('.').collect();
    let mut cur = doc;
    for s in &segs[..segs.len() - 1] {
        let o = cur.as_object_mut()?;
        cur = o
            .entry(s.to_string())
            .or_insert_with(|| Value::Object(Default::default()));
    }
    cur.as_object_mut()?
        .insert(segs[segs.len() - 1].to_string(), value.clone());
    Some(())
}

/// The case `text` with each `(dotted path, value)` of `set` changed in its own lines (TOML) or in its parsed document
/// (JSON, written back pretty with a final newline), in order; `None` when one of them cannot be placed. The caller still
/// re-parses the result and compares its settings with the ones it expects.
pub fn apply_sets<'a>(
    text: &str,
    is_json: bool,
    set: impl IntoIterator<Item = (&'a str, &'a Value)>,
) -> Option<String> {
    if is_json {
        let mut d = serde_json::from_str::<Value>(text).ok()?;
        for (k, v) in set {
            json_set(&mut d, k, v)?;
        }
        serde_json::to_string_pretty(&d).ok().map(|s| s + "\n")
    } else {
        let mut t = text.to_string();
        for (k, v) in set {
            t = toml_set(&t, k, v)?;
        }
        Some(t)
    }
}

/// The case file text `disk` (in the folder `dir`, data files inside `sandbox` when given) with the settings of the case
/// text `saved` placed in its own lines, if that text re-parses to the settings of `saved`; `None` otherwise (a text that
/// does not parse, a removed setting, a value that cannot be placed). The rule of `save_case`'s `Lines` form (ADR 0185
/// Q2), moved here from `rcfd-workspace` with this module (ADR 0737 P4) so that the service's `case.save` uses it too.
pub fn lines_text(dir: &Path, sandbox: Option<&Path>, is_json: bool, disk: &[u8], saved: &[u8]) -> Option<String> {
    let parse = |t: &str| {
        if is_json {
            Case::parse_json_with(t, dir, sandbox)
        } else {
            Case::parse_toml_with(t, dir, sandbox)
        }
    };
    let text = std::str::from_utf8(disk).ok()?;
    let old = parse(text).ok()?;
    let want = parse(std::str::from_utf8(saved).ok()?).ok()?.tree.to_json();
    let mut set = Vec::new();
    changed_settings(&old, &old.tree.to_json(), &want, "", &mut set)?;
    let out = apply_sets(text, is_json, set.iter().map(|(k, v)| (k.as_str(), v)))?;
    parse(&out).ok().filter(|c| c.tree.to_json() == want).map(|_| out)
}

/// The settings of `new` (a settings tree, at `prefix`) whose values differ from the case `old` (a setting under an
/// optional table that `old` does not hold is compared with the default `old` reads for it), as `(dotted path, value)`;
/// `None` when a setting of `old_tree` is missing from `new`.
fn changed_settings(
    old: &Case,
    old_tree: &Value,
    new: &Value,
    prefix: &str,
    out: &mut Vec<(String, Value)>,
) -> Option<()> {
    let join = |k: &str| {
        if prefix.is_empty() {
            k.to_string()
        } else {
            format!("{prefix}.{k}")
        }
    };
    let new = new.as_object()?;
    if let Some(o) = old_tree.as_object() {
        if o.keys().any(|k| !new.contains_key(k)) {
            return None; // a removal: the line rule cannot write it
        }
    }
    for (k, v) in new {
        let path = join(k);
        match (v.as_object(), old_tree.get(k)) {
            // a table both hold: compare inside it (a key of the old one missing from the new one is a removal)
            (Some(_), Some(sub)) if sub.is_object() => changed_settings(old, sub, v, &path, out)?,
            // a table only the new tree holds (an optional table, a new named entry): its settings one by one
            (Some(m), _) if !m.is_empty() => changed_settings(old, &Value::Null, v, &path, out)?,
            _ => {
                if old.get(&path).ok().as_ref() != Some(v) {
                    out.push((path, v.clone()));
                }
            }
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const CASE: &str = "title = \"t\" # name\n[mesh]\nnx = 16\nny = 16\n\n[physics]\nnu = 0.01   # viscosity\n\n[boundaries.lid]\nvelocity_value = [1.0, 0.0, 0.0]\n";

    #[test]
    fn replaces_in_place_and_keeps_comments() {
        let t = toml_set(CASE, "physics.nu", &json!(0.02)).unwrap();
        assert!(t.contains("nu = 0.02   # viscosity\n"), "{t}");
        let t = toml_set(CASE, "title", &json!("a \"q\"")).unwrap();
        assert!(t.starts_with("title = \"a \\\"q\\\"\" # name\n"), "{t}");
        let t = toml_set(CASE, "boundaries.lid.velocity_value", &json!([2.0, 0.0, 0.0])).unwrap();
        assert!(t.contains("velocity_value = [2.0, 0.0, 0.0]\n"), "{t}");
    }

    #[test]
    fn adds_missing_keys_and_tables() {
        let t = toml_set(CASE, "mesh.nz", &json!(1)).unwrap();
        assert!(t.contains("ny = 16\nnz = 1\n\n[physics]"), "{t}");
        let t = toml_set(CASE, "solver.max_iterations", &json!(30)).unwrap();
        assert!(t.ends_with("\n[solver]\nmax_iterations = 30\n"), "{t}");
        let t = toml_set(CASE, "description", &json!("d")).unwrap();
        assert!(
            t.starts_with("title = \"t\" # name\ndescription = \"d\"\n[mesh]"),
            "{t}"
        );
    }

    #[test]
    fn declines_what_it_cannot_place() {
        assert!(toml_set("a = [1,\n2]\n", "a", &json!(1)).is_none());
        assert!(toml_set("a = \"\"\"x\n\"\"\"\n", "a", &json!(1)).is_none());
        assert!(toml_set(CASE, "physics.nu", &Value::Null).is_none());
    }

    #[test]
    fn json_documents() {
        let mut d = json!({"physics": {"nu": 0.01}});
        json_set(&mut d, "physics.nu", &json!(0.5)).unwrap();
        json_set(&mut d, "solver.max_iterations", &json!(3)).unwrap();
        assert_eq!(d, json!({"physics": {"nu": 0.5}, "solver": {"max_iterations": 3}}));
    }
}
