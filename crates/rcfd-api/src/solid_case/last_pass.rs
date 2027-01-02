//! F-1812 (ADR 1868): how the passes of a cycle of `[fatigue.states]` change, what each of them says, and the verdict on the
//! last one: repeated, or not within `max_passes` or before a stop.

use super::bodies::BodiesSetup;
use super::fatigue_states::SolvedState;
use super::places::Places;
use super::sides::Moves;
use super::swing::{moved, trail, Moved, Place, Row};
use super::*;
use rcfd_core::cancel;
use rcfd_fem::contact::keep::cycle::{Cycle, MovedSides, SwingSet, WatchedSet};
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
    /// The largest difference between two states, a stress: of the whole model, or within the set.
    swing: f64,
    /// The same in each set of [`Watched`], with the share still of the whole model.
    sets: Vec<Change>,
    /// What the swing and the mean did (F-1826).
    moved: Moved,
}

/// A set of `contact_solver.change_at` (F-1817, ADR 1873) or of `repeat_at` (F-1816, ADR 1872 D6).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Watched {
    pub(super) name: String,
    /// Whether each node is in it.
    within: Vec<bool>,
    /// The change of each pass from the second on, as a share of the largest swing of the whole model and of that in the set;
    /// `None` for one of a run before, which did not look at the set.
    changes: Vec<Option<[f64; 2]>>,
    /// Whether it decides when the cycle repeats.
    judges: bool,
    /// What the name stands for.
    kind: &'static str,
    /// What the swing and the mean did in each pass from the second on (F-1826).
    swing: Vec<Row>,
}

impl Watched {
    /// The sets `judges` and `watched` of `mesh`, or what is wrong with one and whether it is one that judges.
    pub(super) fn both(
        judges: &[String],
        watched: &[String],
        mesh: &SolidMesh,
    ) -> Result<Vec<Watched>, (bool, String)> {
        let of = |names, judge| Watched::of(names, judge, mesh).map_err(|m| (judge, m));
        let mut all = of(judges, true)?;
        if let Some(name) = watched.iter().find(|n| judges.contains(n)) {
            return Err((
                false,
                format!("set '{name}' is in repeat_at too, which tells its change as well"),
            ));
        }
        all.extend(of(watched, false)?);
        Ok(all)
    }

    fn of(names: &[String], judges: bool, mesh: &SolidMesh) -> Result<Vec<Watched>, String> {
        let one = |(i, name): (usize, &String)| {
            if names[..i].contains(name) {
                return Err(format!("set '{name}' is there twice"));
            }
            let (kind, nodes) = if let Some(nodes) = mesh.node_set(name) {
                ("node set", nodes.to_vec())
            } else if let Some(elements) = mesh.element_set(name) {
                let nodes = elements.iter().flat_map(|&e| mesh.element_nodes(e));
                ("element set", nodes.copied().collect())
            } else if let Ok(nodes) = mesh.surface_set_nodes(name) {
                ("surface set", nodes)
            } else {
                let known = |names: &mut dyn Iterator<Item = &str>| names.collect::<Vec<_>>().join(", ");
                return Err(format!(
                    "set '{name}' does not exist (node sets: {}; element sets: {}; surface sets: {})",
                    known(&mut mesh.node_set_names()),
                    known(&mut mesh.element_set_names()),
                    known(&mut mesh.surface_set_names())
                ));
            };
            if nodes.is_empty() {
                return Err(format!("{kind} '{name}' has no nodes"));
            }
            let mut within = vec![false; mesh.nodes().len()];
            nodes.iter().for_each(|&n| within[n] = true);
            Ok(Watched {
                name: name.clone(),
                within,
                changes: Vec::new(),
                judges,
                kind,
                swing: Vec::new(),
            })
        };
        names.iter().enumerate().map(one).collect()
    }

    /// The changes over the swing of the set, of the passes that looked at it.
    fn own(&self) -> Vec<f64> {
        self.changes.iter().flatten().map(|c| c[1]).collect()
    }

