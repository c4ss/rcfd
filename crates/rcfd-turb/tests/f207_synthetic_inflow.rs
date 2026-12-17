//! ADR 1181, F-207 part P1: the synthetic inflow reproduces prescribed Reynolds-stress and spectrum targets in a
//! statistical test (no flow solve). Targets and limits as registered in ADR 1181 D7 to D9; the spectrum target is
//! computed here from the formulas, independently of the module.

use rcfd_turb::synthetic_inflow::{InflowSpec, SyntheticInflow};
use std::f64::consts::PI;

const N: usize = 32; // faces per side of the plane
const H: f64 = 1.0;
const L_T: f64 = 4.0;
const MODES: usize = 128;
const STEPS: usize = 8000;

/// Moser, Kim and Mansour chan180.reystress, line 49 (y+ 30.019), u_tau^2; uw and vw zero by symmetry.
const R_A: [[f64; 3]; 3] = [[4.9093, -0.72308, 0.0], [-0.72308, 0.53880, 0.0], [0.0, 0.0, 1.1719]];
const R_I: [[f64; 3]; 3] = [[2.25, 0.0, 0.0], [0.0, 2.25, 0.0], [0.0, 0.0, 2.25]];

fn faces() -> Vec<[f64; 3]> {
    (0..N * N)
        .map(|p| [0.0, ((p / N) as f64 + 0.5) * H, ((p % N) as f64 + 0.5) * H])
        .collect()
}

fn spec(r: [[f64; 3]; 3], seed: u64) -> InflowSpec {
    InflowSpec {
        reynolds_stress: r,
        length_scale: L_T,
        spacing: H,
        modes: MODES,
        time_scale: 1.0,
        dt: 1.0,
        seed,
    }
}

/// 4 (2 f / M)^(1/2), f = (1 + a^2)/(1 - a^2), a = exp(-dt/T) (ADR 1181 D8).
fn four_sigma() -> f64 {
    let a = (-1.0f64).exp();
    4.0 * (2.0 * (1.0 + a * a) / (1.0 - a * a) / STEPS as f64).sqrt()
}

fn hann(k: usize) -> f64 {
    0.5 - 0.5 * (2.0 * PI * (k as f64 + 0.5) / N as f64).cos()
}

/// Sample stresses over faces and steps, and the mean periodogram of the longitudinal component along z (q = 1..N/2-1).
fn run(r: [[f64; 3]; 3], seed: u64) -> ([[f64; 3]; 3], Vec<f64>) {
    let mut g = SyntheticInflow::new(&faces(), &spec(r, seed)).unwrap();
    let qs = N / 2 - 1;
    let mut tab = vec![(0.0, 0.0); qs * N];
    for q in 0..qs {
        for k in 0..N {
            let ph = 2.0 * PI * (q + 1) as f64 / (N as f64 * H) * (k as f64 + 0.5) * H;
            tab[q * N + k] = (hann(k) * ph.cos(), -hann(k) * ph.sin());
        }
    }
    let (mut s, mut p) = ([[0.0; 3]; 3], vec![0.0; qs]);
    for _ in 0..STEPS {
        let u = g.step();
        for v in u {
            for i in 0..3 {
                for j in 0..3 {
                    s[i][j] += v[i] * v[j];
                }
            }
        }
        for row in 0..N {
            for q in 0..qs {
                let (mut re, mut im) = (0.0, 0.0);
                for k in 0..N {
                    let (c, d) = tab[q * N + k];
                    let w = u[row * N + k][2];
                    re += c * w;
                    im += d * w;
                }
                p[q] += re * re + im * im;
            }
        }
    }
    let ns = (STEPS * N * N) as f64;
    s.iter_mut().flatten().for_each(|x| *x /= ns);
    p.iter_mut().for_each(|x| *x /= (STEPS * N) as f64);
    (s, p)
}

