//! F-1661 (ADR 1743): the state of the contact solves of a run in bytes, from which another run goes on.
//!
//! [`Keep`] is a handle in [`ContactOptions::keep`]. The driver gives it the state at the top of every Newton iteration and at
//! the end of a solve (D1), and asks it where to go on (D4). No factor is in the state (D2). Without the handle nothing is
//! made for it.

use super::*;
use rcfd_core::hash::{fnv64, Fnv64};
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// A value that goes into the bytes of a state and comes back with the same bits.
pub(super) trait Stored: Sized {
    fn put(&self, out: &mut Vec<u8>);
    fn get(from: &mut &[u8]) -> Option<Self>;
}

macro_rules! stored {
    ($t:ty { $($f:ident),* $(,)? }) => {
        impl $crate::contact::keep::Stored for $t {
            fn put(&self, out: &mut Vec<u8>) {
                $( $crate::contact::keep::Stored::put(&self.$f, out); )*
            }
            fn get(from: &mut &[u8]) -> Option<Self> {
                Some(Self { $( $f: $crate::contact::keep::Stored::get(from)?, )* })
            }
        }
    };
}

fn take<const N: usize>(from: &mut &[u8]) -> Option<[u8; N]> {
    let (first, rest) = from.split_first_chunk::<N>()?;
    *from = rest;
    Some(*first)
}

impl Stored for u64 {
    fn put(&self, out: &mut Vec<u8>) {
        out.extend(self.to_le_bytes());
    }
    fn get(from: &mut &[u8]) -> Option<u64> {
        take(from).map(u64::from_le_bytes)
    }
}

impl Stored for f64 {
    fn put(&self, out: &mut Vec<u8>) {
        self.to_bits().put(out);
    }
    fn get(from: &mut &[u8]) -> Option<f64> {
        u64::get(from).map(f64::from_bits)
    }
}

impl Stored for usize {
    fn put(&self, out: &mut Vec<u8>) {
        (*self as u64).put(out);
    }
    fn get(from: &mut &[u8]) -> Option<usize> {
        usize::try_from(u64::get(from)?).ok()
    }
}

impl Stored for bool {
    fn put(&self, out: &mut Vec<u8>) {
        out.push(u8::from(*self));
    }
    fn get(from: &mut &[u8]) -> Option<bool> {
        match take(from)? {
            [0] => Some(false),
            [1] => Some(true),
            _ => None,
        }
    }
}

impl<T: Stored> Stored for Vec<T> {
    fn put(&self, out: &mut Vec<u8>) {
        self.len().put(out);
        self.iter().for_each(|v| v.put(out));
    }
    fn get(from: &mut &[u8]) -> Option<Vec<T>> {
        let n = usize::get(from)?;
        // every value has a byte at least, so no length makes room for more than there is
        let mut out = Vec::with_capacity(n.min(from.len()));
        for _ in 0..n {
            out.push(T::get(from)?);
        }
        Some(out)
    }
}

impl<T: Stored> Stored for Option<T> {
    fn put(&self, out: &mut Vec<u8>) {
        self.is_some().put(out);
        self.iter().for_each(|v| v.put(out));
    }
    fn get(from: &mut &[u8]) -> Option<Option<T>> {
        Some(if bool::get(from)? { Some(T::get(from)?) } else { None })
    }
}

impl<T: Stored + Copy + Default, const N: usize> Stored for [T; N] {
    fn put(&self, out: &mut Vec<u8>) {
        self.iter().for_each(|v| v.put(out));
    }
    fn get(from: &mut &[u8]) -> Option<[T; N]> {
        let mut out = [T::default(); N];
        for v in &mut out {
            *v = T::get(from)?;
        }
        Some(out)
    }
}

impl<A: Stored, B: Stored> Stored for (A, B) {
    fn put(&self, out: &mut Vec<u8>) {
        self.0.put(out);
        self.1.put(out);
    }
    fn get(from: &mut &[u8]) -> Option<(A, B)> {
        Some((A::get(from)?, B::get(from)?))
    }
}

impl<T: Stored> Stored for Arc<T> {
    fn put(&self, out: &mut Vec<u8>) {
        (**self).put(out);
    }
    fn get(from: &mut &[u8]) -> Option<Arc<T>> {
        T::get(from).map(Arc::new)
    }
}

impl Stored for String {
    fn put(&self, out: &mut Vec<u8>) {
        self.len().put(out);
        out.extend(self.as_bytes());
    }
    fn get(from: &mut &[u8]) -> Option<String> {
        let n = usize::get(from)?;
        let text = from.get(..n)?;
        *from = &from[n..];
        String::from_utf8(text.to_vec()).ok()
    }
}

