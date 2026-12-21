//! F-1072 (ADR 1260): the rules that classify a motion's history (`rcfd_api::motion_outcomes`) on synthetic histories.
//! Checks M1 (each rule fires on its own history and on no other), V1 to V3 (the values against the closed forms), N1
//! (near misses, one clause away), N2 (64 phases of an oscillation's end) and N3 (a spin-up that reaches its balance). The
//! limits and the histories are those registered in ADR 1260 before this code ran.

use rcfd_api::motion_history::{ConnectorTorque, MotionHistory, SpeedLimit};
use rcfd_api::motion_outcomes::{classify, FinalSpeed, FRACTIONS};
use std::f64::consts::TAU;

const DT: f64 = 0.002;
/// Row 3 of the tolerance table: a closed form exact only for the continuum.
const CLOSED: f64 = 1e-3;
/// Row 3: exact for the discrete problem.
const EXACT: f64 = 1e-6;

/// A solved history to `end` of the speed `speed(t)`, the fluid torque `fluid(t)` and the torque of `drive`.
fn history(
    end: f64,
    speed: impl Fn(f64) -> f64,
    fluid: impl Fn(f64) -> f64,
    drive: impl Fn(f64) -> f64,
) -> MotionHistory {
    let n = (end / DT).round() as usize;
    let time: Vec<f64> = (0..=n).map(|i| i as f64 * DT).collect();
    let col = |f: &dyn Fn(f64) -> f64| time.iter().map(|&t| f(t)).collect::<Vec<f64>>();
    MotionHistory {
        name: "rotor".into(),
        solved: true,
        speed: col(&speed),
        fluid_torque: col(&fluid),
        connectors: vec![ConnectorTorque {
            connector: "drive".into(),
            torque: col(&drive),
        }],
        time,
        ..MotionHistory::default()
    }
}

fn limited(mut h: MotionHistory, max: f64) -> MotionHistory {
    h.limits = vec![SpeedLimit {
        connector: "governor".into(),
        min: None,
        max: Some(max),
        speed: h.speed.clone(),
    }];
    h
}

fn ranged(mut h: MotionHistory, lo: f64, hi: f64) -> MotionHistory {
    h.table_range = Some((lo, hi));
    h
}

/// The first-order speed from `w0` to the balance speed 1 under the drive 1 and the fluid torque `-Omega`.
fn first_order(w0: f64, end: f64) -> MotionHistory {
    let w = move |t: f64| 1.0 - (1.0 - w0) * (-t).exp();
    ranged(history(end, w, move |t| -w(t), |_| 1.0), 0.0, 4.0)
}

fn hs() -> MotionHistory {
    first_order(0.0, 3.0)
}

fn hb() -> MotionHistory {
    first_order(1.5, 10.0)
}

fn ho(max: f64) -> MotionHistory {
    let w = |t: f64| {
        if t <= 2.0 {
            1.0 + 0.1 * t
        } else if t <= 3.0 {
            1.2
        } else {
            1.2 - 0.3 * (t - 3.0) / 7.0
        }
    };
    let net = |t: f64| {
        if t <= 2.0 {
            0.1
        } else if t <= 3.0 {
            0.0
        } else {
            -0.3 / 7.0
        }
    };
    limited(history(10.0, w, |_| -1.0, move |t| 1.0 + net(t)), max)
}

fn hr() -> MotionHistory {
    let w = |t: f64| if t <= 2.0 { 1.0 } else { 1.0 + 0.5 * (t - 2.0) };
    let fluid = |t: f64| if t <= 2.0 { -0.5 } else { 0.0 };
    limited(history(10.0, w, fluid, |_| 0.5), 10.0)
}

fn hr2(hi: f64) -> MotionHistory {
    ranged(first_order(0.0, 1.0), 0.0, hi)
}

fn hp(mean: f64, amplitude: f64, end: f64) -> MotionHistory {
    let w = move |t: f64| mean + amplitude * (TAU * t).sin();
    let torque = move |t: f64| amplitude * TAU * (TAU * t).cos();
    limited(history(end, w, torque, |_| 0.0), 2.0)
}

/// The same history turning the other way.
fn mirrored(mut h: MotionHistory) -> MotionHistory {
    let flip = |x: &mut Vec<f64>| x.iter_mut().for_each(|v| *v = -*v);
    flip(&mut h.speed);
    flip(&mut h.fluid_torque);
    h.connectors.iter_mut().for_each(|c| flip(&mut c.torque));
    for l in &mut h.limits {
        flip(&mut l.speed);
        (l.min, l.max) = (l.max.map(|x| -x), l.min.map(|x| -x));
    }
    h.table_range = h.table_range.map(|(lo, hi)| (-hi, -lo));
    h
}

fn fired(h: &MotionHistory) -> Vec<&'static str> {
    let o = classify(h);
    assert_eq!(o.not_classified, None);
    o.fired()
}

fn close(what: &str, got: f64, want: f64, limit: f64) {
    let e = (got / want - 1.0).abs();
    println!("{what}: {got:.12} against {want:.12}, relative {e:.3e} (limit {limit:.0e})");
    assert!(e <= limit, "{what}");
}

#[test]
fn m1_each_rule_fires_on_its_own_history_and_on_no_other() {
    for (name, h, want) in [
        ("HS", hs(), "spin_up"),
        ("HB", hb(), "balance"),
        ("HO", ho(1.2), "overspeed"),
        ("HR", hr(), "runaway"),
        ("HR2", hr2(0.8), "runaway"),
        ("HP", hp(1.0, 0.1, 10.3), "oscillation"),
    ] {
        let (a, b) = (fired(&h), fired(&mirrored(h)));
        println!("M1 {name}: {a:?}; mirrored {b:?}");
        assert_eq!(a, [want], "M1 {name}");
        assert_eq!(b, [want], "M1 {name} mirrored");
    }
}

