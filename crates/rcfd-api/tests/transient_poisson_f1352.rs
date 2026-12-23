//! ADR 1430 (F-1352): a transient scalar with `equation = "poisson"` that no value fixes keeps the volume mean of its start in every
//! step and solves its equation there (rows A1 to A4), sources that do not cancel are refused at their key or end the run at the
//! first step that has no solution (A5, A6), and the check of a case names it (A7). Limits as registered in the ADR before this file
//! existed; every number is computed here.

mod f1317;

use f1317::cavity;
use rcfd_api::case::Case;
use rcfd_api::rules::check_case;
use rcfd_api::sim::Simulation;
use std::f64::consts::PI;

const C: &str = "[scalars.c]\ndiffusivity = 0.1\ninitial = 0.5\n";
const POISSON: &str = "equation = \"poisson\"\n";
const VARY: &str = "initial_expression = \"x / 1 [m]\"\n";
const COS: &str =
    "source_expression = \"cos(3.141592653589793 * x / 1 [m]) * cos(6.283185307179586 * t / 1 [s]) / 1 [s]\"\n";
const FIXED: &str = "[scalars.c.boundaries.xmin]\ntype = \"fixed\"\nvalue = 1.0\n";

fn case(more: &str) -> Case {
    let solver = "algorithm = \"piso\"\nconvection = \"upwind\"\ndt = 0.01\nend_time = 1000.0\n";
    let text = cavity(solver, &format!("{C}{more}"));
    Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn build(c: &Case) -> Simulation {
    Simulation::new(c).unwrap_or_else(|e| panic!("{e:?}"))
}

fn mean(s: &Simulation) -> f64 {
    let (v, vol) = (s.field("c").expect("c"), s.geom.mesh.cell_volumes());
    v.iter().zip(vol).map(|(a, b)| a * b).sum::<f64>() / vol.iter().sum::<f64>()
}

/// The largest relative change of the mean over 200 steps, checked at every step, and the largest distance of a cell from 0.5.
fn held(id: &str, c: &Case) -> f64 {
    let mut s = build(c);
    let start = mean(&s);
    let (mut worst, mut far) = (0.0f64, 0.0f64);
    for n in 1..=200 {
        s.step();
        assert!(s.failure().is_none(), "{id}: {:?}", s.failure());
        let off = ((mean(&s) - start) / start).abs();
        assert!(off <= 1e-12, "{id}: mean off by {off:.2e} at step {n}");
        worst = worst.max(off);
        let v = s.field("c").expect("c");
        far = v.iter().fold(far, |m, x| m.max((x - 0.5).abs() / 0.5));
    }
    println!("{id}: mean {start:.12} off by at most {worst:.1e}, cells off 0.5 by at most {far:.1e}");
    far
}

/// A1, A2.
#[test]
fn every_step_keeps_the_mean_of_the_start() {
    for (id, more) in [("P1", String::new()), ("P2", VARY.to_string())] {
        let far = held(id, &case(&format!("{POISSON}{more}")));
        assert!(far <= 1e-8, "A2 {id}: {far:.2e}");
    }
    held("P3", &case(&format!("{POISSON}{COS}")));
    // one row of cells: the incomplete factorisation is exact, and without a held cell its last pivot is zero
    for (id, more) in [("P5", VARY), ("P6", COS)] {
        let mut c = case(&format!("{POISSON}{more}"));
        for (key, n) in [("mesh.nx", 32), ("mesh.ny", 1)] {
            c.set(key, serde_json::json!(n)).expect("mesh key");
        }
        let far = held(id, &c);
        assert!(id == "P6" || far <= 1e-8, "A2 {id}: {far:.2e}");
    }
}

/// A4: the key holds the mean with a relaxation below 1 too; without it the mean is another one, as before F-1352 (row W).
#[test]
fn the_key_keeps_the_mean_with_a_lower_relaxation() {
    let square = "initial_expression = \"x * x / 1 [m^2]\"\n";
    for (id, start) in [("P2", VARY), ("P4", square)] {
        let mut c = case(&format!("{POISSON}{start}relax = 0.9\n"));
        let mut s = build(&c);
        let first = mean(&s);
        (0..200).for_each(|_| {
            s.step();
        });
        println!(
            "W {id}: relax 0.9 without the key, mean {first:.6} ends at {:.6}",
            mean(&s)
        );
        c.set("solver.level_without_value", serde_json::json!("start_mean"))
            .expect("key");
        held(&format!("{id}, relax 0.9, start_mean"), &c);
        if id == "P4" {
            assert!((mean(&s) - first).abs() > 1e-4, "{first} {}", mean(&s));
        }
    }
}

/// A3: every step is the solution of its own time, with the order of the mesh.
#[test]
fn every_step_solves_its_equation() {
    let mut errors = Vec::new();
    for n in [8, 16, 32] {
        let mut c = case(&format!("{POISSON}{COS}"));
        for key in ["mesh.nx", "mesh.ny"] {
            c.set(key, serde_json::json!(n)).expect("mesh key");
        }
        let mut s = build(&c);
        let mut worst = 0.0f64;
        for _ in 0..50 {
            s.step();
            let a = (2.0 * PI * s.time()).cos() / (0.1 * PI * PI);
            let (cc, v) = (s.geom.mesh.cell_centres(), s.field("c").expect("c"));
            let sum: f64 = (0..v.len())
                .map(|i| (v[i] - 0.5 - a * (PI * cc[i][0]).cos()).powi(2))
                .sum();
            worst = worst.max((sum / v.len() as f64).sqrt());
        }
        println!("A3 {n}: largest error {worst:.3e}");
        errors.push(worst);
    }
    for w in errors.windows(2) {
        let order = (w[0] / w[1]).log2();
        println!("A3 order {order:.2}");
        assert!((1.5..=2.5).contains(&order), "A3: order {order}");
    }
}

/// A5: refused before the run, at the key; not with something that takes the source up.
#[test]
fn sources_that_do_not_cancel_are_refused_at_their_key() {
    let gradient = "[scalars.c.boundaries.xmin]\ntype = \"gradient\"\nvalue = 1.0\n";
    for relax in ["1.0", "0.9"] {
        for (more, key) in [
            ("source = 1.0\n", "scalars.c.source"),
            (gradient, "scalars.c.boundaries.xmin"),
        ] {
            let d = Simulation::new(&case(&format!("{POISSON}relax = {relax}\n{more}")))
                .err()
                .expect("refused");
            println!("A5 {relax}: {} {}", d[0].path, d[0].message);
            assert!(
                d.len() == 1 && d[0].path == key && d[0].message.contains("F-1352"),
                "{d:?}"
            );
        }
    }
    build(&case(&format!("{POISSON}source = 1.0\n{FIXED}")));
    build(&case("source = 1.0\n"));
    build(&case("equation = \"diffusive\"\nsource = 1.0\n"));
}

/// A6: a source that stops cancelling ends the run at that step, before the scalar is solved.
#[test]
fn a_source_that_stops_cancelling_ends_the_run_at_its_step() {
    let late = "source_expression = \"(cos(3.141592653589793 * x / 1 [m]) + max(0, t / 1 [s] - 0.055)) / 1 [s]\"\n";
    let mut s = build(&case(&format!("{POISSON}{late}")));
    for n in 1..=5 {
        s.step();
        assert!(s.failure().is_none(), "step {n}: {:?}", s.failure());
    }
    let before = s.field("c").expect("c");
    s.step();
    let why = format!("{:?}", s.failure().expect("step 6 has no solution"));
    println!("A6: {why}");
    assert!(
        why.contains("scalars.c.source_expression") && why.contains("F-1352"),
        "{why}"
    );
    assert_eq!(before, s.field("c").expect("c"));
}

/// A7.
#[test]
fn the_check_names_the_transient_scalar() {
    let found = |more: &str| -> Vec<(String, String)> {
        let d = check_case(&case(more), None).into_iter();
        d.filter(|d| d.id == "SV310" || d.id == "SV311")
            .map(|d| (d.id, d.path))
            .collect()
    };
    let one = |id: &str| vec![(id.to_string(), "scalars.c".to_string())];
    assert_eq!(found(POISSON), one("SV310"));
    assert_eq!(found(&format!("{POISSON}relax = 0.9\n")), one("SV311"));
    for none in ["", "equation = \"diffusive\"\n", &format!("{POISSON}{FIXED}")] {
        assert_eq!(found(none), vec![], "{none}");
    }
}
