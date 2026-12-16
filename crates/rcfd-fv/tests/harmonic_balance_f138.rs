//! ADR 1112, F-138: the harmonic balance operators, the phase shift between passages and the Fourier phase-lag store of
//! `rcfd_fv::harmonic_balance`, on closed forms and on the model problem of ADR 1112 D7 (a scalar advected through an
//! annulus of four passages by a travelling disturbance). Limits and parameters are those registered in ADR 1112 before
//! any code; each test prints its numbers and `met` or `MISSED` before one assertion.

use rcfd_fv::harmonic_balance::{FourierPhaseLag, HarmonicBalance};
use std::f64::consts::PI;

/// Largest absolute difference divided by the largest absolute reference value.
fn relative(got: &[f64], reference: &[f64]) -> f64 {
    assert_eq!(got.len(), reference.len());
    let diff = got
        .iter()
        .zip(reference)
        .fold(0.0_f64, |m, (a, b)| m.max((a - b).abs()));
    diff / reference.iter().fold(0.0_f64, |m, b| m.max(b.abs()))
}

fn report(id: &str, what: &str, measured: f64, limit: f64, met: bool) {
    println!(
        "ADR 1112 {id}: {what} {measured:.3e}, limit {limit:e}: {}",
        if met { "met" } else { "MISSED" }
    );
}

fn apply(m: &[Vec<f64>], w: &[f64]) -> Vec<f64> {
    m.iter()
        .map(|row| row.iter().zip(w).map(|(a, b)| a * b).sum())
        .collect()
}

// the signal of H1 and P1
const A0: f64 = 0.7;
const A: [f64; 3] = [1.0, -0.5, 0.25];
const B: [f64; 3] = [0.3, 0.8, -0.6];

fn signal(omega: f64, t: f64) -> f64 {
    (0..3).fold(A0, |v, k| {
        let p = (k + 1) as f64 * omega * t;
        v + A[k] * p.cos() + B[k] * p.sin()
    })
}

fn signal_rate(omega: f64, t: f64) -> f64 {
    (0..3).fold(0.0, |v, k| {
        let kw = (k + 1) as f64 * omega;
        v + kw * (-A[k] * (kw * t).sin() + B[k] * (kw * t).cos())
    })
}

#[test]
fn h1_derivative_is_exact_for_resolved_harmonics() {
    let omega = 2.5;
    let hb = HarmonicBalance::new(3, omega).unwrap();
    let w: Vec<f64> = hb.times().iter().map(|&t| signal(omega, t)).collect();
    let exact: Vec<f64> = hb.times().iter().map(|&t| signal_rate(omega, t)).collect();
    let r = relative(&apply(&hb.derivative_matrix(), &w), &exact);
    report("H1", "relative", r, 1e-9, r <= 1e-9);
    assert!(r <= 1e-9);
}

#[test]
fn h1n_unresolved_harmonic_is_not_differentiated() {
    let omega = 2.5;
    let hb = HarmonicBalance::new(3, omega).unwrap();
    let w: Vec<f64> = hb.times().iter().map(|&t| (4.0 * omega * t).cos()).collect();
    let exact: Vec<f64> = hb
        .times()
        .iter()
        .map(|&t| -4.0 * omega * (4.0 * omega * t).sin())
        .collect();
    let r = relative(&apply(&hb.derivative_matrix(), &w), &exact);
    report("H1n", "relative (negative control, at least)", r, 1.0, r >= 1.0);
    assert!(r >= 1.0);
}

#[test]
fn h2_linear_ode_closed_form() {
    let (a, omega) = (3.0, 2.0);
    let hb = HarmonicBalance::new(1, omega).unwrap();
    let times = hb.times();
    let residual = |u: &[Vec<f64>]| -> Vec<Vec<f64>> {
        u.iter()
            .zip(&times)
            .map(|(l, &t)| vec![a * l[0] - (omega * t).cos()])
            .collect()
    };
    let s = hb
        .solve_pseudo_time(residual, vec![vec![0.0]; 3], 0.1, 1e-12, 20000)
        .unwrap();
    let got: Vec<f64> = s.levels.iter().map(|l| l[0]).collect();
    let exact: Vec<f64> = times
        .iter()
        .map(|&t| (a * (omega * t).cos() + omega * (omega * t).sin()) / (a * a + omega * omega))
        .collect();
    let r = relative(&got, &exact);
    println!(
        "ADR 1112 H2: {} pseudo-time steps, residual {:.3e}",
        s.iterations, s.residual
    );
    report("H2", "relative", r, 1e-9, r <= 1e-9);
    assert!(r <= 1e-9);
}

