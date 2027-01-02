//! F-1822 (ADR 1878): the hint SV336. A7: it speaks for first centres of `k_omega_sst` between y+ 0.5 and 5 and not beside, names the
//! walls, and is silent for another model.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

/// A periodic channel of height 2 with even cells, driven by a body force that gives the friction velocity 1.
fn channel(nu: f64) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 40\nlx = 1.0\nly = 2.0\nperiodic_x = true\n[physics]\nnu = {nu}\n\
         body_force = [1.0, 0.0, 0.0]\n[initial]\nvelocity = [10.0, 0.0, 0.0]\n[boundaries.ymin]\nvelocity = \"fixed\"\n\
         turbulence = \"wall\"\n[boundaries.ymax]\nvelocity = \"fixed\"\nturbulence = \"wall\"\n[solver]\nconvection = \"upwind\"\n\
         algorithm = \"simplec\"\nmax_iterations = 1000\n\
         [turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 1.0\nomega_initial = 100.0\n"
    )
}

/// The hint after 200 iterations.
fn hint(text: &str) -> Option<rcfd_api::rules::RuleDiagnostic> {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    for _ in 0..200 {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
    s.first_cells()
}

#[test]
fn a7_the_hint_speaks_between_half_and_five() {
    // (viscosity, whether it speaks); y+ of the first centre is about 0.025 / viscosity
    for (nu, speaks) in [(0.1, false), (0.04, true), (0.01, true), (1e-3, false)] {
        let found = hint(&channel(nu));
        println!("A7 nu {nu}: {:?}", found.as_ref().map(|d| &d.message));
        assert_eq!(found.is_some(), speaks, "A7 nu {nu}");
        if let Some(d) = found {
            assert_eq!(d.id, "SV336");
            assert!(
                d.message.contains("ymin") && d.message.contains("ymax"),
                "{}",
                d.message
            );
        }
    }
}

#[test]
fn a7_another_model_gives_no_hint() {
    let ke = channel(0.04)
        .replace("k_omega_sst", "k_epsilon")
        .replace("omega_initial", "epsilon_initial");
    assert!(hint(&ke).is_none());
}
