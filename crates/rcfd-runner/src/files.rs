//! The files that `set` entries bring into a case stay inside the project (F-1603, ADR 1688): the one table of the settings
//! that name a file or folder, and the one question. Every way in asks it before anything is opened, queued or written; the
//! store asks it once more where a run folder is made. What the case file itself names is the business of its own check.

use rcfd_project::paths::outside;
use serde_json::Value;
use std::path::Path;

/// The settings of a flow case that name a file or folder; `*` stands for any name. `crates/rcfd-api/tests/set_files_f1603.rs`
/// holds them against the schema.
pub const FILE_KEYS: [&str; 13] = [
    "mesh.file",
    "dynamic_mesh.meshes.*.file",
    "restart.from",
    "restart.source_case",
    "chemistry.mechanism",
    "chemistry.thermo",
    "fluid.thermo",
    "tables.*.file",
    "udf.*.file",
    "motions.*.inertia_from.solid_case",
    "solid.case",
    "output.directory",
    "particles.output_file",
];

/// A file outside the project, at the setting (or the entry of a chain's stage) that names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    /// The setting, or `chain.stages.<name>.set.<i>`.
    pub key: String,
    /// Why it is refused; names the file as the entry wrote it.
    pub message: String,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.key, self.message)
    }
}

fn at<'a>(case: &'a Value, key: &str) -> Option<&'a Value> {
    key.split('.').try_fold(case, |v, k| v.get(k))
}

fn text<'a>(case: &'a Value, key: &str) -> &'a str {
    at(case, key).and_then(Value::as_str).unwrap_or_default()
}

/// The settings of `case` that name a file, with the file.
fn named(case: &Value) -> Vec<(String, &str)> {
    let mut out = Vec::new();
    for key in FILE_KEYS {
        match key.split_once(".*.") {
            None => out.push((key.to_string(), text(case, key))),
            Some((group, rest)) => {
                for (name, v) in at(case, group).and_then(Value::as_object).into_iter().flatten() {
                    out.push((format!("{group}.{name}.{rest}"), text(v, rest)));
                }
            }
        }
    }
    out.retain(|(_, file)| !file.is_empty());
    out
}

/// Whether `key` names a mesh that the run changes to on the way (F-1509, ADR 1673).
fn later_mesh(key: &str) -> bool {
    key.starts_with("dynamic_mesh.meshes.")
}

/// Whether the case reads the file at `key`: a mesh file only with `mesh.source = "file"`, a later one only on a moving mesh, a
/// source case only in a restart.
fn in_use(case: &Value, key: &str) -> bool {
    match key {
        "mesh.file" => text(case, "mesh.source") == "file",
        _ if later_mesh(key) => at(case, "dynamic_mesh.enabled") == Some(&Value::Bool(true)),
        "restart.source_case" => !text(case, "restart.from").is_empty(),
        _ => true,
    }
}

/// Why `file` at `key` is refused: it, or the mesh that an inside recipe names, lies outside `root`.
fn refusal(root: &Path, dir: &Path, key: &str, file: &str) -> Option<String> {
    let why = outside(root, dir, file).or_else(|| {
        let recipe = dir.join(file);
        if key != "mesh.file" || !crate::mesh::is_recipe(&recipe) {
            return None;
        }
        let v: Value = serde_json::from_slice(&std::fs::read(&recipe).ok()?).ok()?;
        outside(root, recipe.parent()?, v["source"]["path"].as_str()?).map(|m| format!("the source of the recipe: {m}"))
    })?;
    Some(format!(
        "{why}: an entry of set may only name files inside the project; copy the file into the project first"
    ))
}

