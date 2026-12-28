//! F-1644, ADR 1725: a gas run in time whose `fluid.inner_tolerance` is too loose for its steps says so, with the tolerance that would
//! do. Checks L1 to L6 and L8 with the limits registered there before the code; L7 is in `rcfd-mcp`, `loose_tolerance_f1644`, L9
//! are other tests. The case is the Couette flow of `kept_in_time_f1623.rs`. The planted fault is the mutation patch beside this
//! file.

use rcfd_api::case::Case;
use rcfd_api::rules::check_case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::sync::Mutex;

const TELLS: &str = "ends the inner iterations of a step too early";

fn couette(tolerance: f64) -> String {
    CASE.replace("@TOL@", &format!("{tolerance:e}"))
}

const CASE: &str = r#"
[mesh]
generator = "box_2d"
nx = 4
ny = 40
lx = 0.004
ly = 0.01
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = 1.4
viscosity = 1.8e-5
conductivity = 0.026
reference_pressure = 101325.0
inner_iterations = 400
inner_tolerance = @TOL@
[energy]
enabled = true
relax = 1.0
viscous_heating = true
[initial]
velocity_expression_x = "100 [m/s] * y / 0.01 [m]"
temperature = 300.0
pressure = 101325.0
[boundaries.xmin]
velocity = "fixed"
velocity_expression_x = "100 [m/s] * y / 0.01 [m]"
[boundaries.xmax]
velocity = "fixed"
velocity_expression_x = "100 [m/s] * y / 0.01 [m]"
[boundaries.ymin]
velocity = "fixed"
temperature = "fixed"
temperature_value = 300.0
[boundaries.ymax]
velocity = "fixed"
velocity_value = [100.0, 0.0, 0.0]
temperature = "fixed"
temperature_value = 300.0
[solver]
algorithm = "pimple"
time_scheme = "bdf2"
dt = 5e-4
end_time = 0.1
alpha_u = 0.9
alpha_p = 1.0
momentum_rel_tol = 1e-10
momentum_max_iter = 2000
pressure_rel_tol = 1e-10
pressure_max_iter = 20000
"#;

/// Gas at rest in a box whose lid starts at 5 m/s: 20 steps of 1e-4 s.
fn lid(tolerance: f64) -> String {
    let moving = "velocity_expression_x = \"100 [m/s] * y / 0.01 [m]\"\n";
    let changes = [
        (moving, ""),
        ("[100.0, 0.0, 0.0]", "[5.0, 0.0, 0.0]"),
        ("viscosity = 1.8e-5", "viscosity = 1.8e-3\nmode = \"low_mach\""),
        ("nx = 4\nny = 40\nlx = 0.004", "nx = 20\nny = 20\nlx = 0.01"),
        ("dt = 5e-4", "dt = 1e-4"),
        ("end_time = 0.1", "end_time = 2e-3"),
    ];
    changes.iter().fold(couette(tolerance), |t, (a, b)| {
        assert!(t.contains(a), "{a}");
        t.replace(a, b)
    })
}

struct Run {
    out: RunOutcome,
    events: Vec<Value>,
    sim: Simulation,
}

impl Run {
    fn new(text: &str) -> Run {
        let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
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
        let of_it = |e: &&Value| e["event"] == "warning" && e["kind"] == "loose_tolerance";
        self.events.iter().filter(of_it).count()
    }

    /// The field of the `finish` event.
    fn finish(&self) -> Option<Value> {
        let e = self.events.iter().find(|e| e["event"] == "finish").unwrap();
        e.get("loose_tolerance").cloned()
    }

    /// Nothing said anywhere.
    fn quiet(&self) -> bool {
        self.said() == 0
            && self.finish().is_none()
            && self.sim.status_json().get("loose_tolerance").is_none()
            && !self.out.reason.contains(TELLS)
    }

    /// Largest rise of the temperature above the wall, K.
    fn rise(&self) -> f64 {
        self.sim.field("T").unwrap().iter().fold(f64::MIN, |a, &t| a.max(t)) - 300.0
    }

    fn mean_speed(&self) -> f64 {
        let u = self.sim.field("speed").unwrap();
        u.iter().sum::<f64>() / u.len() as f64
    }
}

