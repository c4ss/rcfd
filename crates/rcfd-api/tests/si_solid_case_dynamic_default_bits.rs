//! F-403 part 2 (ADR 0866), check D1: every solid case file of the tests that existed at 15c8e938 (the nine of
//! `tests/solid_cases/` and the six of `tests/solid_cases_si/`) gives the same report, `.vtu` and Campbell CSV bytes as at
//! that commit. Uses only the API of 15c8e938; the digests below were recorded by this file on a `git archive` copy of
//! 15c8e938 (ADR 0866 amendment 1), before any library line of this part.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// (folder, file, digest of the report without `outputs`, of the `.vtu`, of the `.csv`; 0 where none is written).
const BASE: [(&str, &str, u64, u64, u64); 15] = [
    (
        "solid_cases",
        "bar_hex8.toml",
        0x71d9853df694dc18,
        0x8768e683116457a9,
        0x0000000000000000,
    ),
    (
        "solid_cases",
        "box_exact_bounds.toml",
        0xc7825639084ee23f,
        0xe6eef6a7466fe599,
        0x0000000000000000,
    ),
    (
        "solid_cases",
        "cantilever_f381_hex8.toml",
        0x26001aecd0e30e80,
        0xe6eef6a7466fe599,
        0x0000000000000000,
    ),
    (
        "solid_cases",
        "cantilever_hex8.toml",
        0x7f75b31da515730f,
        0x03d6666f4abe98b2,
        0x0000000000000000,
    ),
    (
        "solid_cases",
        "cantilever_tet10.toml",
        0x1606c37ced5fd0bd,
        0xcdf4cbb6f54e636b,
        0x0000000000000000,
    ),
    (
        "solid_cases",
        "cantilever_tet10_amg.toml",
        0x44b8b5dcc003876b,
        0x0000000000000000,
        0x0000000000000000,
    ),
    (
        "solid_cases",
        "cantilever_tet10_amg_1e8.toml",
        0xe836549e332e5c5a,
        0x9cadc6fd22673639,
        0x0000000000000000,
    ),
    (
        "solid_cases",
        "gmsh_uniaxial.toml",
        0xadc90d29e14e9994,
        0xaa42e24872ef0ea8,
        0x0000000000000000,
    ),
    (
        "solid_cases",
        "gmsh_uniaxial_v22.toml",
        0xf95c618169205855,
        0x755a552e375fa0a3,
        0x0000000000000000,
    ),
    (
        "solid_cases_si",
        "buckling_column.toml",
        0xad9f55c3802f6c30,
        0x8ef9a1e1d83b2877,
        0x0000000000000000,
    ),
    (
        "solid_cases_si",
        "prestressed_beam_compression.toml",
        0xcf5d9a7e3faae6c6,
        0x4ab749bdb4c0a99a,
        0x0000000000000000,
    ),
    (
        "solid_cases_si",
        "prestressed_beam_rest.toml",
        0x0b477f7da49d84d5,
        0x06b5f4e9f3dfba29,
        0x0000000000000000,
    ),
    (
        "solid_cases_si",
        "prestressed_beam_tension.toml",
        0xcb620c7536b41f65,
        0x0cc7276ae6cacbdf,
        0x0000000000000000,
    ),
    (
        "solid_cases_si",
        "rotating_bar.toml",
        0x50e2e380e429fd07,
        0x0000000000000000,
        0xfde35fbb90b32b41,
    ),
    (
        "solid_cases_si",
        "rotating_bar_full.toml",
        0x712f1e6a09744fe9,
        0x0000000000000000,
        0x96daf417b10a3ae2,
    ),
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

/// The three digests of one file: the report (or, for a run that fails, the diagnostics), the `.vtu` and the `.csv`.
fn digests(folder: &str, name: &str) -> (u64, u64, u64) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(folder);
    let out = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("f403_dynamic_default_bits")
        .join(name.trim_end_matches(".toml"));
    std::fs::create_dir_all(&out).unwrap();
    let (mut report, written) = match run_solid_case_any(dir.join(name), Some(&out)) {
        Ok(CaseRun::Solid(r)) => (r.report.clone(), r.written.clone()),
        Ok(CaseRun::Intermediate(r)) => (r.report.clone(), r.written.clone()),
        Ok(_) => panic!("{name}: unexpected kind of run"),
        Err(d) => return (fnv(format!("{d:?}").into_bytes()), 0, 0),
    };
    if let Value::Object(m) = &mut report {
        m.remove("outputs");
    }
    let r = fnv(serde_json::to_string(&report).unwrap().into_bytes());
    (r, of_ext(&written, "vtu"), of_ext(&written, "csv"))
}

#[test]
fn d1_existing_files_give_the_same_report_vtu_and_csv() {
    let mut failed = Vec::new();
    for (folder, name, report, vtu, csv) in BASE {
        let (r, v, c) = digests(folder, name);
        println!("D1 (\"{folder}\", \"{name}\", {r:#018x}, {v:#018x}, {c:#018x}),");
        if (r, v, c) != (report, vtu, csv) {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "D1 digests differ: {failed:?}");
}