#[test]
fn h3_nonlinear_manufactured_solution() {
    let omega = 1.5;
    let hb = HarmonicBalance::new(2, omega).unwrap();
    let times = hb.times();
    let u = |t: f64| 0.8 * (omega * t).sin() + 0.3 * (2.0 * omega * t).cos();
    let rate = |t: f64| 0.8 * omega * (omega * t).cos() - 0.6 * omega * (2.0 * omega * t).sin();
    let f = |t: f64| rate(t) + u(t) + u(t).powi(3);
    let residual = |v: &[Vec<f64>]| -> Vec<Vec<f64>> {
        v.iter()
            .zip(&times)
            .map(|(l, &t)| vec![l[0] + l[0].powi(3) - f(t)])
            .collect()
    };
    let s = hb
        .solve_pseudo_time(residual, vec![vec![0.0]; 5], 0.1, 1e-12, 20000)
        .unwrap();
    let got: Vec<f64> = s.levels.iter().map(|l| l[0]).collect();
    let exact: Vec<f64> = times.iter().map(|&t| u(t)).collect();
    let r = relative(&got, &exact);
    println!(
        "ADR 1112 H3: {} pseudo-time steps, residual {:.3e}",
        s.iterations, s.residual
    );
    report("H3", "relative", r, 1e-9, r <= 1e-9);
    assert!(r <= 1e-9);
}

#[test]
fn h4_upwind_advection_closed_form() {
    let (cells, c, h, omega) = (20usize, 1.0, 0.05, 2.0 * PI);
    let hb = HarmonicBalance::new(1, omega).unwrap();
    let times = hb.times();
    let residual = |u: &[Vec<f64>]| -> Vec<Vec<f64>> {
        u.iter()
            .zip(&times)
            .map(|(l, &t)| {
                (0..cells)
                    .map(|i| c * (l[i] - if i == 0 { (omega * t).cos() } else { l[i - 1] }) / h)
                    .collect()
            })
            .collect()
    };
    let s = hb
        .solve_pseudo_time(residual, vec![vec![0.0; cells]; 3], 0.02, 1e-12, 20000)
        .unwrap();
    // r = (c/h)/(c/h + i omega) = rho e^(-i psi); u_i(t) = Re(r^(i+1) e^(i omega t))
    let d = c / h;
    let (rho, psi) = (d / (d * d + omega * omega).sqrt(), (omega / d).atan());
    let mut got = Vec::new();
    let mut exact = Vec::new();
    for (l, &t) in s.levels.iter().zip(&times) {
        for (i, v) in l.iter().enumerate() {
            got.push(*v);
            exact.push(rho.powi(i as i32 + 1) * (omega * t - (i + 1) as f64 * psi).cos());
        }
    }
    let r = relative(&got, &exact);
    println!(
        "ADR 1112 H4: {} pseudo-time steps, residual {:.3e}",
        s.iterations, s.residual
    );
    report("H4", "relative", r, 1e-9, r <= 1e-9);
    assert!(r <= 1e-9);
}

#[test]
fn p1_shift_advances_each_harmonic_by_its_phase() {
    let (omega, sigma) = (2.5, 0.9);
    let hb = HarmonicBalance::new(3, omega).unwrap();
    let w: Vec<f64> = hb.times().iter().map(|&t| signal(omega, t)).collect();
    let exact: Vec<f64> = hb.times().iter().map(|&t| signal(omega, t + sigma / omega)).collect();
    let r = relative(&apply(&hb.shift_matrix(sigma), &w), &exact);
    report("P1", "relative", r, 1e-9, r <= 1e-9);
    assert!(r <= 1e-9);
}

