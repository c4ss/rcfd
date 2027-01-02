//! F-1688 (ADR 1772, amendment 4), row P6: a case with `solves = "once"` and `method = "inverse_distance"` runs, and its mesh is
//! that of a solve at every step.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};

/// Distance of a point over the largest displacement of a point.
const PLACE: f64 = 1e-9;

/// A box of 10 x 4 cells whose inlet side shifts and turns; `more` ends the smoothing table.
fn text(exponent: f64, more: &str) -> String {
    format!(
        r#"
[mesh]
generator = "box_2d"
nx = 10
ny = 4
lx = 1.0
ly = 0.4
[physics]
nu = 0.01
rho = 1.0
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "zero_gradient"
[boundaries.ymax]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = 0.005
end_time = 0.5
[dynamic_mesh]
enabled = true
deformation = "smoothing"
moving_patches = ["xmin"]
fixed_patches = ["xmax"]
displacement_expression_x = "0.4 [m/s] * t"
rotation_angle_expression = "0.5 [1/s] * t"
rotation_origin = [0.5, 0.1, 0.0]
rotation_axis = [0.0, 0.0, 1.0]
[dynamic_mesh.smoothing]
method = "inverse_distance"
exponent = {exponent:?}
{more}"#
    )
}

/// The points of the mesh at the start and after five steps.
fn moved(text: &str) -> [Vec<Vec3>; 2] {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}"));
    let mut s = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:?}"));
    let first = s.geom.mesh.points().to_vec();
    for _ in 0..5 {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
    [first, s.geom.mesh.points().to_vec()]
}

fn gap(a: &[Vec3], b: &[Vec3]) -> f64 {
    assert_eq!(a.len(), b.len());
    let pairs = a.iter().zip(b);
    pairs.map(|(x, y)| vec3::norm(vec3::sub(*x, *y))).fold(0.0, f64::max)
}

#[test]
fn p6_once_gives_the_mesh_of_a_solve_at_every_step() {
    for exponent in [1.0, 2.0] {
        let [first, each] = moved(&text(exponent, ""));
        let [_, once] = moved(&text(exponent, "solves = \"once\"\n"));
        let (far, way) = (gap(&each, &once), gap(&each, &first));
        println!("P6 exponent {exponent}: {:.2e} of {way:.3e} m", far / way);
        assert!(way > 1e-3, "P6 exponent {exponent}: the mesh hardly moves");
        assert!(far <= PLACE * way, "P6 exponent {exponent}: {far:.3e} m");
        assert!(far > 0.0, "P6 exponent {exponent}: nothing reads the key");
    }
}
