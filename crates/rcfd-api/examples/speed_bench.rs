//! The benchmark set of ADR 0943: runs one simulation of the set, named by the first argument, and prints one line of
//! JSON with its name, the steps run, the wall time of the simulation inside the process and the digest D of its result
//! (FNV-1a 64 over the little-endian bytes of `f64::to_bits`, as `tests/baseline_hashes.rs` does).
//!
//! `cargo run -p rcfd-api --release --example speed_bench -- <id> [out_dir] [option...]`, `<id>` one of `c1` to `c11`,
//! `s1` to `s6`, or `list`. `out_dir` is where a solid case writes its files (default: a folder of the system's temporary
//! directory). The options after it are the opt-ins of ADR 0943 (`amg`: O1, `cuda`: O2 in a build with the feature `cuda`) and the input changes of its checks
//! (`converge`: the run of A1, `tol_p_1e-5`: the negative control N1), and for a case with `[nonlinear]` the option
//! `modified_newton` of ADR 1100 (F-1134). `scripts/speed_bench.py` is the driver that runs the set and measures the process
//! CPU time.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_api::solid_case::{nonlinear_vtu_string, run_nonlinear, run_solid_case_any, SolidCase};
use rcfd_fem::builders::hex_box;
use rcfd_fem::material::HyperelasticEnergy;
use rcfd_fem::nl_transient::{Integrator, NlTransientOptions};
use rcfd_fem::transient::{LoadHistory, LoadTable};
use rcfd_fem::{Constraint, Material, SolidModel};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// (id, file relative to the repository root, steps).
const FLOW: [(&str, &str, usize); 11] = [
    ("c1", "example-projects/quick-start/cases/cavity-re100.toml", 300),
    ("c2", "bench/speed/c2_cavity128_simple.toml", 100),
    ("c3", "example-projects/quick-start/cases/heated-cavity-ra1e4.toml", 200),
    ("c4", "example-projects/wind-tunnel/cases/step-re400.toml", 200),
    ("c5", "bench/speed/c5_flat_plate.toml", 200),
    ("c6", "cases/channel/sst_channel.toml", 300),
    ("c7", "example-projects/wind-tunnel/cases/naca0012-aoa4.toml", 50),
    ("c8", "example-projects/wind-tunnel/cases/cylinder-re100.toml", 40),
    ("c9", "cases/rotating_channel/rotating_channel.toml", 300),
    ("c10", "example-projects/axial-fan/cases/fan01-passage-upwind.toml", 5),
    ("c11", "bench/speed/c11_sliding_annulus.toml", 8),
];

/// (id, solid case file relative to the repository root).
const SOLID: [(&str, &str); 5] = [
    ("s1", "bench/speed/s1_static_hex8.toml"),
    ("s2", "bench/speed/s2_static_tet10_amg.toml"),
    ("s3", "bench/speed/s3_modal_hex8.toml"),
    ("s4", "crates/rcfd-api/tests/solid_cases_si/nonlinear_block16.toml"),
    ("s5", "crates/rcfd-api/tests/solid_cases_si/transient_bar_fine.toml"),
];

/// The fields of a flow result that enter the digest, where the simulation has them.
const FIELDS: [&str; 9] = ["ux", "uy", "uz", "p", "T", "k", "omega", "epsilon", "nut"];

fn fnv_f64(values: &[f64], acc: &mut u64) {
    for x in values {
        fnv_bytes(&x.to_bits().to_le_bytes(), acc);
    }
}

fn fnv_bytes(bytes: &[u8], acc: &mut u64) {
    for b in bytes {
        *acc ^= u64::from(*b);
        *acc = acc.wrapping_mul(0x0100_0000_01b3);
    }
}

