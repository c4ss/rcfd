//! F-1812 (ADR 1868): how the passes of a cycle of `[fatigue.states]` change, what each of them says, and the verdict on the
//! last one: repeated, or not within `max_passes` or before a stop.

use super::bodies::BodiesSetup;
use super::fatigue_states::SolvedState;
use super::places::Places;
use super::*;
use rcfd_core::cancel;
use rcfd_fem::contact::keep::cycle::{Cycle, WatchedSet};
use rcfd_fem::contact::keep::print;
use rcfd_fem::contact::{ContactPair, Target};
use rcfd_fem::recover::von_mises;

/// The field number in the `.vtu` of a cycle that did not repeat: its last change, or -1 without one.
pub const NOT_REPEATED: &str = "states_not_repeated";

/// How far the ratios of neighbouring changes may lie apart for an estimate (D9).
const STEADY: f64 = 0.1;

/// How a cycle ended that did not repeat, by its report: `"max_passes"` or `"stopped"`; `None` for any other run.
pub fn not_repeated(report: &Value) -> Option<&str> {
    let p = &report["passes"];
    (p["verdict"] == "not repeated").then(|| p["ended"].as_str())?
}

/// The stress of a state at each place.
pub(super) type Stress = Vec<[f64; 6]>;

/// The change from one pass to the next.
struct Change {
    /// The largest von Mises stress of the difference, over the largest difference between two states of the later pass.
    value: f64,
    /// Where it is: the state and the node; `None` when nothing changed.
    at: Option<(usize, usize)>,
    /// The nodes that change by more than the tolerance in some state.
    above: usize,
    /// The same three in each set of [`Watched`], over the same largest difference.
    sets: Vec<Change>,
}

/// A node set of `contact_solver.change_at` (F-1817, ADR 1873).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Watched {
    pub(super) name: String,
    /// Whether each node is in it.
    within: Vec<bool>,
    /// The change of each pass from the second on; `None` for one of a run before, which did not look at the set.
    changes: Vec<Option<f64>>,
}

impl Watched {
    /// The sets `names` of `mesh`, or what is wrong with one.
    pub(super) fn of(names: &[String], mesh: &SolidMesh) -> Result<Vec<Watched>, String> {
        let one = |(i, name): (usize, &String)| {
            if names[..i].contains(name) {
                return Err(format!("node set '{name}' is there twice"));
            }
            let Some(nodes) = mesh.node_set(name) else {
                let known: Vec<&str> = mesh.node_set_names().collect();
                return Err(format!(
                    "node set '{name}' does not exist (node sets: {})",
                    known.join(", ")
                ));
            };
            let mut within = vec![false; mesh.nodes().len()];
            nodes.iter().for_each(|&n| within[n] = true);
            Ok(Watched {
                name: name.clone(),
                within,
                changes: Vec::new(),
            })
        };
        names.iter().enumerate().map(one).collect()
    }
}

/// The von Mises stress of the difference of two fields at each place.
fn differences<'a>(a: &'a Stress, b: &'a Stress) -> impl Iterator<Item = f64> + 'a {
    let of = |(x, y): (&[f64; 6], &[f64; 6])| von_mises(&std::array::from_fn(|c| x[c] - y[c]));
    a.iter().zip(b).map(of)
}

/// The largest change so far, with its state and its node.
type Most = (f64, Option<(usize, usize)>);

