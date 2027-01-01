//! A run in time whose steps used up their passes before they had settled says so (F-1756, ADR 1812).

use crate::held_back::TimeNotice;
use serde_json::{json, Value};

/// How the passes of one time step ended, for a solver that ends them by a tolerance.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Passes {
    /// Whether the tolerance ended them, and not their greatest number.
    pub settled: bool,
    /// Last change, in the unit of the tolerance.
    pub change: f64,
    pub tolerance: f64,
    pub tolerance_key: &'static str,
    /// Greatest number of passes.
    pub most: usize,
    pub most_key: &'static str,
}

/// One step that did not settle.
#[derive(Debug, Clone, Copy)]
struct Step {
    step: usize,
    time: f64,
    change: f64,
}

impl Step {
    fn to_json(self) -> Value {
        json!({"step": self.step, "time": self.time, "change": self.change})
    }
}

/// The steps of a run that did not settle.
#[derive(Debug, Clone, Default)]
pub(crate) struct UnsettledSteps {
    steps: usize,
    unsettled: usize,
    /// The first and the worst one, and how the passes of the worst one ended.
    found: Option<(Step, Step, Passes)>,
}

impl UnsettledSteps {
    /// Count `step`, which ended at `time`; whether it is the first that did not settle.
    pub(crate) fn add(&mut self, step: usize, time: f64, passes: Passes) -> bool {
        self.steps += 1;
        if passes.settled {
            return false;
        }
        self.unsettled += 1;
        let change = passes.change;
        let this = Step { step, time, change };
        match &mut self.found {
            None => {
                self.found = Some((this, this, passes));
                true
            }
            Some((_, worst, how)) => {
                if change > worst.change || worst.change.is_nan() {
                    (*worst, *how) = (this, passes);
                }
                false
            }
        }
    }

    /// The notice, once a step did not settle. What counts is in the first 300 characters, as in `held_back.rs`.
    pub(crate) fn notice(&self) -> Option<TimeNotice> {
        let (first, worst, p) = self.found.as_ref()?;
        let message = format!(
            "{} of {} time steps did not settle: {} = {} passes were used up before {} = {:e} was reached. First: step {} at {:.6e} s, \
             last change {:.2e}; worst: step {} at {:.6e} s, {:.2e}. Shorten the time step or raise {} (ADR 1812)",
            self.unsettled,
            self.steps,
            p.most_key,
            p.most,
            p.tolerance_key,
            p.tolerance,
            first.step,
            first.time,
            first.change,
            worst.step,
            worst.time,
            worst.change,
            p.most_key
        );
        Some(TimeNotice {
            key: "unsettled_steps",
            first_step: first.step,
            fields: json!({
                "unsettled": self.unsettled, "steps": self.steps, "first": first.to_json(), "worst": worst.to_json(),
                "tolerance": p.tolerance, "tolerance_key": p.tolerance_key, "passes": p.most, "passes_key": p.most_key,
                "message": &message,
            }),
            message,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// U4: the counts, the first and the worst step.
    #[test]
    fn u4_the_first_and_the_worst_step() {
        let mut all = UnsettledSteps::default();
        let steps = [(true, 1e-9), (false, 2e-8), (true, 1e-9), (false, 5e-6), (false, 3e-7)];
        let firsts = steps.iter().enumerate().filter(|(i, (settled, change))| {
            assert_eq!(all.notice().is_some(), *i > 1);
            let passes = Passes {
                settled: *settled,
                change: *change,
                tolerance: 1e-8,
                tolerance_key: "the.tolerance",
                most: 30,
                most_key: "the.passes",
            };
            all.add(i + 1, 0.5 * (i + 1) as f64, passes)
        });
        assert_eq!(firsts.count(), 1);
        let n = all.notice().unwrap();
        let f = &n.fields;
        assert_eq!((n.key, n.first_step), ("unsettled_steps", 2));
        assert_eq!((&f["unsettled"], &f["steps"]), (&json!(3), &json!(5)));
        assert_eq!(f["first"], json!({"step": 2, "time": 1.0, "change": 2e-8}));
        assert_eq!(f["worst"], json!({"step": 4, "time": 2.0, "change": 5e-6}));
        for part in [
            "3 of 5 time steps",
            "the.passes = 30",
            "the.tolerance = 1e-8",
            "raise the.passes",
        ] {
            assert!(n.message.contains(part), "{part}: {}", n.message);
        }
        assert!(n.message.find("(ADR 1812)").unwrap() < 300, "{}", n.message);
    }
}
