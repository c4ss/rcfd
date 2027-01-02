//! A velocity component that is zero in the whole flow of a steady run (F-1819, ADR 1875). The default residual norm divides its
//! imbalance by its own size, rounding by rounding, so `res_u` stays near 1 although the flow has settled. The same for `res_T` of a
//! gas with one temperature everywhere (F-1841, ADR 1897).

use crate::held_back::TimeNotice;
use rcfd_core::vec3::Vec3;
use serde_json::json;

/// A component is at rest when its largest value is at most this part of the largest of all components (D2).
const REST: f64 = 1e-9;
/// Iterations in a row before the end for which only such a component must have held `res_u` up (D4).
const WINDOW: usize = 20;

/// The components of one iteration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Split {
    /// Largest residual of the components that are not at rest.
    pub moving: f64,
    /// The component at rest with the largest residual, and its largest value in m/s.
    still: (usize, f64),
    /// Largest value of all components, m/s.
    speed: f64,
}

/// Parts the components of `u` with their residuals; `None` when none is at rest or nothing moves. A residual is `None` for a component
/// that is not solved for.
pub fn split(residuals: &[Option<f64>; 3], u: &[Vec3]) -> Option<Split> {
    let mut top = [0.0_f64; 3];
    for v in u {
        for (t, x) in top.iter_mut().zip(v) {
            *t = t.max(x.abs());
        }
    }
    let speed = top.iter().copied().fold(0.0, f64::max);
    let (mut moving, mut still) = (None::<f64>, None::<(usize, f64)>);
    for (k, r) in residuals.iter().enumerate() {
        let Some(r) = *r else { continue };
        if !r.is_finite() {
            return None;
        }
        if top[k] > REST * speed {
            moving = Some(moving.map_or(r, |m| m.max(r)));
        } else if still.is_none_or(|(_, most)| r > most) {
            still = Some((k, r));
        }
    }
    let (moving, (k, _)) = (moving?, still?);
    Some(Split {
        moving,
        still: (k, top[k]),
        speed,
    })
}

/// How long only a component at rest has held `res_u` up.
#[derive(Debug, Clone, Default)]
pub struct RestWatch {
    held: usize,
    last: Option<(Split, f64)>,
}

impl RestWatch {
    /// Takes an iteration with the largest residual `res_u` and the target `tolerance`.
    pub fn add(&mut self, split: Option<Split>, res_u: f64, tolerance: f64) {
        match split.filter(|s| res_u >= tolerance && s.moving < tolerance) {
            Some(s) => {
                self.held += 1;
                self.last = Some((s, res_u));
            }
            None => self.held = 0,
        }
    }

    /// The notice of a run that ended at iteration `last` without converging. `norm`: the solver has `solver.residual_norm = "balance"`.
    pub fn notice(&self, last: usize, norm: bool) -> Option<TimeNotice> {
        let (s, res_u) = self.last.filter(|_| self.held >= WINDOW)?;
        let (k, most) = s.still;
        let axis = ["x", "y", "z"][k];
        let way_out = if norm {
            "set solver.residual_norm = \"balance\" (ADR 1565)"
        } else {
            "judge the run by its other residuals"
        };
        let message = format!(
            "A velocity that is zero in the whole flow keeps res_u above its target: along {axis} the flow has at most {most:.1e} m/s beside {:.1e} m/s, \
             so res_u = {res_u:.1e} is rounding divided by rounding; without it res_u is {:.1e}; {way_out}",
            s.speed, s.moving
        );
        Some(TimeNotice {
            key: "component_at_rest",
            first_step: last,
            fields: json!({
                "component": axis, "largest": most, "speed": s.speed, "res_u": res_u, "res_u_moving": s.moving,
                "set_key": norm.then_some("solver.residual_norm"), "set_value": norm.then_some("balance"), "message": message,
            }),
            message,
        })
    }
}

/// How long only an even temperature has kept a steady run of a gas from converging.
#[derive(Debug, Clone, Default)]
pub struct EvenWatch {
    held: usize,
    last: Option<([f64; 2], f64)>,
}

