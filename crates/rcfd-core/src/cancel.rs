//! Cancelling a request while its work runs (F-1281, ADR 1370).
//!
//! A server that can be asked to cancel a request gives it a [`Token`] and does the work in [`run`]. Long work calls
//! [`point`] now and then, which ends the work when the token was cancelled. Code that is about to change something that
//! outlives the request calls [`begin_write`] first, the point of no return: after it a cancel has no effect. Both are
//! one step of one atomic value, so a request is either cancelled with nothing written or written and answered.
//!
//! Work that writes as it goes and can end early in order, as a run between two steps, calls [`by_steps`] instead and
//! looks at [`asked`] (F-1304, ADR 1434): a cancel then unwinds nothing, the work ends by itself with its files written,
//! and the request gets no answer.
//!
//! Work whose steps take long calls [`by_long_steps`]: where the one who stops can do it again ([`Token::stops_twice`]) it
//! is work by steps, and the second stop, [`Token::cancel_now`], unwinds it after all (F-1812, ADR 1868).
//!
//! Without a token on the thread, which is every program but those servers, all of this does nothing.

use std::any::Any;
use std::cell::RefCell;
use std::ops::{Deref, DerefMut};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const OPEN: u8 = 0;
const CANCELLED: u8 = 1;
const BEGUN: u8 = 2;
const BY_STEPS: u8 = 3;
const ENDING: u8 = 4;
/// Asked to end, and writing its files.
const ENDING_BEGUN: u8 = 5;
/// Loops look at the token at every step whose number has these bits zero.
const EVERY: usize = 0xFFF;

#[derive(Debug, Default)]
struct Shared {
    state: AtomicU8,
    /// When the cancel took effect.
    at: OnceLock<Instant>,
    /// Whether a second stop can come.
    twice: AtomicBool,
    /// Whether the work by steps is one that a second stop ends at once.
    long: AtomicBool,
}

/// The state of one request: open, cancelled, or begun to write. Clones are the same token.
#[derive(Debug, Clone, Default)]
pub struct Token(Arc<Shared>);

impl Token {
    /// An open token.
    pub fn new() -> Self {
        Self::default()
    }

    fn step(&self, to: u8) -> bool {
        self.change(OPEN, to)
    }