/// The files that `after` names and `before` did not: another value, or a key that was not in use and now is.
fn new_files(root: &Path, dir: &Path, before: &Value, after: &Value) -> Vec<Refused> {
    let old = named(before);
    named(after)
        .into_iter()
        .filter(|f| !old.contains(f) || (in_use(after, &f.0) && !in_use(before, &f.0)))
        .filter_map(|(key, file)| {
            // a later mesh is read as the first one is, a recipe with its source
            let read_as = if later_mesh(&key) { "mesh.file" } else { &key };
            refusal(root, dir, read_as, file).map(|message| Refused { key, message })
        })
        .collect()
}

/// `case` with `value` at `key`, read as widely as it can be meant: quotes, white space and empty parts of the key count for
/// nothing (the solver refuses such an entry; it is judged all the same).
fn put(case: &mut Value, key: &str, value: Value) {
    let key: String = key
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '"' | '\''))
        .collect();
    let mut cur = case;
    for k in key.split('.').filter(|k| !k.is_empty()) {
        // an index into a list, as the solver takes it
        let i = k.parse::<usize>().ok();
        if let Some(i) = i.filter(|i| cur.as_array().is_some_and(|a| *i < a.len())) {
            cur = &mut cur[i];
            continue;
        }
        if !cur.is_object() {
            *cur = Value::Object(Default::default());
        }
        cur = &mut cur[k];
    }
    *cur = value;
}

/// Apply one entry `path=value`: JSON, else the bare text without its single quotes. The one reading of an entry in this crate:
/// what the store hashes is what the rule judged (ADR 1688 D7).
pub(crate) fn apply(case: &mut Value, entry: &str) {
    if let Some((key, value)) = entry.split_once('=') {
        let value = match crate::mesh::set_value(value) {
            Value::String(s) if s.len() > 1 && s.starts_with('\'') && s.ends_with('\'') => {
                Value::String(s[1..s.len() - 1].to_string())
            }
            v => v,
        };
        put(case, key, value);
    }
}

/// The outside files that the entries of the stages of `case`'s chain name, each at its entry (`chain.stages.<name>.set.<i>`).
pub fn chain_files(root: &Path, dir: &Path, case: &Value) -> Vec<Refused> {
    let mut out = Vec::new();
    let mut cur = case.clone();
    let stages = at(case, "chain.sequence").and_then(Value::as_array);
    for stage in stages.into_iter().flatten().filter_map(Value::as_str) {
        let set = at(case, "chain.stages")
            .and_then(|s| s.get(stage)?.get("set")?.as_array())
            .into_iter()
            .flatten();
        for (i, entry) in set.enumerate() {
            let before = cur.clone();
            apply(&mut cur, entry.as_str().unwrap_or_default());
            out.extend(new_files(root, dir, &before, &cur).into_iter().map(|r| Refused {
                key: format!("chain.stages.{stage}.set.{i}"),
                message: r.to_string(),
            }));
        }
    }
    out
}

/// The outside files that the settings `after` name and the settings `before` did not, those of a chain's stages with them.
/// Relative names are read from the case's folder `dir`; `root` is the project.
pub fn brought_in(root: &Path, dir: &Path, before: &Value, after: &Value) -> Vec<Refused> {
    let mut out = new_files(root, dir, before, after);
    let old = chain_files(root, dir, before);
    out.extend(chain_files(root, dir, after).into_iter().filter(|r| !old.contains(r)));
    out
}

/// [`brought_in`] by each of the entries `set` (`path=value`) in turn, so that no entry hides what another one named (ADR 1688
/// D6), over the case `case_text` of the file name `name`. A case that does not read counts as empty.
pub fn set_files(root: &Path, dir: &Path, case_text: &[u8], name: &Path, set: &[String]) -> Vec<Refused> {
    if set.is_empty() {
        return Vec::new();
    }
    let mut case = crate::mesh::case_value(case_text, name).unwrap_or_default();
    let mut out: Vec<Refused> = Vec::new();
    for entry in set {
        let before = case.clone();
        apply(&mut case, entry);
        for r in brought_in(root, dir, &before, &case) {
            if !out.contains(&r) {
                out.push(r);
            }
        }
    }
    out
}
