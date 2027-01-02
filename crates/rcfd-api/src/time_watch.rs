//! F-1748 (ADR 1804): ends a run whose time stands still, or whose step has become so short that its end is out of reach.

/// `end_kind` of a run that this watch ended.
pub const TIME_STEP_COLLAPSED: &str = "time_step_collapsed";

/// A collapsed step is shorter than this share of the longest step of the run and of the time that is left (ADR 1804 D2).
const SHARE: f64 = 1e-9;
/// So many collapsed steps one after the other end the run (D2); a sudden start may need a few very short ones.
const STEPS: usize = 1000;

/// The times of a run in time.
#[derive(Debug, Clone, Default)]
pub(crate) struct TimeWatch {
    time: Option<f64>,
    longest: f64,
    short: usize,
    /// The run was ended by this watch.
    pub(crate) tripped: bool,
}

impl TimeWatch {
    /// Looks at the time after a step of a run that goes on to `end`; says why the run cannot get there.
    pub(crate) fn step(&mut self, time: f64, end: f64) -> Option<String> {
        let before = self.time.replace(time)?;
        let (dt, left) = (time - before, end - time);
        self.longest = self.longest.max(dt);
        let what = if dt == 0.0 {
            "the time no longer advances, because the step is shorter than the last digit of the time".into()
        } else {
            let collapsed = dt > 0.0 && dt < SHARE * self.longest.min(left);
            self.short = if collapsed { self.short + 1 } else { 0 };
            if self.short < STEPS {
                return None;
            }
            format!("the last {STEPS} steps were too short to reach the end, the last one {dt:.3e} s")
        };
        self.tripped = true;
        Some(format!(
            "the time step has collapsed at t = {time:.6e} s, {left:.3e} s before solver.end_time: {what} (the longest step \
             of this run was {:.3e} s)",
            self.longest
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S3: a step below the last digit of the time ends the run, whatever chose the step.
    #[test]
    fn s3_a_time_that_stands_still_ends_the_run() {
        let (mut w, t) = (TimeWatch::default(), 1e14);
        assert_eq!(w.step(t, 1e15), None);
        let why = w.step(t + 1e-3, 1e15).expect("the time stands still");
        assert!(why.contains("no longer advances") && w.tripped, "{why}");
    }

    /// S4: a far end, a short start and a short last step are no collapse.
    #[test]
    fn s4_sound_runs_go_on() {
        let mut far = TimeWatch::default();
        assert!((0..5000).all(|i| far.step(f64::from(i) * 1e-3, 1e15).is_none()));

        let (mut w, mut t) = (TimeWatch::default(), 0.0);
        let mut go = |dt: f64, end: f64| {
            t += dt;
            w.step(t, end)
        };
        assert_eq!((go(0.0, 1.0), go(1e-3, 1.0)), (None, None));
        for _ in 0..2 {
            assert!((0..999).all(|_| go(1e-15, 1.0).is_none()));
            assert_eq!(go(1e-3, 1.0), None);
        }
        // 1000 short steps are a collapse, and the last step to the end is none
        assert!((0..999).all(|_| go(1e-15, 1.0).is_none()));
        assert!(go(1e-15, 1.0).is_some());

        let mut last = TimeWatch::default();
        let times = [0.0, 0.5, 1.0 - 1e-13, 1.0];
        assert!(times.iter().all(|t| last.step(*t, 1.0).is_none()));
    }
}
