//! F-1509, ADR 1673 amendment 7: boundary values over time (F-1588, ADR 1671) in a run that changes its mesh. Check U1: the
//! mass that enters in every step, also in the last one before the change and in the first one on the new mesh. The
//! negative control N11 is the mutation patch beside this file.

use rcfd_api::case::Case;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_mesh::gen::warp;

const LENGTH: f64 = 0.1;
const SIDE: f64 = 0.03;
const END: f64 = 6e-3;
const CHANGE: f64 = 2.5e-3;
const P0: f64 = 1e5;
const T0: f64 = 300.0;
const R: f64 = 287.0;

/// Mass flow at the end of the run [kg/s]: a tenth of the first mass enters in all.
fn largest() -> f64 {
    0.2 * P0 / (R * T0) * LENGTH * SIDE * SIDE / END
}

fn case(nx: usize, more: &str) -> String {
    let sides = ["ymin", "ymax", "zmin", "zmax"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"symmetry\"\n"))
        .concat();
    format!(
        r#"
[mesh]
generator = "box_3d"
nx = {nx}
ny = 3
nz = 3
lx = {LENGTH}
ly = {SIDE}
lz = {SIDE}
[fluid]
density = "ideal_gas"
gas_constant = {R}
gamma = 1.4
mode = "compressible"
reference_pressure = {P0}
inner_iterations = 100
inner_tolerance = 1e-9
[energy]
enabled = true
relax = 1.0
[initial]
temperature = {T0}
pressure = {P0}
{sides}[boundaries.xmin]
inlet = "mass_flow"
temperature = "fixed"
temperature_value = {T0}
mass_flow_expression = "{m:?} [kg/s] * t / ({END:?} [s])"
[boundaries.xmax]
velocity = "fixed"
[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = 1e-3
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
moving_patches = ["xmax"]
displacement_expression_x = "-1 [m/s] * t"
{more}[reports.mass]
type = "volume_integral"
field = "rho"
"#,
        m = largest()
    )
}

fn mass(sim: &Simulation) -> f64 {
    let (_, value) = sim.report_values().into_iter().find(|(n, _)| n == "mass").unwrap();
    value.unwrap().value
}

#[test]
fn u1_the_mass_that_enters_follows_time_through_a_change_of_mesh() {
    let dir = std::env::temp_dir().join(format!("rcfd_f1509_inflow_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // the second mesh as it is at its time
    let first = build_mesh(&Case::parse_toml(&case(9, "")).unwrap()).unwrap();
    let second = warp(&first, |p| [p[0] * (1.0 - CHANGE / LENGTH), p[1], p[2]]).unwrap();
    let native = rcfd_io::native_mesh::NativeMesh {
        mesh: Some(second),
        ..Default::default()
    };
    rcfd_io::native_mesh::write_file(dir.join("second.rcfdmesh"), &native).unwrap();
    let list = format!("[dynamic_mesh.meshes.second]\nfile = \"second.rcfdmesh\"\ntime = {CHANGE}\n");
    let mut sim =
        Simulation::new(&Case::parse_toml_in(&case(12, &list), &dir).unwrap()).unwrap_or_else(|e| panic!("{e:?}"));
    let (mut time, mut before, mut worst) = (0.0, mass(&sim), 0.0f64);
    let (mut ends, mut cells) = (Vec::new(), Vec::new());
    while !sim.is_done() {
        sim.step();
        assert_eq!(sim.failure(), None);
        let (now, m) = (sim.time(), mass(&sim));
        let want = largest() * now / END * (now - time);
        let e = ((m - before) / want - 1.0).abs();
        println!(
            "U1 step to {now:.4e} s, {} cells: {e:.2e} (limit 1e-5)",
            sim.geom.n_cells()
        );
        worst = worst.max(e);
        ends.push((now * 1e6).round() as i64);
        cells.push(sim.geom.n_cells());
        (time, before) = (now, m);
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(ends, [833, 1667, 2500, 3375, 4250, 5125, 6000]);
    assert_eq!(cells, [108, 108, 108, 81, 81, 81, 81]);
    assert!(worst <= 1e-5, "{worst:e}");
}
