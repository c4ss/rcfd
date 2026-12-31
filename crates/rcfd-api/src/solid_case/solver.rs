//! F-1674 (ADR 1756): the static solves of a built case take `cg` with linear equations too, and what their solver refuses is
//! said when the case is built, by the function that the solve asks first.

use super::*;
use rcfd_fem::mpc::uses_transformation;
use rcfd_fem::solve::check_solver;

/// Every static solve of the case that reads `[solver]`, with a model that it solves.
fn solves(setup: &mut SolidSetup) -> Vec<(&SolidModel, &mut StaticOptions)> {
    let whole = &setup.model;
    if let Some(a) = &mut setup.time_random {
        // the states have one set of constraints
        return match a {
            Part2Analysis::FatigueStates { states, solver, .. } => {
                states.first().map(|s| (&*s.model, solver)).into_iter().collect()
            }
            Part2Analysis::Coriolis { options, .. } if options.stress_stiffening => {
                vec![(whole, &mut options.static_options)]
            }
            _ => Vec::new(),
        };
    }
    match &mut setup.intermediate {
        Some(
            IntermediateAnalysis::Buckling { static_options, .. }
            | IntermediateAnalysis::PrestressedModal { static_options, .. },
        ) => return vec![(whole, static_options)],
        Some(IntermediateAnalysis::Rotating { options, .. }) => {
            let read = options.stress_stiffening;
            return read
                .then_some((whole, &mut options.static_options))
                .into_iter()
                .collect();
        }
        None => {}
    }
    match &mut setup.analysis {
        SolidAnalysis::Static(o) => vec![(whole, o)],
        SolidAnalysis::Modal(_) => Vec::new(),
    }
}

/// Lets `cg` take the linear equations of the case (D7), and gives what a static solve refuses for its solver (D8).
pub(super) fn settle(setup: &mut SolidSetup) -> Vec<Diagnostic> {
    // these have solvers of their own
    let factor = setup.bodies.as_ref().is_some_and(|b| !b.contacts.is_empty());
    let other = setup.nonlinear.is_some() || setup.nl_transient.is_some() || setup.dynamic.is_some();
    if factor || other || setup.advanced.is_some() || !setup.superelements.is_empty() || setup.reduction.is_some() {
        return Vec::new();
    }
    let text = setup.text.clone();
    let mut out = Vec::new();
    for (model, options) in solves(setup) {
        let cg = matches!(options.solver, StaticSolver::PreconditionedCg { .. });
        options.linear_equations = cg && uses_transformation(model);
        if let Err(e) = check_solver(model, options) {
            out.push(bodies::at_table(&text, "solver", e.to_string()));
        }
    }
    out
}
