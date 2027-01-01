//! F-1628 (ADR 1709): `[fatigue.states]`, two or more load states that a part sees in turn, in the place of the mean and the
//! alternating loads. Every state is solved on its own; the mean and the amplitude come from the stress tensors of two
//! states and the worst pair counts at each node ([`StatesFatigue`]).

use super::strength::Hot;
use super::*;
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::fatigue::evaluate_lines;

const STATES: &str = "fatigue.states";
const ASSUMPTIONS: &str = "one pass through the states is one cycle of the worst pair at the point, smaller cycles of a pass \
                           are not added; the states are static; stress axes that turn between states are judged by the \
                           difference of the two tensors and one signed mean, without a search for a critical plane";

/// A state of `[fatigue.states]`: what is to be solved.
#[derive(Debug, Clone)]
pub struct FatigueState {
    /// The name.
    pub name: String,
    /// The names of its loads, in the order of the names.
    pub loads: Vec<String>,
    /// The model with these loads.
    pub model: Box<SolidModel>,
    /// A temperature field of its own in place of that of the case (F-1658, ADR 1740 D3).
    pub field: Option<Vec<f64>>,
    /// The displacements on the cut faces of a cut-out (F-1790, ADR 1846).
    pub prescribed: Vec<Prescribed>,
}

/// A solved state: what the fatigue result and the files need, whatever solve it comes from (D10).
#[derive(Debug, Clone)]
pub struct SolvedState {
    /// The name.
    pub name: String,
    /// The names of its loads.
    pub loads: Vec<String>,
    /// The displacement, one value per unknown.
    pub displacement: Vec<f64>,
    /// The forces of the constraints, one value per unknown.
    pub reactions: Option<Vec<f64>>,
    /// The stress at each place of [`Places`]: at the nodes, then that of the further materials of shared nodes.
    pub stress: Vec<[f64; 6]>,
    /// What the solver did.
    pub stats: Option<SolverStats>,
    /// The temperature field of its own, at the nodes of the solved model.
    pub field: Option<Vec<f64>>,
}

/// The schema of the key.
pub(super) fn key() -> Schema {
    opt_in(Schema::named(Schema::list(Schema::string("")))).doc(
        "In the place of mean_loads and alternating_loads: the loads of each state, at least two states (ADR 1709)",
    )
}

/// The names that the settings tree would refuse without their key (ADR 1709 D1); `ext` holds the tables of ADR 0863.
pub(super) fn name_errors(ext: &Value, errs: &mut Vec<Diagnostic>) {
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    for name in sorted_names(&ext["fatigue"]["states"]) {
        if name.is_empty() || !name.chars().all(plain) {
            errs.push(Diagnostic {
                path: format!("{STATES}.{name}"),
                line: None,
                message: "a state name has letters, digits, _ and - only".into(),
            });
        }
    }
}

impl SolidCase {
    /// Whether the case has the table.
    pub(super) fn fatigue_states(&self) -> bool {
        self.given(STATES)
    }

    /// The names of the states and the loads of each, both sorted.
    pub(super) fn state_loads(&self) -> Vec<(String, Vec<String>)> {
        let v = &self.raw["fatigue"]["states"];
        let of = |name: String| {
            let mut loads = strings(v, &name);
            loads.sort();
            (name, loads)
        };
        sorted_names(v).into_iter().map(of).collect()
    }