    /// The changes by which the set judges: those of the swing if `swing`, else of the states.
    fn judged(&self, swing: bool) -> Vec<f64> {
        if swing {
            trail(&self.swing, 0)
        } else {
            self.own()
        }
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
    fn between(
        before: &[Stress],
        now: &[SolvedState],
        places: &Places,
        (tolerance, floor): (f64, f64),
        sets: &[Watched],
    ) -> Change {
        let (mut range, mut swings) = (0.0f64, vec![0.0f64; sets.len()]);
        for (i, a) in now.iter().enumerate() {
            for (place, d) in now[..i]
                .iter()
                .flat_map(|b| differences(&a.stress, &b.stress).enumerate())
            {
                range = range.max(d);
                for (swing, set) in swings.iter_mut().zip(sets) {
                    if set.within[places.node(place)] {
                        *swing = swing.max(d);
                    }
                }
            }
        }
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
        let place = |within, swing: f64| Place {
            within,
            swing,
            least: tolerance * swing,
        };
        let all = std::iter::once(place(None, range));
        let of = all.chain(
            sets.iter()
                .zip(&swings)
                .map(|(s, w)| place(Some(&s.within[..]), w.max(floor))),
        );
        let nodes: Vec<usize> = (0..places.len()).map(|p| places.node(p)).collect();
        let (then, stress): (Vec<_>, Vec<_>) = (before.iter().collect(), now.iter().map(|s| &s.stress).collect());
        let mut moved = moved(&then, &stress, &nodes, &of.collect::<Vec<_>>()).into_iter();
        let whole = moved.next().unwrap_or_default();
        let of_set = |(((most, set), swing), moved): (((Most, &Watched), f64), Moved)| Change {
            value: share(most.0),
            at: most.1,
            above: above.iter().zip(&set.within).filter(|(a, w)| **a && **w).count(),
            swing,
            sets: Vec::new(),
            moved,
        };
        let sets = of_sets
            .into_iter()
            .zip(sets)
            .zip(swings)
            .zip(moved)
            .map(of_set)
            .collect();
        Change {
            value: share(changed),
            at,
            above: above.iter().filter(|a| **a).count(),
            swing: range,
            sets,
            moved: whole,
        }
    }
}

/// What is missing by the last of `changes`, when they fall steadily: the rest of a geometric series (D9).
fn still_missing(changes: &[f64]) -> Option<f64> {
    let &[.., a, b, c] = changes else { return None };
    let (first, r) = (b / a, c / b);
    (first < 1.0 && r < 1.0 && (first - r).abs() <= STEADY).then(|| c * r / (1.0 - r))
}

/// What is missing after `changes` for `repeat_judges = "change_and_missing"` (F-1816, ADR 1872 D2, D3), in a cycle of at most
/// `max` passes; `None` before the fourth pass.
pub(super) fn missing(changes: &[f64], max: usize) -> Option<f64> {
    let &[.., a, b, c] = changes else { return None };
    let (first, last) = (b / a, c / b);
    Some(if first < 1.0 && last < 1.0 {
        let r = first.max(last);
        c * r / (1.0 - r)
    } else {
        // they do not fall: as if the cycle went on like this for all its passes
        a.max(b).max(c) * max as f64
    })
}

/// The passes in a row whose estimate has to be within the tolerance (ADR 1872 D13).
const IN_A_ROW: usize = 3;

/// Whether `changes` end a cycle of at most `max` passes by `repeat_judges = "change_and_missing"` (ADR 1872 D2, D13): the last
/// change and what is missing are within `tolerance`, in three passes one after another, and the changes fall no slower than
/// in the pass before, so that the slow part of the creep has come to the front.
fn settled(changes: &[f64], max: usize, tolerance: f64) -> bool {
    let small = |c: &[f64]| c[c.len() - 1] <= tolerance && missing(c, max).is_some_and(|m| m <= tolerance);
    let slows = match changes {
        [.., a, b, c] => b / a < c / b && c / b < 1.0,
        _ => return false,
    };
    changes.len() >= IN_A_ROW + 2 && !slows && (0..IN_A_ROW).all(|k| small(&changes[..changes.len() - k]))
}

/// What is missing after `changes` if their ratio goes on to climb (ADR 1882 D8): the series with the last ratio, raised for
/// each of the `1 / (1 - r)` passes that it counts by as much as the last ratio lies above the least of the three before.
/// `None` where one of the last changes does not fall, or where the ratio would come to 1.
fn missing_with_the_climb(changes: &[f64]) -> Option<f64> {
    let [.., a, b, c, d, last] = *changes else { return None };
    let [first, second, third, r] = [b / a, c / b, d / c, last / d];
    let falls = [first, second, third, r].iter().all(|r| *r > 0.0 && *r < 1.0);
    let raised = r + (r - first.min(second).min(third)).max(0.0) / (1.0 - r);
    (falls && raised < 1.0).then(|| last * raised / (1.0 - raised))
}

/// Whether `changes` end the cycle by [`settled`], or by its first part alone where what is missing stays within `tolerance`
/// though the climb of the ratio is counted (ADR 1882 D8).
fn ends(changes: &[f64], max: usize, tolerance: f64) -> bool {
    let small = |c: &[f64]| c[c.len() - 1] <= tolerance && missing(c, max).is_some_and(|m| m <= tolerance);
    settled(changes, max, tolerance)
        || missing_with_the_climb(changes).is_some_and(|m| m <= tolerance)
            && (0..IN_A_ROW).all(|k| small(&changes[..changes.len() - k]))
}

/// Why `changes` do not end a cycle of at most `max` passes yet, with the estimate if it is `missing_too`, and `None` when they
/// do (ADR 1882 D9).
fn held_up(changes: &[f64], max: usize, tolerance: f64, missing_too: bool) -> Option<String> {
    let last = *changes.last()?;
    let change = (last > tolerance).then(|| format!("the change {last:.2e} is above the limit {tolerance:.2e}"));
    if !missing_too {
        return change;
    }
    if ends(changes, max, tolerance) {
        return None;
    }
    let Some(rest) = missing(changes, max) else {
        let early = "what is still missing can not be estimated before pass 4".to_string();
        return Some(change.map_or(early.clone(), |c| format!("{c}, and {early}")));
    };
    let mut why: Vec<String> = change.into_iter().collect();
    if rest > tolerance {
        why.push(format!(
            "about {rest:.2e} is still missing (an estimate), above the limit {tolerance:.2e}"
        ));
    }
    if why.is_empty() {
        let small = |c: &[f64]| c[c.len() - 1] <= tolerance && missing(c, max).is_some_and(|m| m <= tolerance);
        let row = (0..IN_A_ROW)
            .take_while(|k| small(&changes[..changes.len() - k]))
            .count();
        let within = format!("about {rest:.2e} is still missing (an estimate), within the limit {tolerance:.2e}");
        why.push(if row < IN_A_ROW {
            format!("{within}, but only in {row} of the {IN_A_ROW} passes in a row that it takes")
        } else {
            let climb = match missing_with_the_climb(changes) {
                Some(m) => format!("it is {m:.2e} if that goes on"),
                None => "what that adds can not be estimated".to_string(),
            };
            format!("{within}, but the changes fall slower than in the pass before, and {climb}")
        });
    }
    Some(why.join(", and "))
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
    /// Whether what is missing has to be within the tolerance too (F-1816).
    judges_missing: bool,
    /// The least stress the change of a set is held against (ADR 1872 D8).
    floor: f64,
    changes: Vec<f64>,
    largest: Value,
    above: usize,
    watched: Vec<Watched>,
    /// The entry `at` of the last pass, without the changes.
    at: Map<String, Value>,
    /// Whether the swing judges in place of the states (F-1826, ADR 1882).
    by_swing: bool,
    /// What the swing and the mean of the whole model did in each pass from the second on.
    swing: Vec<Row>,
    /// The entries `swing` and `mean` of the last pass.
    entries: Option<[Value; 2]>,
    /// What moved in the last pass: in the whole model, then in each set; empty before the second pass.
    moved: Vec<Moved>,
    /// How the sides of the contacts moved (F-1827); empty without contacts.
    sides: Moves<'a>,
}

/// What the passes of a cycle say in the report.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Told {
    /// The entry `passes`.
    pub(super) entry: Value,
    /// The warning and the last change of a cycle that did not repeat.
    pub(super) failed: Option<(String, Option<f64>)>,
    /// The warnings of one that repeats and still changes somewhere.
    pub(super) creeps: Vec<String>,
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
            judges_missing: false,
            floor: f64::MIN_POSITIVE,
            changes: Vec::new(),
            largest: Value::Null,
            above: 0,
            watched,
            at: Map::new(),
            by_swing: false,
            swing: Vec::new(),
            entries: None,
            moved: Vec::new(),
            sides: Moves::default(),
        }
    }

    /// Follows the sides of the contacts.
    pub(super) fn sides(mut self, sides: Moves<'a>) -> Passes<'a> {
        self.sides = sides;
        self
    }

    /// Takes how the sides of the contacts moved in the pass `now`, whose points are `closed` state by state; before
    /// [`Passes::after`], which tells it.
    pub(super) fn moved(
        &mut self,
        now: &[SolvedState],
        closed: &[&[Vec<bool>]],
        mesh: &SolidMesh,
    ) -> rcfd_fem::Result<()> {
        self.sides.take(now, closed, mesh)
    }

    /// How they moved so far, for the state of the cycle.
    pub(super) fn moves(&self) -> Vec<MovedSides> {
        self.sides.so_far()
    }

    /// Lets the swing judge if `yes`.
    pub(super) fn by_swing(mut self, yes: bool) -> Passes<'a> {
        self.by_swing = yes;
        self
    }

    /// The changes of the whole model by which it would judge.
    fn whole(&self) -> Vec<f64> {
        if self.by_swing {
            trail(&self.swing, 0)
        } else {
            self.changes.clone()
        }
    }

    /// What has to be within the tolerance: also what is missing if `missing`; `floor` is the least swing of a set.
    pub(super) fn judging(mut self, missing: bool, floor: f64) -> Passes<'a> {
        (self.judges_missing, self.floor) = (missing, floor);
        self
    }

    /// The sets that judge; none when the whole model does.
    fn judges(&self) -> impl Iterator<Item = &Watched> {
        self.watched.iter().filter(|s| s.judges)
    }

    /// Whether `changes`, of the whole model or a set's own, are small enough at their end.
    fn within(&self, changes: &[f64]) -> bool {
        if self.judges_missing {
            ends(changes, self.max, self.tolerance)
        } else {
            changes.last().is_some_and(|c| *c <= self.tolerance)
        }
    }

    fn repeats(&self) -> bool {
        match self.judges().next() {
            Some(_) => self.judges().all(|s| self.within(&s.judged(self.by_swing))),
            None => self.within(&self.whole()),
        }
    }

    /// What is missing in the whole model by ADR 1872 D2, where that is told.
    fn missing(&self) -> Option<f64> {
        missing(&self.changes, self.max).filter(|_| self.told_by_kind())
    }

    /// Whether the report says who judged, and by what: not for the whole model by its change alone.
    fn told_by_kind(&self) -> bool {
        self.judges_missing || self.by_swing || self.judges().next().is_some()
    }

    /// Goes on after the passes of `state`.
    pub(super) fn go_on(&mut self, state: &Cycle) {
        self.changes.clone_from(&state.changes);
        for set in &mut self.watched {
            let of = state.sets.iter().find(|s| s.0 == set.name && s.1 == print(&set.within));
            set.changes = of.map_or_else(|| vec![None; self.changes.len()], |s| s.2.clone());
        }
        // none in the file of an older program: the row starts anew (ADR 1882 D7)
        let row = |name: &str, print: u64| {
            let of = state.swings.iter().find(|s| s.0 == name && s.1 == print);
            of.map_or_else(|| vec![None; state.changes.len()], |s| s.2.clone())
        };
        self.swing = row("", 0);
        self.sides.go_on(&state.moves, state.changes.len());
        for set in &mut self.watched {
            set.swing = row(&set.name, print(&set.within));
        }
    }

    /// The changes so far for the state of the cycle: of the whole model and of each set.
    pub(super) fn so_far(&self) -> (Vec<f64>, Vec<WatchedSet>) {
        let set = |s: &Watched| (s.name.clone(), print(&s.within), s.changes.clone());
        (self.changes.clone(), self.watched.iter().map(set).collect())
    }

    /// What the swing and the mean did so far, for the same: of the whole model, without a name, and of each set.
    pub(super) fn swings(&self) -> Vec<SwingSet> {
        let set = |s: &Watched| (s.name.clone(), print(&s.within), s.swing.clone());
        let whole = (String::new(), 0, self.swing.clone());
        std::iter::once(whole).chain(self.watched.iter().map(set)).collect()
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
                &Change::between(b, now, places, (self.tolerance, self.floor), &self.watched),
                mesh,
            );
        }
        let ended = if self.repeats() {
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
        self.swing.push(Some(c.moved.row()));
        self.moved = std::iter::once(&c.moved)
            .chain(c.sets.iter().map(|s| &s.moved))
            .cloned()
            .collect();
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
        if let Some(rest) = self.missing() {
            text += &format!("; about {rest:.1e} is still missing (an estimate)");
        } else if !self.told_by_kind() {
            if let Some(rest) = still_missing(&self.changes).filter(|_| c.value > self.tolerance) {
                text += &format!("; by the last changes about {rest:.1e} is still missing (an estimate)");
            }
            if let Some(why) = no_estimate(&self.changes).filter(|_| c.value <= self.tolerance) {
                text += &format!("; what is still missing could not be estimated ({why})");
            }
        }
        let whole = c.swing;
        for (c, set) in c.sets.iter().zip(&mut self.watched) {
            let own = c.value * whole / c.swing.max(self.floor);
            set.changes.push(Some([c.value, own]));
            let rest = missing(&set.own(), self.max);
            let mut v = json!({
                "change": c.value, "nodes_above": c.above, "own_change": own, "swing": c.swing, "missing": rest,
                "judges": set.judges, "of": set.kind,
            });
            let role = if set.judges { "judges" } else { "watched" };
            let of = if c.swing < self.floor {
                v["floor"] = json!(self.floor);
                format!(
                    "the repeat_floor of {:.3e} Pa, since its own swing is only {:.3e} Pa",
                    self.floor, c.swing
                )
            } else {
                format!("its own swing of {:.3e} Pa", c.swing)
            };
            text += &format!("; at '{}' {:.3e}, and {own:.3e} of {of} ({role})", set.name, c.value);
            if let Some((k, node)) = c.at {
                v["state"] = json!(self.names[k]);
                v["node"] = json!(node);
                v["position"] = json!(mesh.nodes()[node]);
                text += &format!(" in state '{}' at node {node}", self.names[k]);
            }
            if let Some(rest) = rest {
                text += &format!(", about {rest:.1e} of that is still missing (an estimate)");
            }
            set.swing.push(Some(c.moved.row()));
            text += &format!("; there {}", c.moved.line(&set.swing, self.max, &self.names));
            [v["swing_of_states"], v["mean_of_states"]] = c.moved.entries(&set.swing, self.max, &self.names, mesh);
            self.at.insert(set.name.clone(), v);
        }
        text += &format!(
            "; in the whole model {}",
            c.moved.line(&self.swing, self.max, &self.names)
        );
        text += &self.sides.line();
        self.entries = Some(c.moved.entries(&self.swing, self.max, &self.names, mesh));
        let held = self.held_up();
        if !held.is_empty() {
            let all: Vec<String> = held.iter().map(|(at, why)| format!("{at}: {why}")).collect();
            text += &format!("; it does not count as repeated yet, {}", all.join("; "));
        }
        let held: Vec<Value> = held.iter().map(|(at, why)| json!({"at": at, "why": why})).collect();
        let mut entry = self.entry(number);
        entry["tolerance"] = json!(self.tolerance);
        progress::say(text.clone(), json!({"note": text, "pass": entry, "held_up": held}));
    }

    /// The places that judge and do not repeat yet, each with the reason.
    fn held_up(&self) -> Vec<(String, String)> {
        let on = if self.by_swing { "the swing " } else { "" };
        let why = |changes: &[f64]| held_up(changes, self.max, self.tolerance, self.judges_missing);
        let of_set = |s: &Watched| Some((format!("{on}at '{}'", s.name), why(&s.judged(self.by_swing))?));
        if self.judges().next().is_some() {
            return self.judges().filter_map(of_set).collect();
        }
        let whole = why(&self.whole()).map(|w| (format!("{on}in the whole model"), w));
        whole.into_iter().collect()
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
        if self.told_by_kind() {
            let names = |judge: bool| {
                self.watched
                    .iter()
                    .filter(move |s| s.judges == judge)
                    .map(|s| s.name.as_str())
            };
            let by = if self.judges_missing {
                "change_and_missing"
            } else {
                "change"
            };
            let whole = || std::iter::once("whole model");
            v["judged"] = match self.judges().next() {
                Some(_) => json!({
                    "by": by,
                    "at": names(true).collect::<Vec<_>>(),
                    "watched": whole().chain(names(false)).collect::<Vec<_>>(),
                }),
                None => json!({
                    "by": by,
                    "at": whole().collect::<Vec<_>>(),
                    "watched": names(false).collect::<Vec<_>>(),
                }),
            };
            if self.by_swing {
                v["judged"]["on"] = json!("swing");
            }
            v["missing"] = json!(self.missing());
        }
        if let Some([swing, mean]) = &self.entries {
            (v["swing_of_states"], v["mean_of_states"]) = (swing.clone(), mean.clone());
        }
        if !self.at.is_empty() {
            v["at"] = Value::Object(self.at.clone());
        }
        if let Some(contacts) = self.sides.entry() {
            v["contacts"] = contacts;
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
        let add = |v: &mut Value, rows: &[Row]| {
            let of = |k: usize| json!(rows.iter().map(|r| r.map(|r| r[k])).collect::<Vec<_>>());
            v["swing_of_states"]["changes"] = of(0);
            v["mean_of_states"]["changes"] = of(1);
            v["mean_of_states"]["changes_of_sum"] = of(2);
        };
        if self.entries.is_some() {
            add(&mut entry, &self.swing);
        }
        for set in self.watched.iter().filter(|_| !self.at.is_empty()) {
            let share = |k: usize| json!(set.changes.iter().map(|c| c.map(|c| c[k])).collect::<Vec<_>>());
            entry["at"][&set.name]["changes"] = share(0);
            entry["at"][&set.name]["own_changes"] = share(1);
            add(&mut entry["at"][&set.name], &set.swing);
        }
        self.sides.add_changes(&mut entry);
        if let Some(why) = no_estimate(&self.changes).filter(|_| repeated && !self.told_by_kind()) {
            entry["no_estimate"] = json!(why);
        }
        let last = self.changes.last().copied();
        let failed = (!repeated).then(|| (self.warning(number, ended == "stopped"), last));
        let creeps = if repeated { self.creeps() } else { Vec::new() };
        Told { entry, failed, creeps }
    }

    /// The warnings of a cycle that repeats and still changes: where a judge by its change has more missing than the tolerance,
    /// and where the sets judged while the whole model goes on.
    fn creeps(&self) -> Vec<String> {
        let more = |at: String, c: f64, rest: f64| {
            format!(
                "contact_solver.repeat_tolerance: the cycle counts as repeated, since its last change{at} {c:.3e} is within {:e}, \
                 but by the last changes about {rest:.1e} is still missing (an estimate): the states still creep. A smaller \
                 repeat_tolerance goes on",
                self.tolerance
            )
        };
        let mut all = Vec::new();
        if self.by_swing {
            return self.creeps_by_swing();
        }
        let Some(&last) = self.changes.last() else { return all };
        if self.judges().next().is_none() {
            let rest = still_missing(&self.changes).filter(|r| !self.judges_missing && *r > self.tolerance);
            all.extend(rest.map(|rest| more(String::new(), last, rest)));
            return all;
        }
        for set in self.judges().filter(|_| !self.judges_missing) {
            let own = set.own();
            let rest = missing(&own, self.max).filter(|r| *r > self.tolerance);
            all.extend(
                rest.zip(own.last())
                    .map(|(rest, c)| more(format!(" at '{}'", set.name), *c, rest)),
            );
        }
        if last > self.tolerance {
            let names: Vec<&str> = self.judges().map(|s| s.name.as_str()).collect();
            let node = &self.largest;
            all.push(format!(
                "contact_solver.repeat_at: only {} judged that the cycle repeats. In the whole model the stress still changes by \
                 {last:.3e} of its largest difference between two states (repeat_tolerance {:e}), most in state {} at node {}: \
                 what is read elsewhere can still change",
                names.join(", "),
                self.tolerance,
                node["state"],
                node["node"]
            ));
        }
        all
    }

    /// The same where the swing judged: what the mean still does, always, and the swing where more of it is missing than the
    /// tolerance (ADR 1882 D5).
    fn creeps_by_swing(&self) -> Vec<String> {
        let mut all = Vec::new();
        let whole = self.judges().next().is_none();
        let rows = std::iter::once((String::new(), &self.swing, whole));
        let sets = self
            .watched
            .iter()
            .map(|s| (format!(" at '{}'", s.name), &s.swing, s.judges));
        for ((at, rows, _), m) in rows.chain(sets).zip(&self.moved).filter(|((_, _, judges), _)| *judges) {
            all.push(m.of_the_mean(rows, self.max, &at));
            let swing = trail(rows, 0);
            let rest = missing(&swing, self.max).filter(|r| !self.judges_missing && *r > self.tolerance);
            if let Some((rest, c)) = rest.zip(swing.last()) {
                all.push(format!(
                    "contact_solver.repeat_tolerance: the cycle counts as repeated, since the last change of the swing{at} {c:.3e} is \
                     within {:e}, but by the last changes about {rest:.1e} of it is still missing (an estimate). A smaller \
                     repeat_tolerance goes on, and so does repeat_judges = \"change_and_missing\"",
                    self.tolerance
                ));
            }
        }
        all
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
        let (swing, there) = if self.by_swing {
            ("the swing ", "the swing there")
        } else {
            ("", "the largest difference there")
        };
        if let (true, None, Some(c)) = (self.by_swing, self.judges().next(), self.whole().last()) {
            m += &format!("; the swing between the states, which judges, by {c:.3e}");
            if let Some(rest) = missing(&self.whole(), self.max) {
                m += &format!(", and about {rest:.1e} of it is still missing (an estimate)");
            }
        }
        for set in self.judges() {
            let own = set.judged(self.by_swing);
            if let Some(c) = own.last().filter(|_| !self.within(&own)) {
                m += &format!("; {swing}at '{}', which judges, by {c:.3e} of {there}", set.name);
                if let Some(rest) = missing(&own, self.max) {
                    m += &format!(", and about {rest:.1e} is still missing (an estimate)");
                }
            }
        }
        m += ". The values are those of the last pass and no state of service";
        if self.told_by_kind() {
            m += &match self.missing().filter(|_| self.judges().next().is_none() && !self.by_swing) {
                Some(rest) => format!("; about {rest:.1e} is still missing (an estimate), which repeat_judges holds to the same tolerance"),
                None => String::new(),
            };
            if self.judges_missing {
                m += &format!(
                    "; repeat_judges = \"change_and_missing\" ends when both are within the tolerance in {IN_A_ROW} passes in a row \
                     and the changes fall no slower than before, or so little slower that the estimate stays within it when that is \
                     counted, in pass {} at the earliest",
                    IN_A_ROW + 3
                );
            }
        } else if let Some(rest) = still_missing(&self.changes) {
            m += &format!("; by the last changes about {rest:.1e} is still missing (an estimate)");
        }
        m + ". Friction can carry a part a little further in every pass; there is no cycle then"
    }
}

