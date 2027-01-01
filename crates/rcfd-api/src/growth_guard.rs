//! F-1797 (ADR 1853): a carried quantity that grows from sweep to sweep. The part of the diffusion along a steep face is taken from
//! the sweep before; where the diffusivity jumps across such cells its error can grow without limit, and the normalised residual
//! does not show it. The guard looks at the values: first it lowers the relaxation of that quantity, and where that does not help it
//! ends the run. A quantity that does not grow is only read.

use crate::case::Case;
use crate::field_growth::{largest_change, Grown, FACTOR, FIRST};
use rcfd_fv::field::ScalarField;
use rcfd_fv::geometry::FvGeometry;
use serde_json::{json, Value};

/// The key that says what the guard does.
pub(crate) const KEY: &str = "solver.growth_guard";
/// Lowest relaxation the guard goes to.
const LOWEST: f64 = 0.05;
/// A change above this many times the measure, in [`SLOW_SWEEPS`] sweeps in a row, lowers the relaxation.
const SLOW: f64 = 3.0;
const SLOW_SWEEPS: usize = 5;
/// Sweeps in a row above [`FACTOR`] times the measure that end the run.
const STOP_SWEEPS: usize = 10;
/// Slow growth: this many sweeps in a row above [`FACTOR`] times the measure without the present range, the last change at least
/// [`CREEP_RISE`] times the first, and a range of the values above [`CREEP_RANGE`] times that measure.
const CREEP_SWEEPS: usize = 50;
const CREEP_RISE: f64 = 1.1;
const CREEP_RANGE: f64 = 1e4;
/// A range of the values above this many times that measure ends the run at once, when the change is above [`FACTOR`] times it. Without
/// [`CREEP_FLOOR`], which grows with the values and would hide this.
const FAR: f64 = 1e6;
/// Part of the largest value below which a change is taken for rounding or a late start.
const CREEP_FLOOR: f64 = 1e-6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Mode {
    #[default]
    Off,
    Stop,
    Relax,
}

/// What the guard says after a sweep.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Verdict {
    Fine,
    Lower,
    Stop(Grown),
}

/// The changes of the last sweeps in a row that were above a limit.
#[derive(Debug, Clone, Default)]
struct Streak(Vec<f64>);

impl Streak {
    /// Adds `change`; whether the last `n` were all above `limit` and the last of them is at least `rise` times the first.
    fn add(&mut self, change: f64, limit: f64, n: usize, rise: f64) -> bool {
        if change > limit {
            self.0.push(change);
            if self.0.len() > n {
                self.0.remove(0);
            }
        } else {
            self.0.clear();
        }
        self.0.len() >= n && change >= rise * self.0[self.0.len() - n]
    }
}

/// Watches one carried quantity of a run.
#[derive(Debug, Clone, Default)]
pub(crate) struct GrowthGuard {
    mode: Mode,
    /// A scale the quantity has by its nature: 1 for a mass fraction.
    unit: f64,
    /// Extremes of the start and of the values set on boundaries and in zones so far.
    given: Option<[f64; 2]>,
    sweeps: usize,
    /// Largest change of the first sweeps, in time per second.
    first: f64,
    slow: Streak,
    fast: Streak,
    creep: Streak,
}

impl GrowthGuard {
    /// The guard that `solver.growth_guard` asks for; `mass_fraction` gives the quantity the scale 1.
    pub(crate) fn of(case: &Case, mass_fraction: bool) -> Self {
        let v = case.tree.get(KEY).ok();
        let mode = match v.as_ref().and_then(|v| v.as_str()) {
            Some("relax") => Mode::Relax,
            Some("stop") => Mode::Stop,
            _ => Mode::Off,
        };
        GrowthGuard {
            mode,
            unit: if mass_fraction { 1.0 } else { 0.0 },
            ..Default::default()
        }
    }

    /// The values before a sweep, for [`GrowthGuard::look`]; `None` when nothing is watched.
    pub(crate) fn before(&self, field: &ScalarField) -> Option<Vec<f64>> {
        (self.mode != Mode::Off).then(|| field.values.clone())
    }