/// Expected periodogram of the prescribed spectrum (ADR 1181 D6, D7), for an isotropic field of variance `var`.
fn expected_spectrum(var: f64) -> Vec<f64> {
    let ke = 1.453 * 9.0 * PI / (55.0 * L_T);
    let (k1, kmax) = (ke / 2.0, PI / H);
    let e = |k: f64| (k / ke).powi(4) / (1.0 + (k / ke).powi(2)).powf(17.0 / 6.0);
    let g = |s: f64| {
        if s < 1e-2 {
            2.0 / 3.0 - s * s / 15.0
        } else {
            2.0 * (s.sin() - s * s.cos()) / (s * s * s)
        }
    };
    let simpson = |f: &dyn Fn(f64) -> f64| {
        let m = 20_000;
        let d = (kmax - k1) / m as f64;
        let mut sum = f(k1) + f(kmax);
        for i in 1..m {
            sum += f(k1 + i as f64 * d) * if i % 2 == 1 { 4.0 } else { 2.0 };
        }
        sum * d / 3.0
    };
    let norm = simpson(&e);
    let rl: Vec<f64> = (0..N)
        .map(|d| 1.5 * var * simpson(&|k| e(k) * g(k * d as f64 * H)) / norm)
        .collect();
    (1..N / 2)
        .map(|q| {
            let kq = 2.0 * PI * q as f64 / (N as f64 * H);
            let mut sum = 0.0;
            for j in 0..N {
                for l in 0..N {
                    let d = j.abs_diff(l);
                    sum += hann(j) * hann(l) * rl[d] * (kq * d as f64 * H).cos();
                }
            }
            sum
        })
        .collect()
}

fn check_stresses(s: &[[f64; 3]; 3], r: &[[f64; 3]; 3], label: &str) {
    let f = four_sigma();
    let mut bad = vec![];
    for i in 0..3 {
        for j in i..3 {
            let lim = f * (r[i][i] * r[j][j]).sqrt();
            let err = (s[i][j] - r[i][j]).abs();
            println!(
                "{label} S{i}{j} = {:.6} target {:.6} |err| {:.6} limit {:.6}",
                s[i][j], r[i][j], err, lim
            );
            if err > lim {
                bad.push((i, j, err, lim));
            }
        }
    }
    assert!(bad.is_empty(), "{label}: stresses outside their limits: {bad:?}");
}

#[test]
fn t1_anisotropic_stresses_match_chan180_row() {
    let (s, _) = run(R_A, 1);
    check_stresses(&s, &R_A, "T1");
}

#[test]
fn t2_isotropic_stresses_match_target() {
    let (s, _) = run(R_I, 1);
    check_stresses(&s, &R_I, "T2");
}

#[test]
fn t3_longitudinal_spectrum_matches_prescribed() {
    let (_, p) = run(R_I, 1);
    let target = expected_spectrum(2.25);
    let lim = four_sigma() + 1e-3;
    let mut bad = vec![];
    for (q, (m, t)) in p.iter().zip(&target).enumerate() {
        let rel = m / t - 1.0;
        println!("T3 q {} P^ {:.6} P {:.6} rel {:+.6} limit {:.6}", q + 1, m, t, rel, lim);
        if rel.abs() > lim {
            bad.push((q + 1, rel));
        }
    }
    assert!(bad.is_empty(), "T3: spectrum outside the limit {lim}: {bad:?}");
}

#[test]
fn n1_without_cholesky_misses_off_diagonal() {
    let mut diag = R_A;
    diag[0][1] = 0.0;
    diag[1][0] = 0.0;
    let (s, _) = run(diag, 1);
    let lim = four_sigma() * (R_A[0][0] * R_A[1][1]).sqrt();
    let err = (s[0][1] - R_A[0][1]).abs();
    println!(
        "N1 S_uv = {:.6} target {:.6} |err| {:.6} must be >= {:.6}",
        s[0][1], R_A[0][1], err, lim
    );
    assert!(err >= lim, "N1: without the Cholesky step uv still met the target");
}

#[test]
fn n2_other_seed_changes_bits_not_statistics() {
    let first = |seed| {
        SyntheticInflow::new(&faces(), &spec(R_A, seed))
            .unwrap()
            .step()
            .to_vec()
    };
    let differ = first(1)
        .iter()
        .flatten()
        .zip(first(2).iter().flatten())
        .any(|(a, b)| a.to_bits() != b.to_bits());
    assert!(differ, "N2: seeds 1 and 2 give the same first step");
    let (s, _) = run(R_A, 2);
    check_stresses(&s, &R_A, "N2");
}

#[test]
fn r1_same_seed_same_bits() {
    let mut a = SyntheticInflow::new(&faces(), &spec(R_A, 1)).unwrap();
    let mut b = SyntheticInflow::new(&faces(), &spec(R_A, 1)).unwrap();
    for _ in 0..50 {
        let (x, y) = (a.step().to_vec(), b.step().to_vec());
        assert!(x
            .iter()
            .flatten()
            .zip(y.iter().flatten())
            .all(|(p, q)| p.to_bits() == q.to_bits()));
    }
}

#[test]
fn r2_rejects_a_tensor_that_is_not_positive_definite() {
    let neg = [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]];
    let corr = [[1.0, 2.0, 0.0], [2.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(SyntheticInflow::new(&faces(), &spec(neg, 1)).is_err());
    assert!(SyntheticInflow::new(&faces(), &spec(corr, 1)).is_err());
}
