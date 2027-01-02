//! Forces on the walls of a gas of variable density, and the reports that a run cannot work out (F-1836, ADR 1892).

use super::{get_f, get_s, ReportDef, ReportKind, Simulation};
use crate::vd::VdState;
use rcfd_core::vec3;
use rcfd_core::{Error, Result};
use rcfd_post::integrals as ig;
use serde_json::json;

impl Simulation {
    /// A `force` or `moment` report in the gas: the integral of constant density with the dynamic viscosity of each face, and with
    /// both values of `solver.wall_loads`, so that the shear is the one that the momentum equation has.
    pub(super) fn eval_gas_load(&self, v: &VdState, r: &ReportDef) -> Result<f64> {
        let kind = get_s(&self.case, &format!("reports.{}.type", r.name));
        if let Some((_, why)) = crate::report_kinds::no_gas_force(&kind, &r.component) {
            return Err(Error::Other(why.into()));
        }
        let turbulent = !matches!(
            r.component.as_str(),
            "total_molecular" | "viscous_molecular" | "pressure"
        );
        let s = &v.solver;
        let mu = s.boundary_viscosity(turbulent);
        let p = s.boundary_pressure(get_f(&self.case, "fluid.reference_pressure"));
        let (force, moment) = if s.corrects_slanted_walls() {
            ig::wall_force_and_moment_offset(&self.geom, &r.patch, &s.u, &p, 0.0, Some(&mu), 1.0, r.origin, true)?
        } else {
            ig::wall_force_and_moment_wall_velocity(&self.geom, &r.patch, &s.u, &p, 0.0, Some(&mu), 1.0, r.origin)?
        };
        let load = match (&r.kind, r.component.as_str()) {
            (ReportKind::Moment, _) => moment,
            (_, "pressure") => force.pressure,
            (_, "viscous" | "viscous_effective" | "viscous_molecular") => force.viscous,
            _ => force.total(),
        };
        Ok(vec3::dot(load, vec3::unit(r.direction)))
    }

    /// Keeps a warning for each report that has failed for the first time in step `index`; an expression only in the `last` step,
    /// since its inputs may have no value before.
    pub(super) fn tell_report_faults(&mut self, values: &[Result<f64>], index: usize, last: bool) {
        let mut told = Vec::new();
        for (r, v) in self.reports.iter().zip(values) {
            let Err(e) = v else { continue };
            let wait = r.kind == ReportKind::Expression && !last;
            if !wait && !self.told_faults.contains(&r.name) && !self.flow_cancels(r) {
                told.push((r.name.clone(), e.to_string()));
            }
        }
        for (name, why) in told {
            self.landing_warnings.push(json!({
                "message": format!("report '{name}' has no value and is missing in the results: {why}"),
                "kind": "report_without_value", "step": index, "report": name, "reason": why,
            }));
            self.told_faults.push(name);
        }
    }
}
