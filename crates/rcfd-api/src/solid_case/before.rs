//! F-1679 (ADR 1763): what the run of a case with bodies or a temperature refuses before its first solve is said when the
//! case is built, all of it at once, by the functions that the solves ask first.

use super::*;
use rcfd_fem::conduction::{Place, APART};
use rcfd_fem::constraint::{prescribed_equations, Prescribed};
use rcfd_fem::mpc::{transformation, uses_transformation};
use rcfd_fem::preload::CutModel;

/// The refusals of the materials, the heat and the equations of `setup`.
pub(super) fn refused(setup: &SolidSetup) -> Vec<Diagnostic> {
    if setup.layout.is_some() || (setup.bodies.is_none() && setup.temperature.is_none()) {
        return Vec::new();
    }
    let t = &setup.text;
    let mut out = Vec::new();
    let materials = setup.model.validate();
    if let Err(e) = &materials {
        out.push(bodies::at_table(t, "materials", e.to_string()));
    }
    if let Some(temperature) = &setup.temperature {
        for fault in temperature.faults(setup.model.mesh()) {
            let (key, message) = match fault.error {
                // the conductivities belong to the materials, which have said it
                FemError::InvalidValue {
                    key: "conductivity", ..
                } if materials.is_err() => continue,
                FemError::InvalidValue { key, reason } => (key, reason),
                other => ("", other.to_string()),
            };
            // what the run refused at `temperature` before stays there; the entry is named in the sentence
            let at = |table: String| diag(t, "temperature", format!("{table}: {message}"));
            out.push(match fault.at {
                Place::Contact(k) if key == APART => diag(t, &temperature.contact(k), message),
                Place::Contact(k) => at(temperature.contact(k)),
                Place::Boundary(k) => at(temperature.boundary(k)),
                Place::Whole => diag(t, "temperature", message),
            });
        }
    }
    if let Err(e) = equations(setup) {
        let (table, message) = match &setup.bodies {
            Some(b) => (b.table(), bodies::name_bodies(&setup.model, b.told(&e))),
            None => ("constraints", e.to_string()),
        };
        out.push(bodies::at_table(t, table, message));
    }
    out
}

/// The temperatures of the states against the tables of their strengths, where the field is known before the run.
pub(super) fn strengths(setup: &SolidSetup) -> Option<Diagnostic> {
    let heat = setup.temperature.as_ref().is_some_and(|t| t.heat.is_some());
    let analysis = setup.time_random.as_ref().filter(|_| !heat)?;
    let Part2Analysis::FatigueStates { states, .. } = analysis else {
        return None;
    };
    // what else is wrong with them the run says as before
    let places = places::Places::of(&setup.model).ok()?;
    let heats = damage::heats(states.iter().map(|s| (&s.loads[..], s.field.as_ref())));
    let hot = analysis.hot(&setup.model, &places, heats).ok()??;
    let (key, m) = hot.check(&setup.model, states).err()?;
    Some(diag(&setup.text, &key, m))
}

/// Makes the prescribed values and the linear equations of every model that the run solves: that of the case, or with
/// `[preloads]` those with the sections cut, while they are tightened and when they are locked.
fn equations(setup: &SolidSetup) -> rcfd_fem::Result<()> {
    let ask = |model: &SolidModel, held: &[Prescribed]| {
        prescribed_equations(model, held)?;
        if uses_transformation(model) {
            transformation(model, held)?;
        }
        Ok(())
    };
    let sections: Vec<_> = setup.bodies.iter().flat_map(|b| &b.preloads).collect();
    if sections.is_empty() {
        return ask(&setup.model, cut_out::prescribed(setup));
    }
    let sections: Vec<_> = sections.iter().map(|p| p.preload.section.clone()).collect();
    let cut = CutModel::new(&setup.model, &sections)?;
    ask(&cut.tightening(), &[])?;
    ask(&cut.locked(&vec![0.0; sections.len()]), &[])
}
