// ADR 1907: the record of this file, the primary ADR of its tests.
//! F-1851 (ADR 1907), rows P1 and B1 through the program: `rcfd run --continue-from` names a changed setting once on its error
//! stream and once as a status event, and the words change no byte of its results.

#[path = "../../rcfd-api/tests/f1317/mod.rs"]
mod f1317;

use rcfd_io::container::Container;
use serde_json::Value;
use std::path::Path;
use std::process::Command;

/// Runs `args` for 6 iterations with `--out <dir>/<out>`: its error stream and its status events.
fn run(dir: &Path, out: &str, args: &[&str]) -> (String, Vec<Value>) {
    let [folder, status] = [out.to_string(), format!("{out}.jsonl")].map(|n| dir.join(n));
    let o = Command::new(env!("CARGO_BIN_EXE_rcfd"))
        .args(args)
        .args(["--max-steps", "6", "--status-every", "1"])
        .arg("--out")
        .arg(&folder)
        .arg("--status-file")
        .arg(&status)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    assert!(
        matches!(o.status.code(), Some(0 | 5)),
        "{args:?}: {:?}\n{err}",
        o.status
    );
    let text = std::fs::read_to_string(status).unwrap();
    (err, text.lines().map(|l| serde_json::from_str(l).unwrap()).collect())
}

#[test]
fn p1_b1_a_changed_setting_is_named_and_changes_no_byte() {
    let d = std::env::temp_dir().join(format!("rcfd_f1851_cli_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let file = d.join("case.toml");
    std::fs::write(&file, f1317::cavity(&f1317::simplec(), "")).unwrap();
    let case = file.to_str().unwrap();
    run(&d, "first", &["run", case]);
    let saved = d.join("first/restart.rcfd");
    // the same file as a program from before this item wrote it
    let (c, mut old) = (Container::read_file(&saved).unwrap(), Container::new());
    for n in c.names() {
        let mut bytes = c.get(n).unwrap().to_vec();
        if n == "meta" {
            let mut meta: Value = serde_json::from_slice(&bytes).unwrap();
            assert!(meta.as_object_mut().unwrap().remove("settings").is_some());
            bytes = meta.to_string().into_bytes();
        }
        old.put(n, bytes);
    }
    let before = d.join("old.rcfd");
    old.write_file(&before).unwrap();

    let from = ["--continue-from", saved.to_str().unwrap()];
    let other = ["--set", "solver.convection=\"central\""];
    let (err, events) = run(&d, "same", &[&["run", case], &from[..]].concat());
    assert!(
        !err.contains("SV340") && events.iter().all(|e| e["rule"] != "SV340"),
        "{err}"
    );

    let (err, events) = run(&d, "other", &[&["run", case], &from[..], &other[..]].concat());
    let words = "solver.convection: then \"upwind\", now \"central\"";
    println!("P1: {err}");
    assert_eq!(
        err.lines().filter(|l| l.contains("SV340") && l.contains(words)).count(),
        1,
        "{err}"
    );
    let told: Vec<&Value> = events.iter().filter(|e| e["rule"] == "SV340").collect();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0]["event"] == "warning" && told[0]["message"].as_str().unwrap().contains(words));

    let from = ["--continue-from", before.to_str().unwrap()];
    let (err, old_events) = run(&d, "old", &[&["run", case], &from[..], &other[..]].concat());
    assert!(
        err.contains("the file does not say with which settings it was written"),
        "{err}"
    );
    for name in ["solution.vtu", "restart.rcfd", "monitors.csv"] {
        let [a, b] =
            ["other", "old"].map(|o| std::fs::read(d.join(o).join(name)).unwrap_or_else(|e| panic!("{name}: {e}")));
        assert!(a == b, "B1: {name} differs");
    }
    let iterations = |all: &[Value]| -> Vec<Value> {
        let own = all.iter().filter(|e| e["event"] == "iteration").cloned();
        own.map(|mut e| {
            let m = e.as_object_mut().unwrap();
            // the clock, and the number of the event
            m.retain(|k, _| k != "wall_s" && k != "seq");
            e
        })
        .collect()
    };
    assert_eq!(iterations(&events).len(), 6);
    assert_eq!(
        iterations(&events),
        iterations(&old_events),
        "B1: the iterations differ"
    );
    std::fs::remove_dir_all(&d).unwrap();
}
