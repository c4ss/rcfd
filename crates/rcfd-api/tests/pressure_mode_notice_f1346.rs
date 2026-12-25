//! F-1346 (ADR 1421), part 2: a steady run says once that its pressure mode grows. T1 the ramps of 58 and 60 degrees at viscosity
//! 0.1 that no set-up rule sees, T7 where nothing is said, the session. The ignored tests are the records T2 (the histories of
//! ADR 1377 and ADR 1414, `F1346_RECORDS`: a file with one line `csv<TAB>iteration or none` each) and C1 (the cost,
//! `F1346_CASE`), and T4 for the cases that `rcfd run` refuses (`F1346_LIST`: lines `name<TAB>case file`). The ramp is a
//! template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::pressure_mode::{Judge, ModeWatch};
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::sync::Mutex;

/// A ramp under a symmetry plane, as in ADR 1393.
const RAMP: &str = r#"[mesh]
generator = "@GEN@"
nx = 40
ny = 20
lx = 4.0
ly = @LY@
ramp_angle = @ANGLE@
ramp_start = 0.5
[physics]
nu = 0.1
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "symmetry"
[solver]
algorithm = "@ALG@"
velocity_correction = "@COR@"
convection = "upwind"
max_iterations = 600
"#;

fn ramp(angle: f64, algorithm: &str, correction: &str) -> String {
    RAMP.replace("@GEN@", "wedge_2d")
        .replace("@LY@", &format!("{:.2}", 3.5 * angle.to_radians().tan() + 1.0))
        .replace("@ANGLE@", &format!("{angle:.1}"))
        .replace("@ALG@", algorithm)
        .replace("@COR@", correction)
}

/// Runs a case; its outcome and its `pressure_mode` events.
fn run(text: &str) -> (RunOutcome, Vec<Value>) {
    let sim = Mutex::new(Simulation::new(&Case::parse_toml(text).unwrap()).unwrap());
    let mut seen = Vec::new();
    let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| {
        if e["event"] == "warning" && e["kind"] == "pressure_mode" {
            seen.push(e.clone());
        }
    });
    (out, seen)
}

#[test]
fn t1_the_two_ramps_are_noticed_once_before_the_guard() {
    for (angle, noticed, guard) in [(58.0, 61, 125), (60.0, 37, 77)] {
        // the iterations were recorded with the averaged component diagonal (ADR 1386)
        let averaged = "[solver]\ncomponent_diagonal = \"averaged\"\n";
        let (out, seen) = run(&ramp(angle, "simplec", "gradient").replace("[solver]\n", averaged));
        println!("T1 {angle}: {} at {}; {seen:?}", out.state, out.iterations);
        assert_eq!((out.state, out.iterations), ("diverged", guard));
        assert_eq!(seen.len(), 1, "{angle}");
        let e = &seen[0];
        assert_eq!(e["iteration"], noticed);
        assert!(e["cell"].as_u64().unwrap() < 800 && e["growth"].as_f64().unwrap() >= 1e4);
        assert_eq!(
            e["fix"],
            json!({"path": "solver.velocity_correction", "value": "face_flux"})
        );
        let patch = e["patch"].as_str().unwrap();
        assert!(["xmin", "xmax", "ymin", "ymax"].contains(&patch), "{patch}");
        let m = e["message"].as_str().unwrap();
        for part in [
            format!("noticed at iteration {noticed}"),
            format!("nearest patch \"{patch}\""),
            format!("in cell {}", e["cell"]),
            "set solver.velocity_correction = \"face_flux\"".into(),
        ] {
            assert!(m.contains(&part), "{part}: {m}");
        }
    }
}

