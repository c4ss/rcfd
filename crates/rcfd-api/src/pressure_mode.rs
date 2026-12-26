//! The notice of the period-two pressure mode during a steady run (F-1346, ADR 1421): with the gradient correction of the
//! velocity the pressure can swing from one iteration to the next on steep faces, and grow (ADR 0084, ADR 1377). The watch reads
//! the pressure of the run after each iteration and writes nothing that the run reads. Steady `simplec` can swing too where a
//! boundary sets the pressure (F-1443, ADR 1580; the cause: ADR 1570); then the notice names the key for that.

use rcfd_core::vec3;
use rcfd_fv::FvGeometry;
use serde_json::{json, Value};
use std::collections::VecDeque;

/// Largest product of successive pressure changes, over their norms, of an iteration that swings.
pub const PRODUCT: f64 = -0.9;
/// Slow form: length of the streak, and growth over the smallest swing of the streak.
pub const SLOW: (usize, f64) = (100, 10.0);
/// Steep form: iterations it looks back within the streak, and growth over the smallest swing of the run.
pub const STEEP: (usize, f64) = (10, 1e4);
/// Steep form: growth over the last `STEEP.0` iterations.
pub const RISING: f64 = 2.0;
/// Smallest largest non-orthogonality of the mesh, degrees, at which the advice holds (ADR 1414: stable at 45).
pub const GATE: f64 = 45.0;

/// Open form (ADR 1580): last iteration of the start, growth over the largest swing of the start, and smallest swing over the
/// spread of the pressure; it must also have grown by `RISING` over the last `STEEP.0` iterations.
pub const OPEN: (usize, f64, f64) = (12, 100.0, 0.01);
/// The key that completes the flux correction where a boundary sets the pressure (ADR 0102).
pub const OPEN_KEY: &str = "solver.simplec_boundary_compensation";

/// The judge of a history of products and swings.
#[derive(Debug, Clone, Default)]
pub struct Judge {
    seen: usize,
    /// Smallest swing of the run, and its iteration.
    lowest: Option<(f64, usize)>,
    /// The last swings, one more than the steep form looks back.
    recent: VecDeque<f64>,
    /// Length of the present streak.
    streak: usize,
    /// Smallest swing of the streak, and its iteration.
    streak_lowest: (f64, usize),
}

impl Judge {
    /// Takes one iteration: the product and the swing `A`. The growth and the iteration it counts from, where one form holds.
    pub fn push(&mut self, iteration: usize, product: f64, swing: f64) -> Option<(f64, usize)> {
        self.seen += 1;
        if self.seen <= 2 {
            return None;
        }
        if !swing.is_finite() || !product.is_finite() {
            self.streak = 0;
            return None;
        }
        if self.recent.len() > STEEP.0 {
            self.recent.pop_front();
        }
        self.recent.push_back(swing);
        let lowest = *self
            .lowest
            .insert(self.lowest.filter(|l| l.0 <= swing).unwrap_or((swing, iteration)));
        if product > PRODUCT {
            self.streak = 0;
            return None;
        }
        if self.streak == 0 || swing < self.streak_lowest.0 {
            self.streak_lowest = (swing, iteration);
        }
        self.streak += 1;
        let (low, since) = self.streak_lowest;
        if self.streak >= SLOW.0 && swing >= SLOW.1 * low {
            return Some((swing / low, since));
        }
        let rising = self.streak > STEEP.0 && swing >= RISING * self.recent[0];
        (rising && swing >= STEEP.1 * lowest.0).then(|| (swing / lowest.0, lowest.1))
    }
}

/// The pressure mode as it was noticed.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    /// The iteration.
    pub iteration: usize,
    /// The iteration of the smallest swing, from which `growth` counts.
    pub since: usize,
    /// Swing now over the smallest one.
    pub growth: f64,
    /// Cell with the largest swing.
    pub cell: usize,
    /// Its centre.
    pub position: [f64; 3],
    /// The patch nearest to it.
    pub patch: Option<String>,
    /// The cause is a boundary that sets the pressure, not a steep face.
    pub open: bool,
}

