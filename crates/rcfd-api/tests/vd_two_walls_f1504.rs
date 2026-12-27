//! F-1504 with F-1554, ADR 1663 amendment 1: the variable-density solver with two walls that move by laws of their own. Check
//! C4: gas between two ends of a closed box that both go in. Limits as registered in the amendment before any run.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_post::integrals::volume_average;

const GAMMA: f64 = 1.4;
const STEPS: usize = 50;
const END: f64 = 0.05;
/// How far the ends go in, of a box 0.1 m long.
const LEFT: f64 = 0.02;
const RIGHT: f64 = 0.015;
const LENGTH: f64 = 0.1;

fn case_text(mode: &str) -> String {
    let sides = ["ymin", "ymax", "zmin", "zmax"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"symmetry\"\n"))
        .concat();
    format!(
        r#"
[mesh]
generator = "box_3d"
nx = 12
ny = 3
nz = 3
lx = {LENGTH}
ly = 0.03
lz = 0.03
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = {GAMMA}
mode = "{mode}"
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
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = {dt}
end_time = {END}
alpha_u = 0.9
alpha_p = 1.0
momentum_rel_tol = 1e-8
momentum_max_iter = 2000
pressure_rel_tol = 1e-8
pressure_max_iter = 20000
[dynamic_mesh]
enabled = true
deformation = "smoothing"
[dynamic_mesh.wall_motions.left]
patches = ["xmin"]
displacement_expression_x = "{LEFT} [m] * t / {END} [s]"
[dynamic_mesh.wall_motions.right]
patches = ["xmax"]
displacement_expression_x = "-{half} [m] * (1 - cos(3.141592653589793 * t / {END} [s]))"
[reports.mass]
type = "volume_integral"
field = "rho"
"#,
        dt = END / STEPS as f64,
        half = 0.5 * RIGHT,
    )
}

fn report(sim: &Simulation, name: &str) -> f64 {
    let (_, value) = sim.report_values().into_iter().find(|(n, _)| n == name).unwrap();
    value.unwrap().value
}

/// The volume average of the absolute pressure, a field that a report cannot name.
fn pressure(sim: &Simulation) -> f64 {
    volume_average(&sim.geom, &sim.field("p_abs").unwrap())
}

fn squeeze(mode: &str) {
    let mut sim = Simulation::new(&Case::parse_toml(&case_text(mode)).unwrap()).unwrap();
    let (p0, mut mass) = (pressure(&sim), report(&sim, "mass"));
    let (mut law, mut drift, mut place) = (0.0f64, 0.0f64, 0.0f64);
    for n in 1..=STEPS {
        sim.step();
        assert_eq!(sim.failure(), None, "step {n}");
        let t = n as f64 / STEPS as f64;
        let ends = [
            LEFT * t,
            LENGTH - 0.5 * RIGHT * (1.0 - (std::f64::consts::PI * t).cos()),
        ];
        let mesh = &sim.geom.mesh;
        for (name, want) in ["xmin", "xmax"].iter().zip(ends) {
            for f in mesh.patch(name).unwrap().faces() {
                for &q in mesh.face_points(f) {
                    place = place.max((mesh.points()[q][0] - want).abs() / LENGTH);
                }
            }
        }
        let volume = (ends[1] - ends[0]) / LENGTH;
        law = law.max((pressure(&sim) / p0 * volume.powf(GAMMA) - 1.0).abs());
        let m = report(&sim, "mass");
        drift = drift.max((m / mass - 1.0).abs());
        mass = m;
    }
    assert!(sim.is_done());
    println!(
        "C4 {mode}: p V^gamma off by {law:.3e} (limit 2e-2); mass per step {drift:.2e} (limit 1e-12); ends {place:.2e} (limit 1e-9)"
    );
    assert_eq!(sim.monitors.get("worst_cell_ratio").unwrap().y.len(), STEPS);
    assert!(law <= 0.02, "{mode}: {law:e}");
    assert!(drift <= 1e-12, "{mode}: {drift:e}");
    assert!(place <= 1e-9, "{mode}: {place:e}");
}

#[test]
fn c4_two_ends_push_the_gas_together_compressible() {
    squeeze("compressible");
}

#[test]
fn c4_two_ends_push_the_gas_together_low_mach() {
    squeeze("low_mach");
}
