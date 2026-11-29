//! F-621 (ADR 0864) record B0: the bits of the nine solid case files of `tests/solid_cases/` without the hyperelastic key,
//! recorded on the unchanged library (the brief's commit 719fe334 and the registration after it) before any library line of
//! F-621 was written. Uses only the API of that commit.
//!
//! Per file the FNV-1a digests of the bytes of the `.vtu`, of the report without its `outputs` (the paths of the run) and of
//! the bits of the displacements (static) or of the eigenvalues and modes (modal); for a refused file the digest of its
//! diagnostics, then two zeros (the procedure of ADR 0785 D1 and its amendment 2, over all nine files).

use rcfd_api::solid_case::{run_solid_case_file, SolidOutcome};
use std::path::{Path, PathBuf};

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn fnv_f64<'a>(values: impl IntoIterator<Item = &'a f64>) -> u64 {
    fnv(values.into_iter().flat_map(|x| x.to_bits().to_le_bytes()))
}

fn cases() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("solid_cases")
}

fn out_dir(tag: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("f621_default_bits")
        .join(tag);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn digests(name: &str) -> [u64; 3] {
    let dir = out_dir(name);
    let run = match run_solid_case_file(cases().join(format!("{name}.toml")), Some(&dir)) {
        Ok(run) => run,
        Err(e) => {
            let text: Vec<String> = e
                .iter()
                .map(|d| format!("{} | {:?} | {}", d.path, d.line, d.message))
                .collect();
            println!("B0 {name} is refused: {text:?}");
            return [fnv(text.join("; ").bytes()), 0, 0];
        }
    };
    let vtu = std::fs::read(dir.join(&run.setup.vtu)).unwrap();
    let mut report = run.report.clone();
    report.as_object_mut().unwrap().remove("outputs");
    let report = serde_json::to_string_pretty(&report).unwrap();
    let bits = match &run.outcome {
        SolidOutcome::Static { result, .. } => fnv_f64(result.displacement_values()),
        SolidOutcome::Modal(m) => fnv_f64(m.eigenvalues.iter().chain(m.modes.iter().flatten())),
    };
    [fnv(vtu), fnv(report.bytes()), bits]
}

/// (case file, `.vtu`, report, bits) of the unchanged library (record run R0 of ADR 0864).
const B0: [(&str, [u64; 3]); 9] = [
    ("bar_hex8", [0x8768e683116457a9, 0x40ce1f2fb23e31b0, 0x8957dfc90f121d60]),
    (
        "box_exact_bounds",
        [0xe6eef6a7466fe599, 0x65780de0b7f260a1, 0x5e8b20ab69c8bcd5],
    ),
    (
        "cantilever_f381_hex8",
        [0xe6eef6a7466fe599, 0x66dd6d386493c540, 0x5e8b20ab69c8bcd5],
    ),
    (
        "cantilever_hex8",
        [0x03d6666f4abe98b2, 0x9f6c3d15208cdf87, 0x746d93c64ab28c07],
    ),
    (
        "cantilever_tet10",
        [0xcdf4cbb6f54e636b, 0xaeec65c16dd86b01, 0x3d04841997e4a436],
    ),
    (
        "cantilever_tet10_amg",
        [0xc375f1ca5c8249e0, 0x0000000000000000, 0x0000000000000000],
    ),
    (
        "cantilever_tet10_amg_1e8",
        [0x9cadc6fd22673639, 0x2d958ca3b5ac0788, 0xb2aa1fb240b92a81],
    ),
    (
        "gmsh_uniaxial",
        [0xaa42e24872ef0ea8, 0x49c5c86505b7f4f4, 0xe47582961b5fcf59],
    ),
    (
        "gmsh_uniaxial_v22",
        [0x755a552e375fa0a3, 0x746ddeecb546bd7d, 0x8621d913e050f023],
    ),
];

#[test]
fn b0_case_files_without_the_key() {
    let mut equal = 0;
    for (name, want) in B0 {
        let got = digests(name);
        println!(
            "B0 (\"{name}\", [{:#018x}, {:#018x}, {:#018x}]),",
            got[0], got[1], got[2]
        );
        equal += (0..3).filter(|&i| got[i] == want[i]).count();
    }
    println!("B0: {equal} of 27 digests equal");
    assert_eq!(equal, 27, "B0 digests differ");
}
