//! F-973 (ADR 0867) records B0 and S0: the bits of every solid case file of `tests/solid_cases/` and `tests/solid_cases_si/`
//! without the table `[nonlinear]`, and the digests of the two schemas of the solid case file, recorded on the unchanged
//! library (the brief's commit 15c8e938 and the registration after it) before any library line of F-973 was written. Uses
//! only the API of that commit.
//!
//! B0, per file run by `run_solid_case_any`: the FNV-1a digest of the report without its `outputs` (the paths of the run) and
//! the digest of the bytes of the other files written, in the order written; for a refused file the digest of its
//! diagnostics, then 0. S0: the digests of `schema().to_json_schema()` and `intermediate_schema().to_json_schema()` as
//! compact JSON.

use rcfd_api::solid_case::{intermediate_schema, run_solid_case_any, schema, CaseRun};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn out_dir(tag: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("f973_default_bits")
        .join(tag);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn digests(folder: &str, name: &str) -> [u64; 2] {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(folder)
        .join(format!("{name}.toml"));
    let dir = out_dir(&format!("{folder}-{name}"));
    let run = match run_solid_case_any(&file, Some(&dir)) {
        Ok(run) => run,
        Err(e) => {
            let text: Vec<String> = e
                .iter()
                .map(|d| format!("{} | {:?} | {}", d.path, d.line, d.message))
                .collect();
            println!("B0 {folder}/{name} is refused: {text:?}");
            return [fnv(text.join("; ").bytes()), 0];
        }
    };
    let (report, written) = match &run {
        CaseRun::Solid(r) => (r.report.clone(), r.written.clone()),
        CaseRun::Superelements(r) => (r.report.clone(), r.written.clone()),
        CaseRun::Reduction(r) => (r.report.clone(), r.written.clone()),
        CaseRun::Intermediate(r) => (r.report.clone(), r.written.clone()),
        _ => panic!("B0 {folder}/{name}: a run of a kind this record does not know"),
    };
    let mut report = report;
    if let Value::Object(m) = &mut report {
        m.remove("outputs");
    }
    let r = fnv(serde_json::to_string(&report).unwrap().into_bytes());
    let mut files = Vec::new();
    for p in &written {
        if p.extension().is_some_and(|e| e == "json") {
            continue;
        }
        files.extend(std::fs::read(p).unwrap());
    }
    [r, fnv(files)]
}

/// (folder, case file, report, other files) of the unchanged library (record run R0 of ADR 0867).
const B0: [(&str, &str, [u64; 2]); 15] = [
    ("solid_cases", "bar_hex8", [0x71d9853df694dc18, 0x8768e683116457a9]),
    (
        "solid_cases",
        "box_exact_bounds",
        [0xc7825639084ee23f, 0xe6eef6a7466fe599],
    ),
    (
        "solid_cases",
        "cantilever_f381_hex8",
        [0x26001aecd0e30e80, 0xe6eef6a7466fe599],
    ),
    (
        "solid_cases",
        "cantilever_hex8",
        [0x7f75b31da515730f, 0x03d6666f4abe98b2],
    ),
    (
        "solid_cases",
        "cantilever_tet10",
        [0x1606c37ced5fd0bd, 0xcdf4cbb6f54e636b],
    ),
    (
        "solid_cases",
        "cantilever_tet10_amg",
        [0xc375f1ca5c8249e0, 0x0000000000000000],
    ),
    (
        "solid_cases",
        "cantilever_tet10_amg_1e8",
        [0xe836549e332e5c5a, 0x9cadc6fd22673639],
    ),
    ("solid_cases", "gmsh_uniaxial", [0xadc90d29e14e9994, 0xaa42e24872ef0ea8]),
    (
        "solid_cases",
        "gmsh_uniaxial_v22",
        [0xf95c618169205855, 0x755a552e375fa0a3],
    ),
    (
        "solid_cases_si",
        "buckling_column",
        [0xad9f55c3802f6c30, 0x8ef9a1e1d83b2877],
    ),
    (
        "solid_cases_si",
        "prestressed_beam_compression",
        [0xcf5d9a7e3faae6c6, 0x4ab749bdb4c0a99a],
    ),
    (
        "solid_cases_si",
        "prestressed_beam_rest",
        [0x0b477f7da49d84d5, 0x06b5f4e9f3dfba29],
    ),
    (
        "solid_cases_si",
        "prestressed_beam_tension",
        [0xcb620c7536b41f65, 0x0cc7276ae6cacbdf],
    ),
    (
        "solid_cases_si",
        "rotating_bar",
        [0x50e2e380e429fd07, 0xfde35fbb90b32b41],
    ),
    (
        "solid_cases_si",
        "rotating_bar_full",
        [0x712f1e6a09744fe9, 0x96daf417b10a3ae2],
    ),
];

/// The digests of `schema()` and `intermediate_schema()` of the unchanged library (R0).
const S0: [u64; 2] = [0xbfcd9be18dfa0856, 0xd92cff4d23a33f34]; // with `surface_force` (ADR 1700)

#[test]
fn b0_case_files_without_the_table() {
    let mut equal = 0;
    for (folder, name, want) in B0 {
        let got = digests(folder, name);
        println!("B0 (\"{folder}\", \"{name}\", [{:#018x}, {:#018x}]),", got[0], got[1]);
        equal += (0..2).filter(|&i| got[i] == want[i]).count();
    }
    println!("B0: {equal} of 30 digests equal");
    assert_eq!(equal, 30, "B0 digests differ");
}

#[test]
fn s0_schemas_unchanged() {
    let got = [
        fnv(serde_json::to_string(&schema().to_json_schema()).unwrap().into_bytes()),
        fnv(serde_json::to_string(&intermediate_schema().to_json_schema())
            .unwrap()
            .into_bytes()),
    ];
    println!("S0 [{:#018x}, {:#018x}]", got[0], got[1]);
    assert_eq!(got, S0, "S0 schema digests differ");
}
