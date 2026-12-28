//! A run in time whose pressure solves end at the absolute tolerance `solver.pressure_abs_tol` with too much of the step's mass
//! imbalance left says so (F-1646, ADR 1727). [`rcfd_fv::pressure::PressureEnd`] is the end of one solve.

use crate::held_back::TimeNotice;
use rcfd_fv::pressure::PressureEnd;
use rcfd_fv::FvGeometry;
use serde_json::{json, Value};

/// The run is reported when its steps left more than this share of the imbalance they had to remove (D2).
const SHARE: f64 = 0.02;

/// An imbalance below this part of the flow through the cells is not judged any finer than one of that size (D2).
const SHORT: f64 = 1e-2;

/// Slower than this, m/s, nothing moves: only round-off and what the solver leaves (D2).
const REST: f64 = 1e-9;

/// How the pressure solves of a run in time ended.
#[derive(Debug, Clone, Default)]
pub struct PressureFloor {
    steps: usize,
    solves: usize,
    /// Solves that ended at the absolute tolerance without meeting the relative one, and the sum of the parts of their first
    /// residual that were left.
    at_floor: usize,
    parts: f64,
    /// Sums over the steps: the flow, the imbalance to remove, at least [`SHORT`] of the flow, and what was left of it.
    flow: f64,
    had: f64,
    left: f64,
    tolerance: f64,
    first_step: Option<usize>,
}

impl PressureFloor {
    /// Add the `solves` of `step` with the absolute tolerance `tolerance`; `flow` is [`flow_norm`] after it. Whether the run is to be
    /// reported for the first time. A step without a flow is not judged.
    pub fn add(&mut self, step: usize, tolerance: f64, solves: &[PressureEnd], flow: Option<f64>) -> bool {
        let (Some(last), Some(flow)) = (solves.last(), flow) else {
            return false;
        };
        self.steps += 1;
        self.solves += solves.len();
        self.tolerance = tolerance;
        for s in solves.iter().filter(|s| s.at_floor) {
            self.at_floor += 1;
            self.parts += s.left / s.initial;
        }
        let had = solves.iter().map(|s| s.initial).fold(SHORT * flow, f64::max);
        self.flow += flow;
        self.had += had;
        self.left += if last.at_floor { last.left } else { 0.0 };
        let first = self.first_step.is_none() && self.left > SHARE * self.had;
        if first {
            self.first_step = Some(step);
        }
        first
    }

    /// The tolerance that would do: half of the least that is reported at this flow, down to a power of ten and at least one below the
    /// present one (D3).
    pub fn enough(&self) -> f64 {
        let least = SHARE * SHORT * self.flow / self.steps.max(1) as f64;
        let t = (0.5 * least).min(self.tolerance / 10.0);
        10f64.powf((t.max(1e-300).log10() + 1e-9).floor())
    }

    /// One sentence for the user; what counts is in the first 300 characters, as in `held_back.rs`.
    pub fn message(&self) -> String {
        format!(
            "The values in time can be off by percents: {} of {} pressure solves ended at solver.pressure_abs_tol = {:e} with {:.2} % of their first \
             residual left on average (found at step {}); set solver.pressure_abs_tol = {:e} (ADR 1727)",
            self.at_floor,
            self.solves,
            self.tolerance,
            100.0 * self.parts / self.at_floor.max(1) as f64,
            self.first_step.unwrap_or(0),
            self.enough()
        )
    }

    /// The notice, once the run is to be reported.
    pub fn notice(&self) -> Option<TimeNotice> {
        Some(TimeNotice {
            key: "pressure_floor",
            first_step: self.first_step?,
            message: self.message(),
            fields: self.to_json(),
        })
    }

    /// The fields of the `finish` event and of the status.
    pub fn to_json(&self) -> Value {
        json!({
            "solves": self.solves, "at_floor": self.at_floor, "residual_left": self.parts / self.at_floor.max(1) as f64,
            "share": self.left / self.had, "first_step": self.first_step, "tolerance": self.tolerance, "enough": self.enough(),
            "message": self.message(),
        })
    }
}

/// The flow through the cells in the norm of the pressure residual: the L2 norm of half the sum of `|phi|` over the faces of each.
/// `None` when nothing moves.
pub fn flow_norm(geom: &FvGeometry, phi: &[f64]) -> Option<f64> {
    let areas = geom.mesh.face_area_vectors();
    let moves = |f: usize| phi[f].abs() > REST * rcfd_core::vec3::norm(areas[f]);
    if !(0..phi.len()).any(|f| !geom.empty[f] && moves(f)) {
        return None;
    }
    let mut through = vec![0.0; geom.n_cells()];
    for (f, v) in phi.iter().enumerate().filter(|(f, _)| !geom.empty[*f]) {
        through[geom.mesh.owner()[f]] += 0.5 * v.abs();
        if f < geom.n_internal {
            through[geom.mesh.neighbour()[f]] += 0.5 * v.abs();
        }
    }
    Some(through.iter().map(|t| t * t).sum::<f64>().sqrt())
}
