// ADR 1703: the record of this file, the primary ADR of its tests.
//! F-1622 (ADR 1703): means over the iterations of a steady run. V1 to V5 series in closed form, V6 the sums of a run, V7 the run is
//! the same with and without the table, V8 refusals, V9 restart,
//! V10 a run that ends before the window.

use rcfd_api::case::Case;
use rcfd_api::iteration_means::{period, repeat_error, summary, FILE};
use rcfd_api::runctl::write_results;
use rcfd_api::sim::Simulation;
use serde_json::Value;
use std::f64::consts::PI;
use std::path::PathBuf;

const C: f64 = 0.262;
const A: f64 = 0.0079;
const PHASE: f64 = 0.4;

fn sine(n: usize, p: f64, phase: f64) -> Vec<f64> {
    (0..n)
        .map(|i| C + A * (2.0 * PI * i as f64 / p + phase).sin())
        .collect()
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("no number: {v}"))
}

#[track_caller]
fn close(a: f64, b: f64, limit: f64) {
    assert!((a - b).abs() <= limit * b.abs(), "{a} and {b}");
}

#[test]
fn v1_period_of_a_sine() {
    let s = summary(&sine(166, 83.0, PHASE), 166);
    assert_eq!((&s["period"], &s["cycles"]), (&Value::from(83), &Value::from(2)), "{s}");
}

#[test]
fn v2_mean_in_closed_form() {
    let n = 200;
    let s = summary(&sine(n, 83.0, PHASE), n);
    // sum of sin(a i + b), i < n: sin(n a / 2) / sin(a / 2) * sin((n - 1) a / 2 + b)
    let a = 2.0 * PI / 83.0;
    let nf = n as f64;
    let sum = (nf * a / 2.0).sin() / (a / 2.0).sin() * ((nf - 1.0) * a / 2.0 + PHASE).sin();
    let plain = C + A * sum / nf;
    assert!(
        (plain - C).abs() > 1e-4 * C,
        "the plain mean must differ from the whole cycles"
    );
    close(num(&s["mean"]), plain, 1e-12);
    close(num(&s["mean_whole_cycles"]), C, 1e-12);
}

#[test]
fn v3_extremes() {
    let s = summary(&sine(160, 80.0, 0.0), 160);
    close(num(&s["min"]), C - A, 1e-12);
    close(num(&s["max"]), C + A, 1e-12);
}

#[test]
fn v4_no_period() {
    let mut state = 1u64;
    let noise = (0..300)
        .map(|_| {
            state = state * 48271 % 2_147_483_647;
            state as f64 / 2_147_483_647.0
        })
        .collect();
    let decay = |i: usize| 0.5f64.powf(i as f64 / 83.0);
    let rows: [(&str, Vec<f64>); 5] = [
        ("line", (0..200).map(|i| 0.1 * i as f64).collect()),
        ("constant", vec![0.6015; 200]),
        ("less than two cycles", sine(150, 83.0, PHASE)),
        (
            "half the amplitude per cycle",
            sine(166, 83.0, PHASE)
                .iter()
                .enumerate()
                .map(|(i, y)| C + (y - C) * decay(i))
                .collect(),
        ),
        ("no relation", noise),
    ];
    for (what, y) in rows {
        let s = summary(&y, y.len());
        assert!(s["period"].is_null(), "{what}: {s}");
        assert!(s["no_period"].as_str().is_some_and(|t| !t.is_empty()), "{what}: {s}");
        assert!(s.get("mean_whole_cycles").is_none(), "{what}: {s}");
    }
    let missing = summary(&sine(166, 83.0, PHASE), 170);
    assert!(missing["period"].is_null(), "{missing}");
}

#[test]
fn v5_a_slow_climb_shows_in_the_repeat_error() {
    let mut y = sine(332, 83.0, PHASE);
    for (i, v) in y.iter_mut().enumerate() {
        *v += 0.05 * A * i as f64 / 83.0;
    }
    let (p, r) = period(&y).unwrap();
    assert_eq!(p, 83);
    // the values one period apart differ by the climb alone
    let m = y.iter().sum::<f64>() / 332.0;
    let var = y.iter().map(|v| (v - m).powi(2)).sum::<f64>() / 332.0;
    close(r, 0.05 * A / (2.0 * var).sqrt(), 1e-3);
    assert_eq!(r.to_bits(), repeat_error(&y, 83).to_bits());
}

