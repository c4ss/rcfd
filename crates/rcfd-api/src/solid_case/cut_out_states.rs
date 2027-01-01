//! F-1790 (ADR 1846): `[cut_out.states]`, a cut-out that follows several states of the finished run. Each state of
//! `[fatigue.states]` takes a displacement field of its own on the cut faces.

use super::cut_out::{CutState, TABLE};
use super::*;
use rcfd_fem::constraint::Prescribed;

/// The table of this module in `[cut_out]`.
pub(super) const KEY: &str = "states";

/// The array with the displacement of a run with one state.
pub(super) const FIELD: &str = "displacement";

/// The temperatures of two files are the same if they differ by at most this share of the largest (D4).
pub(super) const SAME_HEAT: f64 = 1e-6;

/// The schema of `[cut_out.states]`.
pub(super) fn schema() -> Schema {
    let entry = Schema::object()
        .doc("The displacements on the cut faces in a state of [fatigue.states] (F-1790, ADR 1846)")
        .field(
            "result",
            Schema::string("").doc("The .vtu of the finished run in this state; absent = cut_out.result"),
        )
        .field(
            "field",
            Schema::string(FIELD).doc(
                "The point array with the displacement; a run with [fatigue.states] writes displacement_<state> for each of \
                 its states",
            ),
        );
    Schema::named(entry)
        .doc("The displacements on the cut faces for each state of [fatigue.states]: for all states or none")
}

/// A displacement field that the case asks for.
#[derive(Debug, Clone)]
pub(super) struct Wanted {
    /// The state, or `None` for the one field of a case without states.
    pub(super) state: Option<String>,
    /// The key that names the file, and the file.
    pub(super) file: (String, String),
    /// The key that names the array, and the array.
    pub(super) field: (String, String),
}

fn key(name: &str, k: &str) -> String {
    format!("{TABLE}.{KEY}.{name}.{k}")
}

impl SolidCase {
    /// Whether the cut faces have a field for each state.
    pub(super) fn cut_out_states(&self) -> bool {
        self.given(&format!("{TABLE}.{KEY}"))
    }

    /// The refusals of D1 and D2.
    pub(super) fn cut_out_states_errors(&self, table: &Value) -> Vec<Diagnostic> {
        let t = &self.text;
        let at = format!("{TABLE}.{KEY}");
        if !self.cut_out_states() {
            return Vec::new();
        }
        if !self.fatigue_states() {
            return vec![diag(t, &at, "applies to [fatigue.states]")];
        }
        let mut out = Vec::new();
        let (own, all) = (sorted_names(&table[KEY]), sorted_names(&self.raw["fatigue"]["states"]));
        for name in own.iter().filter(|n| !all.contains(n)) {
            let m = format!("state '{name}' does not exist (states: {})", all.join(", "));
            out.push(diag(t, &format!("{at}.{name}"), m));
        }
        let missing: Vec<&str> = all.iter().filter(|n| !own.contains(n)).map(String::as_str).collect();
        if !missing.is_empty() {
            let m = format!(
                "no entry for {}: each state of [fatigue.states] needs its displacements on the cut faces",
                missing.join(", ")
            );
            out.push(diag(t, &at, m));
        }
        for name in own
            .iter()
            .filter(|n| str_at(&table[KEY][n.as_str()], "field").is_empty())
        {
            out.push(diag(t, &key(name, "field"), "empty: the name of a point array"));
        }
        if self.given("damage") {
            out.push(diag(t, &at, "does not apply with [damage]"));
        }
        out
    }

    /// The fields of the cut faces, one for each state or the one of a case without states.
    pub(super) fn cut_out_wanted(&self, table: &Value) -> Vec<Wanted> {
        let of_all = (format!("{TABLE}.result"), str_at(table, "result").to_string());
        if !self.cut_out_states() {
            return vec![Wanted {
                state: None,
                field: (of_all.0.clone(), FIELD.to_string()),
                file: of_all,
            }];
        }
        let of = |name: String| {
            let v = &table[KEY][&name];
            let own = str_at(v, "result");
            Wanted {
                file: match own.is_empty() {
                    true => of_all.clone(),
                    false => (key(&name, "result"), own.to_string()),
                },
                field: (key(&name, "field"), str_at(v, "field").to_string()),
                state: Some(name),
            }
        };
        sorted_names(&table[KEY]).into_iter().map(of).collect()
    }
}

/// The contacts with friction.
pub(super) fn rough(contacts: &Value) -> Vec<String> {
    let mut all = sorted_names(contacts);
    all.retain(|n| f64_at(&contacts[n.as_str()], "friction") > 0.0);
    all
}

