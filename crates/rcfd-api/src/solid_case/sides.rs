//! F-1827 (ADR 1883): how the first side of each contact moved against the second, pass by pass of a cycle of `[fatigue.states]`.
//! It is told and decides nothing.

use super::bodies::BodiesSetup;
use super::fatigue_states::{FatigueState, SolvedState};
use super::*;
use rcfd_fem::contact::against::{RigidMotion, Sides};
use rcfd_fem::contact::keep::cycle::MovedSides;
use rcfd_fem::contact::{ContactPair, ContactSet};

type Vec3 = [f64; 3];

/// The changes of the shift, the turn and the slip in a pass, each the largest over the states; the turn is `NaN` where it is
/// not known. `None` for a pass without one before it that is known.
type Row = Option<[f64; 3]>;

/// The motion since the pass before, and the largest slip with its node.
type Step = (RigidMotion, Option<(f64, usize)>);

/// What a contact did in a state of a pass.
#[derive(Debug, Clone, PartialEq)]
struct Did {
    /// Since the unloaded start: the motion, and the largest slip with its node.
    whole: RigidMotion,
    slip: Option<(f64, usize)>,
    /// The same since the pass before.
    change: Option<Step>,
}

/// A contact.
#[derive(Debug, Clone)]
struct Followed<'a> {
    name: &'a str,
    sides: Sides,
    /// The movement at each point in each state of the last pass; empty before the first.
    last: Vec<Vec<Vec3>>,
    rows: Vec<Row>,
    did: Vec<Did>,
}

/// The contacts of a cycle.
#[derive(Debug, Clone, Default)]
pub(super) struct Moves<'a> {
    states: Vec<&'a str>,
    contacts: Vec<Followed<'a>>,
    /// The places of the nodes that the slips name.
    places: BTreeMap<usize, Vec3>,
    /// Whether a pass came before.
    begun: bool,
}

fn size(v: Vec3) -> f64 {
    v.iter().map(|c| c * c).sum::<f64>().sqrt()
}

fn turned(m: &RigidMotion) -> f64 {
    m.turn.map_or(f64::NAN, size)
}

/// The place of the largest of `values`.
fn largest(values: impl Iterator<Item = f64>) -> Option<usize> {
    let all = values.enumerate();
    all.reduce(|a, b| if b.1 > a.1 { b } else { a }).map(|(k, _)| k)
}

impl Followed<'_> {
    /// How far the points were moved in state `k`, since the pass before if that is known.
    fn moved(&self, k: usize) -> f64 {
        let d = &self.did[k];
        d.change.as_ref().map_or(d.whole.moved, |c| c.0.moved)
    }

    /// The state with the largest change (D6).
    fn state(&self) -> Option<usize> {
        largest((0..self.did.len()).map(|k| self.moved(k)))
    }
}

