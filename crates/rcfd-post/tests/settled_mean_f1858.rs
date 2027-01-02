// ADR 1914: the record of this file, the primary ADR of its tests.
//! F-1858 (ADR 1914): a condition on the mean of a swinging series. S1 whole cycles, S2 a window shorter than the swing, S3 a steady
//! drift, S4 a slow approach, S5 values that are no numbers, S6 values without relation, S7 short and constant series.

use rcfd_post::convergence::{Condition, ConditionKind};
use rcfd_post::series::{settled_mean, SettledMean};
use std::f64::consts::PI;

const TOL: f64 = 2e-3;

fn swing(i: usize, period: f64) -> f64 {
    1.0 + 0.05 * (2.0 * PI * i as f64 / period + 0.4).sin()
}

fn condition(window: usize, tolerance: f64) -> Condition {
    Condition {
        name: "mean".into(),
        monitor: "y".into(),
        kind: ConditionKind::MeanChange,
        tolerance,
        window,
        relative: true,
    }
}

/// Number of samples at the stop, and what was found there; `None` if all `n` samples pass without a stop.
fn stop(f: impl Fn(usize) -> f64, window: usize, tolerance: f64, n: usize) -> Option<(usize, SettledMean)> {
    let c = condition(window, tolerance);
    c.validate().unwrap();
    let mut y = Vec::new();
    for i in 0..n {
        y.push(f(i));
        if let Some(reason) = c.check(&y) {
            let m = settled_mean(&y, window, tolerance, true).expect("the condition and the function agree");
            assert!(
                reason.contains("'mean'") && reason.contains(&format!("{:.6e}", m.mean)),
                "{reason}"
            );
            return Some((y.len(), m));
        }
    }
    None
}

#[test]
fn s1_whole_cycles() {
    for (window, p) in [
        (160, 160.0),
        (200, 160.0),
        (320, 160.0),
        (200, 163.4),
        (200, 57.5),
        (200, 20.5),
    ] {
        let (n, m) = stop(|i| swing(i, p), window, TOL, 1500).unwrap_or_else(|| panic!("{window}, {p}: no stop"));
        println!("S1: window {window}, period {p}: {n} samples, {m:?}");
        assert!(m.period.is_some(), "{window}, {p}: {m:?}");
        let every = (window / 50).max(1);
        assert_eq!(n, (3 * m.samples).div_ceil(every) * every, "{window}, {p}: {m:?}");
        assert!((m.mean - 1.0).abs() <= TOL, "{window}, {p}: {m:?}");
    }
}

#[test]
fn s2_a_window_shorter_than_the_swing_does_not_stop() {
    for window in [40, 80, 100, 150] {
        let found = stop(|i| swing(i, 160.0), window, TOL, 2000);
        assert!(found.is_none(), "{window}: {found:?}");
    }
}

#[test]
fn s3_a_steady_drift() {
    let drift = |part: f64| move |i: usize| swing(i, 160.0) + part * TOL * i as f64 / 320.0;
    let found = stop(drift(0.5), 320, TOL, 2600);
    assert!(found.is_none(), "{found:?}");
    let found = stop(drift(0.05), 320, TOL, 2600);
    println!("S3: {found:?}");
    assert!(found.is_some());
}

#[test]
fn s4_a_slow_approach_stops_within_the_tolerance_of_its_end() {
    for tau in [1000.0, 2000.0] {
        let (n, m) = stop(|i| swing(i, 160.0) + 0.1 * (-(i as f64) / tau).exp(), 320, TOL, 12000).expect("a stop");
        let off = (m.mean - 1.0).abs() / TOL;
        println!("S4: tau {tau}: {n} samples, {off:.4} of the tolerance from the end");
        assert!(off <= 1.1, "tau {tau}: {off}");
    }
}

#[test]
fn s5_no_stop_on_a_value_that_is_no_number() {
    let (due, _) = stop(|i| swing(i, 160.0), 160, TOL, 1500).expect("a stop");
    for bad in [f64::NAN, f64::INFINITY] {
        let at = due - 10;
        let f = |i: usize| if i == at { bad } else { swing(i, 160.0) };
        let (n, m) = stop(f, 160, TOL, 3000).expect("a stop after the value has left the samples");
        println!("S5: {bad}: {n} samples, {m:?}");
        assert!(
            n - 3 * m.samples > at,
            "{bad}: the value at {at} is among the last {} of {n}",
            3 * m.samples
        );
    }
}

#[test]
fn s6_values_without_relation() {
    let mut state = 1u64;
    let y: Vec<f64> = (0..3000)
        .map(|_| {
            state = state * 48271 % 2_147_483_647;
            1.0 + 0.1 * (state as f64 / 2_147_483_647.0 - 0.5)
        })
        .collect();
    let (n, m) = stop(|i| y[i], 200, 1e-2, 3000).expect("a stop");
    println!("S6: {n} samples, {m:?}");
    assert!((m.mean - 1.0).abs() <= 1e-2, "{m:?}");
}

#[test]
fn s7_short_and_constant_series() {
    let (n, m) = stop(|_| 0.6015, 50, TOL, 400).expect("a stop");
    assert_eq!((n, m.samples, m.period), (200, 50, None));
    // a climb that bends has no period
    let bend: Vec<f64> = (0..150).map(|i| 1.0 + 1e-9 * (i * i) as f64).collect();
    assert!(settled_mean(&bend, 50, TOL, true).is_none());
    assert!(settled_mean(&[], 50, TOL, true).is_none());
    assert!(condition(50, TOL).check(&[]).is_none());
    assert!(condition(1, TOL).validate().is_err());
}
