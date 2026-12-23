//! A steady run whose residuals have grown says so (F-1315, ADR 1387): a read-only watch of the two flow residuals.
//!
//! The *held level* is the largest value of the last [`WINDOW`] iterations, `L` the smallest held level so far. The run has
//! *grown* when every value of the last [`WINDOW`] iterations is above [`FACTOR`] `L`, and has *recovered* when later every one
//! is at or below the `L` of that moment. A falling, a standing and a cycling residual keep the ratio at 1 or less.

use serde_json::{json, Value};
use std::collections::VecDeque;

/// Iterations a level must be held for: the window of the steady guard (ADR 0077).
pub const WINDOW: usize = 50;
/// Growth of a held level that is reported: the class "grows" of ADR 1377.
pub const FACTOR: f64 = 10.0;
/// Smallest face angle, degrees, at which `simplec` was seen to leave its solution (ADR 0084).
pub const STEEP_FACES: f64 = 55.0;

/// What to try when a run has grown, only where a measurement supports it: `simplec` with the gradient correction on a mesh
/// whose steepest face has at least [`STEEP_FACES`] degrees.
pub fn advice(algorithm: &str, velocity_correction: &str, steepest: impl FnOnce() -> f64) -> Option<String> {
    if algorithm != "simplec" || velocity_correction != "gradient" {
        return None;
    }
    let angle = steepest();
    (angle >= STEEP_FACES).then(|| {
        format!(
            "the mesh has faces of up to {angle:.1} degrees, where simplec can leave its solution: try \
             solver.velocity_correction = \"face_flux\" (ADR 0084, ADR 1377)"
        )
    })
}

/// Numbers of a growth that was found.
#[derive(Debug, Clone, PartialEq)]
pub struct Growth {
    /// `res_u` or `res_p`.
    pub quantity: &'static str,
    /// Smallest value before the growth, and its iteration.
    pub lowest: (f64, usize),
    /// Largest value since then, and its iteration.
    pub largest: (f64, usize),
    /// The lowest held level, which it must fall to again.
    pub level: f64,
    /// Iteration at which it was called grown.
    pub found_at: usize,
    /// What to try, where a measurement supports it.
    pub advice: Option<String>,
}

impl Growth {
    /// Largest over smallest value.
    pub fn factor(&self) -> f64 {
        self.largest.0 / self.lowest.0
    }

    /// The sentence for the user; `ended`: the run is over.
    pub fn message(&self, ended: bool) -> String {
        let name = if self.quantity == "res_u" {
            "velocity"
        } else {
            "pressure"
        };
        let numbers = if ended {
            "its reported numbers (forces, pressure drop, fields) are not a solution"
        } else {
            "the numbers so far are not a solution"
        };
        let times = if self.factor() < 1e4 {
            format!("{:.0}", self.factor())
        } else {
            format!("{:.1e}", self.factor())
        };
        let advice = self.advice.as_ref().map_or(String::new(), |a| format!("; {a}"));
        format!(
            "the {name} residual has grown: lowest {:.2e} at iteration {}, largest since {:.2e} at iteration {}, {times} times; \
             the run has left its solution or never reached one, so {numbers}{advice}",
            self.lowest.0,
            self.lowest.1,
            self.largest.0,
            self.largest.1,
        )
    }

    /// The record of the `finish` event and of the status.
    pub fn to_json(&self, ended: bool) -> Value {
        json!({
            "quantity": self.quantity, "lowest": self.lowest.0, "lowest_iteration": self.lowest.1,
            "largest": self.largest.0, "largest_iteration": self.largest.1, "factor": self.factor(),
            "found_at": self.found_at, "message": self.message(ended),
        })
    }
}

/// The watch of one residual.
#[derive(Debug, Clone)]
struct Series {
    last: VecDeque<f64>,
    level: f64,
    lowest: (f64, usize),
}

impl Series {
    fn new() -> Self {
        Series {
            last: VecDeque::with_capacity(WINDOW),
            level: f64::INFINITY,
            lowest: (f64::INFINITY, 0),
        }
    }

    /// Takes the value of iteration `n`; whether the residual has grown.
    fn push(&mut self, n: usize, x: f64) -> bool {
        if self.last.len() == WINDOW {
            self.last.pop_front();
        }
        self.last.push_back(x);
        if x < self.lowest.0 {
            self.lowest = (x, n);
        }
        if self.last.len() < WINDOW {
            return false;
        }
        self.level = self.level.min(self.held());
        self.last.iter().copied().fold(f64::INFINITY, f64::min) > FACTOR * self.level
    }

    fn held(&self) -> f64 {
        self.last.iter().copied().fold(0.0, f64::max)
    }
}

/// The watch of a steady run.
#[derive(Debug, Clone)]
pub struct GrowthWatch {
    series: [Series; 2],
    /// The growth and the residual it is of.
    found: Option<(Growth, usize)>,
}