stored!(FaceRef { element, face });
stored!(ContactNode {
    pair,
    node,
    point,
    area,
    gap,
    force,
    pressure,
    active,
    face,
    local,
    normal
});
stored!(FrictionNode {
    pair,
    node,
    force,
    limit,
    sliding,
    step_slip,
    slip,
    dissipated,
    skipped
});
stored!(NewtonSolve {
    residuals,
    energies,
    active_sets,
    penetration,
    convex_iterations,
    step_lengths,
    rounding
});
stored!(ContactStep {
    step,
    load_factor,
    solves,
    displacement,
    reactions,
    nodes,
    stage,
    friction
});
stored!(condense::Condensation {
    unknowns,
    refused,
    reused,
    dense_factors,
    steps
});

/// What a contact set carries from one Newton solve to the next.
#[derive(Debug, Clone)]
pub(super) struct SetState {
    pub(super) normal: Vec<Vec<f64>>,
    pub(super) held: Choice,
    /// `None` without friction.
    pub(super) friction: Option<friction::TrackState>,
}
stored!(SetState { normal, held, friction });

/// A Newton solve at the top of an iteration, before its forces are looked up.
#[derive(Debug, Clone)]
pub(super) struct InNewton {
    pub(super) set: SetState,
    pub(super) u: Vec<f64>,
    pub(super) residuals: Vec<f64>,
    pub(super) energies: Vec<f64>,
    /// The energies of the first and of the last correction, and what rounding leaves of the residual.
    pub(super) numbers: [f64; 3],
    pub(super) convex: usize,
    /// The record of the solve ([`History`]).
    pub(super) sets: Vec<Vec<bool>>,
    pub(super) events: usize,
    pub(super) faces: Vec<u64>,
    pub(super) last: Option<(Choice, Vec<bool>)>,
}
stored!(InNewton {
    set,
    u,
    residuals,
    energies,
    numbers,
    convex,
    sets,
    events,
    faces,
    last
});

/// Where [`linear_solve`] goes on from, and whom it tells its state.
#[derive(Default)]
pub(super) struct Hook<'a> {
    pub(super) from: Option<InNewton>,
    pub(super) say: Option<&'a dyn Fn(InNewton)>,
}

/// A load step at the top of an iteration of one of its solves.
#[derive(Debug, Clone)]
pub(super) struct InStep {
    pub(super) solves: Vec<NewtonSolve>,
    pub(super) updates: Updates,
    pub(super) augmentation: usize,
    pub(super) newton: InNewton,
}
stored!(InStep {
    solves,
    updates,
    augmentation,
    newton
});

/// A contact solve: the finished load steps and the start of the present one.
#[derive(Debug, Clone)]
pub(super) struct KeptSolve {
    pub(super) prints: Prints,
    pub(super) steps: Vec<Arc<ContactStep>>,
    pub(super) u: Vec<f64>,
    /// The loads that `u` balances; `None` for the body without load.
    pub(super) load: Option<Vec<f64>>,
    pub(super) from: Option<(Vec<f64>, Vec<f64>)>,
    pub(super) set: SetState,
    pub(super) iterations: usize,
    pub(super) last_residual: f64,
    pub(super) reference: f64,
    /// `None` between two load steps and at the end.
    pub(super) inside: Option<InStep>,
    /// What became of the condensation, at the end.
    pub(super) told: Option<condense::Condensation>,
}
stored!(KeptSolve {
    prints,
    steps,
    u,
    load,
    from,
    set,
    iterations,
    last_residual,
    reference,
    inside,
    told
});

/// What a solve is about, a number for each part (D4).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Prints {
    mesh: u64,
    materials: u64,
    constraints: u64,
    contacts: u64,
    loads: u64,
    friction: bool,
}
stored!(Prints {
    mesh,
    materials,
    constraints,
    contacts,
    loads,
    friction
});

/// Hashes what is written to it.
struct Hashing(Fnv64);

impl std::fmt::Write for Hashing {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.write(s.as_bytes());
        Ok(())
    }
}

/// The number of a value by its text, in which every float has all its digits.
fn print(value: &dyn std::fmt::Debug) -> u64 {
    let mut h = Hashing(Fnv64::new());
    write!(h, "{value:?}").expect("a hash takes everything");
    h.0.finish()
}

