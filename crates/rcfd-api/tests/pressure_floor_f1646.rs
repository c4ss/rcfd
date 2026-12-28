//! F-1646, ADR 1727: a run in time whose pressure solves end at `solver.pressure_abs_tol` with too much of the imbalance left says so,
//! with the floor that would do. Checks P1 to P8 and P11 with the limits registered there before the code; P9 is in `rcfd-mcp`,
//! `pressure_floor_f1646`, P10 are other tests. The planted fault is the mutation patch beside this file.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::sync::Mutex;

const TELLS: &str = "pressure solves ended at solver.pressure_abs_tol";
const PRESSURE: &str = "solver.pressure_abs_tol";

/// A lid at 1 m/s over a box of 1 m, 20 steps of 0.02 s; keys of `[solver]` go to the end.
const BOX: &str = r#"
[mesh]
generator = "box_2d"
nx = 16
ny = 16
lx = 1.0
ly = 1.0
[physics]
nu = 0.01
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[solver]
algorithm = "piso"
time_scheme = "bdf2"
dt = 0.02
end_time = 0.4
"#;

const POOL: &str = r#"
[mesh]
generator = "box_2d"
nx = 20
ny = 20
lx = 1.0
ly = 1.0
[physics]
gravity = [2.0, -9.81, 0.0]
[multiphase]
enabled = true
density_1 = 1000.0
density_2 = 1.0
viscosity_1 = 1.0e-3
viscosity_2 = 1.8e-5
[multiphase.initial]
shape = "half_space"
normal = [0.0, 1.0, 0.0]
point = [0.0, 0.5, 0.0]
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[solver]
algorithm = "piso"
convection = "upwind"
n_correctors = 3
dt = 2e-3
end_time = 0.1
"#;

/// Gas at rest in a box whose lid starts at 5 m/s, as in `loose_tolerance_f1644.rs`.
const GAS: &str = r#"
[mesh]
generator = "box_2d"
nx = 20
ny = 20
lx = 0.01
ly = 0.01
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = 1.4
viscosity = 1.8e-3
mode = "low_mach"
conductivity = 0.026
reference_pressure = 101325.0
inner_iterations = 400
inner_tolerance = 1e-10
[energy]
enabled = true
relax = 1.0
viscous_heating = true
[initial]
temperature = 300.0
pressure = 101325.0
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
temperature = "fixed"
temperature_value = 300.0
[boundaries.ymax]
velocity = "fixed"
velocity_value = [5.0, 0.0, 0.0]
temperature = "fixed"
temperature_value = 300.0
[solver]
algorithm = "pimple"
time_scheme = "bdf2"
dt = 1e-4
end_time = 2e-3
alpha_u = 0.9
alpha_p = 1.0
momentum_rel_tol = 1e-10
momentum_max_iter = 2000
pressure_rel_tol = 1e-10
pressure_max_iter = 20000
"#;

/// `text` with the replacements `changes`, each of which must apply.
fn with(text: &str, changes: &[(&str, &str)]) -> String {
    changes.iter().fold(text.to_string(), |t, (a, b)| {
        assert!(t.contains(a), "{a}");
        t.replace(a, b)
    })
}

/// [`BOX`] with walls at 1 and 0 and buoyancy.
fn buoyant() -> String {
    let t = with(
        BOX,
        &[
            (
                "[boundaries.xmin]\n",
                "[boundaries.xmin]\ntemperature = \"fixed\"\ntemperature_value = 1.0\n",
            ),
            (
                "[boundaries.xmax]\n",
                "[boundaries.xmax]\ntemperature = \"fixed\"\ntemperature_value = 0.0\n",
            ),
            (
                "nu = 0.01\n",
                "nu = 0.01\nrho = 1.0\ncp = 1.0\nconductivity = 0.01\nreference_temperature = 0.5\n\
                 thermal_expansion = 1.0\ngravity = [0.0, -10.0, 0.0]\n",
            ),
        ],
    );
    format!("[energy]\nenabled = true\n[initial]\ntemperature = 0.5\n{t}")
}

