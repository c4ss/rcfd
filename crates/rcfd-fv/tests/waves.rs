//! Checks of ADR 0040: dispersion, wave kinematics, inlet fractions and relaxation weights.

use rcfd_fv::waves::*;
use std::f64::consts::{E, PI};

const G: f64 = 9.81;

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

/// omega = 1 and depth h such that k h = x.
fn wave_with_kh(x: f64, a: f64, order: u8) -> Wave {
    let h = G * x * x.tanh();
    let w = Wave::new(a, 1.0, h, G, 0.0, order).unwrap();
    assert!((w.k * w.h - x).abs() <= 1e-10 * x, "{} vs {x}", w.k * w.h);
    w
}

#[test]
fn w3_stokes_second_order() {
    // limits of the second harmonic
    let deep = Wave::new(0.1, 1.0, f64::INFINITY, G, 0.0, 2).unwrap();
    assert!(rel(deep.eta2(), deep.k * 0.01 / 2.0) <= 1e-6);
    let d12 = wave_with_kh(12.0, 0.1, 2);
    assert!(
        rel(d12.eta2(), d12.k * 0.01 / 2.0) <= 1e-6,
        "{}",
        d12.eta2() / (d12.k * 0.005)
    );
    let sh = wave_with_kh(0.05, 0.001, 2);
    let target = 3.0 * 1e-6 / (4.0 * sh.k * sh.k * sh.h.powi(3));
    assert!(rel(sh.eta2(), target) <= 2e-2, "{} {target}", sh.eta2());
    let w = wave_with_kh(1.0, 0.05, 2);
    let crest = w.eta(0.0, 0.0);
    let trough = w.eta(PI / w.k, 0.0);
    assert!(crest + trough > 0.0 && ((crest + trough) - 2.0 * w.eta2()).abs() <= 1e-15);
    // naive hyperbolic formulas at a few points
    let (k, h, a, om) = (w.k, w.h, w.a, w.omega);
    for (x, z, t) in [(0.3, -0.2, 0.1), (1.7, -1.0, 2.2), (-2.0, 0.05, 0.7)] {
        let th = k * x - om * t;
        let e2 = k * a * a / 4.0 * (k * h).cosh() * (2.0 + (2.0 * k * h).cosh()) / (k * h).sinh().powi(3);
        let eta = a * th.cos() + e2 * (2.0 * th).cos();
        let u = a * om * (k * (z + h)).cosh() / (k * h).sinh() * th.cos()
            + 0.75 * a * a * om * k * (2.0 * k * (z + h)).cosh() / (k * h).sinh().powi(4) * (2.0 * th).cos();
        let ww = a * om * (k * (z + h)).sinh() / (k * h).sinh() * th.sin()
            + 0.75 * a * a * om * k * (2.0 * k * (z + h)).sinh() / (k * h).sinh().powi(4) * (2.0 * th).sin();
        let phi = a * G / om * (k * (z + h)).cosh() / (k * h).cosh() * th.sin()
            + 0.375 * a * a * om * (2.0 * k * (z + h)).cosh() / (k * h).sinh().powi(4) * (2.0 * th).sin();
        assert!(rel(w.eta(x, t), eta) <= 1e-12);
        let (uu, wv) = w.velocity(x, z, t);
        assert!(rel(uu, u) <= 1e-12 && rel(wv, ww) <= 1e-12);
        assert!(rel(w.potential(x, z, t), phi) <= 1e-12);
    }
}

