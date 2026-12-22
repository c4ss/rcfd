//! The rotating frame of F-1071 (ADR 1259) beside the translations of F-1070 (ADR 1258), which were written on branches of
//! their own: a frame refuses a motion that translates (ADR 1259, addendum 3). The case text is assembled from a template, so
//! `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;

const FRAME: &str = r#"[mesh]
generator = "annulus_3d"
nx = 24
ny = 4
nz = 1
r_in = 1.0
r_out = 2.0
lz = 0.1

[physics]
nu = 1.0

[initial]
velocity_expression_x = "-(-1.3333333333333333 [1/s] + 1.3333333333333333 [m^2/s] / (x^2 + y^2)) * y"
velocity_expression_y = "(-1.3333333333333333 [1/s] + 1.3333333333333333 [m^2/s] / (x^2 + y^2)) * x"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[motions.rotor]
@DOFS@
kind = "solved"
axis = [0.0, 0.0, 1.0]
inertia = 20.0

[motions.rotor.initial]
angular_velocity = 1.0

[solver]
algorithm = "pimple"
n_outer = 2
convection = "central"
component_diagonal = "corrected"
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.005
end_time = 100.0

[sources.frame]
type = "rotating_frame"
motion = "rotor"
laboratory_walls = ["outer"]
"#;

fn text(dofs: &str) -> String {
    FRAME.replace("@DOFS@", dofs)
}

/// The refusals of `text` as (path, message).
fn refusals(text: &str) -> Vec<(String, String)> {
    match Case::parse_toml(text) {
        Ok(_) => Vec::new(),
        Err(d) => d.iter().map(|d| (d.path.clone(), d.message.clone())).collect(),
    }
}

#[test]
fn a_frame_refuses_a_translation() {
    // control: the same case with its rotation loads
    assert_eq!(refusals(&text("")), []);
    assert_eq!(refusals(&text("dofs = [\"rotation\"]")), []);
    let r =
        refusals(&text("dofs = [\"translation\"]").replace("[motions.rotor.initial]\nangular_velocity = 1.0\n", ""));
    println!("{r:?}");
    assert!(r
        .iter()
        .any(|(p, m)| p == "motions.rotor.dofs" && m.contains("translation")));
}
