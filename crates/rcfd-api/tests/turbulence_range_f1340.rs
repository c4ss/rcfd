//! F-1340 (ADR 1415): a run whose turbulence quantities run away says so. R1, R2, R4 and R5 on the sliding annulus of ADR 1394
//! amendment 2, where omega jumps at step 23 with `turbulence.convection = "linear_upwind"`; R3 on a small steady channel, A
//! (ignored, a report) on a finer one, W the rule SV309. Limits as registered in ADR 1415 before this code ran. The cases are
//! templates, so `rules_w19c` E2 does not evaluate them.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, exit, RunOptions, RunOutcome};
use rcfd_api::schema::CONVECTION_SCHEMES;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use rcfd_api::turbulence_range::RangeWatch;
use rcfd_fv::{ScalarField, VectorField};
use serde_json::{json, Value};
use std::f64::consts::TAU;
use std::sync::Mutex;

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

fn drive(s: Simulation) -> (RunOutcome, Vec<Value>, Simulation) {
    let s = Mutex::new(s);
    let mut events = Vec::new();
    let out = runctl::drive(&s, &RunOptions::default(), &|| false, &mut |e| events.push(e.clone()));
    (out, events, s.into_inner().unwrap())
}

fn warned(events: &[Value]) -> Vec<&Value> {
    events.iter().filter(|e| e["kind"] == "turbulence_range").collect()
}

/// Every part of the sentence.
fn said(place: &str, text: &str) {
    for part in [
        "omega has run away: ",
        " at step 23, in cell ",
        "1000 times the largest value",
        "are not a solution",
        "turbulence.convection = \"linear_upwind\" has no limiter: use \"tvd_van_leer\"",
    ] {
        assert!(text.contains(part), "{place}: no '{part}' in: {text}");
    }
}

#[test]
fn r1_a_runaway_of_omega_is_one_warning_and_part_of_the_reason() {
    let (out, events, s) = drive(sim(&annulus("linear_upwind", 30, "")));
    println!("R1 {} after {}: {}", out.state, out.iterations, out.reason);
    // the state and the exit code are those of a run that reached its end time
    assert_eq!((out.state, out.exit_code, out.iterations), ("finished", exit::OK, 30));
    said("reason", &out.reason);
    let w = warned(&events);
    assert_eq!(w.len(), 1);
    assert_eq!((&w[0]["event"], &w[0]["step"]), (&json!("warning"), &json!(23)));
    said("warning", w[0]["message"].as_str().unwrap());
    let fin = events.last().unwrap();
    assert_eq!(fin["reason"], json!(out.reason));
    assert_eq!(fin["turbulence_runaway"]["cell"], w[0]["cell"]);
    said("report page", &s.html_report().replace("&quot;", "\""));
    said(
        "status",
        s.status_json()["turbulence_runaway"]["message"].as_str().unwrap(),
    );
}

#[test]
fn r2_a_limited_scheme_does_not_run_away_and_nothing_is_said() {
    let (out, events, s) = drive(sim(&annulus("tvd_van_leer", 60, "")));
    println!("R2 {} after {}: {}", out.state, out.iterations, out.reason);
    assert_eq!((out.state, out.iterations), ("finished", 60));
    assert!(!out.reason.contains("run away"), "{}", out.reason);
    assert!(warned(&events).is_empty() && s.turbulence_runaway().is_none());
    assert!(events.last().unwrap().get("turbulence_runaway").is_none());
}

const MODELS: [(&str, &str, &[&str]); 3] = [
    ("k_omega_sst", "omega_value = 5.0", &["k", "omega"]),
    ("k_epsilon", "epsilon_value = 0.002", &["epsilon"]),
    ("spalart_allmaras", "nut_ratio = 3.0", &["nuTilda"]),
];

#[test]
fn r3_every_quantity_of_a_steady_run_is_watched() {
    for (model, inlet, names) in MODELS {
        let inlet = if model == "spalart_allmaras" { "" } else { inlet };
        let mut text = channel(16, 12, 4.0, inlet, &format!("model = \"{model}\""), 400, 1e-14);
        if model == "spalart_allmaras" {
            text = text.replace("turbulence_spec = \"values\"\nk_value = 0.005\n", "");
        }
        for name in names {
            let mut s = sim(&text);
            for _ in 0..5 {
                s.step();
            }
            assert!(s.turbulence_runaway().is_none(), "{model}");
            let f = s.turbulence_model_mut().unwrap().scalar_mut(name).unwrap();
            f.values.fill(1e12);
            s.step();
            let r = s
                .turbulence_runaway()
                .unwrap_or_else(|| panic!("R3 {model} {name}: not seen"));
            println!("R3 {model}: {}", r.message());
            assert_eq!((r.quantity.as_str(), r.step), (*name, 6));
            assert!(r.scheme.is_none() && !r.message().contains("limiter"));
        }
    }
}

