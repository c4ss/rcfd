//! F-1855 (ADR 1911): where the time of each pass of a load cycle went, for the log and for `cost` of a run. Nothing here is
//! in the report, and the solver reads none of it.

use super::progress;
use rcfd_fem::contact::condense::{work, Work};
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::time::Instant;

/// A pass shorter than this has no seconds in its line, so that two short runs say the same (ADR 1911 D2).
const SHORT: f64 = 10.0;

thread_local! {
    /// Seconds of writing checkpoints on this thread.
    static WROTE: Cell<f64> = const { Cell::new(0.0) };
    /// The passes of the last cycle on this thread.
    static PASSES: RefCell<Vec<Value>> = const { RefCell::new(Vec::new()) };
}

/// Counts `seconds` of writing.
pub(super) fn wrote(seconds: f64) {
    WROTE.set(WROTE.get() + seconds);
}

/// The passes since the last call; none when the run was no cycle.
pub(super) fn take() -> Vec<Value> {
    PASSES.take()
}

/// What was counted when a pass began.
pub(super) struct Spent {
    begun: Instant,
    work: Work,
    wrote: f64,
}

impl Spent {
    /// Before the first pass of a cycle; those of an earlier cycle go.
    pub(super) fn cycle() -> Spent {
        PASSES.take();
        Spent::now()
    }

    fn now() -> Spent {
        Spent {
            begun: Instant::now(),
            work: work(),
            wrote: WROTE.get(),
        }
    }

    /// Tells the pass that ends here, and begins the next.
    pub(super) fn pass(&mut self, pass: usize) {
        let now = Spent::now();
        let (a, b) = (&self.work, &now.work);
        let all = (now.begun - self.begun).as_secs_f64();
        let solves = b.solves - a.solves;
        let (steps, factors) = (b.steps - a.steps, b.dense_factors - a.dense_factors);
        let below = b.begun_below - a.begun_below;
        let of = |f: fn(&Work) -> f64| f(b) - f(a);
        let (dense, sparse, search) = (of(|w| w.dense), of(|w| w.passes), of(|w| w.search));
        let (condensing, writing) = (of(|w| w.condensing), now.wrote - self.wrote);
        let (beyond, left_out) = (of(|w| w.beyond), of(|w| w.below));
        let mut line = format!(
            "cycle: pass {pass} made {solves} linear solves, {below} of them with the residual at its limit and no contact point \
             changed; {steps} dense steps, {factors} dense factors"
        );
        if all >= SHORT {
            line += &format!(
                "; {all:.1} s: {dense:.1} s dense, {sparse:.1} s in the factor of the bodies, {search:.1} s in the contact \
                 search, {condensing:.1} s condensing, {writing:.1} s writing"
            );
        }
        progress::note(&line);
        let told = json!({
            "pass": pass, "seconds": all, "linear_solves": solves, "begun_below_limit": below, "dense_steps": steps,
            "dense_factors": factors, "dense_seconds": dense, "bodies_seconds": sparse, "search_seconds": search,
            "condensing_seconds": condensing, "writing_seconds": writing, "beyond_enough_seconds": beyond,
            "begun_below_limit_seconds": left_out,
        });
        PASSES.with_borrow_mut(|p| p.push(told));
        *self = now;
    }
}
