//! F-1572 (ADR 1758, amendment 1): limits on the shape of a candidate, without Gmsh. K1 the values of a box; K2 a candidate
//! that breaks a limit has no run and keeps its measured value; K3 the search comes back from outside the limit and ends
//! on it; K4 what is refused when the study is created; K5 another limit is another study, and one without a limit on the
//! shape keeps its signature.

use rcfd_api::case::Case;
use rcfd_api::design::case_eval::{CaseEvaluator, RunLimits};
use rcfd_api::design::shape::{self, Shape, STATUS};
use rcfd_api::design::store::{CondResult, Store};
use rcfd_api::design::study::{Evaluator, Method, Study, StudyDef};
use rcfd_api::design::tools::{call, parse_study};
use rcfd_api::service::{Service, ServiceConfig};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;

/// A cavity whose height the studies vary.
const CAVITY: &str = "[mesh]\ngenerator = \"cavity_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0\n[physics]\nnu = 0.1\n\
                      [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
                      [boundaries.walls]\nvelocity = \"fixed\"\n\
                      [solver]\nalgorithm = \"simplec\"\ntolerance_u = 1e-5\nmax_iterations = 2000\n\
                      [reports.mean]\ntype = \"volume_average\"\nfield = \"speed\"\n";

fn study(constraints: Value, method: Value) -> Value {
    json!({
        "name": "height",
        "parameters": [{"name": "h", "lo": 0.5, "hi": 2.0, "init": 2.0, "path": "mesh.ly"}],
        "objectives": [{"metric": "mean", "sense": "min"}],
        "constraints": constraints,
        "method": method,
    })
}

fn def(constraints: Value) -> StudyDef {
    let v = study(constraints, json!({"type": "factorial", "levels": [4]}));
    parse_study(&v, "base.toml".into(), String::new())
        .unwrap_or_else(|e| panic!("{}", e.message))
        .0
}