#[cfg(test)]
mod tests {
    use super::{ends, held_up, missing, no_estimate, settled, still_missing};

    /// Check F of ADR 1872: what is missing by the second value of `repeat_judges`.
    #[test]
    fn f_what_is_judged_as_missing() {
        for r in [0.5f64, 0.9] {
            let changes: Vec<f64> = (0..5).map(|k| 0.3 * r.powi(k)).collect();
            let rest: f64 = (5..2000).map(|k| 0.3 * r.powi(k)).sum();
            let off = (missing(&changes, 20).unwrap() / rest - 1.0).abs();
            println!("F r = {r}: {off:e} off (limit 1e-12)");
            assert!(off <= 1e-12);
        }
        assert_eq!(missing(&[1e-13, 3e-13, 2e-13], 20), Some(3e-13 * 20.0));
        assert_eq!(missing(&[0.0; 3], 20), Some(0.0));
        assert_eq!(missing(&[0.3, 0.1], 20), None);
        // O: the first change is far larger than the others
        assert!((missing(&[0.1, 0.02, 0.012], 20).unwrap() / 0.018 - 1.0).abs() <= 1e-12);
    }

    /// The pass in which the cycle of `name` ends with `tolerance`, and how much was still to come then over the tolerance.
    fn end(name: &str, tolerance: f64) -> Option<(usize, f64)> {
        let all = include_str!("last_pass_f1816.txt");
        let line = all.lines().find_map(|l| l.strip_prefix(name)).unwrap();
        let c: Vec<f64> = line.split_whitespace().map(|v| v.parse().unwrap()).collect();
        let n = (1..=c.len()).find(|&n| settled(&c[..n], 20, tolerance))?;
        // after the last pass it goes on with the last ratio
        let (b, last) = (c[c.len() - 2], c[c.len() - 1]);
        let after = last * last / (b - last);
        Some((n + 1, (c[n..].iter().sum::<f64>() + after) / tolerance))
    }

