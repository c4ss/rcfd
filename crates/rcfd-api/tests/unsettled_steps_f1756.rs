//! F-1756 (ADR 1812): a run in time whose steps used up their passes before they had settled says so, once. U1 to U3, U5 and U7; U4 is
//! beside the source, U6 in `rcfd-mcp`.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::sync::Mutex;

const KIND: &str = "unsettled_steps";
const TELLS: &str = "time steps did not settle";

/// A gas at rest in a box, 20 steps; `xmax` and the motion of the case in `rest`.
fn gas(passes: usize, tolerance: f64, rest: &str) -> String {
    format!(
        r#"[mesh]
generator = "box_3d"
nx = 10
ny = 4
nz = 2
lx = 0.1
ly = 0.04
lz = 0.02
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = 1.4
viscosity = 1.8e-3
mode = "low_mach"
reference_pressure = 1e5
inner_iterations = {passes}
inner_tolerance = {tolerance:e}
[energy]
enabled = true
relax = 1.0
[initial]
temperature = 300.0
pressure = 1e5
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = 1e-3
end_time = 0.02
alpha_u = 0.9
alpha_p = 1.0
momentum_rel_tol = 1e-8
momentum_max_iter = 2000
pressure_rel_tol = 1e-8
pressure_max_iter = 20000
{rest}"#
    )
}

const LID: &str = "[boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n";

/// The end `xmax` goes in to half the length.
const PISTON: &str = "[boundaries.ymax]\nvelocity = \"fixed\"\n\
    [dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nfixed_patches = [\"xmin\"]\nmoving_patches = [\"xmax\"]\n\
    displacement_expression_x = \"-0.05 [m] * t / 0.02 [s]\"\n";

/// A cavity of constant density with the lines `keys` in `[solver]`.
fn cavity(keys: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"cavity_2d\"\nnx = 12\nny = 12\n[physics]\nnu = 0.01\n\
         [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.walls]\nvelocity = \"fixed\"\n\
         [solver]\nalgorithm = \"pimple\"\ndt = 0.01\nend_time = 0.2\n{keys}"
    )
}

/// A piston pushes a fluid of constant density out of the other end of a box, to half its length.
fn tube(keys: &str) -> String {
    let walls = ["ymin", "ymax", "zmin", "zmax", "xmax"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"fixed\"\n"))
        .concat();
    format!(
        "[mesh]\ngenerator = \"box_3d\"\nnx = 10\nny = 4\nnz = 4\nlx = 1.0\nly = 0.2\nlz = 0.2\n[physics]\nnu = 0.01\n\
         [boundaries.xmin]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n{walls}\
         [solver]\nalgorithm = \"pimple\"\ndt = 0.025\nend_time = 0.5\n{keys}\
         [dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nfixed_patches = [\"xmin\"]\nmoving_patches = [\"xmax\"]\n\
         displacement_expression_x = \"-1.0 [m/s] * t\"\n"
    )
}

struct Run {
    out: RunOutcome,
    events: Vec<Value>,
    sim: Simulation,
}

impl Run {
    fn new(text: &str) -> Run {
        let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
        let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}")));
        let mut events = Vec::new();
        let options = RunOptions {
            status_every: 1,
            ..Default::default()
        };
        let out = runctl::drive(&sim, &options, &|| false, &mut |e| events.push(e.clone()));
        println!("{} {}: {}", out.state, out.exit_code, out.reason);
        Run {
            out,
            events,
            sim: sim.into_inner().unwrap(),
        }
    }

    fn of(&self, event: &str) -> impl Iterator<Item = &Value> {
        let event = event.to_string();
        self.events.iter().filter(move |e| e["event"] == event.as_str())
    }

    fn said(&self) -> Vec<&Value> {
        self.of("warning").filter(|e| e["kind"] == KIND).collect()
    }

    /// U1 and U2: said once, at the first step, and in every place at the end, with `unsettled` steps.
    fn says(&self, what: &str, unsettled: usize) {
        assert!(unsettled > 0, "{what}: every step settled");
        assert_eq!((self.out.state, self.out.exit_code), ("finished", 0), "{what}");
        let said = self.said();
        assert_eq!(said.len(), 1, "{what}: {said:?}");
        let field = &self.of("finish").next().unwrap()[KIND];
        assert_eq!(field["unsettled"], json!(unsettled), "{what}: {field}");
        assert_eq!(field["steps"], json!(self.out.iterations), "{what}: {field}");
        assert_eq!(said[0]["first"], field["first"], "{what}");
        assert_eq!(said[0]["unsettled"], json!(1), "{what}");
        let (tolerance, worst) = (field["tolerance"].as_f64(), field["worst"]["change"].as_f64());
        assert!(
            worst >= tolerance && worst >= field["first"]["change"].as_f64(),
            "{what}: {field}"
        );
        assert_eq!(self.sim.status_json()[KIND], *field, "{what}");
        let message = field["message"].as_str().unwrap();
        assert!(message.contains(TELLS) && self.out.reason.ends_with(message), "{what}");
    }

    /// U3: nothing said anywhere.
    fn quiet(&self, what: &str) {
        assert_eq!((self.out.state, self.out.exit_code), ("finished", 0), "{what}");
        assert!(self.said().is_empty(), "{what}");
        assert!(self.of("finish").all(|e| e.get(KIND).is_none()), "{what}");
        assert!(self.sim.status_json().get(KIND).is_none(), "{what}");
        assert!(!self.out.reason.contains(TELLS), "{what}: {}", self.out.reason);
    }

    /// How many steps of a gas run took `passes`.
    fn took(&self, passes: usize) -> usize {
        let all = &self.sim.monitors.get("inner_iterations").unwrap().y;
        println!("passes {all:?}");
        all.iter().filter(|n| **n == passes as f64).count()
    }

    /// How many steps of a run of constant density ended at the cap.
    fn capped(&self) -> usize {
        self.of("iteration").filter(|e| e["outer_cap"] == true).count()
    }
}

