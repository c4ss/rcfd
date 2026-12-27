//! F-1491 (ADR 1620): case files with `solver.coupled_rows = "one_unit"`. The closed boxes of one row of ADR 1615 converge at the
//! default linear tolerance (A1), where 14 of 24 blow up without the key; another algorithm refuses it (E1).

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

/// The box of ADR 1615 (`lid` with `lower` 0, `drag` with 0.5), with further keys of `[solver]`.
fn text(cells: usize, aspect: f64, nu: f64, lower: f64, keys: &str) -> String {
    let side = |(name, x): (&str, f64)| {
        format!("[boundaries.{name}]\nvelocity = \"fixed\"\nvelocity_value = [{x:?}, 0.0, 0.0]\n")
    };
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = {cells}\nny = 1\nlx = 1.0\nly = {:?}\n[physics]\nnu = {nu:?}\n{}[solver]\n\
         algorithm = \"coupled\"\nconvection = \"central\"\nmax_iterations = 400\n{keys}",
        aspect / cells as f64,
        [("xmin", 0.0), ("xmax", 0.0), ("ymin", lower), ("ymax", 1.0)].map(side).concat()
    )
}

/// The steps, whether the run converged, and the velocity.
fn run(text: &str) -> (usize, bool, Vec<f64>) {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let mut steps = 0;
    while !s.is_done() && s.failure().is_none() && steps < 400 {
        s.step();
        steps += 1;
    }
    let velocity = ["ux", "uy"].iter().flat_map(|k| s.field(k).unwrap().to_vec()).collect();
    (steps, s.is_converged(), velocity)
}

const KEYS: &str = "tolerance_u = 1e-10\ntolerance_p = 1e-6\nresidual_norm = \"speed\"\ncoupled_rows = \"one_unit\"\n";

#[test]
fn a1_every_box_converges_at_the_default_linear_tolerance() {
    let (mut wrong, mut n) = (Vec::new(), 0);
    for lower in [0.0, 0.5] {
        for cells in [16, 40] {
            for aspect in [1.5, 3.0] {
                for nu in [1.0, 100.0, 1e4] {
                    let tight = "tolerance_u = 1e-14\ntolerance_p = 1e-14\npressure_rel_tol = 1e-10\n";
                    let (_, _, reference) = run(&text(cells, aspect, nu, lower, tight));
                    let (steps, converged, velocity) = run(&text(cells, aspect, nu, lower, KEYS));
                    let gaps = velocity.iter().zip(&reference).map(|(a, b)| (a - b).abs());
                    // the largest speed is that of the lid, 1 m/s
                    let far = gaps.fold(0.0, |m: f64, g| if g.is_nan() { f64::INFINITY } else { g.max(m) });
                    let line = format!("A {cells} cells, aspect {aspect}, nu {nu}, lower {lower}: converged {converged} at {steps}, {far:.1e} away");
                    println!("{line}");
                    n += 1;
                    if !converged || far > 1e-8 {
                        wrong.push(line);
                    }
                }
            }
        }
    }
    assert!(n == 24 && wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn e1_another_algorithm_refuses_the_key() {
    let coupled = text(16, 1.5, 1.0, 0.0, "coupled_rows = \"one_unit\"\n");
    for other in ["simple", "simplec", "piso", "pimple"] {
        let case = Case::parse_toml(&coupled.replace("\"coupled\"", &format!("\"{other}\""))).unwrap();
        let said = Simulation::new(&case)
            .err()
            .map(|e| format!("{e:?}"))
            .unwrap_or_default();
        assert!(said.contains("solver.coupled_rows"), "{other}: {said}");
    }
}
