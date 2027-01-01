//! F-1656 (ADR 1737): the states of `[fatigue.states]` in a case with contacts, friction or preloads. The sections of the
//! preloads are tightened once; each state is then a solve of its own with the sections locked. Without friction it depends
//! on its own loads only. With friction the way counts, and `[contact_solver] state_path` says which one is meant: from the
//! tightened bodies to each state, or from state to state in a cycle until it repeats.

use super::bodies::{at_table, circles, contact_fields, name_bodies, BodiesSetup, ContactFields};
use super::damage::heats;
use super::last_pass::{Passes, Told};
use super::*;
use rcfd_core::cancel;
use rcfd_fem::contact::approach::{self, Until};
use rcfd_fem::contact::friction::ContactState;
use rcfd_fem::contact::{ContactPair, ContactResult};
use rcfd_fem::loads::NodalForceAt;
use rcfd_fem::preload::{self, CutModel, Section, SectionState, Tightened};

/// The keys of `[contact_solver]` that are for states alone.
const KEYS: [&str; 5] = ["state_path", "cycle", "max_passes", "repeat_tolerance", "repeat_judges"];
const TABLE: &str = "contact_solver";

/// The way to the states where friction makes it count.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum StatePath {
    /// Each state from the tightened bodies, or from the bodies without load.
    Separate,
    /// One after the other, again and again.
    Cycle {
        /// The names of the states in their order.
        order: Vec<String>,
        /// The passes at most.
        max_passes: usize,
        /// The largest change from pass to pass, of the largest difference between two states.
        tolerance: f64,
        /// Whether what is missing has to be within it too (F-1816, ADR 1872).
        judges_missing: bool,
    },
}

/// What the solve of a state found at its contacts and sections.
#[derive(Debug, Clone, PartialEq)]
struct Found {
    contact: Option<ContactFields>,
    sections: Vec<SectionState>,
    /// How a body that starts open came to touch (ADR 1742).
    opened: Vec<Value>,
}

/// What the solves of all states found.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct FoundStates {
    /// In the order of the states.
    states: Vec<Found>,
    /// The bodies that were open while the sections were tightened (ADR 1742 D11).
    opened: Vec<Value>,
    /// What the passes of a cycle say.
    passes: Option<Told>,
}

/// The last change of a cycle that did not repeat, -1 when it has only one pass (ADR 1868 D4); `None` for any other case.
pub(super) fn not_repeated(setup: &SolidSetup) -> Option<f64> {
    let found = setup.bodies.as_ref()?.found.as_ref()?;
    let (_, last) = found.passes.as_ref()?.failed.as_ref()?;
    Some(last.unwrap_or(-1.0))
}

/// The fields of [`KEYS`] in `solver`, the schema of the table.
pub(super) fn fields(solver: Schema) -> Schema {
    solver
        .field(
            "state_path",
            Schema::enumeration("separate", &["separate", "cycle"]).doc(
                "How the states of [fatigue.states] are reached; required with friction: separate = each from the tightened \
                 bodies or the bodies without load, cycle = one after the other until they repeat",
            ),
        )
        .field(
            "cycle",
            Schema::list(Schema::string(""))
                .doc("The names of all states in the order of one pass; required with state_path = \"cycle\""),
        )
        .field(
            "max_passes",
            Schema::int(20)
                .at_least(2.0)
                .doc("Passes through the cycle at most; without a repeat until then the last one is written as not repeated (exit 5)"),
        )
        .field(
            "repeat_tolerance",
            Schema::float(1.0e-3).doc(
                "The cycle repeats when the stress of no state changes by more than this share of the largest difference \
                 between two states",
            ),
        )
        .field(
            "repeat_judges",
            Schema::enumeration("change", &["change", "change_and_missing"])
                .doc(
                    "What has to be within repeat_tolerance: change = the change of the last pass; change_and_missing = also the \
                     estimate of what the passes to come would still change, from four passes on. It is an estimate: where a \
                     small swing counts, repeat_tolerance must be smaller as well",
                )
                .hash_omit_default()
                .write_omit_default(),
        )
}

impl SolidCase {
    /// Whether the states follow one another.
    pub(super) fn states_cycle(&self) -> bool {
        self.given("contact_solver.state_path")
            && (self.bodies.as_ref()).is_some_and(|b| str_at(&b[TABLE], "state_path") == "cycle")
    }

