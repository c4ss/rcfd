//! A line for work that takes long without a word (F-1813, ADR 1869): a run that is silent for many seconds looks as if it hung.

use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::Duration;

/// How long the checks before the first step may take without a line.
pub const WAIT: Duration = Duration::from_secs(2);

/// Does `work` on this thread and calls `tell` once from another one if it is not done after `wait`.
pub fn tell_if_slow<R>(wait: Duration, tell: impl FnOnce() + Send, work: impl FnOnce() -> R) -> R {
    std::thread::scope(|s| {
        let (done, waiting) = channel::<()>();
        s.spawn(move || {
            if waiting.recv_timeout(wait) == Err(RecvTimeoutError::Timeout) {
                tell();
            }
        });
        let result = work();
        // the end of the channel wakes the other thread, also when `work` panics
        drop(done);
        result
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn l1_only_work_that_outlasts_the_wait_is_announced_and_once() {
        let told = AtomicUsize::new(0);
        let tell = || {
            told.fetch_add(1, Ordering::SeqCst);
        };
        // quick work against a wait that no slow machine reaches
        assert_eq!(tell_if_slow(Duration::from_secs(600), tell, || 7), 7);
        assert_eq!(told.load(Ordering::SeqCst), 0, "quick work");
        let work = || {
            // ends only after the line, so the test does not depend on the speed of the machine
            while told.load(Ordering::SeqCst) == 0 {
                std::thread::sleep(Duration::from_millis(1));
            }
            8
        };
        assert_eq!(tell_if_slow(Duration::from_millis(5), tell, work), 8);
        assert_eq!(told.load(Ordering::SeqCst), 1, "slow work");
    }
}
