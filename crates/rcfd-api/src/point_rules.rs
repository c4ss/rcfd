//! The set-up diagnostics of a command that runs several cases (F-1329, ADR 1400): `rcfd study`, `rcfd map` and the `solve` tasks
//! of a workflow. Each point files the list of [`crate::rules::setup_diagnostics`], the list of `rcfd check`; the result names each
//! diagnostic once, with the points it applies to when it does not apply to all of them.

use crate::rules::RuleDiagnostic;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

/// The diagnostics of the points run so far, by point index.
#[derive(Debug, Default)]
pub struct PointRules(Mutex<BTreeMap<usize, Vec<RuleDiagnostic>>>);

/// One diagnostic of a set of points.
#[derive(Debug, Clone, PartialEq)]
pub struct PointRule {
    /// The diagnostic, with the text of the lowest point it applies to.
    pub rule: RuleDiagnostic,
    /// The points it applies to; `None` when these are all points run.
    pub points: Option<Vec<usize>>,
    /// The point the text is taken from, when the texts of the points differ.
    pub message_of: Option<usize>,
}

impl PointRules {
    fn lock(&self) -> MutexGuard<'_, BTreeMap<usize, Vec<RuleDiagnostic>>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Point `i` runs. It counts among the points run even if it ends before its rules are evaluated.
    pub fn start(&self, i: usize) {
        self.lock().entry(i).or_default();
    }

    /// The diagnostics of point `i` (those of a repeated point replace the earlier ones).
    pub fn file(&self, i: usize, list: Vec<RuleDiagnostic>) {
        self.lock().insert(i, list);
    }

    /// Each diagnostic once: two points share one when the rule id, the path and the count of that pair within the point agree.
    /// The order is that of the lowest point, and there the one of its list.
    pub fn grouped(&self) -> Vec<PointRule> {
        let all = self.lock();
        let mut out: Vec<(usize, Vec<usize>, PointRule)> = Vec::new();
        for (&i, list) in all.iter() {
            for (k, d) in list.iter().enumerate() {
                let same = |x: &RuleDiagnostic| x.id == d.id && x.path == d.path;
                let nth = list[..k].iter().filter(|x| same(x)).count();
                match out.iter_mut().find(|(n, _, g)| *n == nth && same(&g.rule)) {
                    Some((_, points, g)) => {
                        if g.rule.message != d.message {
                            g.message_of = points.first().copied();
                        }
                        points.push(i);
                    }
                    None => out.push((
                        nth,
                        vec![i],
                        PointRule {
                            rule: d.clone(),
                            points: None,
                            message_of: None,
                        },
                    )),
                }
            }
        }
        out.into_iter()
            .map(|(_, points, mut g)| {
                g.points = (points.len() < all.len()).then_some(points);
                g
            })
            .collect()
    }
}

/// The JSON field `rules`: the form of the `check` event, with the points under `key` where they differ; `name` is how a point
/// is written.
pub fn to_json(rules: &[PointRule], key: &str, name: &dyn Fn(usize) -> Value) -> Value {
    let one = |r: &PointRule| {
        let mut v = r.rule.to_json();
        if let Some(p) = &r.points {
            v[key] = p.iter().map(|&i| name(i)).collect();
        }
        if let Some(i) = r.message_of {
            v["message_of"] = name(i);
        }
        v
    };
    json!(rules.iter().map(one).collect::<Vec<_>>())
}
