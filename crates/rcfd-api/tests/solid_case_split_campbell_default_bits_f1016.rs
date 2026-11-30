//! F-1016 (ADR 0920), check B2: the paths a case without the key `campbell` of `[rotating]` takes give the same bits as at
//! 1eb376be. Uses only the API of 1eb376be; the digests below were recorded by this file on the unchanged library (record
//! run R0 of ADR 0920), before any library line of F-1016.
//!
//! The FNV-1a digests of (i) the report without `outputs` and (ii) the other files written by `coriolis_block.toml` (the
//! Coriolis option of a part, ADR 0872), and of the diagnostics (path, line, message) of the disc sector of ADR 0411 with
//! `[cyclic]` and `[rotating]` (iii) with `coriolis = true` and (iv) with `coriolis = false`, both without `campbell`.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase};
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
        .join("f1016_default_bits")
        .join(tag);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The disc sector DS of ADR 0411 as a case file with `[cyclic]` and `[rotating]` (no `campbell`).
fn ds_text(coriolis: bool) -> String {
    format!(
        r#"title = "disc sector of ADR 0411 (F-1016 B2)"

[mesh]
element = "hex8"
origin = [0.25, 0.0, -0.1]
lengths = [0.75, 1.0471975511965976, 0.2]
divisions = [2, 1, 1]

[mesh_map]
kind = "polar"
hex20 = true

[materials.steel]
youngs_modulus = 2.0e11
poisson_ratio = 0.3
density = 7850.0

[constraints.clamp]
set = "xmin"
components = ["x", "y", "z"]

[cyclic]
low = "ymin"
high = "ymax"
axis = [0.0, 0.0, 1.0]
sectors = 6

[rotating]
axis = [0.0, 0.0, 1.0]
speeds = [0.0, 100.0]
modes = 4
tolerance = 1e-9
coriolis = {coriolis}
"#
    )
}

fn diagnostics_digest(text: &str) -> u64 {
    let base = out_dir("parse");
    match SolidCase::parse_toml_in(text, &base) {
        Ok(_) => {
            println!("B2 the case parses");
            0
        }
        Err(e) => {
            let lines: Vec<String> = e
                .iter()
                .map(|d| format!("{} | {:?} | {}", d.path, d.line, d.message))
                .collect();
            println!("B2 refused: {lines:?}");
            fnv(lines.join("; ").bytes())
        }
    }
}

fn coriolis_block() -> [u64; 2] {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("solid_cases_si")
        .join("coriolis_block.toml");
    let dir = out_dir("coriolis_block");
    let run = run_solid_case_any(&file, Some(&dir)).expect("coriolis_block.toml runs");
    let CaseRun::Part2(r) = &run else {
        panic!("coriolis_block.toml: not a run of ADR 0872")
    };
    let mut report = r.report.clone();
    if let Value::Object(m) = &mut report {
        m.remove("outputs");
    }
    let mut files = Vec::new();
    for p in &r.written {
        if p.extension().is_some_and(|e| e == "json") {
            continue;
        }
        files.extend(std::fs::read(p).unwrap());
    }
    [fnv(serde_json::to_string(&report).unwrap().into_bytes()), fnv(files)]
}

/// The digests of record run R0 (1eb376be, the unchanged library).
const BASE: [u64; 4] = [
    0x8ff46f22d229f826,
    0x9494f3c4034ca032,
    0x499147e03ce142ee,
    0x499147e03ce142ee,
];

#[test]
fn b2_coriolis_and_refusals_unchanged() {
    let [r, f] = coriolis_block();
    let got = [
        r,
        f,
        diagnostics_digest(&ds_text(true)),
        diagnostics_digest(&ds_text(false)),
    ];
    println!(
        "B2 [{:#018x}, {:#018x}, {:#018x}, {:#018x}]",
        got[0], got[1], got[2], got[3]
    );
    let equal = (0..4).filter(|&i| got[i] == BASE[i]).count();
    println!(
        "B2: {equal} of 4 digests equal {}",
        if equal == 4 { "met" } else { "MISSED" }
    );
    assert_eq!(equal, 4, "B2 digests differ");
}