impl Default for GrowthWatch {
    fn default() -> Self {
        GrowthWatch {
            series: [Series::new(), Series::new()],
            found: None,
        }
    }
}

impl GrowthWatch {
    /// The growth the run is in, if any.
    pub fn found(&self) -> Option<&Growth> {
        self.found.as_ref().map(|f| &f.0)
    }

    /// Call after every iteration; `true` when the run is called grown at this one.
    pub fn observe(&mut self, iteration: usize, res_u: f64, res_p: f64) -> bool {
        let x = [res_u, res_p];
        if x.iter().any(|v| !v.is_finite()) {
            return false;
        }
        let grown = [
            self.series[0].push(iteration, res_u),
            self.series[1].push(iteration, res_p),
        ];
        if let Some((g, k)) = &mut self.found {
            if x[*k] > g.largest.0 {
                g.largest = (x[*k], iteration);
            }
            if self.series[*k].held() <= g.level {
                self.found = None;
            }
            return false;
        }
        let Some(k) = grown.iter().position(|&g| g) else {
            return false;
        };
        let s = &self.series[k];
        // the window holds every value since the level was passed for good; an earlier peak is not kept
        let largest = s.last.iter().enumerate().fold((0.0, 0), |m, (i, &v)| {
            if v > m.0 {
                (v, iteration + 1 + i - s.last.len())
            } else {
                m
            }
        });
        let growth = Growth {
            quantity: ["res_u", "res_p"][k],
            lowest: s.lowest,
            largest,
            level: s.level,
            found_at: iteration,
            advice: None,
        };
        self.found = Some((growth, k));
        true
    }

    /// Adds what to try to the growth just found.
    pub fn advise(&mut self, advice: Option<String>) {
        if let Some((g, _)) = &mut self.found {
            g.advice = advice;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn watch(series: impl IntoIterator<Item = f64>) -> (GrowthWatch, Vec<usize>) {
        let (mut w, mut at) = (GrowthWatch::default(), Vec::new());
        for (i, x) in series.into_iter().enumerate() {
            if w.observe(i + 1, x, 1e-3) {
                at.push(i + 1);
            }
        }
        (w, at)
    }

    #[test]
    fn n1_falling_standing_cycling_and_spiked_histories_are_not_grown() {
        let none = |name: &str, s: Vec<f64>| {
            let (w, at) = watch(s);
            assert!(at.is_empty() && w.found().is_none(), "{name}: {at:?}");
        };
        none("falling", (0..600).map(|n| 0.98f64.powi(n)).collect());
        none("standing", vec![1e-4; 600]);
        none("zero", vec![0.0; 600]);
        for period in 1..=40usize {
            let cycle = (0..600).map(|n| if n % period == 0 { 1.0 } else { 1e-6 });
            none("cycle", cycle.collect());
        }
        let mut spike = vec![1e-6; 600];
        spike[300..349].fill(1.0);
        none("spike of 49", spike);
    }

    #[test]
    fn a7_the_advice_needs_simplec_the_gradient_correction_and_steep_faces() {
        let a = advice("simplec", "gradient", || 73.4).unwrap();
        assert!(a.contains("73.4 degrees") && a.contains("face_flux"), "{a}");
        assert!(advice("simplec", "gradient", || 55.0).is_some());
        for (algorithm, correction, angle) in [
            ("simple", "gradient", 73.4),
            ("coupled", "gradient", 73.4),
            ("simplec", "face_flux", 73.4),
            ("simplec", "gradient", 54.9),
        ] {
            assert_eq!(
                advice(algorithm, correction, || angle),
                None,
                "{algorithm} {correction} {angle}"
            );
        }
    }

    #[test]
    fn n2_a_held_rise_is_grown_and_a_fall_below_the_level_recovers() {
        let mut s = vec![1e-6; 200];
        s[120] = 5e-7;
        s.extend(vec![1.1e-5; 49]);
        assert_eq!(watch(s.clone()).1, Vec::<usize>::new());
        s.push(2e-5);
        let (w, at) = watch(s.clone());
        assert_eq!(at, [250]);
        let g = w.found().unwrap();
        assert_eq!((g.quantity, g.lowest, g.largest), ("res_u", (5e-7, 121), (2e-5, 250)));
        assert!((g.factor() - 40.0).abs() < 1e-9);
        let m = g.message(true);
        for part in [
            "velocity residual has grown",
            "at iteration 121",
            "40 times",
            "are not a solution",
        ] {
            assert!(m.contains(part), "{part}: {m}");
        }
        s.extend(vec![1e-6; 49]);
        assert!(watch(s.clone()).0.found().is_some());
        s.push(1e-6);
        assert!(watch(s.clone()).0.found().is_none());
        s.extend(vec![1.0; 50]);
        assert_eq!(watch(s).1, [250, 350]);
    }
}
