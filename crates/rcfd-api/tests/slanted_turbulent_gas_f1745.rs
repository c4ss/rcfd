//! F-1745 with F-1503 (ADR 1801, amendment "a warm turbulent gas on slanted cells"): rows S8 and S9, limits as registered there.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_mesh::gen::box_2d;
use std::f64::consts::PI;

/// Heat capacity of the gas with R = 1 and gamma = 1.4.
const CP: f64 = 3.5;

fn text(mesh: &str) -> String {
    let wall = "velocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = 3.0\n";
    let mut s = format!(
        "[mesh]\nsource = \"file\"\nfile = {mesh:?}\n\
         [energy]\nenabled = true\nslanted_diffusion = \"always\"\n\
         [fluid]\ndensity = \"ideal_gas\"\nmode = \"low_mach\"\ngas_constant = 1.0\ngamma = 1.4\nviscosity = 6e-5\nreference_pressure = 3.0\n\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\ntemperature = 2.0\n[turbulence]\nmodel = \"k_omega_sst\"\nrelax = 0.6\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\nturbulence_spec = \"intensity_viscosity_ratio\"\n\
         turbulence_intensity = 0.04\nturbulence_viscosity_ratio = 10.0\ntemperature = \"fixed\"\ntemperature_value = 2.0\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n\
         [boundaries.ymin]\n{wall}[boundaries.ymax]\n{wall}\
         [solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nalpha_u = 0.8\nmax_iterations = 3000\ntolerance_u = 1e-14\ntolerance_p = 1e-14\n"
    );
    for side in ["xmin", "xmax", "ymin", "ymax"] {
        s += &format!("[reports.{side}]\ntype = \"heat_flow\"\npatch = \"{side}\"\n");
    }
    s
}

/// Heat of the walls into the gas, and how far the balance is off, over that heat; the inner points lean by `lean`.
fn run(name: &str, lean: f64) -> (f64, f64) {
    let plain = box_2d(60, 40, 20.0, 1.0, false, false).unwrap();
    let shift = |p: &[f64; 3]| [p[0] + lean * p[1] * (1.0 - p[1]) * (PI * p[0] / 20.0).sin(), p[1], p[2]];
    let mesh = plain.with_points(plain.points().iter().map(shift).collect()).unwrap();
    let dir = std::env::temp_dir().join(format!("rcfd_f1745_gas_{name}_{}", std::process::id()));
    rcfd_io::openfoam::write_dir(&mesh, &dir).unwrap();
    let case = Case::parse_toml(&text(&dir.to_string_lossy())).unwrap_or_else(|e| panic!("{e:?}"));
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    while !sim.is_done() {
        sim.step();
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(sim.failure(), None);
    let g = &sim.geom;
    let t = sim.boundary_field("T").unwrap();
    let carried: f64 = (g.n_internal..g.mesh.n_faces())
        .map(|f| CP * sim.flux()[f] * t[f - g.n_internal])
        .sum();
    let out = |side: &str| {
        let (_, v) = sim.report_values().into_iter().find(|(n, _)| n == side).unwrap();
        v.unwrap().value
    };
    let walls = -(out("ymin") + out("ymax"));
    (walls, ((walls - carried - out("xmin") - out("xmax")) / walls).abs())
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two channels, run in release")]
fn s8_s9_the_heat_of_a_warm_turbulent_gas_on_slanted_cells() {
    let (straight, closed) = run("straight", 0.0);
    let (slanted, off) = run("slanted", 0.6);
    let apart = (slanted / straight - 1.0).abs();
    println!("S8 balance off by {off:.2e} (1e-6), on straight cells {closed:.2e}");
    println!(
        "S9 wall heat {slanted:.6e} against {straight:.6e}: {:.2} percent (5)",
        100.0 * apart
    );
    assert!(straight > 0.0 && off <= 1e-6, "S8: {off:e}");
    assert!(apart <= 0.05, "S9: {apart}");
}
