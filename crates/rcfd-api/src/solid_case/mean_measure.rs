//! F-1645 (ADR 1726): what the report of `[fatigue]` says of the mean stress with `equivalent = "sines"`, the sum of the
//! normal stresses: both measures at the weakest places, and how many nodes have a signed von Mises stress that is larger. A
//! report without that value stays as it is.

use super::*;
use rcfd_fem::fatigue::{signed_von_mises, sum_of_normal_stresses};

const MEASURE: &str = "sum of the normal stresses";

/// Whether the signed von Mises stress is larger in size than the sum, beyond rounding: pull and push are mixed (D6).
fn signed_is_larger(mean: &[f64; 6]) -> bool {
    sum_of_normal_stresses(mean).abs() < signed_von_mises(mean).abs() * (1.0 - 1e-6)
}

/// Adds the entries of D5 to `report`.
pub(super) fn add_to_report(
    report: &mut Value,
    analysis: &Part2Analysis,
    outcome: &Part2Outcome,
) -> Result<(), FemError> {
    let (Part2Analysis::Fatigue { spec, .. } | Part2Analysis::FatigueStates { spec, .. }) = analysis else {
        return Ok(());
    };
    if spec.equivalent != Equivalent::Sines {
        return Ok(());
    }
    let (Part2Outcome::Fatigue { deciding, .. } | Part2Outcome::FatigueStates { deciding, .. }) = outcome else {
        return Ok(());
    };
    // the material that decides at a node (ADR 1747)
    let place = |p: usize, safety: bool| if safety { deciding.safety[p] } else { deciding.life[p] };
    // the mean tensor of a node; `safety`: that of the pair of the safety factor, not of the life
    let mean: Box<dyn Fn(usize, bool) -> [f64; 6]> = match (analysis, outcome) {
        (
            Part2Analysis::Fatigue { mean: model, .. },
            Part2Outcome::Fatigue {
                mean: result, places, ..
            },
        ) => {
            let field = IntegrationPointField::from_result(model, result)?;
            // the solve has refused a node without a stress
            let stress = places.stress(model, &field, field.stress()).unwrap_or_default();
            Box::new(move |p, safety| stress.get(place(p, safety)).copied().unwrap_or_default())
        }
        (_, Part2Outcome::FatigueStates { states, result, .. }) => Box::new(move |p, safety| {
            let pairs = if safety { &result.safety_pairs } else { &result.pairs };
            let [a, b] = pairs[p].map(|k| &states[k].stress[place(p, safety)]);
            std::array::from_fn(|k| 0.5 * (a[k] + b[k]))
        }),
        _ => return Ok(()),
    };
    let (Part2Outcome::Fatigue { field, .. }
    | Part2Outcome::FatigueStates {
        result: StatesFatigue { field, .. },
        ..
    }) = outcome
    else {
        return Ok(());
    };
    for (entry, safety) in [("largest_damage", false), ("smallest_safety_factor", true)] {
        if let Some(p) = report[entry]["node"].as_u64() {
            let m = mean(p as usize, safety);
            report[entry]["mean_sum_of_normal_stresses"] = json!(sum_of_normal_stresses(&m));
            report[entry]["mean_signed_von_mises"] = json!(signed_von_mises(&m));
        }
    }
    let larger = (0..field.points.len()).filter(|&p| signed_is_larger(&mean(p, false)));
    report["nodes_with_larger_signed_mean"] = json!(larger.count());
    report["mean_measure"] = json!(MEASURE);
    if let Some(text) = report["assumptions"].as_str() {
        report["assumptions"] =
            json!(text.replace("one signed mean", "the sum of the normal stresses of the mean tensor"));
    }
    Ok(())
}
