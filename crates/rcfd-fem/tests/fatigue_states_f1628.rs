//! F-1628 (ADR 1709): the fatigue result of several stress states. C: the worst pair and the pair of the safety factor on
//! tensors made for it; D: two states against the harmonic result of half the sum and half the difference; E: the order of
//! the states; F: the refusals.

use rcfd_fem::fatigue::{Equivalent, FatigueSpec, MeanStress, MeanStressCorrection, SnCurve, StatesFatigue};

const SF: f64 = 900e6;
const SU: f64 = 600e6;

fn spec(b: f64, equivalent: Equivalent, design: Option<f64>) -> FatigueSpec {
    let goodman = MeanStressCorrection::new(MeanStress::Goodman { ultimate: SU });
    let s = FatigueSpec::new(SnCurve::basquin(SF, b).unwrap(), goodman, equivalent);
    design.map_or(s.clone(), |n| s.with_design_life(n))
}

fn close(got: f64, want: f64, limit: f64) {
    println!("{got:e} against {want:e}, limit {limit:e}");
    assert!(
        got == want || (got - want).abs() <= limit * want.abs(),
        "{got:e} against {want:e}"
    );
}

/// The states of C: a pull of 500 MPa, and 280 MPa with a shear of 100 MPa in either direction. The shear pair has the
/// amplitude 173 MPa at the mean 280 MPa, a pair with the pull 140 MPa at 399 MPa.
fn states() -> [Vec<[f64; 6]>; 3] {
    [
        vec![[500e6, 0.0, 0.0, 0.0, 0.0, 0.0]],
        vec![[280e6, 0.0, 0.0, 100e6, 0.0, 0.0]],
        vec![[280e6, 0.0, 0.0, -100e6, 0.0, 0.0]],
    ]
}

#[test]
fn c_the_worst_pair_is_not_that_of_the_largest_amplitude() {
    let [a, b, c] = states();
    // the strength at the design life is 50 MPa: there the amplitude counts more than the mean
    let life = 0.5 * (50e6 / SF).powf(1.0 / -0.2);
    let s = spec(-0.2, Equivalent::VonMises, Some(life));
    let r = StatesFatigue::evaluate(&s, &[("pull", &a), ("left", &b), ("right", &c)], 2.0).unwrap();
    let (amplitude, mean) = (
        (110e6_f64.powi(2) + 3.0 * 50e6_f64.powi(2)).sqrt(),
        (390e6_f64.powi(2) + 3.0 * 50e6_f64.powi(2)).sqrt(),
    );
    let shear = 3f64.sqrt() * 100e6;
    assert!(shear > amplitude);
    let p = r.field.points[0];
    assert_eq!(r.pairs, [[0, 1]]);
    close(p.amplitude, amplitude, 1e-12);
    close(p.mean, mean, 1e-12);
    let equivalent = amplitude / (1.0 - mean / SU);
    close(p.equivalent_amplitude, equivalent, 1e-12);
    let want = 0.5 * (equivalent / SF).powf(1.0 / -0.2);
    close(p.life, want, 1e-12);
    close(r.field.damage_rate(0), 2.0 / want, 1e-12);
    assert_eq!(r.safety_pairs, [[1, 2]]);
    close(p.safety_factor.unwrap(), 50e6 / (shear + 50e6 * 280e6 / SU), 1e-12);
    assert_eq!(r.smallest_safety_factor(), Some(0));
}

/// Tensors with every component, no two alike and with a mean far below the strength.
fn made_up(shift: f64) -> Vec<[f64; 6]> {
    (0..40)
        .map(|p| std::array::from_fn(|k| 60e6 * ((p * 6 + k) as f64 * 1.7 + shift).sin()))
        .collect()
}

#[test]
fn d_two_states_are_half_the_sum_and_half_the_difference() {
    let (a, b) = (made_up(0.3), made_up(2.1));
    let zero = [0.0; 6];
    for equivalent in [Equivalent::VonMises, Equivalent::MaxPrincipal] {
        let s = spec(-0.09, equivalent, Some(1e6));
        let r = StatesFatigue::evaluate(&s, &[("a", &a), ("b", &b)], 1.0).unwrap();
        for p in 0..a.len() {
            let mean = std::array::from_fn(|k| 0.5 * (a[p][k] + b[p][k]));
            let half = std::array::from_fn(|k| 0.5 * (a[p][k] - b[p][k]));
            let want = s.evaluate_harmonic(&mean, &half, &zero).unwrap();
            let got = r.field.points[p];
            if equivalent == Equivalent::VonMises {
                assert_eq!(got, want, "point {p}");
            } else {
                close(got.amplitude, want.amplitude, 1e-12);
                close(got.mean, want.mean, 1e-12 * SU / want.mean.abs());
            }
        }
    }
}

#[test]
fn e_the_order_of_the_states_does_not_matter() {
    let fields = [made_up(0.3), made_up(2.1), made_up(4.0), made_up(5.2)];
    let names = ["a", "b", "c", "d"];
    for equivalent in [Equivalent::VonMises, Equivalent::MaxPrincipal] {
        let s = spec(-0.09, equivalent, Some(1e6));
        let run = |order: [usize; 4]| {
            let states = order.map(|i| (names[i], fields[i].as_slice()));
            let r = StatesFatigue::evaluate(&s, &states, 1.0).unwrap();
            let named = |pairs: &[[usize; 2]]| -> Vec<[usize; 2]> {
                let sorted = |p: &[usize; 2]| {
                    let q = p.map(|i| order[i]);
                    [q[0].min(q[1]), q[0].max(q[1])]
                };
                pairs.iter().map(sorted).collect()
            };
            (named(&r.pairs), named(&r.safety_pairs), r.field)
        };
        let want = run([0, 1, 2, 3]);
        for order in [[3, 2, 1, 0], [1, 3, 0, 2]] {
            let got = run(order);
            assert_eq!((&got.0, &got.1), (&want.0, &want.1), "{order:?}");
            if equivalent == Equivalent::VonMises {
                assert_eq!(got.2, want.2, "{order:?}");
                continue;
            }
            // the closed form of the principal values rounds a tensor and its negative differently (amendment 1)
            for (g, w) in got.2.points.iter().zip(&want.2.points) {
                close(g.amplitude, w.amplitude, 1e-12);
                close(g.mean, w.mean, 1e-12 * SU / w.mean.abs());
                close(g.safety_factor.unwrap(), w.safety_factor.unwrap(), 1e-11);
            }
        }
    }
}

#[test]
fn f_the_refusals() {
    let [a, b, _] = states();
    let s = spec(-0.09, Equivalent::VonMises, None);
    let text = |states: &[(&str, &[[f64; 6]])], hz: f64| {
        let e = StatesFatigue::evaluate(&s, states, hz).unwrap_err().to_string();
        println!("{e}");
        e
    };
    assert!(text(&[("a", &a)], 1.0).contains("at least two"));
    assert!(text(&[("a", &a), ("b", &b)], f64::NAN).contains("frequency"));
    assert!(text(&[("a", &a), ("b", &[])], 1.0).contains("fatigue states"));
    let high = [[701e6, 0.0, 0.0, 0.0, 0.0, 0.0]];
    let e = text(&[("low", &a), ("high", &high)], 1.0);
    assert!(
        e.contains("states 'low' and 'high', point 0: mean stress") && e.contains("(Goodman)"),
        "{e}"
    );
    let none = StatesFatigue::evaluate(&s, &[("a", &a), ("b", &b)], 1.0).unwrap();
    assert!(none.safety_pairs.is_empty() && none.smallest_safety_factor().is_none());
}