impl Prints {
    pub(super) fn of(
        stages: &[Stage],
        ends: &[StageEnd],
        pairs: &[ContactPair],
        o: &ContactOptions,
        start: Option<&ContactState>,
    ) -> Prints {
        let (model, end) = (stages[0].model, &ends[0]);
        let held: Vec<usize> = end.fixed.iter().map(|f| f.0).collect();
        let tied = end.ties.as_ref().map(|t| (t.t(), t.independent()));
        let solver = (
            (
                o.penetration_tolerance,
                o.search_distance,
                o.search_method,
                o.coupled_friction,
            ),
            (
                o.quadratic_contactor,
                o.newton.residual_tolerance,
                o.newton.energy_tolerance,
            ),
        );
        let loads: Vec<_> = ends
            .iter()
            .map(|e| (&e.f, &e.fixed, e.ties.as_ref().map(Transformation::g)))
            .collect();
        let steps: Vec<usize> = stages.iter().map(|s| s.steps).collect();
        Prints {
            mesh: print(model.mesh()),
            materials: print(&model.materials()),
            constraints: print(&(held, tied)),
            contacts: print(&(pairs, solver)),
            loads: print(&(loads, steps, start)),
            friction: pairs.iter().any(|p| p.friction > 0.0),
        }
    }

    /// What makes a state with these numbers useless for a solve with those of `other`; `None` when at most the loads do.
    fn differs(&self, other: &Prints) -> Option<&'static str> {
        [
            (self.mesh != other.mesh, "another mesh or another section of a preload"),
            (self.materials != other.materials, "another material"),
            (self.constraints != other.constraints, "another constraint or tie"),
            (
                self.contacts != other.contacts,
                "another contact (its surfaces, penalty, gap, friction, tolerance or search distance)",
            ),
        ]
        .into_iter()
        .find_map(|(other, what)| other.then_some(what))
    }
}

/// Where a solve begins.
pub(super) enum Begin {
    /// As without a state.
    Anew,
    /// Within or at the end of the same solve.
    Within(Box<KeptSolve>),
    /// At the end of the last load step of a solve with other loads.
    From(ContactState),
}

/// What a run took over from the state it was given.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Continued {
    /// The load steps that were finished.
    pub load_steps: usize,
    /// The iterations that were made.
    pub iterations: usize,
    /// Whether a solve started from the end of one with other loads.
    pub other_loads: bool,
}

/// Is told of every state: whether a solve ended with it, and how to get the bytes. They take time only when they are made.
pub type Sink = Box<dyn FnMut(bool, &dyn Fn() -> Vec<u8>) + Send>;

struct Kept {
    /// The solves of the state given that no solve has asked for yet, in their order.
    from: VecDeque<KeptSolve>,
    done: Vec<KeptSolve>,
    now: Option<KeptSolve>,
    continued: Option<Continued>,
    sink: Sink,
}

/// The states of the contact solves of a run in their order. Clones are the same handle. It changes no result, so any two are
/// equal.
#[derive(Clone, Default)]
pub struct Keep(Option<Arc<Mutex<Kept>>>);

impl std::fmt::Debug for Keep {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Keep({})", if self.0.is_some() { "on" } else { "off" })
    }
}

impl PartialEq for Keep {
    fn eq(&self, _: &Keep) -> bool {
        true
    }
}

/// The first bytes of a state, with the number of its form.
const FIRST: &[u8] = b"rcfd solid checkpoint 1\n";

fn bytes_of<'a>(solves: impl Iterator<Item = &'a KeptSolve>) -> Vec<u8> {
    let mut body = Vec::new();
    let mut n = 0u64;
    n.put(&mut body);
    for s in solves {
        s.put(&mut body);
        n += 1;
    }
    body[..8].copy_from_slice(&n.to_le_bytes());
    let mut out = FIRST.to_vec();
    body.len().put(&mut out);
    let sum = fnv64(&body);
    out.append(&mut body);
    sum.put(&mut out);
    out
}

/// The solves in `bytes`, or why they can not be read (D7).
fn solves_in(bytes: &[u8]) -> std::result::Result<VecDeque<KeptSolve>, String> {
    let Some(mut rest) = bytes.strip_prefix(FIRST) else {
        return Err(if FIRST.starts_with(bytes) {
            "it is not whole".to_string()
        } else {
            "it is no checkpoint of a solid run of this version".to_string()
        });
    };
    let whole = usize::get(&mut rest)
        .and_then(|n| n.checked_add(8))
        .is_some_and(|n| n == rest.len());
    if !whole {
        return Err("it is not whole".to_string());
    }
    let (mut body, mut sum) = rest.split_at(rest.len() - 8);
    if u64::get(&mut sum) != Some(fnv64(body)) {
        return Err("its checksum is wrong, so it was changed or damaged".to_string());
    }
    Vec::get(&mut body)
        .filter(|_| body.is_empty())
        .map(VecDeque::from)
        .ok_or_else(|| "its content can not be read".to_string())
}

