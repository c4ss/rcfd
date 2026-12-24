//! ADR 1433 (F-1355) U1: lists left under a token are freed by other threads in slices, one list at a time, with a pause
//! between two slices of a list; without a token they are freed at once by the thread that leaves them.

use rcfd_core::cancel::{run, Aside, Token};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

const SLICE: usize = 4096;
const ITEMS: usize = 3 * SLICE;

type Freed = (usize, Instant, Instant, ThreadId);

/// Tells its list, when its freeing began and ended, and the thread.
struct Item(usize, Sender<Freed>);

impl Drop for Item {
    fn drop(&mut self) {
        let t0 = Instant::now();
        // long enough that two threads that free at the same time mix
        while t0.elapsed() < Duration::from_micros(1) {
            std::hint::spin_loop();
        }
        let _ = self.1.send((self.0, t0, Instant::now(), std::thread::current().id()));
    }
}

fn two_lists() -> (Vec<Aside<Vec<Item>>>, Receiver<Freed>) {
    let (tx, rx) = channel();
    let list = |l| Aside::list((0..ITEMS).map(|_| Item(l, tx.clone())).collect());
    (vec![list(0), list(1)], rx)
}

#[test]
fn u1_lists_are_freed_in_slices_one_at_a_time() {
    let me = std::thread::current().id();
    let (lists, rx) = two_lists();
    run(&Token::new(), || lists.into_iter().for_each(Aside::leave)).expect("not cancelled");
    // ends when the last item is gone
    let mut freed: Vec<Freed> = rx.iter().collect();
    freed.sort_by_key(|f| f.1);
    let all = freed.len() == 2 * ITEMS && freed.iter().all(|f| f.3 != me);
    let whole = freed.chunks(SLICE).all(|s| s.iter().all(|f| f.0 == s[0].0));
    let pause = (0..2)
        .flat_map(|l| {
            let of: Vec<&Freed> = freed.iter().filter(|f| f.0 == l).collect();
            (1..ITEMS / SLICE).map(move |k| of[k * SLICE].1.saturating_duration_since(of[k * SLICE - 1].2))
        })
        .min()
        .unwrap();
    let (lists, rx) = two_lists();
    lists.into_iter().for_each(Aside::leave);
    let here = rx.try_iter().filter(|f| f.3 == me).count() == 2 * ITEMS;
    println!(
        "U1: all freed aside: {all}; no slice mixes the lists: {whole}; the shortest pause {:.2} ms (limit 1); without a \
         token freed here: {here}",
        pause.as_secs_f64() * 1e3
    );
    assert!(all && whole && pause >= Duration::from_millis(1) && here);
}
