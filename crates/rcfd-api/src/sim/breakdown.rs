//! F-1650 (ADR 1731): the end of a run whose last step failed. A step breaks down when its solver ends the run with a reason of
//! its own without having converged, or when a field or a residual is no longer finite. Such a run has a failure and has diverged,
//! whatever its solver is, so that no caller takes it for a good one.

use super::{Engine, Simulation, StepSummary};
use serde_json::{json, Value};

/// What is known of the step that broke down.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Breakdown {
    /// The quantity that is not finite; `None` where the solver gives a text only.
    quantity: Option<String>,
    cell: Option<usize>,
    step: usize,
    /// The value of a carried quantity that grew without limit (F-1797).
    pub(super) grown: Option<f64>,
}

impl Simulation {
    /// Ends the run at `step` as broken down, with the message `why`.
    pub(super) fn break_down(
        &mut self,
        step: &mut StepSummary,
        why: String,
        quantity: Option<String>,
        cell: Option<usize>,
    ) {
        (step.done, step.converged) = (true, false);
        (self.done, self.converged, self.range_stop) = (true, false, true);
        self.stop_reason = Some(why.clone());
        self.failure = Some(why);
        self.broken = Some(Breakdown {
            quantity,
            cell,
            step: step.index,
            grown: None,
        });
    }

    /// Ends the run at `step` when a field or a residual is not finite (D2). Reads only.
    pub(super) fn watch_finite(&mut self, step: &mut StepSummary) {
        // the steady guard has its own message, and its caller may step on; the watch of the turbulence quantities goes first
        if self.failure.is_some() || self.steady_diverged.is_some() {
            return;
        }
        let Some((quantity, cell)) = self.not_finite() else {
            return;
        };
        let place = cell
            .and_then(|c| Some((c, self.geom.mesh.cell_centres().get(c)?)))
            .map(|(c, x)| format!(" in cell {c} at ({:.4e}, {:.4e}, {:.4e})", x[0], x[1], x[2]))
            .unwrap_or_default();
        let at = if self.is_steady() {
            format!("iteration {}", step.index)
        } else {
            format!("step {}, time {:.6e}", step.index, step.time)
        };
        let why = format!(
            "{quantity} is not finite{place} at {at}; look at its sources, expressions and boundary values, or \
             lower the relaxation factors or solver.dt"
        );
        self.break_down(step, why, Some(quantity), cell);
    }

    /// The first quantity that is not finite, and its cell. The turbulence quantities have a watch and a switch of their own
    /// (`turbulence.stop_on_runaway`).
    fn not_finite(&self) -> Option<(String, Option<usize>)> {
        let bad = |v: &[f64]| v.iter().position(|x| !x.is_finite());
        let named = |name: &str, cell: Option<usize>| cell.map(|c| (name.to_string(), Some(c)));
        let u = &self.velocity().values;
        let flow = named("velocity", u.iter().position(|v| v.iter().any(|x| !x.is_finite())))
            .or_else(|| named("pressure", bad(&self.pressure().values)))
            .or_else(|| match &self.engine {
                Engine::VarDensity(v) => {
                    named("temperature", bad(&v.solver.t.values)).or_else(|| named("density", bad(&v.solver.rho)))
                }
                Engine::Vof(v) => named("volume fraction", bad(&v.solver.transport.alpha.values)),
                _ => None,
            })
            .or_else(|| bad(self.flux()).map(|_| ("face flux".to_string(), None)));
        flow.or_else(|| {
            let e = self.energy.as_ref()?;
            named("temperature", bad(&e.solver.t.values))
                .or_else(|| (!e.res_t.is_finite()).then(|| ("residual of the temperature".to_string(), None)))
        })
        .or_else(|| {
            let sc = self.scalars.as_ref()?;
            sc.residuals().into_iter().find_map(|(name, res)| {
                let cell = sc.field(&name).and_then(|f| bad(&f));
                named(&format!("scalar {name}"), cell)
                    .or_else(|| (!res.is_finite()).then(|| (format!("residual of scalar {name}"), None)))
            })
        })
    }

    /// The record of a breakdown for the finish event (D4).
    pub(super) fn breakdown_json(&self) -> Option<Value> {
        let b = self.broken.as_ref()?;
        let (solver, at) = if self.is_steady() {
            ("steady", "iteration")
        } else {
            ("transient", "step")
        };
        let place = b.cell.and_then(|c| self.geom.mesh.cell_centres().get(c));
        if let Some(r) = self.values.now().filter(|_| self.values.ended) {
            // F-1652, ADR 1733 D3; a step that ended with a message of its own keeps its kind
            return Some(json!({
                "solver": solver, "kind": "value_range", "quantity": r.quantity, at: b.step, "cell": b.cell,
                "position": place, "value": r.value, "limit": r.limit, "last_good": b.step.saturating_sub(1),
            }));
        }
        if let Some(value) = b.grown {
            return Some(json!({
                "solver": solver, "kind": "field_growth", "quantity": b.quantity, at: b.step, "cell": b.cell,
                "position": place, "value": value, "limit": null, "last_good": null,
            }));
        }
        Some(json!({
            "solver": solver, "kind": "non_finite", "quantity": b.quantity, at: b.step, "cell": b.cell,
            "position": place, "value": null, "limit": null, "last_good": b.step.saturating_sub(1),
        }))
    }
}