    fn widen(&mut self, v: impl IntoIterator<Item = f64>) {
        for x in v.into_iter().filter(|x| x.is_finite()) {
            let [lo, hi] = self.given.unwrap_or([x, x]);
            self.given = Some([lo.min(x), hi.max(x)]);
        }
    }

    fn given_range(&self) -> f64 {
        self.given.map_or(0.0, |[lo, hi]| hi - lo)
    }

    /// The rule: the values before and after a sweep and, in time, the step and the largest source, which may add its value in
    /// every second.
    fn check(&mut self, before: &[f64], after: &[f64], time: Option<[f64; 2]>, can_lower: bool) -> Verdict {
        let (most, [lo, hi]) = largest_change(before, after);
        let [step, source] = time.unwrap_or([1.0, 0.0]);
        self.sweeps += 1;
        if self.sweeps <= FIRST {
            self.first = self.first.max(most.change / step);
            return Verdict::Fine;
        }
        let own = (self.first.max(source) * step).max(self.given_range()).max(self.unit);
        let measure = own.max(1e-3 * (hi - lo));
        let lower = self.slow.add(most.change, SLOW * measure, SLOW_SWEEPS, 1.0);
        let fast = self.fast.add(most.change, FACTOR * measure, STOP_SWEEPS, 1.0);
        // only against start and set values that differ or a mass fraction: after a uniform start any value is far outside
        let size = self.given.map_or(0.0, |[lo, hi]| lo.abs().max(hi.abs()));
        let known = self.given_range().max(self.unit) > CREEP_FLOOR * size;
        let far = known && most.change > FACTOR * own && hi - lo > FAR * own;
        let own = own.max(CREEP_FLOOR * lo.abs().max(hi.abs()));
        let creep = self.creep.add(most.change, FACTOR * own, CREEP_SWEEPS, CREEP_RISE);
        let stop = far || fast || creep && hi - lo > CREEP_RANGE * own;
        if !(stop || lower && can_lower) {
            return Verdict::Fine;
        }
        (self.slow, self.fast, self.creep) = Default::default();
        if stop {
            Verdict::Stop(most)
        } else {
            Verdict::Lower
        }
    }

    /// Looks at `field` after a sweep that started from `before`. `relax` is the relaxation of a steady run, which the guard may
    /// lower; `dt` the step of a run in time.
    pub(crate) fn look(&mut self, before: &[f64], now: &mut Carried, dt: Option<f64>) -> Option<Notice> {
        if dt.is_some() && now.sink.is_some_and(|k| k.iter().any(|k| *k < 0.0)) {
            return None;
        }
        if self.sweeps == 0 {
            self.widen(before.iter().copied());
        }
        let (geom, field) = (now.geom, now.field);
        let set = field.boundary_coeffs(geom);
        for (pi, p) in geom.mesh.patches().iter().enumerate() {
            if !field.bc(pi).is_coupled() {
                let faces = p.faces().filter(|&f| !geom.empty[f]).map(|f| &set[f - geom.n_internal]);
                self.widen(faces.filter(|c| c.a == 0.0).map(|c| c.b));
            }
        }
        self.widen(now.fixed.into_iter().flatten().flatten().copied());
        let may_lower = self.mode == Mode::Relax && now.relax.as_ref().is_some_and(|r| **r > LOWEST);
        let source = now
            .source
            .map_or(0.0, |s| s.iter().fold(0.0, |a: f64, x| a.max(x.abs())));
        let relax = match self.check(before, &field.values, dt.map(|dt| [dt, source]), may_lower) {
            Verdict::Fine => return None,
            Verdict::Lower => {
                let r = now.relax.as_deref_mut()?;
                let old = *r;
                *r = (0.5 * old).max(LOWEST);
                Some([old, *r])
            }
            Verdict::Stop(_) => None,
        };
        let (cell, value) =
            field.values.iter().copied().enumerate().fold(
                (0, 0.0),
                |a, (c, v)| {
                    if v.abs() > f64::abs(a.1) {
                        (c, v)
                    } else {
                        a
                    }
                },
            );
        Some(Notice {
            relax,
            factor: now.relax.as_deref().copied(),
            cell,
            value,
            given: self.given,
            source,
        })
    }
}

