//! ADR 1408 (F-1335): the pre-run pressure-lag estimate of SV301 stops early only when the warning is out of the question,
//! and an estimate that does not stop has the bits of the full one. A4 is the fast check, A2 (every tracked case file and
//! the cylinders of ADR 0154, 0160 and 1384) and A1 (the time at 1.5 million cells) are records.

use rcfd_api::case::Case;
use rcfd_api::rules::lag_preflight_rule;
use rcfd_api::sim::{LagPreflight, Simulation, LAG_PREFLIGHT_ITERATIONS};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `cylinder-re100.toml`, with another mesh and step where `(nx, ny, steps per unit time)` is given.
fn cylinder(at: Option<(usize, usize, f64)>, grading: Option<f64>) -> Case {
    let p = root().join("example-projects/wind-tunnel/cases/cylinder-re100.toml");
    let mut c = Case::parse_toml(&std::fs::read_to_string(p).unwrap()).unwrap();
    if let Some((nx, ny, per)) = at {
        c.set("mesh.nx", json!(nx)).unwrap();
        c.set("mesh.ny", json!(ny)).unwrap();
        c.set("solver.dt", json!(1.0 / per)).unwrap();
    }
    if let Some(g) = grading {
        c.set("mesh.grading", json!(g)).unwrap();
    }
    c
}

/// The full and the settled estimate of `sim`, `None` where SV301 does not apply.
fn both(sim: &Simulation) -> Option<(LagPreflight, LagPreflight)> {
    let full = sim.pressure_lag_preflight();
    let settled = sim.pressure_lag_settled();
    assert_eq!(full.is_some(), settled.is_some());
    full.zip(settled)
}

/// The same decision; the same bits unless the settled estimate stopped early, which it does only without a warning.
fn agree(full: &LagPreflight, settled: &LagPreflight) -> bool {
    let warns = [full, settled].map(|p| lag_preflight_rule(p).is_some());
    let bits = |p: &LagPreflight| (p.rho.to_bits(), p.step, p.cell, p.position.map(f64::to_bits));
    let stopped = settled.iterations < LAG_PREFLIGHT_ITERATIONS;
    warns[0] == warns[1] && (bits(full) == bits(settled) || (stopped && !warns[0]))
}

#[test]
fn a4_a_clear_case_stops_early_and_a_warning_keeps_its_bits() {
    let small = Simulation::new(&cylinder(None, None)).unwrap();
    let (f, s) = both(&small).expect("applies");
    println!(
        "A4: committed cylinder rho {:.4}, stopped at {} with {:.4}",
        f.rho, s.iterations, s.rho
    );
    let k1 = Simulation::new(&cylinder(Some((64, 256, 64.0)), None)).unwrap();
    let (kf, ks) = both(&k1).expect("applies");
    println!(
        "A4: K1 rho {:.4}, settled {:.4} after {}",
        kf.rho, ks.rho, ks.iterations
    );
    assert!(agree(&f, &s) && s.iterations <= 20);
    assert!(agree(&kf, &ks) && ks.iterations == LAG_PREFLIGHT_ITERATIONS);
    assert!(lag_preflight_rule(&ks).is_some());
}

fn tomls(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for p in rd.flatten().map(|e| e.path()) {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if p.is_dir() {
            if !["target", "node_modules", ".git", ".claude"].contains(&name.as_str()) {
                tomls(&p, out);
            }
        } else if name.ends_with(".toml") {
            out.push(p);
        }
    }
}

#[test]
#[ignore = "ADR 1408 A2, a record: every tracked case file and 21 cylinders, about 4 minutes"]
fn a2_no_tracked_case_changes_its_decision() {
    let mut files = Vec::new();
    tomls(&root(), &mut files);
    files.sort();
    let mut cases: Vec<(String, Case)> = Vec::new();
    for p in &files {
        let Ok(text) = std::fs::read_to_string(p) else { continue };
        if let Ok(c) = Case::parse_toml_in(&text, p.parent().unwrap()) {
            cases.push((p.strip_prefix(root()).unwrap().to_string_lossy().replace('\\', "/"), c));
        }
    }
    let mut at = vec![(64, 48, 16.0), (128, 96, 32.0), (192, 192, 64.0)];
    at.extend([64.0, 256.0].map(|d| (256, 256, d)));
    at.extend([32.0, 64.0, 128.0, 192.0, 256.0, 384.0, 512.0, 1024.0].map(|d| (64, 256, d)));
    at.extend([32.0, 64.0, 128.0, 256.0].map(|d| (64, 192, d)));
    at.extend([32.0, 64.0, 128.0].map(|d| (64, 320, d)));
    for a in at {
        cases.push((format!("cylinder {a:?}"), cylinder(Some(a), None)));
    }
    cases.push((
        "cylinder 256 x 256, grading 10.88".into(),
        cylinder(Some((256, 256, 64.0)), Some(10.88)),
    ));
    let (mut rows, mut bad, mut warn, mut early) = (Vec::new(), 0, 0, 0);
    for (name, c) in cases {
        let Some((f, s)) = Simulation::new(&c).ok().and_then(|sim| both(&sim)) else {
            continue;
        };
        let ok = agree(&f, &s);
        bad += !ok as usize;
        warn += lag_preflight_rule(&f).is_some() as usize;
        early += (s.iterations < LAG_PREFLIGHT_ITERATIONS) as usize;
        rows.push((
            (f.rho / rcfd_api::rules::SV301_LEVEL).ln().abs(),
            format!("  {name}: rho {:.4}, iterations {}, agree {ok}", f.rho, s.iterations),
        ));
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.iter().for_each(|r| println!("{}", r.1));
    let met = bad == 0 && warn >= 10 && early >= 10;
    println!(
        "A2: {} set-ups, {bad} disagree (limit 0); {warn} warn, {early} stop early (each at least 10): {}",
        rows.len(),
        if met { "met" } else { "MISSED" }
    );
    assert!(met);
}

#[test]
#[ignore = "ADR 1408 A1, a heavy record: four estimates on 1.5 million cells, about 8 minutes"]
fn a1_the_settled_estimate_takes_a_third_at_most() {
    let n = 1225;
    let c = Case::parse_toml(&format!(
        "title = \"f1335\"\n[mesh]\ngenerator = \"cavity_2d\"\nnx = {n}\nny = {n}\n[physics]\nnu = 0.01\n\
         [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\n\
         velocity = \"fixed\"\n[solver]\nalgorithm = \"piso\"\nn_correctors = 2\ndt = {}\nend_time = 1.0\n",
        0.002 * 160.0 / n as f64
    ))
    .unwrap();
    let sim = Simulation::new(&c).unwrap();
    let time = |settled: bool| {
        let t0 = Instant::now();
        let p = if settled {
            sim.pressure_lag_settled()
        } else {
            sim.pressure_lag_preflight()
        };
        let (t, p) = (t0.elapsed().as_secs_f64(), p.unwrap());
        println!(
            "  settled {settled}: {t:.1} s, rho {:.5} after {} iterations",
            p.rho, p.iterations
        );
        (t, p)
    };
    let mut met = true;
    for order in [[false, true], [true, false]] {
        let mut r = order.map(|s| (s, time(s)));
        r.sort_by_key(|x| x.0);
        let ratio = r[1].1 .0 / r[0].1 .0;
        println!("A1: settled over full {ratio:.3} (limit 0.333)");
        met &= ratio <= 1.0 / 3.0 && agree(&r[0].1 .1, &r[1].1 .1);
    }
    assert!(met);
}
