//! The small sliding cases of F-1452 (ADR 1591): the annulus of ADR 0637 and the sector of ADR 0646, a little over 40 steps a turn.
#![allow(dead_code)]

const CASE: &str = r#"title = "F-1452"

[mesh]
@GEN@
nz = 1
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
angular_velocity = 1.0

[physics]
nu = 0.01

[initial]
velocity_expression_x = "@UX@"
velocity_expression_y = "@UY@"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[reports.moment_inner]
type = "moment"
patch = "inner"
direction = [0.0, 0.0, 1.0]

[reports.moment_outer]
type = "moment"
patch = "outer"
direction = [0.0, 0.0, 1.0]

[reports.force_inner]
type = "force"
patch = "inner"
direction = [1.0, 0.0, 0.0]

[reports.force_outer]
type = "force"
patch = "outer"
direction = [1.0, 0.0, 0.0]

[solver]
algorithm = "pimple"
n_outer = 2
time_scheme = "euler"
convection = "upwind"
non_orthogonal_correctors = 2
momentum_rel_tol = 1e-6
pressure_rel_tol = 1e-6
dt = 0.1553
end_time = 1000.0
"#;

const ANNULUS: &str = "generator = \"annulus_3d_cylindrical_interface\"\nnx = 48\nnx_right = 40\nny = 4\nny_right = 4";
const SECTOR: &str =
    "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 8\nnx_right = 7\nny = 4\nny_right = 4\nsector_angle = 60.0";
pub const SST: &str =
    "\n[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"automatic\"\nstop_on_runaway = false\n";

/// Steps of the whole run, and where it is stopped: after one step, after a third of a turn, after more than one turn.
pub const WHOLE: usize = 55;
pub const STOPS: [usize; 3] = [1, 13, 47];

/// `text` with the one occurrence of `from` replaced.
pub fn change(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from}\n{text}");
    text.replace(from, to)
}

/// `pimple`, implicit Euler, laminar.
pub fn text(sector: bool) -> String {
    let (ux, uy) = if sector {
        let e = |s: &str| {
            s.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
                .replace('T', "atan2(y / 1 [m], x / 1 [m])")
        };
        (
            e("0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * cos(T) + 2 * R * (5 - 2 * R^2) * sin(6 * T) * sin(T))"),
            e("0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * sin(T) - 2 * R * (5 - 2 * R^2) * sin(6 * T) * cos(T))"),
        )
    } else {
        ("0.5 [1/s] * x".to_string(), "-0.5 [1/s] * y".to_string())
    };
    CASE.replace("@GEN@", if sector { SECTOR } else { ANNULUS })
        .replace("@UX@", &ux)
        .replace("@UY@", &uy)
}

pub fn piso(t: &str) -> String {
    change(t, "algorithm = \"pimple\"\nn_outer = 2", "algorithm = \"piso\"")
}

pub fn bdf2(t: &str) -> String {
    change(t, "time_scheme = \"euler\"", "time_scheme = \"bdf2\"")
}

/// Lines added to `[mesh.sliding]`.
pub fn sliding(t: &str, more: &str) -> String {
    change(
        t,
        "angular_velocity = 1.0\n",
        &format!("angular_velocity = 1.0\n{more}\n"),
    )
}
