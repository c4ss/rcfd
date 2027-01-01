//! F-1645 (ADR 1726): what the report of `[fatigue]` says of the mean stress with `equivalent = "sines"`, the sum of the
//! normal stresses: both measures at the weakest places, and how many nodes have a signed von Mises stress that is larger. A
//! report without that value stays as it is.

use super::*;
use rcfd_fem::fatigue::{evaluate_lines, signed_von_mises, sum_of_normal_stresses};

const MEASURE: &str = "sum of the normal stresses";
const SIGNED: &str = "signed von Mises";

/// The smallest safety factor of a node by both measures of the mean (F-1656, ADR 1737 D19).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lower {
    /// The factor.
    pub factor: f64,
    /// The pair of states it belongs to.
    pub pair: [usize; 2],
    /// Whether the signed von Mises mean gives it, not the sum of the normal stresses.
    pub signed: bool,
    /// The place that decides at the node.
    place: usize,
}

/// The safety at the nodes by the signed von Mises mean, and the lower one of both measures.
#[derive(Debug, Clone, PartialEq)]
pub struct BothMeasures {
    /// By the signed von Mises mean alone.
    pub von_mises: Vec<f64>,
    /// By the measure that gives less.
    pub lower: Vec<Lower>,
}

/// The safety factor of a pair by `judge`; a mean at or above the strength gives a factor below 1 (D21).
fn factor(
    judge: impl Fn(&[f64; 6], &[f64; 6]) -> Result<PointFatigue, FemError>,
    a: &[f64; 6],
    b: &[f64; 6],
) -> Result<Option<f64>, FemError> {
    let mut first = None;
    for k in 0..strength::HALVINGS {
        let part = 0.5_f64.powi(k);
        match judge(&a.map(|s| s * part), &b.map(|s| s * part)) {
            Ok(r) => return Ok(r.safety_factor.map(|f| f * part)),
            Err(e) => first = first.or(Some(e)),
        }
    }
    first.map_or(Ok(None), Err)
}

/// Both measures for a result by the sum of the normal stresses, whose points are still the places (D19); `None` for
/// another measure or without a design life.
pub(super) fn both(
    spec: &FatigueSpec,
    hot: Option<&strength::Hot>,
    states: &[SolvedState],
    sines: &StatesFatigue,
    places: &Places,
) -> Result<Option<BothMeasures>, FemError> {
    if spec.equivalent != Equivalent::Sines || spec.design_life.is_none() {
        return Ok(None);
    }
    let mut signed = spec.clone();
    signed.equivalent = Equivalent::VonMises;
    // `factor` takes the part of the stress that is not refused (D21)
    signed.beyond = false;
    let mut by_signed: Vec<Lower> = Vec::with_capacity(places.len());
    for place in 0..places.len() {
        let mut least: Option<Lower> = None;
        for i in 0..states.len() {
            for j in i + 1..states.len() {
                let pair = [i, j];
                let (a, b) = (&states[i].stress[place], &states[j].stress[place]);
                let found = match hot {
                    Some(h) => {
                        let lines = h.lines(&signed, place, pair)?;
                        factor(|a, b| evaluate_lines(&lines, a, b).map(|r| r.point), a, b)?
                    }
                    None => factor(|a, b| signed.evaluate_pair(a, b), a, b)?,
                };
                let Some(factor) = found else { return Ok(None) };
                if !least.is_some_and(|l| factor >= l.factor) {
                    least = Some(Lower {
                        factor,
                        pair,
                        signed: true,
                        place,
                    });
                }
            }
        }
        by_signed.extend(least);
    }
    let of_both = |s: &Lower| {
        let own = sines.field.points[s.place].safety_factor;
        match own {
            Some(factor) if factor <= s.factor => Lower {
                factor,
                pair: sines.safety_pairs[s.place],
                signed: false,
                place: s.place,
            },
            _ => *s,
        }
    };
    let lower: Vec<Lower> = by_signed.iter().map(of_both).collect();
    let at_nodes = |all: &[Lower]| -> Vec<Lower> {
        let least = places.decide(|a, b| all[b].factor < all[a].factor);
        least.into_iter().map(|p| all[p]).collect()
    };
    Ok(Some(BothMeasures {
        von_mises: at_nodes(&by_signed).iter().map(|l| l.factor).collect(),
        lower: at_nodes(&lower),
    }))
}

impl BothMeasures {
    /// The places that decide at the nodes.
    pub(super) fn places(&self) -> Vec<usize> {
        self.lower.iter().map(|l| l.place).collect()
    }

    /// The entry of the report (D20).
    pub(super) fn entry(
        &self,
        mesh: &SolidMesh,
        states: &[SolvedState],
        hot: Option<(&strength::Hot, &FatigueSpec)>,
    ) -> Option<Value> {
        let mut best: Option<usize> = None;
        for (n, l) in self.lower.iter().enumerate() {
            if !best.is_some_and(|b| l.factor >= self.lower[b].factor) {
                best = Some(n);
            }
        }
        let node = best?;
        let l = &self.lower[node];
        let names = l.pair.map(|k| states[k].name.as_str());
        let measure = if l.signed { SIGNED } else { MEASURE };
        let mut entry = json!({"node": node, "position": mesh.nodes()[node], "safety_factor": l.factor,
                               "states": names, "mean_measure": measure});
        if let Some((h, spec)) = hot {
            h.add_strengths(&mut entry, spec, states, (l.place, l.pair), true);
        }
        Some(entry)
    }
}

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
