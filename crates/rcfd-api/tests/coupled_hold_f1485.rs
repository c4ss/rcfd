// ADR 1613: the record of this file, the primary ADR of its tests.
//! F-1485 (ADR 1613): S3 of ADR 1608, a case file with `algorithm = "coupled"` on a closed box one cell deep converges at the default
//! linear tolerance to the flow of a tight one. T: a turbulence model with `coupled` is refused by name.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

fn text(more: &str) -> String {
    let side = |name: &str| {
        format!(
            "[boundaries.{name}]\nvelocity = \"fixed\"\nvelocity_expression_x = \"-1 [1/s] * (y - 0.1 [m])\"\n\
             velocity_expression_y = \"1 [1/s] * x\"\n"
        )
    };
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 1\nlx = 1.0\nly = 0.2\n[physics]\nnu = 1000.0\n{}[solver]\n\
         algorithm = \"coupled\"\nconvection = \"central\"\nmax_iterations = 500\n{more}",
        ["xmin", "xmax", "ymin", "ymax"].map(side).concat()
    )
}

/// The converged velocity.
fn solved(more: &str) -> [Vec<f64>; 2] {
    let case = Case::parse_toml(&text(more)).unwrap_or_else(|e| panic!("{e:?}"));
    let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    let (mut n, mut said) = (0, Vec::new());
    while !s.is_done() && s.failure().is_none() && n < 500 {
        s.step();
        said.extend(s.take_runtime_warnings());
        n += 1;
    }
    println!("S3 {more:?}: {n} iterations, converged {}, {said:?}", s.is_converged());
    assert!(s.is_converged() && s.failure().is_none(), "{more:?}");
    assert!(said.iter().all(|w| w["kind"] != "mass_balance_unsolved"), "{said:?}");
    ["ux", "uy"].map(|k| s.field(k).unwrap().to_vec())
}

#[test]
fn s3_a_case_file_converges_at_the_default_tolerance() {
    let ([a, b], [c, d]) = (solved(""), solved("pressure_rel_tol = 1e-10\n"));
    let top = c.iter().zip(&d).map(|(x, y)| x.hypot(*y)).fold(0.0, f64::max);
    let gaps = a.iter().zip(&c).chain(b.iter().zip(&d)).map(|(x, y)| (x - y).abs());
    let far = gaps.fold(0.0, |m: f64, g| if g.is_nan() || g > m { g } else { m }) / top;
    println!("S3: {far:.3e} (limit 1e-6)");
    assert!(far <= 1e-6, "{far:e}");
}

#[test]
fn t_a_turbulence_model_is_refused() {
    let with_model = format!("{}[turbulence]\nmodel = \"k_omega_sst\"\n", text(""));
    let said = match Case::parse_toml(&with_model) {
        Ok(case) => Simulation::new(&case).err().map(|e| format!("{e:?}")),
        Err(e) => Some(format!("{e:?}")),
    }
    .expect("a turbulence model with the coupled solver has to be refused");
    println!("T: {said}");
    assert!(said.contains("coupled") && said.contains("turbulence"), "{said}");
}
