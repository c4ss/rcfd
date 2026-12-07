//! The feature registry's switches turned on and off in a TOML case text (ADR 0956 D4, ADR 0960 D1, ADR 0965 D4): the
//! test helpers of the registry tests, by the rule of `edit_case` (`case_text::toml_set`). TOML only.
#![allow(dead_code)]

use rcfd_api::features::{Feature, Off};
use serde_json::Value;

/// The table path a TOML header line opens (`[a."b"]` -> `a.b`), `None` for any other line and for an array of tables.
fn toml_header(line: &str) -> Option<String> {
    let t = line.trim();
    if t.starts_with("[[") {
        return None;
    }
    let inner = t.strip_prefix('[')?;
    let end = inner.find(']')?;
    let parts: Vec<String> = inner[..end]
        .split('.')
        .map(|p| p.trim().trim_matches('"').trim_matches('\'').to_string())
        .collect();
    Some(parts.join("."))
}

/// The key of a `key = value` line, `None` for a blank line, a comment or a header.
fn toml_line_key(line: &str) -> Option<String> {
    let t = line.trim_start();
    if t.is_empty() || t.starts_with('#') || t.starts_with('[') {
        return None;
    }
    let eq = t.find('=')?;
    Some(t[..eq].trim().trim_matches('"').trim_matches('\'').to_string())
}

/// The case text with the feature's switch set (ADR 0956 D4), by the rule of `edit_case` (`case_text::toml_set`): a switch
/// off at a value gets `value` at its key; an `empty` switch takes `{entry: {key: value}}` and sets each key of each entry.
/// TOML only; `None` for another switch form or a key that cannot be placed.
pub fn switch_set(text: &str, feature: &Feature, value: &Value) -> Option<String> {
    let path = &feature.switch.path;
    match &feature.switch.off {
        Off::Value(_) => rcfd_api::case_text::toml_set(text, path, value),
        Off::Empty => {
            let mut t = text.to_string();
            for (entry, keys) in value.as_object()? {
                for (k, v) in keys.as_object()? {
                    t = rcfd_api::case_text::toml_set(&t, &format!("{path}.{entry}.{k}"), v)?;
                }
            }
            Some(t)
        }
        Off::Absent => None,
    }
}

/// The case text with the feature's switch cleared (ADR 0956 D4): a switch off at a value loses the line of its key, and its
/// table's header (with one blank line before it) when no key line is left in the table; an `empty` switch loses every table
/// under its path, each with one blank line before it. The key then holds its schema default, the off value. TOML only;
/// `None` when there is nothing to clear.
pub fn switch_clear(text: &str, feature: &Feature) -> Option<String> {
    let path = &feature.switch.path;
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut keep = vec![true; lines.len()];
    // the table each line belongs to, with the index of its header line
    let mut table: Vec<(String, Option<usize>)> = Vec::with_capacity(lines.len());
    let mut cur: (String, Option<usize>) = (String::new(), None);
    for (i, l) in lines.iter().enumerate() {
        if let Some(h) = toml_header(l) {
            cur = (h, Some(i));
        } else if l.trim_start().starts_with("[[") {
            cur = ("[[".to_string(), Some(i));
        }
        table.push(cur.clone());
    }
    let is_header = |i: usize| table[i].1 == Some(i);
    let drop_blank_before = |keep: &mut [bool], h: usize| {
        if h > 0 && lines[h - 1].trim().is_empty() && keep[h - 1] {
            keep[h - 1] = false;
        }
    };
    match &feature.switch.off {
        Off::Value(_) => {
            let (tab, key) = path.rsplit_once('.')?;
            let i = (0..lines.len())
                .find(|&i| table[i].0 == tab && !is_header(i) && toml_line_key(lines[i]).as_deref() == Some(key))?;
            keep[i] = false;
            let h = table[i].1;
            let left = (0..lines.len())
                .any(|j| j != i && table[j].1 == h && !is_header(j) && toml_line_key(lines[j]).is_some());
            if let (Some(h), false) = (h, left) {
                keep[h] = false;
                drop_blank_before(&mut keep, h);
            }
        }
        Off::Empty => {
            let under = format!("{path}.");
            let mut any = false;
            for i in 0..lines.len() {
                if table[i].0.starts_with(&under) {
                    keep[i] = false;
                    if is_header(i) {
                        drop_blank_before(&mut keep, i);
                    }
                    any = true;
                }
            }
            if !any {
                return None;
            }
        }
        Off::Absent => return None,
    }
    Some(lines.iter().zip(&keep).filter(|(_, k)| **k).map(|(l, _)| *l).collect())
}

