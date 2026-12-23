//! F-1331 (ADR 1403): a steady flow under a symmetry plane whose pressure residual falls to round-off while the velocity
//! residual stands still. The averaged component diagonal holds it up, by a force on the flow along the plane, and the
//! solution is at fault: the half channel has an exact one.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

/// A channel of 40 x 20 cells, 4 long, whose lower wall rises by `angle` degrees from x = 0.5, under a symmetry plane; at most
/// 600 iterations.
fn channel(diagonal: &str, angle: f64) -> (usize, Simulation) {
    let ly = 3.5 * angle.to_radians().tan() + 1.0;
    let text = format!(
        "[mesh]\ngenerator = \"wedge_2d\"\nnx = 40\nny = 20\nlx = 4.0\nly = {ly:?}\nramp_angle = {angle:?}\nramp_start = 0.5\n\
         [physics]\nnu = 0.1\n[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.ymin]\nvelocity = \"fixed\"\n\
         [boundaries.ymax]\nvelocity = \"symmetry\"\n[solver]\nalgorithm = \"simplec\"\nvelocity_correction = \"face_flux\"\n\
         component_diagonal = \"{diagonal}\"\nconvection = \"upwind\"\nmax_iterations = 600\ntolerance_u = 1e-10\n\
         tolerance_p = 1e-10\n"
    );
    let mut sim = Simulation::new(&Case::parse_toml(&text).expect("parses")).expect("builds");
    let n = sim.run(600);
    (n, sim)
}

/// `averaged` stands still with a settled pressure, `corrected` converges.
fn stands_and_converges(angle: f64) -> [Simulation; 2] {
    let (n, right) = channel("corrected", angle);
    assert!(n < 600 && right.is_converged(), "corrected: {n}");
    let (n, wrong) = channel("averaged", angle);
    let last = wrong.simple_solver().unwrap().history.last().unwrap();
    println!(
        "averaged, {angle} degrees: residuals {:.3e} {:.3e}",
        last.res_u, last.res_p
    );
    assert!(n == 600 && !wrong.is_converged());
    assert!(last.res_u > 1e-3 && last.res_p < 1e-10);
    [right, wrong]
}

#[test]
fn a_ramp_under_a_symmetry_plane_stands_still_with_the_averaged_diagonal() {
    stands_and_converges(60.0);
}

/// Half of a plane channel, developed at x = 3.55: u = 1.5 (1 - (1 - y)^2). Measured: 1.5e-3 and 0.19 (ADR 1403, X).
#[test]
fn the_solution_is_at_fault_and_not_the_residual() {
    let [right, wrong] = stands_and_converges(0.0).map(|sim| {
        let u = &sim.velocity().values;
        let (mut d, mut s) = (0.0, 0.0);
        for j in 0..20 {
            let y = (j as f64 + 0.5) / 20.0;
            let exact = 1.5 * (1.0 - (1.0 - y) * (1.0 - y));
            d += (u[35 + 40 * j][0] - exact).powi(2);
            s += exact * exact;
        }
        (d / s).sqrt()
    });
    println!("error against the exact profile: corrected {right:.3e}, averaged {wrong:.3e}");
    assert!(right < 1e-2 && wrong > 0.1);
}
