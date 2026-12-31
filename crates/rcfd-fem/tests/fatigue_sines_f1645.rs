//! F-1645 (ADR 1726): the mean stress of the criterion of Sines, the sum of the normal stresses, against numbers by hand: one
//! axis (A), two axes (B), shear (C), a sum near zero (D), pressure (E), the refusals (K, L). Every value is printed.

use rcfd_fem::fatigue::{
    equivalent_history, rainflow, rainflow_periodic, Equivalent, FatigueSpec, MeanStress, MeanStressCorrection,
    PointFatigue, SnCurve,
};

const STRENGTH: f64 = 900e6;
const B: f64 = -0.09;
const DESIGN: f64 = 1e6;
const ULTIMATE: f64 = 600e6;
const MPA: f64 = 1e6;

fn spec(equivalent: Equivalent) -> FatigueSpec {
    let mean = MeanStressCorrection::new(MeanStress::Goodman { ultimate: ULTIMATE });
    FatigueSpec::new(SnCurve::basquin(STRENGTH, B).unwrap(), mean, equivalent).with_design_life(DESIGN)
}

/// Amplitude, mean, life and safety by hand; a mean below zero counts as none.
fn by_hand(a: f64, m: f64) -> [f64; 4] {
    let s = STRENGTH * (2.0 * DESIGN).powf(B);
    let pull = m.max(0.0) / ULTIMATE;
    let life = 0.5 * (a / (1.0 - pull) / STRENGTH).powf(1.0 / B);
    [a, m, life, s / (a + s * pull)]
}

fn numbers(r: &PointFatigue) -> [f64; 4] {
    [r.amplitude, r.mean, r.life, r.safety_factor.unwrap()]
}

fn close(name: &str, got: [f64; 4], want: [f64; 4]) {
    let worst = got.iter().zip(&want).fold(0.0f64, |w, (g, h)| {
        let d = if g == h { 0.0 } else { ((g - h) / h).abs() };
        if d.is_nan() {
            f64::INFINITY
        } else {
            w.max(d)
        }
    });
    println!("{name}: {got:?}, by hand {want:?}: {worst:e} (limit 1e-12)");
    assert!(worst <= 1e-12, "{name}: {worst:e}");
}

/// Mean `m` with an alternating stress `h`, both ways the library takes it: as a pair of states and as a harmonic.
fn both(e: Equivalent, m: [f64; 6], h: [f64; 6]) -> [PointFatigue; 2] {
    let of = |sign: f64| std::array::from_fn(|k| m[k] + sign * h[k]);
    let pair = spec(e).evaluate_pair(&of(1.0), &of(-1.0)).unwrap();
    [pair, spec(e).evaluate_harmonic(&m, &h, &[0.0; 6]).unwrap()]
}

fn mpa(s: [f64; 6]) -> [f64; 6] {
    s.map(|x| x * MPA)
}

#[test]
fn a_one_axis_is_as_before() {
    for (a, b) in [
        (200.0, 0.0),
        (-200.0, 0.0),
        (150.0, -90.0),
        (-150.0, 90.0),
        (300.0, 120.0),
    ] {
        for axis in 0..3 {
            let on = |s: f64| {
                let mut t = [0.0; 6];
                t[axis] = s * MPA;
                t
            };
            let old = spec(Equivalent::VonMises).evaluate_pair(&on(a), &on(b)).unwrap();
            let new = spec(Equivalent::Sines).evaluate_pair(&on(a), &on(b)).unwrap();
            assert_eq!(new.amplitude.to_bits(), old.amplitude.to_bits());
            close(&format!("A pair {a} {b} on {axis}"), numbers(&new), numbers(&old));
            let (m, h) = (on(0.5 * (a + b)), on(0.5 * (a - b)));
            let [_, old] = both(Equivalent::VonMises, m, h);
            let [_, new] = both(Equivalent::Sines, m, h);
            close(&format!("A harmonic {a} {b} on {axis}"), numbers(&new), numbers(&old));
        }
    }
}

