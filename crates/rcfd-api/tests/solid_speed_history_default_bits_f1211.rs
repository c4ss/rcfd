//! F-1211 (ADR 1296), row B1: the rod of ADR 1121 under a speed history without the key `prestress`, against digests
//! recorded from the base commit bbed762cc. This file names nothing that the base commit does not have.

use rcfd_api::solid_case::{dynamic_vtu_string, run_dynamic, DynamicOutcome, SolidCase};
use std::path::Path;

/// Recorded from the base commit: the state bits, the report and the `.vtu` of the two cases.
const RECORDED: [[u64; 3]; 2] = [
    [0x8cb3_bf99_dbde_2e9b, 0x52e7_9a90_bb00_44cb, 0x796c_ce9f_1e32_ec51],
    [0xd3c2_8819_74c2_28c1, 0x9a39_7e2a_dd0a_51b9, 0x6ec6_f711_fbfd_4592],
];

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let step = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    bytes.into_iter().fold(0xcbf2_9ce4_8422_2325, step)
}

fn digests(keys: &str) -> [u64; 3] {
    let text = format!(
        "title = \"F-1211 rod\"\n\n[mesh]\nelement = \"hex8\"\norigin = [0.5, -0.05, -0.05]\nlengths = [1.0, 0.1, 0.1]\n\
         divisions = [20, 1, 1]\n\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.0\ndensity = 7850.0\n\n\
         [constraints.hub]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n[loads.tip]\nkind = \"traction\"\n\
         set = \"xmax\"\ntraction = [0.0, 1.0e6, 1.0e6]\n\n[transient]\ntime_step = 0.01\nsteps = 50\n\
         method = \"generalised_alpha\"\nrho_inf = 0.5\n\n[transient.speed_history]\ntimes = [0.0, 0.3, 0.5]\n\
         speeds = [0.0, 300.0, 300.0]\naxis = [0.0, 0.0, 1.0]\n{keys}"
    );
    let case =
        SolidCase::parse_toml_in(&text, Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap_or_else(|d| panic!("{d:?}"));
    let run = run_dynamic(case.build().unwrap_or_else(|d| panic!("{d:?}"))).unwrap_or_else(|d| panic!("{d:?}"));
    let DynamicOutcome::Transient(h) = &run.outcome else {
        panic!("not a transient run")
    };
    assert!(run.written.is_empty(), "a run without files: no path in the report");
    let state = [&h.time, &h.kinetic, &h.strain, &h.displacement, &h.velocity];
    let state = state.into_iter().flatten().flat_map(|x| x.to_bits().to_le_bytes());
    let vtu = dynamic_vtu_string(&run).unwrap().unwrap();
    [
        fnv(state),
        fnv(serde_json::to_string(&run.report).unwrap().into_bytes()),
        fnv(vtu.into_bytes()),
    ]
}

const OLDER: &str = "coriolis = true\nspin_softening = true\n";

#[test]
fn b1_a_speed_history_without_the_key_keeps_its_bytes() {
    let got = [digests(""), digests(OLDER)];
    for (name, d) in ["B1 loads only", "B1 coriolis and softening"].into_iter().zip(&got) {
        println!("{name}: [{:#018x}, {:#018x}, {:#018x}]", d[0], d[1], d[2]);
    }
    assert_eq!(got, RECORDED, "B1");
}
