//! F-1607 (ADR 1692): the case key `solver.coupled_schur`. A box that blows up without it settles with it (the key reaches the solver),
//! and R6: another algorithm and `alpha_u = 1` refuse it by name.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

/// One row of 18 cells, 2.3 times as high as long, the upper side at 1 m/s.
fn text(algorithm: &str, keys: &str) -> String {
    let side = |(name, x): (&str, f64)| {
        format!("[boundaries.{name}]\nvelocity = \"fixed\"\nvelocity_value = [{x:?}, 0.0, 0.0]\n")
    };
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 18\nny = 1\nlx = 1.0\nly = {:?}\n[physics]\nnu = 1000.0\n{}[solver]\n\
         algorithm = \"{algorithm}\"\nconvection = \"central\"\nmax_iterations = 200\nsteady_divergence_guard = \"off\"\n{keys}",
        2.3 / 18.0,
        [("xmin", 0.0), ("xmax", 0.0), ("ymin", 0.0), ("ymax", 1.0)].map(side).concat()
    )
}

fn start(text: &str) -> Result<Simulation, String> {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).map_err(|e| format!("{e:?}"))
}

/// The largest speed after 200 iterations; infinite if it is no number.
fn speed(keys: &str) -> f64 {
    let mut s = start(&text("coupled", keys)).unwrap();
    for _ in 0..200 {
        if s.is_done() || s.failure().is_some() {
            break;
        }
        s.step();
    }
    let ux = s.field("ux").unwrap();
    ux.iter()
        .fold(0.0, |m: f64, v| if v.is_nan() { f64::INFINITY } else { m.max(v.abs()) })
}

#[test]
fn the_key_reaches_the_solver() {
    let (today, key) = (speed(""), speed("coupled_schur = \"row_sum\"\n"));
    println!("largest speed {today:.3e} without the key, {key:.3e} with it");
    assert!(today > 1.0 && key < 1.0, "{today:e} {key:e}");
}

#[test]
fn r6_where_it_does_not_act_the_key_is_refused_by_name() {
    let key = "coupled_schur = \"row_sum\"\n";
    let refused = |algorithm: &str, keys: &str| {
        let said = start(&text(algorithm, keys)).err().unwrap_or_default();
        assert!(said.contains("solver.coupled_schur"), "{algorithm}, {keys}: {said}");
    };
    for other in ["simple", "simplec", "piso", "pimple"] {
        refused(other, key);
    }
    refused("coupled", &format!("{key}alpha_u = 1.0\n"));
}
