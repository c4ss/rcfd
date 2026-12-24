//! F-1337 (ADR 1446), case checks: a sliding sector with `solver.periodic_partner = "implicit"` and one pressure corrector without
//! relaxation is warned of (`pressure_lag`) before it diverges (W1); with the default correctors it runs without the warning (W2).
//! Limits as registered in ADR 1446 amendment 1 before this file existed, the start in amendment 2.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use serde_json::Value;
use std::sync::Mutex;

/// The largest speed `V` of the library runs of ADR 1446.
const V: f64 = 2.9;

/// The rotor turns at 4 rad/s against a flow between cylinders, with the three waves in a pitch of path M4 (ADR 1398) or without;
/// `correctors` is a line of `[solver]` or nothing.
fn text(waves: bool, correctors: &str) -> String {
    let q = "((R^2 - 1) * (4 - R^2))";
    let (mut ur, mut ut) = ("0".to_string(), "(-2 * (4 / (3 * R) - R / 3))".to_string());
    if waves {
        ur = format!("(0.09 * {q}^2 / R * cos(6 * T))");
        ut = format!("({ut} - 0.06 * {q} * R * (5 - 2 * R^2) * sin(6 * T))");
    }
    let sub = |e: String| {
        e.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    let ux = sub(format!("1 [m/s] * ({ur} * cos(T) - {ut} * sin(T))"));
    let uy = sub(format!("1 [m/s] * ({ur} * sin(T) + {ut} * cos(T))"));
    format!(
        r#"[mesh]
generator = "annulus_3d_sector_cylindrical_interface"
sector_angle = 60.0
nx = 24
ny = 8
nx_right = 20
ny_right = 8
nz = 1
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
angular_velocity = 4.0
sector_as_annulus = true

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
{correctors}
alpha_u = 1.0
alpha_p = 1.0
convection = "central"
non_orthogonal_correctors = 2
periodic_partner = "implicit"
dt = 0.01
end_time = 100.0
"#
    )
}

/// 40 driven steps: the outcome, the `pressure_lag` warnings and the largest speed at the end.
fn drive(waves: bool, correctors: &str) -> (RunOutcome, Vec<Value>, f64) {
    let t = text(waves, correctors);
    let case = Case::parse_toml(&t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}")));
    let opts = RunOptions {
        max_steps: Some(40),
        ..RunOptions::default()
    };
    let mut warnings = Vec::new();
    let out = runctl::drive(&sim, &opts, &|| false, &mut |e| {
        if e["event"] == "warning" && e["kind"] == "pressure_lag" {
            warnings.push(e.clone());
        }
    });
    let mut sim = sim.into_inner().unwrap();
    let u = &sim.pimple_solver_mut().unwrap().u.values;
    let speed = |u: &[f64; 3]| u.iter().map(|x| x * x).sum::<f64>().sqrt();
    let top = u
        .iter()
        .map(speed)
        .fold(0.0, |m: f64, x| if x.is_nan() { f64::INFINITY } else { m.max(x) });
    (out, warnings, top)
}

fn warned_and_diverged(waves: bool) {
    let (out, w, top) = drive(waves, "n_correctors = 1");
    println!(
        "W1: {} after {} steps, speed {top:.3e}, {w:?}",
        out.state, out.iterations
    );
    assert_eq!(w.len(), 1);
    assert_eq!(w[0]["step"], 1);
    assert!(w[0]["rho"].as_f64().unwrap() >= 1.0);
    let m = w[0]["message"].as_str().unwrap();
    assert!(m.contains("solver.n_correctors") && m.contains("solver.dt"), "{m}");
    assert_eq!(out.state, "diverged");
}

#[test]
fn w1_one_corrector_is_warned_of_before_it_diverges() {
    warned_and_diverged(true);
}

/// The first set-up of W1, without the waves: warned of at step 1, wrong by up to 38 % in speed, but not diverged (amendment 2).
#[test]
#[ignore = "known miss, ADR 1446 amendment 2"]
fn w1_smooth_start_known_miss() {
    warned_and_diverged(false);
}

#[test]
fn w2_the_default_correctors_run_without_the_warning() {
    let (out, w, top) = drive(true, "");
    println!(
        "W2: {} after {} steps, speed {top:.3} ({}), {} warnings",
        out.state,
        out.iterations,
        2.0 * V,
        w.len()
    );
    assert!(w.is_empty(), "{w:?}");
    assert_ne!(out.state, "diverged");
    assert!(top <= 2.0 * V);
}
