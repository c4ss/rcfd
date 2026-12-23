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
    /// The entries of each point stand in the order of its own list; of those free to stand next, the lowest point's comes first.
    pub fn grouped(&self) -> Vec<PointRule> {
        let all = self.lock();
        let mut found: Vec<(usize, Vec<usize>, PointRule)> = Vec::new();
        // the list of each point as indices into `found`
        let mut lists: Vec<Vec<usize>> = Vec::new();
        for (&i, list) in all.iter() {
            let mut row = Vec::new();
            for (k, d) in list.iter().enumerate() {
                let same = |x: &RuleDiagnostic| x.id == d.id && x.path == d.path;
                let nth = list[..k].iter().filter(|x| same(x)).count();
                let at = found.iter().position(|(n, _, g)| *n == nth && same(&g.rule));
                let at = at.unwrap_or_else(|| {
                    let new = PointRule {
                        rule: d.clone(),
                        points: None,
                        message_of: None,
                    };
                    found.push((nth, Vec::new(), new));
                    found.len() - 1
                });
                let (_, points, g) = &mut found[at];
                if g.rule.message != d.message {
                    g.message_of = points.first().copied();
                }
                points.push(i);
                row.push(at);
            }
            lists.push(row);
        }
        let mut out = Vec::new();
        while let Some(first) = lists.iter().find_map(|l| l.first().copied()) {
            // free: it stands behind no other entry in any list; there is always one, since all lists follow one order
            let free = |g: usize| lists.iter().all(|l| l.iter().position(|&x| x == g).unwrap_or(0) == 0);
            let next = lists.iter().filter_map(|l| l.first().copied()).find(|&g| free(g));
            let next = next.unwrap_or(first);
            for l in &mut lists {
                l.retain(|&x| x != next);
            }
            let (_, points, g) = &found[next];
            let mut g = g.clone();
            g.points = (points.len() < all.len()).then(|| points.clone());
            out.push(g);
        }
        out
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::Severity;

    fn rule(id: &str, message: &str) -> RuleDiagnostic {
        RuleDiagnostic {
            id: id.into(),
            severity: Severity::Warning,
            category: "solver".into(),
            path: "p".into(),
            message: message.into(),
            fix: None,
        }
    }

    /// The order of ADR 1400 amendment 1, the points, and the text that differs.
    #[test]
    fn each_point_keeps_its_order() {
        let r = PointRules::default();
        for (i, ids) in ["AC", "BD", "AB", "", "CD"].iter().enumerate() {
            r.start(i);
            let text = |c: char| if c == 'C' { format!("C{i}") } else { c.to_string() };
            r.file(i, ids.chars().map(|c| rule(&c.to_string(), &text(c))).collect());
        }
        let g = r.grouped();
        let ids: String = g.iter().map(|x| x.rule.id.as_str()).collect();
        assert_eq!(ids, "ACBD");
        assert_eq!(g[1].points, Some(vec![0, 4]));
        assert_eq!((g[1].rule.message.as_str(), g[1].message_of), ("C0", Some(0)));
        assert_eq!(g[0].message_of, None);
    }

    /// The same pair twice in one point stays two entries; an entry of all points names none.
    #[test]
    fn a_repeated_pair_and_all_points() {
        let r = PointRules::default();
        for i in 0..2 {
            r.file(i, vec![rule("A", "x"), rule("A", "y")]);
        }
        let g = r.grouped();
        assert_eq!(g.len(), 2);
        assert!(g.iter().all(|x| x.points.is_none() && x.message_of.is_none()));
    }
}
