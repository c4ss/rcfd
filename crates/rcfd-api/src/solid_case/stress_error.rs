//! F-1657 (ADR 1739): the table `[stress_error]` of the solid case file: how far the stress of the result can be trusted. The
//! run gives the likely error at every node ([`rcfd_fem::stress_error`]) and judges the place of the largest stress and, with
//! `[fatigue]`, that of the smallest safety factor.
//!
//! The table is taken out of the parsed file and checked by a schema of its own ([`stress_error_schema`]). Without it nothing
//! is computed.

use super::*;
use rcfd_fem::estimate::PatchOptions;
use rcfd_fem::fatigue::{harmonic_von_mises_amplitude, safety_factor, sum_of_normal_stresses};
use rcfd_fem::recover::tensor_norm;
use rcfd_fem::stress_error::{stress_error, Finding, Place, StressError};

const TABLE: &str = "stress_error";
const NOTE: &str =
    "an estimate from the difference between the recovered and the own stress of the cells, not a bound; the \
                    edge of a held or loaded face, the edge of a contact and a single force are not named";

/// `[stress_error]` of a built case.
#[derive(Debug, Clone, PartialEq)]
pub struct StressErrorSetup {
    /// Above this share of the stress the cells at a place are too coarse.
    pub limit: f64,
    found: Option<Found>,
}

/// What the run found.
#[derive(Debug, Clone, PartialEq)]
struct Found {
    /// The likely error at every node, Pa; `NaN` where none can be given.
    error: Vec<f64>,
    /// That over the stress.
    relative: Vec<f64>,
    entry: Value,
    warnings: Vec<String>,
}

/// The schema of `[stress_error]`, as the table `stress_error` of an object.
pub fn stress_error_schema() -> Schema {
    let limit = Schema::float(0.1)
        .doc("Above this likely error, as a share of the stress, the cells at a place are too coarse");
    let table = Schema::object()
        .doc("The likely error of the stress, and whether the largest stress can be trusted (ADR 1739)")
        .field("limit", limit);
    Schema::object().field(TABLE, table)
}

/// The file without the table, and the table alone; both `None` for a case without it.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let Some(v) = raw.get(TABLE) else {
        return (None, None);
    };
    let mut main = raw.clone();
    if let Some(m) = main.as_object_mut() {
        m.remove(TABLE);
    }
    (Some(main), Some(json!({ TABLE: v })))
}

impl SolidCase {
    /// The refusals of the table.
    pub(super) fn stress_error_errors(&self) -> Vec<Diagnostic> {
        let Some(v) = &self.stress_error else {
            return Vec::new();
        };
        let t = &self.text;
        let mut out = Vec::new();
        let d = self.data();
        let kind = str_at(&d["analysis"], "type");
        if self.given("analysis.type") && kind != "static" {
            let m = format!("does not apply to [analysis] type = \"{kind}\"");
            out.push(diag(t, TABLE, m));
        }
        let others = ALL_ANALYSES.iter().chain(&temperature::REFUSED_TABLES);
        for k in others.filter(|k| **k != "fatigue" && self.given(k)) {
            out.push(diag(t, TABLE, format!("does not apply with [{k}]")));
        }
        let limit = f64_at(v, "limit");
        if !(limit > 0.0 && limit.is_finite()) {
            out.push(diag(t, "stress_error.limit", format!("{limit} must be above 0")));
        }
        out
    }

    /// The table of the built case.
    pub(super) fn stress_error_setup(&self) -> Option<StressErrorSetup> {
        self.stress_error.as_ref().map(|v| StressErrorSetup {
            limit: f64_at(v, "limit"),
            found: None,
        })
    }
}

/// A finding in words.
fn say(finding: &Finding, place: &Place, limit: f64) -> String {
    let n = place.node;
    match finding {
        Finding::InnerEdge { turn, .. } => format!(
            "node {n}: the surface turns inwards by {turn:.0} degrees here without a radius, so the stress grows with every \
             finer mesh and its value means nothing; put the real radius into the mesh"
        ),
        Finding::MaterialEdge => format!(
            "node {n}: two materials meet at the surface here, where the stress grows with every finer mesh, so its value \
             means nothing"
        ),
        _ => format!(
            "node {n}: the mesh is too coarse here: the likely error is {} of the stress (limit {:.0} %), and the stress \
             falls by {:.0} % within one cell",
            place.relative.map_or("not known".to_string(), |r| format!("{:.1} %", 100.0 * r)),
            100.0 * limit,
            100.0 * place.change_within_cell
        ),
    }
}