    fn change(&self, from: u8, to: u8) -> bool {
        self.0
            .state
            .compare_exchange(from, to, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    /// Cancel the request; true when this call did it, false when it was cancelled before or has begun to write.
    pub fn cancel(&self) -> bool {
        let now = Instant::now();
        // the state goes from open to by steps and never back, so one of the two changes finds it
        let done = self.step(CANCELLED) || self.change(BY_STEPS, ENDING);
        if done {
            let _ = self.0.at.set(now);
        }
        done
    }

    /// The point of no return; false when the request was cancelled before it. Work by steps that was asked to end goes
    /// on writing and gets no answer all the same.
    pub fn begin_write(&self) -> bool {
        self.step(BEGUN) || self.change(BY_STEPS, BEGUN) || self.change(ENDING, ENDING_BEGUN) || !self.is_cancelled()
    }

    /// The same token, for one who can stop a second time by [`Token::cancel_now`].
    pub fn stops_twice(self) -> Token {
        self.0.twice.store(true, Ordering::SeqCst);
        self
    }

    /// Whether the work ends after a long step and a second stop would end it at once.
    pub fn takes_second_stop(&self) -> bool {
        self.0.long.load(Ordering::SeqCst) && self.0.state.load(Ordering::SeqCst) == ENDING
    }

    /// The second stop: ends work by long steps at its next look, unless it has begun to write. True when it did.
    pub fn cancel_now(&self) -> bool {
        self.0.long.load(Ordering::SeqCst) && self.change(ENDING, CANCELLED)
    }

    /// Whether work by steps was asked to end.
    pub fn is_ending(&self) -> bool {
        matches!(self.0.state.load(Ordering::SeqCst), ENDING | ENDING_BEGUN)
    }

    /// Whether the cancel took effect and ends the work at its next look.
    pub fn is_cancelled(&self) -> bool {
        self.0.state.load(Ordering::SeqCst) == CANCELLED
    }

    /// The time since the cancel took effect.
    pub fn since_cancel(&self) -> Option<Duration> {
        self.0.at.get().map(Instant::elapsed)
    }

    /// Whether `other` is this token.
    pub fn same(&self, other: &Token) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// What the unwinding of a cancelled request carries.
struct Stop;

thread_local! {
    static CURRENT: RefCell<Option<Token>> = const { RefCell::new(None) };
}

fn with_current<T>(f: impl FnOnce(&Token) -> T) -> Option<T> {
    CURRENT.with(|c| c.borrow().as_ref().map(f))
}

fn stop() {
    // in a destructor of a thread that unwinds already, a second unwinding would end the process
    if !std::thread::panicking() {
        // no panic hook, so nothing is printed; the destructors run (ADR 1370 D3)
        resume_unwind(Box::new(Stop))
    }
}

/// Do the work of a request under `token`: its result, or `None` when it was cancelled. A panic of the work goes on,
/// also when a cancel came before it.
pub fn run<T>(token: &Token, work: impl FnOnce() -> T) -> Option<T> {
    let before = CURRENT.with(|c| c.replace(Some(token.clone())));
    let r = catch_unwind(AssertUnwindSafe(work));
    CURRENT.with(|c| *c.borrow_mut() = before);
    match r {
        // the last step: from here a cancel is one that comes after the answer
        Ok(v) => (token.begin_write() && !token.is_ending()).then_some(v),
        Err(e) if is_stop(&*e) => None,
        Err(e) => resume_unwind(e),
    }
}

fn is_stop(e: &(dyn Any + Send)) -> bool {
    e.is::<Stop>()
}

/// The token of this thread's request, for the worker threads of its work: they may leave their loops when it was
/// cancelled, and the request's thread then ends the work at its next [`point`].
pub fn current() -> Option<Token> {
    with_current(Token::clone)
}

/// End the work here when the request of this thread was cancelled.
#[inline]
pub fn point() {
    if with_current(Token::is_cancelled) == Some(true) {
        stop();
    }
}

/// [`point`] at every 4096th step of a loop: `i` is the step's number.
#[inline]
pub fn step(i: usize) {
    if i & EVERY == 0 {
        point();
    }
}

/// The point of no return of this thread's request, called before the first change that outlives it. Ends the work when
/// the request was cancelled before it; after it a cancel has no effect.
pub fn begin_write() {
    if with_current(Token::begin_write) == Some(false) {
        stop();
    }
}

/// From here to [`begin_write`] this thread's request writes as it goes and can end between two steps: a cancel makes
/// [`asked`] true and takes the answer away, and no look ends the work. Ends the work when the request was cancelled
/// before.
pub fn by_steps() {
    with_current(|t| t.step(BY_STEPS));
    point();
}

/// [`by_steps`] for work whose steps take long, where a second stop can come; nothing for any other token, so that its
/// cancel ends the work at once.
pub fn by_long_steps() {
    let twice = with_current(|t| {
        let twice = t.0.twice.load(Ordering::SeqCst);
        if twice {
            t.0.long.store(true, Ordering::SeqCst);
        }
        twice
    });
    if twice == Some(true) {
        by_steps();
    }
}

/// Whether the request of this thread, which works [`by_steps`], was cancelled and shall end at its next step.
pub fn asked() -> bool {
    with_current(Token::is_ending) == Some(true)
}

/// A large collection of small allocations. When it is dropped by the unwinding of a cancelled request, a thread of its
/// own frees it and the request's thread goes on (ADR 1370 amendment 1); else it is dropped as usual.
/// A list of many small allocations is freed in slices, so that the threads that go on get at the allocator between them.
#[derive(Debug)]
pub struct Aside<T: Send + 'static>(Option<T>, fn(T));

impl<T: Send + 'static> Aside<T> {
    /// Hold `value`, which is freed in one go.
    pub fn new(value: T) -> Self {
        Aside::freed_by(value, drop)
    }

    /// Hold a list, whose items are freed in slices ([`free_in_slices`]).
    pub fn list(value: T) -> Self
    where
        T: IntoIterator,
    {
        Aside::freed_by(value, |v| free_in_slices(v))
    }

    /// Hold `value`, which `free` frees when that happens on a thread of its own.
    pub fn freed_by(value: T, free: fn(T)) -> Self {
        Aside(Some(value), free)
    }

    /// The value, no longer held.
    pub fn take(mut self) -> T {
        self.0.take().expect("held until taken")
    }

    /// The normal end of the value's use: under a token a thread of its own frees it, because a cancel that comes
    /// meanwhile would wait for the freeing (ADR 1384 D3); without a token it is dropped here.
    pub fn leave(mut self) {
        if with_current(|_| ()).is_some() {
            if let Some(v) = self.0.take() {
                free_aside(v, self.1);
            }
        }
    }
}

/// Free `value` on a thread of its own. A thread that cannot be started drops its closure, and the value with it, here.
fn free_aside<T: Send + 'static>(value: T, free: fn(T)) {
    let _ = std::thread::Builder::new().spawn(move || free(value));
}

/// The items a slice of [`free_in_slices`] has.
const SLICE: usize = 4096;
/// The time between two slices.
const PAUSE: Duration = Duration::from_millis(1);

/// Drop the items of a list in slices with a pause after each, one thread of the process at a time. An allocator may
/// keep one lock for all blocks of a thread's lists (glibc does); freeing millions in one go, from several threads,
/// then holds up the thread that goes on for most of a second (ADR 1433 D2).
pub fn free_in_slices(list: impl IntoIterator) {
    static ONE: Mutex<()> = Mutex::new(());
    let mut items = list.into_iter();
    loop {
        let slice = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let n = items.by_ref().take(SLICE).count();
        drop(slice);
        if n < SLICE {
            return;
        }
        std::thread::sleep(PAUSE);
    }
}

impl<T: Send + 'static> Deref for Aside<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.0.as_ref().expect("held until taken")
    }
}