    /// Check R of ADR 1872: how much is still to come when two cycles end that creep.
    #[test]
    fn r_what_is_still_to_come_at_the_end() {
        for (name, tolerances) in [
            ("bar", &[1e-3, 4e-4, 2e-4, 1.5e-4, 5e-5, 2e-5][..]),
            ("ring", &[1e-2, 5e-3, 4e-3, 3e-3, 2e-3]),
        ] {
            for &t in tolerances {
                let (pass, left) = end(name, t).unwrap();
                println!("R {name}, tolerance {t:e}: pass {pass}, {left:.2} times the tolerance to come (limit 2)");
                assert!(left <= 2.0, "R: {name} with {t:e}");
            }
        }
        for t in [1e-3, 2e-4, 2e-5] {
            assert_eq!(
                end("ring", t),
                None,
                "R: the ring has more than {t:e} to come after all its passes"
            );
        }
    }

    /// Check R2: the same at every tolerance from 2e-5 to 1e-2.
    #[test]
    #[ignore = "known miss: 2.3 times in the ring from 6.3e-3 to 7.2e-3 (ADR 1872, amendment 5)"]
    fn r2_at_every_tolerance_known_miss() {
        let all = (0..136).map(|k| 10f64.powf(-4.7 + 0.02 * f64::from(k)));
        let worst = |name: &str| {
            let of = all.clone().filter_map(|t| end(name, t)).map(|(_, left)| left);
            of.fold(0.0, f64::max)
        };
        let (bar, ring) = (worst("bar "), worst("ring"));
        println!("R2 bar {bar:.2}, ring {ring:.2} times the tolerance (limit 2)");
        assert!(bar <= 2.0 && ring <= 2.0);
    }