#[test]
fn b_two_equal_axes() {
    let s = mpa([80.0, 80.0, 0.0, 0.0, 0.0, 0.0]);
    let r = spec(Equivalent::Sines).evaluate_pair(&s, &[0.0; 6]).unwrap();
    close("B", numbers(&r), by_hand(40.0 * MPA, 80.0 * MPA));
    let r = spec(Equivalent::VonMises).evaluate_pair(&s, &[0.0; 6]).unwrap();
    close("B von Mises", numbers(&r), by_hand(40.0 * MPA, 40.0 * MPA));
}

#[test]
fn c_a_mean_of_shear_does_nothing() {
    let h = mpa([50.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    for plane in 3..6 {
        let mut m = [0.0; 6];
        m[plane] = 100.0 * MPA;
        for r in both(Equivalent::Sines, m, h) {
            assert_eq!(r.mean, 0.0);
            close(&format!("C plane {plane}"), numbers(&r), by_hand(50.0 * MPA, 0.0));
        }
        for r in both(Equivalent::VonMises, m, h) {
            close(
                &format!("C von Mises plane {plane}"),
                numbers(&r),
                by_hand(50.0 * MPA, 100.0 * 3f64.sqrt() * MPA),
            );
        }
    }
}

#[test]
fn d_the_mean_does_not_jump_where_the_sum_passes_zero() {
    let h = mpa([50.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let safety = |e: Equivalent, x: f64| {
        let m = [50.0 * MPA + x, -50.0 * MPA, 0.0, 0.0, 0.0, 0.0];
        both(e, m, h).map(|r| r.safety_factor.unwrap())
    };
    let s = STRENGTH * (2.0 * DESIGN).powf(B);
    let mut worst = 0.0f64;
    for k in -100..=100 {
        let x = f64::from(k) * 0.1 * MPA;
        let want = s / (50.0 * MPA + s * x.max(0.0) / ULTIMATE);
        for got in safety(Equivalent::Sines, x) {
            worst = worst.max(((got - want) / want).abs());
        }
    }
    println!("D: {worst:e} (limit 1e-12)");
    assert!(worst <= 1e-12);
    for way in 0..2 {
        let step = |e: Equivalent| (safety(e, -1.0)[way] - safety(e, 1.0)[way]).abs();
        let (new, old) = (step(Equivalent::Sines), step(Equivalent::VonMises));
        println!("D2: {new:e} (limit 1e-6), von Mises {old} (above 1)");
        assert!(new <= 1e-6 && old > 1.0);
    }
}

#[test]
fn e_pressure_alone_and_three_pulls() {
    let pressed = mpa([-100.0, -100.0, -100.0, 0.0, 0.0, 0.0]);
    let r = spec(Equivalent::Sines).evaluate_pair(&pressed, &[0.0; 6]).unwrap();
    println!("E pressure: {r:?}");
    assert_eq!((r.amplitude, r.mean), (0.0, -150.0 * MPA));
    assert_eq!((r.damage_per_cycle, r.life), (0.0, f64::INFINITY));
    assert_eq!(r.safety_factor, Some(f64::INFINITY));
    let h = mpa([50.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    for r in both(Equivalent::Sines, mpa([30.0, 30.0, 30.0, 0.0, 0.0, 0.0]), h) {
        close("E three pulls", numbers(&r), by_hand(50.0 * MPA, 90.0 * MPA));
    }
}

#[test]
fn k_l_what_is_refused() {
    let (m, h) = (
        mpa([200.0, 200.0, 200.0, 0.0, 0.0, 0.0]),
        mpa([50.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    );
    let e = spec(Equivalent::Sines)
        .evaluate_harmonic(&m, &h, &[0.0; 6])
        .unwrap_err();
    println!("K {e}");
    assert!(e.to_string().contains("at or above the strength"));
    assert!(spec(Equivalent::VonMises).evaluate_harmonic(&m, &h, &[0.0; 6]).is_ok());
    let history = equivalent_history(&[m, h, m], Equivalent::Sines);
    assert_eq!(history.len(), 3);
    for r in [rainflow(&history), rainflow_periodic(&history)] {
        let e = r.unwrap_err();
        println!("L {e}");
        assert!(e.to_string().contains("not finite"));
    }
}