/// `text`, whose last table is `[solver]`, with the floor `floor`; `None` is the built-in one.
fn floored(text: &str, floor: Option<f64>) -> String {
    match floor {
        Some(f) => format!("{text}pressure_abs_tol = {f:e}\n"),
        None => text.to_string(),
    }
}

struct Run {
    out: RunOutcome,
    events: Vec<Value>,
    sim: Simulation,
}

impl Run {
    fn new(text: &str, floor: Option<f64>) -> Run {
        let text = floored(text, floor);
        let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
        let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}")));
        let mut events = Vec::new();
        let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| events.push(e.clone()));
        Run {
            out,
            events,
            sim: sim.into_inner().unwrap(),
        }
    }

    fn said(&self) -> usize {
        let of_it = |e: &&Value| e["event"] == "warning" && e["kind"] == "pressure_floor";
        self.events.iter().filter(of_it).count()
    }

    /// The field of the `finish` event.
    fn finish(&self) -> Option<Value> {
        let e = self.events.iter().find(|e| e["event"] == "finish").unwrap();
        e.get("pressure_floor").cloned()
    }

    /// Nothing said anywhere.
    fn quiet(&self) -> bool {
        self.said() == 0
            && self.finish().is_none()
            && self.sim.status_json().get("pressure_floor").is_none()
            && !self.out.reason.contains(TELLS)
    }

    /// The mean speed.
    fn mean(&self) -> f64 {
        let u = self.sim.field("speed").unwrap();
        u.iter().sum::<f64>() / u.len() as f64
    }

    /// The x velocity in the box of 16 x 16 cells at (0.5, 0.78), the mean of the two cells beside it.
    fn point(&self) -> f64 {
        let u = self.sim.field("ux").unwrap();
        0.5 * (u[12 * 16 + 7] + u[12 * 16 + 8])
    }
}

/// P1 and P2: `text` with the floor `floor` says it everywhere and the speed at the point is off by more than 1 percent of
/// `exact`; it names `key`, with which nothing is said and the speed is within 0.5 percent.
fn says_and_names(id: &str, text: &str, floor: Option<f64>, exact: f64, key: &str) {
    let value = Run::point;
    let r = Run::new(text, floor);
    let off = value(&r) / exact - 1.0;
    println!("{id}: off by {off:.2e} (at least 1e-2); {}", r.out.reason);
    assert_eq!(r.said(), 1, "{id}: {}", r.out.reason);
    let field = r.finish().expect("no field");
    assert_eq!(field, r.sim.status_json()["pressure_floor"]);
    assert!(r.out.reason.contains(field["message"].as_str().unwrap()) && r.out.reason.contains(TELLS));
    assert_eq!((r.out.state, r.out.exit_code), ("finished", 0));
    assert!(
        field["solves"].as_u64() > Some(0) && field["at_floor"] == field["solves"],
        "{id}: {field}"
    );
    assert!(off.abs() > 1e-2, "{id}: {off:e}");
    let enough = field["set_value"].as_f64().unwrap();
    assert_eq!(field["set_key"], key, "{id}");
    assert!(field["message"].as_str().unwrap().contains(&format!("; set {key} = ")));
    let r = if key == PRESSURE {
        assert!(enough < field["tolerance"].as_f64().unwrap());
        Run::new(text, Some(enough))
    } else {
        Run::new(&format!("{}flow_abs_tol = {enough:e}\n", floored(text, floor)), None)
    };
    let off = value(&r) / exact - 1.0;
    println!("{id}, {key} = {enough:e}: off by {off:.2e} (limit 5e-3)");
    assert!(off.abs() <= 5e-3 && r.quiet(), "{id}: {off:e} {}", r.out.reason);
}

#[test]
fn p1_p2_a_loose_floor_is_said_and_the_one_named_will_do() {
    let fractional = format!("{BOX}time_advance = \"fractional_step\"\n");
    let cases = [
        ("P1 piso", BOX.to_string()),
        ("P1 buoyancy", buoyant()),
        ("P1 fractional", fractional),
    ];
    for (id, text) in cases {
        let exact = Run::new(&text, Some(1e-30)).point();
        says_and_names(id, &text, Some(1e-4), exact, PRESSURE);
    }
}

