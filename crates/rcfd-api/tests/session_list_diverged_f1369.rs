//! F-1369 (ADR 1456), row L1: `session.list` has `diverged: true` in the row of a session whose run diverged and no such
//! member in any other row. The cases are templates, so `rules_w19c` E2 does not evaluate them.

use rcfd_api::service::{Service, ServiceConfig};
use serde_json::{json, Value};

/// The cavity of `service_diverged_f1357.rs` in PISO steps, with a limit of the Courant number.
fn cavity(limit: &str) -> String {
    format!(
        r#"[mesh]
generator = "cavity_2d"
nx = 12
ny = 12
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
convection = "upwind"
algorithm = "piso"
divergence_courant_limit = {limit}
dt = 0.05
end_time = 0.1
"#
    )
}

/// The rotor of `service_diverged_f1357.rs` V4, whose coupling does not converge within its cap: failed, not diverged.
const ROTOR: &str = r#"[mesh]
generator = "annulus_3d_cylindrical_interface"
nx = 48
nx_right = 40
ny = 6
ny_right = 6
nz = 1
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
[mesh.sliding]
motion = "rotor"
rotor_walls = "rotating"
[physics]
nu = 1.0
[initial]
velocity_expression_x = "-0.2 [1/s] * y"
velocity_expression_y = "0.2 [1/s] * x"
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
dt = 0.005
end_time = 0.1
[motions.rotor]
kind = "solved"
region = "rotor"
axis = [0.0, 0.0, 1.0]
inertia = 0.01
[motions.rotor.initial]
angular_velocity = 1.0
[motions.rotor.coupling]
scheme = "implicit"
torque_scale = 1.0
relaxation = "fixed"
first_factor = 1.0
max_iterations = 5
"#;

#[test]
fn l1_only_the_row_of_a_diverged_session_says_diverged() {
    let svc = Service::new(ServiceConfig::default());
    let call = |m: &str, p: Value| svc.call(m, &p).unwrap_or_else(|e| panic!("{m}: {e:?}"));
    let open = |text: &str| call("session.create", json!({ "toml": text }))["session"].clone();
    let ran = |text: &str, state: &str| {
        let s = open(text);
        call("run.start", json!({ "session": s }));
        let r = call("run.wait", json!({"session": s, "timeout_ms": 120_000}));
        assert_eq!(r["state"], state, "{r}");
        s
    };
    let diverged = ran(&cavity("1e-3"), "failed");
    let failed = ran(ROTOR, "failed");
    let finished = ran(&cavity("50.0"), "finished");
    let defined = open(&cavity("50.0"));
    let rows = call("session.list", json!({}))["sessions"].clone();
    println!("{rows}");
    let said: Vec<_> = [&diverged, &failed, &finished, &defined]
        .map(|s| rows.as_array().unwrap().iter().find(|r| &r["session"] == s).unwrap())
        .iter()
        .map(|r| (r["state"].as_str().unwrap(), r.get("diverged")))
        .collect();
    let yes = json!(true);
    assert_eq!(
        said,
        [
            ("failed", Some(&yes)),
            ("failed", None),
            ("finished", None),
            ("defined", None)
        ]
    );
}
