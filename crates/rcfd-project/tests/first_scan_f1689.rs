//! ADR 1773 D1 (F-1689): the first scan of a project reads no old file, so its cost does not grow with the bytes of the
//! runs, and it still reports what changes.

mod common;

use rcfd_project::{Project, Watcher};
use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

fn set_time(f: &Path, t: SystemTime) {
    let file = fs::OpenOptions::new().write(true).open(f).unwrap();
    file.set_modified(t).unwrap();
}

fn age_all(dir: &Path, t: SystemTime) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        match e.file_type().unwrap().is_dir() {
            true => age_all(&e.path(), t),
            false => set_time(&e.path(), t),
        }
    }
}

#[test]
fn r1_the_first_scan_reads_no_old_file() {
    let dir = common::scratch("f1689-r1");
    let p = Project::create(&dir.join("proj"), "r1", "0").unwrap();
    for i in 0..200 {
        fs::write(p.root().join(format!("notes/{i}.txt")), vec![b'x'; 4096]).unwrap();
    }
    age_all(p.root(), SystemTime::now() - Duration::from_secs(60));
    let mut w = Watcher::new(p.root()).unwrap();
    let t = w.token();
    assert_eq!(w.poll().unwrap(), t, "nothing changed");
    assert_eq!(w.bytes_hashed(), 0);
}

#[test]
fn r2_what_changes_after_it_is_reported_and_nothing_else() {
    let dir = common::scratch("f1689-r2");
    let p = Project::create(&dir.join("proj"), "r2", "0").unwrap();
    let at = |f: &str| p.root().join("notes").join(f);
    for f in ["same.txt", "rewritten.txt", "removed.txt"] {
        fs::write(at(f), "abcd").unwrap();
    }
    age_all(p.root(), SystemTime::now() - Duration::from_secs(60));
    // young files, whose time says nothing yet; a time a little ahead keeps `tick` young on a slow machine
    fs::write(at("tick.txt"), "abcd").unwrap();
    set_time(&at("tick.txt"), SystemTime::now() + Duration::from_secs(30));
    fs::write(at("grows-old.txt"), "abcd").unwrap();
    let mut w = Watcher::new(p.root()).unwrap();
    let t0 = w.token();

    fs::write(at("rewritten.txt"), "abce").unwrap();
    fs::remove_file(at("removed.txt")).unwrap();
    fs::write(at("made.txt"), "abcd").unwrap();
    let time = fs::metadata(at("tick.txt")).unwrap().modified().unwrap();
    fs::write(at("tick.txt"), "abce").unwrap();
    set_time(&at("tick.txt"), time);
    let t1 = w.poll().unwrap();
    assert_eq!(
        w.changes_since(t0),
        [
            "notes/made.txt",
            "notes/removed.txt",
            "notes/rewritten.txt",
            "notes/tick.txt"
        ]
    );
    // the young ones have grown old, which is no change; and one of them is rewritten after that
    std::thread::sleep(Duration::from_millis(2500));
    assert_eq!(w.poll().unwrap(), t1, "{:?}", w.changes_since(t1));
    assert_eq!(w.poll().unwrap(), t1, "{:?}", w.changes_since(t1));
    fs::write(at("grows-old.txt"), "abce").unwrap();
    w.poll().unwrap();
    assert_eq!(w.changes_since(t1), ["notes/grows-old.txt"]);
}
