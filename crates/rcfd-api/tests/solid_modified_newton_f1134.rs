//! F-1134 (ADR 1100): modified Newton in the nonlinear static driver (`NewtonOptions::modified_newton`), opt-in. On the punch
//! block of ADR 0694 from its case files: V2 (8^3) and the heavy record V1 (16^3, S4 of ADR 0943), the displacements against
//! the default's; R1, the factored iterates against the rule of ADR 1100 D2 replayed here; R2, the default's empty record;
//! RF, the refusals; N1, the negative control of V2's measure. Every limit is the one registered in ADR 1100.

use rcfd_api::solid_case::{run_nonlinear, NonlinearRun, SolidCase, SolidSetup};
use rcfd_fem::nonlinear::{self, LoadStep};
use rcfd_fem::solve::DirectFactor;
use std::path::PathBuf;

/// The rule of ADR 1100 D2, written here from the registration: `m = 6`, `m' = 3`.
const M: usize = 6;
const M_SUB: usize = 3;

fn case_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/solid_cases_si")
        .join(name)
}

fn setup_of(name: &str) -> SolidSetup {
    SolidCase::load(case_path(name))
        .and_then(|c| c.build())
        .unwrap_or_else(|d| panic!("{name}: {d:?}"))
}

fn modified(mut setup: SolidSetup) -> SolidSetup {
    let nl = setup.nonlinear.as_mut().expect("[nonlinear]");
    nl.options = nl.options.clone().modified_newton(true);
    setup
}

fn run(setup: SolidSetup) -> NonlinearRun {
    run_nonlinear(setup).unwrap_or_else(|d| panic!("run: {d:?}"))
}

/// The largest absolute difference of a displacement component over the largest absolute component of `reference`.
fn relative_difference(run: &NonlinearRun, reference: &NonlinearRun) -> f64 {
    let a = run.result.result.displacement_values();
    let b = reference.result.result.displacement_values();
    assert_eq!(a.len(), b.len());
    let diff = a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
    let scale = b.iter().map(|y| y.abs()).fold(0.0, f64::max);
    diff / scale
}

/// The iterates the rule of ADR 1100 D2 factors, given the residuals `r_0, ..., r_K` of an accepted attempt (no correction
/// is made at the last, converged, iterate K).
fn replay(residuals: &[f64]) -> Vec<usize> {
    let mut out = vec![0];
    let mut j0 = 0;
    for k in 1..residuals.len() - 1 {
        let age = k - j0;
        let steady = residuals[k - M_SUB.min(k)..=k].windows(2).all(|w| w[1] < w[0]);
        if age >= M || (age >= M_SUB && !steady) {
            out.push(k);
            j0 = k;
        }
    }
    out
}

/// R1 on the increments of a run with the option: (all equal to the replay, factorisations, corrections).
fn rule_rows(steps: &[LoadStep]) -> (bool, usize, usize) {
    let mut equal = true;
    let (mut factorisations, mut corrections) = (0, 0);
    for (i, s) in steps.iter().enumerate() {
        let expected = replay(&s.residuals);
        if s.factored != expected {
            println!(
                "R1 increment {i}: factored {:?}, the rule gives {expected:?}, residuals {:?}",
                s.factored, s.residuals
            );
            equal = false;
        }
        factorisations += s.factored.len();
        corrections += s.energies.len();
    }
    (equal, factorisations, corrections)
}