    /// The refusals of D2 to D6; `bodies` holds the tables of [`super::bodies`].
    pub(super) fn state_path_errors(&self, bodies: &Value) -> Vec<Diagnostic> {
        let t = &self.text;
        let at = |k: &str| format!("{TABLE}.{k}");
        let given: Vec<&str> = KEYS.into_iter().filter(|k| self.given(&at(k))).collect();
        let all = |keys: &[&str], m: &str| keys.iter().map(|k| diag(t, &at(k), m)).collect::<Vec<_>>();
        if !self.fatigue_states() {
            return all(&given, "applies to [fatigue.states]");
        }
        let mut out = Vec::new();
        if self.given("contact_solver.stages") {
            out.push(diag(
                t,
                &at("stages"),
                "does not apply with [fatigue.states]: the states are the ends of the loading",
            ));
        }
        let contacts = &bodies["contacts"];
        let rough = sorted_names(contacts)
            .iter()
            .any(|n| f64_at(&contacts[n], "friction") > 0.0);
        if !rough {
            let m = "applies to contacts with friction: without it a state does not depend on what went before";
            out.extend(all(&given, m));
            return out;
        }
        if !given.contains(&KEYS[0]) {
            let m = "contact_solver.state_path is required: with friction a state depends on the way to it. \"separate\": each \
                     state is reached on its own from the tightened bodies or the bodies without load. \"cycle\": the states \
                     follow one another in the order of contact_solver.cycle until they repeat, as in service";
            out.push(at_table(t, if self.given(TABLE) { TABLE } else { "contacts" }, m));
            return out;
        }
        if !self.states_cycle() {
            out.extend(all(&given[1..], "applies to state_path = \"cycle\""));
            return out;
        }
        let states = sorted_names(&self.raw["fatigue"]["states"]);
        let cycle = strings(&bodies[TABLE], "cycle");
        let mut refuse = |m: String| out.push(diag(t, &at("cycle"), m));
        if !given.contains(&"cycle") {
            refuse("required: the names of all states in the order of one pass".into());
        } else {
            for (i, name) in cycle.iter().enumerate() {
                if !states.contains(name) {
                    refuse(format!("state '{name}' does not exist (states: {})", states.join(", ")));
                } else if cycle[..i].contains(name) {
                    refuse(format!(
                        "state '{name}' is there twice: give the second place a state of its own with the same loads"
                    ));
                }
            }
            for name in states.iter().filter(|n| !cycle.contains(n)) {
                refuse(format!("state '{name}' is missing"));
            }
        }
        let share = f64_at(&bodies[TABLE], "repeat_tolerance");
        if !(share > 0.0 && share < 1.0) {
            out.push(diag(
                t,
                &at("repeat_tolerance"),
                format!("{share}: must be above 0 and below 1"),
            ));
        }
        let passes = bodies[TABLE]["max_passes"].as_i64().unwrap_or(20);
        if str_at(&bodies[TABLE], "repeat_judges") == "change_and_missing" && passes < 4 {
            let m = format!("\"change_and_missing\" needs max_passes = 4 at least, it is {passes}");
            out.push(diag(t, &at("repeat_judges"), m));
        }
        out
    }

    /// The way to the states by the keys.
    pub(super) fn state_path(&self, solver: &Value) -> StatePath {
        if !self.states_cycle() {
            return StatePath::Separate;
        }
        StatePath::Cycle {
            order: strings(solver, "cycle"),
            max_passes: solver["max_passes"].as_i64().map_or(20, |n| n as usize),
            tolerance: f64_at(solver, "repeat_tolerance"),
            judges_missing: str_at(solver, "repeat_judges") == "change_and_missing",
        }
    }
}

/// Gives the states what the tables of [`super::bodies`] add to a model: the `rows` of the ties, and the solver of a case
/// that has linear constraints (D14).
pub(super) fn prepare(
    analysis: &mut Option<Part2Analysis>,
    rows: &[Constraint],
    bodies: Option<&BodiesSetup>,
) -> rcfd_fem::Result<()> {
    let Some(Part2Analysis::FatigueStates { states, solver, .. }) = analysis else {
        return Ok(());
    };
    if let SolidAnalysis::Static(o) = super::bodies::analysis(SolidAnalysis::Static(solver.clone()), bodies) {
        *solver = o;
    }
    for state in states {
        for row in rows {
            state.model.add_constraint(row.clone())?;
        }
    }
    Ok(())
}

