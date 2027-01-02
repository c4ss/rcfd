//! F-1632 (ADR 1713, amendment 3). P4: the time of one supernodal factorisation is near that of the estimate. Alone in its
//! file, so that no other test runs beside it.

use rcfd_api::solid_case::cost::{Cost, Kind, Time};
use rcfd_api::solid_case::SolidCase;
use rcfd_fem::assemble::stiffness;
use rcfd_fem::constraint::{prescribed_equations, reduce};
use rcfd_linalg::sparse_chol::{SupernodalAnalysis, SupernodalLdlt};
use std::path::Path;
use std::time::Instant;

#[test]
fn p_the_factor_takes_about_the_time_of_the_estimate() {
    let text = "[mesh]\nelement = \"tet10\"\nlengths = [10.0, 9.0, 9.0]\ndivisions = [10, 9, 9]\n\n\
        [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n\
        [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
        [loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e5]\n\n\
        [nonlinear]\nsteps = 1\nfactor = \"supernodal\"\n";
    let built = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
    let s = built.unwrap_or_else(|d| panic!("{d:#?}"));
    let k = stiffness(&s.model).unwrap();
    let fixed = prescribed_equations(&s.model, &[]).unwrap();
    let a = reduce(&k, &vec![0.0; k.n], &fixed).unwrap().matrix;
    let c = Cost::of(&s).unwrap();
    let f = &c.factorisations[0];
    assert_eq!((c.factorisations.len(), f.kind, f.unknowns), (1, Kind::Supernodal, a.n));
    let analysis = SupernodalAnalysis::nested_dissection(&a).unwrap();
    // trial and factor by turns: the machine can be busy with other things for a while
    let mut ratios: Vec<f64> = (0..3)
        .map(|_| {
            let Time::Unknown(Some(one), why) = c.time() else {
                panic!("the number of iterations is not known")
            };
            assert!(!why.contains("as a rule"), "{why}");
            let t0 = Instant::now();
            SupernodalLdlt::factor_analysed(&a, &analysis).unwrap();
            t0.elapsed().as_secs_f64() / one
        })
        .collect();
    ratios.sort_by(f64::total_cmp);
    println!(
        "P4: {} equations, {:.3e} multiply-adds, factor over estimate {ratios:?}",
        a.n, f.operations
    );
    assert!((0.25..=4.0).contains(&ratios[1]), "{ratios:?}");
}