impl Change {
    fn between(before: &[Stress], now: &[SolvedState], places: &Places, tolerance: f64, sets: &[Watched]) -> Change {
        let pairs = now
            .iter()
            .enumerate()
            .flat_map(|(i, a)| now[..i].iter().map(move |b| (a, b)));
        let range = pairs
            .flat_map(|(a, b)| differences(&a.stress, &b.stress))
            .fold(0.0, f64::max);
        let (mut changed, mut at) = (0.0f64, None);
        let mut above = vec![false; places.len()];
        let mut of_sets = vec![(0.0f64, None); sets.len()];
        for (k, (a, b)) in before.iter().zip(now).enumerate() {
            for (place, d) in differences(a, &b.stress).enumerate() {
                let node = places.node(place);
                if d > changed {
                    (changed, at) = (d, Some((k, node)));
                }
                above[node] |= d > tolerance * range;
                for (most, set) in of_sets.iter_mut().zip(sets) {
                    if d > most.0 && set.within[node] {
                        *most = (d, Some((k, node)));
                    }
                }
            }
        }
        let share = |changed: f64| if changed == 0.0 { 0.0 } else { changed / range };
        let of_set = |(most, set): (Most, &Watched)| Change {
            value: share(most.0),
            at: most.1,
            above: above.iter().zip(&set.within).filter(|(a, w)| **a && **w).count(),
            sets: Vec::new(),
        };
        let sets = of_sets.into_iter().zip(sets).map(of_set).collect();
        Change {
            value: share(changed),
            at,
            above: above.iter().filter(|a| **a).count(),
            sets,
        }
    }
}

/// What is missing by the last of `changes`, when they fall steadily: the rest of a geometric series (D9).
fn still_missing(changes: &[f64]) -> Option<f64> {
    let &[.., a, b, c] = changes else { return None };
    let (first, r) = (b / a, c / b);
    (first < 1.0 && r < 1.0 && (first - r).abs() <= STEADY).then(|| c * r / (1.0 - r))
}

/// Why there is no estimate of what is missing after `changes` (amendment 2 of ADR 1868).
fn no_estimate(changes: &[f64]) -> Option<&'static str> {
    match still_missing(changes) {
        Some(_) => None,
        None if changes.len() < 3 => Some("too few passes: the estimate needs four"),
        None => Some("the changes do not fall steadily"),
    }
}

/// The contact with the node that is nearest to the point `x` in the undeformed bodies: its name and the distance.
fn nearest<'a>(mesh: &SolidMesh, contacts: &'a [(String, ContactPair)], x: &[f64; 3]) -> Option<(&'a str, f64)> {
    let mut best: Option<(&str, f64)> = None;
    for (name, pair) in contacts {
        let second = match &pair.target {
            Target::Surface(s) => Some(s),
            _ => None,
        };
        for set in [Some(&pair.contactor), second].into_iter().flatten() {
            for n in mesh.surface_set_nodes(set).unwrap_or_default() {
                let p = mesh.nodes()[n];
                let d = (0..3).map(|i| (p[i] - x[i]).powi(2)).sum::<f64>().sqrt();
                if best.is_none_or(|(_, b)| d < b) {
                    best = Some((name, d));
                }
            }
        }
    }
    best
}

/// The passes of a cycle so far.
pub(super) struct Passes<'a> {
    names: Vec<&'a str>,
    bodies: &'a BodiesSetup,
    max: usize,
    tolerance: f64,
    changes: Vec<f64>,
    largest: Value,
    above: usize,
    watched: Vec<Watched>,
    /// The entry `at` of the last pass, without the changes.
    at: Map<String, Value>,
}

/// What the passes of a cycle say in the report.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Told {
    /// The entry `passes`.
    pub(super) entry: Value,
    /// The warning and the last change of a cycle that did not repeat.
    pub(super) failed: Option<(String, Option<f64>)>,
    /// The warning of one that repeats while its estimate of what is missing is above the tolerance.
    pub(super) creeps: Option<String>,
}

