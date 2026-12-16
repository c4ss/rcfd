//! The timing runs of F-1130 (ADR 1097, row A3): C2 or C4 of ADR 0943 run to the residual targets 1e-8, by the default
//! path or, with the option `coupled`, by the coupled engine at the segregated fixed point. It speaks the protocol of
//! `speed_bench` (`<id> [out_dir] [option...]`, one line of JSON), so `scripts/speed_bench.py --exe` drives it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use serde_json::json;
use std::path::Path;
use std::time::Instant;

/// (id, file relative to the repository root, the algorithm of the file).
const CASES: [(&str, &str, &str); 2] = [
    ("c2", "bench/speed/c2_cavity128_simple.toml", "simple"),
    ("c4", "example-projects/wind-tunnel/cases/step-re400.toml", "simplec"),
];

/// The fields of the digest of ADR 0943.
const FIELDS: [&str; 9] = ["ux", "uy", "uz", "p", "T", "k", "omega", "epsilon", "nut"];

fn fnv(bytes: &[u8], acc: &mut u64) {
    for b in bytes {
        *acc ^= u64::from(*b);
        *acc = acc.wrapping_mul(0x0100_0000_01b3);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let id = args.first().map(String::as_str).unwrap_or("list");
    if id == "list" {
        println!("c2 c4");
        return;
    }
    let options: Vec<String> = args.iter().skip(2).cloned().collect();
    let coupled = options.iter().any(|o| o == "coupled");
    let (_, rel, alg) = CASES.iter().find(|c| c.0 == id).expect("c2 or c4");
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel);
    let mut text = std::fs::read_to_string(&path).expect("case file readable");
    // ADR 1097 amendment 2: the candidates of C2's converging default (k1 the library's SIMPLE factors, k2 SIMPLEC)
    let (k1, k2) = (options.iter().any(|o| o == "k1"), options.iter().any(|o| o == "k2"));
    assert!(!(k1 || k2) || id == "c2", "k1 and k2 are options of c2");
    let key = format!("algorithm = \"{alg}\"");
    assert!(text.contains(&key), "the file has {key}");
    if coupled {
        text = text.replace(&key, "algorithm = \"coupled\"");
    } else if k2 {
        text = text.replace(&key, "algorithm = \"simplec\"");
    }
    let t0 = Instant::now();
    let mut case = Case::parse_toml_in(&text, path.parent().expect("folder")).expect("case parses");
    let cap = if coupled { 500 } else { 20000 };
    if k1 {
        case.tree.set("solver.alpha_u", json!(0.7)).unwrap();
        case.tree.set("solver.alpha_p", json!(0.3)).unwrap();
    }
    case.tree.set("solver.tolerance_u", json!(1e-8)).unwrap();
    case.tree.set("solver.tolerance_p", json!(1e-8)).unwrap();
    case.tree.set("solver.max_iterations", json!(cap)).unwrap();
    let mut sim = Simulation::new(&case).unwrap_or_else(|d| panic!("simulation does not build: {d:?}"));
    if coupled {
        assert!(
            sim.set_coupled_segregated_fixed_point(k2 || *alg == "simplec"),
            "the opt-in applies"
        );
    }
    let t1 = Instant::now();
    let (mut steps, mut last) = (0, None);
    while steps < cap {
        let s = sim.step();
        steps += 1;
        let done = s.done;
        last = Some(s);
        if done
            || !(last
                .as_ref()
                .is_some_and(|s| s.res_u.is_finite() && s.res_p.is_finite()))
        {
            break;
        }
    }
    let t2 = Instant::now();
    let last = last.expect("one step");
    let mut acc = 0xcbf2_9ce4_8422_2325_u64;
    for f in FIELDS {
        if let Ok(v) = sim.field(f) {
            fnv(f.as_bytes(), &mut acc);
            for x in v {
                fnv(&x.to_bits().to_le_bytes(), &mut acc);
            }
        }
    }
    for x in sim.flux() {
        fnv(&x.to_bits().to_le_bytes(), &mut acc);
    }
    fnv(&(steps as u64).to_le_bytes(), &mut acc);
    println!(
        "{{\"id\": \"{id}\", \"options\": \"{}\", \"steps\": {steps}, \"converged\": {}, \"res_u\": {:e}, \"res_p\": {:e}, \"digest\": \"{acc:016x}\", \"setup_s\": {:.6}, \"run_s\": {:.6}}}",
        options.join(","),
        last.converged,
        last.res_u,
        last.res_p,
        (t1 - t0).as_secs_f64(),
        (t2 - t1).as_secs_f64()
    );
}