/// A carried quantity as the guard sees it.
pub(crate) struct Carried<'a> {
    pub geom: &'a FvGeometry,
    pub field: &'a ScalarField,
    pub source: Option<&'a [f64]>,
    pub sink: Option<&'a [f64]>,
    pub fixed: Option<&'a [Option<f64>]>,
    pub relax: Option<&'a mut f64>,
}

/// Smallest and largest of `v`.
pub(crate) fn extremes(v: &[f64]) -> [f64; 2] {
    v.iter()
        .fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], x| [a.min(*x), b.max(*x)])
}

/// What the guard did or found.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Notice {
    /// The relaxation before and after it was lowered; `None`: the run has to end.
    pub relax: Option<[f64; 2]>,
    /// The relaxation now; `None` in time.
    factor: Option<f64>,
    pub cell: usize,
    pub value: f64,
    given: Option<[f64; 2]>,
    source: f64,
}

impl Notice {
    /// The sentence for the user. `what` is the quantity, `section` the table that holds its `relax`, `at` the iteration or step.
    pub(crate) fn message(&self, what: &str, section: &str, at: &str, centre: [f64; 3], steepest: f64) -> String {
        let [x, y, z] = centre;
        let given = self
            .given
            .map_or("none".into(), |[lo, hi]| format!("{lo:.4e} to {hi:.4e}"));
        let facts = format!(
            "{what} grows from one {} to the next: {:.3e} in cell {} at ({x:.4e}, {y:.4e}, {z:.4e}) at {at}; steepest face of this cell {steepest:.1} degrees; start and set values \
             {given}, largest source {:.3e}",
            if self.factor.is_some() { "iteration" } else { "step" },
            self.value,
            self.cell,
            self.source
        );
        const CAUSE: &str =
            "The usual cause is steep cells (the line between two cells far off the normal of their face) where the \
                             diffusivity jumps, as it does where a wall layer meets free tetrahedra";
        if let Some([from, to]) = self.relax {
            return format!(
                "{facts}. {CAUSE}. {section}.relax is lowered from {from} to {to} for the rest of this run; the settled result does \
                 not depend on it. Write {section}.relax = {to} to start with it ({KEY} = \"stop\" or \"off\" leaves it alone)"
            );
        }
        let remedy = match self.factor {
            Some(r) if r > LOWEST => {
                format!("try {section}.relax below {r}, which cures a part of these cases only, or ")
            }
            Some(_) => "a lower relaxation does not cure it: ".into(),
            None => "make solver.dt smaller, or ".into(),
        };
        format!(
            "{facts}; its values are not a solution and the run ends. {CAUSE}. What helps: {remedy}make these cells less steep, or \
             set solver.gradient_secondary_limiter = \"barth_jespersen\", which changes the result where the diffusivity jumps. \
             {KEY} = \"off\" switches this check off"
        )
    }

