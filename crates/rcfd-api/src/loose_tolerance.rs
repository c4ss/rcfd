//! A gas run in time whose `fluid.inner_tolerance` is too loose for its steps says so (F-1644, ADR 1725).
//! [`rcfd_fv::varden::InnerRest`] is the measure of one step; here it is summed over the run.

use crate::case::Case;
use crate::held_back::TimeNotice;
use crate::sim::{get_f, get_s};
use rcfd_fv::varden::InnerRest;
use serde_json::{json, Value};

/// The run is said to lag when the steps left more than this share of the way the quantity went (D2, as ADR 1704 D5a).
const SHARE: f64 = 0.01;

/// A way shorter than this part of the reference (0.03 K, 0.03 m/s in air) is not judged any finer than one of that length, so a
/// settled flow is not reported (D2).
const SHORT: f64 = 1e-4;

/// One quantity over the run.
#[derive(Debug, Clone, Copy, Default)]
struct Way {
    /// Sum of the changes of the steps.
    went: f64,
    /// Sum of what the steps left of them.
    left: f64,
    reference: f64,
}

impl Way {
    fn short_of(&self) -> f64 {
        self.left / self.went.max(SHORT * self.reference)
    }
}

/// What the steps of a run left because the tolerance ended their inner iterations.
#[derive(Debug, Clone, Default)]
pub struct LooseTolerance {
    ways: [Way; 2],
    /// Steps counted so far that ended by the tolerance.
    steps: usize,
    tolerance: f64,
    /// The step at which the run was first found to lag.
    first_step: Option<usize>,
}

impl LooseTolerance {
    /// Add `step`; whether the run is found to lag for the first time.
    pub fn add(&mut self, step: usize, tolerance: f64, rest: &[InnerRest; 2]) -> bool {
        self.steps += 1;
        self.tolerance = tolerance;
        for (w, r) in self.ways.iter_mut().zip(rest) {
            w.went += r.step;
            w.left += r.left;
            w.reference = r.reference;
        }
        let first = self.first_step.is_none() && self.ways.iter().any(|w| w.short_of() > SHARE);
        if first {
            self.first_step = Some(step);
        }
        first
    }

    /// The worse quantity: name, share left and way.
    fn worst(&self) -> (&'static str, Way) {
        let [u, t] = self.ways;
        if u.short_of() > t.short_of() {
            ("velocity", u)
        } else {
            ("temperature", t)
        }
    }

    /// The tolerance that would do: what a step leaves goes with the tolerance, so the one that leaves half of [`SHARE`], down to a
    /// power of ten and at least one below the present one (D3).
    pub fn enough(&self) -> f64 {
        let per_step = |w: &Way| w.went.max(SHORT * w.reference) / (self.steps.max(1) as f64 * w.reference);
        let lags = self.ways.iter().filter(|w| w.short_of() > SHARE);
        let t = lags.map(|w| 0.5 * SHARE * per_step(w).min(self.tolerance / w.short_of()));
        let t = t.fold(self.tolerance / 10.0, f64::min).max(1e-14);
        10f64.powf((t.log10() + 1e-9).floor())
    }

    /// One sentence for the user; what counts is in the first 300 characters, as in `held_back.rs`.
    pub fn message(&self) -> String {
        let (quantity, w) = self.worst();
        format!(
            "The values in time are wrong by about {:.2} % of the change of the {quantity}: fluid.inner_tolerance = {:e} ends the \
             inner iterations of a step too early for solver.dt (found at step {}); set fluid.inner_tolerance = {:e}, and \
             fluid.inner_iterations high enough to reach it (ADR 1725)",
            100.0 * w.short_of(),
            self.tolerance,
            self.first_step.unwrap_or(0),
            self.enough()
        )
    }

    /// The notice, once the run was found to lag.
    pub fn notice(&self) -> Option<TimeNotice> {
        Some(TimeNotice {
            key: "loose_tolerance",
            first_step: self.first_step?,
            message: self.message(),
            fields: self.to_json(),
        })
    }

    /// The fields of the `finish` event and of the status.
    pub fn to_json(&self) -> Value {
        let (quantity, w) = self.worst();
        json!({
            "steps": self.steps, "first_step": self.first_step, "quantity": quantity, "share": w.short_of(),
            "tolerance": self.tolerance, "enough": self.enough(), "message": self.message(),
        })
    }
}

/// D5: a tolerance with which a run of `solver.end_time / solver.dt` steps cannot be right to [`SHARE`] even if its gas changed by
/// its whole temperature or by the speed of sound: the tolerance and the steps.
pub fn loose_for_any(case: &Case) -> Option<(f64, f64)> {
    let gas = crate::vd::enabled(case) && get_s(case, "solver.algorithm") == "pimple";
    let steps = get_f(case, "solver.end_time") / get_f(case, "solver.dt");
    let tolerance = get_f(case, "fluid.inner_tolerance");
    (gas && steps.is_finite() && tolerance * steps > SHARE).then_some((tolerance, steps))
}
