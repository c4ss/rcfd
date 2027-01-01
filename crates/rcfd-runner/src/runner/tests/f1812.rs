//! F-1812 (ADR 1868) check G: a cancelled solver that said it ends after a long step is not killed when the grace has passed,
//! and is after a second cancel; one that said nothing is killed after the first.

use super::*;

/// The kills after the first and after the second cancel of a run whose solver has said `line`.
fn kills(tag: &str, line: &str) -> [usize; 2] {
    let (dir, fs, id) = adopted(tag);
    HELD.with(|h| h.set(Some(true)));
    KILLED.with(|k| k.borrow_mut().clear());
    let out = fs.run_dir(&id).join(extra::SOLVER_STREAM);
    std::fs::write(&out, format!("{line}\n")).unwrap();
    std::fs::write(fs.run_dir(&id).join(extra::CANCEL), b"").unwrap();
    let mut r = runner(fs.clone());
    r.cfg.cancel_grace_ms = 0;
    r.cfg.adopt_probe_ms = 60_000;
    r.probe = scripted;
    r.held = held_or_scripted;
    r.kill = recorded_kill;
    r.scan();
    let killed = || KILLED.with(|k| k.borrow().len());
    let mut ticks = || {
        for _ in 0..3 {
            r.tick_active();
            std::thread::sleep(Duration::from_millis(5));
        }
        killed()
    };
    let first = ticks();
    std::fs::write(fs.run_dir(&id).join(extra::CANCEL), b"again\n").unwrap();
    let second = ticks();
    let _ = std::fs::remove_dir_all(&dir);
    [first, second]
}

#[test]
fn g_a_solver_that_ends_after_its_pass_gets_the_time() {
    let waits = kills(
        "f1812-waits",
        r#"{"event": "stopping", "seq": 1, "after": "the pass in hand"}"#,
    );
    let silent = kills("f1812-silent", r#"{"event": "solve", "seq": 1, "note": "a line"}"#);
    println!(
        "G kills after the first and the second cancel: {waits:?} with the word of the solver, {silent:?} without"
    );
    assert_eq!(waits, [0, 1]);
    assert_eq!(silent, [1, 1]);
}

/// The second request of a client writes into the file of the first.
#[test]
fn g_a_second_cancel_is_told_from_the_first() {
    let (dir, fs, id) = adopted("f1812-client");
    let client = crate::client::Client::new(&dir, "no-runner");
    let file = fs.run_dir(&id).join(extra::CANCEL);
    client.cancel(&id).unwrap();
    let first = std::fs::read(&file).unwrap();
    client.cancel(&id).unwrap();
    let second = std::fs::read(&file).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(first.is_empty() && !second.is_empty(), "{first:?} {second:?}");
}
