//! F-1799 (ADR 1855): the nodes of a fatigue check at which the mean stress reaches the strength of its rule. The life there is
//! 0 and the safety factor below 1; the run goes on and says where.

use super::bodies::body_name;
use super::shell_sections::warn;
use super::*;
use rcfd_fem::constraint::parts;
use rcfd_fem::fatigue::PointFatigue;

const ENTRY: &str = "beyond_strength";

/// Adds the entry and its warning to the report of `[fatigue]`; nothing without such a node.
pub(super) fn add_to_report(
    r: &mut Map<String, Value>,
    setup: &SolidSetup,
    analysis: &Part2Analysis,
    outcome: &Part2Outcome,
) {
    let (model, names) = (&setup.model, &setup.material_names);
    let (found, states, spec) = match (analysis, outcome) {
        (
            Part2Analysis::Fatigue { spec, .. },
            Part2Outcome::Fatigue {
                field,
                places,
                deciding,
                ..
            },
        ) => {
            let own = |_: usize| spec.mean.limit();
            (worst(&field.points, own, (places, deciding)), None, spec)
        }
        (
            Part2Analysis::FatigueStates { spec, .. },
            Part2Outcome::FatigueStates {
                states,
                result,
                places,
                deciding,
                ..
            },
        ) => {
            let heats = damage::heats(states.iter().map(|s| (&s.loads[..], s.field.as_ref())));
            let hot = analysis.hot(model, places, heats).ok().flatten();
            // the smallest strength on the way between the two states
            let own = |n: usize| match &hot {
                Some(h) => {
                    let lines = h.lines(spec, deciding.life[n], result.pairs[n]).ok()?;
                    lines.iter().filter_map(|l| l.spec.mean.limit()).reduce(f64::min)
                }
                None => spec.mean.limit(),
            };
            let found = worst(&result.field.points, own, (places, deciding));
            let pair = |n: usize| result.pairs[n].map(|k| states[k].name.clone());
            let of = found.as_ref().map(|f| pair(f.node));
            (found, of, spec)
        }
        _ => return,
    };
    let (Some(w), Part2Outcome::Fatigue { places, .. } | Part2Outcome::FatigueStates { places, .. }) = (found, outcome)
    else {
        return;
    };
    let mesh = model.mesh();
    let position = mesh.nodes()[w.node];
    let material = places.name(model, names, w.place);
    let part_of = parts(model);
    let body = part_of[w.node].and_then(|root| body_name(mesh, &part_of, root));
    let rule = match spec.mean.kind {
        MeanStress::Gerber { .. } => "Gerber",
        MeanStress::Soderberg { .. } => "Soderberg",
        _ => "Goodman",
    };
    let of_body = body.as_ref().map_or(String::new(), |b| format!(", body '{b}'"));
    let between = states
        .as_ref()
        .map_or(String::new(), |[a, b]| format!(", states '{a}' and '{b}'"));
    let factor = w
        .safety_factor
        .map_or("no safety factor without design_life".to_string(), |f| {
            format!("safety factor {f:.3} on the whole cycle at this node")
        });
    let many = if w.nodes == 1 { "node" } else { "nodes" };
    warn(
        r,
        format!(
            "fatigue: at {} {many} the mean stress reaches the strength ({rule}), so the life there is 0; most at node {} at \
             ({:.6}, {:.6}, {:.6}) m{of_body}, material '{material}'{between}: mean stress {:.4e} Pa, strength {:.4e} Pa, {factor}",
            w.nodes, w.node, position[0], position[1], position[2], w.mean, w.strength
        ),
    );
    let mut entry = json!({"nodes": w.nodes, "node": w.node, "position": position, "material": material, "mean": w.mean,
                           "strength": w.strength, "safety_factor": w.safety_factor});
    if let Some(b) = body {
        entry["body"] = json!(b);
    }
    if let Some(s) = states {
        entry["states"] = json!(s);
    }
    r.insert(ENTRY.into(), entry);
}

struct Worst {
    nodes: usize,
    node: usize,
    place: usize,
    mean: f64,
    strength: f64,
    safety_factor: Option<f64>,
}

/// The number of nodes beyond the strength and the one with the largest mean over `strength`.
fn worst(points: &[PointFatigue], strength: impl Fn(usize) -> Option<f64>, of: (&Places, &Deciding)) -> Option<Worst> {
    let beyond: Vec<usize> = (0..points.len()).filter(|&n| points[n].is_beyond_strength()).collect();
    let all = beyond.iter().filter_map(|&n| Some((n, strength(n)?)));
    let over = |x: &(usize, f64)| points[x.0].mean.abs() / x.1;
    let (node, strength) = all.reduce(|a, b| if over(&b) > over(&a) { b } else { a })?;
    let (places, deciding) = of;
    let place = deciding.life.get(node).copied().unwrap_or(node);
    debug_assert_eq!(places.node(place), node);
    Some(Worst {
        nodes: beyond.len(),
        node,
        place,
        mean: points[node].mean,
        strength,
        safety_factor: points[node].safety_factor,
    })
}
