//! F-1489 (ADR 1618), L1 to L4 for the distributed solvers: an infinite residual is not converged and leaves the state untouched.

mod common;

use common::*;
use rcfd_dist::{solve_distributed, Method, Precond};
use rcfd_linalg::SolveControl;

#[test]
fn l1_an_infinite_residual_is_not_converged() {
    let mesh = cavity(8);
    let a = poisson(&mesh);
    let c = SolveControl {
        tol_abs: 1e-14,
        tol_rel: 1e-8,
        max_iter: 200,
    };
    for ranks in [1, 2] {
        let dec = decompose(&mesh, ranks);
        for method in [Method::Cg, Method::BiCgStab] {
            for (value, converges) in [(1e200, false), (f64::NAN, false), (1e100, true)] {
                let (b, x0) = (vec![value; a.n], vec![0.0; a.n]);
                let out = solve_distributed(&a, &b, &x0, &dec, method, Precond::Jacobi, &c, false).unwrap();
                println!("{method:?}, {ranks} ranks, {value:e}: {:?}", out.stats);
                assert!(
                    out.stats.iter().all(|s| s.converged == converges),
                    "{method:?}, {ranks} ranks, {value:e}"
                );
                if value == 1e200 {
                    assert!(
                        out.stats.iter().all(|s| s.iterations == 0) && out.x == x0,
                        "{method:?}, {ranks} ranks"
                    );
                }
            }
        }
    }
}