/// The findings of a place for the report; each also goes to the warnings, once.
fn findings(place: &Place, limit: f64, warnings: &mut Vec<String>) -> Value {
    let one = |f: &Finding| {
        let text = say(f, place, limit);
        let warning = format!("{TABLE}: {text}");
        if !warnings.contains(&warning) {
            warnings.push(warning);
        }
        let mut v = json!({"text": text});
        v["finding"] = json!(match f {
            Finding::InnerEdge { turn, position } => {
                v["turn"] = json!(turn);
                v["edge"] = json!(position);
                "inner_edge"
            }
            Finding::MaterialEdge => "material_edge",
            _ => "coarse",
        });
        v
    };
    place.findings.iter().map(one).collect()
}

/// The entry of a place.
fn entry(model: &SolidModel, place: &Place, limit: f64, warnings: &mut Vec<String>) -> Value {
    json!({"node": place.node, "position": model.mesh().nodes()[place.node], "von_mises": place.von_mises,
           "likely_error": place.likely_error, "relative": place.relative,
           "change_within_cell": place.change_within_cell, "findings": findings(place, limit, warnings)})
}

/// The likely error of a displacement and the place of its largest stress.
fn judge(model: &SolidModel, u: &[f64], keep: Option<usize>) -> Result<StressError, FemError> {
    stress_error(model, u, keep, &PatchOptions::new())
}

fn arrays_of(e: &StressError) -> (Vec<f64>, Vec<f64>) {
    let nodes = 0..e.nodal().len();
    let nan = |v: Option<f64>| v.unwrap_or(f64::NAN);
    (
        nodes.clone().map(|n| nan(e.nodal()[n])).collect(),
        nodes.map(|n| nan(e.relative(n))).collect(),
    )
}

/// Judges a static result, if the case asks for it.
pub(super) fn of_static(setup: &mut SolidSetup, outcome: &SolidOutcome) -> Result<(), Vec<Diagnostic>> {
    let (Some(own), SolidOutcome::Static { result, .. }) = (&setup.stress_error, outcome) else {
        return Ok(());
    };
    let limit = own.limit;
    let failed = |e: FemError| vec![diag(&setup.text, TABLE, e.to_string())];
    let model = &setup.model;
    let e = judge(model, result.displacement_values(), None).map_err(failed)?;
    let mut warnings = Vec::new();
    let mut v = json!({"limit": limit, "relative_error_of_model": e.relative_error_of_model(),
                       "not_judged": e.not_judged(), "note": NOTE});
    if let Some(n) = e.largest_stress() {
        let place = e.place(model, n, limit).map_err(failed)?;
        v["largest_stress"] = entry(model, &place, limit, &mut warnings);
    }
    let (error, relative) = arrays_of(&e);
    let found = Found {
        error,
        relative,
        entry: v,
        warnings,
    };
    if let Some(own) = &mut setup.stress_error {
        own.found = Some(found);
    }
    Ok(())
}

/// The largest error of the amplitude and of the mean over the nodes of the elements of a place (ADR 1739 D6): `re` and `im`
/// the error of the two parts of the alternating stress, `mean` that of the mean, element by element.
fn adverse(kind: Equivalent, re: &[Vec<[f64; 6]>], im: &[Vec<[f64; 6]>], mean: &[Vec<[f64; 6]>]) -> [f64; 2] {
    let mut out = [0.0f64; 2];
    for ((r, i), m) in re.iter().flatten().zip(im.iter().flatten()).zip(mean.iter().flatten()) {
        let (a, s) = match kind {
            Equivalent::MaxPrincipal => (tensor_norm(r).hypot(tensor_norm(i)), tensor_norm(m)),
            Equivalent::Sines => (harmonic_von_mises_amplitude(r, i), sum_of_normal_stresses(m).abs()),
            _ => (harmonic_von_mises_amplitude(r, i), von_mises(m)),
        };
        out = [out[0].max(a), out[1].max(s)];
    }
    out
}