const CASE: &str = r#"
[mesh]
generator = "cavity_2d"
nx = 10
ny = 10
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 40
tolerance_u = 1e-14
tolerance_p = 1e-14
[reports.drag]
type = "force"
patch = "lid"
direction = [1.0, 0.0, 0.0]
"#;

fn with(extra: &str) -> String {
    format!("{CASE}{extra}")
}

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1622_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn steps(s: &mut Simulation, n: usize) {
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn v6_the_sums_of_a_run() {
    let mut s = sim(&with("[iteration_means]\nfrom = 11\nfields = [\"ux\", \"p\"]\n"));
    let mut sums = [vec![0.0; 100], vec![0.0; 100]];
    for i in 1..=40 {
        assert_eq!(s.field("ux_iteration_mean").is_ok(), i > 11, "before iteration {i}");
        steps(&mut s, 1);
        if i >= 11 {
            for (sum, name) in sums.iter_mut().zip(["ux", "p"]) {
                for (a, b) in sum.iter_mut().zip(s.field(name).unwrap()) {
                    *a += b;
                }
            }
        }
    }
    let res = &s.monitors.get("res_u").unwrap().y;
    assert!(res[39] < 1e-2 * res[0], "the run does not settle: {res:?}");
    for (sum, name) in sums.iter().zip(["ux", "p"]) {
        let mean = s.field(&format!("{name}_iteration_mean")).unwrap();
        for (a, b) in mean.iter().zip(sum) {
            assert!(
                (a - b / 30.0).abs() <= 1e-12 * (b / 30.0).abs(),
                "{name}: {a} and {}",
                b / 30.0
            );
        }
    }
    let dir = tmp("run");
    write_results(&s, &dir).unwrap();
    let doc: Value = serde_json::from_slice(&std::fs::read(dir.join(FILE)).unwrap()).unwrap();
    assert_eq!(
        doc["window"],
        serde_json::json!({"first": 11, "last": 40, "iterations": 30})
    );
    let y = &s.monitors.get("drag").unwrap().y[10..];
    let drag = &doc["reports"]["drag"];
    assert_eq!((y.len(), &drag["unit"]), (30, &Value::from("N")));
    close(num(&drag["mean"]), y.iter().sum::<f64>() / 30.0, 1e-12);
    close(
        num(&drag["min"]),
        y.iter().copied().fold(f64::INFINITY, f64::min),
        1e-12,
    );
    close(
        num(&drag["max"]),
        y.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        1e-12,
    );
    let vtu = String::from_utf8_lossy(&std::fs::read(dir.join("solution.vtu")).unwrap()).into_owned();
    for name in ["ux_iteration_mean", "p_iteration_mean", "\"U\"", "\"p\""] {
        assert!(vtu.contains(name), "{name} is not in solution.vtu");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn v6_the_last_iterations() {
    for (n, first, complete) in [(12, 29, true), (60, 1, false)] {
        let mut s = sim(&with(&format!("[iteration_means]\nlast = {n}\n")));
        steps(&mut s, 40);
        let doc = s.iteration_means().unwrap().to_json();
        assert_eq!(doc["window"]["first"], first, "{doc}");
        assert_eq!(doc["window"]["complete"], complete, "{doc}");
        let y = &s.monitors.get("drag").unwrap().y[first - 1..];
        close(
            num(&doc["reports"]["drag"]["mean"]),
            y.iter().sum::<f64>() / y.len() as f64,
            1e-12,
        );
    }
}

#[test]
fn v7_the_run_is_the_same_without_the_table() {
    let mut plain = sim(CASE);
    let mut means = sim(&with("[iteration_means]\nfrom = 5\nfields = [\"ux\", \"uy\", \"p\"]\n"));
    steps(&mut plain, 40);
    steps(&mut means, 40);
    for name in ["ux", "uy", "p"] {
        assert_eq!(
            bits(&plain.field(name).unwrap()),
            bits(&means.field(name).unwrap()),
            "{name}"
        );
    }
    assert_eq!(plain.monitors, means.monitors);
    assert!(means.field("uy_iteration_mean").is_ok());
    assert!(plain.iteration_means().is_none());
    let dir = tmp("plain");
    write_results(&plain, &dir).unwrap();
    assert!(!dir.join(FILE).exists());
    let vtu = std::fs::read(dir.join("solution.vtu")).unwrap();
    assert!(!String::from_utf8_lossy(&vtu).contains("iteration_mean"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn v10_a_run_that_ends_before_the_window_says_so() {
    let stop = "[convergence.settled]\nmonitor = \"res_u\"\ntype = \"below\"\ntolerance = 0.01\n";
    for (from, empty) in [(30, true), (5, false)] {
        let mut s = sim(&with(&format!(
            "{stop}[iteration_means]\nfrom = {from}\nfields = [\"ux\"]\n"
        )));
        let n = s.run(40);
        assert!(s.is_done() && n > 5 && n < 30, "{n} iterations: {:?}", s.stop_reason());
        let said: Vec<Value> = s
            .take_runtime_warnings()
            .into_iter()
            .filter(|w| w["kind"] == "iteration_means_empty")
            .collect();
        assert_eq!(said.len(), usize::from(empty), "{said:?}");
        let dir = tmp(&format!("early_{from}"));
        write_results(&s, &dir).unwrap();
        let doc: Value = serde_json::from_slice(&std::fs::read(dir.join(FILE)).unwrap()).unwrap();
        assert_eq!(doc["window"]["iterations"] == 0, empty, "{doc}");
        let vtu = std::fs::read(dir.join("solution.vtu")).unwrap();
        let named = String::from_utf8_lossy(&vtu).contains("ux_iteration_mean");
        assert_eq!(named, !empty);
        if empty {
            assert_eq!(
                (&said[0]["from"], &said[0]["iteration"]),
                (&Value::from(30), &Value::from(n))
            );
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn v8_refusals() {
    let piso = CASE.replace("\"simplec\"", "\"piso\"");
    let table = |t: &str| with(&format!("[iteration_means]\n{t}\n"));
    let rows = [
        (table(""), "iteration_means.from"),
        (table("from = 5\nlast = 5"), "iteration_means.from"),
        (table("last = 5\nfields = [\"p\"]"), "iteration_means.fields"),
        (table("from = 41"), "iteration_means.from"),
        (table("from = 5\nreports = [\"lift\"]"), "iteration_means.reports"),
        (table("from = 5\nfields = [\"nonsense\"]"), "iteration_means.fields"),
        (format!("{piso}[iteration_means]\nfrom = 5\n"), "iteration_means"),
        (table("from = 5\n[mesh.adapt]"), "iteration_means"),
    ];
    for (text, path) in rows {
        let found = match Case::parse_toml(&text) {
            Err(d) => d,
            Ok(c) => Simulation::new(&c)
                .err()
                .unwrap_or_else(|| panic!("not refused:\n{text}")),
        };
        assert!(found.iter().any(|d| d.path == path), "{path}: {found:?}");
    }
}

#[test]
fn v9_restart() {
    let dir = tmp("restart");
    let file = dir.join("r.rcfd");
    let late = with("[iteration_means]\nfrom = 25\nfields = [\"ux\"]\n");
    let mut whole = sim(&late);
    steps(&mut whole, 20);
    whole.save_restart(&file).unwrap();
    steps(&mut whole, 20);
    let mut next = sim(&late);
    next.load_restart(&file).unwrap();
    steps(&mut next, 20);
    let mean = |s: &Simulation| bits(&s.field("ux_iteration_mean").unwrap());
    assert_eq!(mean(&whole), mean(&next));
    let doc = |s: &Simulation| s.iteration_means().unwrap().to_json().to_string();
    assert_eq!(doc(&whole), doc(&next));
    let mut early = sim(&with("[iteration_means]\nfrom = 15\n"));
    let e = early.load_restart(&file).unwrap_err().to_string();
    assert!(
        e.contains("iteration_means.from = 15") && e.contains("iteration 20"),
        "{e}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