impl<'a> Passes<'a> {
    pub(super) fn new(
        names: Vec<&'a str>,
        bodies: &'a BodiesSetup,
        max: usize,
        tolerance: f64,
        watched: Vec<Watched>,
    ) -> Passes<'a> {
        Passes {
            names,
            bodies,
            max,
            tolerance,
            changes: Vec::new(),
            largest: Value::Null,
            above: 0,
            watched,
            at: Map::new(),
        }
    }

    /// Goes on after the passes of `state`.
    pub(super) fn go_on(&mut self, state: &Cycle) {
        self.changes.clone_from(&state.changes);
        for set in &mut self.watched {
            let of = state.sets.iter().find(|s| s.0 == set.name && s.1 == print(&set.within));
            set.changes = of.map_or_else(|| vec![None; self.changes.len()], |s| s.2.clone());
        }
    }

    /// The changes so far for the state of the cycle: of the whole model and of each set.
    pub(super) fn so_far(&self) -> (Vec<f64>, Vec<WatchedSet>) {
        let set = |s: &Watched| (s.name.clone(), print(&s.within), s.changes.clone());
        (self.changes.clone(), self.watched.iter().map(set).collect())
    }

    /// Looks at the pass `number`, `now`, after the one `before`; what the cycle says when it ends with it.
    pub(super) fn after(
        &mut self,
        number: usize,
        before: Option<&[Stress]>,
        now: &[SolvedState],
        mesh: &SolidMesh,
        places: &Places,
    ) -> Option<Told> {
        if let Some(b) = before {
            self.add(
                number,
                &Change::between(b, now, places, self.tolerance, &self.watched),
                mesh,
            );
        }
        let ended = if self.changes.last().is_some_and(|c| *c <= self.tolerance) {
            "repeated"
        } else if number >= self.max {
            "max_passes"
        } else if cancel::asked() {
            "stopped"
        } else {
            return None;
        };
        Some(self.told(number, ended))
    }

    /// Takes the change of a pass and says it.
    fn add(&mut self, number: usize, c: &Change, mesh: &SolidMesh) {
        self.changes.push(c.value);
        self.above = c.above;
        self.largest = Value::Null;
        let mut text = format!(
            "cycle: pass {number}: the stress of a state changes by {:.3e} of the largest difference between two states \
             (repeat_tolerance {:e})",
            c.value, self.tolerance
        );
        if let Some((k, node)) = c.at {
            let (state, x) = (self.names[k], mesh.nodes()[node]);
            self.largest = json!({"state": state, "node": node, "position": x});
            text += &format!(
                ", most in state '{state}' at node {node} ({}, {}, {})",
                x[0], x[1], x[2]
            );
            if let Some((name, d)) = nearest(mesh, &self.bodies.contacts, &x) {
                self.largest["contact"] = json!(name);
                self.largest["distance"] = json!(d);
                text += &if d == 0.0 {
                    format!(", on contact '{name}'")
                } else {
                    format!(", {d:.3e} m from contact '{name}'")
                };
            }
        }
        text += &format!("; {} nodes change by more than the tolerance", c.above);
        if let Some(rest) = still_missing(&self.changes).filter(|_| c.value > self.tolerance) {
            text += &format!("; by the last changes about {rest:.1e} is still missing (an estimate)");
        }
        if let Some(why) = no_estimate(&self.changes).filter(|_| c.value <= self.tolerance) {
            text += &format!("; what is still missing could not be estimated ({why})");
        }
        for (c, set) in c.sets.iter().zip(&mut self.watched) {
            set.changes.push(Some(c.value));
            let mut v = json!({"change": c.value, "nodes_above": c.above});
            text += &format!("; at '{}' {:.3e}", set.name, c.value);
            if let Some((k, node)) = c.at {
                v["state"] = json!(self.names[k]);
                v["node"] = json!(node);
                v["position"] = json!(mesh.nodes()[node]);
                text += &format!(" in state '{}' at node {node}", self.names[k]);
            }
            self.at.insert(set.name.clone(), v);
        }
        let mut entry = self.entry(number);
        entry["tolerance"] = json!(self.tolerance);
        progress::say(text.clone(), json!({"note": text, "pass": entry}));
    }

    /// The number of the pass, its change and where it is largest.
    fn entry(&self, number: usize) -> Value {
        let mut v = json!({"number": number, "change": self.changes.last()});
        if !self.changes.is_empty() {
            v["largest"] = self.largest.clone();
            v["nodes_above"] = json!(self.above);
        }
        if let Some(rest) = still_missing(&self.changes) {
            v["still_missing"] = json!(rest);
        }
        if !self.at.is_empty() {
            v["at"] = Value::Object(self.at.clone());
        }
        v
    }

    fn told(&self, number: usize, ended: &str) -> Told {
        let repeated = ended == "repeated";
        let mut entry = self.entry(number);
        entry["verdict"] = json!(if repeated { "repeated" } else { "not repeated" });
        entry["ended"] = json!(ended);
        entry["tolerance"] = json!(self.tolerance);
        entry["changes"] = json!(self.changes);
        for set in self.watched.iter().filter(|_| !self.at.is_empty()) {
            entry["at"][&set.name]["changes"] = json!(set.changes);
        }
        if let Some(why) = no_estimate(&self.changes).filter(|_| repeated) {
            entry["no_estimate"] = json!(why);
        }
        let last = self.changes.last().copied();
        let failed = (!repeated).then(|| (self.warning(number, ended == "stopped"), last));
        let rest = still_missing(&self.changes).filter(|rest| repeated && *rest > self.tolerance);
        let creeps = rest.zip(last).map(|(rest, c)| {
            format!(
                "contact_solver.repeat_tolerance: the cycle counts as repeated, since its last change {c:.3e} is within {:e}, \
                 but by the last changes about {rest:.1e} is still missing (an estimate): the states still creep. A smaller \
                 repeat_tolerance goes on",
                self.tolerance
            )
        });
        Told { entry, failed, creeps }
    }

    /// The warning of a cycle that did not repeat after `number` passes.
    fn warning(&self, number: usize, stopped: bool) -> String {
        let end = if stopped { " (stopped)" } else { "" };
        let passes = if number == 1 { "pass" } else { "passes" };
        let mut m = format!("NOT REPEATED: the states do not repeat after {number} {passes}{end}: ");
        m += &match self.changes.last() {
            None => "one pass has nothing to be held against".to_string(),
            Some(c) => format!(
                "the stress of a state still changes by {c:.3e} of the largest difference between two states \
                 (repeat_tolerance {:e})",
                self.tolerance
            ),
        };
        m += ". The values are those of the last pass and no state of service";
        if let Some(rest) = still_missing(&self.changes) {
            m += &format!("; by the last changes about {rest:.1e} is still missing (an estimate)");
        }
        m + ". Friction can carry a part a little further in every pass; there is no cycle then"
    }
}

