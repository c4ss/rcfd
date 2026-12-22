//! F-1272 (ADR 1315), case checks: the sliding order case of ADR 1286 as a case file with one pressure corrector is warned of by
//! name above the step limit and not below it (W1 to W3), and the estimates of the shipped sliding cases (P, recorded). Limits
//! as registered in ADR 1315 before the registered run.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use rcfd_fv::ddt::TimeScheme;
use serde_json::Value;
use std::f64::consts::TAU;
use std::sync::Mutex;

/// The order case with a step that turns the rotor by `m` pattern lengths `2 pi/720`.
fn text(correctors: usize, m: f64) -> String {
    let sub = |e: &str| {
        e.replace('Q', "((R^2 - 1) * (4 - R^2))")
            .replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    let ur = "0.09 * Q^2 / R * cos(3 * T)";
    let ut = "(2 * (4 / (3 * R) - R / 3) - 0.12 * Q * R * (5 - 2 * R^2) * sin(3 * T))";
    let ux = sub(&format!("1 [m/s] * ({ur} * cos(T) - {ut} * sin(T))"));
    let uy = sub(&format!("1 [m/s] * ({ur} * sin(T) + {ut} * cos(T))"));
    let dt = m * TAU / 720.0 / 2.0;
    format!(
        r#"[mesh]
generator = "annulus_3d_cylindrical_interface"
nx = 144
ny = 8
nx_right = 120
ny_right = 8
nz = 1
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
angular_velocity = 2.0

[physics]
nu = 0.01

[initial]
velocity_expression_x = "{ux}"
velocity_expression_y = "{uy}"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "pimple"
n_outer = 3
n_correctors = {correctors}
alpha_u = 1.0
alpha_p = 1.0
convection = "central"
non_orthogonal_correctors = 2
dt = {dt:?}
end_time = 100.0
"#
    )
}

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

/// Three driven steps: the outcome and the `pressure_lag` warnings.
fn drive(s: Simulation) -> (RunOutcome, Vec<Value>) {
    let opts = RunOptions {
        max_steps: Some(3),
        ..RunOptions::default()
    };
    let mut warnings = Vec::new();
    let out = runctl::drive(&Mutex::new(s), &opts, &|| false, &mut |e| {
        if e["event"] == "warning" && e["kind"] == "pressure_lag" {
            warnings.push(e.clone());
        }
    });
    (out, warnings)
}

fn one_warning(id: &str, w: &[Value], step: u64) {
    println!("{id}: {w:?}");
    assert_eq!(w.len(), 1, "{id}");
    assert_eq!(w[0]["step"], step, "{id}");
    assert!(w[0]["rho"].as_f64().unwrap() >= 1.0, "{id}");
    let m = w[0]["message"].as_str().unwrap();
    assert!(
        m.contains("solver.n_correctors") && m.contains("solver.dt"),
        "{id}: {m}"
    );
}

fn bdf2(t: &str) -> Simulation {
    let mut s = sim(t);
    s.set_sliding_time_scheme(TimeScheme::Bdf2).unwrap();
    s
}

#[test]
fn w1_euler_at_8_q720_is_warned_of() {
    one_warning("W1", &drive(sim(&text(1, 8.0))).1, 1);
}

#[test]
fn w2_silent_below_the_limit_and_with_two_correctors() {
    for (what, s) in [
        ("Euler 4 q720", sim(&text(1, 4.0))),
        ("Euler 8 q720, two correctors", sim(&text(2, 8.0))),
        ("BDF2 8 q720", bdf2(&text(1, 8.0))),
    ] {
        let (_, w) = drive(s);
        println!("W2 {what}: {} warnings", w.len());
        assert!(w.is_empty(), "{what}: {w:?}");
    }
}

#[test]
fn w3_bdf2_at_12_q720_is_warned_of() {
    one_warning("W3", &drive(bdf2(&text(1, 12.0))).1, 2);
}

#[test]
fn p_estimates_of_the_shipped_sliding_cases() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
    let rules = "crates/rcfd-mcp/tests/rotor_rules_f1033";
    let mut files = vec!["bench/speed/c11_sliding_annulus.toml".to_string()];
    files.extend(["a3", "d0", "d1"].map(|n| format!("{rules}/{n}.toml")));
    for f in files {
        let t = std::fs::read_to_string(format!("{root}{f}")).unwrap();
        let rho = match Case::parse_toml(&t) {
            Ok(c) => match Simulation::new(&c) {
                Ok(s) => format!("{:?}", s.pressure_lag_preflight().map(|p| (p.rho, p.n_correctors))),
                Err(e) => format!("not built: {}", e[0].message),
            },
            Err(e) => format!("not parsed: {}", e[0].message),
        };
        println!("P {f}: estimate and correctors {rho}");
    }
}
