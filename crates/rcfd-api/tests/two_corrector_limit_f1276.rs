//! F-1276 (ADR 1455), case checks: a turning order case whose pressure lag grows past the level of SV301 during the run is warned
//! of by name before it grows (R1), below the limit it is not (R2); the remedy named works on a sliding mesh (R3); the look
//! changes no bit (N2) and is bounded in number (N3). Limits as registered in ADR 1455, amendment 1.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, LookPlan, RunOptions};
use rcfd_api::sim::Simulation;
use serde_json::Value;
use std::sync::Mutex;

/// Step per Courant number of the first step, largest over the cells in the frame at rest.
const DT_PER_COURANT: f64 = 0.0229;

/// The order case of ADR 1286 with `nu = 1e-5` and `piso`.
fn text(correctors: usize, courant: f64, more: &str) -> String {
    let sub = |e: &str| {
        e.replace('Q', "((R^2 - 1) * (4 - R^2))")
            .replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    let ur = "0.09 * Q^2 / R * cos(3 * T)";
    let ut = "(2 * (4 / (3 * R) - R / 3) - 0.12 * Q * R * (5 - 2 * R^2) * sin(3 * T))";
    let ux = sub(&format!("1 [m/s] * ({ur} * cos(T) - {ut} * sin(T))"));
    let uy = sub(&format!("1 [m/s] * ({ur} * sin(T) + {ut} * cos(T))"));
    let dt = DT_PER_COURANT * courant;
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
nu = 1e-5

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
algorithm = "piso"
n_correctors = {correctors}
convection = "central"
non_orthogonal_correctors = 2
dt = {dt:?}
end_time = 1000.0
{more}"#
    )
}

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

/// The bits of the velocity, the pressure and the flux.
fn bits(s: &Simulation) -> Vec<u64> {
    let s = s.pimple_solver().unwrap();
    let u = s.u.values.iter().flatten();
    u.chain(&s.p.values).chain(&s.phi).map(|x| x.to_bits()).collect()
}

fn speed(s: &Simulation) -> f64 {
    let u = &s.pimple_solver().unwrap().u.values;
    u.iter().map(|v| rcfd_core::vec3::norm(*v)).fold(0.0, f64::max)
}

/// `steps` driven steps: the `SV301` warnings with the number of steps before each, and the simulation.
fn drive(s: Simulation, steps: usize) -> (Vec<(u64, Value)>, Simulation) {
    let opts = RunOptions {
        max_steps: Some(steps),
        status_every: 1,
        ..RunOptions::default()
    };
    let (mut warnings, mut done) = (Vec::new(), 0);
    let m = Mutex::new(s);
    runctl::drive(&m, &opts, &|| false, &mut |e| {
        if let Some(i) = e["index"].as_u64() {
            done = i;
        }
        if e["event"] == "warning" && e["rule"] == "SV301" {
            warnings.push((done, e.clone()));
        }
    });
    (warnings, m.into_inner().unwrap())
}

#[test]
fn r1_a_lag_that_grows_during_the_run_is_warned_of() {
    let s = sim(&text(2, 9.2, ""));
    let before = s.pressure_lag_preflight().unwrap().rho;
    let (w, s) = drive(s, 45);
    println!(
        "R1: estimate before the run {before:.3}, {w:?}, speed after 45 steps {:.3}",
        speed(&s)
    );
    assert!(before < 1.3);
    assert_eq!(w.len(), 1);
    assert!(w[0].0 < 30, "amendment 2");
    assert!(speed(&s) <= 4.0, "the warning comes before the growth");
    let e = &w[0].1;
    assert_eq!(e["path"], "solver.n_correctors");
    assert_eq!(e["fix"], serde_json::json!({"path": "solver.n_correctors", "value": 3}));
    let m = e["message"].as_str().unwrap();
    assert!(m.contains("solver.dt") && !m.contains("\"adaptive\""), "{m}");
    // the fix that the warning names
    let (w, s) = drive(sim(&text(3, 9.2, "")), 60);
    println!("R1 with 3 correctors: {} warnings, speed {:.3}", w.len(), speed(&s));
    assert!(w.is_empty() && speed(&s) <= 4.0);
}

#[test]
fn r2_silent_below_the_limit() {
    let (w, s) = drive(sim(&text(2, 4.9, "")), 200);
    println!("R2: {w:?}, speed {:.3}", speed(&s));
    assert!(w.is_empty() && speed(&s) <= 4.0);
}

#[test]
fn r3_the_warning_before_the_run_names_a_remedy_that_exists() {
    let s = sim(&text(2, 24.5, ""));
    let d = rcfd_api::rules::dynamic_setup_diagnostics(&s);
    let d = d.iter().find(|d| d.id == "SV301").expect("SV301 before the run");
    println!("R3: {}", d.message);
    assert!(!d.message.contains("\"adaptive\""));
    assert_eq!(d.fix.as_ref().unwrap()["value"], 3);
    let adaptive = text(2, 24.5, "corrector_control = \"adaptive\"\n");
    let built = Case::parse_toml(&adaptive).map(|c| Simulation::new(&c).is_ok());
    assert!(!matches!(built, Ok(true)), "a sliding case refuses the adaptive count");
}

#[test]
fn n2_the_look_changes_no_bit() {
    for (courant, steps) in [(9.2, 30), (4.9, 30)] {
        let on = drive(sim(&text(2, courant, "")), steps).1;
        let off = drive(sim(&text(2, courant, "pressure_lag_check = \"off\"\n")), steps).1;
        assert_eq!(on.iteration(), steps);
        assert!(bits(&on) == bits(&off), "Courant {courant}");
        let s = on.pimple_solver().unwrap();
        assert!(s.lag_estimates.is_empty() && s.lag_warnings.is_empty());
        assert!(s.settings.pressure_lag_check.is_none() && !s.settings.moving_mesh_lag);
    }
}

#[test]
fn n3_the_number_of_looks_is_bounded() {
    let looks = |co: &dyn Fn(usize) -> f64| {
        let mut p = LookPlan::default();
        (0..1000).filter(|&n| p.due(co(n))).collect::<Vec<_>>()
    };
    let (constant, growing) = (looks(&|_| 8.0), looks(&|n| 1.01f64.powi(n as i32)));
    let wild = looks(&|n| if n % 2 == 0 { 5.0 } else { 50.0 * (n + 1) as f64 });
    println!("N3: constant {constant:?}, growing {growing:?}, wild {wild:?}");
    assert_eq!(constant[..5], [0, 2, 8, 26, 80]);
    for l in [&constant, &growing, &wild] {
        assert!((1..=7).contains(&l.len()), "{l:?}");
    }
    assert!(looks(&|_| 3.9).is_empty() && looks(&|_| f64::NAN).is_empty());
}