/// The solve of a model with contacts, or of one without.
enum Solution {
    Contact(Box<ContactResult>),
    Linear(SolidResult),
}

impl Solution {
    fn result(&self) -> &SolidResult {
        match self {
            Solution::Contact(c) => &c.result,
            Solution::Linear(r) => r,
        }
    }

    fn contact(&self) -> Option<&ContactResult> {
        match self {
            Solution::Contact(c) => Some(c),
            Solution::Linear(_) => None,
        }
    }
}

/// What all states share.
struct Shared<'a> {
    states: &'a [FatigueState],
    bodies: &'a BodiesSetup,
    pairs: Vec<ContactPair>,
    sections: Vec<Section>,
    hot: Option<&'a strength::Hot<'a>>,
    solver: &'a StaticOptions,
    kept: KeptFactor,
    /// Where the part with its sections cut is judged.
    places: Places,
    tightened: Option<Tightened<Solution>>,
    opened: Vec<Value>,
}

impl Shared<'_> {
    fn cut(&self, model: &SolidModel) -> rcfd_fem::Result<Option<CutModel>> {
        (!self.sections.is_empty())
            .then(|| CutModel::new(model, &self.sections))
            .transpose()
    }

    /// Whether the way to a state counts.
    fn rough(&self) -> bool {
        self.bodies.stages.is_some()
    }

    /// Tightens the sections of `whole`, whose loads do not act.
    fn tighten(&mut self, whole: &SolidModel) -> rcfd_fem::Result<()> {
        let Some(cut) = self.cut(whole)? else { return Ok(()) };
        let (bodies, pairs) = (self.bodies, &self.pairs);
        bodies.options.kept_bodies.keep_also(cut.lengths());
        let forces: Vec<f64> = bodies.preloads.iter().map(|p| p.preload.force).collect();
        // ADR 1742 D11: a body that starts open stays on its springs, as stiff as for its largest load in a state
        let mut load = 0.0f64;
        for s in self.states.iter().filter(|_| bodies.open_start) {
            load = load.max(approach::load_on_loose(&s.model, pairs, &bodies.options)?);
        }
        let opened = &mut self.opened;
        let run = |m: &SolidModel, f: &[NodalForceAt]| {
            if pairs.is_empty() {
                return solve_static_report(m, &[], f, self.solver).map(|(r, _)| Solution::Linear(r));
            }
            let solved = progress::told(&bodies.names(), Some("tightening"), m, || {
                if bodies.stages.is_some() {
                    stages::tighten(m, f, pairs, &bodies.options)
                } else {
                    bodies.solve(m, &[], f, pairs, Until::Held(load), opened)
                }
            });
            solved.map(|c| Solution::Contact(Box::new(c)))
        };
        self.tightened = Some(preload::tighten(&cut, &forces, run, Solution::result)?);
        Ok(())
    }

    /// The bodies after the tightening as the start of a way; `None` for the bodies without load.
    fn start(&self) -> Option<ContactState> {
        let tightened = self.tightened.as_ref()?.solve.contact()?;
        Some(stages::released(tightened))
    }

    /// The model with the sections locked, or as it is without one.
    fn locked(&self, model: SolidModel) -> rcfd_fem::Result<(SolidModel, Option<CutModel>)> {
        let cut = self.cut(&model)?;
        Ok(match (&cut, &self.tightened) {
            (Some(c), Some(t)) => (c.locked(&t.shortenings), cut),
            _ => (model, None),
        })
    }

    /// Solves state `k`; with friction from `from`, which `after` says is the end of another state.
    fn solve(
        &mut self,
        k: usize,
        from: Option<&ContactState>,
        pass: Option<usize>,
    ) -> rcfd_fem::Result<(SolvedState, Found, Option<ContactState>)> {
        let state = &self.states[k];
        let mut model = (*state.model).clone();
        if let Some(h) = self.hot {
            model.add_load(h.load(k))?;
        }
        let (model, cut) = self.locked(model)?;
        let (bodies, pairs) = (self.bodies, &self.pairs);
        let mut opened = Vec::new();
        let solution = if pairs.is_empty() {
            Solution::Linear(solve_static_kept(&model, self.solver, &mut self.kept)?)
        } else {
            let said = match pass {
                Some(p) => format!("pass {p}, state '{}'", state.name),
                None => format!("state '{}'", state.name),
            };
            let solved = progress::told(&bodies.names(), Some(&said), &model, || {
                if bodies.stages.is_some() {
                    stages::solve(std::slice::from_ref(&model), pairs, &bodies.options, from)
                } else {
                    bodies.solve(&model, &[], &[], pairs, Until::Touching, &mut opened)
                }
            });
            Solution::Contact(Box::new(solved?))
        };
        // the slip on the way to a state begins with the tightening, unless the way begins at another state
        let begun = self.tightened.as_ref().filter(|_| self.rough() && pass.is_none());
        let earlier = begun.and_then(|t| t.solve.contact());
        let of_state = bodies.stages.as_ref().map(|s| s.of_state(&state.loads));
        let contact = match solution.contact() {
            Some(c) => {
                let mut fields = contact_fields(&model, bodies, of_state.as_ref(), pairs, c, earlier)?;
                let tightened = self.tightened.as_ref().and_then(|t| t.solve.contact());
                fields.circles = circles(tightened, c, bodies.stages.is_some());
                Some(fields)
            }
            None => None,
        };
        let sections = match (&self.tightened, &cut) {
            (Some(t), Some(cut)) => t.sections(cut, solution.result())?,
            _ => Vec::new(),
        };
        let solved = fatigue_states::solved(state, &model, solution.result(), &self.places)?;
        let end = match solution {
            Solution::Contact(c) if self.rough() => Some(c.end),
            _ => None,
        };
        let found = Found {
            contact,
            sections,
            opened,
        };
        Ok((solved, found, end))
    }
}

