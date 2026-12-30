//! F-1628 (ADR 1709): `[fatigue.states]`, two or more load states that a part sees in turn, in the place of the mean and the
//! alternating loads. Every state is solved on its own; the mean and the amplitude come from the stress tensors of two
//! states and the worst pair counts at each node ([`StatesFatigue`]).

use super::*;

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
    /// The stress at each node.
    pub stress: Vec<[f64; 6]>,
    /// What the solver did.
    pub stats: Option<SolverStats>,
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
    fn state_loads(&self) -> Vec<(String, Vec<String>)> {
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
        let known = sorted_names(&self.data()["loads"]);
        for (i, (name, loads)) in states.iter().enumerate() {
            let key = format!("{STATES}.{name}");
            for n in loads.iter().filter(|n| !known.contains(n)) {
                let m = format!("load '{n}' does not exist (loads: {})", known.join(", "));
                out.push(diag(t, &key, m));
            }
            if let Some(w) = loads.windows(2).find(|w| w[0] == w[1]) {
                out.push(diag(t, &key, format!("load '{}' is twice in this state", w[0])));
            }
            if let Some((other, _)) = states[..i].iter().find(|(_, l)| l == loads) {
                out.push(diag(t, &key, format!("has the same loads as the state '{other}'")));
            }
        }
        for n in &known {
            if !states.iter().any(|(_, loads)| loads.contains(n)) {
                out.push(diag(t, &format!("loads.{n}"), "in no state of [fatigue.states]"));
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
        for (name, loads) in self.state_loads() {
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
        })
    }
}

/// Solves one state. A later stage puts another solve here (D10).
fn solve_state(state: &FatigueState, solver: &StaticOptions, kept: &mut KeptFactor) -> Result<SolvedState, String> {
    let at = |e: FemError| format!("state '{}': {e}", state.name);
    let model = &state.model;
    let result = solve_static_kept(model, solver, kept).map_err(at)?;
    let field = IntegrationPointField::from_result(model, &result).map_err(at)?;
    let stress = nodal_average(model, &field, field.stress(), None)
        .map_err(at)?
        .into_iter()
        .enumerate()
        .map(|(n, s)| s.ok_or_else(|| format!("node {n} has no stress")))
        .collect::<Result<_, _>>()?;
    Ok(SolvedState {
        name: state.name.clone(),
        loads: state.loads.clone(),
        displacement: result.displacement_values().to_vec(),
        stress,
        stats: result.stats().cloned(),
    })
}

/// Solves the states, with one factor for all of them (D13), and judges the pairs at the nodes (D3 to D5).
pub(super) fn solve(
    states: &[FatigueState],
    solver: &StaticOptions,
    frequency: f64,
    spec: &FatigueSpec,
) -> Result<Part2Outcome, String> {
    let mut kept = KeptFactor::default();
    let solved = states
        .iter()
        .map(|s| solve_state(s, solver, &mut kept))
        .collect::<Result<Vec<_>, _>>()?;
    drop(kept);
    let stresses: Vec<(&str, &[[f64; 6]])> = solved.iter().map(|s| (s.name.as_str(), s.stress.as_slice())).collect();
    let hz = frequency / (2.0 * std::f64::consts::PI);
    let result = StatesFatigue::evaluate(spec, &stresses, hz).map_err(|e| e.to_string())?;
    Ok(Part2Outcome::FatigueStates { states: solved, result })
}

/// The entries of the report (D7).
pub(super) fn report(r: &mut Map<String, Value>, model: &SolidModel, states: &[SolvedState], result: &StatesFatigue) {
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
        v
    };
    r.insert("states".into(), states.iter().map(entry).collect());
    r.insert("assumptions".into(), json!(ASSUMPTIONS));
    if let Some(p) = field.largest_damage() {
        let mut worst = damage_entry(mesh, field, p);
        worst["states"] = json!(names(result.pairs[p]));
        r.insert("largest_damage".into(), worst);
    }
    if let Some(p) = result.smallest_safety_factor() {
        r.insert(
            "smallest_safety_factor".into(),
            json!({"node": p, "position": mesh.nodes()[p], "safety_factor": field.points[p].safety_factor,
                   "states": names(result.safety_pairs[p])}),
        );
    }
}

/// The `.vtu` text (D8).
pub(super) fn vtu(
    model: &SolidModel,
    states: &[SolvedState],
    result: &StatesFatigue,
    fields: bool,
) -> rcfd_core::Result<String> {
    let names: Vec<String> = states.iter().map(|s| format!("displacement_{}", s.name)).collect();
    let values: Vec<Vec<f64>> = states.iter().map(|s| node_array(model, &s.displacement)).collect();
    let mut scalars = Vec::new();
    if fields {
        scalars = fatigue_fields::arrays(&result.field);
        for (k, name) in ["state_1", "state_2"].into_iter().enumerate() {
            scalars.push((name, result.pairs.iter().map(|pair| (pair[k] + 1) as f64).collect()));
        }
    }
    point_arrays_scalars_vtu(model, &names, &values, &scalars)
}
