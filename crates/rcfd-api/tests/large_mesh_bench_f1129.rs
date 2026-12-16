//! ADR 1096, F-1129: the large-mesh benchmark set. The example `large_mesh_bench` is included as a module, so the test
//! checks the set table, the digest and the run function that the timing runs use: T1 the three cases of 100k to 1M
//! cells and their step counts (K1), T2 the digest against FNV-1a written again here (K5), T3 the negative control N1.

#[allow(dead_code)]
#[path = "../examples/large_mesh_bench.rs"]
mod bench;

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use std::path::PathBuf;

fn case_text(rel: &str) -> (String, PathBuf) {
    let path = bench::root().join(rel);
    let text = std::fs::read_to_string(&path).expect("case file readable");
    (text, path.parent().expect("folder").to_path_buf())
}

/// L1's text on a 16 x 16 mesh, a case that runs in well under a second.
fn small_cavity() -> (String, PathBuf) {
    let (text, base) = case_text(bench::SET[0].1);
    assert!(
        text.contains("nx = 400") && text.contains("ny = 400"),
        "L1 has nx = ny = 400"
    );
    (text.replace("nx = 400", "nx = 16").replace("ny = 400", "ny = 16"), base)
}

#[test]
fn set_is_three_cases_of_100k_to_1m_cells() {
    let expected = [("l1", 160_000, 15), ("l2", 196_608, 16), ("l3", 1_000_000, 3)];
    assert_eq!(bench::SET.len(), expected.len());
    for ((id, rel, steps), (want_id, want_cells, want_steps)) in bench::SET.iter().zip(expected) {
        assert_eq!(*id, want_id);
        assert_eq!(*steps, want_steps, "{id}: registered step count");
        let (text, base) = case_text(rel);
        let case = Case::parse_toml_in(&text, &base).unwrap_or_else(|d| panic!("{id} does not parse: {d:?}"));
        let sim = Simulation::new(&case).unwrap_or_else(|d| panic!("{id} does not build: {d:?}"));
        let cells = sim.field("p").expect("p").len();
        assert!((100_000..=1_000_000).contains(&cells), "{id}: {cells} cells");
        assert_eq!(cells, want_cells, "{id}: registered cell count");
    }
}

/// FNV-1a 64 over the bytes ADR 0943 names, written again here.
fn reference_digest(sim: &Simulation, steps: usize) -> u64 {
    let mut bytes: Vec<u8> = Vec::new();
    for name in ["ux", "uy", "uz", "p", "T", "k", "omega", "epsilon", "nut"] {
        if let Ok(v) = sim.field(name) {
            bytes.extend_from_slice(name.as_bytes());
            bytes.extend(v.iter().flat_map(|x| x.to_bits().to_le_bytes()));
        }
    }
    bytes.extend(sim.flux().iter().flat_map(|x| x.to_bits().to_le_bytes()));
    bytes.extend_from_slice(&(steps as u64).to_le_bytes());
    bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[test]
fn digest_is_fnv1a_of_fields_flux_and_steps() {
    let (text, base) = small_cavity();
    let (n, d, _, _) = bench::run(&text, &base, 2);
    assert_eq!(n, 2);
    let case = Case::parse_toml_in(&text, &base).expect("parses");
    let mut sim = Simulation::new(&case).expect("builds");
    assert_eq!(sim.run(2), 2);
    assert_eq!(d, reference_digest(&sim, 2), "{d:016x}");
}

#[test]
fn digest_sees_one_more_step_and_another_input() {
    let (text, base) = small_cavity();
    let d2 = bench::run(&text, &base, 2).1;
    let d3 = bench::run(&text, &base, 3).1;
    assert!(text.contains("nu = 0.01"));
    let d_nu = bench::run(&text.replace("nu = 0.01", "nu = 0.02"), &base, 2).1;
    assert_ne!(d2, d3, "one more iteration");
    assert_ne!(d2, d_nu, "nu changed");
}