const FNV0: u64 = 0xcbf2_9ce4_8422_2325;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One flow benchmark: (steps run, digest, set-up seconds, run seconds).
fn flow(rel: &str, steps: usize, options: &[String]) -> (usize, u64, f64, f64) {
    let path = root().join(rel);
    let mut text = std::fs::read_to_string(&path).expect("case file readable");
    if options.iter().any(|o| o == "converge") {
        text = converge(&text);
    }
    if options.iter().any(|o| o == "tol_p_1e-5") {
        assert!(
            text.contains("tolerance_p = 1e-6"),
            "N1 needs tolerance_p = 1e-6 in the file"
        );
        text = text.replace("tolerance_p = 1e-6", "tolerance_p = 1e-5");
    }
    if options.iter().any(|o| o == "cuda") {
        // O2 of ADR 0943: the existing case key of ADR 0038 (a build with the feature `cuda`)
        text.push_str("\n[linear_solver]\ndevice = \"cuda\"\n");
    }
    let t0 = Instant::now();
    let base = path.parent().expect("file has a folder");
    let case = Case::parse_toml_in(&text, base).unwrap_or_else(|d| panic!("case does not parse: {d:?}"));
    let mut sim = Simulation::new(&case).unwrap_or_else(|d| panic!("simulation does not build: {d:?}"));
    apply_opt_ins(&mut sim, options);
    let t1 = Instant::now();
    let steps = if options.iter().any(|o| o == "converge") {
        20000
    } else {
        steps
    };
    let n = sim.run(steps);
    let t2 = Instant::now();
    let mut acc = FNV0;
    for f in FIELDS {
        if let Ok(v) = sim.field(f) {
            fnv_bytes(f.as_bytes(), &mut acc);
            fnv_f64(&v, &mut acc);
        }
    }
    fnv_f64(sim.flux(), &mut acc);
    fnv_bytes(&(n as u64).to_le_bytes(), &mut acc);
    if let Ok(dir) = std::env::var("RCFD_BENCH_FIELDS") {
        // A1, A3: the converged fields written for the comparison of two routes (not part of the digest)
        let mut out = String::new();
        for f in ["ux", "uy", "p"] {
            let v = sim.field(f).expect("field");
            out.push_str(f);
            for x in v {
                out.push_str(&format!(" {x:e}"));
            }
            out.push('\n');
        }
        std::fs::write(Path::new(&dir).join("fields.txt"), out).expect("fields written");
    }
    (n, acc, (t1 - t0).as_secs_f64(), (t2 - t1).as_secs_f64())
}

/// The run of A1: residual targets 1e-12, the iteration cap 20000.
fn converge(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let key = line.split('=').next().unwrap_or("").trim();
        if ["tolerance_u", "tolerance_p", "max_iterations"].contains(&key) {
            continue;
        }
        out.push_str(line);
        out.push('\n');
        if line.trim() == "[solver]" {
            out.push_str("tolerance_u = 1e-12\ntolerance_p = 1e-12\nmax_iterations = 20000\n");
        }
    }
    out
}

/// The opt-ins of ADR 0943 named on the command line.
fn apply_opt_ins(sim: &mut Simulation, options: &[String]) {
    for o in options {
        match o.as_str() {
            "converge" | "tol_p_1e-5" | "cuda" => {}
            "amg" => assert!(
                sim.set_steady_amg_pressure(true),
                "O1 applies to the steady engine only"
            ),
            other => panic!("unknown option {other}"),
        }
    }
}

/// One solid benchmark: (1, digest of the files written, 0, run seconds).
fn solid(rel: &str, out: &Path) -> (usize, u64, f64, f64) {
    let _ = std::fs::remove_dir_all(out);
    std::fs::create_dir_all(out).expect("out dir");
    let t0 = Instant::now();
    run_solid_case_any(root().join(rel), Some(out)).unwrap_or_else(|d| panic!("solid case failed: {d:?}"));
    let t1 = Instant::now();
    let mut files: Vec<PathBuf> = std::fs::read_dir(out)
        .expect("out dir")
        .map(|e| e.expect("entry").path())
        .collect();
    files.sort();
    let mut acc = FNV0;
    for f in files {
        fnv_bytes(f.file_name().expect("name").to_string_lossy().as_bytes(), &mut acc);
        fnv_bytes(&std::fs::read(&f).expect("file readable"), &mut acc);
    }
    (1, acc, 0.0, (t1 - t0).as_secs_f64())
}