impl<'a> Moves<'a> {
    /// The contacts of `bodies`, whose pairs are `pairs`, in the undeformed `model`.
    pub(super) fn new(
        model: &SolidModel,
        bodies: &'a BodiesSetup,
        pairs: &[ContactPair],
        states: &'a [FatigueState],
    ) -> rcfd_fem::Result<Moves<'a>> {
        if pairs.is_empty() {
            return Ok(Moves::default());
        }
        let sides = ContactSet::new(model, pairs, &bodies.options)?.sides()?;
        let follow = |((name, _), sides): (&'a (String, ContactPair), Sides)| Followed {
            name,
            sides,
            last: Vec::new(),
            rows: Vec::new(),
            did: Vec::new(),
        };
        Ok(Moves {
            states: states.iter().map(|s| s.name.as_str()).collect(),
            contacts: bodies.contacts.iter().zip(sides).map(follow).collect(),
            places: BTreeMap::new(),
            begun: false,
        })
    }

    /// Goes on after `passes`, `changes` of which have one before them; `before` is empty in the file of an older program.
    pub(super) fn go_on(&mut self, before: &[MovedSides], changes: usize) {
        self.begun = true;
        for (k, c) in self.contacts.iter_mut().enumerate() {
            (c.last, c.rows) = before
                .get(k)
                .cloned()
                .unwrap_or_else(|| (Vec::new(), vec![None; changes]));
        }
    }

    /// The movements of the last pass and the changes so far.
    pub(super) fn so_far(&self) -> Vec<MovedSides> {
        self.contacts.iter().map(|c| (c.last.clone(), c.rows.clone())).collect()
    }

    /// Takes the pass `now`; `closed` has for each state the points of each pair.
    pub(super) fn take(
        &mut self,
        now: &[SolvedState],
        closed: &[&[Vec<bool>]],
        mesh: &SolidMesh,
    ) -> rcfd_fem::Result<()> {
        self.places.clear();
        for (k, c) in self.contacts.iter_mut().enumerate() {
            let of = |s: &SolvedState| c.sides.movement(&s.displacement);
            let moved = now.iter().map(of).collect::<rcfd_fem::Result<Vec<_>>>()?;
            let did = |(i, d): (usize, &Vec<Vec3>)| {
                let slip = |d: &[Vec3]| c.sides.slip(d, &closed[i][k]);
                let change = c.last.get(i).map(|before| {
                    let less = |(a, b): (&Vec3, &Vec3)| std::array::from_fn(|j| a[j] - b[j]);
                    let change: Vec<Vec3> = d.iter().zip(before).map(less).collect();
                    (c.sides.motion(&change), slip(&change))
                });
                Did {
                    whole: c.sides.motion(d),
                    slip: slip(d),
                    change,
                }
            };
            let did: Vec<Did> = moved.iter().enumerate().map(did).collect();
            let changes: Vec<_> = did.iter().filter_map(|d| d.change.as_ref()).collect();
            let most = |of: &dyn Fn(&Step) -> f64| {
                // f64::max passes over NaN, which is left where no state has a turn
                changes.iter().map(|c| of(c)).fold(f64::NAN, f64::max)
            };
            let row = (!changes.is_empty()).then(|| {
                [
                    most(&|c| size(c.0.shift)),
                    most(&|c| turned(&c.0)),
                    most(&|c| c.1.map_or(0.0, |s| s.0)),
                ]
            });
            let nodes = did
                .iter()
                .flat_map(|d| [d.slip, d.change.as_ref().and_then(|c| c.1)])
                .flatten();
            self.places.extend(nodes.map(|(_, n)| (n, mesh.nodes()[n])));
            // the first pass of all has no row, as it has no change of the stress
            if self.begun {
                c.rows.push(row);
            }
            (c.last, c.did) = (moved, did);
        }
        self.begun = true;
        Ok(())
    }

    /// The entry `contacts` of the pass; `None` without contacts.
    pub(super) fn entry(&self) -> Option<Value> {
        if self.contacts.is_empty() {
            return None;
        }
        let slip = |s: Option<(f64, usize)>| match s {
            Some((by, n)) => json!({"length": by, "node": n, "position": self.places[&n]}),
            None => Value::Null,
        };
        let one = |c: &Followed| {
            let state = |(name, d): (&&str, &Did)| {
                let mut v = json!({
                    "shift": d.whole.shift, "turn": d.whole.turn, "moved": d.whole.moved, "rest": d.whole.rest,
                    "slip": slip(d.slip), "change": null,
                });
                if let Some((m, s)) = &d.change {
                    v["change"] =
                        json!({"shift": m.shift, "turn": m.turn, "moved": m.moved, "rest": m.rest, "slip": slip(*s)});
                }
                (name.to_string(), v)
            };
            let mut v = json!({
                "centre": c.sides.centre(), "area": c.sides.area(), "points": c.sides.points(), "left_out": c.sides.left_out(),
            });
            if c.sides.points() == 0 {
                return (c.name.to_string(), v);
            }
            v["state"] = json!(c.state().map(|k| self.states[k]));
            v["states"] = Value::Object(self.states.iter().zip(&c.did).map(state).collect());
            if c.did.iter().any(|d| d.whole.turn.is_none()) {
                v["turn_unknown"] = json!("the points of this contact lie on a line or on a strip as narrow as one");
            }
            (c.name.to_string(), v)
        };
        Some(Value::Object(self.contacts.iter().map(one).collect()))
    }

    /// Adds the changes of all passes to `contacts` in the entry of the last one.
    pub(super) fn add_changes(&self, entry: &mut Value) {
        let Some(entry) = entry.get_mut("contacts") else { return };
        for c in &self.contacts {
            let of = |k: usize| json!(c.rows.iter().map(|r| r.map(|r| r[k])).collect::<Vec<_>>());
            entry[c.name]["changes"] = json!({"shift": of(0), "turn": of(1), "slip": of(2)});
        }
    }

    /// The contact with the largest change for the line of the pass; empty where no change is known.
    pub(super) fn line(&self) -> String {
        let all = self.contacts.iter().filter_map(|c| Some((c, c.state()?)));
        let known: Vec<_> = all
            .filter_map(|(c, k)| Some((c, k, c.did[k].change.as_ref()?)))
            .filter(|(c, _, _)| c.sides.points() > 0)
            .collect();
        let Some((c, k, (m, slip))) = largest(known.iter().map(|(_, _, d)| d.0.moved)).map(|i| known[i]) else {
            return String::new();
        };
        let turn = match m.turn {
            Some(t) => format!("turned by {:.3e} rad", size(t)),
            None => "its turn can not be known from its points".to_string(),
        };
        let mut text = format!(
            "; the sides of contact '{}' moved on most, in state '{}': the first one shifted by {:.3e} m against the second and {turn} \
             (rms {:.1e} m, and {:.1e} m of elastic movement besides)",
            c.name,
            self.states[k],
            size(m.shift),
            m.moved,
            m.rest
        );
        if let Some((by, n)) = slip {
            text += &format!(", largest slip {by:.3e} m at node {n}");
        }
        text
    }
}