fn height(limit: f64) -> Value {
    json!([{"metric": "shape:size_y", "cmp": "<=", "limit": limit}])
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn k1_the_values_of_a_box() {
    let text = "[mesh]\ngenerator = \"box_3d\"\nnx = 3\nny = 4\nnz = 5\nlx = 1.0\nly = 2.0\nlz = 3.0\n";
    let want = [
        ("shape:size_x", 1.0),
        ("shape:size_y", 2.0),
        ("shape:size_z", 3.0),
        ("shape:area", 22.0),
        ("shape:volume", 6.0),
        ("shape:least_thickness", 1.0),
        ("shape:greatest_thickness", 1.0),
        ("shape:xmin:area", 6.0),
        ("shape:xmin:size_x", 0.0),
        ("shape:xmin:size_z", 3.0),
        ("shape:distance:zmin:zmax", 3.0),
    ];
    let list: Vec<Value> = want
        .iter()
        .map(|(m, _)| json!({"metric": m, "cmp": "<=", "limit": -1.0}))
        .collect();
    let d = def(json!(list));
    let s = Shape::of(&d, |_| Ok(case(text))).unwrap();
    // every limit is broken, so that the record has every value
    let r = s.stopped(&d).expect("limits below zero are broken");
    for (m, v) in want {
        let got = r[0].metrics[m];
        println!("K1 {m}: {got} against {v} (limit 1e-9)");
        assert!((got - v).abs() <= 1e-9 * v.max(1.0), "K1: {m}");
    }
}

#[test]
fn k2_a_broken_limit_costs_no_run() {
    let d = def(height(1.2));
    let ev = CaseEvaluator::new(case(CAVITY), RunLimits::default(), true);
    let mut st = Study::new(d, Store::memory("k2"), &ev).unwrap();
    st.run(&Method::Doe(rcfd_api::design::study::Doe::Factorial {
        levels: vec![4],
    }))
    .unwrap();
    let runs = ev.runs.load(Ordering::SeqCst);
    println!("K2: {runs} runs for heights 0.5, 1, 1.5 and 2 with the limit 1.2 (limit 2)");
    assert_eq!(runs, 2, "K2: runs");
    for (rec, h) in st.store.records().iter().zip([0.5, 1.0, 1.5, 2.0]) {
        let c = &rec.conditions[0];
        println!("K2 {h}: {} {:?} {}", c.status, c.metrics, c.message);
        assert!((c.metrics["shape:size_y"] - h).abs() < 1e-12, "K2: the measured height");
        assert_eq!(c.metrics.contains_key("mean"), h < 1.2, "K2: a run's report");
        assert_eq!(c.ok, h < 1.2, "K2");
        if h > 1.2 {
            assert_eq!(c.status, STATUS);
            assert!(
                c.message.contains("shape:size_y") && c.message.contains("1.2"),
                "{}",
                c.message
            );
            let f = st.fitness_of(rec);
            assert!((f.violation - (h - 1.2) / 1.2).abs() < 1e-12, "K2: {f:?}");
        }
    }
    let best = st.best().expect("a best record");
    assert!(st.store.records()[best].ok(), "K2: the best has a run");
}

/// The shape of the cavity, and `(h - 2)^2` in the place of a run.
struct Bowl(CaseEvaluator);

impl Evaluator for Bowl {
    fn evaluate(&self, def: &StudyDef, x: &[f64]) -> Vec<CondResult> {
        let s = self.0.shape(def, x).unwrap();
        s.stopped(def).unwrap_or_else(|| {
            let mut out = vec![CondResult::success(
                &def.conditions[0].label,
                [("mean".to_string(), (x[0] - 2.0).powi(2))].into(),
            )];
            s.add_to(&mut out);
            out
        })
    }
}

#[test]
fn k3_the_search_comes_back_and_ends_on_the_limit() {
    let ev = Bowl(CaseEvaluator::new(case(CAVITY), RunLimits::default(), true));
    let mut st = Study::new(def(height(1.6)), Store::memory("k3"), &ev).unwrap();
    let nm = Method::NelderMead {
        budget: 60,
        restarts: 0,
        seed: 1,
    };
    let r = st.run(&nm).unwrap();
    let stopped = st.store.records().iter().filter(|r| !r.ok()).count();
    println!(
        "K3: from 2.0 to {} with {stopped} of {} stopped (limits 1.584 to 1.6)",
        r.x[0],
        st.store.records().len()
    );
    assert!(stopped > 0, "K3: the start is outside");
    assert!(r.x[0] <= 1.6 && r.x[0] >= 1.584, "K3: {}", r.x[0]);
}

#[test]
fn k4_what_is_refused() {
    let doe = json!({"type": "factorial", "levels": [2]});
    let refused = |v: Value| match parse_study(&v, "base.toml".into(), String::new()) {
        Err(e) => e.message,
        Ok((d, _)) => shape::check(&case(CAVITY), &d).expect_err("refused"),
    };
    let of = |m: &str| refused(study(json!([{"metric": m, "cmp": "<=", "limit": 1.0}]), doe.clone()));
    for (metric, word) in [
        ("shape:height", "size_y"),
        ("shape:walls:volume", "volume"),
        ("shape:nowhere:area", "nowhere"),
        ("shape:distance:lid", "distance"),
        ("shape:distance:lid:nowhere", "nowhere"),
    ] {
        let m = of(metric);
        println!("K4 {metric}: {m}");
        assert!(m.contains(metric) && m.contains(word), "K4: {m}");
    }
    let mut v = study(json!([]), doe);
    v["objectives"][0]["metric"] = json!("shape:area");
    let m = refused(v);
    assert!(m.contains("shape:area") && m.contains("objective"), "K4: {m}");
}

#[test]
fn k5_the_signature() {
    let dir = std::env::temp_dir().join(format!("rcfd-f1572-k5-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("base.toml"), CAVITY).unwrap();
    let svc = Service::new(ServiceConfig {
        root: Some(dir.clone()),
        ..Default::default()
    });
    let signature = |constraints: Value| {
        let mut v = study(constraints, json!({"type": "factorial", "levels": [2]}));
        v["dir"] = json!(dir.join("study"));
        v["base"] = json!(dir.join("base.toml"));
        v["overwrite"] = json!(true);
        let r = call(&svc, "design.create_study", &v).unwrap_or_else(|e| panic!("{}", e.message));
        r["signature"].as_str().unwrap().to_string()
    };
    let none = signature(json!([]));
    let mean = |l: f64| json!([{"metric": "mean", "cmp": "<=", "limit": l}]);
    assert_eq!(
        none,
        signature(mean(1.0)),
        "K5: a limit on a report is not in the signature"
    );
    let (a, b) = (signature(height(1.2)), signature(height(1.6)));
    assert_eq!(a, signature(height(1.2)), "K5");
    assert!(a != b && a != none && b != none, "K5: a limit on the shape is");
    std::fs::remove_dir_all(&dir).unwrap();
}