#[test]
fn v2_block8_displacements_and_rule() {
    let setup = setup_of("nonlinear_block8.toml");
    let default = run(setup.clone());
    let mn = run(modified(setup));
    let v2 = relative_difference(&mn, &default);
    let (r1_equal, factorisations, corrections) = rule_rows(&mn.result.steps);
    let r2 = default.result.steps.iter().all(|s| s.factored.is_empty());
    let default_corrections: usize = default.result.steps.iter().map(|s| s.energies.len()).sum();
    println!("V2: relative difference {v2:e} (limit 1e-8)");
    println!(
        "R1: replay equal {r1_equal}; factorisations {factorisations} < corrections {corrections}: {} (increments {}, \
         default increments {}, default corrections {default_corrections})",
        factorisations < corrections,
        mn.result.steps.len(),
        default.result.steps.len()
    );
    println!("R2: default records empty: {r2}");
    assert!(v2 <= 1e-8, "V2 missed: {v2:e}");
    assert!(r1_equal, "R1 missed: the factored iterates differ from the rule");
    assert!(factorisations < corrections, "R1 missed: no factor was kept");
    assert!(r2, "R2 missed");
}

#[test]
fn n1_block8_perturbed_punch_differs() {
    let path = case_path("nonlinear_block8.toml");
    let text = std::fs::read_to_string(&path).expect("case file");
    assert_eq!(text.matches("value = -0.1").count(), 1, "the punch value occurs once");
    let perturbed = text.replace("value = -0.1", "value = -0.1000001");
    let build = |t: &str| {
        SolidCase::parse_toml_in(t, path.parent().expect("folder"))
            .and_then(|c| c.build())
            .unwrap_or_else(|d| panic!("{d:?}"))
    };
    let a = run(build(&text));
    let b = run(build(&perturbed));
    let n1 = relative_difference(&b, &a);
    println!("N1: relative difference {n1:e} (must exceed 1e-8)");
    assert!(n1 > 1e-8, "N1 missed: {n1:e}");
}

#[test]
fn rf_refusals() {
    let setup = setup_of("nonlinear_block8.toml");
    let base = setup
        .nonlinear
        .as_ref()
        .expect("[nonlinear]")
        .options
        .clone()
        .modified_newton(true);
    let cases = [
        (
            "unsymmetric",
            base.clone()
                .indefinite_tangent(false)
                .factor(DirectFactor::Envelope)
                .unsymmetric(true),
        ),
        ("line_search", base.clone().line_search(true)),
        ("predictor_damping", base.clone().predictor_damping(true)),
        ("predictor_backtracking", base.clone().predictor_backtracking(true)),
    ];
    let mut refused = 0;
    for (name, options) in cases {
        let r = nonlinear::solve(&setup.model, &[], &[], &options);
        let ok = matches!(
            &r,
            Err(rcfd_fem::FemError::InvalidValue {
                key: "modified_newton",
                ..
            })
        );
        println!(
            "RF {name}: {}",
            if ok {
                "refused at modified_newton".to_string()
            } else {
                format!("{:?}", r.err())
            }
        );
        refused += usize::from(ok);
    }
    println!("RF: {refused} of 4");
    assert_eq!(refused, 4, "RF missed");
}

#[test]
#[ignore = "heavy record (ADR 1100 V1): S4, the 16^3 block, default and modified Newton, minutes"]
fn v1_block16_heavy() {
    let setup = setup_of("nonlinear_block16.toml");
    let t0 = std::time::Instant::now();
    let default = run(setup.clone());
    let t1 = std::time::Instant::now();
    let mn = run(modified(setup));
    let t2 = std::time::Instant::now();
    let v1 = relative_difference(&mn, &default);
    let (r1_equal, factorisations, corrections) = rule_rows(&mn.result.steps);
    let default_corrections: usize = default.result.steps.iter().map(|s| s.energies.len()).sum();
    println!("V1: relative difference {v1:e} (limit 1e-8)");
    println!(
        "V1 record: rule replay equal {r1_equal}; factorisations {factorisations}, corrections {corrections}, increments {}; \
         default corrections {default_corrections}, increments {}; wall (not a measurement) default {:.1} s, modified {:.1} s",
        mn.result.steps.len(),
        default.result.steps.len(),
        (t1 - t0).as_secs_f64(),
        (t2 - t1).as_secs_f64()
    );
    assert!(v1 <= 1e-8, "V1 missed: {v1:e}");
}
