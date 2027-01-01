//! What a contact solve of the linear body says while it runs (F-1639, ADR 1720 D4): every iteration goes to the sink that
//! [`watching`] sets for the thread. Without one nothing is made for it.

use super::*;
use std::rc::Rc;

/// A contactor point that changed from one iteration to the next.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// The contact pair, by its index.
    pub pair: usize,
    /// The place of the point in the undeformed model, m.
    pub place: Vec3,
    /// The nodes of the point: the contactor node, or those of the face of a Gauss point.
    pub nodes: Vec<usize>,
    /// What changed.
    pub what: Changed,
}

/// What changed at a contactor point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Changed {
    /// The target face opposite, or whether there is one.
    Face,
    /// It closed.
    Closed,
    /// It opened.
    Opened,
}

/// One iteration of a contact solve, before its correction.
#[derive(Debug)]
pub struct Iteration<'a> {
    /// The load step from 1, and their number.
    pub step: (usize, usize),
    /// The updates of the multipliers made in this step.
    pub augmentation: usize,
    /// The corrections made in this solve.
    pub iteration: usize,
    /// The relative residual.
    pub residual: f64,
    /// The points that changed since the iteration before; empty at the first.
    pub changes: &'a [Change],
    /// The displacement at every equation of the model.
    pub displacement: &'a [f64],
}

type Sink = Rc<RefCell<dyn FnMut(&Iteration)>>;

thread_local! {
    static SINK: RefCell<Option<Sink>> = const { RefCell::new(None) };
}

/// Puts the sink before back, also when the work unwinds.
struct Before(Option<Sink>);

impl Drop for Before {
    fn drop(&mut self) {
        SINK.with(|s| *s.borrow_mut() = self.0.take());
    }
}

/// Does `work` and gives `sink` every iteration of the contact solves in it on this thread.
pub fn watching<T>(sink: impl FnMut(&Iteration) + 'static, work: impl FnOnce() -> T) -> T {
    let sink: Sink = Rc::new(RefCell::new(sink));
    let _before = Before(SINK.with(|s| s.replace(Some(sink))));
    work()
}

pub(super) fn say(iteration: &Iteration) {
    if let Some(sink) = SINK.with(|s| s.borrow().clone()) {
        (sink.borrow_mut())(iteration);
    }
}

type Notes = Rc<RefCell<dyn FnMut(&str)>>;

thread_local! {
    static NOTES: RefCell<Option<Notes>> = const { RefCell::new(None) };
}

/// Puts the sink of the notes before back, also when the work unwinds.
struct NotesBefore(Option<Notes>);

impl Drop for NotesBefore {
    fn drop(&mut self) {
        NOTES.with(|s| *s.borrow_mut() = self.0.take());
    }
}

/// Does `work` and gives `sink` what the contact solves in it say between their iterations (F-1643, ADR 1724 D7).
pub fn noting<T>(sink: impl FnMut(&str) + 'static, work: impl FnOnce() -> T) -> T {
    let sink: Notes = Rc::new(RefCell::new(sink));
    let _before = NotesBefore(NOTES.with(|s| s.replace(Some(sink))));
    work()
}

pub(super) fn note(text: &str) {
    if let Some(sink) = NOTES.with(|s| s.borrow().clone()) {
        (sink.borrow_mut())(text);
    }
}

/// Whether a solve rests at its rounding: each of its last residuals, as (relative, as a force), is at most `most` and no more
/// than rounding can leave, `bound`. A solve that is stuck above that has not ended, however still it stands (ADR 1814 D5).
pub(super) fn at_rounding(mut last: impl Iterator<Item = (f64, f64)>, most: f64, bound: f64) -> bool {
    last.all(|(relative, force)| relative <= most && force <= bound)
}

/// Whether a solve goes round (F-1758, ADR 1814): contact points open and close while the residual does not fall.
#[derive(Default)]
pub(super) struct Turns(usize);

impl Turns {
    /// So many iterations in a row make a round.
    const ROUND: usize = 5;