    /// The refusals of D1.
    pub(super) fn fatigue_states_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        for k in ["mean_loads", "alternating_loads"] {
            let key = format!("fatigue.{k}");
            if self.given(&key) {
                out.push(diag(
                    t,
                    &key,
                    "does not apply with [fatigue.states]: use one or the other",
                ));
            }
        }
        let states = self.state_loads();
        if states.len() < 2 {
            let m = format!("{} given: at least two states, each a list of load names", states.len());
            out.push(diag(t, STATES, m));
        }
        let mut known = sorted_names(&self.data()["loads"]);
        // F-1640 (ADR 1721 D3): the field of [temperature] is named as a load is.
        if self.temperature.is_some() {
            if known.iter().any(|n| n == strength::FIELD) {
                let m = "a state that names it would mean the table [temperature]: take another name";
                out.push(diag(t, "loads.temperature", m));
            } else {
                known.push(strength::FIELD.to_string());
            }
        }
        for (i, (name, loads)) in states.iter().enumerate() {
            let key = format!("{STATES}.{name}");
            for n in loads.iter().filter(|n| !known.contains(n)) {
                let m = format!("load '{n}' does not exist (loads: {})", known.join(", "));
                out.push(diag(t, &key, m));
            }
            if let Some(w) = loads.windows(2).find(|w| w[0] == w[1]) {
                out.push(diag(t, &key, format!("load '{}' is twice in this state", w[0])));
            }
            // ADR 1737 D3: in a cycle with friction the same loads can stand at two places of a pass
            let same = states[..i].iter().find(|(_, l)| l == loads);
            if let Some((other, _)) = same.filter(|_| !self.states_cycle() && !self.cut_out_states()) {
                out.push(diag(t, &key, format!("has the same loads as the state '{other}'")));
            }
        }
        for n in &known {
            if !states.iter().any(|(_, loads)| loads.contains(n)) {
                let field = n == strength::FIELD && self.temperature.is_some();
                let key = if field { n.clone() } else { format!("loads.{n}") };
                out.push(diag(t, &key, "in no state of [fatigue.states]"));
            }
        }
        out
    }

    /// The models of the states (D2).
    pub(super) fn fatigue_states_setup(
        &self,
        unloaded: &SolidModel,
        named_loads: &[(String, Load)],
        spec: FatigueSpec,
        errs: &mut Vec<Diagnostic>,
    ) -> Option<Part2Analysis> {
        let mut states = Vec::new();
        let mut damage = None;
        match self.damage_setup(unloaded, named_loads) {
            Ok(None) => {}
            Ok(Some((all, setup))) => (states, damage) = (all, Some(setup)),
            Err(e) => {
                errs.push(e);
                return None;
            }
        }
        let of_file = if damage.is_none() {
            self.state_loads()
        } else {
            Vec::new()
        };
        for (name, loads) in of_file {
            let mut model = unloaded.clone();
            for (_, load) in named_loads.iter().filter(|(n, _)| loads.contains(n)) {
                if let Err(e) = model.add_load(load.clone()) {
                    errs.push(diag(&self.text, &format!("{STATES}.{name}"), e.to_string()));
                    return None;
                }
            }
            states.push(FatigueState {
                name,
                loads,
                model: Box::new(model),
                field: None,
                prescribed: Vec::new(),
            });
        }
        Some(Part2Analysis::FatigueStates {
            states,
            solver: match self.analysis() {
                SolidAnalysis::Static(o) => o,
                SolidAnalysis::Modal(_) => StaticOptions::default(),
            },
            frequency: f64_at(&self.ext()["fatigue"], "frequency"),
            spec,
            fields: self.fatigue_fields(),
            strengths: self.strengths(),
            damage,
        })
    }
}

/// The key and the message of an error of the run.
type Failed = (String, String);

/// The solved state from the result of its `model`, whose places are `places`.
pub(super) fn solved(
    state: &FatigueState,
    model: &SolidModel,
    result: &SolidResult,
    places: &Places,
) -> rcfd_fem::Result<SolvedState> {
    let field = IntegrationPointField::from_result(model, result)?;
    let stress = places
        .stress(model, &field, field.stress())
        .map_err(|reason| FemError::InvalidValue { key: "stress", reason })?;
    Ok(SolvedState {
        name: state.name.clone(),
        loads: state.loads.clone(),
        displacement: result.displacement_values().to_vec(),
        reactions: result.reactions().map(<[f64]>::to_vec),
        stress,
        stats: result.stats().cloned(),
        field: match (&state.field, rcfd_fem::thermal::temperature_field(model)?) {
            (Some(_), Some((field, _))) => Some(field.to_vec()),
            _ => None,
        },
    })
}

