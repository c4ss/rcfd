//! F-653 (ADR 0975): ADR 0580's pair residual checks F3 and F8 with the pair residual measured as the normwise backward
//! error of F-664 (ADR 0587), `||A x - lambda B x|| / ((||A||_F + |lambda| ||B||_F) ||x||)`, as `nearest_pencil_eigenpairs`
//! reports it in `PencilEigen::backward_errors` and the follower functions carry it in `ComplexModes::backward_errors` and
//! `ComplexBuckling::backward_errors`; ADR 0580's limit `1e-8`. F3n: the bisection of ADR 0580 D5 gives its 32 evaluations.
//! F3: every pair of every evaluation. F8: the pairs of ADR 0580 F6 (dead load, 2 factors) and F7 (follower, 4 factors). The
//! registered run is made once; a miss is recorded with its number, not re-run.

mod f664_beck;

use f664_beck::{bisection, is_flutter, p_ref, setup};
use rcfd_fem::buckling::BucklingOptions;
use rcfd_fem::follower::{buckling_factors_full, FollowerPressure};

const LIMIT: f64 = 1e-8;

struct Checks {
    failed: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { failed: Vec::new() }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.6e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.failed.push(format!("{name}: {value:e} > {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.failed.push(format!("{name}: {detail}"));
        }
    }
    fn record(&mut self, name: &str, value: f64) {
        println!("{name}: {value:.9e} (recorded)");
    }
    fn finish(self) {
        assert!(self.failed.is_empty(), "missed: {:?}", self.failed);
    }
}

fn max_of(v: &[f64]) -> f64 {
    v.iter().fold(0.0f64, |m, &x| if x.is_nan() || x > m { x } else { m })
}

#[test]
fn f3_f8_pair_backward_error() {
    let mut ck = Checks::new();
    let b = setup();

    // F3n and F3: every evaluation of the bisection of ADR 0580 D5.
    let fp = FollowerPressure::new(&b.model, "xmax", p_ref()).unwrap();
    let runs = bisection(&b, &fp);
    let mut lens = true;
    let mut eta: f64 = 0.0;
    let mut res: f64 = 0.0;
    let (mut lo, mut hi) = (16.0f64, 24.0f64);
    for (i, (p, r)) in runs.iter().enumerate() {
        lens &= r.backward_errors.len() == r.eigenvalues.len();
        let e = max_of(&r.backward_errors);
        let q = max_of(&r.residuals);
        println!(
            "p = {p:.9}: flutter {}, {} pairs, steps {}, max eta {e:.3e}, max residual {q:.3e}",
            is_flutter(r),
            r.eigenvalues.len(),
            r.steps
        );
        eta = max_of(&[eta, e]);
        res = max_of(&[res, q]);
        if i >= 2 {
            if is_flutter(r) {
                hi = *p;
            } else {
                lo = *p;
            }
        }
    }
    ck.holds(
        "F3n 32 evaluations, one backward error per eigenvalue",
        runs.len() == 32 && lens,
        &format!("{} evaluations, lengths equal {lens}", runs.len()),
    );
    ck.at_most("F3 max backward error over every pair of every evaluation", eta, LIMIT);
    ck.record("F3 max relative residual of the same pairs (not judged)", res);
    ck.record("F3 the final bracket's midpoint p_meas", 0.5 * (lo + hi));

    // F8: the pairs of ADR 0580 F6 and F7.
    let fpd = FollowerPressure::new(&b.dead, "xmax", p_ref()).unwrap();
    let dead = buckling_factors_full(&b.dead, &b.pre, &[], &BucklingOptions::new(2)).unwrap();
    let foll = buckling_factors_full(&b.dead, &b.pre, &[&fpd], &BucklingOptions::new(4)).unwrap();
    for (name, r) in [("F6 dead", &dead), ("F7 follower", &foll)] {
        println!(
            "{name}: factors {:?}, backward errors {:?}, residuals {:?}",
            r.factors, r.backward_errors, r.residuals
        );
    }
    ck.holds(
        "F8 one backward error per factor",
        dead.backward_errors.len() == dead.factors.len() && foll.backward_errors.len() == foll.factors.len(),
        &format!("{} and {} factors", dead.factors.len(), foll.factors.len()),
    );
    let eta8 = max_of(&[max_of(&dead.backward_errors), max_of(&foll.backward_errors)]);
    let res8 = max_of(&[max_of(&dead.residuals), max_of(&foll.residuals)]);
    ck.at_most("F8 max backward error of the F6 and F7 pairs", eta8, LIMIT);
    ck.record("F8 max relative residual of the same pairs (not judged)", res8);
    ck.finish();
}