/// The contacts of the cut-out with another coefficient of friction than in the finished run `whole` (D8, amendment 8): that
/// of the same name there, or, if it has no such name, friction on one side where all contacts of the other have none.
pub(super) fn other_mechanics(own: &Value, whole: &Value) -> Vec<String> {
    let (slow, all) = (rough(whole), sorted_names(whole));
    let without = |n: &String| match all.contains(n) {
        true => !slow.contains(n),
        false => slow.is_empty() && !all.is_empty(),
    };
    let said = |n: String| {
        format!(
            "contacts.{n}.friction: the finished run has no friction there, so its displacements on the cut faces are those of \
             bodies that slide freely"
        )
    };
    let mut warnings: Vec<String> = rough(own).into_iter().filter(without).map(said).collect();
    for n in sorted_names(own) {
        let [here, there] = [own, whole].map(|c| f64_at(&c[n.as_str()], "friction"));
        let told = match all.contains(&n) {
            true if there > 0.0 && here != there => {
                format!("the finished run has friction {there} there, this case {here}")
            }
            false if here == 0.0 && !all.is_empty() && slow.len() == all.len() => {
                "all contacts of the finished run have friction, and this one has none".to_string()
            }
            _ => continue,
        };
        warnings.push(format!(
            "contacts.{n}.friction: {told}. The cut faces move as the finished run slid, and the contact in this piece slides \
             another way: give both the same friction (in the piece it needs [cut_out.states])"
        ));
    }
    warnings
}

/// Gives the states of the analysis their displacements on the cut faces.
pub(super) fn prepare(analysis: &mut Option<Part2Analysis>, cut: Option<&CutOutSetup>) {
    let (Some(Part2Analysis::FatigueStates { states, .. }), Some(cut)) = (analysis, cut) else {
        return;
    };
    for state in states {
        if let Some(own) = cut.states.iter().find(|s| s.name == state.name) {
            state.prescribed = own.prescribed.clone();
        }
    }
}

/// Adds the entry `cut_out` with what each state has at the cut faces (D6).
pub(super) fn add_to_report(
    r: &mut Map<String, Value>,
    setup: &SolidSetup,
    analysis: &Part2Analysis,
    states: &[SolvedState],
    hot: Option<&strength::Hot>,
) {
    let (Some(cut), Part2Analysis::FatigueStates { states: given, .. }) = (&setup.cut_out, analysis) else {
        return;
    };
    if cut.states.is_empty() {
        return;
    }
    cut.warn(r);
    let mut out = Map::new();
    for own in &cut.states {
        let (k, s) = match states.iter().enumerate().find(|(_, s)| s.name == own.name) {
            Some((k, s)) if k < given.len() => (k, s),
            _ => continue,
        };
        let mut entry = own.said.clone();
        let solved = (&s.displacement[..], s.reactions.as_deref());
        let said = format!("state '{}'", own.name);
        // the stress of both runs with the temperature of this state
        let mut model = given[k].model.clone();
        let heated = hot.map_or(Ok(()), |h| model.add_load(h.load(k)).map_err(|e| e.to_string()));
        match heated.and_then(|()| cut.compare(r, &model, solved, &own.finished, Some(&said))) {
            Ok(surfaces) => entry.insert("surfaces".into(), Value::Object(surfaces)),
            Err(m) => entry.insert("not_compared".into(), json!(m)),
        };
        out.insert(own.name.clone(), Value::Object(entry));
    }
    let mut entry = cut.said();
    entry.insert(KEY.into(), Value::Object(out));
    r.insert(TABLE.into(), Value::Object(entry));
}

/// What the file of a state says beside its name.
pub(super) fn said(w: &Wanted, looked: &Map<String, Value>) -> Map<String, Value> {
    let mut out = looked.clone();
    out.insert("field".into(), json!(w.field.1));
    out
}

/// Whether two temperature fields at the same nodes are one (D4).
pub(super) fn same_heat(a: &[f64], b: &[f64]) -> bool {
    let largest = a.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= SAME_HEAT * largest)
}

/// The state of a cut-out from what was looked up.
pub(super) fn state(
    w: &Wanted,
    prescribed: Vec<Prescribed>,
    finished: Vec<f64>,
    looked: &Map<String, Value>,
) -> CutState {
    CutState {
        name: w.state.clone().unwrap_or_default(),
        prescribed,
        finished,
        said: said(w, looked),
    }
}
