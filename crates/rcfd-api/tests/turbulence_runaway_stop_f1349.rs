//! F-1349 (ADR 1425): `turbulence.stop_on_runaway` ends a run whose turbulence quantities run away. Rows S1 to S8 and H, with the
//! limits registered in ADR 1425 before this file existed. The annulus and the channel are those of `turbulence_range_f1340.rs`
//! (ADR 1415), which run away at step 23 and at iteration 3. The cases are templates, so `rules_w19c` E2 does not evaluate them.

use rcfd_api::case::Case;
use rcfd_api::init::coarse_case;
use rcfd_api::runctl::{self, exit, RunOptions, RunOutcome};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::f64::consts::TAU;
use std::sync::Mutex;

const KEY: &str = "turbulence.stop_on_runaway";

/// The annulus for `steps` steps, with the lines `solver` in `[solver]`.
fn annulus(scheme: &str, steps: usize, solver: &str) -> String {
    let q = "((R^2 - 1) * (4 - R^2))";
    let c = 0.09 / 6.0;
    let ur = format!("(0.09 * {q}^2 / R * cos(6 * T))");
    let ut = format!(
        "(2 * (4 / (3 * R) - R / 3) - {:?} * {q} * R * (5 - 2 * R^2) * sin(6 * T))",
        4.0 * c
    );
    let of = |e: String| {
        e.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    let ux = of(format!("1 [m/s] * ({ur} * cos(T) - {ut} * sin(T))"));
    let uy = of(format!("1 [m/s] * ({ur} * sin(T) + {ut} * cos(T))"));
    let dt = 6.382 * TAU / 1980.0 / 2.0;
    format!(
        r#"[mesh]
generator = "annulus_3d_cylindrical_interface"
nx = 180
nx_right = 132
ny = 12
ny_right = 10
nz = 1
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
[mesh.sliding]
angular_velocity = 2.0
[physics]
nu = 0.001
[initial]
velocity_expression_x = "{ux}"
velocity_expression_y = "{uy}"
[turbulence]
model = "k_omega_sst"
k_initial = 0.01
omega_initial = 5.0
wall_omega = "automatic"
convection = "{scheme}"
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
time_scheme = "bdf2"
algorithm = "pimple"
n_outer = 3
convection = "linear_upwind"
non_orthogonal_correctors = 2
component_diagonal = "corrected"
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
{solver}dt = {dt:?}
end_time = {:?}
"#,
        dt * steps as f64
    )
}

/// A steady channel of `nx` by `ny` cells on `lx` by 1 with a uniform inlet; `model` is the text of `[turbulence]`.
fn channel(nx: usize, ny: usize, lx: f64, inlet: &str, model: &str, iterations: usize, tol: f64) -> String {
    format!(
        r#"[mesh]
generator = "box_2d"
nx = {nx}
ny = {ny}
lx = {lx:?}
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
{inlet}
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
max_iterations = {iterations}
tolerance_u = {tol:e}
tolerance_p = {tol:e}
[turbulence]
{model}
"#
    )
}

fn sim(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let errors = case.semantic_errors();
    assert!(errors.is_empty(), "{errors:?}\n{text}");
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn drive_with(s: Simulation, opts: &RunOptions) -> (RunOutcome, Vec<Value>, Simulation) {
    let s = Mutex::new(s);
    let mut events = Vec::new();
    let out = runctl::drive(&s, opts, &|| false, &mut |e| events.push(e.clone()));
    (out, events, s.into_inner().unwrap())
}

fn drive(s: Simulation) -> (RunOutcome, Vec<Value>, Simulation) {
    drive_with(s, &RunOptions::default())
}

/// The text with the key.
fn keyed(text: &str) -> String {
    assert_eq!(text.matches("[turbulence]\n").count(), 1);
    text.replace("[turbulence]\n", "[turbulence]\nstop_on_runaway = true\n")
}

/// The steady channel of ADR 1415 row R6.
fn steep(iterations: usize) -> String {
    let model = "model = \"k_omega_sst\"\nconvection = \"linear_upwind\"";
    channel(160, 64, 20.0, "omega_value = 5.0", model, iterations, 1e-9)
}

/// The run was ended by the key at `step`, with the sentence and nothing else.
fn ended(out: &RunOutcome, events: &[Value], s: &Simulation, quantity: &str, step: usize) {
    println!("{} after {}: {}", out.state, out.iterations, out.reason);
    let sentence = s.turbulence_runaway().expect("a runaway").message();
    assert_eq!((out.state, out.exit_code), ("diverged", exit::DIVERGED));
    assert_eq!((out.iterations, &out.reason), (step, &sentence));
    assert!(
        sentence.starts_with(&format!("{quantity} has run away: ")),
        "{sentence}"
    );
    assert!(events.iter().all(|e| e["kind"] != "turbulence_range"), "said twice");
    let fin = events.last().unwrap();
    assert_eq!((&fin["event"], &fin["reason"]), (&json!("finish"), &json!(sentence)));
    assert_eq!((&fin["ok"], &fin["exit_code"]), (&json!(false), &json!(6)));
    let (d, r) = (&fin["divergence"], &fin["turbulence_runaway"]);
    assert_eq!(
        (&d["kind"], &d["quantity"]),
        (&json!("turbulence_range"), &json!(quantity))
    );
    let (solver, at) = if s.is_steady() {
        ("steady", "iteration")
    } else {
        ("transient", "step")
    };
    assert_eq!((&d["solver"], &d[at]), (&json!(solver), &json!(step)));
    assert_eq!(d["last_good"], json!(step - 1));
    for k in ["cell", "position", "value", "limit"] {
        assert!(!r[k].is_null() && d[k] == r[k], "{k}: {d} {r}");
    }
    assert!(s.diverged() && s.is_done() && !s.is_converged());
}

fn bits(s: &Simulation) -> Vec<u64> {
    let mut out: Vec<u64> = s.velocity().values.iter().flatten().map(|x| x.to_bits()).collect();
    for name in ["p", "k", "omega", "nut"] {
        out.extend(s.field(name).unwrap().iter().map(|x| x.to_bits()));
    }
    out
}

#[test]
fn s1_the_annulus_ends_at_step_23() {
    let text = annulus("linear_upwind", 30, "");
    let (out, events, s) = drive(sim(&keyed(&text)));
    ended(&out, &events, &s, "omega", 23);
    // the state is that of the run with `false` after the same steps
    let mut free = sim(&keyed(&text).replace("stop_on_runaway = true", "stop_on_runaway = false"));
    assert_eq!(free.run(23), 23);
    assert!(!free.is_done() && free.failure().is_none() && !free.diverged());
    assert_eq!(bits(&free), bits(&s));
}

#[test]
fn s2_s4_the_steady_channel_ends_at_iteration_3() {
    let (out, events, s) = drive(sim(&keyed(&steep(5))));
    ended(&out, &events, &s, "omega", 3);
    // the iteration limit, and the limit of steps of the call, in the same step
    let (out, events, s) = drive(sim(&keyed(&steep(3))));
    ended(&out, &events, &s, "omega", 3);
    let opts = RunOptions {
        max_steps: Some(3),
        ..RunOptions::default()
    };
    let (out, events, s) = drive_with(sim(&keyed(&steep(5))), &opts);
    ended(&out, &events, &s, "omega", 3);
}

#[test]
fn s3_every_quantity_ends_a_steady_run() {
    for (model, inlet, names) in [
        ("k_omega_sst", "omega_value = 5.0", &["k", "omega"][..]),
        ("k_epsilon", "epsilon_value = 0.002", &["epsilon"]),
        ("spalart_allmaras", "", &["nuTilda"]),
    ] {
        let mut text = channel(16, 12, 4.0, inlet, &format!("model = \"{model}\""), 400, 1e-14);
        if model == "spalart_allmaras" {
            text = text.replace("turbulence_spec = \"values\"\nk_value = 0.005\n", "");
        }
        for name in names {
            let mut s = sim(&keyed(&text));
            assert_eq!(s.run(5), 5);
            let f = s.turbulence_model_mut().unwrap().scalar_mut(name).unwrap();
            f.values.fill(1e12);
            let (_, events, s) = drive(s);
            let r = s.turbulence_stop().unwrap_or_else(|| panic!("{model} {name}: goes on"));
            println!("S3 {model}: {}", r.message());
            assert_eq!((r.quantity.as_str(), r.step), (*name, 6));
            let fin = events.last().unwrap();
            assert_eq!((&fin["state"], &fin["exit_code"]), (&json!("diverged"), &json!(6)));
            assert_eq!(fin["reason"], json!(r.message()));
        }
    }
}

#[test]
fn s5_the_message_of_a_divergence_guard_stays() {
    // from step 15 on the rotor turns faster and faster, and the Courant guard ends the run before step 23
    let text = annulus("linear_upwind", 40, "divergence_courant_limit = 20.0\n")
        .replace("\"bdf2\"", "\"euler\"")
        .replace(
            "angular_velocity = 2.0\n",
            "motion = \"rotor\"\n[motions.rotor]\nregion = \"rotor\"\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\n\
             angle_expression = \"2 * t / 1 [s] + 1e4 * max(t / 1 [s] - 0.1469, 0)^2\"\n",
        );
    let (free, _, _) = drive(sim(&text));
    println!("S5 {} after {}: {}", free.state, free.iterations, free.reason);
    assert_eq!((free.state, free.exit_code), ("diverged", exit::DIVERGED));
    assert!(free.reason.contains("Courant") && (15..23).contains(&free.iterations));
    let (out, _, s) = drive(sim(&keyed(&text)));
    assert!(s.turbulence_stop().is_none());
    assert_eq!(
        (out.state, out.exit_code, out.iterations, &out.reason),
        (free.state, free.exit_code, free.iterations, &free.reason)
    );
    // both in one step: k is far outside in step 17, in which the rotor jumps by about 50 rad, enough for the guard at any viscosity
    let jump = text.replace("1e4 * max(t / 1 [s] - 0.1469, 0)", "1e7 * max(t / 1 [s] - 0.1699, 0)");
    assert_ne!(jump, text);
    let mut s = sim(&keyed(&jump));
    assert_eq!(s.run(16), 16);
    assert!(!s.is_done() && s.turbulence_runaway().is_none());
    let k = s.turbulence_model_mut().unwrap().scalar_mut("k").unwrap();
    k.values.fill(1e15);
    let (out, events, s) = drive(s);
    println!("S5 both: {}", out.reason);
    assert_eq!((out.iterations, s.turbulence_runaway().unwrap().step), (17, 17));
    assert!(s.turbulence_stop().is_none() && s.diverged());
    assert!(
        out.reason.contains("divergence guard") && !out.reason.contains("run away"),
        "{}",
        out.reason
    );
    assert_eq!((out.state, out.exit_code), ("diverged", exit::DIVERGED));
    assert_ne!(events.last().unwrap()["divergence"]["kind"], "turbulence_range");
}

#[test]
fn s6_a_session_of_the_service_ends_as_failed() {
    let svc = Service::new(ServiceConfig::default());
    let call = |m: &str, p: Value| svc.call(m, &p).unwrap_or_else(|e| panic!("{m}: {e:?}"));
    let open = || call("session.create", json!({ "toml": keyed(&steep(5)) }))["session"].clone();
    let failed = |what: &str, s: &Value, r: &Value| {
        assert_eq!(r["state"], "failed", "{what}: {r}");
        let m = r["error"].as_str().unwrap();
        assert!(
            m.starts_with("omega has run away: ") && m.contains(" at step 3,"),
            "{what}: {m}"
        );
        let polled = call("events.poll", json!({"after": 0, "session": s, "limit": 5000}));
        let of = |kind: &str| -> Vec<Value> {
            let all = polled["events"].as_array().unwrap();
            all.iter().filter(|e| e["kind"] == kind).cloned().collect()
        };
        assert_eq!(of("error").len(), 1, "{what}: {polled}");
        assert_eq!(of("error")[0]["data"]["message"], json!(m));
        assert!(
            of("finished").is_empty() && of("iteration").len() == 3,
            "{what}: {polled}"
        );
        assert!(of("warning").iter().all(|e| e["data"]["kind"] != "turbulence_range"));
    };
    let s = open();
    call("run.start", json!({ "session": s }));
    failed(
        "run.start",
        &s,
        &call("run.wait", json!({"session": s, "timeout_ms": 600_000})),
    );
    let s = open();
    failed("run.step", &s, &call("run.step", json!({"session": s, "count": 5})));
    let r = call("run.headless", json!({ "session": open() }));
    let o = &r["outcome"];
    assert_eq!((&o["state"], &o["exit_code"]), (&json!("diverged"), &json!(6)), "{o}");
    assert!(o["reason"].as_str().unwrap().starts_with("omega has run away: "), "{o}");
}

#[test]
fn s7_the_coarse_pre_solve_ignores_the_key() {
    let text = steep(5);
    let with = |t: &str| {
        t.replace(
            "[initial]\n",
            "[initial]\nmethod = \"coarse\"\ncoarse_factor = 2\ncoarse_iterations = 5\n",
        )
    };
    let of = |t: &str| coarse_case(&Case::parse_toml(&with(t)).unwrap()).unwrap();
    let (free, stop) = (of(&text), of(&keyed(&text)));
    assert_eq!(free.tree.get("mesh.nx").unwrap(), json!(80));
    assert_eq!(free.tree.content_hash(), stop.tree.content_hash());
    assert_eq!(stop.tree.get(KEY).unwrap(), json!(false));
}

#[test]
fn s8_a_session_goes_on_with_another_scheme_after_the_end() {
    let (_, _, mut s) = drive(sim(&keyed(&steep(40))));
    assert!(s.turbulence_stop().is_some() && s.failure().is_some());
    let limited = keyed(&steep(40)).replace(
        "\"k_omega_sst\"\nconvection = \"linear_upwind\"",
        "\"k_omega_sst\"\nconvection = \"tvd_van_leer\"",
    );
    s.reconfigure_turbulence(&Case::parse_toml(&limited).unwrap()).unwrap();
    assert!(!s.is_done() && !s.diverged() && s.failure().is_none() && s.turbulence_runaway().is_none());
    assert_eq!(s.run(20), 20);
    assert!(s.failure().is_none() && s.turbulence_runaway().is_none() && !s.diverged());
}

/// The content hash that a build of ff58f7dce, which does not know the key, gives the steady channel.
const BASE_HASH: u64 = 0xd3bf_0007_4c6e_0476;

#[test]
fn h_hash_and_text_at_the_default() {
    let text = steep(5);
    let of = |t: &str| Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}"));
    let off = keyed(&text).replace("stop_on_runaway = true", "stop_on_runaway = false");
    let (none, off, on) = (of(&text), of(&off), of(&keyed(&text)));
    println!("H {:#018x}", none.tree.content_hash());
    // that build had the averaged component diagonal as the default (ADR 1386)
    let averaged = of(&text.replace("[solver]\n", "[solver]\ncomponent_diagonal = \"averaged\"\n"));
    assert_eq!(averaged.tree.content_hash(), BASE_HASH);
    // `true` is the default (ADR 1534, amendment 3)
    assert_eq!(none.tree.content_hash(), on.tree.content_hash());
    assert_eq!(none.to_toml(), on.to_toml());
    assert_eq!(none.to_json_string(), on.to_json_string());
    assert!(!none.to_toml().contains("stop_on_runaway"));
    assert_ne!(none.tree.content_hash(), off.tree.content_hash());
    let read = of(&off.to_toml());
    assert_eq!(read.tree.content_hash(), off.tree.content_hash());
    assert_eq!(read.tree.get(KEY).unwrap(), json!(false));
}