    /// Takes in the last of the `residuals`, with whether points `changed` in that iteration. True once, when the round is full.
    pub(super) fn rounds(&mut self, residuals: &[f64], changed: bool) -> bool {
        let Some((last, before)) = residuals.split_last() else {
            return false;
        };
        let best = before.iter().copied().fold(f64::INFINITY, f64::min);
        self.0 = if changed && *last > 0.5 * best { self.0 + 1 } else { 0 };
        self.0 == Turns::ROUND
    }
}

/// The most nodes that a message lists.
pub(super) const SHOWN: usize = 20;

/// What to do about a contact solve that does not end (F-1681, ADR 1765).
pub(super) const ADVICE: &str = ". Try more load steps (`steps`, 10 for example; they divide the tightening of a preload \
     too), and look at the two surfaces at the place of the largest pressure: a facet that stands out, or a slope under an \
     edge, puts the load on a few points";

/// The changes by pair, for a message: the number of points and up to 5 of their places.
pub(super) fn told(changes: &[Change]) -> String {
    if changes.is_empty() {
        return "; no contactor point changed in the last iteration".to_string();
    }
    let mut pairs: BTreeMap<usize, Vec<Vec3>> = BTreeMap::new();
    for c in changes {
        pairs.entry(c.pair).or_default().push(c.place);
    }
    let mut out = "; still changing in the last iteration".to_string();
    for (k, places) in pairs {
        let at: Vec<String> = places
            .iter()
            .take(5)
            .map(|x| format!("({:.6}, {:.6}, {:.6})", x[0], x[1], x[2]))
            .collect();
        let more = if places.len() > at.len() { " and others" } else { "" };
        out += &format!(
            "; pair {k}: {} contactor points (face opposite, open or closed), at {} m{more}",
            places.len(),
            at.join(", ")
        );
    }
    out
}

#[cfg(test)]
mod tests {
    //! F-1758 (ADR 1814), T: when the log speaks of the second try.
    use super::{at_rounding, Turns};

    /// The iterations at which it speaks, for residuals with or without a change of the contact.
    fn said(residuals: &[f64], changed: impl Fn(usize) -> bool) -> Vec<usize> {
        let mut t = Turns::default();
        let at = |k: &usize| t.rounds(&residuals[..=*k], changed(*k));
        (0..residuals.len()).filter(at).collect()
    }

    #[test]
    fn e_a_solve_that_is_stuck_is_not_at_its_rounding() {
        // the residual relative to 1e5 N, the limit 1e-10 and then the loose one of 1e-8, rounding leaves 1e-7 N
        let ends = |r: [f64; 3], most: f64| at_rounding(r.into_iter().map(|r| (r, r * 1e5)), most, 1e-7);
        for most in [1e-10, 1e-8] {
            assert!(ends([5e-13, 4e-13, 5e-13], most), "at rounding");
            assert!(!ends([0.98; 3], most), "goes round");
            assert!(!ends([5e-9; 3], most), "stuck below the loose limit, above rounding");
            assert!(!ends([5e-11; 3], most), "stuck below the limit, above rounding");
            assert!(!ends([5e-11, 5e-13, 5e-13], most), "only two there");
            assert!(!ends([f64::NAN; 3], most), "no number");
        }
        // and where rounding would allow more than the limit, the limit holds
        assert!(!at_rounding([(5e-7, 5e-2); 3].into_iter(), 1e-8, 1.0));
    }

    #[test]
    fn t_a_solve_that_goes_round_says_so_once() {
        let round = [1.0, 0.56, 0.085, 0.91, 0.86, 0.97, 0.52, 0.96, 0.52, 0.98, 0.77, 0.98];
        assert_eq!(said(&round, |k| k > 0), [7]);
        let falls: Vec<f64> = (0..12).map(|k| 0.4f64.powi(k)).collect();
        assert!(said(&falls, |k| k > 0).is_empty(), "the residual falls");
        assert!(said(&round, |_| false).is_empty(), "no point changes");
        assert!(
            said(&round, |k| k % 4 != 0).is_empty(),
            "the contact comes to rest in between"
        );
    }
}
