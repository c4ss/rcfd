//! A run in time whose pressure solves end at the absolute tolerance `solver.pressure_abs_tol` with too much of the step's mass
//! imbalance left says so (F-1646, ADR 1727), and so does a steady run that it keeps from converging (F-1647, ADR 1728). [`rcfd_fv::pressure::PressureEnd`] is the end of one solve.

use crate::flow_tol_opt::ENOUGH;
use crate::held_back::TimeNotice;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::pressure::PressureEnd;
use rcfd_fv::FvGeometry;
use serde_json::{json, Value};
use std::collections::VecDeque;

/// The run is reported when its steps left more than this share of the imbalance they had to remove (D2).
const SHARE: f64 = 0.02;

/// An imbalance below this part of the flow through the cells is not judged any finer than one of that size (D2).
const SHORT: f64 = 1e-2;

/// Slower than this, m/s, nothing moves: only round-off and what the solver leaves (D2).
pub(crate) const REST: f64 = 1e-9;

/// A steady run is said to be held up when the floor ended the pressure solves of its last [`WINDOW`] iterations with more than
/// [`HELD`] of their first residual left on average (F-1647, ADR 1728 D5).
const WINDOW: usize = 20;
const HELD: f64 = 0.1;

/// How the pressure solves of the last iterations of a steady run ended (F-1647, ADR 1728 D5).
#[derive(Debug, Clone, Default)]
pub struct SteadyFloor {
    /// Per iteration the part of the first residual that was left, 0 if the floor did not end the solve.
    parts: VecDeque<f64>,
    tolerance: f64,
}

impl SteadyFloor {
    /// Add the pressure solve of an iteration with the absolute tolerance `tolerance`.
    pub fn add(&mut self, tolerance: f64, end: &PressureEnd) {
        self.parts
            .push_back(if end.at_floor { end.left / end.initial } else { 0.0 });
        if self.parts.len() > WINDOW {
            self.parts.pop_front();
        }
        self.tolerance = tolerance;
    }

    /// The notice of a run that ended at iteration `last` without converging, if the floor held it up.
    pub fn notice(&self, last: usize) -> Option<TimeNotice> {
        let left = self.parts.iter().sum::<f64>() / WINDOW as f64;
        if self.parts.len() < WINDOW || left <= HELD {
            return None;
        }
        let at_floor = self.parts.iter().filter(|p| **p > 0.0).count();
        let message = format!(
            "The floor of the pressure solves keeps this run from converging: solver.pressure_abs_tol = {:e} ended {at_floor} of the last \
             {WINDOW} with {:.2} % of their first residual left on average; set {} = {ENOUGH:e} (ADR 1728)",
            self.tolerance,
            100.0 * left,
            crate::flow_tol_opt::KEY,
        );
        Some(TimeNotice {
            key: "steady_floor",
            first_step: last,
            fields: json!({
                "at_floor": at_floor, "window": WINDOW, "residual_left": left, "tolerance": self.tolerance,
                "set_key": crate::flow_tol_opt::KEY, "set_value": ENOUGH, "message": message,
            }),
            message,
        })
    }
}

/// How the pressure solves of a run in time ended.
#[derive(Debug, Clone, Default)]
pub struct PressureFloor {
    /// `solver.pressure_abs_tol` is the user's.
    own: bool,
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
    /// The momentum through the cells, summed over the steps, and the floor of the momentum solves.
    momentum: f64,
    momentum_tolerance: f64,
    tolerance: f64,
    first_step: Option<usize>,
}

impl PressureFloor {
    /// Of a run whose `solver.pressure_abs_tol` is the user's (`own`) or the built-in one.
    pub fn new(own: bool) -> Self {
        PressureFloor {
            own,
            ..Default::default()
        }
    }

