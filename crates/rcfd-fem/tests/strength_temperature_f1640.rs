//! F-1640 (ADR 1721): the smallest strength between two temperatures (H) and fatigue states with a specification per pair
//! (I).

use rcfd_fem::fatigue::{Equivalent, FatigueSpec, MeanStress, MeanStressCorrection, SnCurve, StatesFatigue};
use rcfd_fem::mat_table::{interpolate, smallest_between};
use std::borrow::Cow;

#[test]
fn h_the_smallest_value_on_the_way() {
    let t = [300.0, 400.0, 500.0, 600.0];
    let (falling, rising, dip) = ([9.0, 8.0, 6.0, 5.0], [5.0, 6.0, 8.0, 9.0], [900.0, 600.0, 700.0, 800.0]);
    let both = |v: &[f64], a: f64, b: f64| {
        let r = smallest_between(&t, v, a, b).unwrap();
        assert_eq!(r, smallest_between(&t, v, b, a).unwrap(), "{a} and {b}");
        r
    };
    assert_eq!(both(&falling, 350.0, 550.0), (5.5, 550.0));
    assert_eq!(both(&rising, 350.0, 550.0), (5.5, 350.0));
    assert_eq!(both(&dip, 300.0, 600.0), (600.0, 400.0));
    assert_eq!(both(&dip, 450.0, 600.0), (650.0, 450.0));
    // equal values: the hottest place
    assert_eq!(both(&[7.0; 4], 320.0, 580.0), (7.0, 580.0));
    for x in [300.0, 333.0, 400.0, 600.0] {
        assert_eq!(both(&dip, x, x), (interpolate(&t, &dip, x).unwrap(), x));
    }
    for (a, b) in [(299.0, 400.0), (400.0, 601.0), (f64::NAN, 400.0)] {
        assert!(smallest_between(&t, &dip, a, b).is_err(), "{a} and {b}");
        assert!(smallest_between(&t, &dip, b, a).is_err(), "{b} and {a}");
    }
}

fn spec(strength: f64) -> FatigueSpec {
    let mean = MeanStressCorrection::new(MeanStress::Goodman { ultimate: 600e6 });
    let curve = SnCurve::basquin(strength, -0.09).unwrap();
    FatigueSpec::new(curve, mean, Equivalent::VonMises).with_design_life(1e6)
}

/// Uniaxial stresses at the points, MPa.
fn pulls(values: &[f64]) -> Vec<[f64; 6]> {
    values.iter().map(|s| [s * 1e6, 0.0, 0.0, 0.0, 0.0, 0.0]).collect()
}

#[test]
fn i_a_specification_for_each_pair() {
    let (a, b, c) = (pulls(&[0.0, 10.0]), pulls(&[100.0, -70.0]), pulls(&[-80.0, 40.0]));
    let states: [(&str, &[[f64; 6]]); 3] = [("a", &a), ("b", &b), ("c", &c)];
    let one = StatesFatigue::evaluate(&spec(900e6), &states, 2.0).unwrap();
    let same = StatesFatigue::evaluate_with(|_, _| Ok(Cow::Owned(spec(900e6))), &states, 2.0).unwrap();
    assert_eq!(one, same);
    assert_eq!(one.pairs, [[1, 2], [1, 2]]);
    // the pair of a and b has the smaller amplitude and a much smaller strength
    let of = |_: usize, pair: [usize; 2]| Ok(Cow::Owned(spec(if pair == [0, 1] { 300e6 } else { 900e6 })));
    let two = StatesFatigue::evaluate_with(of, &states, 2.0).unwrap();
    assert_eq!(two.pairs, [[0, 1], [0, 1]]);
    assert_eq!(two.safety_pairs, [[0, 1], [0, 1]]);
    for p in 0..2 {
        let alone = spec(300e6).evaluate_pair(&a[p], &b[p]).unwrap();
        assert_eq!(two.field.points[p], alone);
        assert!(alone.equivalent_amplitude < one.field.points[p].equivalent_amplitude);
        assert!(alone.life < one.field.points[p].life);
    }
}