/// Solves the states of a case with contacts or preloads. The model of the setup becomes the one whose sections are cut, and
/// what the solves found at the contacts and sections is kept in its bodies. `None` for any other case.
pub(super) fn solve(
    setup: &mut SolidSetup,
    analysis: &Part2Analysis,
) -> Result<Option<Vec<SolvedState>>, Vec<Diagnostic>> {
    let Part2Analysis::FatigueStates { states, solver, .. } = analysis else {
        return Ok(None);
    };
    let nonlinear = |b: &&BodiesSetup| !(b.contacts.is_empty() && b.preloads.is_empty());
    let Some(bodies) = setup.bodies.as_ref().filter(nonlinear) else {
        return Ok(None);
    };
    let t = &setup.text;
    let failed = |what: &str, e: FemError| {
        let key = temperature::table_of(&e).unwrap_or(bodies.table());
        let said = name_bodies(&setup.model, bodies.told(&e));
        vec![at_table(t, key, format!("{what}: {said}"))]
    };
    let places = Places::of(&setup.model).map_err(|e| failed("the materials", e))?;
    let hot = analysis
        .hot(
            &setup.model,
            &places,
            heats(states.iter().map(|s| (&s.loads[..], s.field.as_ref()))),
        )
        .map_err(|e| failed("the strengths", e))?;
    if let Some(h) = &hot {
        h.check(&setup.model, states)
            .map_err(|(key, m)| vec![diag(t, &key, m)])?;
    }
    let mut shared = Shared {
        states,
        bodies,
        pairs: bodies.pairs(),
        sections: bodies.preloads.iter().map(|p| p.preload.section.clone()).collect(),
        hot: hot.as_ref(),
        solver,
        kept: KeptFactor::default(),
        places: places.clone(),
        tightened: None,
        opened: Vec::new(),
    };
    // ADR 1764 D4
    if let Some(why) = cost::condensed_again(setup) {
        progress::note(&format!("contact: {why}"));
    }
    shared.tighten(&setup.model).map_err(|e| failed("the tightening", e))?;
    let (whole, _) = (shared.locked(setup.model.clone())).map_err(|e| failed("the locked sections", e))?;
    shared.places = Places::of(&whole).map_err(|e| failed("the materials", e))?;
    let start = shared.start();
    let in_state = |k: usize, e: FemError| failed(&format!("state '{}'", states[k].name), e);
    let (solved, mut found) = match &bodies.path {
        StatePath::Separate => {
            let mut all = (Vec::new(), Vec::new());
            for k in 0..states.len() {
                let (s, f, _) = shared.solve(k, start.as_ref(), None).map_err(|e| in_state(k, e))?;
                all.0.push(s);
                all.1.push(f);
            }
            let (solved, states) = all;
            let opened = Vec::new();
            (
                solved,
                FoundStates {
                    states,
                    opened,
                    passes: None,
                },
            )
        }
        StatePath::Cycle {
            order,
            max_passes,
            tolerance,
            judges_missing,
        } => {
            let place = |name: &String| states.iter().position(|s| s.name == *name);
            let order: Vec<usize> = order.iter().filter_map(place).collect();
            let mut at = start;
            let mut before: Option<Vec<SolvedState>> = None;
            let names = states.iter().map(|s| s.name.as_str()).collect();
            let mut passes = Passes::new(names, bodies, *max_passes, *tolerance).judging(*judges_missing);
            // ADR 1868 D5: from here on there is something to write, so a stop ends after the pass in hand
            cancel::by_long_steps();
            let mut pass = 1;
            loop {
                let mut now = Vec::with_capacity(states.len());
                for &k in &order {
                    let (s, f, end) = shared.solve(k, at.as_ref(), Some(pass)).map_err(|e| in_state(k, e))?;
                    at = end;
                    now.push((k, s, f));
                }
                now.sort_by_key(|(k, _, _)| *k);
                let (now, found): (Vec<_>, Vec<_>) = now.into_iter().map(|(_, s, f)| (s, f)).unzip();
                if let Some(told) = passes.after(pass, before.as_deref(), &now, whole.mesh(), &shared.places) {
                    let (states, opened, passes) = (found, Vec::new(), Some(told));
                    break (now, FoundStates { states, opened, passes });
                }
                before = Some(now);
                pass += 1;
            }
        }
    };
    found.opened = shared.opened;
    setup.model = whole;
    if let Some(b) = &mut setup.bodies {
        b.found = Some(found);
    }
    Ok(Some(solved))
}