    /// The fields of the event.
    pub(crate) fn to_json(&self, what: &str, message: &str) -> Value {
        json!({
            "kind": if self.relax.is_some() { "relaxation_lowered" } else { "field_growth" },
            "quantity": what, "value": self.value, "cell": self.cell, "given": self.given,
            "relax": self.relax.map(|r| r[1]), "message": message,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first verdict on a field of two cells whose second one changes by `change(n)` in sweep `n`, and its sweep.
    fn first(mut guard: GrowthGuard, change: impl Fn(usize) -> f64) -> Option<(usize, Verdict)> {
        let mut now = [0.0, 0.0];
        (1..=2000).find_map(|n| {
            let before = now;
            now[1] += change(n);
            let v = guard.check(&before, &now, None, guard.mode == Mode::Relax);
            (v != Verdict::Fine).then_some((n, v))
        })
    }

    fn guard(mode: Mode, given: [f64; 2], unit: f64) -> GrowthGuard {
        GrowthGuard {
            mode,
            unit,
            given: Some(given),
            ..Default::default()
        }
    }

    fn sign(n: usize) -> f64 {
        if n % 2 == 0 {
            1.0
        } else {
            -1.0
        }
    }

    /// B4 of ADR 1853: what is not growth gives no verdict.
    #[test]
    fn b4_sources_ignition_overshoot_and_a_settled_start_are_left_alone() {
        for mode in [Mode::Relax, Mode::Stop] {
            let fills = first(guard(mode, [0.0; 2], 0.0), |n| {
                0.02 * (1.0 - 0.98_f64.powi(n as i32)) * 0.99_f64.powi(n as i32)
            });
            assert_eq!(fills, None, "a source that fills slowly");
            // uniform for 50 sweeps, then a product of a flame in 12 sweeps
            let burns = first(guard(mode, [0.0; 2], 1.0), |n| {
                if (51..63).contains(&n) {
                    0.08
                } else {
                    0.0
                }
            });
            assert_eq!(burns, None, "an ignition");
            let swings = first(guard(mode, [0.0, 1.0], 0.0), |n| {
                let m = n as i32 - 30;
                2.0 * sign(n) * (-f64::from(m * m) / 50.0).exp()
            });
            assert_eq!(swings, None, "an overshoot");
            let rounding = first(guard(mode, [0.0, 1.0], 0.0), |n| {
                sign(n) * if n < 12 { 1e-16 } else { 1e-13 }
            });
            assert_eq!(rounding, None, "a settled start");
        }
        // far above the limit, but on its way back
        let back = |n: usize| {
            if n <= 10 {
                0.0
            } else {
                1e4 * sign(n) * 0.9_f64.powi(n as i32 - 10)
            }
        };
        assert_eq!(
            first(guard(Mode::Stop, [0.0, 1.0], 0.0), back),
            None,
            "a series that comes back"
        );
    }

    #[test]
    fn growth_lowers_first_and_then_stops() {
        let grows = |n: usize| 1e-3 * sign(n) * 1.24_f64.powi(n as i32);
        let (n, v) = first(guard(Mode::Relax, [0.0, 1.0], 0.0), grows).unwrap();
        println!("lowered at sweep {n}");
        assert!(v == Verdict::Lower && n < 60);
        let (m, v) = first(guard(Mode::Stop, [0.0, 1.0], 0.0), grows).unwrap();
        println!("ended at sweep {m}");
        assert!(matches!(v, Verdict::Stop(g) if g.cell == 1) && m > n && m < 80);
    }

    /// B8 of ADR 1853: a growth of 9 to a sweep does not wait for ten sweeps in a row.
    #[test]
    fn b8_values_a_million_times_outside_end_the_run_at_once() {
        let grows = |n: usize| {
            if n <= 10 {
                0.0
            } else {
                sign(n) * 9.0_f64.powi(n as i32 - 10)
            }
        };
        let (n, v) = first(guard(Mode::Stop, [0.0, 1.0], 0.0), grows).unwrap();
        println!("ended at sweep {n}");
        assert!(matches!(v, Verdict::Stop(_)) && n < 19);
        // a start at rest and uniform gives no measure for "far outside": a quantity that sets in late is left alone
        let late = |n: usize| if n == 11 { 50.0 } else { 0.0 };
        assert_eq!(first(guard(Mode::Stop, [300.0, 300.0], 0.0), late), None);
        assert_eq!(first(guard(Mode::Stop, [0.0, 0.0], 0.0), late), None);
    }

    /// B6 of ADR 1853: growth of 1 % to a sweep is small beside the range it has made, and ends the run all the same; a field of that
    /// size whose changes do not rise is left alone.
    #[test]
    fn b6_slow_growth_ends_the_run() {
        let all = |rate: f64| {
            first(guard(Mode::Stop, [0.0, 1.0], 0.0), move |n| {
                // the range is there before the slow part begins, so that no change is large beside it
                match n {
                    0..=10 => 0.0,
                    11 => 5e4,
                    _ => 200.0 * rate.powi(n as i32 - 11),
                }
            })
        };
        let (n, v) = all(1.01).unwrap();
        println!("slow growth ended at sweep {n}");
        assert!(matches!(v, Verdict::Stop(_)) && n < 200);
        assert_eq!(all(0.999), None);
        assert_eq!(all(1.0), None);
    }
}
