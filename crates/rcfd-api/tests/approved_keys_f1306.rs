//! ADR 1306 D (F-565): the report of `[random_vibration]` lists its outputs under `response`, and nothing else of it
//! changes. The limits were registered before this file existed. The checks A (F-1070) and C (F-1067) of the keys held by
//! amendment 4 are in this file on the branch that holds them.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, Part2Outcome};
use serde_json::Value;
use std::path::Path;

/// FNV-1a, as in `solid_case_nl_transient_f1142.rs`.
fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    bytes.into_iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[test]
fn d1_d3_the_response_is_added_and_nothing_else_changes() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/solid_cases_si/random_bar_force.toml");
    let dir = std::env::temp_dir().join(format!("rcfd-f1306-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let run = run_solid_case_any(&file, Some(&dir)).unwrap_or_else(|e| panic!("{e:?}"));
    let written: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("report.json")).unwrap()).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let CaseRun::Part2(run) = run else {
        panic!("not a run of ADR 0872")
    };
    let Part2Outcome::Random { response, .. } = &run.outcome else {
        panic!("not a random response")
    };
    assert_eq!(written, run.report, "D: the written report");
    let rows = written["response"].as_array().expect("D: no response").clone();
    let mut bad = usize::from(rows.is_empty() || rows.len() != response.moments.len());
    for (r, m) in rows.iter().zip(&response.moments) {
        let rate = m.zero_crossing_rate().ok();
        for (key, want) in [("m0", Some(m.m0)), ("rms", Some(m.rms())), ("zero_crossing_rate", rate)] {
            bad += usize::from(r[key].as_f64().map(f64::to_bits) != want.map(f64::to_bits));
        }
        assert!(r["node"].is_u64() && r["component"].is_u64(), "D3: {r}");
    }
    println!(
        "D3: {} rows, {bad} numbers differ (limit 0), the first {}",
        rows.len(),
        rows[0]
    );
    assert_eq!(bad, 0, "D3");
    let mut rest = run.report.clone();
    let m = rest.as_object_mut().unwrap();
    m.remove("outputs");
    m.remove("response");
    let digest = fnv(serde_json::to_string(&rest).unwrap().into_bytes());
    println!("D1: {digest:#018x} without response (limit 0x880c51064d8a2a52)");
    assert_eq!(digest, 0x880c_5106_4d8a_2a52, "D1");
}
