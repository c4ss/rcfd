//! F-1647, ADR 1728: `solver.flow_abs_tol`, the floors of the linear pressure and momentum solves as a part of the flow, and a steady
//! run that names the floor which kept it from converging. Checks Q1 to Q7 with the limits registered there before the code; Q8 are
//! other tests. The reference of a small box is the same flow in a box of 1 m at 1 m/s: equal Reynolds and Courant numbers, so the
//! scaled values are equal but for round-off and the tolerances. The planted fault is the mutation patch beside this file.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use serde_json::Value;
use std::sync::Mutex;

const KEY: &str = "flow_abs_tol = 1e-10\n";
/// Lengths in m of the small boxes, whose lid moves at 1 mm/s.
const SMALL: [f64; 3] = [1e-3, 1e-4, 1e-5];

/// A box of `length` under a lid at `speed`, Reynolds number 100, 16 x 16 cells, with `solver` as its `[solver]`.
fn lid(length: f64, speed: f64, solver: &str) -> String {
    format!(
        r#"
[mesh]
generator = "box_2d"
nx = 16
ny = 16
lx = {length:e}
ly = {length:e}
[physics]
nu = {:e}
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
velocity_value = [{speed:e}, 0.0, 0.0]
[solver]
{solver}"#,
        length * speed / 100.0
    )
}

/// 20 steps of 2 percent of `length / speed`.
fn in_time(length: f64, speed: f64, more: &str) -> String {
    let t = length / speed;
    let solver = format!(
        "algorithm = \"piso\"\ntime_scheme = \"bdf2\"\ndt = {:e}\nend_time = {:e}\n{more}",
        0.02 * t,
        0.4 * t
    );
    lid(length, speed, &solver)
}

fn steady(length: f64, speed: f64, iterations: usize, more: &str) -> String {
    let solver = format!(
        "algorithm = \"simplec\"\nmax_iterations = {iterations}\ntolerance_u = 1e-6\ntolerance_p = 1e-6\n{more}"
    );
    lid(length, speed, &solver)
}

struct Run {
    out: RunOutcome,
    finish: Value,
    /// Velocity over the speed of the lid.
    u: Vec<f64>,
    iterations: usize,
    status: Value,
}

fn run(text: &str, speed: f64) -> Run {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}")));
    let mut finish = Value::Null;
    let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| {
        if e["event"] == "finish" {
            finish = e.clone();
        }
    });
    let sim = sim.into_inner().unwrap();
    let mut u = sim.field("ux").unwrap();
    u.extend(sim.field("uy").unwrap());
    u.iter_mut().for_each(|u| *u /= speed);
    Run {
        out,
        finish,
        u,
        iterations: sim.iteration(),
        status: sim.status_json(),
    }
}

/// The largest difference of a velocity from `b`, over the speed of the lid.
fn off(a: &Run, b: &Run) -> f64 {
    a.u.iter().zip(&b.u).fold(0.0, |m, (x, y)| (x - y).abs().max(m))
}

#[test]
fn q1_a_small_box_in_time_is_its_large_likeness() {
    for more in ["", "time_advance = \"fractional_step\"\n"] {
        let large = run(&in_time(1.0, 1.0, more), 1.0);
        for length in SMALL {
            let r = run(&in_time(length, 1e-3, &format!("{more}{KEY}")), 1e-3);
            let d = off(&r, &large);
            println!("Q1 {length:e} m {more:?}: {d:.1e} (limit 1e-6); {}", r.out.reason);
            assert!(d <= 1e-6, "Q1 {length:e}: {d:e}");
            assert!(r.finish.get("pressure_floor").is_none());
        }
    }
}

#[test]
fn q2_a_small_steady_box_converges_as_its_large_likeness() {
    let large = run(&steady(1.0, 1.0, 3000, ""), 1.0);
    assert_eq!(large.out.state, "converged");
    for length in SMALL {
        let r = run(&steady(length, 1e-3, 3000, KEY), 1e-3);
        let d = off(&r, &large);
        println!(
            "Q2 {length:e} m: {d:.1e} (limit 1e-6), {} iterations and {}, {}",
            r.iterations, large.iterations, r.out.state
        );
        assert_eq!(r.out.state, "converged", "Q2: {}", r.out.reason);
        assert!(
            d <= 1e-6 && r.iterations.abs_diff(large.iterations) <= 2,
            "Q2 {length:e}: {d:e}"
        );
        assert!(r.finish.get("steady_floor").is_none());
    }
}

#[test]
fn q3_without_the_key_the_notices_name_it() {
    let r = run(&in_time(1e-4, 1e-3, ""), 1e-3);
    println!("Q3 {}", r.out.reason);
    let m = r.finish["pressure_floor"]["message"].as_str().unwrap();
    let at = m.find("solver.flow_abs_tol = 1e-10").expect("Q3: the key is not named");
    assert!(!m.contains("set solver.pressure_abs_tol"), "Q3: {m}");
    assert!(at < 270, "Q3: named at {at}, a notice of the values shows 300");
}

#[test]
fn q4_a_steady_run_held_up_by_the_floor_says_so() {
    for (length, speed, more) in [
        (1e-3, 1e-3, ""),
        (1e-4, 1e-3, ""),
        (1e-5, 1e-3, ""),
        (1.0, 1.0, "pressure_abs_tol = 1e-5\n"),
    ] {
        let r = run(&steady(length, speed, 1000, more), speed);
        println!("Q4 {length:e} m: {}", r.out.reason);
        assert_eq!((r.out.state, r.out.exit_code), ("not_converged", 5));
        let field = &r.finish["steady_floor"];
        let m = field["message"].as_str().expect("Q4: nothing said");
        assert!(r.out.reason.contains(m) && m.contains("set solver.flow_abs_tol = 1e-10"));
        assert_eq!(field, &r.status["steady_floor"]);
    }
}

#[test]
fn q5_other_steady_runs_say_nothing() {
    // ended by the cap long before the floor matters, and converged ones: the default and a floor that is fine for the tolerance
    for (text, state) in [
        (steady(1.0, 1.0, 30, ""), "not_converged"),
        (steady(1.0, 1.0, 3000, ""), "converged"),
        (steady(1.0, 1.0, 3000, "pressure_abs_tol = 1e-9\n"), "converged"),
    ] {
        let r = run(&text, 1.0);
        assert_eq!(r.out.state, state);
        assert!(r.finish.get("steady_floor").is_none(), "Q5: {}", r.out.reason);
    }
}

#[test]
fn q6_the_smaller_floor_holds() {
    let loose = "pressure_abs_tol = 1e-4\n";
    let key = run(&in_time(1.0, 1.0, KEY), 1.0);
    let both = run(&in_time(1.0, 1.0, &format!("{loose}{KEY}")), 1.0);
    assert_eq!(key.u, both.u, "Q6: a looser solver.pressure_abs_tol changed the run");
}

#[test]
fn q7_solvers_that_do_not_read_the_key_refuse_it() {
    let refused = |text: &str| Case::parse_toml(text).err().map_or(String::new(), |e| format!("{e:?}"));
    let coupled = steady(1.0, 1.0, 10, KEY).replace("simplec", "coupled");
    let m = refused(&coupled);
    assert!(m.contains("solver.flow_abs_tol") && m.contains("ADR 1728"), "Q7: {m}");
    let m = refused(&steady(1.0, 1.0, 10, KEY));
    assert!(!m.contains("ADR 1728"), "Q7: {m}");
}
