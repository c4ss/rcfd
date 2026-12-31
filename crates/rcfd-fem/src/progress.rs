//! What a linear solve says while it runs (F-1632, ADR 1713 D10): a conduction each step, a solve by conjugate gradients its
//! preconditioner and now and then its iteration. All of it goes to the sink that [`watching`] sets for the thread. Without
//! one nothing is made for it.

use rcfd_linalg::vecops::norm2;
use rcfd_linalg::Preconditioner;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The time between two iterations that are told.
const PAUSE: Duration = Duration::from_secs(10);

/// One thing said.
#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    /// A step of the conduction is done.
    Conduction {
        /// The step, from 1.
        step: usize,
        /// Its largest change, K.
        change: f64,
        /// Rows of the matrix.
        unknowns: usize,
        /// Entries of its factor below the diagonal.
        entries: usize,
        /// Bytes of the factor with its largest fronts.
        bytes: usize,
    },
    /// The preconditioner of a solve is now made.
    Start {
        /// Rows of the matrix.
        unknowns: usize,
    },
    /// The preconditioner is made.
    Preconditioner {
        /// The solver with it, as in the report.
        solver: String,
        /// Entries of an incomplete factor below the diagonal.
        entries: Option<usize>,
        /// The shift of an incomplete factor.
        shift: Option<f64>,
    },
    /// An iteration is done.
    Iteration {
        /// The iteration, from 1, through all restarts.
        iteration: usize,
        /// The relative residual.
        residual: f64,
        /// The solve has converged; `residual` is then the true one.
        last: bool,
    },
}

type Sink = Rc<RefCell<dyn FnMut(&Said)>>;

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

/// Does `work` and gives `sink` what the linear solves in it say on this thread.
pub fn watching<T>(sink: impl FnMut(&Said) + 'static, work: impl FnOnce() -> T) -> T {
    let sink: Sink = Rc::new(RefCell::new(sink));
    let _before = Before(SINK.with(|s| s.replace(Some(sink))));
    work()
}

pub(crate) fn say(said: impl FnOnce() -> Said) {
    if let Some(sink) = SINK.with(|s| s.borrow().clone()) {
        (sink.borrow_mut())(&said());
    }
}

/// A preconditioner that tells the iterations of the solve that applies it. The iteration only hands its residual through.
pub(crate) struct Telling<'a> {
    inner: &'a dyn Preconditioner,
    /// The norm that the residual is relative to.
    of: f64,
    /// Applied so often, the first time at the start, and when a line was last told.
    at: Mutex<(usize, Instant)>,
}

impl<'a> Telling<'a> {
    /// `before`: the iterations of the solves before this one.
    pub(crate) fn new(inner: &'a dyn Preconditioner, of: f64, before: usize) -> Self {
        Telling {
            inner,
            of,
            at: Mutex::new((before, Instant::now())),
        }
    }
}

impl Preconditioner for Telling<'_> {
    fn apply(&self, r: &[f64], z: &mut [f64]) {
        let mut at = self.at.lock().unwrap_or_else(|e| e.into_inner());
        let iteration = at.0;
        at.0 += 1;
        if iteration == 1 || at.1.elapsed() >= PAUSE {
            at.1 = Instant::now();
            say(|| Said::Iteration {
                iteration,
                residual: norm2(r) / self.of,
                last: false,
            });
        }
        self.inner.apply(r, z);
    }
}
