//! F-1340 (ADR 1534): a run whose turbulence quantities ran away says so wherever its end is read. Rows O1, O2, S1, T1, C1, R1
//! and L, with the limits registered in ADR 1534 before this file existed. The annulus (`annulus.in`, 30 steps) runs away at step
//! 23 and the channel at iteration 3 with `linear_upwind` for the turbulence (ADR 1415). The controls are the annulus with
//! `tvd_van_leer`, which ends well, and the channel with `upwind` at its cap of 5, which only did not converge.

use rcfd_api::case::Case;
use rcfd_api::design::case_eval::{run_case, RunLimits};
use rcfd_api::runctl::{self, exit, RunOptions, RunOutcome};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use rcfd_api::turbulence_range::RangeWatch;
use rcfd_api::{chain, study};
use rcfd_fv::{ScalarField, VectorField};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;

const FIELD: &str = "turbulence_runaway";

fn annulus(scheme: &str) -> String {
    include_str!("turbulence_runaway_said_f1340/annulus.in").replace("@SCHEME@", scheme)
}

/// The steady channel of 20 by 1 of ADR 1415, row R6; `scheme` is a key so that this text is a template.
fn channel(scheme: &str) -> String {
    format!(
        r#"[mesh]
generator = "box_2d"
nx = 160
ny = 64
lx = 20.0
ly = 1.0
[physics]
nu = 1e-4
rho = 1.0
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
turbulence = "inlet"
turbulence_spec = "values"
k_value = 0.005
omega_value = 5.0
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.ymin]
velocity = "fixed"
turbulence = "wall"
[boundaries.ymax]
velocity = "fixed"
turbulence = "wall"
[solver]
algorithm = "simplec"
convection = "linear_upwind"
max_iterations = 5
tolerance_u = 1e-9
tolerance_p = 1e-9
[turbulence]
model = "k_omega_sst"
stop_on_runaway = false
convection = "{scheme}"
"#
    )
}

