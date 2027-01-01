//! A run in time whose steps used up their passes before they had settled says so (F-1756, ADR 1812).

use crate::held_back::TimeNotice;
use serde_json::{json, Value};

/// Above this many times the tolerance, the last change of a step is said also when the case left the tolerance alone (D6).
const FAR: f64 = 1000.0;

/// How the passes of one time step ended, for a solver that ends them by a tolerance.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Passes {
    /// Whether the tolerance ended them, and not their greatest number.
    pub settled: bool,
    /// Last change, in the unit of the tolerance.
    pub change: f64,
    pub tolerance: f64,
    /// Whether the case sets the tolerance, or leaves it at its default.
    pub asked: bool,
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
    /// The step at which the run said so; none where only the count is kept.
    said: Option<usize>,
}

impl UnsettledSteps {
    /// Count `step`, which ended at `time`; whether the run says so from now on.
    pub(crate) fn add(&mut self, step: usize, time: f64, passes: Passes) -> bool {
        self.steps += 1;
        if passes.settled {
            return false;
        }
        self.unsettled += 1;
        let change = passes.change;
        let this = Step { step, time, change };
        match &mut self.found {
            None => self.found = Some((this, this, passes)),
            Some((_, worst, how)) => {
                if change > worst.change || worst.change.is_nan() {
                    (*worst, *how) = (this, passes);
                }
            }
        }
        // a last change that is no number is far off too
        let near = change <= FAR * passes.tolerance;
        let first = self.said.is_none() && (passes.asked || !near);
        if first {
            self.said = Some(step);
        }
        first
    }

    /// The count with the first and the worst step, once a step did not settle (D5).
    pub(crate) fn count(&self) -> Option<Value> {
        let (first, worst, p) = self.found.as_ref()?;
        Some(json!({
            "unsettled": self.unsettled, "steps": self.steps, "first": first.to_json(), "worst": worst.to_json(),
            "tolerance": p.tolerance, "tolerance_key": p.tolerance_key, "passes": p.most, "passes_key": p.most_key,
        }))
    }

    /// The notice, once the run says so (D6). What counts is in the first 300 characters, as in `held_back.rs`.
    pub(crate) fn notice(&self) -> Option<TimeNotice> {
        let first_step = self.said?;
        let (first, worst, p) = self.found.as_ref()?;
        let message = format!(
            "{} of {} time steps did not settle: {} = {} passes were used up before {} = {:e} was reached; mass and values \
             may be wrong there. First: step {} at {:.6e} s, last change {:.2e}; worst: step {} at {:.6e} s, {:.2e} (ADR 1812)",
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
        );
        let mut fields = self.count()?;
        fields["message"] = json!(&message);
        Some(TimeNotice {
            key: "unsettled_steps",
            first_step,
            message,
            fields,
        })
    }

    /// The notice of a run with turbulence in a gas on a moving mesh, once more than half of its steps did not settle (F-1585,
    /// ADR 1774 amendment 9). It takes the place of [`Self::notice`]; `last` is the step at which the run ended, if it has.
    pub(crate) fn most(&self, last: Option<usize>) -> Option<TimeNotice> {
        let (first, worst, p) = self.found.as_ref()?;
        if 2 * self.unsettled <= self.steps {
            return None;
        }
        // the key takes at most 1000 passes
        let other = match 3 * p.most {
            more @ ..=1000 => format!("{} = {more}", p.most_key),
            _ => "half of solver.dt".to_string(),
        };
        let message = format!(
            "{} of {} time steps did not settle, more than half: they used all {} passes, last change up to {:.2e} ({} = {:e}); before \
             you use a result, such as a discharge coefficient, compare it with a run of {other}; mass and values may be wrong. \
             First: step {} at {:.6e} s; worst: step {} at {:.6e} s (ADR 1774)",
            self.unsettled,
            self.steps,
            p.most,
            worst.change,
            p.tolerance_key,
            p.tolerance,
            first.step,
            first.time,
            worst.step,
            worst.time,
        );
        let mut fields = self.count()?;
        fields["message"] = json!(&message);
        Some(TimeNotice {
            key: "unsettled_steps",
            first_step: last.or(self.said).unwrap_or(0),
            message,
            fields,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S3 of ADR 1774: half of the steps is not yet most of them, one more is.
    #[test]
    fn s3_more_than_half_of_the_steps() {
        let mut all = UnsettledSteps::default();
        for (i, settled) in [false, true, true, false].into_iter().enumerate() {
            all.add(i + 1, 0.5, passes(settled, 2e-7, false));
        }
        assert!(all.most(None).is_none());
        all.add(5, 2.5, passes(false, 3e-7, false));
        assert!(all.notice().is_none());
        assert_eq!(all.most(None).unwrap().first_step, 0);
        let n = all.most(Some(5)).unwrap();
        assert_eq!(
            (n.key, n.first_step, &n.fields["unsettled"]),
            ("unsettled_steps", 5, &json!(3))
        );
        for part in [
            "3 of 5 time steps did not settle",
            "all 30 passes",
            "3.00e-7",
            "the.passes = 90",
        ] {
            assert!(n.message.find(part).is_some_and(|at| at < 250), "{part}: {}", n.message);
        }
    }

    fn passes(settled: bool, change: f64, asked: bool) -> Passes {
        Passes {
            settled,
            change,
            tolerance: 1e-8,
            asked,
            tolerance_key: "the.tolerance",
            most: 30,
            most_key: "the.passes",
        }
    }

    /// U4: with the default tolerance every step is counted, and the first one far above it is said, once.
    #[test]
    fn u4_a_default_tolerance_is_said_from_far_above_it() {
        for far in [1.1e-5, f64::NAN] {
            let mut all = UnsettledSteps::default();
            for (i, change) in [2e-8, 9e-6, far, 2e-5].into_iter().enumerate() {
                assert_eq!(all.add(i + 1, 0.5, passes(false, change, false)), i == 2, "{change}");
                assert_eq!(all.notice().is_some(), i >= 2);
                assert_eq!(all.count().unwrap()["unsettled"], json!(i + 1));
                assert!(all.count().unwrap().get("message").is_none());
            }
            let n = all.notice().unwrap();
            assert_eq!((n.first_step, &n.fields["first"]["step"]), (3, &json!(1)));
        }
    }

    /// U4: the counts, the first and the worst step.
    #[test]
    fn u4_the_first_and_the_worst_step() {
        let mut all = UnsettledSteps::default();
        let steps = [(true, 1e-9), (false, 2e-8), (true, 1e-9), (false, 5e-6), (false, 3e-7)];
        let firsts = steps.iter().enumerate().filter(|(i, (settled, change))| {
            assert_eq!(all.notice().is_some(), *i > 1);
            all.add(i + 1, 0.5 * (i + 1) as f64, passes(*settled, *change, true))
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
            "may be wrong there",
        ] {
            assert!(n.message.contains(part), "{part}: {}", n.message);
        }
        for advice in ["horten", "raise", "convective_diagonal"] {
            assert!(!n.message.contains(advice), "{}", n.message);
        }
        assert!(n.message.find("(ADR 1812)").unwrap() < 300, "{}", n.message);
    }
}