    /// Add the `solves` of `step`, whose pressure and momentum solves have the absolute tolerances `tolerances`; `flow` is
    /// [`flow_norms`] after it. Whether the run is to be reported for the first time. A step without a flow is not judged.
    pub fn add(
        &mut self,
        step: usize,
        tolerances: (f64, f64),
        solves: &[PressureEnd],
        flow: Option<(f64, f64)>,
    ) -> bool {
        let (Some(last), Some((flow, momentum))) = (solves.last(), flow) else {
            return false;
        };
        self.steps += 1;
        self.solves += solves.len();
        (self.tolerance, self.momentum_tolerance) = tolerances;
        self.momentum += momentum;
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

    /// The key to set and its value (D3, amendment 1). In a small flow, whose momentum solves have too large a floor as well, and
    /// wherever the user set none it is that of ADR 1728.
    pub fn way_out(&self) -> (&'static str, f64) {
        let small = self.momentum_tolerance * self.steps as f64 > SHORT * self.momentum;
        if self.own && !small {
            ("solver.pressure_abs_tol", self.enough())
        } else {
            (crate::flow_tol_opt::KEY, ENOUGH)
        }
    }

    /// The pressure tolerance that would do: half of the least that is reported at this flow, down to a power of ten and at least one below the
    /// present one (D3).
    fn enough(&self) -> f64 {
        let least = SHARE * SHORT * self.flow / self.steps.max(1) as f64;
        let t = (0.5 * least).min(self.tolerance / 10.0);
        10f64.powf((t.max(1e-300).log10() + 1e-9).floor())
    }

    /// One sentence for the user; what counts is in the first 300 characters, as in `held_back.rs`.
    pub fn message(&self) -> String {
        let (key, value) = self.way_out();
        format!(
            "The values in time can be off by percents: {} of {} pressure solves ended at solver.pressure_abs_tol = {:e} with {:.2} % of their first \
             residual left on average (found at step {}); set {key} = {value:e} (ADR 1727)",
            self.at_floor,
            self.solves,
            self.tolerance,
            100.0 * self.parts / self.at_floor.max(1) as f64,
            self.first_step.unwrap_or(0)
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
        let (key, value) = self.way_out();
        json!({
            "solves": self.solves, "at_floor": self.at_floor, "residual_left": self.parts / self.at_floor.max(1) as f64,
            "share": self.left / self.had, "first_step": self.first_step, "tolerance": self.tolerance, "set_key": key,
            "set_value": value,
            "message": self.message(),
        })
    }
}

/// [`norms`] of the flow; `None` when nothing moves.
pub fn flow_norms(geom: &FvGeometry, phi: &[f64], u: &[Vec3]) -> Option<(f64, f64)> {
    let areas = geom.mesh.face_area_vectors();
    let moves = |f: usize| phi[f].abs() > REST * vec3::norm(areas[f]);
    let moving = (0..phi.len()).any(|f| !geom.empty[f] && moves(f));
    moving.then(|| norms(geom, |f| phi[f].abs(), u, 0.0))
}

/// The flow through the cells, half the sum of `flux` over the faces of each, and the momentum it carries at the speeds `u`, at
/// least `slowest`: L2 norms over the cells, like the residuals of the two equations.
pub(crate) fn norms(geom: &FvGeometry, flux: impl Fn(usize) -> f64, u: &[Vec3], slowest: f64) -> (f64, f64) {
    let mut through = vec![0.0; geom.n_cells()];
    for f in (0..geom.mesh.n_faces()).filter(|&f| !geom.empty[f]) {
        through[geom.mesh.owner()[f]] += 0.5 * flux(f);
        if f < geom.n_internal {
            through[geom.mesh.neighbour()[f]] += 0.5 * flux(f);
        }
    }
    let (mut mass, mut momentum) = (0.0, 0.0);
    for (q, v) in through.iter().zip(u) {
        mass += q * q;
        momentum += (q * vec3::norm(*v).max(slowest)).powi(2);
    }
    (mass.sqrt(), momentum.sqrt())
}
