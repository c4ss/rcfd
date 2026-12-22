//! F-842 (ADR 1270, design of ADR 0780): the opt-in `nonlinear.indefinite_retry` of the solid case file, read from the raw
//! file by its own reader outside the schema (D1, as `transient.speed_history`, ADR 1121 D1), and what it adds to the report
//! of the nonlinear static analysis: the inertia and the retry flag of every accepted increment (D2) and the warnings (D3).
//! A case without the opt-in gets none of it.

use super::{diag, str_at, Diagnostic, SolidCase};
use rcfd_fem::nonlinear::{LoadStep, NewtonOptions};
use serde_json::{json, Map, Value};

const PATH: &str = "nonlinear.indefinite_retry";

/// The table `[nonlinear]` (as `{"nonlinear": ...}`) without the key (D1); a table without it is returned as it is.
pub(super) fn without_retry(mut nl: Value) -> Value {
    if let Some(o) = nl.get_mut("nonlinear").and_then(Value::as_object_mut) {
        o.remove("indefinite_retry");
    }
    nl
}

impl SolidCase {
    /// The refusals of the key (D1); `n` is the checked table `[nonlinear]`.
    pub(super) fn retry_errors(&self, n: &Value) -> Option<Diagnostic> {
        let refuse = |why: &str| Some(diag(&self.text, PATH, why));
        let v = self.raw["nonlinear"].get("indefinite_retry")?;
        let Some(on) = v.as_bool() else {
            return refuse("must be true or false");
        };
        if str_at(n, "study") == "transient" {
            return refuse("applies to study = static (the load-stepping driver, ADR 0719 D1)");
        }
        if on && n["indefinite_tangent"] == json!(true) {
            return refuse(
                "does not apply with indefinite_tangent = true: every factor is indefinite already (ADR 0719 D1)",
            );
        }
        None
    }

    /// The key's value, `false` without it (D1).
    pub(super) fn indefinite_retry(&self) -> bool {
        self.raw["nonlinear"]["indefinite_retry"].as_bool().unwrap_or(false)
    }
}

/// The warnings of the accepted increments of a run with `NewtonOptions::indefinite_retry` (ADR 1270 D3): one for each whose
/// state has inertia `nu > 0` and one for each whose inertia could not be determined, in order, counted from 1.
pub fn increment_warnings(steps: &[LoadStep]) -> Vec<String> {
    let text = |(i, s): (usize, &LoadStep)| {
        let what = match s.inertia {
            Some(0) => return None,
            Some(nu) => format!(
                "the accepted state has inertia nu = {nu} > 0, the equilibrium is not shown to be stable (ADR 0719 D2)"
            ),
            None => "the inertia of the accepted state could not be determined (ADR 0719 D2)".to_string(),
        };
        Some(format!("increment {} (load factor {:?}): {what}", i + 1, s.load_factor))
    };
    steps.iter().enumerate().filter_map(text).collect()
}

/// What the opt-in adds to the report of a run (D2); nothing without it.
pub(super) fn add_to_report(report: &mut Map<String, Value>, options: &NewtonOptions, steps: &[LoadStep]) {
    if !options.indefinite_retry {
        return;
    }
    report["solver"]["indefinite_retry"] = json!(true);
    for (i, s) in steps.iter().enumerate() {
        report["increments"][i]["inertia"] = json!(s.inertia);
        report["increments"][i]["retried"] = json!(s.retried);
    }
    let warnings = increment_warnings(steps);
    if !warnings.is_empty() {
        report.insert("warnings".into(), json!(warnings));
    }
}