#[test]
fn w1_dispersion() {
    let mut n_deep = 0;
    let mut n_shallow = 0;
    let mut worst: f64 = 0.0;
    for h in [0.5, 2.0, 10.0, 50.0] {
        for t in [2.0, 5.0, 9.0, 15.0] {
            let omega = 2.0 * PI / t;
            let k = wavenumber(omega, h, G).unwrap();
            let resid = (omega * omega - G * k * (k * h).tanh()).abs() / (omega * omega);
            worst = worst.max(resid);
            assert!(resid <= 1e-12, "h = {h}, T = {t}: {resid}");
            let kh = k * h;
            if kh >= 6.0 {
                n_deep += 1;
                assert!(
                    (k - omega * omega / G).abs() / k <= 2.1 * (-2.0 * kh).exp(),
                    "deep h = {h}, T = {t}"
                );
            }
            if kh <= 0.2 {
                n_shallow += 1;
                let dev = 1.0 - (omega / k) / (G * h).sqrt();
                assert!(
                    dev <= kh * kh / 6.0 && dev >= kh * kh / 6.0 - 0.06 * kh.powi(4),
                    "shallow h = {h}, T = {t}: {dev}"
                );
            }
        }
    }
    println!("w1: worst dispersion residual {worst:e}, deep cases {n_deep}, shallow cases {n_shallow}");
    assert!(n_deep >= 1 && n_shallow >= 1);
    assert_eq!(wavenumber(1.3, f64::INFINITY, G).unwrap(), 1.3 * 1.3 / G);
    assert!(wavenumber(0.0, 1.0, G).unwrap_err().contains("omega"));
    assert!(wavenumber(1.0, -1.0, G).unwrap_err().contains('h'));
    assert!(wavenumber(1.0, 1.0, 0.0).unwrap_err().contains('g'));
}

#[test]
fn w2_airy_kinematics_and_invariants() {
    let (a, h, period) = (0.5, 3.0, 6.0);
    let w = Wave::new(a, 2.0 * PI / period, h, G, 0.3, 1).unwrap();
    let (lam, per) = (w.wavelength(), w.period());
    for i in 0..20 {
        let (x, t, z) = (0.37 * i as f64, 0.11 * i as f64, -0.1 * i as f64 * 0.14);
        assert!((w.eta(x + lam, t) - w.eta(x, t)).abs() <= 1e-13);
        assert!((w.eta(x, t + per) - w.eta(x, t)).abs() <= 1e-13);
        let (u, ww) = w.velocity(x, z, t);
        let (u2, w2) = w.velocity(x + lam, z, t + per);
        assert!((u - u2).abs() <= 1e-13 && (ww - w2).abs() <= 1e-13);
        // kinematic boundary condition at z = 0 (linear)
        let (_, w0) = w.velocity(x, 0.0, t);
        assert!((w.eta_t(x, t) - w0).abs() <= 1e-12);
        // eta_t central difference
        let d = 1e-5;
        let fd = (w.eta(x, t + d) - w.eta(x, t - d)) / (2.0 * d);
        assert!((fd - w.eta_t(x, t)).abs() <= 1e-8);
        // continuity and potential relations (central differences, step 1e-5)
        let du_dx = (w.velocity(x + d, z, t).0 - w.velocity(x - d, z, t).0) / (2.0 * d);
        let dw_dz = (w.velocity(x, z + d, t).1 - w.velocity(x, z - d, t).1) / (2.0 * d);
        assert!((du_dx + dw_dz).abs() <= 1e-8 * a * w.omega * w.k, "{}", du_dx + dw_dz);
        let phi_x = (w.potential(x + d, z, t) - w.potential(x - d, z, t)) / (2.0 * d);
        let phi_z = (w.potential(x, z + d, t) - w.potential(x, z - d, t)) / (2.0 * d);
        assert!((phi_x - u).abs() <= 1e-8 * a * w.omega && (phi_z - ww).abs() <= 1e-8 * a * w.omega);
    }
    // bed
    for i in 0..10 {
        let (_, wb) = w.velocity(0.7 * i as f64, -h, 0.3 * i as f64);
        assert!(wb.abs() <= 1e-15 * a * w.omega);
    }
    // time-mean kinetic energy integrated over depth = rho g a^2 / 4 (rho = 1)
    let n = 2000;
    let dz = h / n as f64;
    let mut ke_mean = 0.0;
    let nt = 64;
    for it in 0..nt {
        let t = per * it as f64 / nt as f64;
        let f = |z: f64| {
            let (u, ww) = w.velocity(0.0, z, t);
            0.5 * (u * u + ww * ww)
        };
        let mut s = f(-h) + f(0.0);
        for i in 1..n {
            s += f(-h + i as f64 * dz) * if i % 2 == 1 { 4.0 } else { 2.0 };
        }
        ke_mean += s * dz / 3.0 / nt as f64;
    }
    assert!(rel(ke_mean, G * a * a / 4.0) <= 1e-8, "{ke_mean} {}", G * a * a / 4.0);
}

