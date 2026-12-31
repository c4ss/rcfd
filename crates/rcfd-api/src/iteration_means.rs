//! Means over the iterations of a steady run: the optional table `[iteration_means]` (F-1622, ADR 1703).
//!
//! A mean over iterations is a mean over the states that the solver passes through, each with the same weight. It is no time
//! average: an iteration has no length in time (section D2 of the ADR).

use crate::case::{Case, Diagnostic};
use crate::sim::diag;
use rcfd_core::settings::Schema;
use serde_json::{json, Value};

/// End of the names of the mean fields: `ux` becomes `ux_iteration_mean`.
pub const SUFFIX: &str = "_iteration_mean";
/// Name of the result file.
pub const FILE: &str = "iteration_means.json";
/// A lag counts as a repeat when [`repeat_error`] is at most this.
pub const REPEAT_LIMIT: f64 = 0.1;
/// Lags count only after [`repeat_error`] has been above this once: a smooth series differs little from itself at small lags.
const APART: f64 = 0.5;
/// The longest lag looked at.
const MAX_LAG: usize = 5000;

/// Schema of the optional table `[iteration_means]`.
pub fn schema() -> Schema {
    Schema::object()
        .optional()
        .doc("Means over the iterations of a steady run (F-1622, ADR 1703): mean, smallest, largest value and period of the reports in iteration_means.json, mean fields as <name>_iteration_mean in the VTK files. Not a time average. Give from or last. Absent = none")
        .field(
            "from",
            Schema::int(0).range(0.0, 1e9).doc("First iteration of the window, which ends with the run (0 = not given; then give last)"),
        )
        .field(
            "last",
            Schema::int(0).range(0.0, 1e9).doc("The window is the last N iterations of the run, for reports only (0 = not given; then give from)"),
        )
        .field(
            "reports",
            Schema::list(Schema::string("")).doc("Names of the reports to average (empty = all reports)"),
        )
        .field(
            "fields",
            Schema::list(Schema::string("")).doc("Cell fields to average, any name of the probe/field list such as ux, uy, uz, p, k (empty = none); needs from"),
        )
}

/// Whether the case writes the table.
pub fn present(case: &Case) -> bool {
    case.tree.to_json().get("iteration_means").is_some()
}

fn count(case: &Case, key: &str) -> usize {
    let v = case.tree.get(&format!("iteration_means.{key}")).ok();
    v.and_then(|v| v.as_i64()).unwrap_or(0).max(0) as usize
}

fn names(case: &Case, key: &str) -> Vec<String> {
    let v = case.tree.get(&format!("iteration_means.{key}")).ok();
    v.and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|x| x.as_str().map(String::from))
        .collect()
}

/// Settings checks of the table.
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    if !present(case) {
        return out;
    }
    let text = |path: &str| {
        let v = case.tree.get(path).ok();
        v.and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
    };
    let (from, last) = (count(case, "from"), count(case, "last"));
    if (from == 0) == (last == 0) {
        out.extend(diag(
            "iteration_means.from",
            "give either from (the first iteration of the window) or last (the number of iterations at the end of the run)",
        ));
    } else if from == 0 && !names(case, "fields").is_empty() {
        out.extend(diag(
            "iteration_means.fields",
            "mean fields need iteration_means.from: the last N states of a field are not known before the run ends",
        ));
    }
    let limit = case.tree.get("solver.max_iterations").ok().and_then(|v| v.as_i64());
    if let Some(limit) = limit.filter(|l| from as i64 > *l) {
        out.extend(diag(
            "iteration_means.from",
            format!("the window begins at iteration {from}, after the last one (solver.max_iterations = {limit})"),
        ));
    }
    for n in names(case, "reports") {
        if case.tree.get(&format!("reports.{n}")).is_err() {
            out.extend(diag("iteration_means.reports", format!("no report is named '{n}'")));
        }
    }
    if matches!(text("solver.algorithm").as_str(), "piso" | "pimple") {
        out.extend(not_steady());
    }
    if crate::sim::has_mesh_adapt(case) {
        out.extend(diag(
            "iteration_means",
            "means over iterations are not available with [mesh.adapt]: its cells change during the run",
        ));
    }
    out
}

/// The refusal of a run in time.
pub(crate) fn not_steady() -> Vec<Diagnostic> {
    diag(
        "iteration_means",
        "means over iterations are for steady runs; a run in time has time-weighted means ([statistics])",
    )
}

