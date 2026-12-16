//! ADR 1162 (F-269): checks C1 and C2 of the switch `RCFD_DATA_REQUIRE` (`tests/data_gate/mod.rs`).

mod data_gate;

use std::process::Command;

#[test]
fn off_by_default_and_for_empty_or_zero() {
    assert!(!data_gate::required(None));
    assert!(!data_gate::required(Some("")));
    assert!(!data_gate::required(Some("0")));
    assert!(data_gate::required(Some("1")));
    assert!(data_gate::required(Some("yes")));
}

/// Child entry of the next test: a data set that is never fetched.
#[test]
fn child_missing_data() {
    assert!(data_gate::missing::<()>("the probe data set of ADR 1162").is_none());
}

#[test]
fn the_switch_fails_a_missing_data_set_in_a_child_and_its_absence_passes() {
    let run = |on: bool| {
        let mut c = Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", "child_missing_data", "--test-threads", "1"]);
        if on {
            c.env("RCFD_DATA_REQUIRE", "1");
        } else {
            c.env_remove("RCFD_DATA_REQUIRE");
        }
        c.output().unwrap()
    };
    let on = run(true);
    let text = String::from_utf8_lossy(&on.stdout).to_string() + &String::from_utf8_lossy(&on.stderr);
    assert!(!on.status.success(), "with the switch the child must fail: {text}");
    assert!(text.contains("RCFD_DATA_REQUIRE is set"), "{text}");
    let off = run(false);
    assert!(
        off.status.success(),
        "without the switch the child must pass: {}",
        String::from_utf8_lossy(&off.stdout)
    );
}
