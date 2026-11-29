//! F-435 part 2 (ADR 0872), check D1 (second half): the two solid case files of ADR 0869 (`ortho_off_axis_30.toml`,
//! `direct_harmonic_bar.toml`) give the same report and `.vtu` bytes as at dc2d87bd. Uses only the API of dc2d87bd; the
//! digests below were recorded by this file at dc2d87bd (ADR 0872 amendment 1), before any line of `solid_case.rs`
//! changed. The other 25 files are ADR 0869's `solid_case_advanced_default_bits_f435.rs`, run unedited.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// (file, digest of the report without `outputs`, of the `.vtu`).
const BASE: [(&str, u64, u64); 2] = [
    ("ortho_off_axis_30.toml", 0x305f0ad27ff56beb, 0x79ff8725dcc0d7f6),
    ("direct_harmonic_bar.toml", 0x332e816d35add262, 0xed5010abf4bd4d1f),
];

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn of_ext(written: &[PathBuf], ext: &str) -> u64 {
    written
        .iter()
        .find(|p| p.extension().is_some_and(|e| e == ext))
        .map_or(0, |p| fnv(std::fs::read(p).unwrap()))
}

/// The two digests of one file: the report (or, for a run that fails, the diagnostics) and the `.vtu`.
fn digests(name: &str) -> (u64, u64) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("solid_cases_si");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("f435_part2_default_bits")
        .join(name.trim_end_matches(".toml"));
    std::fs::create_dir_all(&out).unwrap();
    let (mut report, written) = match run_solid_case_any(dir.join(name), Some(&out)) {
        Ok(CaseRun::Solid(r)) => (r.report.clone(), r.written.clone()),
        Ok(CaseRun::Advanced(r)) => (r.report.clone(), r.written.clone()),
        Ok(_) => panic!("{name}: unexpected kind of run"),
        Err(d) => return (fnv(format!("{d:?}").into_bytes()), 0),
    };
    if let Value::Object(m) = &mut report {
        m.remove("outputs");
    }
    let r = fnv(serde_json::to_string(&report).unwrap().into_bytes());
    (r, of_ext(&written, "vtu"))
}

#[test]
fn d1_part1_files_give_the_same_report_and_vtu() {
    let mut failed = Vec::new();
    for (name, report, vtu) in BASE {
        let (r, v) = digests(name);
        println!("D1 (\"{name}\", {r:#018x}, {v:#018x}),");
        if (r, v) != (report, vtu) {
            failed.push(name);
        }
    }
    println!("D1: {} of {} files equal", BASE.len() - failed.len(), BASE.len());
    assert!(failed.is_empty(), "D1 digests differ: {failed:?}");
}
