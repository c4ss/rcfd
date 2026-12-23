//! The set-up diagnostics of the cases one design call runs (F-1334, ADR 1407): `design.run_study`, `design.evaluate` and
//! `design.run_map` hand a [`CaseRules`] to their evaluator, in process or on a project's runner; each case files the list of
//! `rcfd check` under its candidate and condition, or its map point, and the reply gets the field `rules` of ADR 1400.

use crate::point_rules::{to_json, PointRules};
use crate::rules::RuleDiagnostic;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

/// Where a list that is not that of `rcfd check` comes from (ADR 1407 D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Short {
    /// The set-up warnings of the `start` event of the run's status stream.
    RunStart,
    /// Nowhere: there is no list.
    None,
}

/// The diagnostics of one case; `short` says why the list is not the whole one.
#[derive(Debug, Default)]
struct Filed {
    list: Vec<RuleDiagnostic>,
    short: Option<(Short, String)>,
}

/// The diagnostics of the cases run so far, by candidate ([`super::store::key_of`]) and condition index; of a map by the empty
/// key and the point index.
#[derive(Debug, Default)]
pub struct CaseRules(Mutex<BTreeMap<(String, usize), Filed>>);

impl CaseRules {
    fn lock(&self) -> MutexGuard<'_, BTreeMap<(String, usize), Filed>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Case `i` of `key` is about to run. It counts among the cases of the call even if it is refused before its rules.
    pub fn start(&self, key: &str, i: usize) {
        self.lock().entry((key.to_string(), i)).or_default();
    }

    /// The whole list of case `i` of `key` (that of a repeated case replaces the earlier one).
    pub fn file(&self, key: &str, i: usize, list: Vec<RuleDiagnostic>) {
        self.lock().insert((key.to_string(), i), Filed { list, short: None });
    }

    /// A list of case `i` of `key` that is not the whole one, and why.
    pub fn file_short(&self, key: &str, i: usize, list: Vec<RuleDiagnostic>, from: Short, why: String) {
        let short = Some((from, why));
        self.lock().insert((key.to_string(), i), Filed { list, short });
    }

    /// Add `rules` to the reply `out` when a rule fired, and `rules_incomplete` when a list is not the whole one (ADR 1407 D2,
    /// D4). `order` is the place of a key among the keys, `None` for one the reply does not know.
    pub fn add_to(&self, out: &mut Value, order: &dyn Fn(&str) -> Option<usize>, name: &dyn Fn(usize, usize) -> Value) {
        let all = self.lock();
        let mut cases: Vec<(usize, usize, &Filed)> = all
            .iter()
            .filter_map(|((k, i), f)| Some((order(k)?, *i, f)))
            .collect();
        cases.sort_by_key(|c| (c.0, c.1));
        let points = PointRules::default();
        let mut short = Vec::new();
        for (n, (at, i, f)) in cases.iter().enumerate() {
            points.file(n, f.list.clone());
            if let Some((from, why)) = &f.short {
                let mut v = name(*at, *i);
                if !v.is_object() {
                    v = json!({"point": v});
                }
                v["source"] = json!(match from {
                    Short::RunStart => "run_start",
                    Short::None => "none",
                });
                v["reason"] = json!(why);
                short.push(v);
            }
        }
        add_points(out, &points, &|n| name(cases[n].0, cases[n].1));
        if !short.is_empty() {
            out["rules_incomplete"] = Value::Array(short);
        }
    }
}

/// Add the field `rules` to the reply `out` when a rule fired.
pub fn add_points(out: &mut Value, points: &PointRules, name: &dyn Fn(usize) -> Value) {
    let g = points.grouped();
    if !g.is_empty() {
        out["rules"] = to_json(&g, "points", name);
    }
}