/// Solves one state of a case without contacts and preloads, with the temperature load `heat`; the others are solved in
/// [`super::states_contact`].
fn solve_state(
    state: &FatigueState,
    heat: Option<Load>,
    solver: &StaticOptions,
    kept: &mut KeptFactor,
    places: &Places,
) -> Result<SolvedState, Failed> {
    let at = |e: FemError| {
        let key = temperature::table_of(&e).unwrap_or("fatigue");
        (key.to_string(), format!("state '{}': {e}", state.name))
    };
    let mut heated = None;
    if let Some(load) = heat {
        let mut m = state.model.clone();
        m.add_load(load).map_err(at)?;
        heated = Some(m);
    }
    let model = heated.as_ref().unwrap_or(&state.model);
    let result = solve_static_kept_with(model, &state.prescribed, solver, kept).map_err(at)?;
    solved(state, model, &result, places).map_err(at)
}

/// Solves the states, with one factor for all of them (D13).
pub(super) fn solve(
    states: &[FatigueState],
    solver: &StaticOptions,
    hot: Option<&Hot>,
    (whole, places): (&SolidModel, &Places),
) -> Result<Vec<SolvedState>, Failed> {
    if let Some(h) = hot {
        h.check(whole, states)?;
    }
    let mut kept = KeptFactor::default();
    let one = |(k, s)| solve_state(s, hot.map(|h| h.load(k)), solver, &mut kept, places);
    states.iter().enumerate().map(one).collect()
}

/// The states judged and those without loads of `[damage]` (ADR 1740 D13).
pub(super) type Solved = (Vec<SolvedState>, Vec<SolvedState>);

/// Judges the pairs of the solved states at the places (D3 to D5), with the strengths at the temperatures of the nodes where
/// the case has a field (ADR 1721); a node has the worst of its places.
pub(super) fn judge(
    (solved, unloaded): Solved,
    damage: Option<&DamageSetup>,
    frequency: f64,
    spec: &FatigueSpec,
    hot: Option<&Hot>,
    places: &Places,
) -> Result<Part2Outcome, Failed> {
    let stresses: Vec<(&str, &[[f64; 6]])> = solved.iter().map(|s| (s.name.as_str(), s.stress.as_slice())).collect();
    let hz = frequency / (2.0 * std::f64::consts::PI);
    let failed = |e: FemError| ("fatigue".to_string(), e.to_string());
    let mut result = match hot {
        Some(h) if h.sloped() => StatesFatigue::evaluate_by(
            |place, pair, a, b| evaluate_lines(&h.lines(spec, place, pair)?, a, b).map(|r| r.point),
            &stresses,
            hz,
        ),
        Some(h) => StatesFatigue::evaluate_with(|place, pair| h.spec(spec, place, pair), &stresses, hz),
        None => StatesFatigue::evaluate(spec, &stresses, hz),
    }
    .map_err(failed)?;
    let both = mean_measure::both(spec, hot, &solved, &result, places).map_err(failed)?;
    let mut deciding = places.to_nodes(&mut result.field);
    deciding.lower = both.as_ref().map(|b| b.places()).unwrap_or_default();
    result.pairs = deciding.life.iter().map(|&p| result.pairs[p]).collect();
    result.safety_pairs = deciding.safety.iter().map(|&p| result.safety_pairs[p]).collect();
    let mut yield_safety = match hot {
        Some(h) => h.yield_safety(&solved).map_err(failed)?,
        None => Vec::new(),
    };
    if !yield_safety.is_empty() {
        deciding.yielding = places.decide(|a, b| yield_safety[b].0 < yield_safety[a].0);
        yield_safety = deciding.yielding.iter().map(|&p| yield_safety[p]).collect();
    }
    let damage = damage
        .map(|d| damage::judge(d, spec, hot, (&solved, &unloaded), places))
        .transpose()
        .map_err(|e| ("damage".to_string(), e.to_string()))?;
    Ok(Part2Outcome::FatigueStates {
        damage,
        states: solved,
        result,
        yield_safety,
        both,
        places: places.clone(),
        deciding,
    })
}

