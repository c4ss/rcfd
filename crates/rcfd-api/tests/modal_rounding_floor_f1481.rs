//! ADR 1607 (F-1481): a sound beam whose lowest modes end at the rounding floor of the relative residual test. F: three
//! modes at the default settings; K3: the same iteration in twice the digits converges; N: a run that is only stopped too
//! early stays an error; X: a beam beyond the allowance names the setting to change.

use rcfd_api::solid_case::{run, SolidCase, SolidOutcome, SolidSetup};
use rcfd_fem::constraint::{prescribed_equations, reduce};
use rcfd_fem::modal::{frequency, ModalResult};
use rcfd_linalg::eigen::{
    generalized_eigen_dense, lowest_eigenpairs, taking_at_floor, EigenError, Shift, SubspaceOptions,
};
use rcfd_linalg::matrix::CsrMatrix;
use rcfd_linalg::skyline::SkylineLdlt;
use serde_json::Value;

fn setup(length: f64, analysis: &str) -> SolidSetup {
    let text = format!(
        "[mesh]\nelement = \"hex8\"\nlengths = [{length:?}, 0.1, 0.1]\ndivisions = [40, 2, 2]\n\n[materials.steel]\n\
         youngs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n[constraints.root]\nset = \"xmin\"\n\
         components = [\"x\", \"y\", \"z\"]\n\n[analysis]\ntype = \"modal\"\n{analysis}"
    );
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    SolidCase::parse_toml_in(&text, dir).unwrap().build().unwrap()
}

/// The modes and the `warnings` of the report.
fn told(length: f64, analysis: &str) -> Result<(ModalResult, Vec<String>), String> {
    match run(setup(length, analysis)) {
        Ok(r) => match r.outcome {
            SolidOutcome::Modal(m) => {
                let list = r.report["warnings"].as_array().into_iter().flatten();
                Ok((m, list.filter_map(Value::as_str).map(String::from).collect()))
            }
            _ => panic!("a static result"),
        },
        Err(d) => Err(d[0].message.clone()),
    }
}

fn modal(length: f64, analysis: &str) -> Result<ModalResult, String> {
    told(length, analysis).map(|r| r.0)
}

fn largest(v: &[f64]) -> f64 {
    v.iter().fold(0.0, |a, &b| a.max(b))
}

/// The largest relative difference of the first three frequencies.
fn apart(a: &[f64], b: &[f64]) -> f64 {
    largest(&(0..3).map(|i| (a[i] / b[i] - 1.0).abs()).collect::<Vec<_>>())
}

// ---- twice the digits: a value is the sum of two f64 ----

type Dd = (f64, f64);

fn add(a: Dd, b: Dd) -> Dd {
    let s = a.0 + b.0;
    let v = s - a.0;
    let e = (a.0 - (s - v)) + (b.0 - v) + a.1 + b.1;
    let hi = s + e;
    (hi, e - (hi - s))
}

fn mul(a: Dd, b: Dd) -> Dd {
    let p = a.0 * b.0;
    let e = a.0.mul_add(b.0, -p) + a.0 * b.1 + a.1 * b.0;
    let hi = p + e;
    (hi, e - (hi - p))
}

fn product(a: &CsrMatrix, x: &[Dd]) -> Vec<Dd> {
    (0..a.n)
        .map(|r| (a.row_ptr[r]..a.row_ptr[r + 1]).fold((0.0, 0.0), |s, k| add(s, mul((a.val[k], 0.0), x[a.col[k]]))))
        .collect()
}

fn dot(a: &[Dd], b: &[Dd]) -> Dd {
    a.iter().zip(b).fold((0.0, 0.0), |s, (&x, &y)| add(s, mul(x, y)))
}

/// `a x + b y`.
fn combine(a: f64, x: &[Dd], b: Dd, y: &[Dd]) -> Vec<Dd> {
    x.iter()
        .zip(y)
        .map(|(&x, &y)| add(mul((a, 0.0), x), mul(b, y)))
        .collect()
}

