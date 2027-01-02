//! F-1739 (ADR 1795): a run whose moving mesh is pressed flat ends the same way with every solver: `failed`, exit code 1,
//! `end_kind` `mesh_squeezed`, with step, time, cell, place and wall in the message. E1 to E4, E6 and E7.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome, MESH_SQUEEZED};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::sync::Mutex;

const BOX: &str = "[mesh]\ngenerator = \"box_3d\"\nnx = 10\nny = 2\nnz = 2\nlx = 1.0\nly = 0.2\nlz = 0.2\n";

/// The other end meets the wall at t = 1.
const MEETS: &str = "-1.0 [m/s] * t";

const SOLVERS: [&str; 5] = ["piso", "pimple", "low_mach", "compressible", "density based"];

/// The box with `solver`, the lines `inlet` at the end that stays.
fn flow(solver: &str, inlet: &str) -> String {
    let sides = ["ymin", "ymax", "zmin", "zmax"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"symmetry\"\n"))
        .concat();
    let ends = format!("[boundaries.xmin]\n{inlet}\n[boundaries.xmax]\nvelocity = \"fixed\"\n{sides}");
    let time = "dt = 0.05\nend_time = 1.2\n";
    match solver {
        "piso" | "pimple" => {
            format!("{BOX}[physics]\nnu = 0.1\n{ends}[solver]\nalgorithm = \"{solver}\"\n{time}")
        }
        "density based" => format!(
            "{BOX}[solver]\nalgorithm = \"compressible\"\nend_time = 1.2\n\
             [compressible]\nflux = \"hllc\"\nreconstruction = \"first_order\"\nrk_order = 1\ncfl = 0.4\ngamma = 1.4\n\
             [compressible.initial.left]\ndensity = 1.4\npressure = 1.0\n"
        ),
        mode => format!(
            "{BOX}[fluid]\ndensity = \"ideal_gas\"\ngas_constant = 287.0\ngamma = 1.4\nmode = \"{mode}\"\n\
             reference_pressure = 1e5\ninner_iterations = 30\n[energy]\nenabled = true\n\
             [initial]\ntemperature = 300.0\npressure = 1e5\n{ends}\
             [solver]\nalgorithm = \"pimple\"\ntime_scheme = \"euler\"\n{time}"
        ),
    }
}

/// An open end for a flow of constant density, a wall for a gas.
fn end(solver: &str) -> &'static str {
    match solver {
        "piso" | "pimple" => "velocity = \"zero_gradient\"\npressure = \"fixed\"",
        _ => "velocity = \"fixed\"",
    }
}

/// The wall `xmax` moves by `way`: as an entry of the table, or as the one motion of the section.
fn motion(table: bool, way: &str) -> String {
    let who = if table {
        "[dynamic_mesh.wall_motions.end]\npatches = [\"xmax\"]"
    } else {
        "moving_patches = [\"xmax\"]"
    };
    format!(
        "[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nfixed_patches = [\"xmin\"]\n{who}\n\
         displacement_expression_x = \"{way}\"\n"
    )
}

fn squeezed(solver: &str, table: bool, way: &str) -> String {
    flow(solver, end(solver)) + &motion(table, way)
}

/// The end of a run and its last event.
fn run(text: &str) -> (RunOutcome, Value) {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}")));
    let mut last = Value::Null;
    let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| last = e.clone());
    println!(
        "{} {} {:?} after {}: {}",
        out.state, out.exit_code, out.end_kind, out.iterations, out.reason
    );
    (out, last)
}

/// E1 and E2 of one run.
fn pressed_flat(what: &str, text: &str) {
    println!("{what}");
    let (out, last) = run(text);
    let end = (out.state, out.exit_code, out.end_kind);
    assert_eq!(end, ("failed", 1, Some(MESH_SQUEEZED)), "E1 {what}: {}", out.reason);
    assert_eq!(
        (&last["event"], &last["state"], &last["exit_code"], &last["end_kind"]),
        (&json!("finish"), &json!("failed"), &json!(1), &json!("mesh_squeezed")),
        "E1 {what}"
    );
    assert!(last.get("divergence").is_none(), "E1 {what}: {last}");
    for part in [
        "dynamic_mesh: step ",
        ", t = ",
        "cell ",
        " at (",
        "next to the moving wall 'xmax'",
    ] {
        assert!(
            out.reason.contains(part),
            "E2 {what}: '{part}' is not in: {}",
            out.reason
        );
    }
}

#[test]
fn e1_e2_every_solver_ends_the_same_way() {
    for solver in SOLVERS {
        for table in [true, false] {
            pressed_flat(&format!("{solver}, table {table}"), &squeezed(solver, table, MEETS));
        }
    }
}

#[test]
fn e3_a_wall_that_goes_through_in_one_step_is_named_too() {
    // a third of the length is left after the first step, more than the level of the warning; the second goes beyond the end
    for solver in ["piso", "low_mach"] {
        pressed_flat(solver, &squeezed(solver, false, "-0.66 [m] * t / 0.05 [s]"));
    }
}

#[test]
fn e4_other_ends_have_no_end_kind() {
    for solver in SOLVERS {
        let (out, last) = run(&squeezed(solver, true, "-0.5 [m] * t / 1.2 [s]"));
        assert_eq!(
            (out.state, out.exit_code, out.end_kind),
            ("finished", 0, None),
            "{solver}"
        );
        assert!(last.get("end_kind").is_none(), "{solver}: {last}");
    }
    // the speed at the inlet overflows in the solver while the mesh is sound
    let inlet = "velocity = \"fixed\"\nvelocity_expression_x = \"1e200 [m/s] * max(t / 1 [s] - 0.12, 0)\"\n\
                 temperature = \"fixed\"\ntemperature_value = 300.0";
    let (out, last) = run(&(flow("compressible", inlet) + &motion(true, "-0.1 [m/s] * t")));
    assert_eq!((out.state, out.exit_code, out.end_kind), ("diverged", 6, None));
    assert!(last.get("end_kind").is_none(), "{last}");
}

#[test]
fn e6_a_session_gives_the_message_of_the_mesh() {
    let text = squeezed("low_mach", true, MEETS);
    let (out, _) = run(&text);
    let svc = Service::new(ServiceConfig::default());
    let call = |m: &str, p: Value| svc.call(m, &p).unwrap_or_else(|e| panic!("{m}: {e:?}"));
    for start in [true, false] {
        let s = call("session.create", json!({ "toml": text }))["session"].clone();
        let r = if start {
            call("run.start", json!({ "session": s }));
            call("run.wait", json!({"session": s, "timeout_ms": 120_000}))
        } else {
            call("run.step", json!({"session": s, "count": 40}))
        };
        println!("E6: {r}");
        assert_eq!(
            (&r["state"], &r["error"]),
            (&json!("failed"), &json!(out.reason)),
            "{r}"
        );
        assert!(r["diverged"].is_null(), "{r}");
    }
}

/// The message of an error of the mesh is given with a gas also when no cell is pressed flat: a piston over layers that jumps
/// beyond the other end. Its state and code are not judged here.
#[test]
fn e7_another_error_of_the_mesh_keeps_its_message() {
    let text = flow("density based", "")
        + "[dynamic_mesh]\nenabled = true\ndeformation = \"layering\"\nmoving_patches = [\"xmax\"]\n\
           displacement_expression_x = \"-1000 [m] * max(t / 1 [s] - 0.1, 0)\"\n";
    let (out, _) = run(&text);
    assert!(out.reason.starts_with("dynamic_mesh: step "), "{}", out.reason);
    assert_eq!(out.end_kind, None);
}
