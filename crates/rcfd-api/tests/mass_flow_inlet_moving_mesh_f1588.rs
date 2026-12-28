//! F-1588, ADR 1671 amendment 1: a mass flow inlet of the variable-density solver on a moving mesh lets the given mass in
//! through every face, from the first step on. Checks F12 (each face) and F12m (the gas in the box). The negative control M4
//! is the mutation patch beside this file.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3;

const LENGTH: f64 = 0.1;
const SIDE: f64 = 0.03;
const DT: f64 = 1e-3;
const LIMIT: f64 = 1e-9;
/// Mass flow [kg/s] that brings in 1 percent of the first gas in a step.
const FLOW: f64 = 0.01 * 1e5 / (287.0 * 300.0) * LENGTH * SIDE * SIDE / DT;

/// Gas at rest in a box; `flow` gives the mass flow of `xmin`, and `xmax` moves in at 1 m/s.
fn start(flow: &str) -> Simulation {
    let sides = ["ymin", "ymax", "zmin", "zmax"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"symmetry\"\n"))
        .concat();
    let text = format!(
        r#"
[mesh]
generator = "box_3d"
nx = 12
ny = 3
nz = 3
lx = {LENGTH}
ly = {SIDE}
lz = {SIDE}
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = 1.4
mode = "compressible"
reference_pressure = 1e5
inner_iterations = 100
inner_tolerance = 1e-9
[energy]
enabled = true
relax = 1.0
[initial]
temperature = 300.0
pressure = 1e5
{sides}[boundaries.xmin]
inlet = "mass_flow"
temperature = "fixed"
temperature_value = 300.0
{flow}
[boundaries.xmax]
velocity = "fixed"
[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = {DT}
end_time = 0.002
alpha_u = 0.9
alpha_p = 1.0
momentum_rel_tol = 1e-8
momentum_max_iter = 2000
pressure_rel_tol = 1e-8
pressure_max_iter = 20000
[dynamic_mesh]
enabled = true
deformation = "smoothing"
moving_patches = ["xmax"]
displacement_expression_x = "-1 [m/s] * t"
"#
    );
    Simulation::new(&Case::parse_toml(&text).unwrap()).unwrap_or_else(|e| panic!("{e:?}"))
}

fn mass(sim: &Simulation) -> f64 {
    let rho = sim.field("rho").unwrap();
    rho.iter().zip(sim.geom.mesh.cell_volumes()).map(|(r, v)| r * v).sum()
}

/// Two steps with the mass flow `given(t)`: each face and the gas.
fn check(flow: &str, given: impl Fn(f64) -> f64) {
    let mut sim = start(flow);
    let mut worst = [0.0f64; 2];
    for step in 1..=2 {
        let before = mass(&sim);
        sim.step();
        assert_eq!(sim.failure(), None);
        let flow = given(sim.time());
        let mesh = &sim.geom.mesh;
        let faces = mesh.patch("xmin").unwrap().faces();
        assert_eq!(faces.len(), 9);
        let mut shut = 0;
        for f in faces {
            let want = -flow * vec3::norm(mesh.face_area_vectors()[f]) / (SIDE * SIDE);
            let e = (sim.flux()[f] / want - 1.0).abs();
            shut += usize::from(e > 0.5);
            worst[0] = if e.is_nan() { e } else { worst[0].max(e) };
        }
        let e = ((mass(&sim) - before) / (flow * DT) - 1.0).abs();
        worst[1] = if e.is_nan() { e } else { worst[1].max(e) };
        println!(
            "F12 step {step}: {shut} of 9 faces shut, worst face {:.2e}; F12m {e:.2e} (limit {LIMIT:e})",
            worst[0]
        );
        assert!(
            worst.iter().all(|e| *e <= LIMIT),
            "step {step}: {worst:?}, {shut} faces shut"
        );
    }
}

#[test]
fn f12_every_inlet_face_lets_the_given_mass_in_from_the_first_step() {
    check(&format!("mass_flow_value = {FLOW:?}"), |_| FLOW);
}

#[test]
fn f12_a_flow_that_rises_from_zero_enters_through_every_face() {
    let expression = format!("mass_flow_expression = \"{FLOW:?} [kg/s] * t / ({DT:?} [s])\"");
    check(&expression, |t| FLOW * t / DT);
}
