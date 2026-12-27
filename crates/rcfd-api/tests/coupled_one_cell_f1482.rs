// ADR 1608: the record of this file, the primary ADR of its tests.
//! F-1482 (ADR 1608), W1: a case file with `algorithm = "coupled"` on a closed box one cell deep is told once, at the default linear
//! tolerance, that its mass balance is unsolved and which setting to change; with that setting it converges and is told nothing.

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
fn w1_a_case_file_is_told_once_which_setting_to_change() {
    let ((_, said), (tight, silent)) = (solved(""), solved("pressure_rel_tol = 1e-10\n"));
    assert!(tight.is_converged() && tight.failure().is_none());
    assert_eq!((said.len(), silent.len()), (1, 0));
    assert!(said[0]["iteration"].as_u64().unwrap() > 1);
    assert!(said[0]["message"].as_str().unwrap().contains("solver.pressure_rel_tol"));
}