impl<T: Send + 'static> DerefMut for Aside<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.0.as_mut().expect("held until taken")
    }
}

impl<T: Send + 'static> Drop for Aside<T> {
    fn drop(&mut self) {
        if with_current(Token::is_cancelled) == Some(true) {
            if let Some(v) = self.0.take() {
                free_aside(v, self.1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{mpsc, Barrier};
    use std::thread::ThreadId;

    /// ADR 1370 U1: of a cancel and a point of no return at the same instant exactly one wins.
    #[test]
    fn u1_a_cancel_and_a_write_never_both_win() {
        let n = 10_000;
        let tokens: Vec<Token> = (0..n).map(|_| Token::new()).collect();
        let gate = Barrier::new(2);
        let (cancelled, begun): (Vec<bool>, Vec<bool>) = std::thread::scope(|s| {
            let c = s.spawn(|| {
                let one = |(i, t): (usize, &Token)| {
                    gate.wait();
                    // the lead of either side is swept, so that both win some
                    (0..i % 64).for_each(|_| std::hint::spin_loop());
                    t.cancel()
                };
                tokens.iter().enumerate().map(one).collect()
            });
            let one = |(i, t): (usize, &Token)| {
                gate.wait();
                (0..64 - i % 64).for_each(|_| std::hint::spin_loop());
                run(t, begin_write).is_some()
            };
            let b = tokens.iter().enumerate().map(one).collect();
            (c.join().unwrap(), b)
        });
        let one = cancelled.iter().zip(&begun).filter(|(c, b)| *c != *b).count();
        let (c, b) = (
            cancelled.iter().filter(|x| **x).count(),
            begun.iter().filter(|x| **x).count(),
        );
        let met = one == n && c > 0 && b > 0;
        println!(
            "U1: exactly one won in {one} of {n} (limit all); the cancel {c}, the write {b} (limit 1 each): {}",
            if met { "met" } else { "MISSED" }
        );
        assert!(met);
    }

    struct Tell(mpsc::Sender<ThreadId>);
    impl Drop for Tell {
        fn drop(&mut self) {
            let _ = self.0.send(std::thread::current().id());
        }
    }

    /// ADR 1370 U2: held memory is freed by another thread under a cancel, by the same one without.
    #[test]
    fn u2_a_cancel_frees_held_memory_aside() {
        let me = std::thread::current().id();
        let (tx, rx) = mpsc::channel();
        let (open, cancelled) = (Token::new(), Token::new());
        let held = |t: &Token| {
            let tell = Tell(tx.clone());
            run(t, || {
                let _held = Aside::new(tell);
                t.cancel_if_named(&cancelled);
                point();
            })
        };
        let plain = held(&open).is_some() && rx.recv().unwrap() == me;
        let aside = held(&cancelled).is_none() && rx.recv().unwrap() != me;
        println!(
            "U2: without a cancel freed here: {plain}; with one freed aside: {aside}: {}",
            if plain && aside { "met" } else { "MISSED" }
        );
        assert!(plain && aside);
    }

    /// ADR 1384 A5: a value left at its normal end is freed by another thread under a token, by this one without.
    #[test]
    fn a5_a_left_value_is_freed_aside_only_under_a_token() {
        let me = std::thread::current().id();
        let (tx, rx) = mpsc::channel();
        let held = Aside::new(Tell(tx.clone()));
        let aside = run(&Token::new(), || held.leave()).is_some() && rx.recv().unwrap() != me;
        Aside::new(Tell(tx)).leave();
        let here = rx.recv().unwrap() == me;
        println!("A5: under a token freed aside: {aside}; without one here: {here}");
        assert!(aside && here);
    }

    /// ADR 1384 A8, a timing: the cost of one look.
    #[test]
    #[ignore = "ADR 1384 A8, a record: a timing"]
    fn a8_the_time_of_a_look() {
        let time = || {
            let t0 = Instant::now();
            for _ in 0..10_000_000 {
                std::hint::black_box(point)();
            }
            t0.elapsed().as_secs_f64() / 1e7 * 1e9
        };
        let without = time();
        let with = run(&Token::new(), time).unwrap();
        println!("A8: one look takes {with:.2} ns under a token and {without:.2} ns without");
    }

    impl Token {
        fn cancel_if_named(&self, other: &Token) {
            if self.same(other) {
                self.cancel();
            }
        }
    }

    /// ADR 1434 U1: work by steps is asked to end, not unwound, and gets no answer.
    #[test]
    fn u1_work_by_steps_ends_by_itself_without_an_answer() {
        let t = Token::new();
        let mut went_on = false;
        let r = run(&t, || {
            by_steps();
            let before = asked();
            let took = t.cancel();
            point();
            went_on = !before && took && asked() && !t.cancel();
            // the files of the end are still written
            begin_write();
            point();
        });
        assert!(r.is_none() && went_on && t.since_cancel().is_some());
        // once the write has begun a cancel has no effect
        let t = Token::new();
        let r = run(&t, || {
            by_steps();
            begin_write();
            (t.cancel(), asked())
        });
        assert_eq!(r, Some((false, false)));
        // a cancel that came before ends the work there
        let t = Token::new();
        let mut reached = false;
        let r = run(&t, || {
            t.cancel();
            by_steps();
            reached = true;
        });
        assert!(r.is_none() && !reached);
        by_steps();
        assert!(!asked());
    }

    #[test]
    fn a_point_in_a_destructor_does_not_unwind_twice() {
        struct Late;
        impl Drop for Late {
            fn drop(&mut self) {
                point();
                begin_write();
            }
        }
        let t = Token::new();
        let r = run(&t, || {
            let _late = Late;
            t.cancel();
            point();
        });
        assert!(r.is_none());
    }

    #[test]
    fn a_swallowed_stop_still_ends_the_request_and_never_writes() {
        let t = Token::new();
        let mut wrote = false;
        let r = run(&t, || {
            t.cancel();
            let swallowed = catch_unwind(point).is_err();
            let refused = catch_unwind(AssertUnwindSafe(|| {
                begin_write();
                wrote = true;
            }))
            .is_err();
            (swallowed, refused)
        });
        assert!(r.is_none() && !wrote);
        // after the point of no return a cancel does nothing, and without a token nothing stops
        let t = Token::new();
        assert_eq!(
            run(&t, || {
                begin_write();
                let c = t.cancel();
                point();
                c
            }),
            Some(false)
        );
        point();
        begin_write();
    }
}