#[test]
fn l1_l2_a_loose_tolerance_is_said_and_the_one_named_will_do() {
    let exact = Run::new(&couette(1e-11)).rise();
    for tolerance in [1e-5, 1e-6] {
        let r = Run::new(&couette(tolerance));
        let off = r.rise() / exact - 1.0;
        println!("L1 {tolerance:e}: off by {off:.2e} (at least 1e-2); {}", r.out.reason);
        assert!(off.abs() > 1e-2);
        assert_eq!(r.said(), 1, "L1: {}", r.out.reason);
        let field = r.finish().expect("L1: no field");
        assert_eq!(field, r.sim.status_json()["loose_tolerance"]);
        assert!(r.out.reason.contains(field["message"].as_str().unwrap()) && r.out.reason.contains(TELLS));
        assert_eq!((r.out.state, r.out.exit_code), ("finished", 0));
        let enough = field["enough"].as_f64().unwrap();
        assert!(enough < tolerance);
        let r = Run::new(&couette(enough));
        let off = r.rise() / exact - 1.0;
        println!("L2 {enough:e}: off by {off:.2e} (limit 1e-2)");
        assert!(off.abs() <= 1e-2 && r.quiet(), "L2: {off:e} {}", r.out.reason);
    }
}

#[test]
fn l3_l4_the_default_and_a_settled_flow_are_quiet() {
    let r = Run::new(&couette(1e-8));
    assert!(r.quiet(), "L3: {}", r.out.reason);
    for tolerance in [1e-4, 1e-6, 1e-8] {
        let r = Run::new(&couette(tolerance).replace("viscous_heating = true", "viscous_heating = false"));
        println!("L4 {tolerance:e}: rise {:.1e}, {}", r.rise(), r.out.reason);
        assert!(r.quiet(), "L4: {}", r.out.reason);
    }
}

#[test]
fn l5_a_flow_that_starts() {
    let exact = Run::new(&lid(1e-11)).mean_speed();
    for (tolerance, says) in [(1e-4, true), (1e-5, false)] {
        let r = Run::new(&lid(tolerance));
        let off = (r.mean_speed() / exact - 1.0).abs();
        println!("L5 {tolerance:e}: off by {off:.2e} (limit 1e-2); {}", r.out.reason);
        assert_eq!((r.said() == 1, r.quiet()), (says, !says), "L5: {}", r.out.reason);
        assert_eq!(off > 1e-2, says, "L5: {off:e}");
    }
}

#[test]
fn l6_a_session_says_it_too() {
    let svc = Service::new(ServiceConfig::default());
    let call = |method: &str, p: Value| {
        svc.call(method, &p)
            .unwrap_or_else(|e| panic!("{method}: {}", e.message))
    };
    let id = call("session.create", json!({"toml": couette(1e-5)}))["session"].clone();
    let status = call("run.step", json!({"session": id, "count": 5}));
    let field = &status["simulation"]["loose_tolerance"];
    println!("L6 {field}");
    assert!(
        field["message"].as_str().unwrap_or_default().contains(TELLS),
        "L6: {status}"
    );
    let events = call("events.poll", json!({"session": id, "since": 0}));
    let list = events["events"].as_array().unwrap_or_else(|| panic!("{events}"));
    let n = list
        .iter()
        .filter(|e| e.to_string().contains("\"loose_tolerance\""))
        .count();
    assert_eq!(n, 1, "L6: {events}");
}

#[test]
fn l8_the_check_of_a_case_knows_a_tolerance_too_loose_for_any_flow() {
    let found = |text: &str| {
        let all = check_case(&Case::parse_toml(text).unwrap(), None);
        all.into_iter().find(|d| d.id == "SV322")
    };
    let long = |tolerance: f64| couette(tolerance).replace("end_time = 0.1", "end_time = 1.0");
    let d = found(&long(1e-5)).expect("L8: 2000 steps at 1e-5");
    println!("L8 {}", d.message);
    let value = d.fix.unwrap()["value"].as_f64().unwrap();
    assert!(found(&long(value)).is_none(), "L8: the fix {value:e} does not pass");
    assert!(found(&long(1e-8)).is_none() && found(&couette(1e-5)).is_none());
    let water = r#"
[mesh]
generator = "cavity_2d"
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "pimple"
dt = 1e-9
end_time = 1.0
"#;
    assert!(found(water).is_none());
}