/// `a * x + b * y` of two sets of tensors.
fn mix(x: &[Vec<[f64; 6]>], a: f64, y: &[Vec<[f64; 6]>], b: f64) -> Vec<Vec<[f64; 6]>> {
    let one = |(p, q): (&Vec<[f64; 6]>, &Vec<[f64; 6]>)| {
        let tensor = |(s, t): (&[f64; 6], &[f64; 6])| std::array::from_fn(|k| a * s[k] + b * t[k]);
        p.iter().zip(q).map(tensor).collect()
    };
    x.iter().zip(y).map(one).collect()
}

/// Judges the states of a fatigue result, or its mean and alternating parts, and the place of the smallest safety factor.
pub(super) fn of_fatigue(
    setup: &SolidSetup,
    analysis: &Part2Analysis,
    outcome: &Part2Outcome,
) -> Result<Option<StressErrorSetup>, FemError> {
    let Some(own) = &setup.stress_error else {
        return Ok(None);
    };
    let limit = own.limit;
    // the strengths of the states at the places where they were judged (ADR 1747), each with its temperature (ADR 1740)
    let hot = match outcome {
        Part2Outcome::FatigueStates { states, places, .. } => {
            let heats = damage::heats(states.iter().map(|s| (&s.loads[..], s.field.as_ref())));
            analysis.hot(&setup.model, places, heats)?
        }
        _ => None,
    };
    // each stress field on its own: its name, its model with its loads, its displacement
    let mut parts: Vec<(String, SolidModel, &[f64])> = Vec::new();
    // the node of the smallest safety factor, its place there and the fields that make it
    let mut deciding = 0;
    let (least, spec) = match (analysis, outcome) {
        (
            Part2Analysis::FatigueStates { spec, .. },
            Part2Outcome::FatigueStates {
                states: solved,
                result,
                deciding: at,
                ..
            },
        ) => {
            for (k, s) in solved.iter().enumerate() {
                // the solved mesh, whose sections of preloads are cut (ADR 1737); of the loads only heat counts here
                let mut model = setup.model.without_loads();
                if let Some(h) = &hot {
                    model.add_load(h.load(k))?;
                }
                parts.push((s.name.clone(), model, &s.displacement));
            }
            let node = result.smallest_safety_factor();
            deciding = node.map_or(0, |p| at.safety.get(p).copied().unwrap_or(p));
            (node.map(|p| (p, result.field.points[p].safety_factor)), spec)
        }
        (
            Part2Analysis::Fatigue {
                mean: with_mean,
                alternating,
                spec,
                ..
            },
            Part2Outcome::Fatigue {
                mean, response, field, ..
            },
        ) => {
            parts.push(("mean".into(), (**with_mean).clone(), mean.displacement_values()));
            parts.push(("alternating".into(), (**alternating).clone(), &response.re));
            parts.push(("alternating_quadrature".into(), (**alternating).clone(), &response.im));
            let all = field.points.iter().enumerate();
            let least = all
                .filter_map(|(p, x)| x.safety_factor.map(|f| (p, f)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            (least.map(|(p, f)| (p, Some(f))), spec)
        }
        _ => return Ok(None),
    };
    let mut warnings = Vec::new();
    let (mut error, mut relative) = (Vec::new(), Vec::new());
    let (mut kept, mut places, mut entries) = (Vec::new(), Vec::new(), Vec::new());
    let (mut of_model, mut not_judged) = (0.0f64, 0);
    for (name, model, u) in &parts {
        let e = judge(model, u, least.map(|l| l.0))?;
        let mut v = json!({"name": name, "relative_error_of_model": e.relative_error_of_model()});
        // the part of a vibration without damping that is zero has no largest stress
        if let Some(n) = e.largest_stress().filter(|&n| e.von_mises()[n] > 0.0) {
            v["largest_stress"] = entry(model, &e.place(model, n, limit)?, limit, &mut warnings);
        }
        entries.push(v);
        of_model = of_model.max(e.relative_error_of_model());
        not_judged = not_judged.max(e.not_judged());
        let (a, r) = arrays_of(&e);
        if error.is_empty() {
            (error, relative) = (a, r);
        } else {
            for (all, one) in [(&mut error, a), (&mut relative, r)] {
                // `max` keeps the number where the other is none
                all.iter_mut().zip(one).for_each(|(x, y)| *x = x.max(y));
            }
        }
        if let Some((n, _)) = least {
            places.push(e.place(model, n, limit)?);
        }
        kept.push(e.kept().to_vec());
    }
    let mut v = json!({"limit": limit, "relative_error_of_model": of_model, "not_judged": not_judged, "note": NOTE,
                       "states": entries});
    if let Some((n, factor)) = least {
        let (mine, errors, point, lines) = match outcome {
            Part2Outcome::FatigueStates { states, result, .. } => {
                let [i, j] = result.safety_pairs[n];
                let lines: Vec<FatigueSpec> = match &hot {
                    Some(h) => h.lines(spec, deciding, [i, j])?.into_iter().map(|l| l.spec).collect(),
                    None => vec![spec.clone()],
                };
                let (x, y) = (&kept[i], &kept[j]);
                let errors = adverse(
                    spec.equivalent,
                    &mix(x, 0.5, y, -0.5),
                    &mix(x, 0.0, y, 0.0),
                    &mix(x, 0.5, y, 0.5),
                );
                let of =
                    |line: &FatigueSpec| line.evaluate_pair(&states[i].stress[deciding], &states[j].stress[deciding]);
                let point = of(&lines[0])?;
                (vec![i, j], errors, point, lines)
            }
            Part2Outcome::Fatigue { field, .. } => {
                let errors = adverse(spec.equivalent, &kept[1], &kept[2], &kept[0]);
                (vec![0, 1], errors, field.points[n], vec![spec.clone()])
            }
            _ => return Ok(None),
        };
        // the place is that of the field with the larger stress there
        let of = |k: &usize| places[*k].von_mises;
        let place = mine.iter().max_by(|a, b| of(a).total_cmp(&of(b))).map(|&k| &places[k]);
        // a mean that reaches the strength with its error has no safety factor
        let with_error = spec.design_life.and_then(|life| {
            let [a, m] = errors;
            let of = |s: &FatigueSpec| safety_factor(&s.curve, &s.mean, point.amplitude + a, point.mean + m, life);
            let all: Result<Vec<f64>, _> = lines.iter().map(of).collect();
            all.ok()?.into_iter().reduce(f64::min)
        });
        let judged = kept.iter().all(|k| !k.is_empty());
        v["smallest_safety_factor"] = json!({
            "node": n, "position": setup.model.mesh().nodes()[n], "safety_factor": factor,
            "likely_error_of_amplitude": judged.then_some(errors[0]), "likely_error_of_mean": judged.then_some(errors[1]),
            "safety_factor_with_error": with_error.filter(|_| judged),
            "findings": place.map(|p| findings(p, limit, &mut warnings)),
        });
    }
    Ok(Some(StressErrorSetup {
        limit,
        found: Some(Found {
            error,
            relative,
            entry: v,
            warnings,
        }),
    }))
}

impl StressErrorSetup {
    /// The point arrays of the `.vtu` with their names; none before the run.
    pub(super) fn arrays(&self) -> Vec<(&'static str, &Vec<f64>)> {
        self.found.as_ref().map_or(Vec::new(), |f| {
            vec![(TABLE, &f.error), ("stress_error_relative", &f.relative)]
        })
    }
}

/// The entry of the report and its warnings; nothing without the table.
pub(super) fn add_to_report(report: &mut Map<String, Value>, own: Option<&StressErrorSetup>) {
    let Some(f) = own.and_then(|o| o.found.as_ref()) else {
        return;
    };
    report.insert(TABLE.into(), f.entry.clone());
    for w in &f.warnings {
        shell_sections::warn(report, w.clone());
    }
}
