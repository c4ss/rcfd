//! F-1661 (ADR 1743): the state of the contact solves of a run in bytes, from which another run goes on.
//!
//! The state of a cycle of load states between two passes is that of [`cycle`].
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

/// The fields after the semicolon are not written and get their defaults: [`Added`] has them.
macro_rules! stored {
    ($t:ty { $($f:ident),* $(,)? $(; $($later:ident),*)? }) => {
        impl $crate::contact::keep::Stored for $t {
            fn put(&self, out: &mut Vec<u8>) {
                $( $crate::contact::keep::Stored::put(&self.$f, out); )*
            }
            fn get(from: &mut &[u8]) -> Option<Self> {
                Some(Self {
                    $( $f: $crate::contact::keep::Stored::get(from)?, )*
                    $($( $later: Default::default(), )*)?
                })
            }
        }
    };
}

pub mod cycle;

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

impl<A: Stored, B: Stored, C: Stored> Stored for (A, B, C) {
    fn put(&self, out: &mut Vec<u8>) {
        self.0.put(out);
        self.1.put(out);
        self.2.put(out);
    }
    fn get(from: &mut &[u8]) -> Option<(A, B, C)> {
        Some((A::get(from)?, B::get(from)?, C::get(from)?))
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
    rounding;
    other_faces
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
    again,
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
    pub(super) step_lengths: Vec<f64>,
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
    last;
    step_lengths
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
    /// The contacts without what a file of a form before the fifth does not say.
    contacts_before: u64,
}
stored!(Prints {
    mesh,
    materials,
    constraints,
    contacts,
    loads,
    friction;
    contacts_before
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
pub fn print(value: &dyn std::fmt::Debug) -> u64 {
    let mut h = Hashing(Fnv64::new());
    write!(h, "{value:?}").expect("a hash takes everything");
    h.0.finish()
}

/// The number of the contacts `pairs` with what `o` has that changes their answer.
pub fn contacts_print(pairs: &[ContactPair], o: &ContactOptions) -> u64 {
    let before = contacts_before(pairs, o);
    // the default says nothing, as with `sliding` (F-1817, ADR 1873 amendment 1)
    if o.symmetric_points {
        print(&(before, "symmetric points"))
    } else {
        before
    }
}

/// The same without `symmetric_points`, as a file of form 3 or 4 has it.
fn contacts_before(pairs: &[ContactPair], o: &ContactOptions) -> u64 {
    // the default says nothing, as before there was a choice, so that a state of a program before F-1681 fits
    let sliding = o
        .small_sliding
        .then_some("small sliding, covered parts, smooth normals");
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
    match sliding {
        Some(small) => print(&(pairs, solver, small)),
        None => print(&(pairs, solver)),
    }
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
        let loads: Vec<_> = ends
            .iter()
            .map(|e| (&e.f, &e.fixed, e.ties.as_ref().map(Transformation::g)))
            .collect();
        let steps: Vec<_> = stages.iter().map(|s| (s.steps, &s.hold)).collect();
        Prints {
            mesh: print(model.mesh()),
            materials: print(&model.materials()),
            constraints: print(&(held, tied)),
            contacts: contacts_print(pairs, o),
            contacts_before: contacts_before(pairs, o),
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
                "another contact (its surfaces, penalty, gap, friction, tolerance, search distance, `sliding` or `symmetric_points`)",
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
}

/// What a run took over from the state it was given.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Continued {
    /// The load steps that were finished.
    pub load_steps: usize,
    /// The iterations that were made.
    pub iterations: usize,
    /// What the state does not tell, so that it could not be compared.
    pub warning: Option<&'static str>,
}

/// Is told of every state: whether a solve ended with it, and how to get the bytes. They take time only when they are made.
pub type Sink = Box<dyn FnMut(bool, &dyn Fn() -> Vec<u8>) + Send>;

struct Kept {
    /// Why the state given is none for these solves, for the first of them.
    useless: Option<&'static str>,
    /// Whether the state given is of a form that does not tell `symmetric_points`.
    of_before: bool,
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

/// What a state of form 4 has beside that of form 3, for one solve (F-1681, ADR 1765 amendment 3).
struct Added {
    /// [`NewtonSolve::other_faces`] of every solve in order.
    other_faces: Vec<Option<(usize, f64)>>,
    /// [`InNewton::step_lengths`] of the solve that was not at its end.
    step_lengths: Vec<f64>,
}
stored!(Added {
    other_faces,
    step_lengths
});

impl KeptSolve {
    fn added(&self) -> Added {
        let inside = self.inside.iter().flat_map(|i| &i.solves);
        let solves = self.steps.iter().flat_map(|s| &s.solves).chain(inside);
        Added {
            other_faces: solves.map(|s| s.other_faces).collect(),
            step_lengths: self
                .inside
                .as_ref()
                .map_or(Vec::new(), |i| i.newton.step_lengths.clone()),
        }
    }

    /// Puts back what [`KeptSolve::added`] gave; `None` where the numbers do not fit.
    fn add(&mut self, added: Added) -> Option<()> {
        let mut faces = added.other_faces.into_iter();
        for step in &mut self.steps {
            for solve in &mut Arc::make_mut(step).solves {
                solve.other_faces = faces.next()?;
            }
        }
        if let Some(i) = &mut self.inside {
            for solve in &mut i.solves {
                solve.other_faces = faces.next()?;
            }
            i.newton.step_lengths = added.step_lengths;
        }
        faces.next().is_none().then_some(())
    }
}

/// The first bytes of a state, with the number of its form.
const FIRST: &[u8] = b"rcfd solid checkpoint 5\n";
/// Those of form 4, which is read as well: it has the same content, but its [`Prints`] do not tell `symmetric_points`.
const FOURTH: &[u8] = b"rcfd solid checkpoint 4\n";
/// Those of form 3, which is read as well: it ends where [`Added`] begins.
const BEFORE: &[u8] = b"rcfd solid checkpoint 3\n";

/// Whether `bytes` are of a form that does not tell `symmetric_points`.
fn of_before(bytes: &[u8]) -> bool {
    bytes.starts_with(FOURTH) || bytes.starts_with(BEFORE)
}

fn bytes_of<'a>(solves: impl Iterator<Item = &'a KeptSolve>) -> Vec<u8> {
    let mut body = Vec::new();
    let mut added = Vec::new();
    let mut n = 0u64;
    n.put(&mut body);
    for s in solves {
        s.put(&mut body);
        added.push(s.added());
        n += 1;
    }
    body[..8].copy_from_slice(&n.to_le_bytes());
    added.put(&mut body);
    framed(FIRST, body)
}

/// `body` after the line `first` and its length, and before its checksum.
fn framed(first: &[u8], mut body: Vec<u8>) -> Vec<u8> {
    let mut out = first.to_vec();
    body.len().put(&mut out);
    let sum = fnv64(&body);
    out.append(&mut body);
    sum.put(&mut out);
    out
}

/// The body in `rest`, which follows the first line of a file, or why it can not be used (D7).
fn body_of(mut rest: &[u8]) -> std::result::Result<&[u8], String> {
    let whole = usize::get(&mut rest)
        .and_then(|n| n.checked_add(8))
        .is_some_and(|n| n == rest.len());
    if !whole {
        return Err("it is not whole".to_string());
    }
    let (body, mut sum) = rest.split_at(rest.len() - 8);
    if u64::get(&mut sum) != Some(fnv64(body)) {
        return Err("its checksum is wrong, so it was changed or damaged".to_string());
    }
    Ok(body)
}

/// The solves in `bytes`, or why they can not be read (D7).
fn solves_in(bytes: &[u8]) -> std::result::Result<VecDeque<KeptSolve>, String> {
    let before = bytes.strip_prefix(BEFORE);
    let Some(rest) = bytes.strip_prefix(FIRST).or(bytes.strip_prefix(FOURTH)).or(before) else {
        return Err(if FIRST.starts_with(bytes) {
            "it is not whole".to_string()
        } else if bytes.starts_with(b"rcfd solid checkpoint ") {
            "it is no checkpoint of a solid run that this version reads, but of a much older or a newer one: go on with the program \
             that wrote it, or start the case anew without it"
                .to_string()
        } else {
            "it is no checkpoint of a solid run of this version".to_string()
        });
    };
    let mut body = body_of(rest)?;
    let mut read = || {
        let mut solves: Vec<KeptSolve> = Vec::get(&mut body)?;
        if before.is_none() {
            let added: Vec<Added> = Vec::get(&mut body)?;
            if added.len() != solves.len() {
                return None;
            }
            solves.iter_mut().zip(added).try_for_each(|(s, a)| s.add(a))?;
        }
        body.is_empty().then(|| VecDeque::from(solves))
    };
    read().ok_or_else(|| "its content can not be read".to_string())
}

impl Keep {
    /// A handle for a run that goes on from the state `from`, or begins anew without one, and tells `sink` its own states.
    pub fn new(from: Option<&[u8]>, sink: Sink) -> std::result::Result<Keep, String> {
        let continued = from.map(|_| Continued::default());
        Ok(Keep(Some(Arc::new(Mutex::new(Kept {
            useless: from
                .is_some_and(|b| b.starts_with(cycle::FIRST))
                .then_some("it is of a cycle of load states ([fatigue.states]), and this case is none"),
            of_before: from.is_some_and(of_before),
            from: match from {
                Some(b) if !b.starts_with(cycle::FIRST) => solves_in(b)?,
                _ => VecDeque::new(),
            },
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
        if let Some(why) = k.useless {
            return refuse(why);
        }
        let Some(mut s) = k.from.pop_front() else {
            return Ok(Begin::Anew);
        };
        if k.of_before && s.prints.contacts == prints.contacts_before {
            s.prints.contacts = prints.contacts;
        }
        if let Some(why) = s.prints.differs(prints) {
            return refuse(&format!("it is of {why}"));
        }
        if s.prints.loads != prints.loads {
            return refuse(if prints.friction {
                "it is of other loads, and with friction the result depends on the way of the loading"
            } else {
                "it is of other loads or another number of load steps, and from there the solve can end in another state of \
                 equilibrium (ADR 1752); loads given as states of one case ([fatigue.states]) share the work on the bodies"
            });
        }
        // it stays in the state until the solve has told its first
        k.now = Some(s.clone());
        let within = s.inside.as_ref().map_or(0, |i| i.newton.residuals.len());
        let continued = k.continued.get_or_insert_with(Continued::default);
        continued.load_steps += s.steps.len();
        continued.iterations += s.iterations + within;
        if k.of_before {
            k.continued.get_or_insert_with(Continued::default).warning = Some(
                "the checkpoint is of an older version and does not tell contact_solver.symmetric_points: it was taken without \
                 comparing it. With another choice than in the run before, the result belongs to neither",
            );
        }
        Ok(Begin::Within(Box::new(s)))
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
