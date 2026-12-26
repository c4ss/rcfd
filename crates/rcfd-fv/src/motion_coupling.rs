//! Implicit (sub-iterated) coupling of a solved rotation on the sliding mesh (F-1067, ADR 1274; ADR 0941 D5). Opt-in: the
//! explicit step of ADR 1232 ([`crate::motion_mesh::step_explicit`]) is unchanged.
//!
//! One time step iterates on the torque `F` of the fluid held over the motion's step:
//!
//! ```text
//! F^1      = torque of the flow at t_n                       (the explicit step)
//! iterate k: motion from t_n with F^k -> joined mesh, rotor walls at the new speed -> flow step from t_n -> torque Ft^k
//!            r^k = Ft^k - F^k;   converged when |r^k| <= tol max(|Ft^k|, torque_scale)
//!            F^{k+1} from r^k: a fixed factor, Aitken's (ADR 0250 D6) or least squares (ADR 0261)
//! ```
//!
//! The map `F^k -> Ft^k` has the slope `-I_1/I`, `I_1` the inertia of the fluid that one step moves (ADR 1274), so the
//! unrelaxed iteration diverges for a rotor lighter than `I_1`, and `I/(I + I_1)` ([`relaxation_from_added_inertia`])
//! converges in one update of the linear problem.

use crate::cosim::{AtCap, CouplingSettings, LeastSquaresUpdate, SliceRelaxer};
use crate::field::VectorField;
use crate::fsi::Relaxation;
use crate::geometry::FvGeometry;
use crate::motion_mesh::{FluidLoad, MeshTechnique, MotionSource, RigidMap, SlidingJoin};
use crate::pimple::{PimpleSolver, PimpleState, StepInfo};
use rcfd_core::vec3;
use std::sync::Arc;

/// The factor `I/(I + I_1)` for the inertia `I` of the rotation and the inertia `I_1` of the fluid that one step moves: the
/// added-mass relaxation of ADR 0250 D5 for a rotation whose walls take the speed of the end of the step (ADR 1274). For a
/// cylinder of radius `R` and length `L` and a layer thinner than the gap, `I_1 = 2 pi rho L R^3 sqrt(nu dt)`.
pub fn relaxation_from_added_inertia(inertia: f64, added_inertia: f64) -> f64 {
    inertia / (inertia + added_inertia)
}

/// Settings of the sub-iteration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RotationCoupling {
    /// Relaxation of the torque.
    pub relaxation: Relaxation,
    /// Converged when `|Ft - F| <= tolerance max(|Ft|, torque_scale)`.
    pub tolerance: f64,
    /// Floor of the torque in the convergence test, on the whole rotor [N m] (`>= 0`).
    pub torque_scale: f64,
    /// Cap of the flow steps per time step (`>= 1`). 1 is the explicit step: no test is made and none can fail.
    pub max_iterations: usize,
}

impl RotationCoupling {
    /// Check the settings; the message names the offending one.
    pub fn validate(&self) -> Result<(), String> {
        CouplingSettings {
            relaxation: self.relaxation,
            tolerance: self.tolerance,
            force_scale: self.torque_scale,
            max_iterations: self.max_iterations,
            at_cap: AtCap::Stop,
        }
        .validate()
        .map_err(|e| format!("rotation coupling: {}", e.replace("force scale", "torque scale")))
    }
}

/// Record of one step.
#[derive(Debug, Clone)]
pub struct RotationStep {
    /// Flow steps taken.
    pub iterations: usize,
    /// Whether the convergence test was met (false only for an explicit step, `max_iterations = 1`).
    pub converged: bool,
    /// The test quantity `|Ft - F| / max(|Ft|, torque_scale)` of every iteration.
    pub residuals: Vec<f64>,
    /// The factor applied after every iteration but the last (1 for a least-squares update with a column).
    pub factors: Vec<f64>,
    /// The torque on the whole rotor held over the step in the last iteration [N m].
    pub torque: f64,
    /// The torque on the whole rotor at the end of the step less the one held [N m].
    pub residual_torque: f64,
    /// Diagnostics of the last flow step.
    pub flow: StepInfo,
}

/// The solver at the start of a step.
pub(crate) struct Start {
    geom: Arc<FvGeometry>,
    u: VectorField,
    nu_face: Option<Vec<f64>>,
    state: PimpleState,
    history: Vec<StepInfo>,
    /// Lengths of the records that grow with every step.
    records: [usize; 8],
}

impl Start {
    pub(crate) fn of(s: &mut PimpleSolver) -> Result<Start, String> {
        s.closure.with(|c| c.save())?;
        Ok(Start {
            geom: s.geom.clone(),
            u: s.u.clone(),
            nu_face: s.nu_face.clone(),
            state: s.snapshot(),
            history: s.history.clone(),
            records: [
                s.lag_estimates.len(),
                s.lag_warnings.len(),
                s.pressure_fallbacks.len(),
                s.outer_record.len(),
                s.outer_velocity.len(),
                s.outer_probe.len(),
                s.outer_fields.len(),
                s.pressure_capture.as_ref().map_or(0, Vec::len),
            ],
        })
    }

    /// Put the solver back, its velocity's boundary conditions and the state of a turbulence closure included.
    pub(crate) fn restore(&self, s: &mut PimpleSolver) -> Result<(), String> {
        s.geom = self.geom.clone();
        s.u = self.u.clone();
        s.nu_face.clone_from(&self.nu_face);
        s.closure.with(|c| c.rewind())?;
        s.restore(&self.state).map_err(|e| e.to_string())?;
        s.history.clone_from(&self.history);
        let n = &self.records;
        s.lag_estimates.truncate(n[0]);
        s.lag_warnings.truncate(n[1]);
        s.pressure_fallbacks.truncate(n[2]);
        s.outer_record.truncate(n[3]);
        s.outer_velocity.truncate(n[4]);
        s.outer_probe.truncate(n[5]);
        s.outer_fields.truncate(n[6]);
        if let Some(c) = s.pressure_capture.as_mut() {
            c.truncate(n[7]);
        }
        Ok(())
    }
}