/// `sqrt(mean((y[i+lag] - y[i])^2) / (2 s^2))` with the variance `s^2` of all values: 0 for a series that repeats after `lag`
/// values, about 1 for values without relation (section D3 of ADR 1703).
pub fn repeat_error(y: &[f64], lag: usize) -> f64 {
    lag_error(y, lag, variance(y))
}

fn mean(y: &[f64]) -> f64 {
    y.iter().sum::<f64>() / y.len() as f64
}

fn variance(y: &[f64]) -> f64 {
    let m = mean(y);
    y.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / y.len() as f64
}

fn lag_error(y: &[f64], lag: usize, var: f64) -> f64 {
    let d: f64 = y[lag..].iter().zip(y).map(|(b, a)| (b - a) * (b - a)).sum();
    (d / (y.len() - lag) as f64 / (2.0 * var)).sqrt()
}

/// The period of a series in samples with its [`repeat_error`], or why there is none.
pub fn period(y: &[f64]) -> Result<(usize, f64), String> {
    if y.iter().any(|v| !v.is_finite()) {
        return Err("a value is not finite".into());
    }
    if y.len() < 4 {
        return Err("too few values".into());
    }
    let (lo, hi) = range(y);
    if hi - lo <= 1e-12 * lo.abs().max(hi.abs()) {
        return Err("the value is constant".into());
    }
    let var = variance(y);
    let half = (y.len() / 2).min(MAX_LAG);
    let mut apart = false;
    let mut best: Option<(usize, f64)> = None;
    for lag in 1..=half + 1 {
        let r = lag_error(y, lag, var);
        if !apart {
            apart = r > APART;
        } else if r <= REPEAT_LIMIT {
            if best.is_none_or(|b| r < b.1) {
                best = Some((lag, r));
            }
        } else if best.is_some() {
            break;
        }
    }
    best.filter(|b| b.0 <= half).ok_or_else(|| {
        format!(
            "the values do not repeat within {half} iterations ({})",
            if half < MAX_LAG {
                "half of the window"
            } else {
                "the longest period looked for"
            }
        )
    })
}

fn range(y: &[f64]) -> (f64, f64) {
    y.iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)))
}

/// Mean, smallest, largest value and period of a series, as [`FILE`] holds them. `of` is the number of iterations of the window;
/// a series with fewer values (a report that could not be evaluated each time) has no period.
pub fn summary(y: &[f64], of: usize) -> Value {
    if y.is_empty() {
        return json!({"values": 0, "mean": null, "min": null, "max": null, "period": null, "no_period": "no values"});
    }
    let (lo, hi) = range(y);
    let mut out = json!({"values": y.len(), "mean": mean(y), "min": lo, "max": hi, "period": null});
    let found = if y.len() == of {
        period(y)
    } else {
        Err("values are missing in the window".into())
    };
    match found {
        Ok((p, r)) => {
            let cycles = y.len() / p;
            out["period"] = json!(p);
            out["cycles"] = json!(cycles);
            out["mean_whole_cycles"] = json!(mean(&y[y.len() - cycles * p..]));
            out["repeat_error"] = json!(r);
        }
        Err(why) => out["no_period"] = json!(why),
    }
    out
}

/// What a run collects for the table.
#[derive(Debug, Clone)]
pub struct IterationMeans {
    from: usize,
    last: usize,
    reports: Vec<String>,
    fields: Vec<String>,
    /// The last iteration seen.
    at: Option<usize>,
    /// Iterations in the sums of the fields.
    n: usize,
    sums: Vec<Vec<f64>>,
    /// Per report its unit and, from the first iteration of the window on, (iteration, value).
    series: Vec<(String, Vec<(usize, f64)>)>,
    /// The first iteration collected.
    first: usize,
}

impl IterationMeans {
    /// Build from the table; `None` without it. `all` are the names and units of the reports of the case.
    pub fn from_case(case: &Case, all: &[(String, String)]) -> Option<IterationMeans> {
        if !present(case) {
            return None;
        }
        let wanted = names(case, "reports");
        let (reports, series) = all
            .iter()
            .filter(|(n, _)| wanted.is_empty() || wanted.contains(n))
            .map(|(n, u)| (n.clone(), (u.clone(), Vec::new())))
            .unzip();
        let mut fields = names(case, "fields");
        let mut seen = std::collections::BTreeSet::new();
        fields.retain(|f| seen.insert(f.clone()));
        Some(IterationMeans {
            from: count(case, "from"),
            last: count(case, "last"),
            reports,
            sums: vec![Vec::new(); fields.len()],
            fields,
            at: None,
            n: 0,
            series,
            first: 0,
        })
    }