fn case(text: &str) -> Case {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let errors = case.semantic_errors();
    assert!(errors.is_empty(), "{errors:?}\n{text}");
    case
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn drive(text: &str) -> (RunOutcome, Vec<Value>, Simulation) {
    let s = Mutex::new(sim(text));
    let mut events = Vec::new();
    let out = runctl::drive(&s, &RunOptions::default(), &|| false, &mut |e| events.push(e.clone()));
    (out, events, s.into_inner().unwrap())
}

fn summary(events: &[Value]) -> Value {
    let text: Vec<String> = events.iter().map(Value::to_string).collect();
    runctl::summarize_stream(&text.join("\n")).unwrap()
}

fn is_record(place: &str, r: &Value, step: usize) {
    assert_eq!(
        (&r["quantity"], &r["step"]),
        (&json!("omega"), &json!(step)),
        "{place}: {r}"
    );
    assert!(
        r["value"].as_f64().unwrap() > r["limit"].as_f64().unwrap(),
        "{place}: {r}"
    );
    let m = r["message"].as_str().unwrap();
    assert!(
        m.starts_with("omega has run away: ") && m.contains("are not a solution"),
        "{place}: {m}"
    );
}

fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("f1340_said").join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn o1_the_end_of_a_runaway_has_the_record_and_keeps_state_and_code() {
    for (text, state, code, step) in [
        (annulus("linear_upwind"), "finished", exit::OK, 23),
        (channel("linear_upwind"), "not_converged", exit::NOT_CONVERGED, 3),
    ] {
        let (out, events, _) = drive(&text);
        println!("O1 {} {}: {}", out.state, out.exit_code, out.reason);
        assert_eq!((out.state, out.exit_code), (state, code));
        let said = out.to_json()[FIELD].clone();
        is_record("outcome", &said, step);
        assert_eq!(events.last().unwrap()[FIELD], said, "the finish event");
        let read = summary(&events);
        assert_eq!(read[FIELD], said, "the summary of the stream");
        assert_eq!((&read["state"], &read["exit_code"]), (&json!(state), &json!(code)));
    }
}

#[test]
fn o2_a_good_run_and_one_that_did_not_converge_have_no_record() {
    for (text, state, code) in [
        (annulus("tvd_van_leer"), "finished", exit::OK),
        (channel("upwind"), "not_converged", exit::NOT_CONVERGED),
    ] {
        let (out, events, _) = drive(&text);
        println!("O2 {} {}: {}", out.state, out.exit_code, out.reason);
        assert_eq!((out.state, out.exit_code), (state, code));
        assert!(out.turbulence_runaway.is_none());
        let all = format!("{} {} {}", out.to_json(), json!(events), summary(&events));
        assert!(!all.contains(FIELD) && !all.contains("run away"), "{state}");
    }
}

#[test]
fn s1_a_session_that_ran_away_has_not_converged_and_has_the_record() {
    let svc = Service::new(ServiceConfig::default());
    let call = |m: &str, p: Value| svc.call(m, &p).unwrap_or_else(|e| panic!("{m}: {e:?}"));
    for (text, step, converged) in [
        (annulus("linear_upwind"), Some(23), false),
        (channel("linear_upwind"), Some(3), false),
        (annulus("tvd_van_leer"), None, true),
        (channel("upwind"), None, false),
    ] {
        for way in ["run.start", "run.step", "run.headless"] {
            let s = call("session.create", json!({ "toml": text }))["session"].clone();
            let place = format!("{way} {s} {step:?}");
            let args = if way == "run.step" {
                json!({"session": s, "count": 40})
            } else {
                json!({ "session": s })
            };
            let answer = call(way, args);
            let status = call("run.wait", json!({"session": s, "timeout_ms": 600_000}));
            assert_eq!(status["state"], "finished", "{place}: {status}");
            assert_eq!(status["converged"], json!(converged), "{place}");
            let polled = call("events.poll", json!({"after": 0, "session": s, "limit": 5000}));
            let events = polled["events"].as_array().unwrap();
            let end = events.iter().find(|e| e["kind"] == "finished").unwrap();
            assert_eq!(end["data"]["converged"], json!(converged), "{place}");
            let list = call("session.list", json!({}));
            let rows = list["sessions"].as_array().unwrap();
            let row = rows.iter().find(|r| r["session"] == s).unwrap();
            if let Some(step) = step {
                is_record(&place, &status[FIELD], step);
                assert_eq!(end["data"][FIELD], status[FIELD], "{place}: event");
                assert_eq!(row[FIELD], status[FIELD], "{place}: row");
                if way == "run.headless" {
                    assert_eq!(answer["outcome"][FIELD], status[FIELD], "{place}: outcome");
                }
            } else {
                let all = format!("{answer} {status} {end} {row}");
                assert!(!all.contains(FIELD), "{place}: {all}");
            }
        }
    }
}

#[test]
fn t1_a_study_and_a_design_point_name_the_run_that_ran_away() {
    let text = annulus("linear_upwind")
        + "[reports.k]\ntype = \"volume_average\"\nfield = \"k\"\n[study]\noutputs = [\"k\"]\n\
           [study.parameters.scheme]\npath = \"turbulence.convection\"\nstrings = [\"linear_upwind\", \"tvd_van_leer\"]\n";
    let base = case(&text);
    let opts = study::StudyOptions {
        out_dir: scratch("study"),
        no_fields: true,
        ..Default::default()
    };
    let out = study::run_study(&base, &opts, &mut |_| {}).unwrap();
    let table = std::fs::read_to_string(opts.out_dir.join("table.csv")).unwrap();
    println!("T1 {table}");
    assert_eq!((out.exit_code, out.failed), (exit::OK, 0));
    let ran_away = |m: &str| m.contains("omega has run away: ") && m.contains(" at step 23,");
    assert!(ran_away(&out.rows[0].message), "{}", out.rows[0].message);
    assert_eq!(out.rows[1].message, "");
    assert!(out.rows.iter().all(|r| r.status == "ok" && r.exit_code == exit::OK));
    assert_eq!(table.matches("has run away").count(), 1);

    let point = run_case(&base, None, &RunLimits::default());
    assert_eq!((point.state.as_str(), point.status().name()), ("finished", "converged"));
    assert!(ran_away(&point.message), "{}", point.message);
    let good = run_case(&case(&annulus("tvd_van_leer")), None, &RunLimits::default());
    assert_eq!((good.state.as_str(), good.message.as_str()), ("finished", ""));
}

#[test]
fn c1_a_chain_names_the_stage_that_ran_away() {
    for first in ["linear_upwind", "tvd_van_leer"] {
        // the second stage starts afresh and stays in range: only the closing event of the chain can name the first one
        let text = channel(first)
            + "[chain]\nsequence = [\"a\", \"b\"]\n[chain.stages.a]\nallow_unconverged = true\n[chain.stages.b]\nrestart = \"none\"\n\
               allow_unconverged = true\nset = [\"turbulence.convection=\\\"upwind\\\"\"]\n";
        let mut events = Vec::new();
        let out = chain::run_chain(
            &case(&text),
            &RunOptions::default(),
            &scratch(first),
            &|| false,
            &mut |e| events.push(e.clone()),
        );
        assert_eq!((out.exit_code, out.stages.len()), (exit::OK, 2), "{events:?}");
        let of = |kind: &str| -> Vec<&Value> { events.iter().filter(|e| e["event"] == kind).collect() };
        let (stages, end) = (of("stage_finish"), of("chain_finish")[0]);
        assert!(stages[1].get(FIELD).is_none());
        if first == "linear_upwind" {
            is_record("stage", &stages[0][FIELD], 3);
            is_record("chain", &end[FIELD], 3);
            assert_eq!(end[FIELD]["stage"], "a");
            assert_eq!(summary(&events)[FIELD], end[FIELD]);
        } else {
            assert!(stages[0].get(FIELD).is_none() && end.get(FIELD).is_none());
            assert!(summary(&events).get(FIELD).is_none());
        }
    }
}

const STRESSES: [&str; 6] = ["Rxx", "Ryy", "Rzz", "Rxy", "Rxz", "Ryz"];

fn stress_box() -> String {
    // a template: `model` goes in by name
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 4\nperiodic_x = true\nperiodic_y = true\n[physics]\nnu = 0.001\n\
         [solver]\nalgorithm = \"piso\"\nconvection = \"upwind\"\ndt = 0.0001\nend_time = 1.0\n\
         [turbulence]\nmodel = \"{}\"\nk_initial = 1.0\nepsilon_initial = 1.0\n",
        "rsm"
    )
}