#[test]
fn t7_nothing_is_said_where_the_advice_would_not_hold() {
    for (algorithm, correction) in [("simplec", "face_flux"), ("coupled", "gradient")] {
        let (out, seen) = run(&ramp(60.0, algorithm, correction));
        println!("T7 {algorithm} {correction}: {} at {}", out.state, out.iterations);
        assert!(seen.is_empty(), "{algorithm} {correction}");
    }
    let guard = "steady_divergence_guard = \"residual_growth\"\nmax_iterations";
    let (out, seen) = run(&ramp(60.0, "simplec", "gradient").replace("max_iterations", guard));
    println!("T7 opt-in stop: {} at {}", out.state, out.iterations);
    assert!(out.state == "diverged" && seen.is_empty());
    // a pressure that swings and grows by 30 % an iteration, on meshes below and above 45 degrees
    for (angle, noticed) in [(20.0, None), (60.0, Some(39))] {
        let sim = Simulation::new(&Case::parse_toml(&ramp(angle, "simplec", "gradient")).unwrap()).unwrap();
        let mut w = ModeWatch::default();
        let mut p = vec![0.0; sim.geom.n_cells()];
        let mut at = None;
        for n in 1..=100 {
            p.iter_mut()
                .enumerate()
                .for_each(|(c, p)| *p += (1.0 + c as f64) * (-1.3f64).powi(n));
            if w.observe(n as usize, &p, &sim.geom) {
                assert_eq!(at.replace(n), None, "said twice");
            }
        }
        assert_eq!(at, noticed, "{angle}");
        assert_eq!(w.found().map(|n| n.cell), noticed.map(|_| 799));
    }
}

#[test]
fn a_session_has_the_notice_in_its_log() {
    use rcfd_api::service::{Service, ServiceConfig};
    let svc = Service::new(ServiceConfig::default());
    let call = |m: &str, p: Value| svc.call(m, &p).unwrap_or_else(|e| panic!("{m}: {e:?}"));
    let s = call("session.create", json!({"toml": ramp(60.0, "simplec", "gradient")}))["session"].clone();
    call("run.start", json!({"session": s}));
    call("run.wait", json!({"session": s, "timeout_ms": 120_000}));
    let log = call("log.tail", json!({"session": s, "lines": 2000})).to_string();
    assert_eq!(
        log.matches("the pressure swings with a period of two").count(),
        1,
        "{log}"
    );
}

#[test]
#[ignore = "T2 of ADR 1421: reads the recorded histories named by F1346_RECORDS"]
fn t2_the_recorded_histories() {
    let list = std::fs::read_to_string(std::env::var("F1346_RECORDS").unwrap()).unwrap();
    let mut wrong = Vec::new();
    for line in list.lines() {
        let (file, want) = line.split_once('\t').unwrap();
        let text = std::fs::read_to_string(file).unwrap();
        let mut rows = text.lines();
        let head: Vec<&str> = rows.next().unwrap().split(',').collect();
        let col = |name: &str| head.iter().position(|h| *h == name).unwrap();
        let (n, product, swing) = (col("iteration"), col("alternation"), col("alternating_rms"));
        let mut judge = Judge::default();
        let got = rows.find_map(|r| {
            let v: Vec<f64> = r.split(',').map(|x| x.parse().unwrap_or(f64::NAN)).collect();
            judge.push(v[n] as usize, v[product], v[swing]).map(|_| v[n] as usize)
        });
        let got = got.map_or("none".to_string(), |n| n.to_string());
        println!("T2 {file}: {got}, expected {want}");
        if got != want {
            wrong.push(file.to_string());
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
#[ignore = "C1 of ADR 1421: the cost of the watch on the case F1346_CASE"]
fn c1_the_cost_of_the_watch() {
    let case = Case::load(std::path::Path::new(&std::env::var("F1346_CASE").unwrap())).unwrap();
    let mut sim = Simulation::new(&case).unwrap();
    let t0 = std::time::Instant::now();
    for _ in 0..10 {
        sim.step();
    }
    let step = t0.elapsed().as_secs_f64() / 10.0;
    let mut w = ModeWatch::default();
    let p = sim.pressure().values.clone();
    w.observe(1, &p, &sim.geom);
    let t0 = std::time::Instant::now();
    for n in 2..102 {
        w.observe(n, &p, &sim.geom);
    }
    let watch = t0.elapsed().as_secs_f64() / 100.0;
    println!(
        "C1 {} cells: iteration {step:.3} s, watch {watch:.2e} s, share {:.2e}",
        p.len(),
        watch / step
    );
    assert!(watch <= 0.01 * step);
}

#[test]
#[ignore = "T4 of ADR 1421, amendment 3: the cases of F1346_LIST through the loop of `rcfd run`"]
fn t4_cases_of_a_list() {
    for line in std::fs::read_to_string(std::env::var("F1346_LIST").unwrap())
        .unwrap()
        .lines()
    {
        let (name, file) = line.split_once('\t').unwrap();
        let (out, seen) = run(&std::fs::read_to_string(file).unwrap());
        println!("T4 {name}: {} at {}, notices {seen:?}", out.state, out.iterations);
    }
}