/// The table each line belongs to, with the index of its header line (an array of tables counts as the table `[[`).
fn line_tables(lines: &[&str]) -> Vec<(String, Option<usize>)> {
    let mut out = Vec::with_capacity(lines.len());
    let mut cur: (String, Option<usize>) = (String::new(), None);
    for (i, l) in lines.iter().enumerate() {
        if let Some(h) = toml_header(l) {
            cur = (h, Some(i));
        } else if l.trim_start().starts_with("[[") {
            cur = ("[[".to_string(), Some(i));
        }
        out.push(cur.clone());
    }
    out
}

/// The index of the `key = value` line of `key` in table `tab`.
fn key_line(lines: &[&str], tab: &str, key: &str) -> Option<usize> {
    let table = line_tables(lines);
    (0..lines.len())
        .find(|&i| table[i].0 == tab && table[i].1 != Some(i) && toml_line_key(lines[i]).as_deref() == Some(key))
}

/// The case text with the feature's switch restored to the state of `original`, the text before [`switch_set`] (ADR 0960
/// D1). A switch off at a value: the line of its key in `original` replaces the key's line in `text`, byte for byte; when
/// `original` holds no line of the key, [`switch_clear`]. An `empty` switch: every table under its path whose entry
/// `original` does not have is removed, each with one blank line before its header; when `original` has no entry,
/// [`switch_clear`]. TOML only; `None` for an `absent` switch, when `text` holds no line of a key `original` holds, or when
/// nothing is removed.
pub fn switch_restore(text: &str, original: &str, feature: &Feature) -> Option<String> {
    let path = &feature.switch.path;
    let orig: Vec<&str> = original.split_inclusive('\n').collect();
    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
    match &feature.switch.off {
        Off::Value(_) => {
            let (tab, key) = path.rsplit_once('.')?;
            let Some(o) = key_line(&orig, tab, key) else {
                return switch_clear(text, feature);
            };
            let i = key_line(&lines, tab, key)?;
            lines[i] = orig[o];
            Some(lines.concat())
        }
        Off::Empty => {
            let under = format!("{path}.");
            let entry = |t: &str| {
                t.strip_prefix(&under)
                    .map(|r| r.split('.').next().unwrap_or("").to_string())
            };
            let kept: Vec<String> = line_tables(&orig).iter().filter_map(|(t, _)| entry(t)).collect();
            if kept.is_empty() {
                return switch_clear(text, feature);
            }
            let table = line_tables(&lines);
            let mut keep = vec![true; lines.len()];
            let mut any = false;
            for i in 0..lines.len() {
                if entry(&table[i].0).is_some_and(|e| !kept.contains(&e)) {
                    keep[i] = false;
                    if table[i].1 == Some(i) && i > 0 && lines[i - 1].trim().is_empty() && keep[i - 1] {
                        keep[i - 1] = false;
                    }
                    any = true;
                }
            }
            if !any {
                return None;
            }
            Some(lines.iter().zip(&keep).filter(|(_, k)| **k).map(|(l, _)| *l).collect())
        }
        Off::Absent => None,
    }
}

/// The case text with an `absent` switch turned on (ADR 0965 D4): each key of the object `value` set under the switch's
/// path by the rule of `edit_case` (`case_text::toml_set`), which appends a missing table at the end of the text. TOML only;
/// `None` for another switch form, an empty object or a key that cannot be placed.
pub fn table_switch_set(text: &str, feature: &Feature, value: &Value) -> Option<String> {
    if feature.switch.off != Off::Absent {
        return None;
    }
    let keys = value.as_object().filter(|o| !o.is_empty())?;
    let mut t = text.to_string();
    for (k, v) in keys {
        t = rcfd_api::case_text::toml_set(&t, &format!("{}.{k}", feature.switch.path), v)?;
    }
    Some(t)
}

/// The case text with an `absent` switch restored to `original`, the text before [`table_switch_set`] (ADR 0965 D4): every
/// line of a table at the switch's path or under it is removed, each header with one blank line before it. TOML only; `None`
/// for another switch form, when `original` holds a table at the path or under it, or when nothing is removed.
pub fn table_switch_restore(text: &str, original: &str, feature: &Feature) -> Option<String> {
    if feature.switch.off != Off::Absent {
        return None;
    }
    let path = &feature.switch.path;
    let under = format!("{path}.");
    let at_path = |t: &str| t == path.as_str() || t.starts_with(&under);
    let orig: Vec<&str> = original.split_inclusive('\n').collect();
    if line_tables(&orig).iter().any(|(t, _)| at_path(t)) {
        return None;
    }
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let table = line_tables(&lines);
    let mut keep = vec![true; lines.len()];
    let mut any = false;
    for i in 0..lines.len() {
        if at_path(&table[i].0) {
            keep[i] = false;
            if table[i].1 == Some(i) && i > 0 && lines[i - 1].trim().is_empty() && keep[i - 1] {
                keep[i - 1] = false;
            }
            any = true;
        }
    }
    if !any {
        return None;
    }
    Some(lines.iter().zip(&keep).filter(|(_, k)| **k).map(|(l, _)| *l).collect())
}