#[test]
fn u1_a_gas_whose_passes_run_out_says_so() {
    let r = Run::new(&gas(3, 1e-9, LID));
    r.says("lid", r.took(3));
}

#[test]
fn u7_with_the_default_tolerance_a_small_rest_is_counted_and_not_said() {
    let r = Run::new(&gas(3, 1e-8, LID));
    assert_eq!((r.out.state, r.out.exit_code), ("finished", 0));
    let field = &r.of("finish").next().unwrap()[KIND];
    println!("U7 {field}");
    assert!(r.took(3) > 0);
    assert_eq!(field["unsettled"], json!(r.took(3)), "{field}");
    assert_eq!(field["steps"], json!(r.out.iterations), "{field}");
    assert!(field["worst"]["change"].as_f64() > Some(1e-8), "{field}");
    assert!(field.get("message").is_none(), "{field}");
    assert_eq!(r.sim.status_json()[KIND], *field);
    assert!(r.said().is_empty());
    assert!(!r.out.reason.contains(TELLS), "{}", r.out.reason);
}

#[test]
fn u2_a_moving_mesh_and_a_constant_density_say_so() {
    let r = Run::new(&gas(3, 1e-8, PISTON));
    r.says("piston", r.took(3));
    let keys = "n_outer = 2\nouter_tolerance = 1e-6\n";
    for (what, text) in [("cavity", cavity(keys)), ("tube", tube(keys))] {
        let r = Run::new(&text);
        r.says(what, r.capped());
    }
}

#[test]
fn u3_nothing_is_said_of_steps_that_settle_or_have_a_fixed_number_of_passes() {
    for (what, rest) in [("lid", LID), ("piston", PISTON)] {
        let r = Run::new(&gas(400, 1e-6, rest));
        assert_eq!(r.took(400), 0, "{what}");
        r.quiet(what);
    }
    Run::new(&cavity("n_outer = 2\n")).quiet("a fixed number");
    let r = Run::new(&cavity("n_outer = 50\nouter_tolerance = 0.5\n"));
    assert_eq!(r.capped(), 0);
    r.quiet("a tolerance that is met");
    let explicit = "[mesh]\ngenerator = \"box_3d\"\nnx = 10\nny = 1\nnz = 1\nlx = 1.0\nly = 0.1\nlz = 0.1\n\
        [solver]\nalgorithm = \"compressible\"\nend_time = 0.1\n\
        [compressible]\nflux = \"hllc\"\nreconstruction = \"first_order\"\nrk_order = 1\ncfl = 0.4\ngamma = 1.4\n\
        [compressible.initial.left]\ndensity = 1.4\npressure = 1.0\n";
    Run::new(explicit).quiet("density based");
}

#[test]
fn u5_a_session_says_it_too() {
    let svc = Service::new(ServiceConfig::default());
    let call = |method: &str, p: Value| {
        svc.call(method, &p)
            .unwrap_or_else(|e| panic!("{method}: {}", e.message))
    };
    let id = call("session.create", json!({"toml": gas(3, 1e-9, LID)}))["session"].clone();
    let status = call("run.step", json!({"session": id, "count": 5}));
    let field = &status["simulation"][KIND];
    assert_eq!(
        (&field["unsettled"], &field["steps"]),
        (&json!(5), &json!(5)),
        "{status}"
    );
    let events = call("events.poll", json!({"session": id, "since": 0}));
    let list = events["events"].as_array().unwrap_or_else(|| panic!("{events}"));
    let kind = format!("\"{KIND}\"");
    let n = list.iter().filter(|e| e.to_string().contains(&kind)).count();
    assert_eq!(n, 1, "{events}");
}