#[test]
fn e1_bad_arguments_are_refused() {
    let hb = HarmonicBalance::new(1, 1.0).unwrap();
    let refused = [
        HarmonicBalance::new(0, 1.0).is_err(),
        HarmonicBalance::new(1, 0.0).is_err(),
        HarmonicBalance::new(1, -1.0).is_err(),
        HarmonicBalance::new(1, f64::INFINITY).is_err(),
        HarmonicBalance::new(1, f64::NAN).is_err(),
        hb.solve_pseudo_time(|u| u.to_vec(), vec![vec![0.0]; 2], 0.1, 1e-12, 10)
            .is_err(),
    ];
    let n = refused.iter().filter(|r| **r).count();
    println!(
        "ADR 1112 E1: {n} of 6 refused: {}",
        if n == 6 { "met" } else { "MISSED" }
    );
    assert_eq!(n, 6);
}

// The model problem of ADR 1112 D7.
const OMEGA: f64 = 2.0 * PI;
const SIGMA: f64 = PI / 2.0; // 2 pi m / B, m = 1, B = 4
const PASSAGES: usize = 4;
const NX: usize = 12;
const NY: usize = 6; // rows per passage
const CX: f64 = 1.0;
const CY: f64 = 0.5;
const HX: f64 = 1.0 / 12.0;
const HY: f64 = 1.0 / 24.0;
const K: usize = 2;
const STEPS: usize = 8000; // per period
const PERIODS: usize = 20;

fn inflow(row: usize, t: f64) -> f64 {
    let phi = OMEGA * t - 2.0 * PI * (row as f64 + 0.5) * HY;
    phi.cos() + 0.4 * (2.0 * phi + 0.3).cos()
}

/// du/dt of the upwind scheme on `rows` rows at the time `t`; `below[i]` is the value under row 0 in column `i`.
fn rate(u: &[f64], rows: usize, t: f64, below: &[f64]) -> Vec<f64> {
    let mut r = vec![0.0; u.len()];
    for j in 0..rows {
        for i in 0..NX {
            let c = u[j * NX + i];
            let left = if i == 0 { inflow(j, t) } else { u[j * NX + i - 1] };
            let under = if j == 0 { below[i] } else { u[(j - 1) * NX + i] };
            r[j * NX + i] = -CX * (c - left) / HX - CY * (c - under) / HY;
        }
    }
    r
}

fn top_row(u: &[f64], rows: usize) -> Vec<f64> {
    u[(rows - 1) * NX..rows * NX].to_vec()
}

/// One classical Runge-Kutta step of `f(u, t)`.
fn rk4(u: &[f64], t: f64, dt: f64, f: &dyn Fn(&[f64], f64) -> Vec<f64>) -> Vec<f64> {
    let add = |k: &[f64], h: f64| -> Vec<f64> { u.iter().zip(k).map(|(a, b)| a + h * b).collect() };
    let k1 = f(u, t);
    let k2 = f(&add(&k1, 0.5 * dt), t + 0.5 * dt);
    let k3 = f(&add(&k2, 0.5 * dt), t + 0.5 * dt);
    let k4 = f(&add(&k3, dt), t + dt);
    (0..u.len())
        .map(|i| u[i] + dt / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]))
        .collect()
}

/// Marches `PERIODS` periods from zero and returns the state at the `2 K + 1` level times of the last period.
/// `before_step(t, u)` runs at the start of every step and `after_step(step)` at its end.
fn march(
    rows: usize,
    f: &dyn Fn(&[f64], f64) -> Vec<f64>,
    before_step: &dyn Fn(f64, &[f64]),
    after_step: &dyn Fn(usize),
) -> Vec<Vec<f64>> {
    let dt = 2.0 * PI / OMEGA / STEPS as f64;
    let every = STEPS / (2 * K + 1);
    let first = (PERIODS - 1) * STEPS;
    let mut u = vec![0.0; rows * NX];
    let mut samples = Vec::new();
    for step in 0..PERIODS * STEPS {
        let t = step as f64 * dt;
        if step >= first && (step - first) % every == 0 {
            samples.push(u.clone());
        }
        before_step(t, &u);
        u = rk4(&u, t, dt, f);
        after_step(step);
    }
    samples
}

