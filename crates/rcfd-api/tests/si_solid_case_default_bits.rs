//! F-403 (ADR 0863), check S1: every solid case file of the basic tier's tests gives the same report and the same `.vtu`
//! bytes as at 719fe334, the commit before F-403. Uses only the API of that commit; the digests below were recorded by this
//! file on a `git archive` copy of 719fe334 (ADR 0863 amendment 1), before any library line of F-403.

use rcfd_api::solid_case::run_solid_case_file;
use serde_json::Value;
use std::path::Path;

/// (file, digest of the report without `outputs`, digest of the `.vtu` bytes; 0 where none is written).
const BASE: [(&str, u64, u64); 9] = [
    ("bar_hex8.toml", 0x71d9853df694dc18, 0x8768e683116457a9),
    ("box_exact_bounds.toml", 0xc7825639084ee23f, 0xe6eef6a7466fe599),
    ("cantilever_f381_hex8.toml", 0x26001aecd0e30e80, 0xe6eef6a7466fe599),
    ("cantilever_hex8.toml", 0x7f75b31da515730f, 0x03d6666f4abe98b2),
    ("cantilever_tet10.toml", 0x1606c37ced5fd0bd, 0xcdf4cbb6f54e636b),
    ("cantilever_tet10_amg.toml", 0x44b8b5dcc003876b, 0x0000000000000000),
    ("cantilever_tet10_amg_1e8.toml", 0xe836549e332e5c5a, 0x9cadc6fd22673639),
    ("gmsh_uniaxial.toml", 0xadc90d29e14e9994, 0xaa42e24872ef0ea8),
    ("gmsh_uniaxial_v22.toml", 0xf95c618169205855, 0x755a552e375fa0a3),
];

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The two digests of one file: the report (or, for a run that fails, the diagnostics) and the `.vtu`.
fn digests(name: &str) -> (u64, u64) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/solid_cases");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("f403_default_bits")
        .join(name.trim_end_matches(".toml"));
    std::fs::create_dir_all(&out).unwrap();
    match run_solid_case_file(dir.join(name), Some(&out)) {
        Ok(run) => {
            let mut report = run.report.clone();
            if let Value::Object(m) = &mut report {
                m.remove("outputs");
            }
            let r = fnv(serde_json::to_string(&report).unwrap().into_bytes());
            let vtu = run
                .written
                .iter()
                .find(|p| p.extension().is_some_and(|e| e == "vtu"))
                .map_or(0, |p| fnv(std::fs::read(p).unwrap()));
            (r, vtu)
        }
        Err(d) => (fnv(format!("{d:?}").into_bytes()), 0),
    }
}

#[test]
fn s1_basic_files_give_the_same_report_and_vtu() {
    let mut failed = Vec::new();
    for (name, report, vtu) in BASE {
        let (r, v) = digests(name);
        println!("S1 (\"{name}\", {r:#018x}, {v:#018x}),");
        if (r, v) != (report, vtu) {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "S1 digests differ: {failed:?}");
}