#[test]
fn r3_a_value_that_is_not_finite_is_outside_and_the_limit_is_the_largest_so_far() {
    let laminar = channel(4, 4, 1.0, "", "model = \"laminar\"", 1, 1e-6)
        .replace(
            "turbulence = \"inlet\"\nturbulence_spec = \"values\"\nk_value = 0.005\n",
            "",
        )
        .replace("turbulence = \"wall\"\n", "");
    let s = sim(&laminar);
    let g = &s.geom;
    let u = VectorField::uniform("U", g, [2.0, 0.0, 0.0]);
    for name in ["k", "omega", "epsilon", "nuTilda", "Rxx"] {
        let mut f = ScalarField::uniform(name, g, 1.0);
        let mut w = RangeWatch::default();
        w.start(g, &[], &[(name, &f)]);
        assert!(!w.observe(g, &u, &[(name, &f)], 1), "{name}");
        // a stop of the flow does not lower the limit
        f.values[3] = 3.9e3;
        let rest = VectorField::uniform("U", g, [0.0; 3]);
        let seen = w.observe(g, &rest, &[(name, &f)], 2);
        assert_eq!(seen, name == "nuTilda", "{name}: limits 4e3, 8e3, 3.2e4, 2.8e3");
        let mut w = RangeWatch::default();
        w.start(g, &[], &[(name, &f)]);
        for bad in [f64::NAN, f64::INFINITY] {
            let mut w = w.clone();
            f.values[5] = bad;
            assert!(w.observe(g, &u, &[(name, &f)], 2), "{name} {bad}");
            let r = w.found().unwrap();
            assert_eq!((r.cell, r.step, r.quantity.as_str()), (5, 2, name));
            assert!(r.to_json()["value"].is_null() && r.message().contains("run away"));
            assert!(!w.observe(g, &u, &[(name, &f)], 3), "said twice");
        }
    }
}

#[test]
fn r4_a_run_that_ends_with_its_own_message_keeps_it() {
    // from step 26 on the rotor turns faster and faster, and the Courant guard ends the run (Euler, which such a motion needs)
    let text = annulus("linear_upwind", 40, "divergence_courant_limit = 20.0\n")
        .replace("\"bdf2\"", "\"euler\"")
        .replace(
            "angular_velocity = 2.0\n",
            "motion = \"rotor\"\n[motions.rotor]\nregion = \"rotor\"\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\n\
         angle_expression = \"2 * t / 1 [s] + 1e4 * max(t / 1 [s] - 0.263, 0)^2\"\n",
        );
    let (out, events, s) = drive(sim(&text));
    println!("R4 {} after {}: {}", out.state, out.iterations, out.reason);
    assert_eq!((out.state, out.exit_code), ("diverged", exit::DIVERGED));
    assert!(
        out.reason.contains("Courant") && !out.reason.contains("run away"),
        "{}",
        out.reason
    );
    // it is said, but beside the reason
    assert!(s.turbulence_runaway().is_some());
    assert_eq!(warned(&events).len(), 1);
}

#[test]
fn r5_the_service_says_it_once() {
    let svc = Service::new(ServiceConfig::default());
    let call = |m: &str, p: Value| svc.call(m, &p).unwrap_or_else(|e| panic!("{m}: {e:?}"));
    let toml = annulus("linear_upwind", 30, "");
    let s = call("session.create", json!({ "toml": toml }))["session"].clone();
    call("run.start", json!({ "session": s }));
    let r = call("run.wait", json!({"session": s, "timeout_ms": 600_000}));
    assert_eq!(r["state"], "finished", "{r}");
    said(
        "run_status",
        r["simulation"]["turbulence_runaway"]["message"].as_str().unwrap(),
    );
    let log = call("log.tail", json!({"session": s, "lines": 2000})).to_string();
    assert_eq!(log.matches("omega has run away").count(), 1, "{log}");
    let polled = call("events.poll", json!({"after": 0, "session": s, "limit": 5000}));
    let events = polled["events"].as_array().unwrap();
    let w: Vec<_> = events
        .iter()
        .filter(|e| e["data"]["kind"] == "turbulence_range")
        .collect();
    assert_eq!(w.len(), 1, "{polled}");
    assert_eq!(w[0]["kind"], "warning");
    said("event", w[0]["data"]["message"].as_str().unwrap());
}