    /// The changes that start with `first` and fall by `ratios`.
    fn falling(first: f64, ratios: impl Iterator<Item = f64>) -> Vec<f64> {
        let next = ratios.scan(first, |c, r| {
            *c *= r;
            Some(*c)
        });
        std::iter::once(first).chain(next).collect()
    }

    /// Checks T and U of ADR 1882: ratios that go up and down a little, that climb, that fall in steps, and a slow part under a
    /// fast one, at 100 tolerances.
    #[test]
    fn t_u_a_ratio_that_climbs_a_little() {
        let climb = |by: f64| falling(0.02, (0..3000).map(move |k| 0.85 + (by * f64::from(k)).min(0.14)));
        let all = [
            (
                "up and down",
                falling(0.03, (0..300).map(|k| if k % 2 == 0 { 0.85 } else { 0.8502 })),
            ),
            ("climbs by 0.0005", climb(0.0005)),
            ("climbs by 0.001", climb(0.001)),
            ("climbs by 0.002", climb(0.002)),
            ("climbs by 0.005", climb(0.005)),
            ("climbs by 0.01", climb(0.01)),
            (
                "in steps",
                falling(0.05, (0..300).map(|k| if k % 3 == 2 { 0.7 } else { 0.95 })),
            ),
            (
                "slow under fast",
                (0..1200)
                    .map(|k| 0.05 * 0.7f64.powi(k) + 0.0008 * 0.97f64.powi(k))
                    .collect(),
            ),
        ];
        let mut missed = Vec::new();
        for (name, c) in all {
            let (mut worst, mut passes) = (0.0f64, [0usize; 2]);
            for k in 0..100 {
                let t = 10f64.powf(-6.0 + 0.05 * f64::from(k));
                let first = |by: fn(&[f64], usize, f64) -> bool| (1..=c.len()).find(|&n| by(&c[..n], 20, t));
                let (old, new) = (first(settled).unwrap(), first(ends).unwrap());
                assert!(new <= old, "U: {name}, {t:e}");
                worst = worst.max(c[new..].iter().sum::<f64>() / t);
                passes = [passes[0] + old, passes[1] + new];
            }
            println!("T {name}: {worst:.2} times the tolerance to come (limit 2); U {passes:?} changes in all, before and now");
            if worst > 2.0 {
                missed.push(name);
            }
            assert!(passes[1] < passes[0] || name == "in steps", "U: {name}");
        }
        assert!(missed.is_empty(), "T: {missed:?}");
    }