/// Adds to the entries `states` of the report what was found at the contacts and sections, and the passes of a cycle (D11).
pub(super) fn add_to_report(r: &mut Map<String, Value>, setup: &SolidSetup) {
    let Some(b) = &setup.bodies else { return };
    b.add_ties(r);
    place_gaps::warnings(r, b);
    let Some(found) = &b.found else { return };
    if !found.opened.is_empty() {
        r.insert("open_start".into(), json!(found.opened));
    }
    if let Some(told) = &found.passes {
        r.insert("passes".into(), told.entry.clone());
        if let Some((why, _)) = &told.failed {
            // the first one, before those of the joints
            shell_sections::warn(r, why.clone());
            if let Some(Value::Array(l)) = r.get_mut("warnings") {
                l.rotate_right(1);
            }
        }
        if let Some(m) = &told.creeps {
            shell_sections::warn(r, m.clone());
        }
    }
    let entries = r.get_mut("states").and_then(Value::as_array_mut);
    for (entry, f) in entries.into_iter().flatten().zip(&found.states) {
        if let Some(c) = &f.contact {
            entry["contacts"] = c.contacts.clone();
            entry["contact_steps"] = c.steps.clone();
            if !c.circles.is_empty() {
                entry["contact_out_of_circles"] = json!(c.circles);
            }
            if let Some(v) = &c.condensed {
                entry["contact_condensation"] = v.clone();
            }
        }
        if !f.sections.is_empty() {
            entry["preloads"] = super::preloads::report(&b.preloads, &f.sections);
        }
        if !f.opened.is_empty() {
            entry["open_start"] = json!(f.opened);
        }
    }
}

/// The point arrays of the contacts in each state (D12).
pub(super) fn arrays(setup: &SolidSetup, states: &[SolvedState]) -> Vec<(String, Vec<f64>)> {
    let found = setup.bodies.as_ref().and_then(|b| b.found.as_ref());
    let mut out = Vec::new();
    for (s, f) in states.iter().zip(found.iter().flat_map(|f| &f.states)) {
        if let Some(c) = &f.contact {
            out.push((format!("contact_pressure_{}", s.name), c.pressure.clone()));
            out.push((format!("contact_status_{}", s.name), c.status.clone()));
        }
    }
    out
}