#[test]
fn r6_a_steady_channel_can_run_away_too() {
    let model = "model = \"k_omega_sst\"\nconvection = \"linear_upwind\"";
    let (out, events, _) = drive(sim(&channel(160, 64, 20.0, "omega_value = 5.0", model, 5, 1e-9)));
    println!("R6 {} after {}: {}", out.state, out.iterations, out.reason);
    assert_eq!(
        (out.state, out.exit_code, out.iterations),
        ("not_converged", exit::NOT_CONVERGED, 5)
    );
    let w = warned(&events);
    assert_eq!(w.len(), 1);
    assert_eq!((&w[0]["quantity"], &w[0]["step"]), (&json!("omega"), &json!(3)));
    assert!(
        out.reason.ends_with(w[0]["message"].as_str().unwrap()),
        "{}",
        out.reason
    );
}

#[test]
fn w_the_rule_names_the_four_schemes_without_a_limiter() {
    let models = [
        ("laminar", false),
        ("k_epsilon", true),
        ("k_omega_sst", true),
        ("spalart_allmaras", true),
        ("rsm", true),
        ("smagorinsky", false),
        ("wale", false),
        ("mixing_length", false),
    ];
    let found = |case: &Case| -> Vec<_> {
        rcfd_api::rules::check_case(case, None)
            .into_iter()
            .filter(|d| d.id == "SV309")
            .collect()
    };
    for (model, transported) in models {
        for scheme in CONVECTION_SCHEMES {
            let mut case = Case::default();
            case.set("turbulence.model", json!(model)).unwrap();
            assert!(found(&case).is_empty(), "{model}: the default scheme");
            case.set("turbulence.convection", json!(scheme)).unwrap();
            let d = found(&case);
            let want = transported && ["central", "blended", "linear_upwind", "quick"].contains(scheme);
            assert_eq!(d.len(), usize::from(want), "{model} {scheme}");
            let Some(d) = d.first() else { continue };
            assert_eq!(d.path, "turbulence.convection");
            for part in [*scheme, "tvd_van_leer", "%", "limiter"] {
                assert!(d.message.contains(part), "{part} in {}", d.message);
            }
            let fix = d.fix.as_ref().unwrap();
            case.set(fix["path"].as_str().unwrap(), fix["value"].clone()).unwrap();
            assert!(found(&case).is_empty(), "{model} {scheme}: the fix");
        }
    }
}

/// Row A: what the scheme changes in a developing channel of 20 by 1.
#[test]
#[ignore = "ADR 1415 row A, a report; about ten minutes"]
fn a_report_of_the_accuracy_of_the_schemes() {
    for (nx, ny) in [(40, 16), (80, 32), (160, 64)] {
        for scheme in ["upwind", "tvd_van_leer", "linear_upwind", "quick"] {
            let model = format!("model = \"k_omega_sst\"\nconvection = \"{scheme}\"");
            let drag = "[reports.drag]\ntype = \"force\"\npatch = \"ymin\"\ndirection = [1.0, 0.0, 0.0]\n";
            let text = channel(nx, ny, 20.0, "omega_value = 5.0", &model, 20_000, 1e-9) + drag;
            let mut s = sim(&text);
            let mut end = s.step();
            while !s.is_converged() && s.turbulence_runaway().is_none() && s.iteration() < 20_000 {
                end = s.step();
                if s.iteration() % 1000 == 0 {
                    println!("  {}: res_u {:.3e} res_p {:.3e}", s.iteration(), end.res_u, end.res_p);
                }
            }
            let k = s.field("k").unwrap();
            let x = s.geom.mesh.cell_centres();
            let last = 20.0 - 20.0 / nx as f64;
            let out = (0..k.len())
                .filter(|c| x[*c][0] > last)
                .map(|c| k[c])
                .fold(0.0, f64::max);
            let low = s.field("omega").unwrap().into_iter().fold(f64::INFINITY, f64::min);
            let drag: Vec<_> = s
                .report_values()
                .into_iter()
                .filter_map(|r| r.1.ok())
                .map(|r| r.value)
                .collect();
            println!(
                "A {nx}x{ny} {scheme}: converged {} after {}, drag {drag:?}, k at the outlet {out:.8e}, smallest omega {low:.3e}, residuals {:.1e} {:.1e}, {:?}",
                s.is_converged(),
                s.iteration(),
                end.res_u,
                end.res_p,
                s.turbulence_runaway().map(|r| r.message())
            );
        }
    }
}