    /// Check W: the reason why a cycle goes on, for each condition, and none where it ends.
    #[test]
    fn w_what_holds_a_cycle_up() {
        let why = |c: &[f64]| held_up(c, 20, 1e-2, true);
        let steady = falling(0.03, std::iter::repeat_n(0.5, 9));
        for (n, part) in [
            (1, "can not be estimated before pass 4"),
            (3, "only in 1 of the 3 passes in a row"),
            (4, "only in 2 of the 3 passes in a row"),
        ] {
            let said = why(&steady[..n]).unwrap();
            println!("W {n}: {said}");
            assert!(said.contains(part), "W: {said}");
        }
        assert_eq!(why(&steady[..5]), None);
        let high = why(&[0.05, 0.045, 0.0405]).unwrap();
        assert!(
            high.contains("the change 4.05e-2 is above the limit 1.00e-2") && high.contains("about 3.6"),
            "W: {high}"
        );
        let slow = why(&[0.009, 0.0081, 0.00729]).unwrap();
        assert!(
            slow.starts_with("about 6.56e-2 is still missing (an estimate), above the limit"),
            "W: {slow}"
        );
        let climbs = why(&falling(2e-3, [0.5, 0.6, 0.7, 0.75].into_iter())).unwrap();
        println!("W {climbs}");
        assert!(climbs.contains("fall slower than in the pass before"), "W: {climbs}");
        assert_eq!(held_up(&[0.02, 0.01], 20, 1e-2, false), None);
        assert!(held_up(&[0.02], 20, 1e-2, false).unwrap().contains("above the limit"));
        for name in ["bar", "ring"] {
            let all = include_str!("last_pass_f1816.txt");
            let line = all.lines().find_map(|l| l.strip_prefix(name)).unwrap();
            let c: Vec<f64> = line.split_whitespace().map(|v| v.parse().unwrap()).collect();
            for n in 1..=c.len() {
                for t in [1e-2, 5e-3, 2e-3, 2e-4] {
                    assert_eq!(
                        held_up(&c[..n], 20, t, true).is_none(),
                        ends(&c[..n], 20, t),
                        "W: {name} {n} {t:e}"
                    );
                }
            }
        }
    }

