//! F-435 part 1 (ADR 0869), check D1: every solid case file of the tests that existed at aeacc003 (the nine of
//! `tests/solid_cases/` and sixteen of `tests/solid_cases_si/`, all but the heavy `nonlinear_block16.toml`) gives the same
//! report, `.vtu` and CSV bytes as at that commit. Uses only the API of aeacc003; the digests below were recorded by this
//! file at aeacc003 (ADR 0869 amendment 1), before any line of `solid_case.rs` changed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// (folder, file, digest of the report without `outputs`, of the `.vtu`, of the `.csv`; 0 where none is written).
const BASE: [(&str, &str, u64, u64, u64); 25] = [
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
        "cyclic_ring.toml",
        0x8ef1a8e51cc3d791,
        0x0000000000000000,
        0x0000000000000000,
    ),
    (
        "solid_cases_si",
        "harmonic_bar_mode.toml",
        0xf65c5688c933a331,
        0x0f6e20c360183a24,
        0x0000000000000000,
    ),
    (
        "solid_cases_si",
        "harmonic_bar_tip.toml",
        0xedcaf780cb9a76d5,
        0x1377278bea7520e6,
        0x0000000000000000,
    ),
    (
        "solid_cases_si",
        "incompatible_cantilever.toml",
        0x53c3d2bdfccce645,
        0x750e02e6f5da8a5c,
        0x0000000000000000,
    ),
    (
        "solid_cases_si",
        "nonlinear_block8.toml",
        0x00bbbf9a70c80ac8,
        0x4cf53b8168cd7762,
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
        "rigid_end.toml",
        0x2c02193ad12e0aae,
        0x278ad86a46a637a2,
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
    (
        "solid_cases_si",
        "skew_roller.toml",
        0xbcc6f7e5a2440a06,
        0xa0095af629ddb0ea,
        0x0000000000000000,
    ),
    (
        "solid_cases_si",
        "spring_bar.toml",
        0x0c0f552a0608f928,
        0xa4f77741f3dadc20,
        0x0000000000000000,
    ),
    (
        "solid_cases_si",
        "transient_bar.toml",
        0xdd368854a166aba7,
        0x25c60e9913afc2c0,
        0x0000000000000000,
    ),
    (
        "solid_cases_si",
        "transient_bar_fine.toml",
        0x1ea51d8c7f1feaa9,
        0x83760a19a45060fa,
        0x0000000000000000,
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
        .join("f435_advanced_default_bits")
        .join(name.trim_end_matches(".toml"));
    std::fs::create_dir_all(&out).unwrap();
    let (mut report, written) = match run_solid_case_any(dir.join(name), Some(&out)) {
        Ok(CaseRun::Solid(r)) => (r.report.clone(), r.written.clone()),
        Ok(CaseRun::Intermediate(r)) => (r.report.clone(), r.written.clone()),
        Ok(CaseRun::Dynamic(r)) => (r.report.clone(), r.written.clone()),
        Ok(CaseRun::Nonlinear(r)) => (r.report.clone(), r.written.clone()),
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
    println!("D1: {} of {} files equal", BASE.len() - failed.len(), BASE.len());
    assert!(failed.is_empty(), "D1 digests differ: {failed:?}");
}
