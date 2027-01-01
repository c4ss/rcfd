//! ADR 1791 (F-1735): a run whose opening has two faces with `s + 1` and `s - 1` m/s, `s = 3 - 0.25 k` at step `k`. The
//! report `mass_weighted_average` of `ux` is `s + 1/s` there, and has no value at the steps 11, 12 and 13 (N3 to N5).

use rcfd_api::case::Case;
use rcfd_api::runctl::{drive, write_results, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_post::monitors::MonitorStore;
use serde_json::Value;
use std::sync::Mutex;

const STEPS: usize = 24;
const WITHOUT: [usize; 3] = [11, 12, 13];
const CASE: &str = r#"
[mesh]
generator = "channel_2d"
nx = 10
ny = 2
lx = 2.0
ly = 0.5
[physics]
nu = 0.01
[boundaries.inlet]
velocity = "fixed"
velocity_expression_x = "1 [m/s] * (3 - 25 * t / (1 [s]) + (0.25 [m] - y) / (0.125 [m]))"
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "piso"
convection = "upwind"
dt = 0.01
end_time = 0.24
[reports.mixed]
type = "mass_weighted_average"
patch = "inlet"
field = "ux"
[reports.plain]
type = "area_average"
patch = "inlet"
field = "ux"
"#;

fn s(k: usize) -> f64 {
    3.0 - 0.25 * k as f64
}

/// The run, stopped after `most` steps, with its step events.
fn run(text: &str, most: Option<usize>) -> (Simulation, Vec<Value>) {
    let sim = Mutex::new(Simulation::new(&Case::parse_toml(text).unwrap()).unwrap());
    let opts = RunOptions {
        max_steps: most,
        status_every: 1,
        status_monitors: true,
        ..RunOptions::default()
    };
    let mut lines = Vec::new();
    drive(&sim, &opts, &|| false, &mut |v| {
        if v["event"] == "iteration" {
            lines.push(v.clone());
        }
    });
    (sim.into_inner().unwrap(), lines)
}

#[test]
fn n3_the_value_by_hand_and_none_where_the_flow_turns() {
    let (sim, lines) = run(CASE, None);
    assert_eq!(lines.len(), STEPS);
    let plain = sim.monitors.get("plain").unwrap();
    assert_eq!(plain.y.len(), STEPS);
    for (i, y) in plain.y.iter().enumerate() {
        assert!((y - s(i + 1)).abs() < 1e-12, "step {}: {y}", i + 1);
    }
    let mixed = sim.monitors.get("mixed").unwrap();
    let with: Vec<usize> = (1..=STEPS).filter(|k| !WITHOUT.contains(k)).collect();
    assert_eq!(mixed.x.len(), with.len());
    for ((k, x), y) in with.iter().zip(&mixed.x).zip(&mixed.y) {
        assert_eq!(x.to_bits(), plain.x[k - 1].to_bits(), "step {k}");
        let want = s(*k) + 1.0 / s(*k);
        assert!((y - want).abs() <= 1e-12 * want.abs(), "step {k}: {y}, by hand {want}");
    }
    for (k, line) in (1..).zip(&lines) {
        let m = line["monitors"].as_object().unwrap();
        assert!(m.contains_key("mixed") && m["plain"].is_number(), "step {k}: {line}");
        assert_eq!(m["mixed"].is_null(), WITHOUT.contains(&k), "step {k}: {line}");
    }
}

#[test]
fn n4_what_is_written_and_said() {
    let (sim, _) = run(CASE, Some(12));
    let dir = std::env::temp_dir().join(format!("rcfd-f1735-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    write_results(&sim, &dir).unwrap();
    let read = |n: &str| std::fs::read_to_string(dir.join(n)).unwrap();
    let csv = read("monitors.csv");
    let doc: Value = serde_json::from_str(&read("monitors.json")).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();

    let mut rows = csv.lines();
    let at = rows.next().unwrap().split(',').position(|n| n == "mixed").unwrap();
    let cells: Vec<bool> = rows.map(|r| r.split(',').nth(at).unwrap().is_empty()).collect();
    assert_eq!(
        cells,
        (1..=12).map(|k| WITHOUT.contains(&k)).collect::<Vec<_>>(),
        "{csv}"
    );
    assert_eq!(doc["series"]["mixed"]["y"].as_array().unwrap().len(), 10);
    assert_eq!(MonitorStore::from_json(&doc).unwrap(), sim.monitors);

    let words = "no value: the net flow through inlet is 0 % of the flow both ways, less than a third";
    let said = sim.report_values().into_iter().find(|(n, _)| n == "mixed").unwrap().1;
    assert!(said.unwrap_err().contains(words));
    let html = sim.html_report();
    assert!(html.contains("Report mixed") && html.contains(words), "{html}");
    // and nothing of it when there is a value
    assert!(!run(CASE, Some(9)).0.html_report().contains("Report mixed"));
}

#[test]
fn n5_a_stop_condition_does_not_take_an_old_value() {
    let text = CASE.replace("end_time = 0.24\n", "end_time = 0.24\nmin_iterations = 11\n")
        + "[convergence.low]\nmonitor = \"mixed\"\ntype = \"below\"\ntolerance = 2.55\n";
    let (sim, lines) = run(&text, None);
    assert_eq!(lines.len(), 14, "{:?}", sim.stop_reason());
    assert!(
        sim.stop_reason().unwrap().contains("'low' met"),
        "{:?}",
        sim.stop_reason()
    );
    assert!((sim.monitors.last("mixed").unwrap() + 2.5).abs() < 1e-12);
}
