//! F-1674 (ADR 1756): the static solves of a built case take `cg` with linear equations too, and what their solver refuses is
//! said when the case is built, by the function that the solve asks first. F-1675 (ADR 1759): also where a material has tables
//! over a temperature that is not known before the run.

use super::*;
use rcfd_fem::mat_ortho::uses_point_materials;
use rcfd_fem::mpc::uses_transformation;
use rcfd_fem::thermal::temperature_field;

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

/// What is known of the temperatures before the run and that a table of a material does not hold (ADR 1759 D2).
fn outside_tables(setup: &SolidSetup) -> Vec<Diagnostic> {
    let Some(t) = &setup.temperature else {
        return Vec::new();
    };
    let field = temperature_field(&setup.model).ok().flatten();
    let same = field.and_then(|(f, _)| f.first().copied().filter(|a| f.iter().all(|b| b == a)));
    let mut out = Vec::new();
    for (set, m) in setup.model.materials() {
        let Material::Tabulated { temperatures, .. } = m else {
            continue;
        };
        if let Err(e) = rcfd_fem::mat_table::check_reference(m, t.reference) {
            out.push(diag(&setup.text, "temperature", e.to_string()));
        }
        let (Some(first), Some(last)) = (temperatures.first(), temperatures.last()) else {
            continue;
        };
        if let Some(k) = same.filter(|k| rcfd_fem::mat_table::within(*first, *last, *k).is_none()) {
            let m = format!(
                "every node has {k:.6} K, outside the table [{first:.6}, {last:.6}] K of the material on '{set}': nothing \
                 is extrapolated"
            );
            out.push(diag(&setup.text, "temperature", m));
        }
    }
    out
}

/// [`rcfd_fem::solve::check_solver`]. Where a table of a material needs a field and `model` has none yet, a copy at the
/// temperature `reference` stands in (ADR 1759 D1): the heat is solved when the run begins, and a state gets its field just
/// before its solve.
fn check(model: &SolidModel, options: &StaticOptions, reference: Option<f64>) -> rcfd_fem::Result<()> {
    let ask = rcfd_fem::solve::check_solver;
    match reference {
        Some(t) if uses_point_materials(model) && temperature_field(model)?.is_none() => {
            let mut copy = model.clone();
            copy.add_load(Load::temperature(vec![t; model.mesh().nodes().len()], t))?;
            ask(&copy, options)
        }
        _ => ask(model, options),
    }
}

/// Lets `cg` take the linear equations of the case (D7), and gives what a static solve refuses for its solver (D8).
pub(super) fn settle(setup: &mut SolidSetup) -> Vec<Diagnostic> {
    let refused = outside_tables(setup);
    if !refused.is_empty() {
        return refused;
    }
    // these have solvers of their own
    let factor = setup.bodies.as_ref().is_some_and(|b| !b.contacts.is_empty());
    let other = setup.nonlinear.is_some() || setup.nl_transient.is_some() || setup.dynamic.is_some();
    if factor || other || setup.advanced.is_some() || !setup.superelements.is_empty() || setup.reduction.is_some() {
        return Vec::new();
    }
    let text = setup.text.clone();
    let reference = setup.temperature.as_ref().map(|t| t.reference);
    let check_solver = |model: &SolidModel, options: &StaticOptions| check(model, options, reference);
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