impl Notice {
    /// The sentence for the user.
    pub fn message(&self) -> String {
        let growth = if self.growth < 1e4 {
            format!("{:.0}", self.growth)
        } else {
            format!("{:.1e}", self.growth)
        };
        let x = self.position;
        let patch = self
            .patch
            .as_ref()
            .map_or(String::new(), |p| format!(", nearest patch \"{p}\""));
        if self.open {
            return format!(
                "the pressure swings from one iteration to the next and grows: {growth} times since iteration {}, noticed at \
                 iteration {}, largest in cell {} at ({:.4e}, {:.4e}, {:.4e}){patch}; steady simplec can do this where a \
                 boundary sets the pressure, and then it is not the flow (ADR 1570): start again with {OPEN_KEY} = true",
                self.since, self.iteration, self.cell, x[0], x[1], x[2]
            );
        }
        format!(
            "the pressure swings with a period of two iterations and grows: {growth} times since iteration {}, noticed at iteration \
             {}, largest in cell {} at ({:.4e}, {:.4e}, {:.4e}){patch}; this is the mode of the gradient correction on steep \
             faces, not the flow (ADR 0084): set {key} = \"face_flux\", which cures it and has the same converged solution",
            self.since,
            self.iteration,
            self.cell,
            x[0],
            x[1],
            x[2],
            key = crate::steep_faces::KEY
        )
    }

    /// The `warning` event.
    pub fn to_json(&self) -> Value {
        let fix = if self.open {
            json!({"path": OPEN_KEY, "value": true})
        } else {
            json!({"path": crate::steep_faces::KEY, "value": "face_flux"})
        };
        json!({
            "kind": "pressure_mode", "iteration": self.iteration, "since": self.since, "growth": self.growth, "cell": self.cell,
            "position": self.position, "patch": self.patch, "message": self.message(),
            "fix": fix,
        })
    }
}

/// The patch of the boundary face whose centre lies nearest to `x`; faces of empty patches do not count, nor, without `seams`,
/// periodic ones.
fn nearest_patch(geom: &FvGeometry, x: [f64; 3], seams: bool) -> Option<String> {
    let fc = geom.mesh.face_centres();
    let d = |f: usize| vec3::norm(vec3::sub(fc[f], x));
    let f = (geom.n_internal..geom.mesh.n_faces())
        .filter(|&f| !geom.empty[f] && (seams || !geom.coupled_face[f - geom.n_internal]))
        .min_by(|&a, &b| d(a).total_cmp(&d(b)))?;
    geom.mesh.patch_of_face(f).map(|p| p.name.clone())
}

/// The watch of a steady run.
#[derive(Debug, Clone, Default)]
pub struct ModeWatch {
    judge: Judge,
    /// Pressure after the last iteration.
    last: Vec<f64>,
    /// Its change in the last iteration.
    change: Vec<f64>,
    /// A form was met: the watch is over.
    over: bool,
    /// A boundary sets the pressure of this `simplec` run and `OPEN_KEY` is off (ADR 1580).
    pub open: bool,
    /// The run uses `face_flux`: steep faces are not the cause.
    pub face_flux: bool,
    /// Largest swing of the start, and its iteration.
    start: (f64, usize),
    found: Option<Notice>,
}

impl ModeWatch {
    /// The mode, if it was noticed.
    pub fn found(&self) -> Option<&Notice> {
        self.found.as_ref()
    }