/// `A^-1 b`: the factor in f64, three corrections with the residual in twice the digits.
fn solve(a: &CsrMatrix, f: &SkylineLdlt, b: &[Dd]) -> Vec<Dd> {
    let mut x = vec![(0.0, 0.0); a.n];
    for _ in 0..4 {
        let r = combine(1.0, b, (-1.0, 0.0), &product(a, &x));
        let d = f.solve(&r.iter().map(|v| v.0).collect::<Vec<_>>());
        for (x, d) in x.iter_mut().zip(d) {
            *x = add(*x, (d, 0.0));
        }
    }
    x
}

/// The iteration of ADR 0283 (steps 1 to 6 at zero shift) in twice the digits: the eigenvalues, the largest relative
/// residual of the first `wanted` pairs, the iterations.
fn iterate(k: &CsrMatrix, m: &CsrMatrix, start: &[Vec<f64>], wanted: usize) -> (Vec<f64>, f64, usize) {
    let f = SkylineLdlt::factor(k).unwrap();
    let q = start.len();
    let mut x: Vec<Vec<Dd>> = start.iter().map(|c| c.iter().map(|&v| (v, 0.0)).collect()).collect();
    let mut last = (Vec::new(), f64::INFINITY, 0);
    for it in 1..=30 {
        let mut y: Vec<Vec<Dd>> = x.iter().map(|c| product(m, c)).collect();
        let mut xb: Vec<Vec<Dd>> = y.iter().map(|c| solve(k, &f, c)).collect();
        for (x, y) in xb.iter_mut().zip(&mut y) {
            let s = 1.0 / dot(x, &product(m, x)).0.sqrt();
            x.iter_mut().chain(y.iter_mut()).for_each(|v| *v = mul(*v, (s, 0.0)));
        }
        let mb: Vec<Vec<Dd>> = xb.iter().map(|c| product(m, c)).collect();
        // symmetric but for rounding: the mean of the two triangles, as the solver takes it
        let small = |right: &[Vec<Dd>]| -> Vec<f64> {
            let at = |i: usize, j: usize| dot(&xb[i], &right[j]).0;
            (0..q * q)
                .map(|e| 0.5 * (at(e / q, e % q) + at(e % q, e / q)))
                .collect()
        };
        let red = generalized_eigen_dense(&small(&y), &small(&mb), q).unwrap();
        x = red
            .vectors
            .iter()
            .map(|z| {
                let zero = vec![(0.0, 0.0); k.n];
                xb.iter().zip(z).fold(zero, |s, (c, &z)| combine(1.0, &s, (z, 0.0), c))
            })
            .collect();
        let res: Vec<f64> = (0..wanted)
            .map(|j| {
                let ax = product(k, &x[j]);
                let r = combine(1.0, &ax, (-red.values[j], 0.0), &product(m, &x[j]));
                (dot(&r, &r).0 / dot(&ax, &ax).0).sqrt()
            })
            .collect();
        last = (red.values, largest(&res), it);
        if last.1 <= 1e-10 {
            break;
        }
    }
    last
}

