//! F-1489 (ADR 1618), L1 to L4: a linear solve whose residual is infinite or not a number is not converged, and the Krylov solvers
//! do not hand back the old state as a finite one. A large finite system still converges.

use rcfd_linalg::{bicgstab, cg, gmres, Amg, AmgSettings, CsrMatrix, Jacobi, SolveControl, SolveStats};

/// The five-point Laplacian of `n` by `n` cells with fixed values around.
fn poisson(n: usize) -> CsrMatrix {
    let mut t = Vec::new();
    for i in 0..n * n {
        t.push((i, i, 4.0));
        for (there, j) in [
            (i % n > 0, i.wrapping_sub(1)),
            (i % n + 1 < n, i + 1),
            (i >= n, i.wrapping_sub(n)),
            (i + n < n * n, i + n),
        ] {
            if there {
                t.push((i, j, -1.0));
            }
        }
    }
    CsrMatrix::from_triplets(n * n, t)
}

/// The state from zero and the outcome of each solver, for the right side `b` in every row.
fn solves(b: f64) -> [(&'static str, Vec<f64>, SolveStats); 4] {
    let a = poisson(8);
    let (b, m) = (vec![b; a.n], Jacobi::new(&a.diag()));
    let c = SolveControl {
        tol_abs: 1e-14,
        tol_rel: 1e-8,
        max_iter: 200,
    };
    let solve = |name, run: &dyn Fn(&mut [f64]) -> SolveStats| {
        let mut x = vec![0.0; a.n];
        let stats = run(&mut x);
        println!("{name}, {:e}: {stats:?}, x[0] = {:e}", b[0], x[0]);
        (name, x, stats)
    };
    [
        solve("cg", &|x| cg(&a, &b, x, &m, &c)),
        solve("bicgstab", &|x| bicgstab(&a, &b, x, &m, &c)),
        solve("gmres", &|x| gmres(&a, &b, x, &m, 30, &c)),
        solve("amg", &|x| Amg::new(&a, AmgSettings::default()).solve(&b, x, &c)),
    ]
}

#[test]
fn l1_l2_an_infinite_residual_is_not_converged() {
    for (name, x, stats) in solves(1e200) {
        assert!(
            stats.initial_residual.is_infinite(),
            "{name}: the case is not what it should be"
        );
        assert!(!stats.converged, "{name}: {stats:?}");
        // the cycles of `Amg::solve` use no norm and may well keep a finite state
        assert!(
            name == "amg" || x.iter().any(|v| !v.is_finite()),
            "{name}: the old state"
        );
    }
}

#[test]
fn l3_a_residual_that_is_not_a_number_is_not_converged() {
    for (name, _, stats) in solves(f64::NAN) {
        assert!(!stats.converged, "{name}: {stats:?}");
    }
}

#[test]
fn l4_a_large_finite_system_converges() {
    for (name, _, stats) in solves(1e100) {
        assert!(stats.converged && stats.iterations > 0, "{name}: {stats:?}");
    }
}
