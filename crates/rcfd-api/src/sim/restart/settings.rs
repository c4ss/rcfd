//! The settings of a run in its restart file, and the ones that differ in the run that goes on (F-1851, ADR 1907).

use super::Simulation;
use crate::restart::FREE_SETTINGS;
use crate::rules::{RuleDiagnostic, Severity};
use rcfd_core::settings::{Kind, Schema};
use serde_json::{json, Map, Value};

/// The entry of `meta` with the settings.
const SETTINGS: &str = "settings";
/// Below a free path, and not free: the time step lands on them.
const NOT_FREE: &[&str] = &["output.write_times", "output.write_time_interval"];
/// A value longer than this is cut in the words.
const LONGEST: usize = 60;
const OF_BEFORE: &str = "the file does not say with which settings it was written, so they could not be compared";

fn is_free(path: &str) -> bool {
    let in_list = |all: &[&str]| {
        all.iter().any(|f| {
            path.strip_prefix(f)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        })
    };
    in_list(FREE_SETTINGS) && !in_list(NOT_FREE)
}

fn join(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.into()
    } else {
        format!("{path}.{key}")
    }
}

/// `v`, the value at `path`, without the free settings; `None` when it is free itself.
fn kept(path: &str, v: &Value) -> Option<Value> {
    let Value::Object(m) = v else {
        return (!is_free(path)).then(|| v.clone());
    };
    let of = |(k, x): (&String, &Value)| Some((k.clone(), kept(&join(path, k), x)?));
    let out: Map<String, Value> = m.iter().filter_map(of).collect();
    (!is_free(path) || !out.is_empty()).then_some(Value::Object(out))
}

/// A setting that differs: its path, and the words for its value then and now.
#[derive(Debug, Clone, PartialEq)]
struct Change {
    key: String,
    then: String,
    now: String,
}

fn in_words(v: &Value) -> String {
    let text = v.to_string();
    match text.char_indices().nth(LONGEST) {
        Some((at, _)) => format!("{}...", &text[..at]),
        None => text,
    }
}

/// Adds what differs at `path` between the file (`then`) and the run (`now`).
fn compare(s: &Schema, path: &str, then: Option<&Value>, now: Option<&Value>, out: &mut Vec<Change>) {
    let change = |key: &str, then: String, now: String| Change {
        key: key.into(),
        then,
        now,
    };
    match (&s.kind, then, now) {
        (_, None, None) => {}
        (_, a, b) if a == b => {}
        (Kind::Object(fields), a, b) if !s.optional || (a.is_some() && b.is_some()) => {
            for f in fields {
                let [x, y] = [a, b].map(|v| v.and_then(|v| v.get(&f.name)));
                compare(&f.schema, &join(path, &f.name), x, y, out);
            }
            let of_file = a.and_then(Value::as_object).into_iter().flatten();
            for (k, v) in of_file.filter(|(k, _)| fields.iter().all(|f| &f.name != *k)) {
                out.push(change(&join(path, k), in_words(v), "not known here".into()));
            }
        }
        (Kind::Named(item), Some(Value::Object(a)), Some(Value::Object(b))) => {
            let more = b.keys().filter(|k| !a.contains_key(*k));
            for k in a.keys().chain(more) {
                let key = join(path, k);
                match (a.get(k), b.get(k)) {
                    (Some(_), None) => out.push(change(&key, "there".into(), "not there".into())),
                    (None, Some(_)) => out.push(change(&key, "not there".into(), "there".into())),
                    (x, y) => compare(item, &key, x, y, out),
                }
            }
        }
        (_, Some(a), Some(b)) => out.push(change(path, in_words(a), in_words(b))),
        (_, Some(a), None) => out.push(change(path, in_words(a), "not given".into())),
        // the program of the file did not know the key, or the case did not give an optional part
        (_, None, Some(b)) => {
            if s.optional || *b != s.default_value() {
                out.push(change(path, "not in the file".into(), in_words(b)));
            }
        }
    }
}

/// What a file says about its settings.
enum OfFile {
    Nothing,
    Changes(Vec<Change>),
}

impl Simulation {
    /// Writes the settings of this run into `meta`.
    pub(super) fn put_settings(&self, meta: &mut Value) {
        meta[SETTINGS] = self.settings_kept();
    }

    fn settings_kept(&self) -> Value {
        let all = self.case.tree.get("").unwrap_or(Value::Null);
        kept("", &all).unwrap_or(Value::Null)
    }

    fn settings_of_file(&self, meta: &Value) -> OfFile {
        let Some(then) = meta.get(SETTINGS).filter(|v| v.is_object()) else {
            return OfFile::Nothing;
        };
        let (mut then, mut now) = (then.clone(), self.settings_kept());
        // ADR 1899 D4: the file of a gas compares its [fluid] by itself
        if meta["fluid"].is_object() {
            for side in [&mut then, &mut now] {
                side.as_object_mut().and_then(|m| m.remove("fluid"));
            }
        }
        let mut out = Vec::new();
        let schema = self.case.tree.schema();
        compare(schema, "", Some(&then), Some(&now), &mut out);
        // a file of a program with a shorter list of free settings has more of them
        out.retain(|c| !is_free(&c.key));
        OfFile::Changes(out)
    }

    /// Keeps what [`changed_settings`](Self::changed_settings) has to say about the file this run goes on from.
    pub(super) fn note_changed_settings(&mut self, meta: &Value) {
        let (path, message) = match self.settings_of_file(meta) {
            OfFile::Nothing => ("restart".to_string(), OF_BEFORE.to_string()),
            OfFile::Changes(all) => {
                let Some(first) = all.first() else {
                    self.changed_settings = None;
                    return;
                };
                let each: Vec<String> = all
                    .iter()
                    .map(|c| format!("{}: then {}, now {}", c.key, c.then, c.now))
                    .collect();
                let words = "the file from which this run goes on was written with other settings";
                (first.key.clone(), format!("{words}: {}", each.join("; ")))
            }
        };
        self.changed_settings = Some(RuleDiagnostic {
            id: "SV340".into(),
            severity: Severity::Warning,
            category: "setup".into(),
            path,
            message,
            fix: None,
        });
    }

    /// The warning SV340 after [`load_restart`](Self::load_restart): the settings in which this run and the one that wrote the
    /// file differ, or that the file does not say them. `None` for the same settings and for a run that goes on from no file.
    pub fn changed_settings(&self) -> Option<RuleDiagnostic> {
        self.changed_settings.clone()
    }

    /// The entry `settings` of an exact restart's report, when a setting differs.
    pub(super) fn report_settings(&self, meta: &Value, report: &mut Value) {
        if let OfFile::Changes(all) = self.settings_of_file(meta) {
            if !all.is_empty() {
                let each = all.iter().map(|c| json!({"key": c.key, "file": c.then, "run": c.now}));
                report[SETTINGS] = each.collect();
            }
        }
    }
}