/// F and K3.
#[test]
fn f_three_modes_at_the_default_settings() {
    let (got, says) = told(2.0, "modes = 3\n").unwrap_or_else(|e| panic!("F: {e}"));
    let (want, silent) = told(2.0, "modes = 4\nresidual_test = \"backward\"\n").unwrap();
    let d = apart(&got.frequencies, &want.frequencies);
    println!(
        "F: {:?} Hz, {} iterations, residuals {:?}",
        got.frequencies, got.iterations, got.residuals
    );
    println!("F: {:?} Hz with backward; largest difference {d:e}", want.frequencies);
    assert!(d <= 1e-8, "F");
    println!("L: {says:?}; with backward {silent:?}");
    let reached = format!("{:e}", largest(&got.residuals));
    assert!(
        says.len() == 1 && says[0].contains(&reached) && says[0].contains("1e-10"),
        "L"
    );
    assert!(silent.is_empty(), "L: a converged run has a warning");

    // K3: the matrices of the modal analysis, one start for both
    let model = setup(2.0, "modes = 3\n").model;
    let fixed = prescribed_equations(&model, &[]).unwrap();
    let reduced = |a: CsrMatrix| reduce(&a, &vec![0.0; a.n], &fixed).unwrap().matrix;
    let k = reduced(rcfd_fem::assemble::stiffness(&model).unwrap());
    let m = reduced(rcfd_fem::mass::consistent(&model).unwrap());
    let mut s = 1u64;
    let mut random = || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (s >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    };
    let start: Vec<Vec<f64>> = (0..11).map(|_| (0..k.n).map(|_| random()).collect()).collect();
    let opts = SubspaceOptions {
        shift: Shift::Value(0.0),
        start: Some(start.clone()),
        ..SubspaceOptions::default()
    };
    let alone = lowest_eigenpairs(&k, &m, 3, &opts);
    assert!(
        matches!(alone, Err(EigenError::AtRoundingFloor { .. })),
        "L: taken without a caller that tells it"
    );
    let (own, taken) = taking_at_floor(|| lowest_eigenpairs(&k, &m, 3, &opts).unwrap());
    assert_eq!(taken.len(), 1, "L");
    let (values, residual, iterations) = iterate(&k, &m, &start, own.sturm.expected);
    println!(
        "K3: the solver: {} iterations, residuals {:?}",
        own.iterations, own.residuals
    );
    println!(
        "K3: twice the digits: {iterations} iterations, residual {residual:e}, {} pairs",
        own.sturm.expected
    );
    let exact: Vec<f64> = values.iter().map(|&l| frequency(l)).collect();
    let d = apart(&got.frequencies, &exact);
    println!("K3: {:?} Hz; F differs by at most {d:e}", &exact[..4]);
    assert!(residual <= 1e-10 && iterations <= 30, "K3");
    assert!(
        own.iterations == 200 && largest(&own.residuals) > 1e-10,
        "K3: the solver is not at its floor"
    );
    assert!(d <= 1e-8, "F against K3");
}

/// L: a tolerance that the case gives is not loosened without the sentence.
#[test]
fn l_a_given_tolerance_is_named() {
    let (m, says) = told(2.0, "modes = 3\ntolerance = 5e-11\n").unwrap();
    println!("L: tolerance 5e-11: residuals {:?}, {says:?}", m.residuals);
    assert!(says.len() == 1 && says[0].contains("5e-11"), "L");
    let e = modal(2.0, "modes = 3\ntolerance = 1e-12\n").expect_err("L: 1e-12 is more than 100 times finer");
    println!("L: tolerance 1e-12: {e}");
    assert!(e.contains("residual_test = \"backward\""), "L");
}

/// N: a residual under the allowance that more iterations would reduce.
#[test]
fn n_a_run_stopped_too_early_stays_an_error() {
    let n = 200;
    let t = (0..n).flat_map(|i| {
        let next = (i + 1 < n).then_some([(i, i + 1, -1.0), (i + 1, i, -1.0)]);
        std::iter::once((i, i, 2.0)).chain(next.into_iter().flatten())
    });
    let k = CsrMatrix::from_triplets(n, t.collect());
    let m = CsrMatrix::from_triplets(n, (0..n).map(|i| (i, i, 1.0)).collect());
    let opts = |tolerance, max_iterations| SubspaceOptions {
        tolerance,
        max_iterations,
        subspace_size: Some(3),
        ..SubspaceOptions::default()
    };
    let first = lowest_eigenpairs(&k, &m, 2, &opts(1e-8, 200)).unwrap();
    let r = largest(&first.residuals);
    let e = lowest_eigenpairs(&k, &m, 2, &opts(1e-10, first.iterations));
    println!("N: residual {r:e} after {} iterations: {e:?}", first.iterations);
    assert!(r > 1e-10 && r <= 1e-8, "N: the residual {r:e} is not between");
    assert!(matches!(e, Err(EigenError::NotConverged { .. })), "N");
}

/// X: beyond the allowance.
#[test]
fn x_a_very_slender_beam_names_the_setting() {
    let e = modal(100.0, "modes = 3\n").expect_err("X: the default ends without an error");
    println!("X: {e}");
    assert!(e.contains("residual_test = \"backward\""), "X");
    let m = modal(100.0, "modes = 3\nresidual_test = \"backward\"\n").unwrap();
    println!("X: {:?} Hz, {} iterations with backward", m.frequencies, m.iterations);
    assert!(m.frequencies[0] > 0.0, "X");
}
