//! F-1777, ADR 1833, row P5: in a channel that is periodic along the flow nothing changes that way, so `linear_upwind` with the fit
//! over the point neighbours must give the mean speed of `upwind`. The case text is a `format!` template, so `rules_w19c` E2 does not
//! evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

fn mean_speed(scheme: &str) -> f64 {
    let text = format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0\nperiodic_x = true\n\
         [physics]\nnu = 5e-4\nrho = 1.0\nbody_force = [2.0, 0.0, 0.0]\n[initial]\nvelocity = [18.0, 0.0, 0.0]\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n\
         [solver]\nalgorithm = \"simplec\"\n{scheme}\ntolerance_u = 1e-9\ntolerance_p = 1e-9\n\
         [turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 1.0\nomega_initial = 100.0\n\
         periodic_seam = {{ diffusivity = \"pair\" }}\n"
    );
    let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    sim.run(6000);
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    let volumes = sim.geom.mesh.cell_volumes();
    let sum: f64 = sim.velocity().values.iter().zip(volumes).map(|(u, v)| u[0] * v).sum();
    sum / volumes.iter().sum::<f64>()
}

#[test]
fn p5_a_channel_has_the_speed_of_upwind() {
    let upwind = mean_speed("convection = \"upwind\"");
    let points = mean_speed("convection = \"linear_upwind\"\nlinear_upwind_gradient = \"point_neighbours\"");
    println!("P5: {upwind:.6} upwind, {:+.2e} with the points", points / upwind - 1.0);
    assert!((points / upwind - 1.0).abs() <= 1e-6, "{points} against {upwind}");
}
