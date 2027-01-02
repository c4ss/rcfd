//! F-1742 (ADR 1798): a temperature beyond an end of a table by rounding alone is that end. T1 and T2 the values at the
//! upper and the lower end, T3 what stays refused, T4 the bits inside, T5 the integral and the smallest value on the way.

use rcfd_fem::mat_table::{integrate, interpolate, smallest_between};

const TABLE: [f64; 4] = [293.15, 423.15, 573.15, 693.15];
const VALUES: [f64; 4] = [7.2e10, 6.7e10, 5.7e10, 4.1e10];

/// The next number after the positive `t`, upwards for `way` = 1.
fn next(t: f64, way: f64) -> f64 {
    let bits = t.to_bits();
    f64::from_bits(if way > 0.0 { bits + 1 } else { bits - 1 })
}

/// Temperatures beyond the end `end`, upwards for `way` = 1: one step of rounding, 1e-14 and 9e-13 of it.
fn beyond(end: f64, way: f64) -> [f64; 3] {
    [next(end, way), end * (1.0 + way * 1e-14), end * (1.0 + way * 9e-13)]
}

/// T1 and T2.
#[test]
fn t1_t2_beyond_an_end_by_rounding_is_the_end() {
    for (end, value, way) in [(TABLE[3], VALUES[3], 1.0), (TABLE[0], VALUES[0], -1.0)] {
        for t in beyond(end, way) {
            let v = interpolate(&TABLE, &VALUES, t);
            println!("{t:?}: {v:?}");
            assert_ne!(t, end);
            assert_eq!(v.map(f64::to_bits).ok(), Some(value.to_bits()), "{t:?}");
        }
    }
}

/// T3.
#[test]
fn t3_a_temperature_outside_stays_refused() {
    let hot = TABLE[3] * (1.0 + 1e-9);
    for t in [hot, TABLE[0] * (1.0 - 1e-9), f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let e = interpolate(&TABLE, &VALUES, t).expect_err("refused").to_string();
        println!("{t:?}: {e}");
        assert!(e.contains("is outside the table [293.150000, 693.150000] K"), "{e}");
        assert!(integrate(&TABLE, &VALUES, 300.0, t).is_err(), "{t:?}");
        assert!(smallest_between(&TABLE, &VALUES, t, 300.0).is_err(), "{t:?}");
    }
}

/// T4.
#[test]
fn t4_inside_every_bit_stays() {
    let steps = (0..=1000).map(|k| TABLE[0] + (TABLE[3] - TABLE[0]) * f64::from(k) / 1000.0);
    for t in steps.chain(TABLE).filter(|t| *t <= TABLE[3]) {
        let i = (0..3).find(|&i| t <= TABLE[i + 1]).unwrap();
        let w = (t - TABLE[i]) / (TABLE[i + 1] - TABLE[i]);
        let v = VALUES[i] + (VALUES[i + 1] - VALUES[i]) * w;
        assert_eq!(interpolate(&TABLE, &VALUES, t).unwrap().to_bits(), v.to_bits(), "{t:?}");
    }
}

/// T5.
#[test]
fn t5_the_integral_and_the_smallest_value_take_the_end() {
    let bits = |(a, b): (f64, f64)| (a.to_bits(), b.to_bits());
    for (end, t) in [(TABLE[3], next(TABLE[3], 1.0)), (TABLE[0], next(TABLE[0], -1.0))] {
        for other in [300.0, 650.0] {
            let sum = |t| integrate(&TABLE, &VALUES, other, t).unwrap().to_bits();
            assert_eq!(sum(t), sum(end), "{t:?}");
            let least = |t| bits(smallest_between(&TABLE, &VALUES, other, t).unwrap());
            assert_eq!(least(t), least(end), "{t:?}");
        }
    }
}