impl Keep {
    /// A handle for a run that goes on from the state `from`, or begins anew without one, and tells `sink` its own states.
    pub fn new(from: Option<&[u8]>, sink: Sink) -> std::result::Result<Keep, String> {
        let continued = from.map(|_| Continued::default());
        Ok(Keep(Some(Arc::new(Mutex::new(Kept {
            from: from.map_or(Ok(VecDeque::new()), solves_in)?,
            done: Vec::new(),
            now: None,
            continued,
            sink,
        })))))
    }

    fn lock(&self) -> Option<MutexGuard<'_, Kept>> {
        self.0
            .as_ref()
            .map(|k| k.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The last state; `None` before the first and without a handle.
    pub fn bytes(&self) -> Option<Vec<u8>> {
        let k = self.lock()?;
        (k.now.is_some() || !k.done.is_empty()).then(|| k.bytes())
    }

    /// What the run took over; `None` for one that was given no state.
    pub fn continued(&self) -> Option<Continued> {
        self.lock()?.continued.clone()
    }

    pub(super) fn is_on(&self) -> bool {
        self.0.is_some()
    }

    /// Where the next solve of the run begins, which is about `prints`.
    pub(super) fn begin(&self, prints: &Prints) -> Result<Begin> {
        let refuse = |why: &str| {
            Err(FemError::InvalidValue {
                key: "continue",
                reason: format!("the checkpoint can not be used here: {why}"),
            })
        };
        let Some(mut k) = self.lock() else {
            return Ok(Begin::Anew);
        };
        let Some(s) = k.from.pop_front() else {
            return Ok(Begin::Anew);
        };
        if let Some(why) = s.prints.differs(prints) {
            return refuse(&format!("it is of {why}"));
        }
        let same = s.prints.loads == prints.loads;
        if !same && prints.friction {
            return refuse("it is of other loads, and with friction the result depends on the way of the loading");
        }
        // it stays in the state until the solve has told its first
        k.now = Some(s.clone());
        if same {
            let within = s.inside.as_ref().map_or(0, |i| i.newton.residuals.len());
            let continued = k.continued.get_or_insert_with(Continued::default);
            continued.load_steps += s.steps.len();
            continued.iterations += s.iterations + within;
            return Ok(Begin::Within(Box::new(s)));
        }
        let (Some(load), false) = (s.load, s.steps.is_empty()) else {
            return refuse("it is of other loads and holds no finished load step to start from");
        };
        k.continued.get_or_insert_with(Continued::default).other_loads = true;
        let tangential = s.set.normal.iter().map(|p| vec![[0.0; 3]; p.len()]).collect();
        Ok(Begin::From(ContactState {
            displacement: s.u,
            load,
            normal: s.set.normal,
            tangential,
            faces: s.set.held,
        }))
    }

    /// Takes the state of the present solve, `ended` when it is its last.
    pub(super) fn state(&self, now: KeptSolve, ended: bool) {
        let Some(mut k) = self.lock() else { return };
        let k = &mut *k;
        if ended {
            k.done.push(now);
            k.now = None;
        } else {
            k.now = Some(now);
        }
        let mut sink = std::mem::replace(&mut k.sink, Box::new(|_, _| ()));
        sink(ended, &|| k.bytes());
        k.sink = sink;
    }

    /// Takes a solve that was finished in the state given; nothing new to tell.
    pub(super) fn finished(&self, solve: KeptSolve) {
        if let Some(mut k) = self.lock() {
            k.done.push(solve);
            k.now = None;
        }
    }
}

impl Kept {
    fn bytes(&self) -> Vec<u8> {
        bytes_of(self.done.iter().chain(&self.now).chain(&self.from))
    }
}

impl ContactSet {
    /// What the set carries.
    pub(super) fn carried(&self) -> SetState {
        SetState {
            normal: self.multipliers(),
            held: self.held.borrow().clone(),
            friction: self.track_state(),
        }
    }

    /// Puts back what a set of the same pairs carried.
    pub(super) fn carry(&self, s: &SetState) {
        self.multipliers.borrow_mut().clone_from(&s.normal);
        self.held.borrow_mut().clone_from(&s.held);
        if let Some(t) = &s.friction {
            self.set_track_state(t);
        }
    }
}