    /// Check V: the two recorded cycles, at the tolerances of check R.
    #[test]
    fn v_the_recorded_cycles_end_no_later() {
        for (name, tolerances) in [
            ("bar", &[1e-3, 4e-4, 2e-4, 1.5e-4, 5e-5, 2e-5][..]),
            ("ring", &[1e-2, 5e-3, 4e-3, 3e-3, 2e-3]),
        ] {
            let all = include_str!("last_pass_f1816.txt");
            let line = all.lines().find_map(|l| l.strip_prefix(name)).unwrap();
            let c: Vec<f64> = line.split_whitespace().map(|v| v.parse().unwrap()).collect();
            let (b, last) = (c[c.len() - 2], c[c.len() - 1]);
            for &t in tolerances {
                let n = (1..=c.len()).find(|&n| ends(&c[..n], 20, t)).unwrap();
                let left = (c[n..].iter().sum::<f64>() + last * last / (b - last)) / t;
                let before = end(name, t).unwrap().0;
                println!(
                    "V {name}, {t:e}: pass {}, before {before}, {left:.2} times the tolerance to come (limit 2)",
                    n + 1
                );
                assert!(n < before && left <= 2.0, "V: {name} with {t:e}");
            }
        }
    }

    /// Changes at the level of rounding end a cycle too, by D3, and three zeros do.
    #[test]
    fn e_changes_that_only_go_up_and_down_end_it() {
        assert!(settled(&[1e-2, 2e-16, 3e-16, 1e-16, 4e-16, 3e-16], 20, 1e-3));
        assert!(settled(&[1e-2, 0.0, 0.0, 0.0, 0.0, 0.0], 20, 1e-3));
        assert!(!settled(&[2e-16, 3e-16, 1e-16, 4e-16], 20, 1e-3));
    }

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
