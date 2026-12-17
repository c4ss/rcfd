//! The large-mesh benchmark set of ADR 1096 (F-1129): runs one case of the set, named by the first argument, and prints
//! one line of JSON with its name, the steps run, the digest D of its result (ADR 0943's: FNV-1a 64 over the
//! little-endian bytes of `f64::to_bits` of the fields, the flux and the step count) and the set-up and run seconds.
//!
//! `cargo run -p rcfd-api --release --example large_mesh_bench -- <id> [out_dir]`, `<id>` one of `l1`, `l2`, `l3`, or
//! `list`. `out_dir` is accepted for `scripts/speed_bench.py`, which runs this example as it runs `speed_bench`, and is
//! not used. The example uses only API that 37bf9f69 has, so the same file builds at the bases of ADR 1096.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// (id, case file relative to the repository root, steps), fixed in ADR 1096.
pub const SET: [(&str, &str, usize); 3] = [
    ("l1", "bench/large/l1_cavity400_simple.toml", 15),
    ("l2", "bench/large/l2_cylinder512_piso.toml", 16),
    ("l3", "bench/large/l3_cube100_simple.toml", 3),
];

/// The fields that enter the digest, where the simulation has them (ADR 0943).
pub const FIELDS: [&str; 9] = ["ux", "uy", "uz", "p", "T", "k", "omega", "epsilon", "nut"];

fn fnv_bytes(bytes: &[u8], acc: &mut u64) {
    for b in bytes {
        *acc ^= u64::from(*b);
        *acc = acc.wrapping_mul(0x0100_0000_01b3);
    }
}

/// The repository root.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The digest D of a simulation after `steps` steps.
pub fn digest(sim: &Simulation, steps: usize) -> u64 {
    let mut acc = 0xcbf2_9ce4_8422_2325;
    for f in FIELDS {
        if let Ok(v) = sim.field(f) {
            fnv_bytes(f.as_bytes(), &mut acc);
            for x in &v {
                fnv_bytes(&x.to_bits().to_le_bytes(), &mut acc);
            }
        }
    }
    for x in sim.flux() {
        fnv_bytes(&x.to_bits().to_le_bytes(), &mut acc);
    }
    fnv_bytes(&(steps as u64).to_le_bytes(), &mut acc);
    acc
}

/// Parses `text` (relative paths against `base`), builds and runs `steps` steps: (steps run, digest, set-up s, run s).
pub fn run(text: &str, base: &Path, steps: usize) -> (usize, u64, f64, f64) {
    let t0 = Instant::now();
    let case = Case::parse_toml_in(text, base).unwrap_or_else(|d| panic!("case does not parse: {d:?}"));
    let mut sim = Simulation::new(&case).unwrap_or_else(|d| panic!("simulation does not build: {d:?}"));
    let t1 = Instant::now();
    let n = sim.run(steps);
    let t2 = Instant::now();
    (n, digest(&sim, n), (t1 - t0).as_secs_f64(), (t2 - t1).as_secs_f64())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let id = args.first().map(String::as_str).unwrap_or("list");
    if id == "list" {
        println!("{}", SET.map(|s| s.0).join(" "));
        return;
    }
    assert!(args.len() <= 2, "options are not accepted: {:?}", &args[2..]);
    let (_, rel, steps) = SET
        .iter()
        .find(|s| s.0 == id)
        .unwrap_or_else(|| panic!("unknown benchmark {id}"));
    let path = root().join(rel);
    let text = std::fs::read_to_string(&path).expect("case file readable");
    let (n, d, setup, run_s) = run(&text, path.parent().expect("file has a folder"), *steps);
    println!(
        "{{\"id\": \"{id}\", \"options\": \"\", \"steps\": {n}, \"digest\": \"{d:016x}\", \"setup_s\": {setup:.6}, \"run_s\": {run_s:.6}}}"
    );
}
