//! F-1797 (ADR 1853): what the guards of the carried quantities ([`crate::growth_guard`]) say, and the residual and range of each
//! for the log and the status.

use super::{Engine, Simulation, StepSummary};
use crate::growth_guard::extremes;
use rcfd_core::vec3;
use serde_json::{json, Value};

/// A second cause, seen on tetrahedra (ADR 1853 D10).
const FOUR_NEIGHBOURS: &str = ". On tetrahedra, solver.convection = \"linear_upwind\" with its gradient from four neighbours has \
                               let a carried scalar grow too: set solver.linear_upwind_gradient = \"point_neighbours\" first, with \
                               solver.velocity_correction = \"face_flux\" when the flow itself runs away (ADR 1670)";

impl Simulation {
    /// Call after an iteration or step: hands out the warning of a lowered relaxation, and ends the run where a quantity grows
    /// without limit. A step that ends with a message of its own keeps it.
    pub(super) fn watch_carried(&mut self, step: &mut StepSummary) {
        let mut said = self.scalars.as_mut().map_or(Vec::new(), |s| s.take_growth());
        let heat = self.energy.as_mut().and_then(|e| e.notice.take());
        said.extend(heat.map(|n| ("energy".to_string(), "temperature".to_string(), n)));
        if self.failure.is_some() || self.steady_diverged.is_some() {
            return;
        }
        let at = if self.is_steady() {
            format!("iteration {}", step.index)
        } else {
            format!("step {}, time {:.6e}", step.index, step.time)
        };
        for (section, what, n) in said {
            let mut why = n.message(
                &what,
                &section,
                &at,
                self.geom.mesh.cell_centres()[n.cell],
                self.steepest_face(n.cell),
            );
            if self.four_neighbours(&section) {
                why.push_str(FOUR_NEIGHBOURS);
            }
            if n.relax.is_some() {
                let mut w = n.to_json(&what, &why);
                w["iteration"] = json!(step.index);
                self.landing_warnings.push(w);
            } else {
                self.break_down(step, why, Some(what), Some(n.cell));
                if let Some(b) = &mut self.broken {
                    b.grown = Some(n.value);
                }
                return;
            }
        }
    }

    /// Whether the quantity of the table `section` is carried by a flow with the gradient that SV320 warns of.
    fn four_neighbours(&self, section: &str) -> bool {
        let still = (self.case.tree.get(&format!("{section}.equation"))).is_ok_and(|v| v == "diffusive");
        !still && crate::upwind_gradient_opt::rule(&self.case, &self.geom.mesh).is_some()
    }

    /// The largest angle between the line of two cells (at the boundary: cell and face) and the normal of a face of `cell`, in degrees.
    fn steepest_face(&self, cell: usize) -> f64 {
        let (g, own, nei) = (&self.geom, self.geom.mesh.owner(), self.geom.mesh.neighbour());
        let of_cell =
            |f: &usize| (own[*f] == cell || nei.get(*f) == Some(&cell)) && (*f < g.n_internal || !g.empty[*f]);
        let least = (0..own.len())
            .filter(of_cell)
            .map(|f| vec3::dot(g.delta[f], g.normal(f)) / vec3::norm(g.delta[f]))
            .fold(1.0, f64::min);
        least.acos().to_degrees()
    }

    /// Hands out the warnings of lowered relaxations, for a caller that does not take all warnings of a step.
    pub(crate) fn take_lowered_relaxations(&mut self) -> Vec<Value> {
        let all = std::mem::take(&mut self.landing_warnings);
        let (said, rest) = all.into_iter().partition(|w| w["kind"] == "relaxation_lowered");
        self.landing_warnings = rest;
        said
    }

    /// Name, residual and smallest and largest value of every carried scalar and species, and of the temperature (`T`) of a run with
    /// constant density.
    pub fn carried(&self) -> Vec<(&str, f64, [f64; 2])> {
        let heat = self
            .energy
            .as_ref()
            .filter(|_| !matches!(self.engine, Engine::VarDensity(_)));
        let heat = heat.map(|e| ("T", e.res_t, extremes(&e.solver.t.values)));
        heat.into_iter()
            .chain(self.scalars.iter().flat_map(|s| s.carried()))
            .collect()
    }

    /// Adds `res_<name>` and `range_<name>` of every carried quantity to `v`, which keeps the fields it has.
    pub(crate) fn add_carried(&self, v: &mut Value) {
        let Some(v) = v.as_object_mut() else { return };
        for (name, res, range) in self.carried() {
            v.entry(format!("res_{name}")).or_insert(json!(res));
            v.entry(format!("range_{name}")).or_insert(json!(range));
        }
    }
}