/// One step of size `dt` of the solved rotation `source` and the flow `s` on the sliding join `join`, sub-iterated on the
/// torque of the fluid about the motion's axis. With `max_iterations = 1` it is `step_explicit`, operation for operation.
///
/// Every trial is held to the limits of the source and the join: a trial speed outside a table connector's range with
/// `refuse`, or a trial angle more than one image away on a sector, stops the step even where the converged one would not. Start the
/// relaxation of a light rotor from [`relaxation_from_added_inertia`], which does not overshoot.
///
/// Fails, with the solver as it was and neither the source nor the join accepting a trial, when the test is not met within
/// the cap (the message names the step, its time, the torque residual and the tolerance) and for an error of the source,
/// the join or the flow step. Refuses before anything is touched invalid settings, a source that takes no fluid load and,
/// with more than one iteration, `corrector_control` and `outer_scale_window`, whose schedules span steps; a turbulence
/// closure that cannot keep its state; and a pose that is not a turn about an axis.
///
/// One failure does not put the solver back: when the flow of the iterate that would be accepted has diverged with finite
/// fields, as at the Courant limit, the step fails as `step_explicit` does and leaves the solver as the guard left it
/// (F-1336, ADR 1410). An earlier iterate that trips is iterated on.
pub fn step_implicit(
    source: &mut dyn MotionSource,
    join: &mut SlidingJoin,
    s: &mut PimpleSolver,
    dt: f64,
    coupling: &RotationCoupling,
) -> Result<RotationStep, String> {
    coupling.validate()?;
    if !source.needs_load() {
        return Err("rotation coupling: the motion is prescribed, it takes no fluid torque".into());
    }
    let iterated = coupling.max_iterations > 1;
    if iterated && s.settings.corrector_control.is_some() {
        return Err("rotation coupling: the adaptive corrector count (corrector_control) is not supported".into());
    }
    if iterated && s.settings.outer_scale_window.is_some() {
        return Err("rotation coupling: the windowed outer scale (outer_scale_window) is not supported".into());
    }
    s.undiverged()?;
    s.trial_divergence = None;
    let start = Start::of(s).map_err(|e| format!("rotation coupling: {e}"))?;
    match iterate(source, join, s, dt, coupling, &start) {
        Ok(step) => {
            s.undiverged()?;
            source.accept();
            join.accept();
            Ok(step)
        }
        Err(e) => {
            start.restore(s)?;
            Err(format!(
                "rotation coupling: step {} (t = {} to {} s): {e}",
                start.state.step_no + 1,
                start.state.time,
                start.state.time + dt
            ))
        }
    }
}

fn iterate(
    source: &mut dyn MotionSource,
    join: &mut SlidingJoin,
    s: &mut PimpleSolver,
    dt: f64,
    coupling: &RotationCoupling,
    start: &Start,
) -> Result<RotationStep, String> {
    let (about, sectors, cap) = (source.moment_point(), source.sectors(), coupling.max_iterations);
    let mut load = join.load(s, about)?;
    let mut relaxer = SliceRelaxer::new(coupling.relaxation);
    let mut least = LeastSquaresUpdate::default();
    let (mut residuals, mut factors) = (Vec::new(), Vec::new());
    for k in 1.. {
        if k > 1 {
            start.restore(s)?;
        }
        let at = |e: String| format!("iteration {k}: {e}");
        let pose = source.trial(s.time, dt, load).map_err(at)?;
        let RigidMap::AxisAngle { axis, .. } = pose.map else {
            return Err("the motion is not a rotation about an axis".into());
        };
        let flow = join.step_data(s, &pose, dt).and_then(|d| d.run(s, dt)).map_err(at)?;
        let end = join.load(s, about).map_err(at)?;
        // the torques on the walls the join carries: one of `sectors` equal sectors of the rotor
        let (held, new) = (vec3::dot(axis, load.moment), vec3::dot(axis, end.moment));
        let r = new - held;
        if cap > 1 && !(r.is_finite() && s.u.values.iter().flatten().all(|x| x.is_finite())) {
            s.trial_divergence = s.diverged.clone();
            return Err(at("the flow step gave a velocity or a torque that is not finite".into()));
        }
        let e = if r == 0.0 {
            0.0
        } else {
            (sectors * r).abs() / (sectors * new).abs().max(coupling.torque_scale)
        };
        residuals.push(e);
        let converged = cap > 1 && e <= coupling.tolerance;
        if converged || cap == 1 {
            return Ok(RotationStep {
                iterations: k,
                converged,
                residuals,
                factors,
                torque: sectors * held,
                residual_torque: sectors * r,
                flow,
            });
        }
        if k == cap {
            return Err(format!(
                "the torque did not converge in {k} iterations (torque residual {:e} N m, test quantity {e:e}, tolerance {:e})",
                sectors * r,
                coupling.tolerance
            ));
        }
        let next = if let Relaxation::LeastSquares { initial, filter } = coupling.relaxation {
            let (next, columns) = least.update(&[held], &[new], &[r], initial, filter);
            factors.push(if columns == 0 { initial } else { 1.0 });
            next[0]
        } else {
            let w = relaxer.factor(&[r]);
            factors.push(w);
            held + w * r
        };
        load = FluidLoad {
            force: end.force,
            moment: vec3::scale(axis, next),
        };
    }
    unreachable!("the loop ends at the cap")
}
