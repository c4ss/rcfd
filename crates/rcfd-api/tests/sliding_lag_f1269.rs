//! F-1269 (ADR 1311), case checks: a `[mesh.sliding]` run with one pressure corrector makes the check
//! `solver.pressure_lag_check` on its sliding steps (W1 to W6), and the check changes no bit (D). Limits as registered in ADR
//! 1311 before the registered run.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use rcfd_fv::ddt::TimeScheme;
use serde_json::Value;
use std::sync::Mutex;

const ANNULUS: &str =
    "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nny = 8\nnx_right = 120\nny_right = 8";
const SECTOR: &str = "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nny = 8\nnx_right = 20\nny_right = 8\nsector_angle = 60.0";
const SST: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 1.0\nomega_initial = 2.0";

/// A sliding case at 1 rad/s with 3 outer iterations without relaxation.
fn text(mesh: &str, nu: f64, turbulence: &str, correctors: usize, dt: f64, extra: &str) -> String {
    let initial = if mesh == ANNULUS {
        "velocity_expression_x = \"0.5 [1/s] * x\"\nvelocity_expression_y = \"-0.5 [1/s] * y\""
    } else {
        "velocity = [0.0, 0.0, 1.0]"
    };
    format!(
        r#"[mesh]
{mesh}
nz = 1
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
angular_velocity = 1.0

[physics]
nu = {nu:?}

[initial]
{initial}

{turbulence}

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
{extra}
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

#[test]
fn w1_one_corrector_is_warned_of() {
    let (out, w) = drive(sim(&text(ANNULUS, 0.5, "", 1, 0.0075, "")));
    one_warning("W1", &w, 1);
    assert_ne!(out.state, "diverged");
}

#[test]
fn w2_silent_below_the_limit_with_two_correctors_and_when_off() {
    for (what, corr, dt, extra) in [
        ("step 0.001", 1, 0.001, ""),
        ("two correctors", 2, 0.0075, ""),
        ("off", 1, 0.0075, "pressure_lag_check = \"off\""),
    ] {
        let (_, w) = drive(sim(&text(ANNULUS, 0.5, "", corr, dt, extra)));
        println!("W2 {what}: {} warnings", w.len());
        assert!(w.is_empty(), "{what}: {w:?}");
    }
}

#[test]
fn w3_raise_stops_at_step_1() {
    let (out, _) = drive(sim(&text(
        ANNULUS,
        0.5,
        "",
        1,
        0.0075,
        "pressure_lag_check = \"raise\"",
    )));
    println!("W3: {} after {} steps, {}", out.state, out.iterations, out.reason);
    assert_eq!((out.state.as_str(), out.iterations), ("diverged", 1));
    assert!(out.reason.contains("pressure-lag check"));
}

#[test]
fn w4_a_sector_with_sst() {
    let (_, w) = drive(sim(&text(SECTOR, 1e-3, SST, 1, 0.0075, "")));
    one_warning("W4", &w, 1);
}

#[test]
fn w5_bdf2_is_checked_at_step_2() {
    let mut s = sim(&text(ANNULUS, 0.5, "", 1, 0.0075, ""));
    s.set_sliding_time_scheme(TimeScheme::Bdf2).unwrap();
    one_warning("W5", &drive(s).1, 2);
}

#[test]
fn w6_two_correctors_have_the_estimate_before_the_run() {
    let p = sim(&text(ANNULUS, 0.5, "", 2, 0.0075, ""))
        .pressure_lag_preflight()
        .unwrap();
    println!("W6: estimate {:.3} (1)", p.rho);
    assert!(p.rho < 1.0);
}

#[test]
fn d_the_check_changes_no_bit() {
    let bits = |extra: &str| {
        let mut s = sim(&text(ANNULUS, 0.5, "", 1, 0.0075, extra));
        for _ in 0..5 {
            s.step();
        }
        let p = s.pimple_solver_mut().unwrap();
        let mut v: Vec<u64> = p.u.values.iter().flatten().map(|x| x.to_bits()).collect();
        v.extend(p.p.values.iter().chain(&p.phi).map(|x| x.to_bits()));
        (v, p.lag_estimates.len())
    };
    let (on, off) = (bits(""), bits("pressure_lag_check = \"off\""));
    println!(
        "D: {} values, equal {}, estimates {} and {}",
        on.0.len(),
        on.0 == off.0,
        on.1,
        off.1
    );
    assert_eq!((on.1, off.1), (1, 0));
    assert!(on.0 == off.0);
}