impl EvenWatch {
    /// Takes an iteration: whether everything but `res_t` has met its target, and the `range` of what the energy equation is solved
    /// for.
    pub fn add(&mut self, rest_met: bool, res_t: f64, tolerance: f64, range: [f64; 2]) {
        let [low, high] = range;
        if rest_met && res_t >= tolerance && high - low <= REST * high.abs().max(low.abs()) {
            self.held += 1;
            self.last = Some((range, res_t));
        } else {
            self.held = 0;
        }
    }

    /// The notice of a run that ended at iteration `last` without converging.
    pub fn notice(&self, last: usize) -> Option<TimeNotice> {
        let ([low, high], res_t) = self.last.filter(|_| self.held >= WINDOW)?;
        let part = (high - low) / high.abs().max(low.abs()).max(f64::MIN_POSITIVE);
        let message = format!(
            "The gas has one temperature everywhere, and that alone keeps the run from converging: it varies by {part:.1e} of its value, so \
             res_T = {res_t:.1e} is rounding divided by rounding; the other residuals are below their targets; set \
             solver.residual_norm = \"balance\" (ADR 1897)"
        );
        Some(TimeNotice {
            key: "even_temperature",
            first_step: last,
            fields: json!({
                "variation": part, "res_T": res_t, "set_key": "solver.residual_norm", "set_value": "balance", "message": message,
            }),
            message,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f2_a_slow_component_is_not_at_rest() {
        let u = |across: f64| [[1.0, 0.0, across], [0.5, 0.2, -across]];
        let r = [Some(1e-9), Some(2e-9), Some(0.5)];
        assert_eq!(split(&r, &u(1e-7)), None);
        let s = split(&r, &u(1e-11)).unwrap();
        assert_eq!((s.moving, s.still, s.speed), (2e-9, (2, 1e-11), 1.0));
        // nothing moves; an axis that is not solved for; a number that is not finite
        assert_eq!(split(&r, &[[0.0; 3]]), None);
        assert_eq!(split(&[Some(1e-9), Some(2e-9), None], &u(0.0)), None);
        assert_eq!(split(&[Some(f64::NAN), Some(2e-9), Some(0.5)], &u(0.0)), None);
    }

    #[test]
    fn an_even_temperature_is_told_only_when_it_alone_holds_the_run_up() {
        let told = |met: bool, res_t: f64, high: f64| {
            let mut w = EvenWatch::default();
            (0..WINDOW).for_each(|_| w.add(met, res_t, 1e-8, [300.0, high]));
            w.notice(40).map(|n| n.message)
        };
        assert!(told(true, 1.0, 300.0 + 1e-10).is_some_and(|m| m.contains("res_T") && m.contains("balance")));
        assert_eq!(told(false, 1.0, 300.0), None);
        assert_eq!(told(true, 1e-9, 300.0), None);
        assert_eq!(told(true, 1.0, 300.001), None);
        assert_eq!(told(true, 1.0, f64::NAN), None);
    }

    #[test]
    fn f1_a_growth_beside_a_component_at_rest_is_seen() {
        use crate::residual_growth::GrowthWatch;
        let (mut with, mut without) = (GrowthWatch::default(), GrowthWatch::default());
        for n in 1..=150 {
            let r = if n <= 100 { 1e-6 } else { 1e-3 };
            let s = split(&[Some(r), None, Some(0.9)], &[[1.0, 0.0, 1e-12]]).unwrap();
            with.observe(n, s.moving, 1e-6);
            without.observe(n, 0.9, 1e-6);
        }
        assert!(with.found().is_some_and(|g| g.quantity == "res_u"));
        assert!(without.found().is_none());
    }

    #[test]
    fn f2_the_notice_needs_every_one_of_the_last_iterations() {
        let s = split(&[Some(1e-9), None, Some(0.5)], &[[1.0, 0.0, 1e-12]]);
        let mut w = RestWatch::default();
        for _ in 0..WINDOW {
            assert!(w.notice(9, true).is_none());
            w.add(s, 0.5, 1e-8);
        }
        let n = w.notice(9, true).unwrap();
        assert!(
            n.message.contains("along z") && n.message.contains("residual_norm"),
            "{}",
            n.message
        );
        assert!(!w.notice(9, false).unwrap().message.contains("residual_norm"));
        w.add(None, 0.5, 1e-8);
        assert!(w.notice(9, true).is_none());
    }
}