#[test]
fn v1_the_spin_up_times_are_those_of_the_closed_form() {
    let h = hs();
    let s = classify(&h).spin_up.unwrap();
    let end = 1.0 - (-3f64).exp();
    assert_eq!(s.of, FinalSpeed::EndOfRun);
    close("V1 final speed", s.final_speed, end, CLOSED);
    assert_eq!(s.times.len(), FRACTIONS.len());
    for ((k, t), want) in s.times.iter().zip(FRACTIONS) {
        assert_eq!(*k, want);
        close(&format!("V1 time to {k:.3}"), *t, -(1.0 - k * end).ln(), CLOSED);
    }
}

#[test]
fn v2_the_balance_speed_and_the_oscillation_are_those_of_the_closed_forms() {
    let b = classify(&hb()).balance.unwrap();
    assert!(b.steady);
    close("V2 balance speed", b.speed.unwrap(), 1.0, CLOSED);
    let o = classify(&hp(1.0, 0.1, 10.3)).oscillation.unwrap();
    close("V2 period", o.period, 1.0, CLOSED);
    close("V2 amplitude", o.amplitude, 0.1, CLOSED);
    close("V2 mean", o.mean, 1.0, CLOSED);
}

#[test]
fn v3_the_overspeed_event_and_the_predicted_balance_are_exact() {
    let o = classify(&ho(1.2)).overspeed;
    assert_eq!(o.len(), 1, "{o:?}");
    assert_eq!((o[0].connector.as_str(), o[0].bound), ("governor", 1.2));
    close("V3 start", o[0].start, 2.0, EXACT);
    close("V3 last row", o[0].end, 3.0, EXACT);
    close("V3 extreme", o[0].extreme, 1.2, EXACT);
    let r = classify(&hr2(0.8)).runaway.unwrap();
    close("V3 predicted balance", r.predicted.unwrap(), 1.0, EXACT);
}

#[test]
fn n1_a_history_one_clause_away_does_not_fire() {
    let not = |what: &str, h: MotionHistory, rule: &str| {
        let f = fired(&h);
        println!("N1 {what}: {f:?}, not {rule}");
        assert!(!f.contains(&rule), "N1 {what}");
    };
    // balance: 1.1 % over the last fifth of 10 s, the torques balanced
    let drift = |t: f64| 1.0 + 0.0055 * (t - 9.0);
    not("a drift of 1.1 %", history(10.0, drift, |_| -1.0, |_| 1.0), "balance");
    let mut undriven = hb();
    undriven.connectors.clear();
    not("a steady speed with the drive removed", undriven, "balance");
    let slow = |t: f64| (-1e-4 * t).exp();
    not(
        "a heavy free decay",
        history(10.0, slow, move |t| -slow(t), |_| 0.0),
        "balance",
    );
    not("a bound 1e-6 above the speed", ho(1.2 + 1e-6), "overspeed");
    not("a balance inside the table's range", hr2(4.0), "runaway");
    let mut falling = hr();
    let n = falling.speed.len();
    for (k, w) in falling.speed[n - 100..].iter_mut().enumerate() {
        *w = 4.8 * (1.0 - 0.02 * k as f64 / 99.0);
    }
    for x in &mut falling.fluid_torque[n - 100..] {
        *x = -1.0;
    }
    not("a runaway that turns down at the end", falling, "runaway");
    not("an amplitude of 0.9 %", hp(1.0, 0.009, 10.3), "oscillation");
    not("fewer than two periods", hp(1.0, 0.1, 3.0), "oscillation");
    not("a start at 0.6", first_order(0.6, 3.0), "spin_up");
    let mut dropped = hs();
    for (t, w) in dropped.time.iter().zip(&mut dropped.speed) {
        if (1.5..1.6).contains(t) {
            *w = 0.4;
        }
    }
    not("a fall below half the final speed", dropped, "spin_up");
}

#[test]
fn n2_an_oscillation_is_nothing_else_at_any_phase_of_its_end() {
    for mean in [1.0, 0.0] {
        for k in 0..64 {
            let h = hp(mean, 0.1, 10.0 + f64::from(k) / 64.0);
            assert_eq!(fired(&h), ["oscillation"], "N2 mean {mean}, phase {k}/64");
        }
    }
}

#[test]
fn n3_a_spin_up_that_reaches_its_balance_fires_both() {
    let h = first_order(0.0, 10.0);
    assert_eq!(fired(&h), ["spin_up", "balance"]);
    let o = classify(&h);
    let s = o.spin_up.unwrap();
    assert_eq!(s.of, FinalSpeed::Balance);
    assert_eq!(Some(s.final_speed), o.balance.unwrap().speed);
}

#[test]
fn a_history_that_cannot_be_read_says_so() {
    let mut prescribed = hs();
    prescribed.solved = false;
    let mut broken = hs();
    broken.speed[7] = f64::NAN;
    let mut short = hs();
    for x in [&mut short.time, &mut short.speed, &mut short.fluid_torque] {
        x.truncate(6);
    }
    short.connectors.clear();
    for h in [prescribed, broken, short, MotionHistory::default()] {
        let o = classify(&h);
        assert!(o.not_classified.is_some() && o.fired().is_empty(), "{o:?}");
    }
}