    /// Call after every iteration with the pressure of the cells; `true` when the mode is noticed at this one.
    pub fn observe(&mut self, iteration: usize, p: &[f64], geom: &FvGeometry) -> bool {
        if self.over {
            return false;
        }
        if self.last.len() != p.len() {
            (self.last, self.change) = (p.to_vec(), vec![0.0; p.len()]);
            self.judge.push(iteration, 0.0, 0.0);
            return false;
        }
        // sums of d d, d0 d0 and d d0, and the cell with the largest swing
        let (mut dd, mut ee, mut de, mut top) = (0.0, 0.0, 0.0, (-1.0, 0));
        let (mut sum, mut squares) = (0.0, 0.0);
        for (c, ((p, last), change)) in p.iter().zip(&mut self.last).zip(&mut self.change).enumerate() {
            let (d, e) = (p - *last, *change);
            (*last, *change) = (*p, d);
            dd += d * d;
            ee += e * e;
            de += d * e;
            sum += *p;
            squares += *p * *p;
            let swing = (d - e).abs();
            if swing > top.0 {
                top = (swing, c);
            }
        }
        let swing = (0.25 * (dd + ee - 2.0 * de).max(0.0) / p.len() as f64).sqrt();
        let product = de / (dd * ee).sqrt().max(1e-300);
        let n = p.len() as f64;
        let spread = (squares / n - (sum / n).powi(2)).max(0.0).sqrt();
        let old = self.judge.push(iteration, product, swing);
        let Some((growth, since)) = old.or_else(|| self.opens(iteration, swing, spread)) else {
            return false;
        };
        let steep = !self.face_flux && rcfd_mesh::quality::check_mesh(&geom.mesh).max_non_orthogonality >= GATE;
        if steep && old.is_none() {
            // here only the old form speaks
            self.open = false;
            return false;
        }
        self.over = true;
        (self.last, self.change) = (Vec::new(), Vec::new());
        if !steep && !self.open {
            return false;
        }
        let position = geom.mesh.cell_centres()[top.1];
        self.found = Some(Notice {
            iteration,
            since,
            growth,
            cell: top.1,
            position,
            patch: nearest_patch(geom, position, steep),
            open: !steep,
        });
        true
    }

    /// The open form, after the judge has taken the iteration: the growth and the iteration it counts from.
    fn opens(&mut self, iteration: usize, swing: f64, spread: f64) -> Option<(f64, usize)> {
        if !self.open || self.judge.seen <= 2 {
            return None;
        }
        if self.judge.seen <= OPEN.0 {
            if swing > self.start.0 {
                self.start = (swing, iteration);
            }
            return None;
        }
        let rising = self.judge.recent.len() > STEEP.0 && swing >= RISING * self.judge.recent[0];
        (rising && swing.is_finite() && swing >= OPEN.1 * self.start.0 && swing >= OPEN.2 * spread)
            .then(|| (swing / self.start.0.max(1e-300), self.start.1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Judges the swings `a`, every iteration swinging unless `broken`.
    fn judged(a: impl IntoIterator<Item = f64>, broken: &[usize]) -> Option<usize> {
        let mut j = Judge::default();
        for (i, a) in a.into_iter().enumerate() {
            let product = if broken.contains(&(i + 1)) { 0.5 } else { -1.0 };
            if j.push(i + 1, product, a).is_some() {
                return Some(i + 1);
            }
        }
        None
    }

    #[test]
    fn t6_only_a_growing_swing_is_noticed() {
        assert_eq!(judged((0..600).map(|n| 0.98f64.powi(n)), &[]), None, "falling");
        assert_eq!(judged(vec![1.0; 1000], &[]), None, "standing");
        let jump = |n: i32| if n < 200 { 1e-8 } else { 0.97f64.powi(n - 200) };
        assert_eq!(judged((0..600).map(jump), &[200]), None, "a dying swing after a jump");
        // slow: 3 % an iteration from the third on; 99 iterations of a streak are not enough
        let slow = |n: i32| 1.03f64.powi(n);
        assert_eq!(judged((0..400).map(slow), &[]), Some(102));
        assert_eq!(judged((0..101).map(slow), &[]), None);
        // 2 % reach ten times the smallest swing after 117 iterations
        assert_eq!(judged((0..400).map(|n| 1.02f64.powi(n)), &[]), Some(120));
        // steep: 30 % an iteration, 10000 times after 36; a break before does not matter
        let steep = |n: i32| 1.3f64.powi(n);
        assert_eq!(judged((0..400).map(steep), &[]), Some(39));
        assert_eq!(judged((0..400).map(steep), &[20]), Some(39));
        // not while the streak is young
        assert_eq!(judged((0..400).map(steep), &[36]), Some(47));
    }
}
