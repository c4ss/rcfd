//! F-1585 (ADR 1774, amendment 9): a turbulent gas on a moving mesh of which more than half of the steps did not settle says so
//! at the end, once, with what to compare. S1 and S2; S3 is beside the source.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::sync::Mutex;

const KIND: &str = "unsettled_steps";
const TELLS: &str = "more than half";
const SST: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 100.0\n";
const MOVES: &str = "[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nfixed_patches = [\"xmin\"]\n\
    moving_patches = [\"xmax\"]\ndisplacement_expression_x = \"-0.05 [m] * t / 0.02 [s]\"\n";

/// A gas in a closed box, 20 steps of at most `passes`.
fn gas(passes: usize, tolerance: f64, rest: &str) -> String {
    let walls = ["xmin", "xmax", "ymin", "ymax"].map(|n| format!("[boundaries.{n}]\nvelocity = \"fixed\"\n"));
    let planes = ["zmin", "zmax"].map(|n| format!("[boundaries.{n}]\nvelocity = \"symmetry\"\n"));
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
viscosity = 1.8e-5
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
{}{}[solver]
algorithm = "pimple"
time_scheme = "euler"
convection = "upwind"
dt = 1e-3
end_time = 0.02
alpha_u = 0.9
alpha_p = 1.0
momentum_rel_tol = 1e-8
pressure_rel_tol = 1e-8
pressure_max_iter = 20000
{rest}"#,
        walls.concat(),
        planes.concat()
    )
}

struct Run {
    out: RunOutcome,
    events: Vec<Value>,
    sim: Simulation,
}

fn run(text: &str) -> Run {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}")));
    let mut events = Vec::new();
    let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| events.push(e.clone()));
    println!("{} {}: {}", out.state, out.exit_code, out.reason);
    assert_eq!((out.state, out.exit_code), ("finished", 0));
    let sim = sim.into_inner().unwrap();
    Run { out, events, sim }
}

impl Run {
    /// The warnings that it was most of the steps.
    fn said(&self) -> Vec<&Value> {
        let most = |e: &&Value| e["event"] == "warning" && e["message"].as_str().is_some_and(|m| m.contains(TELLS));
        self.events.iter().filter(most).collect()
    }

    fn finish(&self) -> &Value {
        &self.events.iter().find(|e| e["event"] == "finish").unwrap()[KIND]
    }

    /// How many steps took `passes`.
    fn took(&self, passes: usize) -> usize {
        let all = &self.sim.monitors.get("inner_iterations").unwrap().y;
        println!("passes {all:?}");
        all.iter().filter(|n| **n == passes as f64).count()
    }
}

/// S1: one warning at the end, and the same sentence in the reason, the `finish` event, the status and the report page.
#[test]
fn s1_most_steps_of_a_moving_turbulent_gas_did_not_settle() {
    let r = run(&gas(3, 1e-8, &format!("{SST}{MOVES}")));
    let n = r.took(3);
    assert!(2 * n > r.out.iterations, "{n} of {}", r.out.iterations);
    let said = r.said();
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!((&said[0]["kind"], &said[0]["unsettled"]), (&json!(KIND), &json!(n)));
    let message = said[0]["message"].as_str().unwrap();
    for part in [
        format!("{n} of {} time steps did not settle", r.out.iterations),
        "last change up to".into(),
        "compare it with a run of fluid.inner_iterations = 9".into(),
    ] {
        assert!(message.contains(&part), "{part}: {message}");
    }
    assert_eq!(r.finish()["message"], json!(message));
    assert_eq!(r.sim.status_json()[KIND]["message"], json!(message));
    assert!(r.out.reason.ends_with(message), "{}", r.out.reason);
    assert!(r.sim.html_report().contains(TELLS));
}

/// S2: nothing of it where the steps settle, on a mesh at rest, or without turbulence.
#[test]
fn s2_no_other_run_has_it() {
    let r = run(&gas(400, 1e-3, &format!("{SST}{MOVES}")));
    assert_eq!(r.took(400), 0);
    assert!(r.said().is_empty() && !r.out.reason.contains(TELLS));
    for (what, rest) in [("at rest", SST), ("laminar", MOVES)] {
        let r = run(&gas(3, 1e-8, rest));
        println!("S2 {what}: {}", r.finish());
        assert!(r.said().is_empty() && !r.out.reason.contains(TELLS), "{what}");
        let status = r.sim.status_json().to_string();
        assert!(!status.contains(TELLS), "{what}: {status}");
    }
}
