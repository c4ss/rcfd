//! A run in time with `fluid.convective_diagonal = "kept"` whose steps lag says so (F-1623, ADR 1704 amendment 3).
//! [`rcfd_fv::varden::HeldBack`] is the measure of one step.

use rcfd_fv::varden::HeldBack;
use serde_json::{json, Value};

/// A notice that the values of a run in time are not right in time, and why: `held_back` (ADR 1704), `loose_tolerance` (ADR 1725)
/// or `pressure_floor` (ADR 1727); that its steps did not settle: `unsettled_steps` (ADR 1812); or why a steady run did not converge: `steady_floor` (ADR 1728);
/// or that the heat of a steady run on joined ends does not add up: `joined_heat` (ADR 1906).
#[derive(Debug, Clone)]
pub struct TimeNotice {
    /// Its key in the `finish` event and the status, and the `kind` of its `warning` event.
    pub key: &'static str,
    /// The step at which it was said.
    pub first_step: usize,
    /// The sentence for the user.
    pub message: String,
    /// The fields under `key`, the message included.
    pub fields: Value,
}

impl TimeNotice {
    /// The `warning` event.
    pub fn warning(&self) -> Value {
        let mut w = self.fields.clone();
        w["kind"] = json!(self.key);
        w
    }
}

/// The steps of a run that ended with a part of their change held back.
#[derive(Debug, Clone)]
pub struct Lagging {
    /// The first such step.
    pub first_step: usize,
    /// How many there are so far.
    pub steps: usize,
    /// The one with the largest part left, over the reference of its quantity.
    pub worst: HeldBack,
    /// Its step.
    pub worst_step: usize,
}

impl Lagging {
    /// Count what `step` left into the record `so_far`; whether it is the first.
    pub fn count(so_far: &mut Option<Lagging>, step: usize, left: HeldBack) -> bool {
        let Some(l) = so_far else {
            *so_far = Some(Lagging {
                first_step: step,
                steps: 1,
                worst: left,
                worst_step: step,
            });
            return true;
        };
        l.steps += 1;
        if left.relative > l.worst.relative {
            (l.worst, l.worst_step) = (left, step);
        }
        false
    }

    /// One sentence for the user. A notice of the values keeps its first 300 characters (`rcfd-workspace`), so what counts is in front.
    pub fn message(&self) -> String {
        let (w, n) = (&self.worst, self.steps);
        format!(
            "The values in time are not to be used until this is gone: fluid.convective_diagonal = \"kept\" holds the solution back, {n} \
             step{} so far (first: {}) ended with up to {:.3e} {} of {} still to come (step {}, cell {}); raise \
             fluid.inner_iterations or shorten solver.dt, it takes several inner iterations for each unit of the flow Courant number \
             where gas comes in (ADR 1704)",
            if n == 1 { "" } else { "s" },
            self.first_step,
            w.left,
            w.unit(),
            w.quantity,
            self.worst_step,
            w.cell
        )
    }

    /// The notice of these steps.
    pub fn notice(&self) -> TimeNotice {
        TimeNotice {
            key: "held_back",
            first_step: self.first_step,
            message: self.message(),
            fields: self.to_json(),
        }
    }

    /// The fields of the `finish` event and of the status.
    pub fn to_json(&self) -> Value {
        let w = &self.worst;
        json!({
            "steps": self.steps, "first_step": self.first_step, "quantity": w.quantity, "left": w.left, "unit": w.unit(),
            "cell": w.cell, "step": self.worst_step, "message": self.message(),
        })
    }
}