    /// The fields to average.
    pub fn fields(&self) -> &[String] {
        &self.fields
    }

    /// Note that iteration `index` is complete; true when it belongs to the window. A number that does not follow the last one
    /// is a new start, which drops everything collected.
    pub fn begin(&mut self, index: usize) -> bool {
        if self.at.is_some_and(|a| a + 1 != index) {
            self.n = 0;
            self.sums.iter_mut().for_each(Vec::clear);
            self.series.iter_mut().for_each(|s| s.1.clear());
            self.first = 0;
        }
        self.at = Some(index);
        let inside = index >= self.from;
        if inside && self.first == 0 {
            self.first = index;
        }
        inside
    }

    /// Add the value of a report at the iteration of the last [`begin`](Self::begin).
    pub fn add_report(&mut self, name: &str, value: f64) {
        if let (Some(k), Some(at)) = (self.reports.iter().position(|r| r == name), self.at) {
            self.series[k].1.push((at, value));
        }
    }

    /// Add the fields of the iteration, in the order of [`fields`](Self::fields).
    pub fn add_fields(&mut self, values: &[Vec<f64>]) {
        self.n += 1;
        for (s, v) in self.sums.iter_mut().zip(values) {
            s.resize(v.len(), 0.0);
            for (a, b) in s.iter_mut().zip(v) {
                *a += b;
            }
        }
    }

    /// The mean field of the name `<field>_iteration_mean`; `None` for another name and before the window has begun.
    pub fn get(&self, name: &str) -> Option<Vec<f64>> {
        let base = name.strip_suffix(SUFFIX)?;
        let k = self.fields.iter().position(|f| f == base)?;
        (self.n > 0).then(|| self.sums[k].iter().map(|s| s / self.n as f64).collect())
    }

    /// The mean fields with their names; empty before the window has begun.
    pub fn mean_fields(&self) -> Vec<(String, Vec<f64>)> {
        let named = self.fields.iter().map(|f| format!("{f}{SUFFIX}"));
        named.filter_map(|n| self.get(&n).map(|v| (n, v))).collect()
    }

    /// Why a run cannot go on from a file of iteration `at`: the part of the window up to it is not in the file.
    pub fn restart_refusal(&self, at: usize) -> Option<String> {
        (self.from > 0 && self.from <= at).then(|| {
            format!(
                "iteration_means.from = {}: the restart file is of iteration {at} and does not hold the means begun before it; \
                 give from = {} or later",
                self.from,
                at + 1
            )
        })
    }

    /// The `warning` of a run that ends before its window has begun (addendum 4 of ADR 1703).
    pub fn empty_warning(&self) -> Option<Value> {
        let at = self.at.filter(|_| self.first == 0)?;
        Some(json!({
            "kind": "iteration_means_empty", "from": self.from, "iteration": at,
            "message": format!(
                "[iteration_means]: the run ended at iteration {at}, before the window that begins at iteration {}, so there are no \
                 means; a run that settles needs none, otherwise give a smaller iteration_means.from",
                self.from
            ),
        }))
    }

    /// The document of [`FILE`].
    pub fn to_json(&self) -> Value {
        let end = self.at.unwrap_or(0);
        let begin = match self.last {
            0 => self.first,
            n => self.first.max((end + 1).saturating_sub(n)),
        };
        let size = if self.first == 0 { 0 } else { end + 1 - begin };
        let mut window = json!({"first": begin, "last": end, "iterations": size});
        if size == 0 {
            window = json!({"first": null, "last": null, "iterations": 0});
        }
        if self.last > 0 {
            window["asked"] = json!(self.last);
            window["complete"] = json!(size == self.last);
        }
        let mut reports = serde_json::Map::new();
        for (name, (unit, s)) in self.reports.iter().zip(&self.series) {
            let y: Vec<f64> = s.iter().filter(|v| v.0 >= begin).map(|v| v.1).collect();
            let mut r = summary(&y, size);
            r["unit"] = json!(unit);
            reports.insert(name.clone(), r);
        }
        json!({
            "format": "rcfd-iteration-means",
            "version": 1,
            "note": "means over the iterations of a steady run, each with the same weight; not a time average",
            "window": window,
            "reports": reports,
            "fields": self.mean_fields().iter().map(|f| f.0.clone()).collect::<Vec<_>>(),
        })
    }
}