#[test]
fn r1_the_stresses_have_the_limit_of_a_covariance() {
    let s = sim(&stress_box());
    let g = &s.geom;
    // the speed is that of the step before: k = 1 at the start, so every stress may be 1000 times 2 with the flow at rest, and 1000 times 2 * 3^2 at speed 3
    for (speed, limit) in [(0.0, 2e3), (3.0, 1.8e4)] {
        let u = VectorField::uniform("U", g, [speed, 0.0, 0.0]);
        for (i, name) in STRESSES.iter().enumerate() {
            for (value, found) in [(0.999, false), (-0.999, false), (1.001, true), (-1.001, true)] {
                let start = |n: usize| if n < 3 { 2.0 / 3.0 } else { 0.0 };
                let mut r: Vec<_> = (0..6).map(|n| ScalarField::uniform(STRESSES[n], g, start(n))).collect();
                let mut w = RangeWatch::default();
                let of = |r: &[ScalarField], w: &mut RangeWatch, step: usize| {
                    let f: Vec<_> = STRESSES.iter().copied().zip(r).collect();
                    if step == 0 {
                        w.start(g, &[], &f);
                        return false;
                    }
                    w.observe(g, &u, &f, step)
                };
                of(&r, &mut w, 0);
                assert!(!of(&r, &mut w, 1), "{name}: the start");
                r[i].values[7] = value * limit;
                assert_eq!(of(&r, &mut w, 2), found, "{name} {value} {speed}");
                if let Some(x) = w.found() {
                    assert_eq!((x.quantity.as_str(), x.cell, x.step), (*name, 7, 2));
                    assert!((x.limit / limit - 1.0).abs() < 1e-12, "{}", x.limit);
                }
            }
        }
    }
}

#[test]
fn r1_a_run_with_the_stress_model_names_the_stress() {
    let mut s = sim(&stress_box());
    for _ in 0..3 {
        s.step();
    }
    assert!(s.turbulence_runaway().is_none());
    let top = |v: Vec<f64>| v.into_iter().fold(0.0, f64::max);
    let before = top(s.field("speed").unwrap());
    let f = s.turbulence_model_mut().unwrap().scalar_mut("Rxy").unwrap();
    f.values.fill(-1e12);
    s.step();
    let r = s.turbulence_runaway().expect("not seen");
    println!("R1 {}", r.message());
    // the slow pressure strain makes normal stresses of 3.5e19 of it in the same step, and the first one outside is named; the
    // speed is 6e13 after the step, so a limit that used it would say nothing (ADR 1534, amendment 2)
    assert!(
        STRESSES.contains(&r.quantity.as_str()) && r.step == 4,
        "{}",
        r.message()
    );
    let limit = 2e3 * (1.0f64).max(before * before);
    assert!((r.limit / limit - 1.0).abs() < 1e-12, "{} {limit}", r.limit);
}

/// Row L, a record: with `quick` omega sits at its floor in some cells and does not run away in these 60 steps, so a lower limit
/// would call a run a runaway that a committed test runs (ADR 1534 D4).
#[test]
fn l_quick_has_cells_at_the_floor_and_does_not_run_away() {
    let text = annulus("quick");
    let end = text.lines().find(|l| l.starts_with("end_time = ")).unwrap();
    let t: f64 = end["end_time = ".len()..].parse().unwrap();
    let (out, _, s) = drive(&text.replace(end, &format!("end_time = {:?}", 2.0 * t)));
    let omega = s.field("omega").unwrap();
    let floor = omega.iter().filter(|w| **w <= 1e-10).count();
    let top = omega.iter().copied().fold(0.0, f64::max);
    println!(
        "L steps {}, cells at the floor {floor} of {}, largest omega {top:.3e}",
        out.iterations,
        omega.len()
    );
    assert_eq!((out.state, out.iterations), ("finished", 60));
    assert!(out.turbulence_runaway.is_none());
}
