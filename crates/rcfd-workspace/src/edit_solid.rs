//! `edit_case` of a solid case file (F-1613, ADR 1696): the settings are placed in the file's own lines as those of a flow
//! case are, and the edited text passes the check of `validate_case` before anything is written.

use crate::case_text::{apply_sets, json_set};
use crate::journal::{change, put_list};
use crate::{err, project_error as perr, RpcError, Workspace, VALIDATION};
use rcfd_api::case::locate_line;
use rcfd_api::feature_toggle::{at, document, with_raw};
use rcfd_api::solid_case::{top_level_names, SolidCase};
use rcfd_api::validate_case::nearest;
use rcfd_project::atomic;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Map, Value};
use std::path::Path;

/// The errors a refusal gives in words.
const NAMED: usize = 10;

/// The settings of `text` (its document is `raw`) as the case reads them, or as written where it cannot be read.
fn settings(text: &str, raw: &Value, base: &Path) -> Value {
    SolidCase::parse_toml_in(text, base).map_or_else(|_| raw.clone(), |c| with_raw(&c.tree.to_json(), raw))
}

/// `text` with the comments behind its table headers left out, which `locate_line` does not read; the lines stay.
fn plain_headers(text: &str) -> String {
    let cut = |l: &str| match l.trim_start().starts_with('[') {
        true => l.split('#').next().unwrap_or(l).to_string(),
        false => l.to_string(),
    };
    text.lines().map(cut).collect::<Vec<_>>().join("\n")
}

/// The nearest names to an unknown setting, by the names its message gives; at the top level the case has more tables than
/// the schema that the message comes from.
fn near(path: &str, message: &str) -> Option<Vec<String>> {
    let (_, known) = message.split_once("unknown setting '")?.1.split_once("(known: ")?;
    let mut names: Vec<String> = known.trim_end_matches(')').split(", ").map(String::from).collect();
    if !path.contains('.') {
        names.extend(top_level_names().into_keys());
        names.sort();
        names.dedup();
    }
    Some(nearest(path.rsplit('.').next().unwrap_or(path), &names))
}

/// The entries of named tables that `set` adds to the document `old`, each with the names that were there.
fn new_entries(old: &Value, set: &Map<String, Value>) -> Vec<String> {
    let tables = top_level_names();
    let mut out = Vec::new();
    for k in set.keys() {
        let segs: Vec<&str> = k.split('.').collect();
        let [table, name, _, ..] = segs[..] else { continue };
        let there = old.get(table).and_then(Value::as_object);
        if tables.get(table) == Some(&true) && !there.is_some_and(|t| t.contains_key(name)) {
            let names: Vec<&str> = there.into_iter().flatten().map(|(k, _)| k.as_str()).collect();
            let had = if names.is_empty() {
                "none".into()
            } else {
                names.join(", ")
            };
            let line = format!("'{table}.{name}' is a new entry; the file has {had}");
            if !out.contains(&line) {
                out.push(line);
            }
        }
    }
    out
}

/// A solid case file that `edit_case` was asked to change, its hash checked.
pub(crate) struct SolidEdit<'a> {
    pub(crate) path: &'a Path,
    pub(crate) norm: &'a str,
    pub(crate) text: &'a str,
    pub(crate) set: &'a Map<String, Value>,
    pub(crate) dry_run: bool,
    pub(crate) reason: Option<String>,
}

impl Workspace {
    pub(crate) fn edit_solid(&self, edit: SolidEdit) -> Result<Value, RpcError> {
        let SolidEdit { path, norm, text, .. } = edit;
        let set = edit.set;
        let root = self.project.root();
        let base = path.parent().unwrap_or(root);
        let Some(old) = document(text, false) else {
            return Err(err(VALIDATION, format!("{norm}: the file is not valid TOML")));
        };
        let mut want = old.clone();
        let placed = set.iter().all(|(k, v)| json_set(&mut want, k, v).is_some());
        let new_text = placed
            .then(|| apply_sets(text, false, set.iter().map(|(k, v)| (k.as_str(), v))))
            .flatten()
            .filter(|t| document(t, false).as_ref() == Some(&want));
        let Some(new_text) = new_text else {
            let keys: Vec<&String> = set.keys().collect();
            return Err(RpcError {
                code: VALIDATION,
                message: format!(
                    "{norm}: edit_case cannot set {keys:?} in the file's own lines (for example a value written over several lines, a table written inline, or a key below a value); nothing was written: edit the file by hand"
                ),
                data: Some(json!({"settings": keys, "values": set})),
            });
        };
        let checked = self.check_revision(path, new_text.as_bytes().to_vec())?;
        if checked.refuses() {
            let (_, mut data) = checked.found(json!({}));
            let plain = plain_headers(&new_text);
            let mut named = Vec::new();
            for d in data["diagnostics"].as_array_mut().into_iter().flatten() {
                let s = |k: &str| d[k].as_str().unwrap_or_default().to_string();
                let (code, key, mut message) = (s("code"), s("path"), s("message"));
                if let Some(l) = locate_line(&plain, &key) {
                    d["line"] = json!(l);
                }
                if let Some(n) = near(&key, &message) {
                    message = format!("{message}; nearest: {}", n.join(", "));
                    d["nearest"] = json!(n);
                }
                let line = d["line"].as_u64().map_or(String::new(), |l| format!(", line {l}"));
                named.push(format!("{code} at {key}{line}: {message}"));
            }
            named.truncate(NAMED);
            named.extend(new_entries(&old, set));
            return Err(RpcError {
                code: VALIDATION,
                message: format!(
                    "{norm}: the edited case is not valid; nothing was written: {}",
                    named.join("; ")
                ),
                data: Some(data),
            });
        }
        let (before, after) = (settings(text, &old, base), settings(&new_text, &want, base));
        let values: Map<String, Value> = set
            .keys()
            .map(|k| (k.clone(), at(&after, k).cloned().unwrap_or_default()))
            .collect();
        let old_hash = hash_bytes(text.as_bytes());
        if !edit.dry_run {
            let mut extra = self.origin("edit_case", edit.reason).fields();
            let changes = set
                .keys()
                .map(|k| change(k, at(&before, k).cloned(), at(&after, k).cloned()))
                .collect();
            put_list(&mut extra, "changes", changes);
            atomic::replace_if_hash_with(root, norm, Some(&old_hash), new_text.as_bytes(), "edit_case", extra)
                .map_err(perr)?;
            // F-1034 D2: the write stands without its revision (start_run keeps it again)
            let _ = self.pass(&checked, None);
        }
        let mut out = json!({"path": norm, "written": !edit.dry_run, "valid": true, "form": "minimal", "old_hash": old_hash,
            "new_hash": hash_bytes(new_text.as_bytes()), "values": values, "kind": "solid"});
        let new = new_entries(&old, set);
        if !new.is_empty() {
            out["new_entries"] = json!(new);
        }
        Ok(out)
    }
}
