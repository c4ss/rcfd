//! F-1670 (ADR 1752): a contact solve does not start from the answer to another load. S1 and S2: the refusal says why, and S1 names
//! the way that is left.

#[path = "f1643/cases.rs"]
mod cases;

use cases::{case, cells};
use rcfd_api::solid_case::{run_solid_case_any, with_checkpoint, CaseRun, Checkpoint};
use std::path::Path;

/// Runs `text` with the checkpoint `keep`: the report, or the refusal.
fn run(name: &str, text: &str, keep: &Checkpoint) -> Result<serde_json::Value, String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1670");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{name}.toml"));
    std::fs::write(&file, text).unwrap();
    match with_checkpoint(keep, || run_solid_case_any(&file, None)) {
        Ok(Ok(CaseRun::Solid(r))) => Ok(r.report.clone()),
        Ok(Ok(_)) => panic!("not a plain run"),
        Ok(Err(d)) | Err(d) => Err(d.iter().map(|d| d.message.clone()).collect()),
    }
}

/// What a run of `kind` with 0.75 of its load says when it is to go on from the end of the full load.
fn refusal(kind: &str) -> String {
    let state = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("f1670-{kind}-state"));
    let first = case(kind, cells("1"), "condense = \"on\"");
    let less = first.replace("5000000.0", "3750000.0");
    assert_ne!(first, less);
    let save = Checkpoint {
        file: Some(state.clone()),
        ..Checkpoint::default()
    };
    run(kind, &first, &save).unwrap();
    let from = Checkpoint {
        from: Some(state),
        ..Checkpoint::default()
    };
    let said = run(kind, &less, &from).expect_err("other loads are refused");
    println!("{kind}: {said}");
    said
}

#[test]
fn s1_other_loads_are_refused_with_the_reason_and_the_way_left() {
    let said = refusal("J");
    for part in ["other loads", "another state of equilibrium", "[fatigue.states]"] {
        assert!(said.contains(part), "S1: no '{part}' in: {said}");
    }
}

#[test]
fn s2_with_friction_the_way_of_the_loading_is_the_reason() {
    let said = refusal("F");
    assert!(
        said.contains("friction") && said.contains("way of the loading"),
        "S2: {said}"
    );
}
