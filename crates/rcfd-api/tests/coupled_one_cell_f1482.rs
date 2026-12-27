// ADR 1608: the record of this file, the primary ADR of its tests.
//! F-1482 (ADR 1608), W1: a case file with `algorithm = "coupled"` on a closed box one cell deep converges at the default linear
//! tolerance, or is told once that its mass balance is unsolved and which setting to change; with that setting it converges.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use serde_json::Value;

/// The run to its end, and its warnings of the kind of this item.
fn solved(more: &str) -> (Simulation, Vec<Value>) {
    let side = |name: &str| {
        format!(
            "[boundaries.{name}]\nvelocity = \"fixed\"\nvelocity_expression_x = \"-1 [1/s] * (y - 0.1 [m])\"\n\
             velocity_expression_y = \"1 [1/s] * x\"\n"
        )
    };
    let text = format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 1\nlx = 1.0\nly = 0.2\n[physics]\nnu = 1000.0\n{}[solver]\n\
         algorithm = \"coupled\"\nconvection = \"central\"\nmax_iterations = 500\n{more}",
        ["xmin", "xmax", "ymin", "ymax"].map(side).concat()
    );
    let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let mut n = 0;
    let mut said = Vec::new();
    while !s.is_done() && s.failure().is_none() && n < 500 {
        s.step();
        said.extend(s.take_runtime_warnings());
        n += 1;
    }
    println!(
        "W1 {more:?}: {n} iterations, converged {}, failure {:?}",
        s.is_converged(),
        s.failure()
    );
    said.retain(|w| w["kind"] == "mass_balance_unsolved");
    println!("W1 {more:?}: {said:?}");
    (s, said)
}

#[test]
fn w1_a_case_file_converges_or_is_told_once_which_setting_to_change() {
    let ((s, said), (tight, silent)) = (solved(""), solved("pressure_rel_tol = 1e-10\n"));
    assert!(tight.is_converged() && tight.failure().is_none() && silent.is_empty());
    if s.is_converged() {
        let speed = |s: &Simulation| ["ux", "uy"].map(|k| s.field(k).unwrap());
        let ([a, b], [c, d]) = (speed(&s), speed(&tight));
        let top = c.iter().zip(&d).map(|(x, y)| x.hypot(*y)).fold(0.0, f64::max);
        let gaps = a.iter().zip(&c).chain(b.iter().zip(&d)).map(|(x, y)| (x - y).abs());
        let far = gaps.fold(0.0, |m: f64, g| if g.is_nan() || g > m { g } else { m }) / top;
        println!("W1: converges, {far:.3e} away (limit 1e-6)");
        assert!(s.failure().is_none() && said.is_empty() && far <= 1e-6, "{far:e} away");
    } else {
        println!("W1: does not converge and is told");
        assert_eq!(said.len(), 1);
        assert!(said[0]["iteration"].as_u64().unwrap() > 1);
        assert!(said[0]["message"].as_str().unwrap().contains("solver.pressure_rel_tol"));
    }
}