#[test]
fn p3_a_floor_that_does_not_matter_is_quiet() {
    for text in [BOX.to_string(), buoyant()] {
        for floor in [Some(1e-6), None] {
            let r = Run::new(&text, floor);
            assert!(r.quiet(), "P3 {floor:?}: {}", r.out.reason);
        }
    }
}

#[test]
fn p4_a_settled_flow_and_a_box_at_rest_are_quiet() {
    let long = with(
        BOX,
        &[("dt = 0.02", "dt = 0.05"), ("end_time = 0.4", "end_time = 40.0")],
    );
    let r = Run::new(&long, Some(1e-6));
    assert!(r.quiet(), "P4 settled: {}", r.out.reason);
    let r = Run::new(&with(BOX, &[("[1.0, 0.0, 0.0]", "[0.0, 0.0, 0.0]")]), Some(1e-4));
    assert!(r.quiet(), "P4 at rest: {}", r.out.reason);
}

#[test]
fn p5_a_steady_run_shows_it_as_not_converged() {
    let steady = "algorithm = \"simplec\"\nmax_iterations = 500\ntolerance_u = 1e-6\ntolerance_p = 1e-6\n";
    let in_time = "algorithm = \"piso\"\ntime_scheme = \"bdf2\"\ndt = 0.02\nend_time = 0.4\n";
    let r = Run::new(&with(BOX, &[(in_time, steady)]), Some(1e-5));
    println!("P5 {}: {}", r.out.state, r.out.reason);
    assert!(r.quiet() && r.out.state == "not_converged");
}

#[test]
fn p6_p11_a_small_box_needs_the_floor_of_the_flow() {
    let changes = [
        ("lx = 1.0\nly = 1.0", "lx = 1e-4\nly = 1e-4"),
        ("nu = 0.01", "nu = 1e-9"),
        ("[1.0, 0.0, 0.0]", "[1e-3, 0.0, 0.0]"),
        ("dt = 0.02", "dt = 2e-3"),
        ("end_time = 0.4", "end_time = 4e-2"),
    ];
    // the same flow in 1 m at 1 m/s
    let exact = 1e-3 * Run::new(BOX, None).point();
    says_and_names("P6", &with(BOX, &changes), None, exact, "solver.flow_abs_tol");
    says_and_names("P11", &with(BOX, &changes), Some(1e-13), exact, "solver.flow_abs_tol");
}

#[test]
fn p7_two_phases_and_a_gas() {
    for (id, text, floor) in [("P7 pool", POOL, 1e-2), ("P7 gas", GAS, 1e-7)] {
        let exact = Run::new(text, Some(1e-30)).mean();
        let r = Run::new(text, Some(floor));
        let off = r.mean() / exact - 1.0;
        println!("{id}: off by {off:.2e} (at least 1e-2); {}", r.out.reason);
        assert!(off.abs() > 1e-2 && r.said() == 1 && r.finish().is_some());
        let r = Run::new(text, None);
        assert!(r.quiet(), "{id}: {}", r.out.reason);
    }
}

#[test]
fn p8_a_session_says_it_too() {
    let svc = Service::new(ServiceConfig::default());
    let call = |method: &str, p: Value| {
        svc.call(method, &p)
            .unwrap_or_else(|e| panic!("{method}: {}", e.message))
    };
    let id = call("session.create", json!({"toml": floored(BOX, Some(1e-4))}))["session"].clone();
    let status = call("run.step", json!({"session": id, "count": 5}));
    let field = &status["simulation"]["pressure_floor"];
    println!("P8 {field}");
    assert!(
        field["message"].as_str().unwrap_or_default().contains(TELLS),
        "P8: {status}"
    );
    let events = call("events.poll", json!({"session": id, "since": 0}));
    let list = events["events"].as_array().unwrap_or_else(|| panic!("{events}"));
    let n = list
        .iter()
        .filter(|e| e.to_string().contains("\"pressure_floor\""))
        .count();
    assert_eq!(n, 1, "P8: {events}");
}