#[cfg(test)]
mod tests {
    use super::{no_estimate, still_missing};

    /// Check L of ADR 1868: the reason why there is no estimate.
    #[test]
    fn l_why_there_is_no_estimate() {
        assert_eq!(no_estimate(&[0.3, 0.15, 0.075]), None);
        assert!(no_estimate(&[0.3, 0.15]).unwrap().starts_with("too few passes"));
        assert_eq!(no_estimate(&[0.1, 0.3, 0.2]), Some("the changes do not fall steadily"));
    }

    /// Check H of ADR 1868: the rest of a geometric series, and no estimate for changes that do not fall steadily.
    #[test]
    fn h_the_estimate_of_what_is_missing() {
        for r in [0.5f64, 0.9] {
            let changes: Vec<f64> = (0..5).map(|k| 0.3 * r.powi(k)).collect();
            let rest: f64 = (5..2000).map(|k| 0.3 * r.powi(k)).sum();
            let got = still_missing(&changes).unwrap();
            let off = (got / rest - 1.0).abs();
            println!("H r = {r}: {got:e} against {rest:e}, {off:e} off (limit 1e-12)");
            assert!(off <= 1e-12);
        }
        for none in [
            &[0.3, 0.2][..],
            &[0.1, 0.2, 0.4],
            &[1.0, 0.9, 0.45],
            &[0.3, 0.2, 0.2],
            &[],
        ] {
            assert_eq!(still_missing(none), None, "{none:?}");
        }
    }
}