#[test]
fn w4_inlet_and_fractions() {
    assert_eq!(ramp(0.0, 5.0), 0.0);
    assert_eq!(ramp(-1.0, 5.0), 0.0);
    assert_eq!(ramp(5.0, 5.0), 1.0);
    assert_eq!(ramp(9.0, 5.0), 1.0);
    let mut last = 0.0;
    for i in 1..=1000 {
        let r = ramp(5.0 * i as f64 / 1000.0, 5.0);
        assert!(r >= last);
        last = r;
    }
    assert_eq!(liquid_fraction(1.0, 0.1, 2.0), 1.0);
    assert_eq!(liquid_fraction(1.0, 0.1, 0.0), 0.0);
    assert!((liquid_fraction(1.0, 0.1, 1.0) - 0.5).abs() <= 1e-15);
    assert!((liquid_fraction(1.0, 0.1, 1.02) - 0.7).abs() <= 1e-14);
    let (h, dz, eta) = (3.0, 0.1, 0.3737);
    let sum: f64 = (0..40)
        .map(|i| liquid_fraction(-h + (i as f64 + 0.5) * dz, dz, eta) * dz)
        .sum();
    assert!((sum - (eta + h)).abs() <= 1e-14, "{sum}");
}

#[test]
fn w6_relaxation_weights() {
    let ex = Blend::exponential();
    assert_eq!(ex.weight(0.0), 1.0);
    assert_eq!(ex.weight(1.0), 0.0);
    assert_eq!(ex.weight(1.5), 0.0);
    assert_eq!(ex.weight(-0.5), 1.0);
    let mut last = 1.0;
    for i in 1..10000 {
        let w = ex.weight(i as f64 / 10000.0);
        assert!(w < last, "not strictly decreasing at {i}");
        last = w;
    }
    let hand = 1.0 - (0.5f64.powf(3.5).exp() - 1.0) / (E - 1.0);
    assert!((ex.weight(0.5) - hand).abs() <= 1e-14);
    assert!(1.0 - ex.weight(0.01) <= 1e-6);
    let po = Blend::Polynomial { n: 3.0 };
    assert_eq!(po.weight(0.0), 1.0);
    assert_eq!(po.weight(1.0), 0.0);
    let mut last = 1.0;
    for i in 1..1000 {
        let c = i as f64 / 1000.0;
        let w = po.weight(c);
        assert!((w - (1.0 - c).powi(3)).abs() <= 1e-14 && w < last);
        last = w;
    }
    assert_eq!(zone_chi(2.0, 2.0, 6.0), 0.0);
    assert_eq!(zone_chi(4.0, 2.0, 6.0), 0.5);
    assert_eq!(zone_chi(9.0, 2.0, 6.0), 1.0);
    assert_eq!(zone_chi(4.0, 6.0, 2.0), 0.5);
    assert_eq!(zone_chi(1.0, 6.0, 2.0), 1.0);
    assert_eq!(zone_chi(7.0, 6.0, 2.0), 0.0);
    assert_eq!(relax(1.0, 3.0, 5.0), 3.0);
    assert_eq!(relax(0.0, 3.0, 5.0), 5.0);
}