/// The entries of the report (D7); `deciding`: the places of the result at the nodes; `hot`: the strengths and the specification (ADR 1721 D10).
pub(super) fn report(
    r: &mut Map<String, Value>,
    (model, faces): (&SolidModel, &[FlatFace]),
    states: &[SolvedState],
    (result, deciding): (&StatesFatigue, &Deciding),
    hot: Option<(&Hot, &FatigueSpec)>,
    yield_safety: &[(f64, usize)],
    both: Option<&BothMeasures>,
) {
    let (mesh, field) = (model.mesh(), &result.field);
    let names = |pair: [usize; 2]| pair.map(|i| states[i].name.as_str());
    r.insert("analysis".into(), json!("fatigue"));
    r.insert("frequency_hz".into(), json!(field.frequency_hz));
    let entry = |s: &SolvedState| {
        let largest = largest_displacement(model, &s.displacement);
        let mut v = json!({"name": s.name, "loads": s.loads, "displacement": largest});
        if let Some(st) = &s.stats {
            v["solver"] = json!(st.solver());
            v["iterations"] = json!(st.iterations());
            v["relative_residual"] = json!(st.relative_residual());
        }
        let solved = (model, &s.displacement[..], s.reactions.as_deref());
        if let Some(f) = flat_faces::report(faces, Some(solved)) {
            v["flat_faces"] = f;
        }
        v
    };
    r.insert("states".into(), states.iter().map(entry).collect());
    let moved: Vec<_> = states
        .iter()
        .map(|s| (Some(&s.name[..]), model, &s.displacement[..]))
        .collect();
    flat_faces::add_steps(r, faces, &moved);
    r.insert("assumptions".into(), json!(ASSUMPTIONS));
    if let Some(p) = field.largest_damage() {
        let mut worst = damage_entry(mesh, field, p);
        worst["states"] = json!(names(result.pairs[p]));
        if let Some((h, spec)) = hot {
            h.add_strengths(&mut worst, spec, states, (deciding.life[p], result.pairs[p]), false);
        }
        r.insert("largest_damage".into(), worst);
    }
    if let Some(p) = result.smallest_safety_factor() {
        let mut least = json!({"node": p, "position": mesh.nodes()[p], "safety_factor": field.points[p].safety_factor,
                               "states": names(result.safety_pairs[p])});
        if let Some((h, spec)) = hot {
            h.add_strengths(
                &mut least,
                spec,
                states,
                (deciding.safety[p], result.safety_pairs[p]),
                true,
            );
        }
        r.insert("smallest_safety_factor".into(), least);
    }
    if let Some(v) = both.and_then(|b| b.entry(mesh, states, hot)) {
        r.insert("smallest_safety_factor_of_both".into(), v);
    }
    if let Some(v) = hot.and_then(|(h, _)| h.yield_entry(mesh, states, yield_safety, &deciding.yielding)) {
        r.insert("smallest_yield_safety_factor".into(), v);
    }
}

/// The `.vtu` text (D8); `contact`: more point arrays (ADR 1737 D12, ADR 1740 D9).
pub(super) fn vtu(
    model: &SolidModel,
    states: &[SolvedState],
    result: &StatesFatigue,
    fields: bool,
    (yield_safety, both): (&[(f64, usize)], Option<&BothMeasures>),
    temperature: Option<&[f64]>,
    contact: &[(String, Vec<f64>)],
) -> rcfd_core::Result<String> {
    let names: Vec<String> = states.iter().map(|s| format!("displacement_{}", s.name)).collect();
    let values: Vec<Vec<f64>> = states.iter().map(|s| node_array(model, &s.displacement)).collect();
    let mut scalars = Vec::new();
    if fields {
        scalars = fatigue_fields::arrays(&result.field);
        for (k, name) in ["state_1", "state_2"].into_iter().enumerate() {
            scalars.push((name, result.pairs.iter().map(|pair| (pair[k] + 1) as f64).collect()));
        }
        if !yield_safety.is_empty() {
            scalars.push(("yield_safety_factor", yield_safety.iter().map(|y| y.0).collect()));
        }
        if let Some(b) = both {
            scalars.push(("safety_factor_von_mises", b.von_mises.clone()));
            scalars.push(("safety_factor_lower", b.lower.iter().map(|l| l.factor).collect()));
        }
    }
    if let Some(field) = temperature {
        scalars.push(("temperature", field.to_vec()));
    }
    scalars.extend(contact.iter().map(|(name, v)| (name.as_str(), v.clone())));
    point_arrays_scalars_vtu(model, &names, &values, &scalars)
}