/// The annulus marched in time; passage 0 at the level times of the last period.
fn annulus_time_accurate() -> Vec<Vec<f64>> {
    let rows = PASSAGES * NY;
    let f = |u: &[f64], t: f64| rate(u, rows, t, &top_row(u, rows));
    march(rows, &f, &|_, _| {}, &|_| {})
        .iter()
        .map(|u| u[..NY * NX].to_vec())
        .collect()
}

fn harmonic_balance_levels(rows: usize, shifted: bool) -> Vec<Vec<f64>> {
    let hb = HarmonicBalance::new(K, OMEGA).unwrap();
    let times = hb.times();
    let shift = hb.shift_matrix(SIGMA);
    let residual = |u: &[Vec<f64>]| -> Vec<Vec<f64>> {
        let tops: Vec<Vec<f64>> = u.iter().map(|l| top_row(l, rows)).collect();
        (0..u.len())
            .map(|n| {
                // the row below row 0: the passage's own top row advanced by the interblade phase angle (ADR 1112 D3),
                // or, on the whole annulus, the top row itself
                let below: Vec<f64> = if shifted {
                    (0..NX)
                        .map(|i| (0..u.len()).map(|j| shift[n][j] * tops[j][i]).sum())
                        .collect()
                } else {
                    tops[n].clone()
                };
                rate(&u[n], rows, times[n], &below).iter().map(|v| -v).collect()
            })
            .collect()
    };
    let dtau = 1.0 / (K as f64 * OMEGA + 2.0 * (CX / HX + CY / HY));
    let s = hb
        .solve_pseudo_time(residual, vec![vec![0.0; rows * NX]; 2 * K + 1], dtau, 1e-12, 20000)
        .unwrap();
    println!(
        "ADR 1112 D7: harmonic balance on {} unknowns, {} pseudo-time steps, residual {:.3e}",
        rows * NX * (2 * K + 1),
        s.iterations,
        s.residual
    );
    s.levels
}

#[test]
fn a1_passage_with_phase_shift_is_the_annulus() {
    let hb = HarmonicBalance::new(K, OMEGA).unwrap();
    let passage = harmonic_balance_levels(NY, true);
    let annulus = harmonic_balance_levels(PASSAGES * NY, false);
    let mut got = Vec::new();
    let mut reference = Vec::new();
    for p in 0..PASSAGES {
        // u(x, y + p P, t) = u(x, y, t - p sigma / omega)
        let shift = hb.shift_matrix(-(p as f64) * SIGMA);
        for n in 0..2 * K + 1 {
            for cell in 0..NY * NX {
                got.push((0..2 * K + 1).map(|j| shift[n][j] * passage[j][cell]).sum::<f64>());
                reference.push(annulus[n][p * NY * NX + cell]);
            }
        }
    }
    let r = relative(&got, &reference);
    report("A1", "relative", r, 1e-8, r <= 1e-8);
    assert!(r <= 1e-8);
}

#[test]
fn t1_passage_harmonic_balance_matches_time_accurate_annulus() {
    let got = harmonic_balance_levels(NY, true).concat();
    let reference = annulus_time_accurate().concat();
    let r = relative(&got, &reference);
    report("T1", "relative", r, 1e-8, r <= 1e-8);
    assert!(r <= 1e-8);
}

#[test]
fn f1_fourier_phase_lag_passage_matches_time_accurate_annulus() {
    let dt = 2.0 * PI / OMEGA / STEPS as f64;
    let store = std::cell::RefCell::new(FourierPhaseLag::new(K, OMEGA, NX).unwrap());
    let f = |u: &[f64], t: f64| {
        let below: Vec<f64> = (0..NX).map(|i| store.borrow().value(i, t, SIGMA)).collect();
        rate(u, NY, t, &below)
    };
    let before = |t: f64, u: &[f64]| store.borrow_mut().accumulate(t, dt, &top_row(u, NY)).unwrap();
    let after = |step: usize| {
        if (step + 1) % STEPS == 0 {
            store.borrow_mut().finish_period();
        }
    };
    let got = march(NY, &f, &before, &after).concat();
    let reference = annulus_time_accurate().concat();
    let r = relative(&got, &reference);
    report("F1", "relative", r, 1e-8, r <= 1e-8);
    assert!(r <= 1e-8);
}