/// A solid case with `[nonlinear]` run with modified Newton (ADR 1100 D5): the setup of the file with the option set, the
/// driver, then the `.vtu` and the report written as `run_solid_case_any` names them; the digest as in [`solid`].
fn solid_modified_newton(rel: &str, out: &Path) -> (usize, u64, f64, f64) {
    let _ = std::fs::remove_dir_all(out);
    std::fs::create_dir_all(out).expect("out dir");
    let t0 = Instant::now();
    let mut setup = SolidCase::load(root().join(rel))
        .and_then(|c| c.build())
        .unwrap_or_else(|d| panic!("solid case failed: {d:?}"));
    let nl = setup.nonlinear.as_mut().expect("a case with [nonlinear]");
    nl.options = nl.options.clone().modified_newton(true);
    let run = run_nonlinear(setup).unwrap_or_else(|d| panic!("solid case failed: {d:?}"));
    if !run.setup.vtu.is_empty() {
        let text = nonlinear_vtu_string(&run.setup.model, &run.result).expect("vtu");
        std::fs::write(out.join(&run.setup.vtu), text).expect("vtu written");
    }
    if !run.setup.report.is_empty() {
        let report = serde_json::to_string_pretty(&run.report).expect("report");
        std::fs::write(out.join(&run.setup.report), report).expect("report written");
    }
    let t1 = Instant::now();
    let mut files: Vec<PathBuf> = std::fs::read_dir(out)
        .expect("out dir")
        .map(|e| e.expect("entry").path())
        .collect();
    files.sort();
    let mut acc = FNV0;
    for f in files {
        fnv_bytes(f.file_name().expect("name").to_string_lossy().as_bytes(), &mut acc);
        fnv_bytes(&std::fs::read(&f).expect("file readable"), &mut acc);
    }
    (1, acc, 0.0, (t1 - t0).as_secs_f64())
}

/// S6: a neo-Hookean Hex8 cantilever 8 x 2 x 2 (4 x 1 x 1 m) clamped at xmin with a tip load in y, 40 steps of the
/// average-acceleration method (`NlTransientOptions::new(1e-2)`), from rest.
fn s6() -> (usize, u64, f64, f64) {
    let t0 = Instant::now();
    let mesh = hex_box([0.0; 3], [4.0, 1.0, 1.0], [8, 2, 2]).expect("mesh");
    let mut m = SolidModel::new(mesh);
    let energy = HyperelasticEnergy::neo_hookean(1.0e6, 1.0e7).expect("energy");
    m.add_material("all", Material::hyperelastic(energy, 1000.0).expect("material"))
        .expect("material added");
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0))
            .expect("constraint");
    }
    let dofs = m.dof_map();
    let n = dofs.n_equations();
    let mut pattern = vec![0.0; n];
    for &nd in m.mesh().node_set("xmax").expect("xmax") {
        pattern[dofs.equation(nd, 1).expect("free dof")] = 1.0e3;
    }
    let loads = [LoadHistory::new(
        pattern,
        LoadTable::constant(1.0, 0.0, 10.0).expect("table"),
    )];
    let mut it = Integrator::new(&m, &loads, &NlTransientOptions::new(1e-2)).expect("integrator");
    it.start(0.0, &vec![0.0; n], &vec![0.0; n]).expect("start");
    let t1 = Instant::now();
    let steps = 40;
    it.run(steps).expect("steps");
    let t2 = Instant::now();
    let mut acc = FNV0;
    fnv_f64(&it.displacement().expect("u"), &mut acc);
    fnv_f64(&it.velocity().expect("v"), &mut acc);
    fnv_f64(&it.acceleration().expect("a"), &mut acc);
    (steps as usize, acc, (t1 - t0).as_secs_f64(), (t2 - t1).as_secs_f64())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let id = args.first().map(String::as_str).unwrap_or("list");
    if id == "list" {
        let ids: Vec<&str> = FLOW
            .iter()
            .map(|f| f.0)
            .chain(SOLID.iter().map(|s| s.0))
            .chain(["s6"])
            .collect();
        println!("{}", ids.join(" "));
        return;
    }
    let out = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("rcfd_speed_bench"))
        .join(id);
    let options: Vec<String> = args.iter().skip(2).cloned().collect();
    let (steps, digest, setup, run) = if let Some((_, rel, n)) = FLOW.iter().find(|f| f.0 == id) {
        flow(rel, *n, &options)
    } else if let Some((_, rel)) = SOLID.iter().find(|s| s.0 == id) {
        if options.iter().any(|o| o == "modified_newton") {
            solid_modified_newton(rel, &out)
        } else {
            solid(rel, &out)
        }
    } else if id == "s6" {
        s6()
    } else {
        panic!("unknown benchmark {id}");
    };
    println!(
        "{{\"id\": \"{id}\", \"options\": \"{}\", \"steps\": {steps}, \"digest\": \"{digest:016x}\", \"setup_s\": {setup:.6}, \"run_s\": {run:.6}}}",
        options.join(",")
    );
}
